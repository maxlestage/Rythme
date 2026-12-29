//! The HIR: the syntax tree with its names resolved, and the types that are
//! certain. `docs/architecture/COMPILER.md` tells its choices.

use std::rc::Rc;

use crate::syntax::{BigInt, BinOp, FnDef, Num, PromiseKind, Span, Sym, Ty, UnOp};

/// A number for each function, local name and name of the program.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FnId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct LocalId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct GlobalId(pub u32);

/// A file.
#[derive(Default)]
pub struct Module {
    /// All its functions, those written in others too.
    pub fns: Vec<Function>,
    /// The names of the program that it reads or gives.
    pub globals: Vec<Global>,
    /// The functions of its top level: they exist before its first line runs.
    pub defs: Vec<(GlobalId, FnId)>,
    /// Its lines outside of any function. Each one is on its own: they share
    /// only names of the program.
    pub top: Vec<Code>,
    pub types: Vec<TypeDef>,
    pub tests: Vec<(Rc<str>, Code)>,
}

#[derive(Clone)]
pub struct Global {
    /// The name as the interpreter stores it (`#3.area`, see `Sym::stored`).
    pub stored: Sym,
    pub is: Is,
    /// It has a value before the first line of the file runs.
    pub before: bool,
}

/// What a name of the program surely is, always.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Is {
    /// Nothing is sure: its value is read when it is used.
    Value,
    /// A function of this file that nothing replaces, and not an `async fn`.
    Fn(FnId),
    /// A function of the language that nothing replaces.
    Native(Native),
}

/// A function of the language: its place in the table, and how many arguments
/// it takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Native {
    pub at: u32,
    pub min: u32,
    pub max: u32,
}

/// `type Shape = Circle(r) | ...`, its names as the interpreter stores them.
#[derive(Clone)]
pub struct TypeDef {
    pub name: Sym,
    /// The constructors and their fields.
    pub variants: Vec<(Sym, Vec<Sym>)>,
    /// The condition that the fields of each value keep, after `where`.
    pub rule: Option<FnId>,
}

/// Code outside of any function: a line of the file, a test.
pub struct Code {
    pub locals: Vec<Local>,
    pub body: Expr,
    /// Where a `?` that nothing receives is shown.
    pub span: Span,
}

pub struct Function {
    pub name: Option<Sym>,
    pub arity: u32,
    /// The parameters first, then the other names, once each.
    pub locals: Vec<Local>,
    /// What it takes from the function around it, and its name here.
    pub captures: Vec<(Taken, LocalId)>,
    /// The local functions written one after the other, this one included:
    /// they see each other and take the same values. Alone when it only sees
    /// itself; empty at the top level.
    pub group: Vec<FnId>,
    /// The default values of the last parameters, each computed by the calls
    /// that do not give it.
    pub defaults: Vec<Expr>,
    pub clauses: Vec<Clause>,
    pub span: Span,
    /// The definition as written: its text, its documentation, `async`.
    pub def: Rc<FnDef>,
}

impl Function {
    /// Can it be called with `n` arguments?
    pub fn takes(&self, n: usize) -> bool {
        let (min, max) = self.arities();
        (min as usize..=max as usize).contains(&n)
    }

    /// The fewest and the most arguments that a call gives.
    pub fn arities(&self) -> (u32, u32) {
        (self.arity - self.defaults.len() as u32, self.arity)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Taken {
    Local(LocalId),
    /// A function of the group of the function around.
    Sibling(FnId),
}

pub struct Local {
    pub name: Option<Sym>,
    /// What is certain of all its values; `Ty::Any` otherwise.
    pub ty: Ty,
    pub span: Span,
}

pub struct Clause {
    pub params: Vec<Pat>,
    pub guard: Option<Expr>,
    pub body: Expr,
}

pub struct Expr {
    pub kind: Kind,
    /// What is certain; `Ty::Never` when it never gives a value (`return x`).
    pub ty: Ty,
    pub span: Span,
}

pub enum Kind {
    Const(Const),
    Local(LocalId),
    /// A function of the running function's group (`Function::group`).
    Sibling(FnId),
    /// `true`: it surely has a value here (otherwise E003).
    Global(GlobalId, bool),
    /// A function written here, with the values it takes.
    Closure(FnId),
    Unary(UnOp, Box<Expr>),
    /// Every operator, `and` and `or` too; the span is the operator's.
    Binary(BinOp, Box<Expr>, Box<Expr>, Span),
    /// `a..b`.
    Range(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    /// `x.f(a)`: the field `f` of the record `x`, or the function `f`.
    Method(Box<Expr>, Name, Vec<Expr>),
    /// `x.f`: the field, or `f(x)`.
    Field(Box<Expr>, Name),
    Index(Box<Expr>, Box<Expr>),
    List(Vec<Item>),
    /// The fields, `None` for `..r`.
    Record(Vec<(Option<Sym>, Expr)>),
    Text(Vec<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Match(Box<Expr>, Vec<Arm>),
    Block(Vec<Expr>),
    /// `name = value`: the AST does not say whether the name is new.
    New(LocalId, Box<Expr>),
    Set(LocalId, Box<Expr>),
    SetGlobal(GlobalId, Box<Expr>),
    /// `[a b] = value`; the span is the pattern's (E006).
    Take(Pat, Box<Expr>, Span),
    /// `head`: the `for` and its names, for messages. `after`: its
    /// `invariant`s, once there are no more elements.
    For {
        pats: Vec<Pat>,
        items: Box<Expr>,
        body: Box<Expr>,
        after: Vec<Expr>,
        head: Span,
    },
    /// The condition, the body, then its `invariant`s when the condition is false.
    While(Box<Expr>, Box<Expr>, Vec<Expr>),
    /// `requires n > 0`: gives `()`, or E029. The span is the condition's.
    Promise(Box<Promise>),
    /// The body of a function with an `ensures`: only there.
    Ensured(Box<Ensured>),
    Try(Box<Expr>),
    Return(Box<Expr>),
    /// `break` and `continue`, of the loop around.
    Break,
    Continue,
    /// `grid[y].x += 1` gives to `grid` the value of this: `from`, a name,
    /// with another value at the end of `path`. The name is read first, then
    /// the indices run, then `value`.
    Change {
        from: Box<Expr>,
        path: Vec<Step<Expr>>,
        op: Option<(BinOp, Span)>,
        value: Box<Expr>,
    },
}

pub struct Promise {
    pub kind: PromiseKind,
    pub cond: Expr,
    /// The names that the condition reads, and their values: the message
    /// shows them, but the functions and what has no value.
    pub shown: Vec<(Sym, Expr)>,
}

pub struct Ensured {
    pub body: Expr,
    /// What each result of the body receives, `return` too.
    pub result: LocalId,
    /// The promises about it. The parameters have the values of the call there.
    pub checks: Vec<Expr>,
}

/// A step to a part of a value.
#[derive(Clone)]
pub enum Step<T> {
    /// `.x`, and the place of `x`.
    Field(Sym, Span),
    /// `[i]`, the place of `i`, and the place from the name to `]`.
    Index(T, Span, Span),
}

/// The `f` of `x.f`: its name, its place, and what this name is here (`Local`,
/// `Sibling` or `Global`) when `x` has no such field.
pub struct Name {
    pub field: Sym,
    pub span: Span,
    pub func: Box<Expr>,
}

/// A value written in the code.
#[derive(Clone, Debug)]
pub enum Const {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Big(Rc<BigInt>),
    Text(Rc<str>),
    Symbol(Sym),
}

pub enum Item {
    One(Expr),
    Spread(Expr),
}

pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Expr,
}

pub enum Pat {
    Any,
    Bind(LocalId),
    Const(Const),
    /// `1..9`.
    Range(Num, Num),
    /// `"Mr " + name`.
    Prefix(Rc<str>, Box<Pat>),
    Ctor(Sym, Vec<Pat>),
    /// The elements, then the rest: none, `..`, or `..name`.
    List(Vec<Pat>, Option<Option<LocalId>>),
    Record(Vec<(Sym, Pat)>),
    Or(Vec<Pat>),
}

impl Pat {
    /// Calls `f` on each name that the pattern gives.
    pub fn each_name(&self, f: &mut dyn FnMut(LocalId)) {
        match self {
            Pat::Any | Pat::Const(_) | Pat::Range(..) => {}
            Pat::Bind(l) => f(*l),
            Pat::Prefix(_, p) => p.each_name(f),
            Pat::Ctor(_, ps) | Pat::Or(ps) => ps.iter().for_each(|p| p.each_name(f)),
            Pat::List(ps, rest) => {
                ps.iter().for_each(|p| p.each_name(f));
                if let Some(Some(l)) = rest {
                    f(*l);
                }
            }
            Pat::Record(fs) => fs.iter().for_each(|(_, p)| p.each_name(f)),
        }
    }
}

impl Expr {
    /// Calls `f` on each expression directly inside this one, in the order
    /// they run.
    pub fn each<'a>(&'a self, f: &mut dyn FnMut(&'a Expr)) {
        match &self.kind {
            Kind::Const(_) | Kind::Local(_) | Kind::Sibling(_) | Kind::Global(..) | Kind::Closure(_) | Kind::Break | Kind::Continue => {}
            Kind::Unary(_, a)
            | Kind::New(_, a)
            | Kind::Set(_, a)
            | Kind::SetGlobal(_, a)
            | Kind::Take(_, a, _)
            | Kind::Try(a)
            | Kind::Return(a) => f(a),
            Kind::Binary(_, a, b, _) | Kind::Range(a, b) | Kind::Index(a, b) => {
                f(a);
                f(b);
            }
            Kind::While(c, body, after) => {
                f(c);
                f(body);
                after.iter().for_each(f);
            }
            Kind::Promise(p) => {
                f(&p.cond);
                p.shown.iter().for_each(|(_, x)| f(x));
            }
            Kind::Ensured(e) => {
                f(&e.body);
                e.checks.iter().for_each(f);
            }
            Kind::Call(x, args) => {
                f(x);
                args.iter().for_each(f);
            }
            Kind::Method(x, name, args) => {
                f(x);
                f(&name.func);
                args.iter().for_each(f);
            }
            Kind::Field(x, name) => {
                f(x);
                f(&name.func);
            }
            Kind::List(items) => items.iter().for_each(|it| match it {
                Item::One(x) | Item::Spread(x) => f(x),
            }),
            Kind::Record(fields) => fields.iter().for_each(|(_, x)| f(x)),
            Kind::Text(xs) | Kind::Block(xs) => xs.iter().for_each(f),
            Kind::If(c, a, b) => {
                f(c);
                f(a);
                f(b);
            }
            Kind::Match(x, arms) => {
                f(x);
                for a in arms {
                    a.guard.iter().for_each(&mut *f);
                    f(&a.body);
                }
            }
            Kind::For { items, body, after, .. } => {
                f(items);
                f(body);
                after.iter().for_each(f);
            }
            Kind::Change { from, path, value, .. } => {
                f(from);
                path.iter().for_each(|s| {
                    if let Step::Index(i, ..) = s {
                        f(i);
                    }
                });
                f(value);
            }
        }
    }

    /// Calls `f` on each name of the program that gets a value here.
    pub fn each_global(&self, f: &mut dyn FnMut(GlobalId)) {
        if let Kind::SetGlobal(g, _) = &self.kind {
            f(*g);
        }
        self.each(&mut |x| x.each_global(f));
    }

    /// Calls `f` on each local name that gets a new value here.
    pub fn each_set(&self, f: &mut dyn FnMut(LocalId)) {
        match &self.kind {
            Kind::Set(l, _) => f(*l),
            Kind::Take(p, ..) => p.each_name(f),
            _ => {}
        }
        self.each(&mut |x| x.each_set(f));
    }
}
