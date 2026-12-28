//! The functions given to another one: `map(xs half)`, `fold(xs 0 add)`, or
//! `twice(half 3)`, where `twice` is a function of the program.
//!
//! What a function of the language does with it is known: it only gets the
//! elements of the list. For one of the program, its code is followed with
//! this function, and each call of it is looked at.

use std::collections::HashSet;
use std::rc::Rc;

use crate::ast::{self, Expr, ExprKind, FnDef, PatKind, Pattern, PromiseKind, Stmt, TypeExpr, TypeKind};
use crate::source::Span;
use crate::symbol::Sym;

use super::options::Kind;
use super::{each_inner, mentions, promised, Fact, Known, Names, Out, Path, Paths, Poly, Reasoner, What, Why, B, ONE_BY_ONE, V};

/// A function as it is given.
#[derive(Clone)]
pub(super) enum Given {
    /// Written there, without a type nor a promise: it is only looked at with
    /// the values it gets.
    Here(Rc<FnDef>),
    /// Known by its name.
    Named(Rc<FnDef>, Names),
    /// `Age`, which makes a value of a type with a condition.
    Ctor(Rc<Known>, usize),
}

/// What a `fold` may keep of the size of its value.
#[derive(Clone, Copy, PartialEq)]
enum Bound {
    /// Not below 0.
    Positive,
    /// Not below the first one.
    AtLeast,
    /// Not above the first one.
    AtMost,
}

/// How many functions of the program are followed with those they are given,
/// one in another.
const THROUGH: usize = 3;

/// Is it written there, for this number of values, without a type nor a promise?
fn is_plain(def: &FnDef, count: usize) -> bool {
    let [one] = &def.clauses[..] else { return false };
    one.params.len() == count
        && one.defaults.is_empty()
        && one.params.iter().all(|p| p.ty.is_none())
        && !def.is_async
        && ast::promises(&one.body).next().is_none()
}

impl Reasoner<'_> {
    /// The function that `f` gives, for a call with this number of values.
    fn given_by(&mut self, f: &Expr, count: usize, path: &Path) -> Option<Given> {
        match &f.kind {
            ExprKind::Lambda(def) if is_plain(def, count) => Some(Given::Here(def.clone())),
            ExprKind::Var(s) => match self.name(*s, f.span, path) {
                V::Func(def, around) if def.takes(count) => Some(Given::Named(def, around)),
                _ => None,
            },
            ExprKind::Ctor(c) => {
                let (known, i) = self.ctor(*c, f.span)?;
                (known.rule.is_some() && known.variants[i].1.len() == count).then_some(Given::Ctor(known, i))
            }
            _ => None,
        }
    }

    /// `map(xs f)`, `fold(xs start f)`: a function of the language that gives
    /// elements of a list to `f`. `method`: it is written `xs.map(f)`, which may
    /// be a call of the field `map` of `xs`. `None`: it is another call.
    pub(super) fn giving(&mut self, name: &str, args: &[&Expr], at: Span, method: bool, path: &Path) -> Option<Paths> {
        match args {
            [xs, f] if ONE_BY_ONE.contains(&name) => {
                let given = self.given_by(f, 1, path)?;
                Some(self.then(xs, path.clone(), |r, v, p| r.one_by_one(name, v, &given, (f.span, at), method, p)))
            }
            [xs, start, f] if name == "fold" => {
                let given = self.given_by(f, 2, path)?;
                Some(self.then_all(&[xs, start], path.clone(), &mut |r, vs, p| r.folded(&vs[0], &vs[1], &given, f.span, p)))
            }
            _ => None,
        }
    }

    /// What the function gives for these values, on a path that may not happen.
    /// The places in its code are looked at.
    fn gives(&mut self, f: &Given, vs: Vec<V>, at: Span, mut path: Path) -> Vec<(Path, V)> {
        path.certain = false;
        let out = match f {
            Given::Here(def) => {
                let around = self.around(&path, def.span);
                return self.applied_to(def, &around, &vs, &path);
            }
            Given::Named(def, around) => {
                let name = def.name.map_or_else(|| "fn".into(), |n| n.name());
                self.call(&name, def, around, vs, at, path)
            }
            Given::Ctor(known, i) => self.make(known, *i, vs, at, path),
        };
        out.into_iter().filter_map(|(p, out)| if let Out::Value(v) = out { Some((p, v)) } else { None }).collect()
    }

    /// Nothing is known of the values that it will get.
    fn leaves(&mut self, f: &Given, at: Span, path: &Path) -> V {
        match f {
            Given::Here(def) => self.lambda(def, path),
            Given::Named(def, around) => {
                self.escapes(def, at);
                V::Func(def.clone(), around.clone())
            }
            Given::Ctor(known, _) => {
                if let Some(rule) = &known.rule {
                    self.unproved((at, What::Where, rule.span), Why::AsValue);
                }
                self.thing()
            }
        }
    }

    /// `map(xs fn(x) = 10 // x)`: the function only gets the elements of `xs`.
    fn one_by_one(&mut self, name: &str, xs: V, given: &Given, (f, at): (Span, Span), method: bool, path: Path) -> Paths {
        let list = match xs {
            V::Thing(id) if self.is_list(id) && self.applied < 3 => Some(id),
            _ => None,
        };
        let option = || matches!(name, "map" | "and_then");
        let looked_at = match list {
            Some(id) => {
                for (p, x) in self.elements(id, &path, 0) {
                    self.gives(given, vec![x], f, p);
                }
                true
            }
            None => match self.choice_of(&xs).filter(|c| option() && c.kind != Kind::Unknown) {
                Some(c) => {
                    if let Some(mut p) = self.branch(path.clone(), &c.yes, true) {
                        self.weighs_more(&xs, std::slice::from_ref(&c.value), &mut p);
                        self.gives(given, vec![c.value], f, p);
                    }
                    true
                }
                None => false,
            },
        };
        let func = match given {
            _ if !looked_at => self.leaves(given, f, &path),
            Given::Here(def) => V::Func(def.clone(), self.around(&path, def.span)),
            Given::Named(def, around) => V::Func(def.clone(), around.clone()),
            Given::Ctor(..) => self.thing(),
        };
        if method && matches!(xs, V::Thing(id) if !self.has_no_field(id, name)) {
            return vec![(path, Out::Value(self.thing()))];
        }
        self.builtin(name, vec![xs, func], at, path)
    }

    /// `fold(xs start f)`: at each turn, the value is of the same kind, and
    /// some simple facts are looked for that every turn keeps.
    fn folded(&mut self, xs: &V, start: &V, given: &Given, f: Span, mut path: Path) -> Paths {
        let id = match xs {
            V::Thing(id) if self.is_list(*id) && self.applied < 3 => *id,
            _ => {
                self.leaves(given, f, &path);
                return vec![(path, Out::Value(self.thing()))];
            }
        };
        let first = self.size(start, &mut path);
        let mut shape = self.shape(start, &path, 0);
        let mut bounds = self.first_bounds(first.as_ref(), &path);
        let before = self.now.clone();
        let mut relies = Vec::new();
        loop {
            self.now = before.clone();
            let mut head = Path { certain: false, ..path.clone() };
            let value = self.of_shape(&shape, &mut head);
            self.bounded(&value, first.as_ref(), &bounds, &mut head);
            let (mut wider, mut kept) = (shape.clone(), bounds.clone());
            for (p, x) in self.elements(id, &head, 0) {
                for (mut p, v) in self.gives(given, vec![value.clone(), x], f, p) {
                    wider = wider.with(&self.shape(&v, &p, 0));
                    let size = self.size(&v, &mut p);
                    kept.retain(|b| self.keeps(*b, size.as_ref(), first.as_ref(), &p));
                    relies.push(p.relies);
                }
            }
            if !wider.same(&shape) {
                // (Kinds only get wider, a few times.)
                shape = wider;
            } else if kept.len() < bounds.len() {
                bounds = kept;
            } else {
                break;
            }
            if self.steps == 0 {
                break;
            }
        }
        relies.into_iter().for_each(|mut r| path.relies.append(&mut r));
        let v = self.of_shape(&shape, &mut path);
        self.bounded(&v, first.as_ref(), &bounds, &mut path);
        vec![(path, Out::Value(v))]
    }

    fn first_bounds(&mut self, first: Option<&Poly>, path: &Path) -> Vec<Bound> {
        if first.is_none() {
            return Vec::new();
        }
        let mut all = vec![Bound::Positive, Bound::AtLeast, Bound::AtMost];
        all.retain(|b| self.keeps(*b, first, first, path));
        all
    }

    fn bound(&mut self, b: Bound, size: &Poly, first: &Poly) -> B {
        self.fact(match b {
            Bound::Positive => Fact::at_least(size, &Poly::constant(0), 0),
            Bound::AtLeast => Fact::at_least(size, first, 0),
            Bound::AtMost => Fact::at_least(first, size, 0),
        })
    }

    fn keeps(&mut self, b: Bound, size: Option<&Poly>, first: Option<&Poly>, path: &Path) -> bool {
        let (Some(size), Some(first)) = (size, first) else { return false };
        let b = self.bound(b, size, first);
        self.proved(path, &b)
    }

    fn bounded(&mut self, v: &V, first: Option<&Poly>, bounds: &[Bound], path: &mut Path) {
        let Some(first) = first.filter(|_| !bounds.is_empty()) else { return };
        let Some(size) = self.size(v, path) else { return };
        for b in bounds {
            let b = self.bound(*b, &size, first);
            self.assume(path, &b);
        }
    }

    // ----- through a function of the program -----------------------------

    /// The functions with a condition, given by their name to a function of the
    /// program whose code can be followed: their places among the arguments.
    pub(super) fn given_through(&mut self, to: &V, args: &[&Expr], path: &Path) -> Vec<(usize, Rc<FnDef>, Names)> {
        let V::Func(to, _) = to else { return Vec::new() };
        if to.is_async || to.clauses.len() != 1 || !to.takes(args.len()) || self.through.len() >= THROUGH {
            return Vec::new();
        }
        if self.through.iter().any(|d| Rc::ptr_eq(d, to)) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let ExprKind::Var(s) = &a.kind else { continue };
            if !kept_name(to, i) {
                continue;
            }
            if let V::Func(def, around) = self.name(*s, a.span, path) {
                if promised(&def, PromiseKind::Requires).next().is_some() {
                    out.push((i, def, around));
                }
            }
        }
        out
    }

    /// Follows the code of `to` with these values, to look at the calls of the
    /// functions `given`. What is seen is written where each one is given.
    pub(super) fn look_through(&mut self, to: &V, vs: &[V], args: &[&Expr], given: &[(usize, Rc<FnDef>, Names)], path: &Path) {
        let V::Func(to, around) = to else { return };
        for (i, def, _) in given {
            let at = args[*i].span;
            let places = std::mem::take(&mut self.now);
            let frame = self.ends.frame.take();
            let outer = self.elsewhere.replace(at);
            let met = self.met_names.replace(HashSet::new());
            self.through.push(to.clone());
            self.inside += 1;
            self.applied_to(to, around, vs, path);
            self.inside -= 1;
            self.through.pop();
            let seen_names = std::mem::replace(&mut self.met_names, met).unwrap_or_default();
            self.elsewhere = outer;
            self.ends.frame = frame;
            let seen = std::mem::replace(&mut self.now, places);
            // Each place where it is named must have been followed.
            let mut all = Vec::new();
            if let PatKind::Bind(s) = &to.clauses[0].params[*i].kind {
                named(&to.clauses[0].body, *s, &mut all);
            }
            if !all.iter().all(|s| seen_names.contains(s)) {
                self.escapes(def, at);
                continue;
            }
            for p in promised(def, PromiseKind::Requires) {
                let place = (at, What::Requires, p.at);
                match seen.get(&place) {
                    Some(s) => self.see(place, s.clone()),
                    // (No call was met.)
                    None => self.unproved(place, Why::AsValue),
                }
            }
            // (It is named here: a function that comes back to itself this way
            // is not known to end.)
            self.ends.leaves(at);
        }
    }

    /// `[T]`, for a value of the type `fn(...) -> T`.
    pub(super) fn gives_type(&self, f: &V) -> Option<Rc<TypeExpr>> {
        let V::Thing(id) = f else { return None };
        let t = self.types.get(id)?;
        let TypeKind::Func(_, ret) = &t.kind else { return None };
        Some(Rc::new(TypeExpr { kind: TypeKind::List(ret.clone()), span: t.span }))
    }

    /// The result of a value of the type `fn(...) -> T`.
    pub(super) fn typed_result(&mut self, f: &V, name: &str, path: &mut Path) -> Option<V> {
        let V::Thing(id) = f else { return None };
        let t = self.types.get(id)?.clone();
        let TypeKind::Func(_, ret) = &t.kind else { return None };
        Some(self.of_type(Some(&Rc::new((**ret).clone())), &format!("the result of {name}"), path))
    }
}

/// Is the parameter `i` of this function a name that keeps its value, and
/// that only the lines of its body speak of?
fn kept_name(def: &FnDef, i: usize) -> bool {
    let [c] = &def.clauses[..] else { return false };
    let Some(PatKind::Bind(s)) = c.params.get(i).map(|p| &p.kind) else { return false };
    let is = |n: Sym| n == *s;
    let twice = c.params.iter().enumerate().any(|(j, p)| j != i && binds(p, *s));
    !twice && !c.guard.iter().chain(&c.defaults).any(|e| mentions(e, &is)) && keeps_value(&c.body, *s)
}

fn binds(p: &Pattern, s: Sym) -> bool {
    let mut names = Vec::new();
    p.bindings(&mut names);
    names.iter().any(|(n, _)| *n == s)
}

/// Nothing in `e` gives `s` another value, nor another meaning; `x.s` is not
/// followed.
fn keeps_value(e: &Expr, s: Sym) -> bool {
    let def_keeps = |d: &FnDef| {
        d.name != Some(s)
            && d.clauses
                .iter()
                .all(|c| !c.params.iter().any(|p| binds(p, s)) && !c.guard.iter().chain(&c.defaults).any(|e| mentions(e, &|n| n == s)))
    };
    let here = match &e.kind {
        ExprKind::Field(_, n, _) => Sym::new(n) != s,
        ExprKind::Method(_, n, _, _) => *n != s,
        ExprKind::Lambda(d) => def_keeps(d),
        ExprKind::Match(_, arms) => !arms.iter().any(|a| binds(&a.pat, s)),
        ExprKind::Change(c) => !matches!(c.from.kind, ExprKind::Var(n) if n == s),
        ExprKind::Block(stmts) => stmts.iter().all(|line| match line {
            Stmt::Let(p, _) => !binds(p, s),
            Stmt::Fn(d) => def_keeps(d),
            Stmt::Expr(_) => true,
        }),
        _ => true,
    };
    let mut all = here;
    each_inner(e, &mut |x| all = all && keeps_value(x, s));
    all
}

/// The places where `s` is written.
fn named(e: &Expr, s: Sym, out: &mut Vec<Span>) {
    if matches!(e.kind, ExprKind::Var(n) if n == s) {
        out.push(e.span);
    }
    each_inner(e, &mut |x| named(x, s, out));
}
