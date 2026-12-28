//! Follows a program without running it, with values that may be unknown, and
//! notes at each promise if it is true every time.
//!
//! A path is one way through the code, with what is known on it. What is not
//! understood gives an unknown value: less is proved, never something false.
//! A promise already passed is true, because the program checks it and stops
//! when it is not: what comes after may rely on it, and says so.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::ast::{
    self, BinOp, Expr, ExprKind, FnDef, Item, ListItem, PatKind, Pattern, PromiseKind, RecordItem, Step, Stmt, TemplatePart, TypeDef,
};
use crate::ast::{TypeExpr, TypeKind, UnOp};
use crate::source::Span;
use crate::symbol::Sym;

use super::numbers::{impossible, Fact, Poly};

mod cases;
mod ends;
mod fields;
mod given;
mod options;

use cases::{field_types, Cases};
use ends::{Ends, Frame};
use fields::{Parts, Shape};
use options::{Choice, Meaning};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum What {
    Requires,
    Ensures,
    Invariant,
    Where,
    Division,
    Index,
    /// `unwrap(x)`: there is a value.
    Unwrap,
}

impl What {
    pub fn word(self) -> &'static str {
        match self {
            What::Requires => "requires",
            What::Ensures => "ensures",
            What::Invariant => "invariant",
            What::Where => "where",
            What::Division => "division",
            What::Index => "index",
            What::Unwrap => "unwrap",
        }
    }

    pub fn is_promise(self) -> bool {
        !matches!(self, What::Division | What::Index | What::Unwrap)
    }
}

/// A place where something must be true, and where its condition is written.
pub type Place = (Span, What, Span);

/// What is known of a place, on every path that goes there.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub proved: bool,
    /// The values of a case where it is false.
    pub broken: Option<String>,
    /// Why it is not proved.
    pub why: Option<Why>,
    /// What the proof may rely on.
    pub assumes: BTreeSet<Rc<str>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It speaks of a value that is not known before the program runs.
    Unknown,
    /// Of this parameter, whose type is not written.
    NoType(Sym),
    /// It may be true: no proof was found.
    NoProof,
    /// The function is given to another one, which calls it.
    AsValue,
    /// The code around has too many cases, or is not followed.
    NotFollowed,
    /// Nothing calls this function in the file.
    NoCall,
}

/// A value, known or not.
#[derive(Clone, Debug)]
enum V {
    Int(Poly),
    /// A number written with a point.
    Float(f64),
    Bool(B),
    Unit,
    /// Something, always the same one for the same number.
    Thing(u32),
    /// A function, with the names around it.
    Func(Rc<FnDef>, Names),
    /// A value of a type of the program: its type, which constructor, its fields.
    Made(Rc<Known>, usize, Vec<V>),
}

type Names = Rc<Vec<(Sym, V)>>;

/// The function of a task, and its parameters.
type Started = (Rc<FnDef>, Vec<(Sym, V)>);

/// Where the elements of a list come from.
#[derive(Clone)]
enum Origin {
    /// Only that it is a list: its elements are not known.
    Unknown,
    /// Only their kind.
    Shaped(Shape),
    /// The keys of this dictionary, or its values.
    Keys(u32),
    Values(u32),
    /// All those of this list, or some of them, in any order.
    Of(u32),
    /// Those of this list for which the function is true.
    Kept(u32, Rc<FnDef>, Names),
    /// What the function gives for each element of this list.
    Each(u32, Rc<FnDef>, Names),
    /// Those of these lists, and these values.
    Both(Vec<u32>, Vec<V>),
}

/// A condition.
#[derive(Clone, Debug)]
enum B {
    Is(bool),
    Fact(Fact),
    /// Something true or false, always the same for the same number.
    Sure(u32, bool),
    Any(Vec<B>),
}

/// One way through the code.
#[derive(Clone, Default)]
struct Path {
    names: Vec<(Sym, V)>,
    facts: Vec<Fact>,
    any: Vec<Vec<B>>,
    sure: BTreeMap<u32, bool>,
    /// The promises passed, and the types believed.
    relies: BTreeSet<Rc<str>>,
    /// It goes there each time the code around runs.
    certain: bool,
    dead: bool,
}

/// How a piece of code ends.
enum Out {
    Value(V),
    Return(V),
    Break,
    Continue,
}

type Paths = Vec<(Path, Out)>;

/// More paths than this at one place, or more steps than this for a function:
/// it is no longer followed.
const PATHS: usize = 64;
/// The longest list whose values are looked at one by one.
const EACH: usize = 4;
const STEPS: u32 = 60_000;
/// How much calculation the proofs of a function may take: about a second.
const WORK: u64 = 4_000_000;

/// The files of a program, by the number of their text: a name is looked for
/// among those that the file where it is written sees.
pub type World = HashMap<u32, Scope>;

/// The functions, the types and the names that a file sees.
#[derive(Default)]
pub struct Scope {
    functions: HashMap<Sym, Rc<FnDef>>,
    /// The type of each constructor, and the constructor.
    types: HashMap<Sym, (Rc<Known>, usize)>,
    by_name: HashMap<Sym, Rc<Known>>,
    /// The other names of the top level, and their value when it never changes.
    values: HashMap<Sym, Option<i64>>,
}

/// A constructor, its fields, and their types.
type Variant = (Sym, Vec<Sym>, Vec<Option<Rc<TypeExpr>>>);

/// A type of the program: its constructors, with their fields.
#[derive(Debug)]
struct Known {
    /// The types it takes: `a` in `type Tree(a) = ...`.
    params: Vec<Sym>,
    variants: Vec<Variant>,
    rule: Option<Rc<FnDef>>,
}

impl Scope {
    /// Adds the definitions of a file, whose names are written after `module.`
    /// when it is used with a name.
    pub fn add(&mut self, items: &[Item], module: Option<Sym>) {
        let named = |s: Sym| match module {
            Some(m) => Sym::new(&format!("{m}.{s}")),
            None => s,
        };
        let mut given: HashMap<Sym, usize> = HashMap::new();
        for item in items {
            match item {
                Item::Stmt(Stmt::Fn(def)) => {
                    let Some(name) = def.name else { continue };
                    self.functions.insert(named(name), def.clone());
                }
                Item::Stmt(Stmt::Let(pat, e)) => {
                    let mut names = Vec::new();
                    pat.bindings(&mut names);
                    names.extend(changed(e).into_iter().map(|s| (s, pat.span)));
                    for (s, _) in names {
                        *given.entry(s).or_default() += 1;
                        let once = given[&s] == 1;
                        let known = match (&pat.kind, &e.kind) {
                            (PatKind::Bind(b), ExprKind::Int(n)) if *b == s && once => Some(*n),
                            _ => None,
                        };
                        self.values.insert(named(s), known);
                    }
                }
                Item::Stmt(Stmt::Expr(e)) => {
                    for s in changed(e) {
                        *given.entry(s).or_default() += 1;
                        self.values.insert(named(s), None);
                    }
                }
                Item::Type(t) => self.add_type(t, &named),
                Item::Test(..) | Item::Use(_) => {}
            }
        }
        // A name that is both: which one a call means is not known.
        for s in given.into_keys() {
            self.functions.remove(&named(s));
        }
    }

    fn add_type(&mut self, t: &TypeDef, named: &dyn Fn(Sym) -> Sym) {
        let variants = t.variants.iter().map(|v| (named(v.name), v.fields.clone(), v.types.clone())).collect();
        let known = Rc::new(Known { params: t.params.iter().map(|p| p.0).collect(), variants, rule: t.rule.clone() });
        for (i, v) in t.variants.iter().enumerate() {
            self.types.insert(named(v.name), (known.clone(), i));
        }
        self.by_name.insert(named(t.name), known);
    }

    pub fn has_function(&self, s: Sym) -> bool {
        self.functions.contains_key(&s)
    }

    pub fn is_builtin(&self, s: Sym) -> bool {
        !self.functions.contains_key(&s) && !self.values.contains_key(&s) && crate::builtins::lookup(&s.name()).is_some()
    }
}

/// The names of the code around that a piece of code gives a new value to.
fn changed(e: &Expr) -> Vec<Sym> {
    let mut out = Vec::new();
    fn go(e: &Expr, out: &mut Vec<Sym>) {
        if let ExprKind::Block(stmts) = &e.kind {
            for s in stmts {
                if let Stmt::Let(p, _) = s {
                    let mut names = Vec::new();
                    p.bindings(&mut names);
                    out.extend(names.into_iter().map(|(s, _)| s));
                }
            }
        }
        // (A function never changes a name outside of it; the body of a `for`
        // is written like one, and does.)
        if let ExprKind::For(_, body) = &e.kind {
            if let ExprKind::Lambda(def) = &body.kind {
                def.clauses.iter().for_each(|c| go(&c.body, out));
            }
        }
        if !matches!(e.kind, ExprKind::Lambda(_)) {
            each_inner(e, &mut |x| go(x, out));
        }
    }
    go(e, &mut out);
    out
}

/// Calls `f` with each expression directly inside `e`.
pub fn each_inner<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
    fn clauses<'a>(def: &'a FnDef, f: &mut dyn FnMut(&'a Expr)) {
        for c in &def.clauses {
            c.guard.iter().chain(&c.defaults).chain([&c.body]).for_each(&mut *f);
        }
    }
    match &e.kind {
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
        | ExprKind::Continue => {}
        ExprKind::Template(parts) => parts.iter().for_each(|p| {
            if let TemplatePart::Expr(x) = p {
                f(x);
            }
        }),
        ExprKind::List(items) => items.iter().for_each(|it| match it {
            ListItem::One(x) | ListItem::Spread(x) => f(x),
        }),
        ExprKind::Record(items) => items.iter().for_each(|it| match it {
            RecordItem::Field(_, _, x) | RecordItem::Spread(x) => f(x),
        }),
        ExprKind::Lambda(def) => clauses(def, f),
        ExprKind::Call(callee, args) => std::iter::once(&**callee).chain(args).for_each(f),
        ExprKind::Method(x, _, args, _) => std::iter::once(&**x).chain(args).for_each(f),
        ExprKind::Field(x, _, _) | ExprKind::Unary(_, x) | ExprKind::Try(x) | ExprKind::Return(x) => f(x),
        ExprKind::Index(a, b) | ExprKind::Binary(_, a, b, _) | ExprKind::Range(a, b) => {
            f(a);
            f(b);
        }
        ExprKind::For(a, b) | ExprKind::While(a, b) => {
            f(a);
            f(b);
        }
        ExprKind::If(c, a, b) => {
            f(c);
            f(a);
            f(b);
        }
        ExprKind::Match(x, arms) => {
            f(x);
            arms.iter().for_each(|a| a.guard.iter().chain([&a.body]).for_each(&mut *f));
        }
        ExprKind::Change(c) => c.inner().for_each(f),
        ExprKind::Promise(p) => f(&p.cond),
        ExprKind::Block(stmts) => stmts.iter().for_each(|s| match s {
            Stmt::Let(_, x) | Stmt::Expr(x) => f(x),
            Stmt::Fn(def) => clauses(def, f),
        }),
    }
}

/// Every expression of a file, and the functions and types it defines.
pub fn each_expr<'a>(items: &'a [Item], f: &mut dyn FnMut(&'a Expr)) {
    fn go<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
        f(e);
        each_inner(e, &mut |x| go(x, f));
    }
    let def = |d: &'a FnDef, f: &mut dyn FnMut(&'a Expr)| {
        d.clauses.iter().for_each(|c| c.guard.iter().chain(&c.defaults).chain([&c.body]).for_each(|x| go(x, f)));
    };
    for item in items {
        match item {
            Item::Stmt(Stmt::Let(_, e) | Stmt::Expr(e)) => go(e, f),
            Item::Test(_, e, _) => go(e, f),
            Item::Stmt(Stmt::Fn(d)) => def(d, f),
            Item::Type(t) => t.rule.iter().for_each(|r| def(r, f)),
            Item::Use(_) => {}
        }
    }
}

/// The promises before the other lines of a function.
fn promised(def: &FnDef, kind: PromiseKind) -> impl Iterator<Item = &ast::Promise> {
    def.clauses.iter().flat_map(|c| ast::promises(&c.body)).filter(move |p| p.kind == kind)
}

pub struct Reasoner<'w> {
    world: &'w World,
    pub places: BTreeMap<Place, Seen>,
    /// What was seen in the piece of code being followed.
    now: BTreeMap<Place, Seen>,
    next: u32,
    steps: u32,
    work: u64,
    /// Something was not followed to its end: a call may be missing.
    pub lost: bool,
    /// The same calculation on the same values gives the same one.
    same: HashMap<String, V>,
    divisions: HashMap<(Poly, Poly), (Poly, Poly)>,
    /// The places met by the code followed, not only listed.
    met: HashSet<Place>,
    types: HashMap<u32, Rc<TypeExpr>>,
    lengths: HashMap<u32, Poly>,
    /// What a `for` over this gives: from the first number to the second.
    ranges: HashMap<u32, (Poly, Poly)>,
    /// The values of the lists written in the code.
    lists: HashMap<u32, Vec<V>>,
    /// The parts of the records and of the dictionaries.
    parts: Parts,
    /// The Options and the Results.
    choices: HashMap<u32, Choice>,
    /// What a condition with this number means.
    meanings: HashMap<u32, Meaning>,
    /// The texts made by the program.
    built_texts: HashSet<u32>,
    /// The values that have one of these types for sure.
    own: HashMap<u32, Rc<Known>>,
    /// Which case of a type each value is, by its number and the type.
    cases: HashMap<(u32, usize), Cases>,
    /// The number that says how much each value weighs.
    weights: HashMap<u32, u32>,
    /// The functions of the program being followed with those they are given.
    through: Vec<Rc<FnDef>>,
    /// Where the calls seen in these functions are written.
    elsewhere: Option<Span>,
    /// In them, the places where a name is a function that is known.
    met_names: Option<HashSet<Span>>,
    /// The functions given there are followed: they do not go elsewhere.
    quiet: HashSet<Span>,
    /// The values of a list no longer than this are looked at one by one.
    each: usize,
    /// The tasks started.
    tasks: HashMap<u32, Started>,
    /// Where the elements of the other lists come from.
    origins: HashMap<u32, Origin>,
    /// `all(xs f)`, by the number of its answer.
    alls: BTreeMap<u32, (u32, Rc<FnDef>, Names)>,
    /// How many functions are applied to an element, one in another.
    applied: u32,
    /// The functions that call each other.
    ends: Ends,
    /// The `while` loops, and whether something gets smaller at each turn.
    loops: HashMap<Span, bool>,
    /// The loops that always end.
    ending: HashSet<Span>,
    endless: HashSet<Span>,
    /// The parameters without a written type.
    untyped: HashMap<u32, Sym>,
    /// How many functions are being followed, one in another.
    inside: u32,
}

impl<'w> Reasoner<'w> {
    pub fn new(world: &'w World) -> Reasoner<'w> {
        Reasoner {
            world,
            places: BTreeMap::new(),
            now: BTreeMap::new(),
            next: 0,
            steps: 0,
            work: 0,
            lost: false,
            same: HashMap::new(),
            divisions: HashMap::new(),
            met: HashSet::new(),
            types: HashMap::new(),
            lengths: HashMap::new(),
            ranges: HashMap::new(),
            lists: HashMap::new(),
            choices: HashMap::new(),
            meanings: HashMap::new(),
            built_texts: HashSet::new(),
            own: HashMap::new(),
            cases: HashMap::new(),
            weights: HashMap::new(),
            through: Vec::new(),
            elsewhere: None,
            met_names: None,
            quiet: HashSet::new(),
            each: EACH,
            tasks: HashMap::new(),
            origins: HashMap::new(),
            alls: BTreeMap::new(),
            applied: 0,
            ends: Ends::default(),
            parts: Parts::default(),
            loops: HashMap::new(),
            ending: HashSet::new(),
            endless: HashSet::new(),
            untyped: HashMap::new(),
            inside: 0,
        }
    }

    /// Follows a file: its functions, its tests, then its lines.
    pub fn file(&mut self, items: &[Item]) {
        // What is not followed is not proved.
        let mut calls: HashSet<Span> = HashSet::new();
        let scope = super::file_of(items).and_then(|f| self.world.get(&f));
        let unwraps = |s: Sym| is_unwrap(&s.name()) && scope.is_some_and(|w| w.is_builtin(s));
        each_expr(items, &mut |e| match &e.kind {
            ExprKind::Call(f, _) if matches!(&f.kind, ExprKind::Var(s) if unwraps(*s)) => {
                calls.insert(f.span);
                self.unproved((e.span, What::Unwrap, e.span), Why::NotFollowed);
            }
            ExprKind::Var(s) if unwraps(*s) && !calls.contains(&e.span) => {
                self.unproved((e.span, What::Unwrap, e.span), Why::AsValue);
            }
            ExprKind::Method(_, s, _, _) if unwraps(*s) => self.unproved((e.span, What::Unwrap, e.span), Why::NotFollowed),
            ExprKind::Field(_, s, _) if unwraps(Sym::new(s)) => self.unproved((e.span, What::Unwrap, e.span), Why::NotFollowed),
            ExprKind::Binary(BinOp::Div | BinOp::IntDiv | BinOp::Mod, _, _, _) => {
                self.unproved((e.span, What::Division, e.span), Why::NotFollowed)
            }
            ExprKind::Index(..) => self.unproved((e.span, What::Index, e.span), Why::NotFollowed),
            ExprKind::Promise(p) if p.kind == PromiseKind::Ensures => self.unproved((p.at, What::Ensures, p.at), Why::NotFollowed),
            ExprKind::Promise(p) if p.kind == PromiseKind::Invariant => self.unproved((p.at, What::Invariant, p.at), Why::NotFollowed),
            ExprKind::Change(c) => {
                if let Some((BinOp::Div | BinOp::IntDiv | BinOp::Mod, at)) = c.op {
                    self.unproved((at, What::Division, at), Why::NotFollowed);
                }
                for step in &c.path {
                    if let Step::Index(_, at) = step {
                        self.unproved((*at, What::Index, *at), Why::NotFollowed);
                    }
                }
            }
            _ => {}
        });
        self.places.append(&mut self.now);
        if let Some(scope) = super::file_of(items).and_then(|f| self.world.get(&f)) {
            self.find_groups(items, scope);
        }
        for item in items {
            match item {
                Item::Stmt(Stmt::Fn(def)) => self.piece(|r| {
                    r.function(def, &Rc::default(), Path { certain: def.clauses.len() == 1, ..Path::default() });
                }),
                Item::Test(_, e, _) => self.piece(|r| {
                    r.eval(e, Path { certain: true, ..Path::default() });
                }),
                Item::Type(TypeDef { rule: Some(rule), .. }) => self.piece(|r| {
                    // Its own divisions: the fields are not known.
                    let path = Path { names: r.unknown_names(rule), ..Path::default() };
                    r.eval(&rule.clauses[0].body, path);
                }),
                _ => {}
            }
        }
        self.piece(|r| {
            let mut paths = vec![Path { certain: true, ..Path::default() }];
            for item in items {
                let Item::Stmt(stmt) = item else { continue };
                if matches!(stmt, Stmt::Fn(_)) {
                    continue;
                }
                let mut next = Vec::new();
                for path in paths {
                    for (p, out) in r.stmt(stmt, path, false) {
                        if let Out::Value(_) = out {
                            next.push(p);
                        }
                    }
                }
                paths = r.few(next);
            }
        });
    }

    /// Follows one piece of code; keeps what was seen, or that it was not followed.
    fn piece(&mut self, run: impl FnOnce(&mut Self)) {
        self.steps = STEPS;
        self.work = WORK;
        self.same.clear();
        self.divisions.clear();
        run(self);
        let tired = self.steps == 0;
        for (at, ends) in std::mem::take(&mut self.loops) {
            // (A loop may be met again by another piece.)
            if ends && !tired {
                self.ending.insert(at);
            } else {
                self.endless.insert(at);
            }
        }
        self.frame_ends(tired);
        self.lost |= tired;
        for (place, mut seen) in std::mem::take(&mut self.now) {
            if tired && seen.broken.is_none() {
                seen = Seen { why: Some(Why::NotFollowed), ..Seen::default() };
            }
            let first = self.met.insert(place);
            let seen = match self.places.get(&place).filter(|_| !first) {
                Some(old) => joined(old, seen),
                None => seen,
            };
            self.places.insert(place, seen);
        }
    }

    /// Does the `while` at `at` end each time?
    pub fn loop_ends(&self, at: Span) -> bool {
        self.ending.contains(&at) && !self.endless.contains(&at)
    }

    fn few(&mut self, paths: Vec<Path>) -> Vec<Path> {
        if paths.len() > PATHS {
            self.steps = 0;
            return Vec::new();
        }
        paths
    }

    fn unproved(&mut self, place: Place, why: Why) {
        self.see(place, Seen { why: Some(why), ..Seen::default() });
    }

    fn see(&mut self, mut place: Place, seen: Seen) {
        if let (Some(at), What::Requires) = (self.elsewhere, place.1) {
            place.0 = at;
        }
        let all = match self.now.get(&place) {
            Some(old) => joined(old, seen),
            None => seen,
        };
        self.now.insert(place, all);
    }

    // ----- values ------------------------------------------------------

    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    fn thing(&mut self) -> V {
        V::Thing(self.fresh())
    }

    fn int(&mut self) -> V {
        V::Int(Poly::atom(self.fresh()))
    }

    /// The value with this written type, which is believed.
    fn of_type(&mut self, ty: Option<&Rc<TypeExpr>>, what: &str, path: &mut Path) -> V {
        self.of_type_in(ty, what, path, 0)
    }

    fn of_type_in(&mut self, ty: Option<&Rc<TypeExpr>>, what: &str, path: &mut Path, depth: u32) -> V {
        let Some(t) = ty else { return self.thing() };
        let v = match &t.kind {
            TypeKind::Named(n, args) if args.is_empty() || self.type_named(*n, t.span).is_some() => match &*n.name() {
                _ if self.type_named(*n, t.span).is_some() => {
                    let Some(known) = self.type_named(*n, t.span) else { return self.thing() };
                    // (One of several cases, or far inside: looked at when it is needed.)
                    let ([(ctor, fields, _)], true) = (&known.variants[..], depth <= 2) else {
                        path.relies.insert(format!("{what}: {t}").into());
                        return self.typed_thing(t);
                    };
                    let types = field_types(&known, 0, args);
                    let parts: Vec<V> = types.iter().map(|t| self.of_type_in(t.as_ref(), what, path, depth + 1)).collect();
                    self.assume_rule(&known, *ctor, fields, &parts, path);
                    V::Made(known.clone(), 0, parts)
                }
                "Int" => self.int(),
                "Bool" => V::Bool(B::Sure(self.fresh(), true)),
                "Option" | "Result" => match self.typed_choice(t, what, path, depth) {
                    Some(v) => v,
                    None => self.typed_thing(t),
                },
                _ => self.typed_thing(t),
            },
            TypeKind::Named(n, _) if depth <= 2 && matches!(&*n.name(), "Option" | "Result") && self.type_named(*n, t.span).is_none() => {
                match self.typed_choice(t, what, path, depth) {
                    Some(v) => v,
                    None => self.typed_thing(t),
                }
            }
            TypeKind::Record(fields) if depth <= 2 => {
                let known =
                    fields.iter().map(|(k, t)| (k.clone(), self.of_type_in(Some(&Rc::new(t.clone())), what, path, depth + 1))).collect();
                let rest = self.fresh();
                self.record(known, Some(rest))
            }
            _ => self.typed_thing(t),
        };
        path.relies.insert(format!("{what}: {t}").into());
        v
    }

    fn type_named(&self, s: Sym, at: Span) -> Option<Rc<Known>> {
        self.world.get(&at.file)?.by_name.get(&s).cloned()
    }

    /// The type of this constructor, written at `at`, and its place in it.
    fn ctor(&self, s: Sym, at: Span) -> Option<(Rc<Known>, usize)> {
        self.world.get(&at.file)?.types.get(&s).cloned()
    }

    /// The function of the program with this name, for the code at `at`.
    fn program_function(&self, s: Sym, at: Span, path: &Path) -> Option<Rc<FnDef>> {
        let own = path.names.iter().any(|(n, _)| *n == s);
        self.world.get(&at.file)?.functions.get(&s).filter(|_| !own).cloned()
    }

    fn is_builtin(&self, s: Sym, at: Span, path: &Path) -> bool {
        self.world.get(&at.file).is_some_and(|w| w.is_builtin(s)) && !path.names.iter().any(|(n, _)| *n == s)
    }

    fn typed_thing(&mut self, t: &Rc<TypeExpr>) -> V {
        let id = self.fresh();
        self.types.insert(id, t.clone());
        V::Thing(id)
    }

    /// What is true of the fields of a value of a type with a condition.
    fn assume_rule(&mut self, known: &Known, ctor: Sym, fields: &[Sym], parts: &[V], path: &mut Path) {
        let Some(rule) = &known.rule else { return };
        let names = fields.iter().copied().zip(parts.iter().cloned()).collect();
        let mut found = self.condition(&rule.clauses[0].body, names, path);
        // (Several cases: nothing is kept, which is only less to rely on.)
        if let [(p, b)] = &mut found[..] {
            self.assume(p, b);
            let around = std::mem::take(&mut path.names);
            *path = Path { names: around, ..std::mem::take(p) };
            path.relies.insert(format!("{ctor}: {}", ast::rule_text(rule)).into());
        }
    }

    /// The same value for the same question.
    fn same_for(&mut self, question: String, make: impl FnOnce(&mut Self) -> V) -> V {
        if let Some(v) = self.same.get(&question) {
            return v.clone();
        }
        let v = make(self);
        self.same.insert(question, v.clone());
        v
    }

    /// The same question on the same values. (Two functions are never compared.)
    fn about(&mut self, what: &str, vs: &[&V], make: impl FnOnce(&mut Self) -> V) -> V {
        fn has_function(v: &V) -> bool {
            match v {
                V::Func(..) => true,
                V::Made(_, _, parts) => parts.iter().any(has_function),
                _ => false,
            }
        }
        if vs.iter().any(|v| has_function(v)) {
            return make(self);
        }
        self.same_for(format!("{what} {vs:?}"), make)
    }

    fn sure(&mut self, what: &str, vs: &[&V]) -> B {
        match self.about(what, vs, |r| V::Bool(B::Sure(r.fresh(), true))) {
            V::Bool(b) => b,
            _ => B::Sure(self.fresh(), true),
        }
    }

    fn truth(&mut self, v: &V) -> B {
        match v {
            V::Bool(b) => b.clone(),
            V::Thing(id) => B::Sure(*id, true),
            // Not a condition: the program stops there.
            _ => B::Sure(self.fresh(), true),
        }
    }

    fn not(&mut self, b: &B) -> B {
        match b {
            B::Is(x) => B::Is(!x),
            B::Fact(f) => match f.not() {
                Some(f) => B::Fact(f),
                None => B::Sure(self.fresh(), true),
            },
            B::Sure(id, x) => B::Sure(*id, !x),
            // Its opposite: several things at once.
            B::Any(bs) => {
                let nots = bs.iter().map(|b| self.not(b)).collect();
                self.and(nots)
            }
        }
    }

    fn fact(&mut self, f: Option<Fact>) -> B {
        match f {
            Some(f) => match f.value() {
                Some(x) => B::Is(x),
                None => B::Fact(f),
            },
            None => B::Sure(self.fresh(), true),
        }
    }

    fn assume(&mut self, path: &mut Path, b: &B) {
        match b {
            B::Is(x) => path.dead |= !x,
            B::Fact(f) => path.facts.push(f.clone()),
            B::Sure(id, x) => {
                let old = path.sure.insert(*id, *x);
                path.dead |= old.is_some_and(|old| old != *x);
                if old.is_none() {
                    // What it means.
                    let all = self.meanings.get(id).map(|m| if *x { m.yes.clone() } else { m.no.clone() }).unwrap_or_default();
                    all.iter().for_each(|b| self.assume(path, b));
                }
            }
            B::Any(bs) => path.any.push(bs.clone()),
        }
    }

    /// After a place where `b` must be true. (When it is false for sure, the
    /// program stops there; what follows is still looked at.)
    fn after(&mut self, path: &mut Path, b: &B) {
        if !matches!(b, B::Is(false)) {
            self.assume(path, b);
        }
    }

    /// Can this path never happen?
    fn never(&mut self, path: &Path, splits: u32) -> bool {
        if path.dead || impossible(&path.facts, &mut self.work) {
            return true;
        }
        if splits == 0 || self.work == 0 {
            return false;
        }
        (0..path.any.len()).any(|i| {
            let mut rest = path.clone();
            let choices = rest.any.swap_remove(i);
            choices.iter().all(|b| {
                let mut one = rest.clone();
                self.assume(&mut one, b);
                self.never(&one, splits - 1)
            })
        })
    }

    /// Is `b` true each time the program is on this path?
    fn proved(&mut self, path: &Path, b: &B) -> bool {
        if let B::Is(x) = b {
            return *x || self.never(path, 3);
        }
        if let B::Any(bs) = b {
            // One of them, or all of them false at once is impossible.
            let mut none = path.clone();
            for one in bs {
                let not = self.not(one);
                self.assume(&mut none, &not);
            }
            return self.never(&none, 3);
        }
        let not = self.not(b);
        let mut opposite = path.clone();
        self.assume(&mut opposite, &not);
        self.never(&opposite, 3)
    }

    /// Notes if `b`, which must be true at `place`, is.
    fn judge(&mut self, place: Place, b: &B, path: &Path, names: &[(Sym, V)]) {
        let nothing = Path::default();
        // (What a condition means may rely on something.)
        let meanings = std::mem::take(&mut self.meanings);
        let always = matches!(b, B::Is(true)) || !matches!(b, B::Is(_)) && self.proved(&nothing, b);
        self.meanings = meanings;
        if always {
            return self.see(place, Seen { proved: true, ..Seen::default() });
        }
        if self.proved(path, b) {
            return self.see(place, Seen { proved: true, assumes: path.relies.clone(), ..Seen::default() });
        }
        let broken = (matches!(b, B::Is(false)) && path.certain).then(|| {
            let shown = names.iter().filter_map(|(s, v)| shown(v).map(|v| format!("{s} = {v}")));
            shown.collect::<Vec<_>>().join(", ")
        });
        let unknown = |v: &V| match v {
            V::Thing(id) => self.untyped.get(id).map(|s| Why::NoType(*s)).or(Some(Why::Unknown)),
            _ => None,
        };
        let why = names.iter().find_map(|(_, v)| unknown(v)).unwrap_or(if matches!(b, B::Fact(_)) { Why::NoProof } else { Why::Unknown });
        self.see(place, Seen { broken, why: Some(why), ..Seen::default() });
    }

    /// The condition `cond`, on the values of `names`, and the paths to it.
    fn condition(&mut self, cond: &Expr, names: Vec<(Sym, V)>, path: &Path) -> Vec<(Path, B)> {
        let mut inside = path.clone();
        inside.names = names;
        let paths = self.eval(cond, inside);
        let mut out = Vec::new();
        for (mut p, end) in paths {
            let Out::Value(v) = end else { continue };
            p.names = path.names.clone();
            out.push((p, self.truth(&v)));
        }
        out
    }

    // ----- functions ---------------------------------------------------

    /// The parameters of a function, as names whose value is unknown.
    fn unknown_names(&mut self, def: &FnDef) -> Vec<(Sym, V)> {
        let mut names = Vec::new();
        def.clauses.iter().flat_map(|c| &c.params).for_each(|p| p.bindings(&mut names));
        names.into_iter().map(|(s, _)| (s, self.thing())).collect()
    }

    /// Follows the body of a function, for any call of it.
    fn function(&mut self, def: &Rc<FnDef>, around: &Names, start: Path) {
        if self.inside > 12 {
            self.steps = 0;
            return;
        }
        self.inside += 1;
        for (n, clause) in def.clauses.iter().enumerate() {
            if self.inside == 1 {
                self.ends.frame = None;
            }
            let mut path = start.clone();
            path.names = around.to_vec();
            let of_file = self.is_of_file(def);
            if let Some(name) = def.name.filter(|_| !of_file) {
                path.names.push((name, V::Func(def.clone(), around.clone())));
            }
            for d in &clause.defaults {
                self.eval(d, Path { certain: false, ..path.clone() });
            }
            let mut all = Vec::new();
            for p in &clause.params {
                let name = match &p.kind {
                    PatKind::Bind(s) => s.name(),
                    _ => Rc::from("a parameter"),
                };
                let v = self.of_type(p.ty.as_ref(), &name, &mut path);
                if let (V::Thing(id), PatKind::Bind(s), None) = (&v, &p.kind, &p.ty) {
                    self.untyped.insert(*id, *s);
                }
                all.push(v);
            }
            // (What its patterns say of the weights is for this function too.)
            if self.inside == 1 && of_file {
                self.ends.frame = Some(Frame { def: def.clone(), given: all.clone() });
            }
            // The definitions before this one did not take them.
            let mut paths = vec![path];
            for before in &def.clauses[..n] {
                paths = self.others(&before.params, before.guard.as_ref(), &all, paths);
            }
            let paths: Vec<Path> = paths.into_iter().flat_map(|p| self.bind_all(&clause.params, &all, p, false)).collect();
            for path in paths {
                if self.inside == 1 && of_file {
                    self.ends.frame = Some(Frame { def: def.clone(), given: all.clone() });
                }
                let given = path.names.clone();
                let ready = match &clause.guard {
                    Some(g) => self.decided(g, path, true),
                    None => vec![path],
                };
                for path in ready {
                    let ensures: Vec<&ast::Promise> = ast::promises(&clause.body).filter(|p| p.kind == PromiseKind::Ensures).collect();
                    for (p, out) in self.eval(&clause.body, path) {
                        let (Out::Value(v) | Out::Return(v)) = out else { continue };
                        self.check_result(&ensures, &given, v, p);
                    }
                }
            }
        }
        self.inside -= 1;
    }

    /// A whole number that says how large a value is.
    fn size(&mut self, v: &V, path: &mut Path) -> Option<Poly> {
        match v {
            V::Int(p) => Some(p.clone()),
            V::Thing(id) if self.is_counted(*id) || self.is_dict(*id) => Some(self.known_length(*id, path)),
            _ => None,
        }
    }

    fn check_result(&mut self, ensures: &[&ast::Promise], given: &[(Sym, V)], result: V, path: Path) {
        let mut names = vec![(Sym::new("result"), result)];
        names.extend(given.iter().cloned());
        let mut paths = vec![path];
        for p in ensures {
            let mut next = Vec::new();
            for path in paths {
                for (mut path, b) in self.condition(p.written(), names.clone(), &path) {
                    let used = used(p.written(), &names);
                    self.judge((p.at, What::Ensures, p.at), &b, &path, &used);
                    self.after(&mut path, &b);
                    next.push(path);
                }
            }
            paths = self.few(next);
        }
    }

    /// A call of a function of the program, with these values.
    fn call(&mut self, name: &str, def: &Rc<FnDef>, around: &Names, args: Vec<V>, at: Span, mut path: Path) -> Paths {
        self.may_come_back(def, &args, at, &path);
        // (A function with several definitions promises nothing.)
        if !def.takes(args.len()) || def.clauses.len() > 1 {
            let v = match def.ret_type() {
                Some(_) if def.takes(args.len()) && !def.is_async => {
                    return self.result_of(def, &[], path).into_iter().map(|(p, v)| (p, Out::Value(v))).collect();
                }
                _ => self.thing(),
            };
            return vec![(path, Out::Value(v))];
        }
        // (The value written in the function, when it is a simple one.)
        let given: Vec<V> = (0..def.arity)
            .map(|i| match args.get(i) {
                Some(v) => v.clone(),
                None => match def.default_of(i).map(|d| &d.kind) {
                    Some(ExprKind::Int(n)) => V::Int(Poly::constant(i128::from(*n))),
                    Some(ExprKind::Bool(b)) => V::Bool(B::Is(*b)),
                    _ => self.thing(),
                },
            })
            .collect();
        let one = &def.clauses[0];
        let outside = std::mem::replace(&mut path.names, around.to_vec());
        let mut here: Vec<(Path, Names)> =
            self.bind_all(&one.params, &given, path, false).into_iter().map(|p| (p.clone(), Rc::new(p.names))).collect();
        for p in promised(def, PromiseKind::Requires) {
            let mut next = Vec::new();
            for (path, given) in here {
                for (mut path, b) in self.condition(p.written(), given.to_vec(), &path) {
                    let used = used(p.written(), &given);
                    self.judge((at, What::Requires, p.at), &b, &path, &used);
                    self.after(&mut path, &b);
                    path.relies.insert(format!("{name} requires {}", ast::short_text(p.at)).into());
                    next.push((path, given.clone()));
                }
            }
            if next.len() > PATHS {
                self.steps = 0;
                return Vec::new();
            }
            here = next;
        }
        let mut out = Vec::new();
        for (mut path, given) in here {
            path.names = outside.clone();
            if def.is_async {
                let id = self.fresh();
                self.tasks.insert(id, (def.clone(), given.to_vec()));
                out.push((path, Out::Value(V::Thing(id))));
            } else {
                out.extend(self.result_of(def, &given, path).into_iter().map(|(p, v)| (p, Out::Value(v))));
            }
        }
        out
    }

    /// What is known of the result of a call that came back.
    fn result_of(&mut self, def: &FnDef, given: &[(Sym, V)], mut path: Path) -> Vec<(Path, V)> {
        let name = def.name.map(|n| n.name()).unwrap_or_else(|| "fn".into());
        let result = self.of_type(def.ret_type(), &format!("the result of {name}"), &mut path);
        let ensures: Vec<&ast::Promise> = promised(def, PromiseKind::Ensures).collect();
        self.promised_of(&ensures, &name, given, result, path)
    }

    /// A function goes elsewhere: its calls are not seen.
    fn escapes(&mut self, def: &FnDef, at: Span) {
        self.ends.leaves(at);
        for p in promised(def, PromiseKind::Requires) {
            self.unproved((at, What::Requires, p.at), Why::AsValue);
        }
    }

    /// The names around a function written here: at the top level, those of the
    /// file may change before it runs.
    fn around(&mut self, path: &Path, at: Span) -> Names {
        if self.inside > 0 {
            return Rc::new(path.names.clone());
        }
        let scope = self.world.get(&at.file);
        let fixed = |s: &Sym| scope.is_some_and(|w| matches!(w.values.get(s), Some(Some(_))));
        let names: Vec<Sym> = path.names.iter().map(|(s, _)| *s).filter(|s| !fixed(s)).collect();
        Rc::new(names.into_iter().map(|s| (s, self.thing())).collect())
    }

    // ----- patterns ----------------------------------------------------

    /// Gives `v` to a pattern: the paths where it has this shape. `again`: a
    /// name that exists gets this value, as in `x = 3`.
    fn bind(&mut self, pat: &Pattern, v: &V, mut path: Path, again: bool) -> Vec<Path> {
        let give = |path: &mut Path, s: Sym, v: V| match path.names.iter_mut().rev().find(|(n, _)| again && *n == s) {
            Some((_, old)) => *old = v,
            None => path.names.push((s, v)),
        };
        match (&pat.kind, v) {
            (PatKind::Wildcard | PatKind::Unit, _) => vec![path],
            (PatKind::Bind(s), v) => {
                give(&mut path, *s, v.clone());
                vec![path]
            }
            (PatKind::Int(n), V::Int(p)) => {
                let b = self.fact(Fact::equal(p, &Poly::constant(i128::from(*n)), true));
                self.assume(&mut path, &b);
                self.alive(path)
            }
            (PatKind::Bool(x), v) => {
                let b = self.truth(v);
                let b = if *x { b } else { self.not(&b) };
                self.assume(&mut path, &b);
                self.alive(path)
            }
            (PatKind::Range(ast::Num::Int(a), ast::Num::Int(b)), V::Int(p)) => {
                let (a, b) = (Poly::constant(i128::from(*a)), Poly::constant(i128::from(*b)));
                for f in [Fact::at_least(p, &a, 0), Fact::at_least(&b, p, 0)] {
                    let b = self.fact(f);
                    self.assume(&mut path, &b);
                }
                self.alive(path)
            }
            (PatKind::Or(pats), v) => {
                if let Some(not) = self.not_taken(pat, v, &mut path) {
                    let mut names = Vec::new();
                    pat.bindings(&mut names);
                    if names.is_empty() {
                        let b = self.not(&not);
                        self.assume(&mut path, &b);
                        return self.alive(path);
                    }
                }
                pats.iter().flat_map(|p| self.bind(p, v, path.clone(), again)).collect()
            }
            (PatKind::Text(t), V::Thing(id)) if self.is_text(*id) => {
                let t = self.written_text(t);
                let b = self.equal(v, &t);
                self.assume(&mut path, &b);
                self.alive(path)
            }
            // `"Mr " + name`
            (PatKind::Prefix(t, rest), V::Thing(id)) if self.is_text(*id) => {
                let left = self.length(*id).plus(-1, &Poly::constant(t.chars().count() as i128));
                let Some(left) = left else {
                    let v = self.thing();
                    return self.bind(rest, &v, path, again);
                };
                let b = self.fact(Fact::at_least(&left, &Poly::constant(0), 0));
                self.assume(&mut path, &b);
                let v = self.new_text(left);
                self.alive(path).into_iter().flat_map(|path| self.bind(rest, &v, path, again)).collect()
            }
            (PatKind::Ctor(name, pats), v) => {
                let ctor = self.ctor(*name, pat.span);
                if let Some((known, i)) = ctor.filter(|(known, i)| known.variants[*i].1.len() == pats.len()) {
                    let b = self.is_case(v, &known, i, &mut path);
                    self.assume(&mut path, &b);
                    let mut out = Vec::new();
                    for mut path in self.alive(path) {
                        let parts = self.fields_of(v, &known, i, &mut path);
                        out.extend(self.bind_all(pats, &parts, path, again));
                    }
                    return out;
                }
                if let Some((parts, b)) = self.choice_pattern(&name.name(), pats, v).filter(|_| self.ctor(*name, pat.span).is_none()) {
                    self.assume(&mut path, &b);
                    let mut out = Vec::new();
                    for mut path in self.alive(path) {
                        self.weighs_more(v, &parts, &mut path);
                        out.extend(self.bind_all(pats, &parts, path, again));
                    }
                    return out;
                }
                let parts: Vec<V> = pats.iter().map(|_| self.thing()).collect();
                self.bind_all(pats, &parts, path, again)
            }
            (PatKind::List(pats, rest), V::Thing(id)) => {
                let len = self.length(*id);
                let count = Poly::constant(pats.len() as i128);
                let b = match rest {
                    None => Fact::equal(&len, &count, true),
                    Some(_) => Fact::at_least(&len, &count, 0),
                };
                let b = self.fact(b);
                self.assume(&mut path, &b);
                let parts: Vec<V> = pats.iter().map(|_| self.element(*id, &mut path)).collect();
                if let Some(Some((s, _))) = rest {
                    let more = self.fresh();
                    if let Some(t) = self.types.get(id).cloned() {
                        self.types.insert(more, t);
                    }
                    if let Some(left) = len.plus(-1, &count) {
                        self.lengths.insert(more, left);
                    }
                    let mut all = parts.clone();
                    all.push(V::Thing(more));
                    if !pats.is_empty() {
                        self.weighs_more(v, &all, &mut path);
                    }
                    give(&mut path, *s, V::Thing(more));
                } else {
                    self.weighs_more(v, &parts, &mut path);
                }
                if self.never(&path, 1) {
                    return Vec::new();
                }
                self.bind_all(pats, &parts, path, again)
            }
            (PatKind::Record(fields), V::Thing(id)) => {
                let Some(parts) = self.field_patterns(*id, fields) else { return Vec::new() };
                // (A field written twice is only one part.)
                let is_new = |i: usize| fields[..i].iter().all(|f| f.0 != fields[i].0);
                let values: Vec<V> = parts.iter().enumerate().filter(|(i, _)| is_new(*i)).map(|(_, (_, v))| v.clone()).collect();
                self.weighs_more(v, &values, &mut path);
                let mut paths = vec![path];
                for (p, v) in parts {
                    paths = paths.into_iter().flat_map(|path| self.bind(p, &v, path, again)).collect();
                }
                paths
            }
            _ => {
                let mut names = Vec::new();
                pat.bindings(&mut names);
                for (s, _) in names {
                    let v = self.thing();
                    give(&mut path, s, v);
                }
                vec![path]
            }
        }
    }

    fn bind_all(&mut self, pats: &[Pattern], parts: &[V], path: Path, again: bool) -> Vec<Path> {
        let mut paths = vec![path];
        for (p, v) in pats.iter().zip(parts) {
            paths = paths.into_iter().flat_map(|path| self.bind(p, v, path, again)).collect();
        }
        paths
    }

    fn alive(&mut self, path: Path) -> Vec<Path> {
        if self.never(&path, 1) {
            Vec::new()
        } else {
            vec![path]
        }
    }

    /// The number of elements of a value: only for one that has some.
    fn length(&mut self, id: u32) -> Poly {
        if let Some(p) = self.lengths.get(&id) {
            return p.clone();
        }
        let p = Poly::atom(self.fresh());
        self.lengths.insert(id, p.clone());
        p
    }

    fn known_length(&mut self, id: u32, path: &mut Path) -> Poly {
        let len = self.length(id);
        let zero = Poly::constant(0);
        let b = self.fact(Fact::at_least(&len, &zero, 0));
        self.assume(path, &b);
        if let Some((from, to)) = self.ranges.get(&id).cloned() {
            // 1..3 has 3 elements, and 3..1 none.
            if let Some(count) = to.plus(-1, &from).and_then(|p| p.plus(1, &Poly::constant(1))) {
                let enough = self.fact(Fact::at_least(&len, &count, 0));
                self.assume(path, &enough);
                let exact = [&count, &zero].map(|n| self.fact(Fact::equal(&len, n, true)));
                self.assume(path, &B::Any(exact.to_vec()));
            }
        }
        len
    }

    /// One element of a list, any of them.
    fn element(&mut self, id: u32, path: &mut Path) -> V {
        let v = self.element_of(id, path);
        self.weighs_more(&V::Thing(id), std::slice::from_ref(&v), path);
        v
    }

    fn element_of(&mut self, id: u32, path: &mut Path) -> V {
        // (Any of them, even for a short list.)
        let each = std::mem::replace(&mut self.each, 1);
        let mut all = self.elements(id, path, 0);
        self.each = each;
        if let [(p, v)] = &mut all[..] {
            let names = std::mem::take(&mut path.names);
            *path = Path { names, ..std::mem::take(p) };
            return v.clone();
        }
        let shape = self.common(&all);
        self.of_shape(&shape, path)
    }

    /// The same, one path for each kind of element.
    fn elements(&mut self, id: u32, path: &Path, depth: u32) -> Vec<(Path, V)> {
        let mut path = path.clone();
        let origin = self.origins.get(&id).cloned();
        let mut out = match origin {
            _ if depth > 6 => vec![(path, self.thing())],
            Some(Origin::Of(of)) => self.elements(of, &path, depth + 1),
            Some(Origin::Kept(of, f, around)) => {
                let mut out = Vec::new();
                for (p, v) in self.elements(of, &path, depth + 1) {
                    out.extend(self.where_true(&f, &around, v, p));
                }
                out
            }
            Some(Origin::Each(of, f, around)) => {
                let mut out = Vec::new();
                for (p, v) in self.elements(of, &path, depth + 1) {
                    match self.apply(&f, &around, v, &p) {
                        Some(all) => out.extend(all),
                        None => out.push((p, self.thing())),
                    }
                }
                out
            }
            Some(Origin::Both(lists, values)) => {
                let mut out: Vec<_> = values.into_iter().map(|v| (path.clone(), v)).collect();
                for of in lists {
                    out.extend(self.elements(of, &path, depth + 1));
                }
                out
            }
            Some(Origin::Shaped(shape)) => {
                let v = self.of_shape(&shape, &mut path);
                vec![(path, v)]
            }
            Some(Origin::Keys(of)) => {
                let v = self.any_key(of, &mut path);
                vec![(path, v)]
            }
            Some(Origin::Values(of)) => {
                let key = self.any_key(of, &mut path);
                let v = self.value_at(of, &key, &mut path, 0);
                vec![(path, v)]
            }
            Some(Origin::Unknown) | None => match self.lists.get(&id) {
                // (A few values written there: each one.)
                Some(all) if (1..=self.each).contains(&all.len()) => all.iter().map(|v| (path.clone(), v.clone())).collect(),
                _ => {
                    let v = self.plain_element(id, &mut path);
                    vec![(path, v)]
                }
            },
        };
        // What `all(xs f)` said of them.
        let said: Vec<(Rc<FnDef>, Names)> = self
            .alls
            .iter()
            .filter(|(_, (of, ..))| *of == id)
            .map(|(q, (_, f, n))| (*q, f.clone(), n.clone()))
            .filter_map(|(q, f, n)| {
                let path = &out.first()?.0;
                (path.sure.get(&q) == Some(&true)).then_some((f, n))
            })
            .collect();
        for (f, around) in said {
            out = out.into_iter().flat_map(|(p, v)| self.where_true(&f, &around, v, p)).collect();
        }
        if out.len() > 8 {
            // Too many cases: only what is common to all is kept.
            let shape = self.common(&out);
            let (first, _) = out.swap_remove(0);
            let mut path = Path { facts: Vec::new(), any: Vec::new(), sure: BTreeMap::new(), ..first };
            let v = self.of_shape(&shape, &mut path);
            out = vec![(path, v)];
        }
        if depth == 0 {
            for (p, v) in &mut out {
                self.weighs_more(&V::Thing(id), std::slice::from_ref(v), p);
            }
        }
        out
    }

    /// The kind of all these values.
    fn common(&mut self, all: &[(Path, V)]) -> Shape {
        let mut shape = if all.is_empty() { Shape::Any } else { Shape::None };
        for (p, v) in all {
            shape = shape.with(&self.shape(v, p, 0));
        }
        shape
    }

    /// What the function gives for this value; `None` when it is not followed.
    fn apply(&mut self, def: &Rc<FnDef>, around: &Names, v: V, path: &Path) -> Option<Vec<(Path, V)>> {
        let [one] = &def.clauses[..] else { return None };
        if def.is_async || !def.takes(1) || one.params.len() != 1 || self.applied >= 3 {
            return None;
        }
        // (The places in its code are looked at elsewhere, for any value.)
        let now = self.now.clone();
        let frame = self.ends.frame.take();
        let out = self.applied_to(def, around, &[v], path);
        self.ends.frame = frame;
        self.now = now;
        Some(out)
    }

    /// The same, looking at the places in its code.
    fn applied_to(&mut self, def: &Rc<FnDef>, around: &Names, vs: &[V], path: &Path) -> Vec<(Path, V)> {
        let one = &def.clauses[0];
        self.applied += 1;
        let ensures: Vec<&ast::Promise> = promised(def, PromiseKind::Ensures).collect();
        let mut out = Vec::new();
        let inside = Path { names: around.to_vec(), certain: false, ..path.clone() };
        let mut vs = vs.to_vec();
        while vs.len() < one.params.len() {
            let v = self.thing();
            vs.push(v);
        }
        for p in self.bind_all(&one.params, &vs, inside, false) {
            let given = p.names.clone();
            for (mut p, end) in self.eval(&one.body, p) {
                if let Out::Value(v) | Out::Return(v) = end {
                    p.names = path.names.clone();
                    if ensures.is_empty() {
                        out.push((p, v));
                    } else {
                        let name = def.name.map_or_else(|| "fn".into(), |n| n.name());
                        out.extend(self.promised_of(&ensures, &name, &given, v, p));
                    }
                }
            }
        }
        self.applied -= 1;
        out
    }

    /// The result of a call that came back is as the function says.
    fn promised_of(&mut self, ensures: &[&ast::Promise], name: &str, given: &[(Sym, V)], result: V, path: Path) -> Vec<(Path, V)> {
        let mut names = vec![(Sym::new("result"), result.clone())];
        names.extend(given.iter().cloned());
        let mut after = vec![path];
        for p in ensures {
            let mut next = Vec::new();
            for path in after {
                for (mut path, b) in self.condition(p.written(), names.clone(), &path) {
                    self.assume(&mut path, &b);
                    path.relies.insert(format!("{name} ensures {}", ast::short_text(p.at)).into());
                    next.push(path);
                }
            }
            after = self.few(next);
        }
        after.into_iter().map(|path| (path, result.clone())).collect()
    }

    /// The paths where the function is true for this value, which stays the same.
    fn where_true(&mut self, def: &Rc<FnDef>, around: &Names, v: V, path: Path) -> Vec<(Path, V)> {
        let Some(all) = self.apply(def, around, v.clone(), &path) else { return vec![(path, v)] };
        let mut out = Vec::new();
        for (p, answer) in all {
            let b = self.truth(&answer);
            out.extend(self.branch(p, &b, true).map(|p| (p, v.clone())));
        }
        out
    }

    /// Is the function true for every element of this list?
    fn every(&mut self, id: u32, def: &Rc<FnDef>, around: &Names, path: &Path) -> B {
        let values = match (self.lists.get(&id), self.origins.get(&id)) {
            (Some(all), _) if all.len() <= 30 => Some((Vec::new(), all.clone())),
            (_, Some(Origin::Both(lists, all))) => Some((lists.clone(), all.clone())),
            _ => None,
        };
        let holds = |r: &mut Self, v: V, path: &Path| match r.apply(def, around, v, path) {
            Some(all) => {
                let answers: Vec<(Path, B)> = all.into_iter().map(|(p, v)| (p, r.truth(&v))).collect();
                if let [(_, B::Is(false))] = answers[..] {
                    return B::Is(false);
                }
                if answers.iter().all(|(p, b)| r.proved(p, b)) {
                    B::Is(true)
                } else {
                    B::Any(Vec::new())
                }
            }
            None => B::Any(Vec::new()),
        };
        let mut unsure = false;
        if let Some((lists, values)) = values {
            for v in values {
                match holds(self, v, path) {
                    B::Is(true) => {}
                    B::Is(false) => return B::Is(false),
                    _ => unsure = true,
                }
            }
            for of in lists {
                // (One of its elements may be missing: false for sure is not known.)
                unsure |= !matches!(self.every(of, def, around, path), B::Is(true));
            }
        } else {
            for (p, v) in self.elements(id, path, 0) {
                unsure |= !matches!(holds(self, v, &p), B::Is(true));
            }
        }
        if !unsure {
            return B::Is(true);
        }
        let answer = self.fresh();
        self.alls.insert(answer, (id, def.clone(), around.clone()));
        B::Sure(answer, true)
    }

    /// A new list, whose elements come from there.
    fn list(&mut self, from: Origin, len: Poly) -> V {
        let id = self.fresh();
        self.origins.insert(id, from);
        self.lengths.insert(id, len);
        V::Thing(id)
    }

    /// The same, with at most as many elements as this number.
    fn part(&mut self, from: Origin, most: &Poly, path: &mut Path) -> V {
        let len = Poly::atom(self.fresh());
        for f in [Fact::at_least(&len, &Poly::constant(0), 0), Fact::at_least(most, &len, 0)] {
            let b = self.fact(f);
            self.assume(path, &b);
        }
        self.list(from, len)
    }

    fn plain_element(&mut self, id: u32, path: &mut Path) -> V {
        if self.is_text(id) {
            return self.new_text(Poly::constant(1));
        }
        if let Some((from, to)) = self.ranges.get(&id).cloned() {
            let v = Poly::atom(self.fresh());
            for f in [Fact::at_least(&v, &from, 0), Fact::at_least(&to, &v, 0)] {
                let b = self.fact(f);
                self.assume(path, &b);
            }
            return V::Int(v);
        }
        if let Some(all) = self.lists.get(&id) {
            let numbers: Option<Vec<Poly>> = all
                .iter()
                .map(|v| match v {
                    V::Int(p) => Some(p.clone()),
                    _ => None,
                })
                .collect();
            let Some(numbers) = numbers else {
                let shape = self.elements_shape(id, path, 0);
                return self.of_shape(&shape, path);
            };
            let v = Poly::atom(self.fresh());
            let known = numbers.iter().map(Poly::value).collect::<Option<Vec<i128>>>();
            if let Some((least, most)) = known.and_then(|k| Some((*k.iter().min()?, *k.iter().max()?))) {
                for f in [Fact::at_least(&v, &Poly::constant(least), 0), Fact::at_least(&Poly::constant(most), &v, 0)] {
                    let b = self.fact(f);
                    self.assume(path, &b);
                }
            }
            return V::Int(v);
        }
        let ty = self.types.get(&id).and_then(|t| match &t.kind {
            TypeKind::List(t) => Some(Rc::new((**t).clone())),
            TypeKind::Named(n, args) if &*n.name() == "List" && args.len() == 1 => Some(Rc::new(args[0].clone())),
            _ => None,
        });
        self.of_type(ty.as_ref(), "an element", path)
    }

    /// Is it a list or a text for sure, whose `[i]` counts its elements?
    fn is_counted(&self, id: u32) -> bool {
        let listed = |t: &Rc<TypeExpr>| match &t.kind {
            TypeKind::List(_) => true,
            TypeKind::Named(n, _) => self.type_named(*n, t.span).is_none() && matches!(&*n.name(), "List" | "Text"),
            _ => false,
        };
        self.is_list(id) || self.is_text(id) || self.types.get(&id).is_some_and(listed)
    }

    /// Is it a list for sure?
    fn is_list(&self, id: u32) -> bool {
        let listed = |t: &Rc<TypeExpr>| match &t.kind {
            TypeKind::List(_) => true,
            TypeKind::Named(n, _) => self.type_named(*n, t.span).is_none() && &*n.name() == "List",
            _ => false,
        };
        self.lists.contains_key(&id)
            || self.ranges.contains_key(&id)
            || self.origins.contains_key(&id)
            || self.types.get(&id).is_some_and(listed)
    }

    // ----- code --------------------------------------------------------

    /// Follows `e`, then `f` with its value.
    fn then(&mut self, e: &Expr, path: Path, mut f: impl FnMut(&mut Self, V, Path) -> Paths) -> Paths {
        let mut out = Vec::new();
        for (p, end) in self.eval(e, path) {
            match end {
                Out::Value(v) => out.extend(f(self, v, p)),
                other => out.push((p, other)),
            }
        }
        out
    }

    /// Follows expressions one after the other, then `f` with their values.
    fn then_all(&mut self, es: &[&Expr], path: Path, f: &mut dyn FnMut(&mut Self, Vec<V>, Path) -> Paths) -> Paths {
        let mut out = Vec::new();
        let mut going = vec![(path, Vec::new())];
        for e in es {
            let mut next = Vec::new();
            for (p, vs) in going {
                for (p, end) in self.eval(e, p) {
                    match end {
                        Out::Value(v) => {
                            let mut vs: Vec<V> = vs.clone();
                            vs.push(v);
                            next.push((p, vs));
                        }
                        other => out.push((p, other)),
                    }
                }
            }
            if next.len() > PATHS {
                self.steps = 0;
                return Vec::new();
            }
            going = next;
        }
        for (p, vs) in going {
            out.extend(f(self, vs, p));
        }
        out
    }

    /// The paths where the condition `c` is `wanted`. (What `c` does before
    /// giving no value, like `?`, is left out.)
    fn decided(&mut self, c: &Expr, path: Path, wanted: bool) -> Vec<Path> {
        let mut out = Vec::new();
        for (p, end) in self.eval(c, path) {
            if let Out::Value(v) = end {
                let b = self.truth(&v);
                out.extend(self.branch(p, &b, wanted));
            }
        }
        out
    }

    fn branch(&mut self, mut path: Path, b: &B, wanted: bool) -> Option<Path> {
        if !matches!(b, B::Is(_)) {
            path.certain = false;
        }
        let b = if wanted { b.clone() } else { self.not(b) };
        self.assume(&mut path, &b);
        (!self.never(&path, 1)).then_some(path)
    }

    fn eval(&mut self, e: &Expr, path: Path) -> Paths {
        if self.steps == 0 {
            return Vec::new();
        }
        self.steps -= 1;
        let out = self.eval_one(e, path);
        if out.len() > PATHS {
            self.steps = 0;
            return Vec::new();
        }
        out
    }

    fn eval_one(&mut self, e: &Expr, path: Path) -> Paths {
        let value = |path: Path, v: V| vec![(path, Out::Value(v))];
        match &e.kind {
            ExprKind::Unit => value(path, V::Unit),
            ExprKind::Bool(b) => value(path, V::Bool(B::Is(*b))),
            ExprKind::Int(n) => value(path, V::Int(Poly::constant(i128::from(*n)))),
            ExprKind::Big(_) => {
                let v = self.int();
                value(path, v)
            }
            ExprKind::Float(x) => value(path, V::Float(*x)),
            ExprKind::Text(t) => {
                let v = self.written_text(t);
                value(path, v)
            }
            ExprKind::Symbol(s) => {
                let v = self.same_for(format!("symbol {s}"), |r| {
                    let id = r.fresh();
                    r.text_value(id, &s.name(), true);
                    V::Thing(id)
                });
                value(path, v)
            }
            ExprKind::Ctor(s) => {
                if let Some((known, i)) = self.ctor(*s, e.span) {
                    if known.variants[i].1.is_empty() {
                        return value(path, V::Made(known, i, Vec::new()));
                    }
                    // `map(xs Age)`: its values are made elsewhere.
                    if let Some(rule) = &known.rule {
                        self.unproved((e.span, What::Where, rule.span), Why::AsValue);
                    }
                }
                let v = match self.built_in_ctor(&s.name(), &[]).filter(|_| self.ctor(*s, e.span).is_none()) {
                    Some(v) => v,
                    None => self.same_for(format!("ctor {s}"), Self::thing),
                };
                value(path, v)
            }
            ExprKind::Var(s) => {
                let v = self.name(*s, e.span, &path);
                if let V::Func(def, _) = &v {
                    if !self.quiet.contains(&e.span) {
                        self.escapes(def, e.span);
                    }
                }
                value(path, v)
            }
            ExprKind::Template(parts) => {
                let inner: Vec<&Expr> = parts
                    .iter()
                    .filter_map(|p| match p {
                        TemplatePart::Expr(x) => Some(x),
                        TemplatePart::Lit(_) => None,
                    })
                    .collect();
                self.then_all(&inner, path, &mut |r, vs, mut p| {
                    let v = r.template(parts, vs, &mut p);
                    vec![(p, Out::Value(v))]
                })
            }
            ExprKind::List(items) => {
                let inner: Vec<&Expr> = items
                    .iter()
                    .map(|it| match it {
                        ListItem::One(x) | ListItem::Spread(x) => x,
                    })
                    .collect();
                let plain = items.iter().all(|it| matches!(it, ListItem::One(_)));
                self.then_all(&inner, path, &mut |r, vs, p| {
                    let id = r.fresh();
                    if plain {
                        r.lengths.insert(id, Poly::constant(vs.len() as i128));
                        r.lists.insert(id, vs);
                        return vec![(p, Out::Value(V::Thing(id)))];
                    }
                    let mut p = p;
                    let (mut lists, mut values, mut len) = (Vec::new(), Vec::new(), Some(Poly::default()));
                    for (it, v) in items.iter().zip(vs) {
                        let more = match (it, &v) {
                            (ListItem::One(_), _) => {
                                values.push(v);
                                Poly::constant(1)
                            }
                            (ListItem::Spread(_), V::Thing(of)) if r.is_list(*of) => {
                                lists.push(*of);
                                r.known_length(*of, &mut p)
                            }
                            _ => return vec![(p, Out::Value(r.thing()))],
                        };
                        len = len.and_then(|n| n.plus(1, &more));
                    }
                    let v = match len {
                        Some(n) => r.list(Origin::Both(lists, values), n),
                        None => r.thing(),
                    };
                    vec![(p, Out::Value(v))]
                })
            }
            ExprKind::Record(items) => {
                let inner: Vec<&Expr> = items
                    .iter()
                    .map(|it| match it {
                        RecordItem::Field(_, _, x) | RecordItem::Spread(x) => x,
                    })
                    .collect();
                self.then_all(&inner, path, &mut |r, vs, p| vec![(p, Out::Value(r.record_of(items, vs)))])
            }
            ExprKind::Lambda(def) => {
                let v = self.lambda(def, &path);
                self.escapes(def, e.span);
                value(path, v)
            }
            ExprKind::Call(callee, args) => self.eval_call(e, callee, args, path),
            ExprKind::Method(x, name, args, _) => {
                let inner: Vec<&Expr> = std::iter::once(&**x).chain(args).collect();
                let target = self.program_function(*name, e.span, &path);
                let known = self.is_builtin(*name, e.span, &path);
                if known {
                    if let Some(out) = self.giving(&name.name(), &inner, e.span, true, &path) {
                        return out;
                    }
                }
                self.then_all(&inner, path, &mut |r, vs, p| match &target {
                    // (A record with a field of this name gives something else.)
                    Some(def) if !matches!(vs[0], V::Thing(id) if !r.has_no_field(id, &name.name())) => {
                        r.call(&name.name(), def, &Rc::default(), vs, e.span, p)
                    }
                    Some(def) => {
                        r.call(&name.name(), def, &Rc::default(), vs, e.span, p.clone());
                        vec![(p, Out::Value(r.thing()))]
                    }
                    None if known && (is_unwrap(&name.name()) || !matches!(vs[0], V::Thing(id) if !r.has_no_field(id, &name.name()))) => {
                        r.builtin(&name.name(), vs, e.span, p)
                    }
                    None => vec![(p, Out::Value(r.thing()))],
                })
            }
            ExprKind::Field(x, name, _) => {
                let called = Sym::new(name);
                let target = self.program_function(called, e.span, &path);
                let known = self.is_builtin(called, e.span, &path);
                self.then(x, path, |r, v, mut p| {
                    // `n.half`: a call, when `n` is not a record with this field.
                    let no_field = matches!(v, V::Thing(id) if r.has_no_field(id, name))
                        || matches!(&v, V::Made(known, i, _) if !known.variants[*i].1.contains(&called))
                        || matches!(v, V::Int(_));
                    if let Some(def) = &target {
                        if no_field && def.takes(1) {
                            return r.call(name, def, &Rc::default(), vec![v], e.span, p);
                        }
                        r.escapes(def, e.span);
                    }
                    if known && (no_field || is_unwrap(name) && !matches!(v, V::Thing(id) if r.is_record(id))) {
                        return r.builtin(name, vec![v], e.span, p);
                    }
                    let v = match &v {
                        V::Made(known, i, parts) => match known.variants[*i].1.iter().position(|f| *f == called) {
                            Some(at) => parts[at].clone(),
                            None => r.about(&format!("field {name}"), &[&v], Self::thing),
                        },
                        V::Thing(id) => {
                            // (`Dot.w` calls the function `w`, if there is one.)
                            let function = known || target.is_some();
                            let v = if function { None } else { r.case_field(&v, called, &mut p) };
                            v.unwrap_or_else(|| r.field(*id, name, function))
                        }
                        _ => r.about(&format!("field {name}"), &[&v], Self::thing),
                    };
                    vec![(p, Out::Value(v))]
                })
            }
            ExprKind::Index(xs, i) => self.then_all(&[xs, i], path, &mut |r, vs, p| r.index(e.span, &vs[0], &vs[1], p)),
            ExprKind::Unary(op, x) => self.then(x, path, |r, v, p| {
                let v = match (op, &v) {
                    (UnOp::Neg, V::Int(n)) => match Poly::default().plus(-1, n) {
                        Some(n) => V::Int(n),
                        None => r.int(),
                    },
                    (UnOp::Neg, V::Float(x)) => V::Float(-x),
                    (UnOp::Not, v) => {
                        let b = r.truth(v);
                        V::Bool(r.not(&b))
                    }
                    _ => r.thing(),
                };
                vec![(p, Out::Value(v))]
            }),
            ExprKind::Binary(op @ (BinOp::And | BinOp::Or), a, b, _) => self.then(a, path, |r, v, p| {
                let first = r.truth(&v);
                let on = *op == BinOp::And;
                let mut out = Vec::new();
                // The second one is only computed when the first one does not decide.
                if let Some(p) = r.branch(p.clone(), &first, on) {
                    out.extend(r.then(b, p, |r, v, p| {
                        let b = r.truth(&v);
                        vec![(p, Out::Value(V::Bool(b)))]
                    }));
                }
                out.extend(r.branch(p, &first, !on).map(|p| (p, Out::Value(V::Bool(B::Is(!on))))));
                out
            }),
            ExprKind::Binary(op, a, b, _) => self.then_all(&[a, b], path, &mut |r, vs, p| r.operation(*op, e.span, &vs[0], &vs[1], p)),
            ExprKind::If(c, a, b) => self.then(c, path, |r, v, p| {
                let cond = r.truth(&v);
                let mut out = Vec::new();
                if let Some(p) = r.branch(p.clone(), &cond, true) {
                    out.extend(r.eval(a, p));
                }
                if let Some(p) = r.branch(p, &cond, false) {
                    out.extend(r.eval(b, p));
                }
                out
            }),
            ExprKind::Match(x, arms) => self.then(x, path, |r, v, p| {
                let mut out = Vec::new();
                let mark = p.names.len();
                let mut rest = vec![Path { certain: false, ..p }];
                for arm in arms {
                    for start in &rest {
                        for p in r.bind(&arm.pat, &v, start.clone(), false) {
                            let ready = match &arm.guard {
                                Some(g) => r.decided(g, p, true),
                                None => vec![p],
                            };
                            for p in ready {
                                for (mut p, end) in r.eval(&arm.body, p) {
                                    p.names.truncate(mark);
                                    out.push((p, end));
                                }
                            }
                        }
                    }
                    // The next cases: not this one.
                    rest = r.others(std::slice::from_ref(&arm.pat), arm.guard.as_ref(), std::slice::from_ref(&v), rest);
                    if rest.is_empty() {
                        break;
                    }
                }
                out
            }),
            ExprKind::For(xs, body) => self.then(xs, path, |r, v, p| r.turns(Some(&v), None, body, e.span, p)),
            ExprKind::While(c, body) => self.turns(None, Some(c), body, e.span, path),
            ExprKind::Return(x) => {
                self.eval(x, path).into_iter().map(|(p, out)| (p, if let Out::Value(v) = out { Out::Return(v) } else { out })).collect()
            }
            ExprKind::Break => vec![(path, Out::Break)],
            ExprKind::Continue => vec![(path, Out::Continue)],
            ExprKind::Block(stmts) => self.block(stmts, path),
            ExprKind::Change(c) => {
                let inner: Vec<&Expr> = c.inner().collect();
                self.then_all(&inner, path, &mut |r, vs, p| r.change(c, &vs, p))
            }
            ExprKind::Promise(p) => {
                if p.kind == PromiseKind::Ensures {
                    // Looked at when the function gives its result.
                    return value(path, V::Unit);
                }
                let names = path.names.clone();
                let mut out = Vec::new();
                for (mut q, b) in self.condition(p.written(), names, &path) {
                    self.assume(&mut q, &b);
                    q.relies.insert(format!("{} {}", p.kind.word(), ast::short_text(p.at)).into());
                    if !self.never(&q, 1) {
                        out.push((q, Out::Value(V::Unit)));
                    }
                }
                out
            }
            ExprKind::Try(x) => self.then(x, path, |r, v, p| r.tried(v, p)),
            ExprKind::Range(a, b) => self.then_all(&[a, b], path, &mut |r, vs, p| {
                let id = r.fresh();
                if let (V::Int(a), V::Int(b)) = (&vs[0], &vs[1]) {
                    r.ranges.insert(id, (a.clone(), b.clone()));
                }
                vec![(p, Out::Value(V::Thing(id)))]
            }),
        }
    }

    /// What a name is here.
    fn name(&mut self, s: Sym, at: Span, path: &Path) -> V {
        if let Some((_, v)) = path.names.iter().rev().find(|(n, _)| *n == s) {
            if let (V::Func(..), Some(met)) = (v, &mut self.met_names) {
                met.insert(at);
            }
            return v.clone();
        }
        let Some(scope) = self.world.get(&at.file) else { return self.thing() };
        if let Some(def) = scope.functions.get(&s) {
            return V::Func(def.clone(), Rc::default());
        }
        match scope.values.get(&s) {
            Some(Some(n)) => V::Int(Poly::constant(i128::from(*n))),
            Some(None) => self.thing(),
            None => self.same_for(format!("name {s}"), Self::thing),
        }
    }

    /// A function written here: followed once, for any call.
    fn lambda(&mut self, def: &Rc<FnDef>, path: &Path) -> V {
        let around = self.around(path, def.span);
        let start = Path { certain: false, ..path.clone() };
        self.function(def, &around, start);
        V::Func(def.clone(), around)
    }

    fn eval_call(&mut self, e: &Expr, callee: &Expr, args: &[Expr], path: Path) -> Paths {
        let args: Vec<&Expr> = args.iter().collect();
        match &callee.kind {
            ExprKind::Var(s) => {
                let target = self.name(*s, callee.span, &path);
                let builtin = self.is_builtin(*s, callee.span, &path);
                if builtin {
                    if let Some(out) = self.giving(&s.name(), &args, e.span, false, &path) {
                        return out;
                    }
                }
                let given = self.given_through(&target, &args, &path);
                self.quiet.extend(given.iter().map(|(i, ..)| args[*i].span));
                let out = self.then_all(&args, path, &mut |r, vs, mut p| match &target {
                    V::Func(def, around) => {
                        r.look_through(&target, &vs, &args, &given, &p);
                        r.call(&s.name(), def, around, vs, e.span, p)
                    }
                    _ if builtin => r.builtin(&s.name(), vs, e.span, p),
                    f => {
                        let v = r.typed_result(f, &s.name(), &mut p).unwrap_or_else(|| r.thing());
                        vec![(p, Out::Value(v))]
                    }
                });
                self.quiet.retain(|at| !given.iter().any(|(i, ..)| args[*i].span == *at));
                out
            }
            ExprKind::Ctor(c) => {
                let target = self.ctor(*c, callee.span);
                self.then_all(&args, path, &mut |r, vs, p| match &target {
                    Some((known, i)) if known.variants[*i].1.len() == vs.len() => r.make(known, *i, vs, e.span, p),
                    None => {
                        let v = r.built_in_ctor(&c.name(), &vs);
                        vec![(p, Out::Value(v.unwrap_or_else(|| r.thing())))]
                    }
                    _ => vec![(p, Out::Value(r.thing()))],
                })
            }
            _ => {
                let all: Vec<&Expr> = std::iter::once(callee).chain(args).collect();
                self.then_all(&all, path, &mut |r, vs, p| match &vs[0] {
                    V::Func(def, around) => r.call("fn", def, around, vs[1..].to_vec(), e.span, p),
                    _ => vec![(p, Out::Value(r.thing()))],
                })
            }
        }
    }

    /// `Age(3)`: the condition of the type is looked at.
    fn make(&mut self, known: &Rc<Known>, i: usize, parts: Vec<V>, at: Span, path: Path) -> Paths {
        let (ctor, fields, _) = &known.variants[i];
        let Some(rule) = &known.rule else { return vec![(path, Out::Value(V::Made(known.clone(), i, parts)))] };
        let names: Vec<(Sym, V)> = fields.iter().copied().zip(parts.iter().cloned()).collect();
        let mut out = Vec::new();
        for (mut p, b) in self.condition(&rule.clauses[0].body, names.clone(), &path) {
            let used = used(&rule.clauses[0].body, &names);
            self.judge((at, What::Where, rule.span), &b, &p, &used);
            self.after(&mut p, &b);
            p.relies.insert(format!("{ctor}: {}", ast::rule_text(rule)).into());
            out.push((p, Out::Value(V::Made(known.clone(), i, parts.clone()))));
        }
        out
    }

    /// The built-in functions whose result says something.
    fn builtin(&mut self, name: &str, vs: Vec<V>, at: Span, mut path: Path) -> Paths {
        let zero = Poly::constant(0);
        if let ("await", [V::Thing(id)]) = (name, &vs[..]) {
            // It has kept what its function ensures. (Before the `await`,
            // nothing says that it will.)
            if let Some((def, given)) = self.tasks.get(id).cloned() {
                return self.result_of(&def, &given, path).into_iter().map(|(p, v)| (p, Out::Value(v))).collect();
            }
        }
        if let (true, Some(v)) = (is_unwrap(name), vs.first()) {
            return self.unwrapped(at, v, path);
        }
        if let Some(V::Thing(id)) = vs.first() {
            let known = if self.is_list(*id) {
                self.list_builtin(name, *id, &vs[1..], &mut path)
            } else if self.is_text(*id) {
                self.text_builtin(name, *id, &vs[1..], &mut path)
            } else {
                self.choice_builtin(name, &vs, &mut path)
            };
            if let Some(v) = known {
                return vec![(path, Out::Value(v))];
            }
        }
        if let Some(v) = self.as_text(name, &vs, &mut path) {
            return vec![(path, Out::Value(v))];
        }
        if let Some(v) = self.parts_builtin(name, &vs, &mut path) {
            return vec![(path, Out::Value(v))];
        }
        let v = match (name, &vs[..]) {
            ("len", [V::Thing(id)]) => V::Int(self.known_length(*id, &mut path)),
            ("len", _) => self.int(),
            ("is_empty", [V::Thing(id)]) => {
                let len = self.known_length(*id, &mut path);
                V::Bool(self.fact(Fact::equal(&len, &zero, true)))
            }
            ("abs", [V::Int(x)]) => {
                let minus = zero.plus(-1, x);
                self.one_of(&[Some(x.clone()), minus], true, &mut path)
            }
            ("max", [V::Int(a), V::Int(b)]) => self.one_of(&[Some(a.clone()), Some(b.clone())], true, &mut path),
            ("min", [V::Int(a), V::Int(b)]) => self.one_of(&[Some(a.clone()), Some(b.clone())], false, &mut path),
            ("is_even" | "is_odd", [V::Int(x)]) => {
                let two = Poly::constant(2);
                let (_, left) = self.divided(x, &two, &mut path);
                V::Bool(self.fact(Fact::equal(&left, &Poly::constant(i128::from(name == "is_odd")), true)))
            }
            _ if !only_computes(name) => self.thing(),
            _ => self.about(name, &vs.iter().collect::<Vec<_>>(), Self::thing),
        };
        vec![(path, Out::Value(v))]
    }

    /// The same, when the first argument is a list.
    fn list_builtin(&mut self, name: &str, id: u32, more: &[V], path: &mut Path) -> Option<V> {
        let len = self.known_length(id, path);
        let one = Poly::constant(1);
        Some(match (name, more) {
            ("all", [V::Func(f, around)]) => {
                let answer = self.every(id, f, around, path);
                V::Bool(answer)
            }
            ("map", [V::Func(f, around)]) => self.list(Origin::Each(id, f.clone(), around.clone()), len),
            ("filter" | "take_while" | "drop_while", [V::Func(f, around)]) => {
                let from = if name == "drop_while" { Origin::Of(id) } else { Origin::Kept(id, f.clone(), around.clone()) };
                self.part(from, &len, path)
            }
            ("map", [f @ V::Thing(_)]) if self.gives_type(f).is_some() => {
                let id = self.fresh();
                self.types.extend(self.gives_type(f).map(|t| (id, t)));
                self.lengths.insert(id, len);
                V::Thing(id)
            }
            ("sum", [V::Func(f, around)]) => {
                let V::Thing(all) = self.list(Origin::Each(id, f.clone(), around.clone()), len) else { return None };
                return self.list_builtin("sum", all, &[], path);
            }
            ("map" | "enumerate", [] | [_]) => self.list(Origin::Unknown, len),
            ("sort" | "reverse", []) | ("sort_by", [_]) => self.list(Origin::Of(id), len),
            ("unique", []) | ("filter" | "take_while" | "drop_while", [_]) | ("slice", _) | ("remove_at", [_]) => {
                self.part(Origin::Of(id), &len, path)
            }
            ("take" | "drop", [V::Int(n)]) => {
                // The most, and the rest: `n` or `len`, when `n` is not below 0.
                let positive = self.fact(Fact::at_least(n, &Poly::constant(0), 0));
                if !self.proved(path, &positive) {
                    return Some(self.part(Origin::Of(id), &len, path));
                }
                let size = if name == "take" {
                    self.one_of(&[Some(n.clone()), Some(len)], false, path)
                } else {
                    self.one_of(&[len.plus(-1, n), Some(Poly::constant(0))], true, path)
                };
                let V::Int(size) = size else { return None };
                self.list(Origin::Of(id), size)
            }
            ("push", [v]) => self.list(Origin::Both(vec![id], vec![v.clone()]), len.plus(1, &one)?),
            ("insert_at", [_, v]) => self.list(Origin::Both(vec![id], vec![v.clone()]), len.plus(1, &one)?),
            ("min" | "max", []) => self.element(id, path),
            ("first" | "last", []) | ("get" | "find" | "find_last" | "min_by" | "max_by", [_]) => {
                return self.one_element(name, id, more, path);
            }
            ("index_of" | "last_index_of", [_]) | ("find_index", [V::Func(..)]) => self.position(id, None, path),
            ("count", _) => {
                let n = Poly::atom(self.fresh());
                for f in [Fact::at_least(&n, &Poly::constant(0), 0), Fact::at_least(&len, &n, 0)] {
                    let b = self.fact(f);
                    self.assume(path, &b);
                }
                V::Int(n)
            }
            ("sum", []) => {
                // Whole numbers, none of them below 0?
                let all = self.elements(id, path, 0);
                if !all.iter().all(|(_, v)| matches!(v, V::Int(_))) {
                    return None;
                }
                let sum = Poly::atom(self.fresh());
                let positive = all.iter().all(|(p, v)| {
                    let V::Int(n) = v else { return false };
                    let b = self.fact(Fact::at_least(n, &Poly::constant(0), 0));
                    self.proved(p, &b)
                });
                if positive {
                    let b = self.fact(Fact::at_least(&sum, &Poly::constant(0), 0));
                    self.assume(path, &b);
                }
                V::Int(sum)
            }
            _ => return None,
        })
    }

    /// The largest of these numbers (or the smallest).
    fn one_of(&mut self, numbers: &[Option<Poly>], largest: bool, path: &mut Path) -> V {
        let v = Poly::atom(self.fresh());
        let Some(numbers) = numbers.iter().cloned().collect::<Option<Vec<Poly>>>() else { return V::Int(v) };
        for n in &numbers {
            let b = self.fact(if largest { Fact::at_least(&v, n, 0) } else { Fact::at_least(n, &v, 0) });
            self.assume(path, &b);
        }
        let any: Vec<B> = numbers.iter().map(|n| self.fact(Fact::equal(&v, n, true))).collect();
        self.assume(path, &B::Any(any));
        V::Int(v)
    }

    /// `a // b` and `a % b`, for a `b` that is not 0: `a == b * q + r`, and `r`
    /// has the sign of `b`, and is closer to 0.
    fn divided(&mut self, a: &Poly, b: &Poly, path: &mut Path) -> (Poly, Poly) {
        if let (Some(a), Some(b)) = (a.value(), b.value()) {
            if b != 0 && b != -1 {
                let q = a.div_euclid(b);
                let r = a.rem_euclid(b);
                let (q, r) = if r != 0 && b < 0 { (q - 1, r + b) } else { (q, r) };
                return (Poly::constant(q), Poly::constant(r));
            }
        }
        let new = (Poly::atom(self.fresh()), Poly::atom(self.fresh()));
        let (q, r) = &self.divisions.entry((a.clone(), b.clone())).or_insert(new).clone();
        let mut know = |this: &mut Self, f: Option<Fact>| {
            let b = this.fact(f);
            this.assume(path, &b);
        };
        let whole = b.times(q).and_then(|m| m.plus(1, r)).and_then(|sum| Fact::equal(a, &sum, true));
        know(self, whole);
        let zero = Poly::constant(0);
        let sign = |this: &mut Self, path: &Path, f: Option<Fact>| {
            let b = this.fact(f);
            this.proved(path, &b)
        };
        let around = path.clone();
        if sign(self, &around, Fact::at_least(b, &zero, 1)) {
            let b1 = self.fact(Fact::at_least(r, &zero, 0));
            let b2 = self.fact(Fact::at_least(b, r, 1));
            self.assume(path, &b1);
            self.assume(path, &b2);
        } else if sign(self, &around, Fact::at_least(&zero, b, 1)) {
            let b1 = self.fact(Fact::at_least(&zero, r, 0));
            let b2 = self.fact(Fact::at_least(r, b, 1));
            self.assume(path, &b1);
            self.assume(path, &b2);
        }
        (q.clone(), r.clone())
    }

    /// Something is divided by `v` at `at`; after it, `v` is not 0.
    fn divides(&mut self, at: Span, v: &V, path: &mut Path) {
        let place = (at, What::Division, at);
        let b = match v {
            V::Int(p) => self.fact(Fact::equal(p, &Poly::constant(0), false)),
            V::Float(x) => B::Is(*x != 0.0),
            _ => B::Sure(self.fresh(), true),
        };
        let names = match v {
            V::Thing(id) => self.untyped.get(id).map(|s| (*s, v.clone())).into_iter().collect(),
            _ => Vec::new(),
        };
        self.judge(place, &b, path, &names);
        self.after(path, &b);
    }

    fn operation(&mut self, op: BinOp, at: Span, a: &V, b: &V, mut path: Path) -> Paths {
        if matches!(op, BinOp::Div | BinOp::IntDiv | BinOp::Mod) {
            self.divides(at, b, &mut path);
        }
        if let (BinOp::Add, V::Thing(x), V::Thing(y)) = (op, a, b) {
            if self.is_list(*x) && self.is_list(*y) {
                let (n, m) = (self.known_length(*x, &mut path), self.known_length(*y, &mut path));
                if let Some(len) = n.plus(1, &m) {
                    let v = self.list(Origin::Both(vec![*x, *y], Vec::new()), len);
                    return vec![(path, Out::Value(v))];
                }
            }
        }
        if op == BinOp::Add {
            if let Some(v) = self.joined_texts(a, b, &mut path) {
                return vec![(path, Out::Value(v))];
            }
        }
        let v = match (op, a, b) {
            (BinOp::Add | BinOp::Sub, V::Int(x), V::Int(y)) => match x.plus(if op == BinOp::Add { 1 } else { -1 }, y) {
                Some(p) => V::Int(p),
                None => self.int(),
            },
            (BinOp::Mul, V::Int(x), V::Int(y)) => match x.times(y) {
                Some(p) => V::Int(p),
                None => self.same_for(format!("times {x:?} {y:?}"), Self::int),
            },
            (BinOp::Pow, V::Int(x), V::Int(y)) if y.value().is_some_and(|n| (0..=4).contains(&n)) => {
                let mut p = Some(Poly::constant(1));
                for _ in 0..y.value().unwrap_or(0) {
                    p = p.and_then(|p| p.times(x));
                }
                match p {
                    Some(p) => V::Int(p),
                    None => self.int(),
                }
            }
            (BinOp::IntDiv, V::Int(x), V::Int(y)) => V::Int(self.divided(x, y, &mut path).0),
            (BinOp::Mod, V::Int(x), V::Int(y)) => V::Int(self.divided(x, y, &mut path).1),
            (BinOp::Eq | BinOp::Ne, V::Int(x), V::Int(y)) => V::Bool(self.fact(Fact::equal(x, y, op == BinOp::Eq))),
            (BinOp::Lt, V::Int(x), V::Int(y)) => V::Bool(self.fact(Fact::at_least(y, x, 1))),
            (BinOp::Le, V::Int(x), V::Int(y)) => V::Bool(self.fact(Fact::at_least(y, x, 0))),
            (BinOp::Gt, V::Int(x), V::Int(y)) => V::Bool(self.fact(Fact::at_least(x, y, 1))),
            (BinOp::Ge, V::Int(x), V::Int(y)) => V::Bool(self.fact(Fact::at_least(x, y, 0))),
            (BinOp::Eq | BinOp::Ne, V::Bool(B::Is(x)), V::Bool(B::Is(y))) => V::Bool(B::Is((x == y) == (op == BinOp::Eq))),
            (BinOp::Eq | BinOp::Ne, V::Bool(x), V::Bool(B::Is(y))) => {
                V::Bool(if *y == (op == BinOp::Eq) { x.clone() } else { self.not(x) })
            }
            (BinOp::Eq, ..) => V::Bool(self.equal(a, b)),
            (BinOp::Ne, ..) => {
                let equal = self.equal(a, b);
                V::Bool(self.not(&equal))
            }
            (BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge, ..) => V::Bool(self.sure(op.symbol(), &[a, b])),
            _ => self.about(op.symbol(), &[a, b], Self::thing),
        };
        vec![(path, Out::Value(v))]
    }

    /// `xs[i]`: from `-len(xs)` to `len(xs) - 1`.
    fn index(&mut self, at: Span, xs: &V, i: &V, mut path: Path) -> Paths {
        let place = (at, What::Index, at);
        if let V::Thing(id) = xs {
            if self.is_dict(*id) || self.is_record(*id) {
                return self.key_index(at, *id, i, path);
            }
        }
        let (V::Thing(id), V::Int(i)) = (xs, i) else {
            self.unproved(place, Why::Unknown);
            let v = self.thing();
            return vec![(path, Out::Value(v))];
        };
        // (`d[3]` of a dictionary asks for a key.)
        if !self.is_counted(*id) {
            let why = self.untyped.get(id).map_or(Why::Unknown, |s| Why::NoType(*s));
            self.unproved(place, why);
            let v = self.thing();
            return vec![(path, Out::Value(v))];
        }
        let len = self.known_length(*id, &mut path);
        let low = self.fact(len.plus(1, i).and_then(|p| Fact::at_least(&p, &Poly::constant(0), 0)));
        let high = self.fact(Fact::at_least(&len, i, 1));
        // Both must be true: the first one that is not proved is the one shown.
        let both = if self.proved(&path, &low) { &high } else { &low };
        self.judge(place, both, &path, &[]);
        self.after(&mut path, &low);
        self.after(&mut path, &high);
        let v = self.element(*id, &mut path);
        vec![(path, Out::Value(v))]
    }

    fn block(&mut self, stmts: &[Stmt], path: Path) -> Paths {
        let mark = path.names.len();
        let mut out = Vec::new();
        let mut going = vec![(path, V::Unit)];
        for (i, s) in stmts.iter().enumerate() {
            let mut next = Vec::new();
            for (mut p, _) in going {
                // Functions that follow each other see each other.
                if matches!(s, Stmt::Fn(_)) && (i == 0 || !matches!(stmts[i - 1], Stmt::Fn(_))) {
                    self.local_functions(&stmts[i..], &mut p);
                }
                for (p, end) in self.stmt(s, p, true) {
                    match end {
                        Out::Value(v) => next.push((p, v)),
                        other => out.push((p, other)),
                    }
                }
            }
            if next.len() > PATHS {
                self.steps = 0;
                return Vec::new();
            }
            going = next;
        }
        out.extend(going.into_iter().map(|(p, v)| (p, Out::Value(v))));
        for (p, _) in &mut out {
            p.names.truncate(mark);
        }
        out
    }

    /// The functions at the start of `stmts`, defined in a block.
    fn local_functions(&mut self, stmts: &[Stmt], path: &mut Path) {
        let defs: Vec<&Rc<FnDef>> = stmts
            .iter()
            .map_while(|s| match s {
                Stmt::Fn(d) => Some(d),
                _ => None,
            })
            .collect();
        // For each other, they are functions of which nothing is known.
        for d in &defs {
            let v = self.thing();
            path.names.extend(d.name.map(|n| (n, v)));
        }
        for d in &defs {
            let named = |s: Sym| defs.iter().any(|d| d.name == Some(s));
            if defs.iter().any(|d| d.clauses.iter().any(|c| mentions(&c.body, &named))) {
                for p in promised(d, PromiseKind::Requires) {
                    self.unproved((p.at, What::Requires, p.at), Why::NotFollowed);
                }
            }
        }
    }

    fn stmt(&mut self, s: &Stmt, path: Path, inner: bool) -> Paths {
        match s {
            Stmt::Expr(e) => self.eval(e, path),
            Stmt::Fn(def) => {
                let mut path = path;
                let v = self.lambda(def, &path);
                debug_assert!(inner, "the functions of the file are followed alone");
                path.names.extend(def.name.map(|n| (n, v)));
                vec![(path, Out::Value(V::Unit))]
            }
            Stmt::Let(pat, e) => {
                if let (PatKind::Bind(_), ExprKind::Lambda(def)) = (&pat.kind, &e.kind) {
                    let v = self.lambda(def, &path);
                    // It may be called by its name from inside.
                    let name = |s: Sym| matches!(&pat.kind, PatKind::Bind(b) if *b == s);
                    if def.clauses.iter().any(|c| mentions(&c.body, &name)) {
                        self.escapes(def, e.span);
                    }
                    return self.bind(pat, &v, path, true).into_iter().map(|p| (p, Out::Value(V::Unit))).collect();
                }
                self.then(e, path, |r, v, p| r.bind(pat, &v, p, true).into_iter().map(|p| (p, Out::Value(V::Unit))).collect())
            }
        }
    }

    // ----- loops -------------------------------------------------------

    /// A loop: the names it changes may have any value at the start of a turn,
    /// where its invariants are true.
    fn turns(&mut self, xs: Option<&V>, cond: Option<&Expr>, body: &Expr, at: Span, path: Path) -> Paths {
        let (pat, body) = match (&body.kind, xs) {
            (ExprKind::Lambda(def), Some(_)) => (Some(&def.clauses[0].params), &def.clauses[0].body),
            _ => (None, body),
        };
        let mark = path.names.len();
        let invariants: Vec<&ast::Promise> = ast::promises(body).filter(|p| p.kind == PromiseKind::Invariant).collect();
        let mut starts = vec![path];
        for p in &invariants {
            starts = self.kept(p, starts);
        }
        let new: HashSet<Sym> = changed(body).into_iter().collect();
        let mut out = Vec::new();
        let mut ends_each_time = true;
        for start in starts {
            // The place of each name that changes: the last one with this name.
            let mut slots: Vec<usize> = new.iter().filter_map(|s| start.names.iter().rposition(|(n, _)| n == s)).collect();
            slots.sort_unstable();
            // The kind of their values, that all the turns keep.
            let mut shapes: Vec<Shape> = slots.iter().map(|&i| self.shape(&start.names[i].1, &start, 0)).collect();
            let before = self.now.clone();
            'again: loop {
                self.now = before.clone();
                let mut head = Path { certain: false, ..start.clone() };
                for (&i, shape) in slots.iter().zip(&shapes) {
                    head.names[i].1 = self.of_shape(shape, &mut head);
                }
                // What may get smaller at each turn.
                let sizes: Vec<(&Expr, &Expr)> = cond.map(differences).unwrap_or_default();
                let mut left: Vec<bool> = vec![true; sizes.len() + slots.len()];
                let mut heads = vec![head];
                for p in &invariants {
                    heads = self.believed(p, heads);
                }
                let mut ends = Vec::new();
                for head in heads {
                    let ready = match (cond, pat, xs) {
                        (Some(c), _, _) => {
                            // The loop ends when its condition is false.
                            let left = self.decided(c, head.clone(), false);
                            ends.extend(left.into_iter().map(|p| (p, Out::Value(V::Unit))));
                            self.decided(c, head, true)
                        }
                        (None, Some(pats), Some(xs)) => {
                            ends.push((head.clone(), Out::Value(V::Unit)));
                            let mut inside = head;
                            match (&pats[..], xs) {
                                ([p], V::Thing(id)) => {
                                    let v = self.element(*id, &mut inside);
                                    if self.never(&inside, 1) {
                                        Vec::new()
                                    } else {
                                        self.bind(p, &v, inside, false)
                                    }
                                }
                                // `for key value in d`
                                ([_, _], V::Thing(id)) if self.is_dict(*id) => {
                                    let key = self.any_key(*id, &mut inside);
                                    let v = self.value_at(*id, &key, &mut inside, 0);
                                    if self.never(&inside, 1) {
                                        Vec::new()
                                    } else {
                                        self.bind_all(pats, &[key, v], inside, false)
                                    }
                                }
                                _ => {
                                    let parts: Vec<V> = pats.iter().map(|_| self.thing()).collect();
                                    self.bind_all(pats, &parts, inside, false)
                                }
                            }
                        }
                        _ => Vec::new(),
                    };
                    for p in ready {
                        let first = p.names.clone();
                        for (mut p, end) in self.eval(body, p) {
                            p.names.truncate(mark);
                            match end {
                                Out::Value(_) | Out::Continue => {
                                    // A name that no longer has the same kind of value: start again.
                                    let mut worse = false;
                                    for (&i, shape) in slots.iter().zip(&mut shapes) {
                                        let both = shape.with(&self.shape(&p.names[i].1, &p, 0));
                                        if !both.same(shape) {
                                            *shape = both;
                                            worse = true;
                                        }
                                    }
                                    if worse {
                                        continue 'again;
                                    }
                                    if cond.is_some() {
                                        self.smaller_turn(&sizes, &slots, &first, &p, &mut left);
                                    }
                                    let mut last = vec![p];
                                    for q in &invariants {
                                        last = self.kept(q, last);
                                    }
                                }
                                Out::Break => ends.push((p, Out::Value(V::Unit))),
                                Out::Return(v) => ends.push((p, Out::Return(v))),
                            }
                        }
                    }
                }
                out.extend(ends);
                ends_each_time &= left.contains(&true);
                break;
            }
        }
        if cond.is_some() {
            let known = self.loops.entry(at).or_insert(true);
            *known &= ends_each_time;
        }
        out
    }

    /// Keeps in `left` what got smaller in a turn, from the names `first` to
    /// those at the end of `path`: the differences that the condition looks
    /// at, then the names that change.
    fn smaller_turn(&mut self, sizes: &[(&Expr, &Expr)], slots: &[usize], first: &[(Sym, V)], path: &Path, left: &mut [bool]) {
        for (i, (a, b)) in sizes.iter().enumerate() {
            if !left[i] {
                continue;
            }
            let mut path = path.clone();
            let names = std::mem::take(&mut path.names);
            let before = self.difference(a, b, first.to_vec(), &mut path);
            let after = self.difference(a, b, names, &mut path);
            left[i] = self.decreases(before, after, &path);
        }
        for (i, &slot) in slots.iter().enumerate() {
            let i = sizes.len() + i;
            if left[i] {
                let mut path = path.clone();
                let before = self.size(&first[slot].1, &mut path);
                let after = self.size(&path.names[slot].1.clone(), &mut path);
                left[i] = self.decreases(before, after, &path);
            }
        }
    }

    /// `a - b`, for these names.
    fn difference(&mut self, a: &Expr, b: &Expr, names: Vec<(Sym, V)>, path: &mut Path) -> Option<Poly> {
        let now = self.now.clone();
        let mut inside = path.clone();
        inside.names = names;
        let mut all = self.then_all(&[a, b], inside, &mut |r, vs, p| {
            let v = match (&vs[0], &vs[1]) {
                (V::Int(a), V::Int(b)) => a.plus(-1, b).map(V::Int),
                _ => None,
            };
            vec![(p, Out::Value(v.unwrap_or_else(|| r.thing())))]
        });
        self.now = now;
        let [(p, Out::Value(V::Int(n)))] = &mut all[..] else { return None };
        let n = n.clone();
        *path = std::mem::take(p);
        path.names = Vec::new();
        Some(n)
    }

    /// The invariant must be true on these paths; it is, after it.
    fn kept(&mut self, p: &ast::Promise, paths: Vec<Path>) -> Vec<Path> {
        self.invariant(p, paths, true)
    }

    fn believed(&mut self, p: &ast::Promise, paths: Vec<Path>) -> Vec<Path> {
        self.invariant(p, paths, false)
    }

    fn invariant(&mut self, p: &ast::Promise, paths: Vec<Path>, judged: bool) -> Vec<Path> {
        let mut out = Vec::new();
        for path in paths {
            let names = path.names.clone();
            for (mut q, b) in self.condition(p.written(), names.clone(), &path) {
                if judged {
                    self.judge((p.at, What::Invariant, p.at), &b, &q, &used(p.written(), &names));
                }
                self.after(&mut q, &b);
                q.relies.insert(format!("invariant {}", ast::short_text(p.at)).into());
                if !self.never(&q, 1) {
                    out.push(q);
                }
            }
        }
        self.few(out)
    }
}

/// The functions of the language that give each element of a list to a function.
const ONE_BY_ONE: [&str; 12] =
    ["map", "and_then", "filter", "all", "any", "each", "count", "sum", "sort_by", "take_while", "drop_while", "find"];

/// The functions that stop the program when there is no value.
fn is_unwrap(name: &str) -> bool {
    matches!(name, "unwrap" | "expect")
}

/// The numbers compared by a condition, the one that must stay larger first.
fn differences(cond: &Expr) -> Vec<(&Expr, &Expr)> {
    match &cond.kind {
        ExprKind::Binary(BinOp::And, a, b, _) => [differences(a), differences(b)].concat(),
        ExprKind::Binary(BinOp::Lt | BinOp::Le, a, b, _) => vec![(&**b, &**a)],
        ExprKind::Binary(BinOp::Gt | BinOp::Ge, a, b, _) => vec![(&**a, &**b)],
        ExprKind::Binary(BinOp::Ne, a, b, _) => vec![(&**a, &**b), (&**b, &**a)],
        _ => Vec::new(),
    }
}

/// What two paths to the same place say of it.
fn joined(old: &Seen, new: Seen) -> Seen {
    Seen {
        proved: old.proved && new.proved,
        broken: old.broken.clone().or(new.broken),
        why: old.why.clone().or(new.why),
        assumes: old.assumes.union(&new.assumes).cloned().collect(),
    }
}

fn shown(v: &V) -> Option<String> {
    match v {
        V::Int(p) => p.value().map(|n| n.to_string()),
        V::Float(x) => Some(format!("{x:?}")),
        V::Bool(B::Is(b)) => Some(b.to_string()),
        _ => None,
    }
}

/// The names of `names` that a condition uses.
fn used(cond: &Expr, names: &[(Sym, V)]) -> Vec<(Sym, V)> {
    let mut free = Vec::new();
    crate::compile::used_names(cond, &mut free);
    free.into_iter().filter_map(|s| names.iter().rev().find(|(n, _)| *n == s).cloned()).collect()
}

/// Is one of these names written in `e`?
fn mentions(e: &Expr, named: &dyn Fn(Sym) -> bool) -> bool {
    let mut found = match &e.kind {
        ExprKind::Var(s) | ExprKind::Method(_, s, _, _) => named(*s),
        ExprKind::Field(_, s, _) => named(Sym::new(s)),
        _ => false,
    };
    each_inner(e, &mut |x| found = found || mentions(x, named));
    found
}

/// Does this built-in function give the same result for the same values, and
/// do nothing else?
pub fn only_computes(name: &str) -> bool {
    !crate::builtins::has_effect(name)
        && crate::builtins::lookup(name).is_some_and(|b| matches!(crate::builtins::outside(b), crate::builtins::Outside::Nothing))
}
