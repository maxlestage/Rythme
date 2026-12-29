//! The types that are certain: what each operation gives from the types of
//! what it reads, used for the HIR ([`module`]) and for the MIR ([`body`]).
//! `Ty::Never`: no value comes here (or none is known yet, while the types
//! are being found); `Ty::Any`: nothing is certain. An `Int` may be a large
//! whole number.

use std::rc::Rc;

use crate::hir::{self, Const, Expr, FnId, Global, Is, Item, Kind, LocalId, Pat, Step, Taken};
use crate::mir::{Body, End, Op, Spread, Val};
use crate::syntax::{BinOp, Sym, Ty, UnOp, INT, NUMBER, TEXT};

pub fn constant(c: &Const) -> Ty {
    match c {
        Const::Unit => Ty::Unit,
        Const::Bool(_) => Ty::Bool,
        Const::Int(_) | Const::Big(_) => Ty::Int,
        Const::Float(_) => Ty::Float,
        Const::Text(_) => Ty::Text,
        Const::Symbol(_) => Ty::Symbol,
    }
}

/// Is it surely a value of one of these kinds?
pub fn only(t: &Ty, kinds: u16) -> bool {
    *t != Ty::Never && t.only(kinds)
}

pub fn unary(op: UnOp, x: &Ty) -> Ty {
    match (op, x) {
        (_, Ty::Never) => Ty::Never,
        (UnOp::Not, _) => Ty::Bool,
        (UnOp::Neg, Ty::Int | Ty::Float) => x.clone(),
        (UnOp::Neg, _) => Ty::Num,
    }
}

/// The type of `a op b` when it gives a value.
pub fn binary(op: BinOp, a: &Ty, b: &Ty) -> Ty {
    if *a == Ty::Never || *b == Ty::Never {
        return Ty::Never;
    }
    let float = *a == Ty::Float || *b == Ty::Float;
    match op {
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or => Ty::Bool,
        BinOp::Add => match (a, b) {
            (Ty::List(x), Ty::List(y)) => Ty::list(x.join(y)),
            _ if only(a, TEXT) || only(b, TEXT) => Ty::Text,
            // (A number and a text give a text.)
            _ if !only(a, NUMBER) || !only(b, NUMBER) => Ty::Any,
            _ if float => Ty::Float,
            _ if only(a, INT) && only(b, INT) => Ty::Int,
            _ => Ty::Num,
        },
        _ if float => Ty::Float,
        BinOp::Sub | BinOp::Mul | BinOp::IntDiv | BinOp::Mod if only(a, INT) && only(b, INT) => Ty::Int,
        // (Between whole numbers, `/` gives a Float, `**` one or the other.)
        BinOp::Div => Ty::Float,
        _ => Ty::Num,
    }
}

pub fn index(x: &Ty, i: &Ty) -> Ty {
    match (x, i) {
        (Ty::Never, _) | (_, Ty::Never) => Ty::Never,
        (Ty::List(t) | Ty::Dict(_, t), _) => (**t).clone(),
        (Ty::Text, _) => Ty::Text,
        _ => Ty::Any,
    }
}

/// The list that a `for` goes through.
pub fn items(x: &Ty) -> Ty {
    match x {
        Ty::Never => Ty::Never,
        Ty::List(_) => x.clone(),
        Ty::Set(t) => Ty::List(t.clone()),
        Ty::Dict(k, v) => Ty::list(Ty::list(k.join(v))),
        _ => Ty::list(Ty::Any),
    }
}

pub fn list<'a>(items: impl IntoIterator<Item = &'a Ty>) -> Ty {
    Ty::list(items.into_iter().fold(Ty::Never, |t, x| t.join(x))).limit()
}

/// A list with one more element, or with those of `more`.
fn append(list: &Ty, more: &Ty, how: Spread) -> Ty {
    let more = if how == Spread::One { more.clone() } else { more.elem() };
    Ty::list(list.elem().join(&more)).limit()
}

pub fn record(fields: Vec<(Sym, Ty)>) -> Ty {
    with(&Ty::record(Vec::new(), true), fields)
}

/// The record `r` with these fields.
pub fn with(r: &Ty, fields: Vec<(Sym, Ty)>) -> Ty {
    let (mut all, exact) = match r {
        Ty::Record(r) => (r.fields.clone(), r.exact),
        Ty::Never => return Ty::Never,
        _ => (Vec::new(), false),
    };
    for (k, t) in fields {
        let k = k.name();
        match all.iter_mut().find(|f| f.0 == k) {
            Some(f) => f.1 = t,
            None => all.push((k, t)),
        }
    }
    Ty::record(all, exact).limit()
}

/// `{..a ..b}`.
pub fn merge(a: &Ty, b: &Ty) -> Ty {
    match (a, b) {
        (Ty::Never, _) | (_, Ty::Never) => Ty::Never,
        (Ty::Record(x), Ty::Record(y)) => {
            // A field that `b` may have or not is not certain anymore.
            let kept = |t: &Ty| if y.exact { t.clone() } else { Ty::Any };
            let mut fields: Vec<(Rc<str>, Ty)> =
                x.fields.iter().filter(|(k, _)| y.get(k).is_none()).map(|(k, t)| (k.clone(), kept(t))).collect();
            fields.extend(y.fields.iter().cloned());
            Ty::record(fields, x.exact && y.exact).limit()
        }
        _ => Ty::record(Vec::new(), false),
    }
}

/// The field `k` of a value that has it.
pub fn field(x: &Ty, k: Sym) -> Ty {
    match x {
        Ty::Never => Ty::Never,
        Ty::Record(r) => r.get(&k.name()).cloned().unwrap_or(Ty::Any),
        _ => Ty::Any,
    }
}

/// How many rounds before a type still growing is given up ([`wide`]).
const ROUNDS: usize = 50;

/// What is known of the names of the program and of the functions of the file.
#[derive(Clone, Copy)]
pub struct Facts<'a> {
    pub globals: &'a [Global],
    /// The fewest and the most arguments that each function takes.
    pub arities: &'a [(u32, u32)],
}

impl Facts<'_> {
    fn global(&self, g: hir::GlobalId) -> Ty {
        match self.globals[g.0 as usize].is {
            Is::Fn(id) => self.function(id),
            Is::Value | Is::Native(_) => Ty::Any,
        }
    }

    fn function(&self, id: FnId) -> Ty {
        function(self.arities[id.0 as usize])
    }
}

fn function((min, max): (u32, u32)) -> Ty {
    Ty::func(Some((min as usize, max as usize)), Ty::Any, None)
}

// ----- the HIR ------------------------------------------------------------

/// Gives each expression and each local name of `m` its type. Did one change?
/// (The second time, none does: `verify::hir_types`.)
pub fn module(m: &mut hir::Module) -> bool {
    let mut changed = false;
    let arities: Vec<(u32, u32)> = m.fns.iter().map(|f| f.arities()).collect();
    let facts = Facts { globals: &m.globals, arities: &arities };
    let mut todo: Vec<FnId> = m.defs.iter().map(|d| d.1).collect();
    for code in m.top.iter_mut().chain(m.tests.iter_mut().map(|t| &mut t.1)) {
        let made = solve(facts, &mut code.locals, &mut changed, &mut |s| drop(s.expr(&mut code.body)));
        changed |= taken(facts, &made, &code.locals, &mut m.fns);
        todo.extend(made);
    }
    // A function after the one around it, whose names it may take.
    while let Some(id) = todo.pop() {
        let f = &mut m.fns[id.0 as usize];
        f.locals[..f.arity as usize].iter_mut().for_each(|l| changed |= put(&mut l.ty, Ty::Any));
        let (defaults, clauses) = (&mut f.defaults, &mut f.clauses);
        let made = solve(facts, &mut f.locals, &mut changed, &mut |s| {
            defaults.iter_mut().for_each(|d| drop(s.expr(d)));
            for c in clauses.iter_mut() {
                c.params.iter().for_each(|p| s.pat(p, &Ty::Any));
                c.guard.iter_mut().for_each(|g| drop(s.expr(g)));
                s.expr(&mut c.body);
            }
        });
        let locals = std::mem::take(&mut m.fns[id.0 as usize].locals);
        changed |= taken(facts, &made, &locals, &mut m.fns);
        m.fns[id.0 as usize].locals = locals;
        todo.extend(made);
    }
    changed
}

/// Puts `new` in `t`; was it something else?
fn put(t: &mut Ty, new: Ty) -> bool {
    let changed = *t != new;
    *t = new;
    changed
}

/// The functions `made` take values from code whose names are `locals`.
fn taken(facts: Facts, made: &[FnId], locals: &[hir::Local], fns: &mut [hir::Function]) -> bool {
    let mut changed = false;
    for id in made {
        let f = &mut fns[id.0 as usize];
        for &(from, l) in &f.captures {
            let new = match from {
                Taken::Local(l) => locals[l.0 as usize].ty.clone(),
                Taken::Sibling(g) => facts.function(g),
            };
            changed |= put(&mut f.locals[l.0 as usize].ty, new);
        }
    }
    changed
}

/// Finds the types of the names `locals`, used by the code that `walk` goes
/// through: again until nothing changes. Gives the functions made there.
fn solve(facts: Facts, locals: &mut [hir::Local], changed: &mut bool, walk: &mut dyn FnMut(&mut Solver)) -> Vec<FnId> {
    let mut round = 0;
    loop {
        let mut s = Solver { facts, locals: &mut *locals, made: Vec::new(), changed: false, other: false, give_up: round > ROUNDS };
        walk(&mut s);
        *changed |= s.changed | s.other;
        if !s.changed {
            return s.made;
        }
        round += 1;
    }
}

struct Solver<'a> {
    facts: Facts<'a>,
    locals: &'a mut [hir::Local],
    made: Vec<FnId>,
    /// The type of a name changed.
    changed: bool,
    /// The type of an expression changed.
    other: bool,
    give_up: bool,
}

impl Solver<'_> {
    fn give(&mut self, l: LocalId, t: &Ty) {
        self.changed |= grow(&mut self.locals[l.0 as usize].ty, t, self.give_up);
    }

    fn pat(&mut self, p: &Pat, t: &Ty) {
        match p {
            Pat::Any | Pat::Const(_) | Pat::Range(..) => {}
            Pat::Bind(l) => self.give(*l, t),
            Pat::Prefix(_, p) => self.pat(p, &Ty::Text),
            Pat::Ctor(_, ps) | Pat::Or(ps) => ps.iter().for_each(|p| self.pat(p, &Ty::Any)),
            Pat::List(ps, rest) => {
                let elem = part(t);
                ps.iter().for_each(|p| self.pat(p, &elem));
                if let Some(Some(l)) = rest {
                    self.give(*l, &Ty::list(elem));
                }
            }
            Pat::Record(fs) => fs.iter().for_each(|(k, p)| self.pat(p, &field(t, *k))),
        }
    }

    fn exprs(&mut self, xs: &mut [Expr]) {
        xs.iter_mut().for_each(|x| drop(self.expr(x)));
    }

    fn expr(&mut self, e: &mut Expr) -> Ty {
        let t = match &mut e.kind {
            Kind::Const(c) => constant(c),
            Kind::Local(l) => self.locals[l.0 as usize].ty.clone(),
            Kind::Sibling(f) => self.facts.function(*f),
            Kind::Global(g, _) => self.facts.global(*g),
            Kind::Closure(f) => {
                self.made.push(*f);
                self.facts.function(*f)
            }
            Kind::Unary(op, x) => unary(*op, &self.expr(x)),
            Kind::Binary(op, a, b, _) => {
                let (a, b) = (self.expr(a), self.expr(b));
                // (`b` may give nothing: `x or return 1`.)
                if matches!(op, BinOp::And | BinOp::Or) && a != Ty::Never {
                    Ty::Bool
                } else {
                    binary(*op, &a, &b)
                }
            }
            Kind::Range(a, b) => {
                self.expr(a);
                self.expr(b);
                Ty::list(Ty::Int)
            }
            Kind::Index(a, b) => index(&self.expr(a), &self.expr(b)),
            Kind::Call(f, xs) => {
                self.expr(f);
                self.exprs(xs);
                Ty::Any
            }
            Kind::Method(x, name, xs) => {
                self.expr(x);
                self.expr(&mut name.func);
                self.exprs(xs);
                Ty::Any
            }
            Kind::Field(x, name) => {
                let x = self.expr(x);
                self.expr(&mut name.func);
                field(&x, name.field)
            }
            Kind::List(items) => {
                let mut t = Ty::list(Ty::Never);
                for item in items {
                    let (x, how) = match item {
                        Item::One(x) => (x, Spread::One),
                        Item::Spread(x) => (x, Spread::All),
                    };
                    t = append(&t, &self.expr(x), how);
                }
                t
            }
            Kind::Record(fields) => {
                let mut t = record(Vec::new());
                for (k, x) in fields {
                    let x = self.expr(x);
                    t = match k {
                        Some(k) => with(&t, vec![(*k, x)]),
                        None => merge(&t, &x),
                    };
                }
                t
            }
            Kind::Text(xs) => {
                self.exprs(xs);
                Ty::Text
            }
            Kind::If(c, a, b) => {
                self.expr(c);
                self.expr(a).join(&self.expr(b))
            }
            Kind::Match(x, arms) => {
                let x = self.expr(x);
                let mut t = Ty::Never;
                for a in arms {
                    self.pat(&a.pat, &x);
                    a.guard.iter_mut().for_each(|g| drop(self.expr(g)));
                    t = t.join(&self.expr(&mut a.body));
                }
                t
            }
            Kind::Block(xs) => match xs.split_last_mut() {
                Some((last, xs)) => {
                    self.exprs(xs);
                    self.expr(last)
                }
                None => Ty::Unit,
            },
            Kind::New(l, x) | Kind::Set(l, x) => {
                let t = self.expr(x);
                self.give(*l, &t);
                Ty::Unit
            }
            Kind::SetGlobal(_, x) => {
                self.expr(x);
                Ty::Unit
            }
            Kind::Take(p, x, _) => {
                let t = self.expr(x);
                self.pat(p, &t);
                Ty::Unit
            }
            Kind::Promise(p) => {
                self.expr(&mut p.cond);
                p.shown.iter_mut().for_each(|(_, x)| drop(self.expr(x)));
                Ty::Unit
            }
            Kind::Ensured(e) => {
                // (A `return` gives a result too.)
                self.give(e.result, &Ty::Any);
                self.expr(&mut e.body);
                self.exprs(&mut e.checks);
                Ty::Any
            }
            Kind::For { pats, items: xs, body, after, .. } => {
                let elem = items(&self.expr(xs)).elem();
                match &pats[..] {
                    [p] => self.pat(p, &elem),
                    ps => ps.iter().for_each(|p| self.pat(p, &part(&elem))),
                }
                self.expr(body);
                self.exprs(after);
                Ty::Unit
            }
            Kind::While(c, body, after) => {
                self.expr(c);
                self.expr(body);
                self.exprs(after);
                Ty::Unit
            }
            Kind::Try(x) => match self.expr(x) {
                Ty::Never => Ty::Never,
                _ => Ty::Any,
            },
            Kind::Return(x) => {
                self.expr(x);
                Ty::Never
            }
            Kind::Break | Kind::Continue => Ty::Never,
            Kind::Change { from, path, op, value } => {
                let from = self.expr(from);
                for step in path.iter_mut() {
                    if let Step::Index(i, ..) = step {
                        self.expr(i);
                    }
                }
                change(&from, path, op.is_some(), &self.expr(value))
            }
        };
        self.other |= put(&mut e.ty, t.clone());
        t
    }
}

/// `t` also has the values of `more`; did it change?
fn grow(t: &mut Ty, more: &Ty, give_up: bool) -> bool {
    let new = t.join(more).limit();
    let changed = new != *t;
    if changed {
        *t = if give_up { wide(&new) } else { new };
    }
    changed
}

/// The same kind of value, whatever is in it: a list stays a list, because
/// what goes through it relies on that (`End::Next`).
fn wide(t: &Ty) -> Ty {
    match t {
        Ty::List(_) => Ty::list(Ty::Any),
        Ty::Record(_) => Ty::record(Vec::new(), false),
        _ => Ty::Any,
    }
}

/// A part of a value that a pattern takes apart.
fn part(x: &Ty) -> Ty {
    match x {
        Ty::List(_) | Ty::Never => x.elem(),
        _ => Ty::Any,
    }
}

/// A value with another one for a part of it.
fn change<T>(from: &Ty, path: &[Step<T>], op: bool, value: &Ty) -> Ty {
    match (from, path) {
        (Ty::Never, _) => Ty::Never,
        // (`xs[0] += 1`: the new element depends on the old one.)
        (Ty::List(t), [Step::Index(..)]) if !op => Ty::list(t.join(value)).limit(),
        (Ty::Record(_), [Step::Field(k, _)]) if !op => with(from, vec![(*k, value.clone())]),
        (Ty::List(_), _) => Ty::list(Ty::Any),
        (Ty::Record(_), _) => Ty::record(Vec::new(), false),
        _ => Ty::Any,
    }
}

// ----- the MIR ------------------------------------------------------------

/// What an instruction gives, from the types of what it reads.
pub fn op(facts: Facts, captures: &[Ty], op: &Op, ty: &dyn Fn(Val) -> Ty) -> Ty {
    match op {
        Op::Const(c) => constant(c),
        Op::Captured(i) => captures.get(*i as usize).cloned().unwrap_or(Ty::Any),
        Op::Sibling(f) | Op::Closure(f, _) => facts.function(*f),
        Op::Global(g, _) => facts.global(*g),
        Op::Defined(_) | Op::Test(..) => Ty::Bool,
        Op::SetGlobal(..) | Op::Turn => Ty::Unit,
        Op::Unary(op, x) => unary(*op, &ty(*x)),
        Op::Binary(op, a, b) => binary(*op, &ty(*a), &ty(*b)),
        Op::Range(..) => Ty::list(Ty::Int),
        Op::Index(x, i) => index(&ty(*x), &ty(*i)),
        Op::Field(x, k) => field(&ty(*x), *k),
        Op::Part(x, _) => part(&ty(*x)),
        Op::Rest(x, _) => match ty(*x) {
            t @ (Ty::List(_) | Ty::Text | Ty::Never) => t,
            _ => Ty::Any,
        },
        Op::List(xs) => {
            let xs: Vec<Ty> = xs.iter().map(|x| ty(*x)).collect();
            list(&xs)
        }
        Op::Append(l, x, how) => append(&ty(*l), &ty(*x), *how),
        Op::Sized(l) => ty(*l),
        Op::Record(fs) => record(fs.iter().map(|(k, v)| (*k, ty(*v))).collect()),
        Op::With(r, fs) => with(&ty(*r), fs.iter().map(|(k, v)| (*k, ty(*v))).collect()),
        Op::Merge(a, b) => merge(&ty(*a), &ty(*b)),
        Op::Text(_) => Ty::Text,
        Op::Call(..) => Ty::Any,
        Op::Items(x, _) => items(&ty(*x)),
        Op::Change { from, path, op, value } => change(&ty(*from), path, op.is_some(), &ty(*value)),
    }
}

/// The types of the values of `b`, as certain as its instructions tell.
pub fn infer(facts: Facts, b: &Body) -> Vec<Ty> {
    let mut tys = vec![Ty::Never; b.vals.len()];
    for start in &b.starts {
        b.block(*start).params.iter().for_each(|p| tys[p.0 as usize] = Ty::Any);
    }
    let order = b.order();
    let mut round = 0;
    let mut changed = true;
    while changed {
        changed = false;
        round += 1;
        for block in &order {
            let data = b.block(*block);
            for i in &data.insts {
                let t = op(facts, &b.captures, &i.op, &|v| tys[v.0 as usize].clone());
                changed |= grow(&mut tys[i.out.0 as usize], &t, round > ROUNDS);
            }
            for (n, g) in data.end.gotos().into_iter().enumerate() {
                let mut given = Vec::new();
                if let (0, End::Next { list, .. }) = (n, &data.end) {
                    given = vec![tys[list.0 as usize].elem(), Ty::Int];
                }
                given.extend(g.args.iter().map(|a| tys[a.0 as usize].clone()));
                for (p, t) in b.block(g.to).params.iter().zip(given) {
                    changed |= grow(&mut tys[p.0 as usize], &t, round > ROUNDS);
                }
            }
        }
    }
    tys
}

/// Gives each value of `b` its type.
pub fn body(facts: Facts, b: &mut Body) {
    let tys = infer(facts, b);
    b.vals.iter_mut().zip(tys).for_each(|(v, t)| v.ty = t);
}
