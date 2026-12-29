//! The syntax tree of a Rythme program.

use std::rc::Rc;

use crate::bigint::BigInt;
use crate::source::Span;
use crate::symbol::Sym;

pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
    /// How many expressions are nested inside each other here, this one
    /// included (1 for a name or a number). The parser refuses code that is
    /// too deep, so that the passes that walk the tree never run out of stack.
    pub depth: u32,
    /// A name read as a value in `show [1 2]` or `show -1`, where a call
    /// without parentheses may start, only because the code gives this name a
    /// value at this other place (see `parser::command_at`): the checker
    /// warns when the name is not a value here (W011).
    pub value_elsewhere: Option<Span>,
}

/// Without `value_elsewhere`, a hint for the checker: `rythme fmt` compares
/// the trees of a program before and after (written `xs[0]`, `xs [0]` is the
/// same index).
impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Expr").field("kind", &self.kind).field("span", &self.span).field("depth", &self.depth).finish()
    }
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Expr {
        let depth = kind.inner_depth().saturating_add(1);
        Expr { kind, span, depth, value_elsewhere: None }
    }
}

impl ExprKind {
    /// The depth of the deepest expression directly inside this one.
    fn inner_depth(&self) -> u32 {
        fn deepest<'a>(exprs: impl Iterator<Item = &'a Expr>) -> u32 {
            exprs.map(|e| e.depth).max().unwrap_or(0)
        }
        fn clauses(def: &FnDef) -> u32 {
            deepest(def.clauses.iter().flat_map(|c| std::iter::once(&c.body).chain(c.guard.as_ref()).chain(&c.defaults)))
        }
        match self {
            ExprKind::Unit
            | ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Big(_)
            | ExprKind::Float(_)
            | ExprKind::Text(_)
            | ExprKind::Var(_)
            | ExprKind::Symbol(_)
            | ExprKind::Ctor(_)
            | ExprKind::Break
            | ExprKind::Continue => 0,
            ExprKind::Template(parts) => deepest(parts.iter().filter_map(|p| match p {
                TemplatePart::Expr(e) => Some(e),
                TemplatePart::Lit(_) => None,
            })),
            ExprKind::List(items) => deepest(items.iter().map(|it| match it {
                ListItem::One(e) | ListItem::Spread(e) => e,
            })),
            ExprKind::Record(items) => deepest(items.iter().map(|it| match it {
                RecordItem::Field(_, _, e) | RecordItem::Spread(e) => e,
            })),
            ExprKind::Lambda(def) => clauses(def),
            ExprKind::Call(f, args) | ExprKind::Method(f, _, args, _) => f.depth.max(deepest(args.iter())),
            ExprKind::Field(x, _, _) | ExprKind::Unary(_, x) | ExprKind::Try(x) | ExprKind::Return(x) => x.depth,
            ExprKind::Index(a, b) | ExprKind::Binary(_, a, b, _) | ExprKind::Range(a, b) => a.depth.max(b.depth),
            ExprKind::If(c, a, b) => c.depth.max(a.depth).max(b.depth),
            ExprKind::For(xs, body) | ExprKind::While(xs, body) => xs.depth.max(body.depth),
            ExprKind::Match(subject, arms) => {
                subject.depth.max(deepest(arms.iter().flat_map(|a| std::iter::once(&a.body).chain(a.guard.as_ref()))))
            }
            ExprKind::Change(c) => c.inner().map(|e| e.depth).max().unwrap_or(0),
            ExprKind::Promise(p) => p.cond.depth,
            ExprKind::Block(stmts) => stmts
                .iter()
                .map(|s| match s {
                    Stmt::Let(_, e) | Stmt::Expr(e) => e.depth,
                    Stmt::Fn(def) => clauses(def),
                })
                .max()
                .unwrap_or(0),
        }
    }
}

#[derive(Debug)]
pub enum ExprKind {
    Unit,
    Bool(bool),
    Int(i64),
    /// A whole number too large for 64 bits.
    Big(Rc<BigInt>),
    Float(f64),
    Text(Rc<str>),
    /// `:ok`: a symbol, a value that is only its name.
    Symbol(Sym),
    /// A text with `{expressions}` inside.
    Template(Vec<TemplatePart>),
    Var(Sym),
    /// An uppercase name: a constructor (`Some`, `Circle`) or a value like `None`.
    Ctor(Sym),
    List(Vec<ListItem>),
    Record(Vec<RecordItem>),
    Lambda(Rc<FnDef>),
    Call(Box<Expr>, Vec<Expr>),
    /// `value.name(args)`: calls the field `name` of a record, or `name(value args)`.
    Method(Box<Expr>, Sym, Vec<Expr>, Span),
    Field(Box<Expr>, Rc<str>, Span),
    Index(Box<Expr>, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>, Span),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Match(Box<Expr>, Vec<Arm>),
    /// `for x in xs do ... end`: what it goes through, and the body as a
    /// function of the loop names (`fn(x) ... end`). It runs like
    /// `each(xs fn(x) ... end)`, with the built-in `each` even where a
    /// program gives that name to something else.
    For(Box<Expr>, Box<Expr>),
    /// `while condition do ... end`: the condition and the body, a block.
    While(Box<Expr>, Box<Expr>),
    /// `return value`: the running function gives `value` now (`return`
    /// alone gives `()`, written as a `Unit` with an empty span).
    Return(Box<Expr>),
    /// `break`, in the body of a loop: the loop around it ends.
    Break,
    /// `continue`: the loop around it goes on with its next turn.
    Continue,
    Block(Vec<Stmt>),
    /// What `p.x = 3` or `grid[y][x] += 1` gives to the name `p` or `grid`:
    /// the value of a `Stmt::Let` that gives it to this name.
    Change(Box<Change>),
    /// `requires n > 0`, on its line: it gives `()`, or stops the program
    /// when the condition is false. The parser puts promises only before the
    /// other lines of a function (`requires`, `ensures`) or of a loop
    /// (`invariant`).
    Promise(Box<Promise>),
    /// `expr?`
    Try(Box<Expr>),
    Range(Box<Expr>, Box<Expr>),
}

/// What a function or a loop promises, checked each time the program runs.
#[derive(Debug)]
pub struct Promise {
    pub kind: PromiseKind,
    /// The condition. The one of `ensures` is a function of the result,
    /// `fn(result) = ...`: `result` has a meaning only there.
    pub cond: Expr,
    /// The place of the condition, with the parentheses around it.
    pub at: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromiseKind {
    /// What each call must give to the function.
    Requires,
    /// What the function promises about its result.
    Ensures,
    /// What stays true at each turn of a loop, and when it ends.
    Invariant,
}

impl PromiseKind {
    pub fn of(word: &str) -> Option<PromiseKind> {
        Some(match word {
            "requires" => PromiseKind::Requires,
            "ensures" => PromiseKind::Ensures,
            "invariant" => PromiseKind::Invariant,
            _ => return None,
        })
    }

    pub fn word(self) -> &'static str {
        match self {
            PromiseKind::Requires => "requires",
            PromiseKind::Ensures => "ensures",
            PromiseKind::Invariant => "invariant",
        }
    }
}

impl Promise {
    /// The condition as it is written, without the `fn(result) =` that the
    /// parser puts around the one of `ensures`.
    pub fn written(&self) -> &Expr {
        match &self.cond.kind {
            ExprKind::Lambda(def) if self.kind == PromiseKind::Ensures => &def.clauses[0].body,
            _ => &self.cond,
        }
    }
}

/// The promises before the other statements of a body.
pub fn promises(body: &Expr) -> impl Iterator<Item = &Promise> {
    let stmts: &[Stmt] = match &body.kind {
        ExprKind::Block(stmts) => stmts,
        _ => &[],
    };
    stmts.iter().map_while(|s| match s {
        Stmt::Expr(Expr { kind: ExprKind::Promise(p), .. }) => Some(&**p),
        _ => None,
    })
}

/// The function that stands for the `async fn` `def`, whose body is a function
/// of its own, stored as `body`: `fn name(#a0, #a1...) = #spawn("body" [#a0 #a1...])`.
/// `names`: `#spawn`, and what it receives for a value that the call does not
/// give. `read`: `#spawn` also receives the function itself, last.
pub fn async_starter(def: &Rc<FnDef>, body: Sym, names: (Sym, Sym), read: bool) -> Rc<FnDef> {
    let span = def.span;
    let params: Vec<Sym> = (0..def.arity).map(|i| Sym::new(&format!("#a{i}"))).collect();
    let var = |s: Sym| Expr::new(ExprKind::Var(s), span);
    let args = Expr::new(ExprKind::List(params.iter().map(|&p| ListItem::One(var(p))).collect()), span);
    let mut given = vec![Expr::new(ExprKind::Text(Rc::from(&*body.name())), span), args];
    given.extend(read.then(|| var(body)));
    let call = Expr::new(ExprKind::Call(Box::new(var(names.0)), given), span);
    // (It is not given to the task either.)
    let none = |d: &Expr| Expr::new(ExprKind::Symbol(names.1), d.span);
    let clause = Clause {
        params: params.iter().map(|&p| Pattern::new(PatKind::Bind(p), span)).collect(),
        defaults: def.defaults().iter().map(none).collect(),
        guard: None,
        body: call,
        span,
        ret: None,
    };
    Rc::new(FnDef { name: def.name, clauses: vec![Rc::new(clause)], arity: def.arity, doc: def.doc.clone(), span, is_async: true })
}

/// The code at `span`, on one line (`...` for a long one).
pub fn short_text(span: Span) -> String {
    let file = crate::source::get(span.file);
    let text = file.as_ref().and_then(|f| f.text.get(span.start as usize..span.end as usize));
    let short = text.filter(|t| !t.is_empty() && t.chars().count() <= 80 && !t.contains('\n'));
    short.unwrap_or("...").to_string()
}

/// The value of a name with another value for one of its parts: `{..p x: 3}`
/// for `p.x = 3`, `set_at(xs 0 9)` for `xs[0] = 9`.
#[derive(Debug)]
pub struct Change {
    /// The name, a `Var`: its value before.
    pub from: Expr,
    /// The way to the part, at least one step: `[y]`, then `[x]`.
    pub path: Vec<Step>,
    /// The operator of `+=`, and its place.
    pub op: Option<(BinOp, Span)>,
    pub value: Expr,
}

#[derive(Debug)]
pub enum Step {
    /// `.x`, and the place of `x`.
    Field(Rc<str>, Span),
    /// `[i]`, and the place of what it is a part of, with it: `grid[y][x]`.
    Index(Expr, Span),
}

impl Change {
    /// The expressions inside it, in the order they are computed.
    pub fn inner(&self) -> impl Iterator<Item = &Expr> {
        let indices = self.path.iter().filter_map(|s| match s {
            Step::Index(i, _) => Some(i),
            Step::Field(..) => None,
        });
        std::iter::once(&self.from).chain(indices).chain([&self.value])
    }

    /// The same, to change them.
    pub fn inner_mut(&mut self) -> impl Iterator<Item = &mut Expr> {
        let indices = self.path.iter_mut().filter_map(|s| match s {
            Step::Index(i, _) => Some(i),
            Step::Field(..) => None,
        });
        std::iter::once(&mut self.from).chain(indices).chain([&mut self.value])
    }

    /// The place of the part: `grid[y][x]`.
    pub fn target(&self) -> Span {
        match self.path.last() {
            Some(Step::Field(_, at) | Step::Index(_, at)) => self.from.span.to(*at),
            None => self.from.span,
        }
    }
}

#[derive(Debug)]
pub enum TemplatePart {
    Lit(Rc<str>),
    Expr(Expr),
}

#[derive(Debug)]
pub enum ListItem {
    One(Expr),
    Spread(Expr),
}

#[derive(Debug)]
pub enum RecordItem {
    Field(Rc<str>, Span, Expr),
    Spread(Expr),
}

#[derive(Debug)]
pub struct Arm {
    pub pat: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Debug)]
pub enum Stmt {
    Let(Pattern, Expr),
    Expr(Expr),
    Fn(Rc<FnDef>),
}

#[derive(Debug)]
pub struct FnDef {
    pub name: Option<Sym>,
    /// One per definition (`fn fib(0) = 0`, `fn fib(n) = ...`), tried in order.
    pub clauses: Vec<Rc<Clause>>,
    /// The number of its parameters, those with a default value too.
    pub arity: usize,
    pub doc: Option<Rc<str>>,
    pub span: Span,
    /// `async fn`: a call starts the function and gives a `Task` at once;
    /// `await` gives its result (see `crate::tasks`).
    pub is_async: bool,
}

impl FnDef {
    /// How many arguments a call must give: the others have a default value.
    pub fn min_arity(&self) -> usize {
        self.arity - self.defaults().len()
    }

    /// The fewest and the most arguments a call gives.
    pub fn arities(&self) -> (usize, usize) {
        (self.min_arity(), self.arity)
    }

    /// Can it be called with `n` arguments?
    pub fn takes(&self, n: usize) -> bool {
        (self.min_arity()..=self.arity).contains(&n)
    }

    /// The default values of the last parameters. (A function with several
    /// definitions has none.)
    pub fn defaults(&self) -> &[Expr] {
        match self.clauses.as_slice() {
            [c] => &c.defaults,
            _ => &[],
        }
    }

    /// The default value of parameter `i`, if it has one.
    pub fn default_of(&self, i: usize) -> Option<&Expr> {
        self.defaults().get(i.checked_sub(self.min_arity())?)
    }

    /// The default value of parameter `i`, as written in the code (`...` for
    /// a long one).
    pub fn default_text(&self, i: usize) -> Option<String> {
        let d = self.default_of(i)?;
        let file = crate::source::get(d.span.file);
        let text = file.as_ref().and_then(|f| f.text.get(d.span.start as usize..d.span.end as usize));
        let short = text.filter(|t| !t.is_empty() && t.chars().count() <= 40 && !t.contains('\n'));
        Some(short.unwrap_or("...").to_string())
    }

    /// The type written for parameter `i`, in the first definition that has one.
    pub fn param_type(&self, i: usize) -> Option<&Rc<TypeExpr>> {
        self.clauses.iter().find_map(|c| c.params.get(i).and_then(|p| p.ty.as_ref()))
    }

    /// The type written for the result, in the first definition that has one.
    pub fn ret_type(&self) -> Option<&Rc<TypeExpr>> {
        self.clauses.iter().find_map(|c| c.ret.as_ref())
    }

    /// `name(a b)`, built from the parameters of the first clause; with
    /// the types and the default values written in the code, if any:
    /// `area(w: Int, h: Int) -> Int`, `greet(name greeting = "Hello")`.
    pub fn signature(&self) -> String {
        let name = self.name.map(|n| n.name().to_string()).unwrap_or_else(|| "fn".to_string());
        let params = self.shown_params().join(" ");
        match self.ret_type() {
            Some(r) => format!("{name}({params}) -> {r}"),
            None => format!("{name}({params})"),
        }
    }

    /// What the function promises, as written: `requires n > 0`.
    pub fn promised(&self) -> Vec<String> {
        promises(&self.clauses[0].body).map(|p| format!("{} {}", p.kind.word(), short_text(p.at))).collect()
    }

    /// Each parameter as `signature` shows it: `n: Int = 2`.
    pub fn shown_params(&self) -> Vec<String> {
        self.clauses[0]
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let shown = match &p.kind {
                    PatKind::Bind(s) => s.name().to_string(),
                    // Use a name from another clause if one has it.
                    _ => self
                        .clauses
                        .iter()
                        .find_map(|c| match &c.params[i].kind {
                            PatKind::Bind(s) => Some(s.name().to_string()),
                            _ => None,
                        })
                        .unwrap_or_else(|| format!("arg{}", i + 1)),
                };
                let shown = match self.param_type(i) {
                    Some(t) => format!("{shown}: {t}"),
                    None => shown,
                };
                match self.default_text(i) {
                    Some(value) => format!("{shown} = {value}"),
                    None => shown,
                }
            })
            .collect()
    }
}

pub struct Clause {
    pub params: Vec<Pattern>,
    /// The default values of the last parameters (`fn f(a b = 1 c = 2)`:
    /// two), computed by each call that does not give them.
    pub defaults: Vec<Expr>,
    pub guard: Option<Expr>,
    pub body: Expr,
    /// From `fn` to the `=` (or the end of the line): the name, the
    /// parameters, the type of the result and the guard.
    pub span: Span,
    /// The type of the result, when it is written: `fn area(r) -> Float = ...`.
    pub ret: Option<Rc<TypeExpr>>,
}

/// Like a derived `Debug`, with the type of the result and the default values
/// only when they are written: the trees of other programs stay the same.
impl std::fmt::Debug for Clause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("Clause");
        d.field("params", &self.params).field("guard", &self.guard).field("body", &self.body).field("span", &self.span);
        if let Some(ret) = &self.ret {
            d.field("ret", ret);
        }
        if !self.defaults.is_empty() {
            d.field("defaults", &self.defaults);
        }
        d.finish()
    }
}

pub struct TypeDef {
    pub name: Sym,
    /// The type variables it takes, with where each is written:
    /// `type Tree(a) = ...`. Only the checker reads them.
    pub params: Vec<(Sym, Span)>,
    pub variants: Vec<VariantDef>,
    /// `where value >= 0`, after the only constructor of the type: the
    /// condition on its fields, a function of them, checked for each value made.
    pub rule: Option<Rc<FnDef>>,
    pub doc: Option<Rc<str>>,
    /// From `type` to its name.
    pub span: Span,
}

/// Like a derived `Debug`, with the parameters only when there are some:
/// the trees of programs without them stay the same.
impl std::fmt::Debug for TypeDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("TypeDef");
        d.field("name", &self.name);
        if !self.params.is_empty() {
            d.field("params", &self.params);
        }
        d.field("variants", &self.variants);
        if let Some(rule) = &self.rule {
            d.field("rule", rule);
        }
        d.field("doc", &self.doc).field("span", &self.span);
        d.finish()
    }
}

impl TypeDef {
    /// `Tree(a)` with its parameters, or `Shape`.
    pub fn header(&self) -> String {
        if self.params.is_empty() {
            return self.name.to_string();
        }
        let params: Vec<String> = self.params.iter().map(|(p, _)| p.to_string()).collect();
        format!("{}({})", self.name, params.join(" "))
    }

    /// `where value >= 0`, as written, for a type with a condition.
    pub fn where_text(&self) -> Option<String> {
        self.rule.as_ref().map(|r| rule_text(r))
    }
}

/// `where value >= 0`, for the condition of a type.
pub fn rule_text(rule: &FnDef) -> String {
    format!("where {}", short_text(rule.span))
}

pub struct VariantDef {
    pub name: Sym,
    pub fields: Vec<Sym>,
    pub span: Span,
    /// The type written for each field (`Circle(radius: Float)`), if any.
    pub types: Vec<Option<Rc<TypeExpr>>>,
}

/// Like a derived `Debug`, with the types of the fields only when some are
/// written: the trees of programs without written types stay the same.
impl std::fmt::Debug for VariantDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("VariantDef");
        d.field("name", &self.name).field("fields", &self.fields).field("span", &self.span);
        if self.types.iter().any(Option::is_some) {
            d.field("types", &self.types);
        }
        d.finish()
    }
}

impl VariantDef {
    /// `Circle(radius)`, or `Circle(radius: Float)` with the types written.
    pub fn signature(&self) -> String {
        if self.fields.is_empty() {
            return self.name.to_string();
        }
        let fields: Vec<String> = self
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| match self.types.get(i).and_then(Option::as_ref) {
                Some(t) => format!("{f}: {t}"),
                None => f.to_string(),
            })
            .collect();
        format!("{}({})", self.name, fields.join(" "))
    }
}

/// A type written in the code, after `:` or `->`: `Int`, `List(Text)`,
/// `[Int]`, `{name: Text}`, `fn(Int) -> Bool`, `Shape`, `Tree(Int)`,
/// `geo.Shape`, or a type variable, `a`. It only tells the checker what is
/// meant: running the program never looks at it.
#[derive(Clone, Debug)]
pub struct TypeExpr {
    pub kind: TypeKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum TypeKind {
    /// `Int`, `List(Int)`, `Dict(Text, Int)`, `Shape`, `Tree(Int)`,
    /// `geo.Shape`: a name, with the types it takes.
    Named(Sym, Vec<TypeExpr>),
    /// `a`: any type, the same one everywhere in a definition.
    Var(Sym),
    /// `[Int]`: the same as `List(Int)`.
    List(Box<TypeExpr>),
    /// `{name: Text, age: Int}`: a record with at least these fields.
    Record(Vec<(Rc<str>, TypeExpr)>),
    /// `fn(Int, Int) -> Int`.
    Func(Vec<TypeExpr>, Box<TypeExpr>),
}

/// As `rythme fmt` writes it: `List(Int)`, `{name: Text}`, `fn(Int) -> Int`.
impl std::fmt::Display for TypeExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let list = |ts: &[TypeExpr]| ts.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" ");
        match &self.kind {
            TypeKind::Named(n, args) if args.is_empty() => write!(f, "{n}"),
            TypeKind::Named(n, args) => write!(f, "{n}({})", list(args)),
            TypeKind::Var(v) => write!(f, "{v}"),
            TypeKind::List(t) => write!(f, "[{t}]"),
            TypeKind::Record(fields) => {
                let fs: Vec<String> = fields.iter().map(|(k, t)| format!("{k}: {t}")).collect();
                write!(f, "{{{}}}", fs.join(" "))
            }
            TypeKind::Func(params, ret) => write!(f, "fn({}) -> {ret}", list(params)),
        }
    }
}

impl TypeExpr {
    /// Calls `f` on this type and on every type inside it.
    pub fn each(&self, f: &mut dyn FnMut(&TypeExpr)) {
        f(self);
        match &self.kind {
            TypeKind::Named(_, args) => args.iter().for_each(|a| a.each(f)),
            TypeKind::Var(_) => {}
            TypeKind::List(t) => t.each(f),
            TypeKind::Record(fields) => fields.iter().for_each(|(_, t)| t.each(f)),
            TypeKind::Func(params, ret) => {
                params.iter().for_each(|p| p.each(f));
                ret.each(f);
            }
        }
    }
}

#[derive(Debug)]
pub enum Item {
    Stmt(Stmt),
    Type(TypeDef),
    Test(Rc<str>, Rc<Expr>, Span),
    Use(Use),
}

/// `use geometry`, `use shapes/circle as circle`, `use "geometry.ry" as geo`
/// or `use "geometry.ry"`.
pub struct Use {
    /// The path of the file, as written; `use geometry` gives `geometry.ry`.
    pub path: Rc<str>,
    /// From `use` to the end of the path.
    pub span: Span,
    /// The path alone.
    pub path_span: Span,
    /// The name its definitions are used through (`geo.area`): written after
    /// `as`, or the name of the file in `use geometry`. Without it (`use
    /// "geometry.ry"`), they are used directly, by their own names.
    pub name: Option<(Sym, Span)>,
    /// Written without quotes: `use geometry`.
    pub short: bool,
}

/// What a `use` means, without how it is written: `use geometry` and `use
/// "geometry.ry" as geometry` are the same (the formatter relies on it).
impl std::fmt::Debug for Use {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Use").field("path", &self.path).field("name", &self.name.map(|(n, _)| n)).finish()
    }
}

#[derive(Clone)]
pub struct Pattern {
    pub kind: PatKind,
    pub span: Span,
    /// The type written after it, for a parameter or a name given a value:
    /// `fn area(w: Int)`, `total: Float = 0.0`. Only the checker reads it.
    pub ty: Option<Rc<TypeExpr>>,
}

/// Like a derived `Debug`, with the written type only when there is one: the
/// trees of programs without written types stay the same.
impl std::fmt::Debug for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("Pattern");
        d.field("kind", &self.kind).field("span", &self.span);
        if let Some(t) = &self.ty {
            d.field("ty", t);
        }
        d.finish()
    }
}

#[derive(Clone, Debug)]
pub enum PatKind {
    Wildcard,
    Bind(Sym),
    Unit,
    Bool(bool),
    Int(i64),
    /// A whole number too large for 64 bits.
    Big(Rc<BigInt>),
    Float(f64),
    Text(Rc<str>),
    Symbol(Sym),
    /// `1..9`, `0.0..0.5`: a number from the first to the second, both included.
    Range(Num, Num),
    /// `"Mr " + name`: a text that starts with this text; the rest matches
    /// the pattern, a name or `_`.
    Prefix(Rc<str>, Box<Pattern>),
    Ctor(Sym, Vec<Pattern>),
    /// Elements, then the rest: `None` = no rest, `Some(None)` = `..`, `Some(Some(name))` = `..name`.
    List(Vec<Pattern>, Option<Option<(Sym, Span)>>),
    Record(Vec<(Rc<str>, Pattern)>),
    Or(Vec<Pattern>),
}

impl Pattern {
    /// A pattern without a written type.
    pub fn new(kind: PatKind, span: Span) -> Pattern {
        Pattern { kind, span, ty: None }
    }

    /// Names bound by this pattern, with their position.
    pub fn bindings(&self, out: &mut Vec<(Sym, Span)>) {
        match &self.kind {
            PatKind::Bind(s) => out.push((*s, self.span)),
            PatKind::Ctor(_, ps) => ps.iter().for_each(|p| p.bindings(out)),
            PatKind::Prefix(_, rest) => rest.bindings(out),
            PatKind::List(ps, rest) => {
                ps.iter().for_each(|p| p.bindings(out));
                if let Some(Some((s, sp))) = rest {
                    out.push((*s, *sp));
                }
            }
            PatKind::Record(fs) => fs.iter().for_each(|(_, p)| p.bindings(out)),
            // Alternatives may not bind names; looking at the first one avoids repeated errors.
            PatKind::Or(ps) => ps.iter().take(1).for_each(|p| p.bindings(out)),
            _ => {}
        }
    }
}

/// A bound of a range pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    Int(i64),
    Float(f64),
}

impl Num {
    /// Compares two numbers exactly, an Int with a Float too.
    pub fn compare(self, other: Num) -> Option<std::cmp::Ordering> {
        use crate::bigint::cmp_int_float;
        match (self, other) {
            (Num::Int(a), Num::Int(b)) => Some(a.cmp(&b)),
            (Num::Float(a), Num::Float(b)) => a.partial_cmp(&b),
            (Num::Int(a), Num::Float(b)) => cmp_int_float(a, b),
            (Num::Float(a), Num::Int(b)) => cmp_int_float(b, a).map(std::cmp::Ordering::reverse),
        }
    }
}

/// As written in the code: `5`, `-2.5`.
impl std::fmt::Display for Num {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Num::Int(n) => write!(f, "{n}"),
            Num::Float(x) => f.write_str(&crate::bigint::fmt_float(*x)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    IntDiv,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::IntDiv => "//",
            BinOp::Mod => "%",
            BinOp::Pow => "**",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "and",
            BinOp::Or => "or",
        }
    }
}
