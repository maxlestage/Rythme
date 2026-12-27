//! Prepares the syntax tree for the interpreter. Each local name becomes a
//! numbered slot in the frame of its function, or a value captured by a
//! closure, so that running a program never searches for a local name. Only
//! the names of the program (globals) are still looked up by name, when they
//! are used: they may be defined later. The tree of slots is then turned into
//! the instructions of the virtual machine (`vm::gen`).

use std::rc::Rc;

use crate::ast::{
    self, BinOp, Expr, ExprKind, FnDef, ListItem, Num, PatKind, Pattern, PromiseKind, RecordItem, Stmt as AstStmt, TemplatePart, UnOp,
};
use crate::source::Span;
use crate::symbol::{Sym, SymMap};
use crate::value::{Shape, Value};
use crate::vm::{gen, Chunk, Pc};

/// An expression ready to run.
pub struct Node {
    pub kind: Kind,
    pub span: Span,
}

pub enum Kind {
    /// A literal value.
    Const(Value),
    /// A local name: a slot of the current frame.
    Local(u32),
    /// A local name of an enclosing function, captured by the closure.
    Captured(u32),
    /// Another function of the group of the running function (see `Sibling`).
    Sibling(u32),
    /// A name of the program, with the local names visible here (for "did
    /// you mean"), and whether it surely has a value when the code runs.
    Global(Sym, Scope, bool),
    Template(Vec<Part>),
    List(Vec<Item>),
    Record(Vec<Field>),
    /// `{a: x b: y}`: different names and no `..`.
    NewRecord(Rc<Shape>, Vec<Node>),
    Lambda(Rc<FnDef>, Rc<FnCode>),
    Call(Box<Node>, Vec<Node>),
    /// A call of another function of the group of the running function (or
    /// of itself): it runs with the same closure, without making one.
    SiblingCall(u32, Vec<Node>),
    Method(Box<Method>),
    /// `value.name`: the field `name` of a record or a variant, or else the
    /// function `name` called with the value (the last node).
    Field(Box<Node>, Rc<str>, Span, Box<Node>),
    Index(Box<Node>, Box<Node>),
    Unary(UnOp, Box<Node>),
    /// Every operator except `and` and `or`.
    Binary(BinOp, Box<Node>, Box<Node>, Span),
    /// `and` / `or`: the right side is only evaluated when needed.
    Logic(BinOp, Box<Node>, Box<Node>),
    If(Box<Node>, Box<Node>, Box<Node>),
    Match(Box<Node>, Vec<Arm>),
    /// The statements, then the last expression (the value of the block), if
    /// the block ends with one.
    Block(Vec<Stmt>, Option<Box<Node>>),
    Try(Box<Node>),
    Range(Box<Node>, Box<Node>),
    For(Box<ForLoop>),
    /// `while condition do ... end`: the condition, the body, and its
    /// `invariant`s, checked once more when it ends by itself.
    While(Box<Node>, Box<Node>, Vec<Node>),
    /// `return value`: the running function gives the value now.
    Return(Box<Node>),
    /// `break`, `continue`: of the loop around it.
    Break,
    Continue,
    /// The value of a name with another one for one of its parts (`p.x = 3`).
    Change(Box<Change>),
    /// `requires n > 0`: gives `()`, or stops the program (E029).
    Promise(Rc<Promise>),
    /// The body of a function with an `ensures`.
    Ensured(Box<Ensured>),
}

/// See `ast::Promise`.
pub struct Promise {
    pub kind: PromiseKind,
    /// The condition, with its place in the code.
    pub cond: Node,
    /// The names it uses, to show their values when it is false.
    pub shown: Vec<(Sym, Shown)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Local(u32),
    Captured(u32),
    /// A name of the file, as the interpreter stores it.
    Global(Sym),
}

/// A body whose result is checked before the function gives it. Nothing in it
/// is a tail call.
pub struct Ensured {
    /// The parameters that a condition uses, as the call gave them: copied
    /// from the second slot to the first one before the body runs.
    pub kept: Vec<(u32, u32)>,
    /// The slot of the result.
    pub result: u32,
    pub body: Node,
    /// The promises, after a place where the debugger may pause.
    pub checks: Vec<Stmt>,
}

/// See `ast::Change`.
pub struct Change {
    /// The name, read.
    pub from: Node,
    pub path: Vec<Step>,
    pub op: Option<(BinOp, Span)>,
    pub value: Node,
}

pub enum Step {
    Field(Rc<str>, Span),
    Index(Node, Span),
}

/// `for x in xs do ... end`, run in the frame of the function it is in: a
/// name of the function that the body changes is changed for the function.
pub struct ForLoop {
    /// What the loop goes through.
    pub items: Node,
    /// The slot of the list it goes through, and of the position in it.
    pub list: u32,
    pub index: u32,
    /// The names of the loop: one for a list or a set, two for a dict.
    pub pats: Vec<Pat>,
    pub body: Node,
    /// Its `invariant`s, checked once more when it ends by itself.
    pub after: Vec<Node>,
    /// The place of `for` and its names, for errors.
    pub head: Span,
}

/// What the debugger needs to know at a place where it may pause.
pub struct StopInfo {
    /// The local names visible here, with the slot of their value in the
    /// frame, in the order they were given. The names captured by a closure
    /// are in `FnCode::capture_names`.
    pub names: Vec<(Sym, u32)>,
    /// How the top-level names of the file are stored (to evaluate an
    /// expression there).
    pub file_names: Names,
}

pub enum Part {
    Lit(Rc<str>),
    Expr(Node),
}

pub enum Item {
    One(Node),
    Spread(Node),
}

pub enum Field {
    Field(Rc<str>, Node),
    Spread(Node),
}

/// `value.name(args)`: calls the field `name` of a record, or `name(value args)`.
pub struct Method {
    pub recv: Node,
    pub name: Sym,
    /// The name as a record key.
    pub key: Rc<str>,
    /// The function `name`, used when the value has no such field.
    pub func: Node,
    pub args: Vec<Node>,
    pub name_span: Span,
}

pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Node>,
    pub body: Node,
}

pub enum Stmt {
    /// `name = value`, for a new name: the value is computed right into its slot.
    Set(u32, Node),
    /// `name = value`, for a name that already has a value: the new one is
    /// computed while the name still has the old one (`xs = push(xs x)`).
    Assign(u32, Node),
    /// The same for a name of the program, changed by the code of the top
    /// level of a file (in a loop, a branch).
    SetGlobal(Sym, Node),
    /// `pattern = value`; the span of the pattern is for errors.
    Let(Pat, Node, Span),
    Expr(Node),
    /// A local function (`fn name(...)` or `name = fn(...)`), stored in a slot.
    Fn(u32, Rc<FnDef>, Rc<FnCode>),
    /// Local functions written one after the other: the slot of each named
    /// one, with its position in the group.
    Group(Vec<(u32, u32)>, Rc<[Sibling]>),
    /// A place where the debugger may pause, shown at the span (only in code
    /// prepared for `rythme debug`: see `function_for`). A body or a branch
    /// that is not a block becomes a block that starts with it: the
    /// interpreter runs it with the other statements, and the rest of the
    /// code is the same as without a debugger.
    Stop(Rc<StopInfo>, Span),
}

/// One of several local functions written one after the other in a block:
/// they see each other, as functions do at the top level of a file. They
/// capture the same values, so that each one can make the others.
pub struct Sibling {
    pub def: Rc<FnDef>,
    pub code: Rc<FnCode>,
}

/// A pattern whose names are slots.
#[derive(Clone)]
pub enum Pat {
    /// Matches anything, binds nothing: `_`.
    Any,
    Bind(u32),
    Unit,
    Bool(bool),
    Int(i64),
    Big(Rc<crate::bigint::BigInt>),
    Float(f64),
    Text(Rc<str>),
    Symbol(Sym),
    Range(Num, Num),
    Prefix(Rc<str>, Box<Pat>),
    /// The constructor as the interpreter stores it (`CtorInfo::id`).
    Ctor(Sym, Vec<Pat>),
    /// Elements, then the rest: `None` = no rest, `Some(None)` = `..`, `Some(Some(slot))` = `..name`.
    List(Vec<Pat>, Option<Option<u32>>),
    Record(Vec<(Rc<str>, Pat)>),
    Or(Vec<Pat>),
}

/// A function ready to run. Its frame holds the arguments in the first slots,
/// then itself (for a local function that calls itself), then its other
/// names, then the temporary values of its instructions.
pub struct FnCode {
    pub arity: usize,
    /// Where a call starts that gives fewer arguments, and lets the last
    /// parameters have their default value: with one less, two less...
    pub entries: Box<[Pc]>,
    /// Where a local function sees itself, when it uses its own name.
    pub self_slot: Option<u32>,
    /// Where a new closure takes the values it captures, in the frame that creates it.
    pub captures: Vec<Capture>,
    /// The names of the captured values, in the same order (for the debugger).
    pub capture_names: Vec<Sym>,
    /// One definition whose parameters are plain names, without guard: no
    /// pattern to try when it is called.
    pub simple: bool,
    /// Its instructions.
    pub chunk: Chunk,
}

impl FnCode {
    /// Where a call with `argc` arguments, not `arity`, starts, when the
    /// others have a default value.
    pub fn entry(&self, argc: usize) -> Option<Pc> {
        self.entries.get(self.arity.checked_sub(argc)?.checked_sub(1)?).copied()
    }

    /// The names of the program that this code uses, in the functions
    /// written in it too.
    pub fn names(&self, out: &mut Vec<Sym>) {
        out.extend(self.chunk.globals.iter().map(|g| g.name));
        self.chunk.lambdas.iter().for_each(|(_, c)| c.names(out));
        self.chunk.groups.iter().flat_map(|g| g.group.iter()).for_each(|f| f.code.names(out));
    }
}

/// A definition of a function, before it becomes instructions.
pub struct ClauseCode {
    /// The parameters that are not plain names: their position and pattern.
    pub tests: Vec<(usize, Pat)>,
    /// The default values of the last parameters.
    pub defaults: Vec<Node>,
    pub guard: Option<Node>,
    pub body: Node,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Capture {
    Local(u32),
    Captured(u32),
    /// A function of the group of the function that creates the closure.
    Sibling(u32),
}

/// A top-level expression or test, ready to run.
pub struct Code {
    pub code: Rc<FnCode>,
    /// The place of the whole expression.
    pub span: Span,
}

impl Code {
    /// The instructions of `node`, whose local names take `slots` slots.
    fn new(node: &Node, slots: u32, changed: &[u32]) -> Code {
        let chunk = gen::top(node, slots as usize, changed);
        let code = FnCode {
            arity: 0,
            entries: Box::default(),
            self_slot: None,
            captures: Vec::new(),
            capture_names: Vec::new(),
            simple: true,
            chunk,
        };
        Code { code: Rc::new(code), span: node.span }
    }
}

/// This statement is a `requires`.
fn requires(s: &AstStmt) -> bool {
    matches!(s, AstStmt::Expr(Expr { kind: ExprKind::Promise(p), .. }) if p.kind == PromiseKind::Requires)
}

/// The `ensures` that this statement is.
fn ensures(s: &AstStmt) -> Option<&ast::Promise> {
    match s {
        AstStmt::Expr(Expr { kind: ExprKind::Promise(p), .. }) if p.kind == PromiseKind::Ensures => Some(p),
        _ => None,
    }
}

/// The names around it that `e` reads, each one once, in the order of the code.
pub fn used_names(e: &Expr, out: &mut Vec<Sym>) {
    if let ExprKind::Lambda(def) = &e.kind {
        let mut names = Vec::new();
        for c in &def.clauses {
            let mut own = Vec::new();
            c.params.iter().for_each(|p| p.bindings(&mut own));
            used_names(&c.body, &mut names);
            names.retain(|s| !own.iter().any(|(o, _)| o == s));
        }
        names.retain(|s| !out.contains(s));
        return out.extend(names);
    }
    if let ExprKind::Var(s) = &e.kind {
        if !out.contains(s) {
            out.push(*s);
        }
    }
    crate::check::each_inner(e, &mut |x| used_names(x, out));
}

/// The local names visible at some point of the program, innermost first.
#[derive(Clone, Default)]
pub struct Scope(Option<Rc<ScopeNode>>);

pub struct ScopeNode {
    sym: Sym,
    next: Scope,
}

impl Scope {
    fn push(&self, sym: Sym) -> Scope {
        Scope(Some(Rc::new(ScopeNode { sym, next: self.clone() })))
    }

    pub fn names(&self) -> Vec<Sym> {
        let mut out = Vec::new();
        let mut cur = &self.0;
        while let Some(node) = cur {
            out.push(node.sym);
            cur = &node.next.0;
        }
        out
    }
}

impl Drop for Scope {
    /// Frees a long list of names one by one, not recursively.
    fn drop(&mut self) {
        let mut cur = self.0.take();
        while let Some(rc) = cur {
            cur = match Rc::try_unwrap(rc) {
                Ok(mut node) => node.next.0.take(),
                Err(_) => None,
            };
        }
    }
}

/// How the top-level names of a file are stored, when not under the name
/// written (see `Sym::stored`): its private names, the names of a file used
/// with a name, and `geo.area` for the file used as `geo`.
pub type Names = Rc<SymMap<Sym>>;

/// Which names of the program surely have a value when the code runs (names
/// are never removed): a call of one of them needs no check before its
/// arguments (see `vm::Op::CallGlobal`).
pub type Known<'a> = &'a dyn Fn(Sym) -> bool;

/// No name is known to have a value.
fn none_known(_: Sym) -> bool {
    false
}

/// Prepares a function of the program (it captures nothing).
pub fn function(def: &FnDef, names: &Names) -> FnCode {
    function_for(def, names, false)
}

/// Like [`function`]; with `debug`, the code has the places where the
/// debugger may pause (`Stmt::Stop`). Without it, the code has none and runs
/// as fast as ever.
pub fn function_for(def: &FnDef, names: &Names, debug: bool) -> FnCode {
    function_known(def, names, debug, &none_known)
}

/// Like [`function_for`], knowing the names that have a value.
pub fn function_known(def: &FnDef, names: &Names, debug: bool, known: Known) -> FnCode {
    Compiler::new(names, debug, known).func(def, None, Vec::new(), Vec::new())
}

/// The two functions of an `async fn`: the one that a call runs, which checks
/// its `requires` and starts the task (`start` calls the value of this name
/// with this text and the list of the arguments), and the one the task runs.
pub fn async_functions(def: &FnDef, names: &Names, debug: bool, known: Known, start: (Sym, &str)) -> (FnCode, FnCode) {
    let half = |half| {
        let mut c = Compiler::new(names, debug, known);
        c.half = Some(half);
        c.func(def, None, Vec::new(), Vec::new())
    };
    (half(Half::Call(start.0, start.1)), half(Half::Task))
}

/// Which one of the functions of an `async fn` is prepared.
#[derive(Clone, Copy)]
enum Half<'a> {
    Call(Sym, &'a str),
    Task,
}

/// Prepares an expression that runs outside of any function.
pub fn top(e: &Expr, names: &Names) -> Code {
    top_for(e, names, false)
}

/// Like [`top`], with the places where the debugger may pause when `debug`.
pub fn top_for(e: &Expr, names: &Names, debug: bool) -> Code {
    top_known(e, names, debug, &none_known, &none_known)
}

/// Like [`top_for`], knowing the names that have a value. `values`: is this
/// name a value of the top level that `name = value` changes in a block?
/// (Not a function, nor a built-in: a block makes a name of its own then.)
pub fn top_known(e: &Expr, names: &Names, debug: bool, known: Known, values: Known) -> Code {
    code_known(e, names, debug, known, Some(values))
}

/// Prepares the body of a test: like the body of a function, it changes no
/// name of the program.
pub fn test_known(e: &Expr, names: &Names, known: Known) -> Code {
    code_known(e, names, false, known, None)
}

fn code_known(e: &Expr, names: &Names, debug: bool, known: Known, values: Option<Known>) -> Code {
    let mut c = Compiler::new(names, debug, known);
    c.values = values;
    c.funcs.push(Func::new(0));
    let node = c.expr(e);
    let node = c.stop(node, e.span);
    let f = c.funcs.pop().unwrap();
    Code::new(&node, f.max, &f.changed)
}

/// Prepares an expression that sees the local names `locals`, whose values
/// are in the first slots of its frame, in this order (the debugger's
/// `print`, in a paused function).
pub fn with_locals(e: &Expr, names: &Names, locals: &[Sym]) -> Code {
    let mut c = Compiler::new(names, false, &none_known);
    c.funcs.push(Func::new(locals.len() as u32));
    for (i, &s) in locals.iter().enumerate() {
        c.bind(s, i as u32);
    }
    let node = c.expr(e);
    let f = c.funcs.pop().unwrap();
    Code::new(&node, f.max, &f.changed)
}

/// Prepares a part of the code of a function (or of the top level: `values`
/// is then as in [`top_known`]) for `rythme steps`. It sees the local names
/// `locals`, whose values are in the first slots of its frame, and may change
/// them but the first `kept`. It gives a list: `mark`, the value of the code,
/// then the new values of these names; a `return` or a `?` gives its value.
pub fn part(e: &Expr, names: &Names, locals: &[Sym], kept: usize, mark: Value, known: Known, values: Known) -> Code {
    let mut c = Compiler::new(names, false, known);
    c.values = Some(values);
    let mut f = Func::new(locals.len() as u32);
    f.kept = kept as u32;
    c.funcs.push(f);
    for (i, &s) in locals.iter().enumerate() {
        c.bind(s, i as u32);
    }
    c.part = Some((mark, locals.len() as u32));
    let value = c.expr(e).kind;
    let node = Node { kind: c.given_back(value, e.span), span: e.span };
    let f = c.funcs.pop().unwrap();
    Code::new(&node, f.max, &f.changed)
}

/// In the place of its value, what [`part`] gives when it stops at a `break`
/// or a `continue` of a loop around it (symbols no program can write).
pub const BREAK: &str = "#break";
pub const CONTINUE: &str = "#continue";

/// The same name of a record field everywhere in the code (finding a field
/// then often only compares addresses).
fn key(k: &str) -> Rc<str> {
    Sym::new(k).name()
}

/// What `name = value` does (see `Compiler::target`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Local(u32),
    Global,
    New,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Loc {
    Local(u32),
    Captured(u32),
    Sibling(u32),
}

/// A function being prepared.
struct Func {
    /// The local names visible now, innermost last.
    names: Vec<(Sym, Loc)>,
    /// The other functions of its group, seen behind its own names.
    siblings: Vec<(Sym, u32)>,
    next: u32,
    max: u32,
    /// The names of the first slots, up to this one, keep their values (see [`part`]).
    kept: u32,
    self_slot: Option<u32>,
    self_used: bool,
    captures: Vec<Capture>,
    capture_names: Vec<Sym>,
    /// The slots of the names that get a new value somewhere.
    changed: Vec<u32>,
}

impl Func {
    fn new(first_free: u32) -> Func {
        Func {
            names: Vec::new(),
            siblings: Vec::new(),
            next: first_free,
            max: first_free,
            kept: 0,
            self_slot: None,
            self_used: false,
            captures: Vec::new(),
            capture_names: Vec::new(),
            changed: Vec::new(),
        }
    }
}

struct Compiler<'a> {
    funcs: Vec<Func>,
    /// The same names as `funcs`, all functions together, for messages.
    scope: Scope,
    names: Names,
    /// Add the places where the debugger may pause.
    debug: bool,
    known: Known<'a>,
    /// In the code of the top level of a file, the names of the program that
    /// it may change (a function or a test may change none).
    values: Option<Known<'a>>,
    /// How many statements give a new value to a name of the program.
    global_sets: usize,
    /// A `pattern = value` is being prepared: its names that have a value
    /// already are changed, not hidden.
    assigning: bool,
    /// The names of the program that the pattern being prepared changes,
    /// with the slot where it leaves their new value.
    global_binds: Vec<(Sym, u32)>,
    /// How many loops are around the code being prepared, in its function.
    loops: usize,
    /// For [`part`]: its mark, and how many names it gives back.
    part: Option<(Value, u32)>,
    half: Option<Half<'a>>,
}

impl<'a> Compiler<'a> {
    fn new(names: &Names, debug: bool, known: Known<'a>) -> Compiler<'a> {
        Compiler {
            funcs: Vec::new(),
            scope: Scope::default(),
            names: names.clone(),
            debug,
            known,
            values: None,
            global_sets: 0,
            assigning: false,
            global_binds: Vec::new(),
            loops: 0,
            part: None,
            half: None,
        }
    }

    /// What [`part`] gives for `value`: its mark, the value and the names.
    fn given_back(&self, value: Kind, span: Span) -> Kind {
        let (mark, count) = self.part.as_ref().expect("a part");
        let kinds = [Kind::Const(mark.clone()), value].into_iter().chain((0..*count).map(Kind::Local));
        Kind::List(kinds.map(|kind| Item::One(Node { kind, span })).collect())
    }

    /// Prepares a function that captures at least `captures` and sees the
    /// functions of its group, `siblings`.
    fn func(&mut self, def: &FnDef, self_name: Option<Sym>, captures: Vec<(Capture, Sym)>, siblings: Vec<(Sym, u32)>) -> FnCode {
        let arity = def.arity;
        let outer = self.scope.clone();
        let loops = std::mem::take(&mut self.loops);
        let half = self.half.take();
        let self_slot = self_name.map(|_| arity as u32);
        let first_free = arity as u32 + u32::from(self_slot.is_some());
        let mut f = Func::new(first_free);
        f.self_slot = self_slot;
        (f.captures, f.capture_names) = captures.into_iter().unzip();
        f.siblings = siblings;
        self.funcs.push(f);
        let mut clauses = Vec::with_capacity(def.clauses.len());
        for clause in &def.clauses {
            let f = self.funcs.last_mut().unwrap();
            f.names.clear();
            f.next = first_free;
            self.scope = outer.clone();
            // The function sees itself first: its parameters may hide it.
            if let (Some(name), Some(slot)) = (self_name, self_slot) {
                self.bind(name, slot);
            }
            let mut tests = Vec::new();
            let mut defaults = Vec::with_capacity(clause.defaults.len());
            let given = clause.params.len() - clause.defaults.len();
            for (i, p) in clause.params.iter().enumerate() {
                // A default value sees the parameters before it.
                if i >= given {
                    defaults.push(self.expr(&clause.defaults[i - given]));
                }
                match &p.kind {
                    PatKind::Bind(s) => self.bind(*s, i as u32),
                    _ => match self.pattern(p) {
                        Pat::Any => {}
                        pat => tests.push((i, pat)),
                    },
                }
            }
            let guard = clause.guard.as_ref().map(|g| self.expr(g));
            let body = match half {
                Some(half) => self.half(half, clause, arity),
                None => {
                    let body = self.expr(&clause.body);
                    self.stop(body, clause.body.span)
                }
            };
            clauses.push(ClauseCode { tests, defaults, guard, body });
        }
        let f = self.funcs.pop().unwrap();
        self.scope = outer;
        self.loops = loops;
        let simple = matches!(def.clauses.as_slice(), [c] if c.guard.is_none()
            && c.params.iter().all(|p| matches!(p.kind, PatKind::Bind(_) | PatKind::Wildcard)));
        let self_slot = if f.self_used { self_slot } else { None };
        let (chunk, entries) = gen::function(f.max as usize, self_slot, simple, arity, &clauses, &f.changed);
        FnCode { arity, entries, self_slot, captures: f.captures, capture_names: f.capture_names, simple, chunk }
    }

    /// The body of one of the functions of an `async fn`.
    fn half(&mut self, half: Half, clause: &ast::Clause, arity: usize) -> Node {
        let span = clause.body.span;
        let Half::Call(start, name) = half else {
            let body = match &clause.body.kind {
                // The call has checked what it `requires`.
                ExprKind::Block(stmts) => {
                    let first = stmts.iter().position(|s| !requires(s)).unwrap_or(stmts.len());
                    Node { kind: self.body(&stmts[first..], span), span }
                }
                _ => self.expr(&clause.body),
            };
            return self.stop(body, span);
        };
        let requires = ast::promises(&clause.body).filter(|p| p.kind == PromiseKind::Requires);
        let checks = requires.map(|p| Stmt::Expr(self.promise(p))).collect();
        let node = |kind| Node { kind, span: clause.span };
        let args = (0..arity as u32).map(|i| Item::One(node(Kind::Local(i)))).collect();
        let callee = Kind::Global(start, self.scope.clone(), true);
        let call = Kind::Call(Box::new(node(callee)), vec![node(Kind::Const(Value::text(name))), node(Kind::List(args))]);
        node(Kind::Block(checks, Some(Box::new(node(call)))))
    }

    fn current(&mut self) -> &mut Func {
        self.funcs.last_mut().unwrap()
    }

    fn new_slot(&mut self) -> u32 {
        let f = self.current();
        let slot = f.next;
        f.next += 1;
        f.max = f.max.max(f.next);
        slot
    }

    fn bind(&mut self, sym: Sym, slot: u32) {
        self.current().names.push((sym, Loc::Local(slot)));
        self.scope = self.scope.push(sym);
    }

    /// Where the names bound from now on will be forgotten.
    fn mark(&mut self) -> (usize, u32, Scope) {
        let f = self.current();
        (f.names.len(), f.next, self.scope.clone())
    }

    fn restore(&mut self, (names, next, scope): (usize, u32, Scope)) {
        let f = self.current();
        f.names.truncate(names);
        f.next = next;
        self.scope = scope;
    }

    /// Finds a local name in the function at `level`, capturing it from the
    /// enclosing functions if needed.
    fn resolve(&mut self, level: usize, sym: Sym) -> Option<Loc> {
        let f = &mut self.funcs[level];
        if let Some(&(_, loc)) = f.names.iter().rev().find(|(s, _)| *s == sym) {
            if f.self_slot.is_some_and(|slot| loc == Loc::Local(slot)) {
                f.self_used = true;
            }
            return Some(loc);
        }
        if let Some(&(_, i)) = f.siblings.iter().rev().find(|(s, _)| *s == sym) {
            return Some(Loc::Sibling(i));
        }
        if level == 0 {
            return None;
        }
        let capture = match self.resolve(level - 1, sym)? {
            Loc::Local(slot) => Capture::Local(slot),
            Loc::Captured(i) => Capture::Captured(i),
            Loc::Sibling(i) => Capture::Sibling(i),
        };
        let f = &mut self.funcs[level];
        let i = match f.captures.iter().position(|c| *c == capture) {
            Some(i) => i,
            None => {
                f.captures.push(capture);
                f.capture_names.push(sym);
                f.captures.len() - 1
            }
        };
        Some(Loc::Captured(i as u32))
    }

    fn name(&mut self, sym: Sym) -> Kind {
        match self.resolve(self.funcs.len() - 1, sym) {
            Some(Loc::Local(slot)) => Kind::Local(slot),
            Some(Loc::Captured(i)) => Kind::Captured(i),
            Some(Loc::Sibling(i)) => Kind::Sibling(i),
            None => {
                let stored = self.names.get(&sym).copied().unwrap_or(sym);
                Kind::Global(stored, self.scope.clone(), (self.known)(stored))
            }
        }
    }

    fn pattern(&mut self, p: &Pattern) -> Pat {
        match &p.kind {
            PatKind::Wildcard => Pat::Any,
            PatKind::Bind(s) => Pat::Bind(self.bind_slot(*s)),
            PatKind::Unit => Pat::Unit,
            PatKind::Bool(b) => Pat::Bool(*b),
            PatKind::Int(n) => Pat::Int(*n),
            PatKind::Big(n) => Pat::Big(n.clone()),
            PatKind::Float(f) => Pat::Float(*f),
            PatKind::Text(t) => Pat::Text(t.clone()),
            PatKind::Symbol(s) => Pat::Symbol(*s),
            PatKind::Range(lo, hi) => Pat::Range(*lo, *hi),
            PatKind::Prefix(t, rest) => Pat::Prefix(t.clone(), Box::new(self.pattern(rest))),
            PatKind::Ctor(name, ps) => {
                Pat::Ctor(self.names.get(name).copied().unwrap_or(*name), ps.iter().map(|p| self.pattern(p)).collect())
            }
            PatKind::List(ps, rest) => {
                let items = ps.iter().map(|p| self.pattern(p)).collect();
                let rest = rest.map(|r| r.map(|(s, _)| self.bind_slot(s)));
                Pat::List(items, rest)
            }
            PatKind::Record(fields) => Pat::Record(fields.iter().map(|(k, p)| (key(k), self.pattern(p))).collect()),
            PatKind::Or(alts) => Pat::Or(alts.iter().map(|p| self.pattern(p)).collect()),
        }
    }

    /// The slot of a name that a pattern gives: a new one, or, in `pattern =
    /// value`, the slot of a name that already has a value.
    fn bind_slot(&mut self, s: Sym) -> u32 {
        if self.assigning {
            match self.target(s) {
                Target::Local(slot) => {
                    self.current().changed.push(slot);
                    return slot;
                }
                Target::Global => {
                    // The value goes through a slot of its own.
                    let slot = self.new_slot();
                    self.global_binds.push((s, slot));
                    self.global_sets += 1;
                    return slot;
                }
                Target::New => {}
            }
        }
        let slot = self.new_slot();
        self.bind(s, slot);
        slot
    }

    /// What `name = value` does here: it changes a name of the running
    /// function (not the function itself, nor what a closure captured), a
    /// name of the program in the code of the top level, or makes a new name.
    fn target(&self, s: Sym) -> Target {
        let f = self.funcs.last().expect("a function being prepared");
        match f.names.iter().rev().find(|(name, _)| *name == s) {
            Some(&(_, Loc::Local(slot))) if f.self_slot != Some(slot) && slot >= f.kept => Target::Local(slot),
            Some(_) => Target::New,
            None => match self.values {
                Some(values) if self.funcs.len() == 1 && values(self.names.get(&s).copied().unwrap_or(s)) => Target::Global,
                _ => Target::New,
            },
        }
    }

    /// A loop runs in the frame of its function: its hidden values and its
    /// names take slots that the rest of the function does not use.
    fn for_loop(&mut self, list: &Expr, body: &Expr) -> Kind {
        let ExprKind::Lambda(def) = &body.kind else { unreachable!("the body of a `for` is written as a function") };
        let clause = &def.clauses[0];
        let mark = self.mark();
        // The slots of the loop are taken before the list is prepared: it is
        // computed right into the first one, so the names of its own blocks
        // and cases must have other slots.
        let (slot, index) = (self.new_slot(), self.new_slot());
        let items = self.expr(list);
        let list = slot;
        let pats = clause.params.iter().map(|p| self.pattern(p)).collect();
        self.loops += 1;
        let body = self.expr(&clause.body);
        self.loops -= 1;
        let body = self.stop(body, clause.body.span);
        self.restore(mark);
        let after = self.invariants(&clause.body);
        Kind::For(Box::new(ForLoop { items, list, index, pats, body, after, head: clause.span }))
    }

    /// The `invariant`s of the body of a loop, prepared for its end.
    fn invariants(&mut self, body: &Expr) -> Vec<Node> {
        ast::promises(body).filter(|p| p.kind == PromiseKind::Invariant).map(|p| self.promise(p)).collect()
    }

    /// `requires n > 0`: the condition, and the names whose values are shown
    /// when it is false.
    fn promise(&mut self, p: &ast::Promise) -> Node {
        let cond = p.written();
        let mut names = Vec::new();
        used_names(cond, &mut names);
        let mut shown = Vec::new();
        for s in names {
            match self.resolve(self.funcs.len() - 1, s) {
                Some(Loc::Local(slot)) => shown.push((s, Shown::Local(slot))),
                Some(Loc::Captured(i)) => shown.push((s, Shown::Captured(i))),
                Some(Loc::Sibling(_)) => {}
                None => shown.push((s, Shown::Global(self.names.get(&s).copied().unwrap_or(s)))),
            }
        }
        let cond = self.expr(cond);
        Node { kind: Kind::Promise(Rc::new(Promise { kind: p.kind, cond, shown })), span: p.at }
    }

    fn body(&mut self, stmts: &[AstStmt], span: Span) -> Kind {
        if stmts.iter().any(|s| ensures(s).is_some()) {
            self.ensured(stmts, span)
        } else {
            self.block(stmts)
        }
    }

    /// The statements of a body with at least one `ensures`: these are
    /// prepared first, where the parameters are those of the call.
    fn ensured(&mut self, stmts: &[AstStmt], span: Span) -> Kind {
        let ensures: Vec<&ast::Promise> = stmts.iter().filter_map(ensures).collect();
        let mut names = Vec::new();
        ensures.iter().for_each(|p| used_names(p.written(), &mut names));
        names.retain(|s| &*s.name() != "result");
        let (bound, _, scope) = self.mark();
        let mut kept = Vec::new();
        for s in names {
            if let Some(Loc::Local(from)) = self.resolve(self.funcs.len() - 1, s) {
                let slot = self.new_slot();
                kept.push((slot, from));
                self.bind(s, slot);
            }
        }
        let result = self.new_slot();
        self.bind(Sym::new("result"), result);
        let mut checks = Vec::new();
        for p in ensures {
            self.stop_before(&mut checks, p.written().span);
            checks.push(Stmt::Expr(self.promise(p)));
        }
        // The names are forgotten, their slots stay taken.
        self.current().names.truncate(bound);
        self.scope = scope;
        let body = Node { kind: self.block(stmts), span };
        Kind::Ensured(Box::new(Ensured { kept, result, body, checks }))
    }

    fn boxed(&mut self, e: &Expr) -> Box<Node> {
        Box::new(self.expr(e))
    }

    fn exprs(&mut self, es: &[Expr]) -> Vec<Node> {
        es.iter().map(|e| self.expr(e)).collect()
    }

    fn expr(&mut self, e: &Expr) -> Node {
        let kind = match &e.kind {
            ExprKind::Unit => Kind::Const(Value::Unit),
            ExprKind::Bool(b) => Kind::Const(Value::Bool(*b)),
            ExprKind::Int(n) => Kind::Const(Value::Int(*n)),
            ExprKind::Big(n) => Kind::Const(Value::Big(n.clone())),
            ExprKind::Float(f) => Kind::Const(Value::Float(*f)),
            ExprKind::Text(s) => Kind::Const(Value::Text(s.into())),
            ExprKind::Symbol(s) => Kind::Const(Value::Symbol(*s)),
            ExprKind::Template(parts) => Kind::Template(
                parts
                    .iter()
                    .map(|p| match p {
                        TemplatePart::Lit(l) => Part::Lit(l.clone()),
                        TemplatePart::Expr(x) => Part::Expr(self.expr(x)),
                    })
                    .collect(),
            ),
            ExprKind::Var(s) | ExprKind::Ctor(s) => self.name(*s),
            ExprKind::List(items) => Kind::List(
                items
                    .iter()
                    .map(|it| match it {
                        ListItem::One(x) => Item::One(self.expr(x)),
                        ListItem::Spread(x) => Item::Spread(self.expr(x)),
                    })
                    .collect(),
            ),
            ExprKind::Record(items) => {
                let mut keys: Vec<Rc<str>> = Vec::with_capacity(items.len());
                for it in items {
                    match it {
                        RecordItem::Field(k, ..) if !keys.contains(k) => keys.push(key(k)),
                        _ => break,
                    }
                }
                if keys.len() == items.len() {
                    let values = items
                        .iter()
                        .map(|it| match it {
                            RecordItem::Field(_, _, x) | RecordItem::Spread(x) => self.expr(x),
                        })
                        .collect();
                    Kind::NewRecord(Rc::new(Shape::new(keys)), values)
                } else {
                    Kind::Record(
                        items
                            .iter()
                            .map(|it| match it {
                                RecordItem::Field(k, _, x) => Field::Field(key(k), self.expr(x)),
                                RecordItem::Spread(x) => Field::Spread(self.expr(x)),
                            })
                            .collect(),
                    )
                }
            }
            ExprKind::Lambda(def) => Kind::Lambda(def.clone(), Rc::new(self.func(def, None, Vec::new(), Vec::new()))),
            ExprKind::Call(callee, args) => {
                let callee = self.boxed(callee);
                match callee.kind {
                    Kind::Sibling(i) => Kind::SiblingCall(i, self.exprs(args)),
                    _ => {
                        let sets = self.global_sets;
                        let args = self.exprs(args);
                        let mut callee = callee;
                        // An argument changes a name of the program: the
                        // function is read before it, not at the call.
                        if let (Kind::Global(_, _, known), true) = (&mut callee.kind, self.global_sets > sets) {
                            *known = false;
                        }
                        Kind::Call(callee, args)
                    }
                }
            }
            ExprKind::Method(recv, name, args, name_span) => {
                let recv = self.expr(recv);
                let func = Node { kind: self.name(*name), span: *name_span };
                let args = self.exprs(args);
                Kind::Method(Box::new(Method { recv, name: *name, key: name.name(), func, args, name_span: *name_span }))
            }
            ExprKind::Field(obj, name, span) => {
                let obj = self.boxed(obj);
                let func = Node { kind: self.name(Sym::new(name)), span: *span };
                Kind::Field(obj, key(name), *span, Box::new(func))
            }
            ExprKind::Index(obj, idx) => Kind::Index(self.boxed(obj), self.boxed(idx)),
            ExprKind::Unary(op, x) => Kind::Unary(*op, self.boxed(x)),
            ExprKind::Binary(op @ (BinOp::And | BinOp::Or), l, r, _) => Kind::Logic(*op, self.boxed(l), self.boxed(r)),
            ExprKind::Binary(op, l, r, span) => Kind::Binary(*op, self.boxed(l), self.boxed(r), *span),
            ExprKind::If(c, a, b) => {
                let c = self.boxed(c);
                let then = self.expr(a);
                let then = self.stop(then, a.span);
                let other = self.expr(b);
                let other = self.stop(other, b.span);
                Kind::If(c, Box::new(then), Box::new(other))
            }
            // `each(xs fn(x) ... end)`, with the built-in `each` whatever the
            // program calls `each`; its messages (a wrong kind of value) are
            // about `for`, and point at what it goes through.
            ExprKind::For(list, body) => self.for_loop(list, body),
            ExprKind::While(cond, body) => {
                let cond = self.boxed(cond);
                self.loops += 1;
                let node = self.expr(body);
                self.loops -= 1;
                let node = self.stop(node, body.span);
                let after = self.invariants(body);
                Kind::While(cond, Box::new(node), after)
            }
            ExprKind::Return(x) => Kind::Return(self.boxed(x)),
            // In a part of the body of a loop: the loop is not in this code.
            ExprKind::Break | ExprKind::Continue if self.loops == 0 && self.part.is_some() => {
                let word = if matches!(e.kind, ExprKind::Break) { BREAK } else { CONTINUE };
                let list = self.given_back(Kind::Const(Value::Symbol(Sym::new(word))), e.span);
                Kind::Return(Box::new(Node { kind: list, span: e.span }))
            }
            // Outside of a loop, which is an error said before.
            ExprKind::Break | ExprKind::Continue if self.loops == 0 => Kind::Const(Value::Unit),
            ExprKind::Break => Kind::Break,
            ExprKind::Continue => Kind::Continue,
            ExprKind::Change(c) => {
                let from = self.expr(&c.from);
                let path = c
                    .path
                    .iter()
                    .map(|s| match s {
                        ast::Step::Field(k, at) => Step::Field(key(k), *at),
                        ast::Step::Index(i, at) => Step::Index(self.expr(i), *at),
                    })
                    .collect();
                Kind::Change(Box::new(Change { from, path, op: c.op, value: self.expr(&c.value) }))
            }
            ExprKind::Match(subject, arms) => {
                let subject = self.boxed(subject);
                let arms = arms
                    .iter()
                    .map(|arm| {
                        let mark = self.mark();
                        let pat = self.pattern(&arm.pat);
                        let guard = arm.guard.as_ref().map(|g| self.expr(g));
                        let body = self.expr(&arm.body);
                        let body = self.stop(body, arm.body.span);
                        self.restore(mark);
                        Arm { pat, guard, body }
                    })
                    .collect();
                Kind::Match(subject, arms)
            }
            ExprKind::Promise(p) => return self.promise(p),
            ExprKind::Block(stmts) => self.body(stmts, e.span),
            ExprKind::Try(x) => Kind::Try(self.boxed(x)),
            ExprKind::Range(a, b) => Kind::Range(self.boxed(a), self.boxed(b)),
        };
        Node { kind, span: e.span }
    }

    /// With `debug`, a place where the debugger may pause before `node`
    /// runs, shown at `at` (a body, a branch): `{ stop; node }`. A block
    /// pauses at its own statements instead.
    fn stop(&self, node: Node, at: Span) -> Node {
        if !self.debug || matches!(node.kind, Kind::Block(..) | Kind::Ensured(_)) {
            return node;
        }
        let span = node.span;
        Node { kind: Kind::Block(vec![self.stop_here(at)], Some(Box::new(node))), span }
    }

    /// With `debug`, adds to the statements of a block a place where the
    /// debugger may pause before the next one.
    fn stop_before(&self, out: &mut Vec<Stmt>, at: Span) {
        if self.debug {
            out.push(self.stop_here(at));
        }
    }

    /// A place where the debugger may pause, with the local names visible now.
    fn stop_here(&self, at: Span) -> Stmt {
        let f = self.funcs.last().expect("a function being prepared");
        let mut names: Vec<(Sym, u32)> = Vec::new();
        for &(sym, loc) in &f.names {
            // The function itself is not one of its values.
            let Loc::Local(slot) = loc else { continue };
            if f.self_slot == Some(slot) {
                continue;
            }
            names.retain(|(s, _)| *s != sym);
            names.push((sym, slot));
        }
        Stmt::Stop(Rc::new(StopInfo { names, file_names: self.names.clone() }), at)
    }

    fn block(&mut self, stmts: &[AstStmt]) -> Kind {
        let mark = self.mark();
        let mut out = Vec::with_capacity(stmts.len());
        let mut last = None;
        for (i, s) in stmts.iter().enumerate() {
            match s {
                // Checked at the end (see `ensured`).
                _ if ensures(s).is_some() => {}
                // Functions written one after the other see each other.
                AstStmt::Fn(_) if i > 0 && matches!(stmts[i - 1], AstStmt::Fn(_)) => {}
                AstStmt::Fn(_) if matches!(stmts.get(i + 1), Some(AstStmt::Fn(_))) => {
                    let defs: Vec<&Rc<FnDef>> =
                        stmts[i..].iter().map_while(|s| if let AstStmt::Fn(d) = s { Some(d) } else { None }).collect();
                    out.push(self.group(&defs));
                }
                AstStmt::Let(p, x) => match (&p.kind, &x.kind) {
                    // `name = fn(...) = ...` can call itself by its name. (A
                    // name that already has a value is read as it was, like
                    // in any other new value.)
                    (PatKind::Bind(name), ExprKind::Lambda(def)) if self.target(*name) == Target::New => {
                        let code = self.func(def, Some(*name), Vec::new(), Vec::new());
                        let slot = self.new_slot();
                        self.bind(*name, slot);
                        out.push(Stmt::Fn(slot, def.clone(), Rc::new(code)));
                    }
                    (PatKind::Bind(name), _) if self.target(*name) != Target::New => {
                        self.stop_before(&mut out, p.span.to(x.span));
                        let target = self.target(*name);
                        let value = self.expr(x);
                        out.push(match target {
                            Target::Local(slot) => {
                                self.current().changed.push(slot);
                                Stmt::Assign(slot, value)
                            }
                            _ => {
                                self.global_sets += 1;
                                Stmt::SetGlobal(self.names.get(name).copied().unwrap_or(*name), value)
                            }
                        });
                    }
                    (PatKind::Bind(name), _) => {
                        self.stop_before(&mut out, p.span.to(x.span));
                        // The slot is taken before the value is prepared: the
                        // value is computed right into it, so the names of the
                        // value's own blocks and cases must have other slots.
                        let slot = self.new_slot();
                        let value = self.expr(x);
                        self.bind(*name, slot);
                        out.push(Stmt::Set(slot, value));
                    }
                    _ => {
                        self.stop_before(&mut out, p.span.to(x.span));
                        let value = self.expr(x);
                        self.assigning = true;
                        let pat = self.pattern(p);
                        self.assigning = false;
                        out.push(Stmt::Let(pat, value, p.span));
                        for (name, slot) in std::mem::take(&mut self.global_binds) {
                            let value = Node { kind: Kind::Local(slot), span: p.span };
                            out.push(Stmt::SetGlobal(self.names.get(&name).copied().unwrap_or(name), value));
                        }
                    }
                },
                AstStmt::Expr(x) if i + 1 == stmts.len() => {
                    self.stop_before(&mut out, x.span);
                    last = Some(self.boxed(x));
                }
                AstStmt::Expr(x) => {
                    self.stop_before(&mut out, x.span);
                    out.push(Stmt::Expr(self.expr(x)));
                }
                AstStmt::Fn(def) => {
                    let code = self.func(def, def.name, Vec::new(), Vec::new());
                    if let Some(name) = def.name {
                        let slot = self.new_slot();
                        self.bind(name, slot);
                        out.push(Stmt::Fn(slot, def.clone(), Rc::new(code)));
                    }
                }
            }
        }
        self.restore(mark);
        Kind::Block(out, last)
    }

    /// Prepares functions written one after the other in a block: each one
    /// sees the others, and they all capture the same values.
    fn group(&mut self, defs: &[&Rc<FnDef>]) -> Stmt {
        let names: Vec<(Sym, u32)> = defs.iter().enumerate().filter_map(|(i, d)| Some((d.name?, i as u32))).collect();
        let outer = self.scope.clone();
        for &(name, _) in &names {
            self.scope = self.scope.push(name);
        }
        // Each function starts from the values the previous ones capture, so
        // the positions of these values are the same in all of them.
        let mut captures = Vec::new();
        let mut codes = Vec::with_capacity(defs.len());
        for def in defs {
            // Each one sees itself as a function of the group too (behind its
            // parameters): calling it then makes no new closure.
            let code = self.func(def, None, captures, names.clone());
            captures = code.captures.iter().copied().zip(code.capture_names.iter().copied()).collect();
            codes.push(code);
        }
        let (captures, capture_names): (Vec<Capture>, Vec<Sym>) = captures.into_iter().unzip();
        self.scope = outer;
        let group: Rc<[Sibling]> = defs
            .iter()
            .zip(codes)
            .map(|(def, mut code)| {
                code.captures = captures.clone();
                code.capture_names = capture_names.clone();
                Sibling { def: Rc::clone(def), code: Rc::new(code) }
            })
            .collect();
        let mut slots = Vec::with_capacity(names.len());
        for &(name, i) in &names {
            let slot = self.new_slot();
            self.bind(name, slot);
            slots.push((slot, i));
        }
        Stmt::Group(slots, group)
    }
}
