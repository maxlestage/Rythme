//! What is known of an Option, of a Result, and of texts.
//!
//! An Option is a condition (is there a value?) and the value it holds when
//! it is true. What is known of the value is only true with the condition:
//! `first(xs)` is positive if all of `xs` is, but there may be no first one.
//!
//! A text is known by its length: `len` counts its characters one by one, so
//! that the length of `a + b` is the sum of both.

use std::rc::Rc;

use crate::ast::{Pattern, TemplatePart, TypeExpr, TypeKind};
use crate::source::Span;

use super::fields::Shape;
use super::{Fact, Names, Origin, Out, Path, Paths, Poly, Reasoner, What, Why, B, V};
use crate::ast::FnDef;

/// `Some(...)` or `None`, `Ok(...)` or `Err(...)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Option,
    Result,
    /// One of them, or something else.
    Unknown,
}

#[derive(Clone, Debug)]
pub(super) struct Choice {
    pub(super) kind: Kind,
    /// Is it `Some(...)` or `Ok(...)`?
    pub(super) yes: B,
    /// What it holds then.
    pub(super) value: V,
    /// What `Err(...)` holds.
    pub(super) other: V,
}

/// What a condition with a number means: what is true when it is, and when it
/// is not.
#[derive(Clone, Debug, Default)]
pub(super) struct Meaning {
    pub(super) yes: Vec<B>,
    pub(super) no: Vec<B>,
}

/// The texts longer than this are not put together.
const LONGEST: usize = 200;

impl Reasoner<'_> {
    // ----- conditions ----------------------------------------------------

    /// All of these conditions.
    pub(super) fn and(&mut self, bs: Vec<B>) -> B {
        if bs.iter().any(|b| matches!(b, B::Is(false))) {
            return B::Is(false);
        }
        let mut bs: Vec<B> = bs.into_iter().filter(|b| !matches!(b, B::Is(true))).collect();
        match bs.len() {
            0 => B::Is(true),
            1 => bs.remove(0),
            _ => {
                let nots = bs.iter().map(|b| self.not(b)).collect();
                self.meaning(Meaning { yes: bs, no: vec![B::Any(nots)] })
            }
        }
    }

    /// One of these conditions.
    pub(super) fn or(&mut self, bs: Vec<B>) -> B {
        if bs.iter().any(|b| matches!(b, B::Is(true))) {
            return B::Is(true);
        }
        let mut bs: Vec<B> = bs.into_iter().filter(|b| !matches!(b, B::Is(false))).collect();
        match bs.len() {
            0 => B::Is(false),
            1 => bs.remove(0),
            _ => B::Any(bs),
        }
    }

    pub(super) fn meaning(&mut self, m: Meaning) -> B {
        let id = self.fresh();
        self.meanings.insert(id, m);
        B::Sure(id, true)
    }

    /// The same condition as `b`; when it is true, `more` is true too.
    pub(super) fn with_more(&mut self, b: B, more: Vec<B>, path: &mut Path) -> B {
        if more.is_empty() || matches!(b, B::Is(false)) {
            return b;
        }
        if self.proved(path, &b) {
            more.iter().for_each(|m| self.assume(path, m));
            return b;
        }
        let not = self.not(&b);
        self.meaning(Meaning { yes: std::iter::once(b).chain(more).collect(), no: vec![not] })
    }

    /// Runs `f` on the side: what it gives, and what it says is true, without
    /// saying it on this path.
    pub(super) fn aside<T>(&mut self, path: &mut Path, f: impl FnOnce(&mut Self, &mut Path) -> T) -> (T, Vec<B>) {
        let mut inside = path.clone();
        let out = f(self, &mut inside);
        let more = learnt(path, &inside);
        // (What a value relies on is written as soon as there is one.)
        path.relies.append(&mut inside.relies);
        (out, more)
    }

    // ----- options and results -------------------------------------------

    pub(super) fn choice(&mut self, c: Choice) -> V {
        let id = self.fresh();
        self.choices.insert(id, c);
        V::Thing(id)
    }

    pub(super) fn some(&mut self, yes: B, value: V) -> V {
        let other = self.thing();
        self.choice(Choice { kind: Kind::Option, yes, value, other })
    }

    /// `Some`, `None`, `Ok` and `Err`, when the program has no type of its own
    /// with these names.
    pub(super) fn built_in_ctor(&mut self, name: &str, args: &[V]) -> Option<V> {
        let (kind, yes) = match (name, args) {
            ("Some", [_]) => (Kind::Option, true),
            ("None", []) => (Kind::Option, false),
            ("Ok", [_]) => (Kind::Result, true),
            ("Err", [_]) => (Kind::Result, false),
            _ => return None,
        };
        let given = |on: bool| if on { args.first().cloned() } else { None };
        let (value, other) = (given(yes), given(!yes));
        let value = value.unwrap_or_else(|| self.thing());
        let other = other.unwrap_or_else(|| self.thing());
        Some(self.choice(Choice { kind, yes: B::Is(yes), value, other }))
    }

    /// `Option(Int)`: a value of this type, which is believed.
    pub(super) fn typed_choice(&mut self, t: &Rc<TypeExpr>, what: &str, path: &mut Path, depth: u32) -> Option<V> {
        let TypeKind::Named(n, args) = &t.kind else { return None };
        let kind = match (&*n.name(), args.len()) {
            ("Option", 0 | 1) => Kind::Option,
            ("Result", 0 | 2) => Kind::Result,
            _ => return None,
        };
        let before = path.relies.clone();
        let mut part = |r: &mut Self, i: usize, yes: B| {
            let ty = args.get(i).map(|t| Rc::new(t.clone()));
            let (v, more) = r.aside(path, |r, p| r.of_type_in(ty.as_ref(), what, p, depth + 1));
            (v, r.with_more(yes, more, path))
        };
        let yes = B::Sure(self.fresh(), true);
        let (value, yes) = part(self, 0, yes);
        // (Nothing more is kept of what an error holds.)
        let (other, _) = part(self, 1, B::Is(false));
        // The type is written whole: not its parts too.
        path.relies.retain(|s| before.contains(s) || !s.starts_with(&format!("{what}: ")));
        Some(self.choice(Choice { kind, yes, value, other }))
    }

    /// What is known of this value as an Option or a Result: for one of which
    /// nothing is known, that there may be a value.
    pub(super) fn choice_of(&mut self, v: &V) -> Option<Choice> {
        let V::Thing(id) = v else { return None };
        if let Some(c) = self.choices.get(id) {
            return Some(c.clone());
        }
        if self.is_counted(*id)
            || self.is_dict(*id)
            || self.is_record(*id)
            || self.is_word(*id)
            || self.types.contains_key(id)
            || self.own.contains_key(id)
        {
            return None;
        }
        let yes = B::Sure(self.fresh(), true);
        let c = Choice { kind: Kind::Unknown, yes, value: self.thing(), other: self.thing() };
        self.choices.insert(*id, c.clone());
        Some(c)
    }

    pub(super) fn kind_of(&self, id: u32) -> Kind {
        self.choices.get(&id).map_or(Kind::Unknown, |c| c.kind)
    }

    /// `Some(p)`, `None`, `Ok(p)` or `Err(p)` as a pattern: what `p` gets, and
    /// what is true then. `None`: it is another pattern.
    pub(super) fn choice_pattern(&mut self, name: &str, pats: &[Pattern], v: &V) -> Option<(Vec<V>, B)> {
        let (kind, yes) = match (name, pats.len()) {
            ("Some", 1) => (Kind::Option, true),
            ("None", 0) => (Kind::Option, false),
            ("Ok", 1) => (Kind::Result, true),
            ("Err", 1) => (Kind::Result, false),
            _ => return None,
        };
        let c = self.choice_of(v)?;
        if c.kind != Kind::Unknown && c.kind != kind {
            return Some((pats.iter().map(|_| V::Unit).collect(), B::Is(false)));
        }
        let b = if yes { c.yes.clone() } else { self.not(&c.yes) };
        let v = if yes { c.value } else { c.other };
        Some((pats.iter().map(|_| v.clone()).collect(), b))
    }

    /// `x?`: goes on with the value, or leaves the function with `x`.
    pub(super) fn tried(&mut self, v: V, path: Path) -> Paths {
        let known = self.choice_of(&v).filter(|c| c.kind != Kind::Unknown);
        let Some(c) = known else {
            let leaves = Path { certain: false, ..path.clone() };
            let (kept, left) = (self.thing(), self.thing());
            return vec![(path, Out::Value(kept)), (leaves, Out::Return(left))];
        };
        let mut out = Vec::new();
        out.extend(self.branch(path.clone(), &c.yes, true).map(|p| (p, Out::Value(c.value))));
        out.extend(self.branch(path, &c.yes, false).map(|p| (p, Out::Return(v))));
        out
    }

    /// `unwrap(x)`: the program stops when there is no value.
    pub(super) fn unwrapped(&mut self, at: Span, v: &V, mut path: Path) -> Paths {
        let place = (at, What::Unwrap, at);
        let Some(c) = self.choice_of(v) else {
            self.unproved(place, Why::Unknown);
            return vec![(path, Out::Value(self.thing()))];
        };
        self.judge(place, &c.yes, &path, &[]);
        self.after(&mut path, &c.yes);
        vec![(path, Out::Value(c.value))]
    }

    /// `a` when the condition is true, `b` when it is not.
    fn either(&mut self, yes: &B, a: &V, b: &V, path: &mut Path) -> V {
        if self.proved(path, yes) {
            return a.clone();
        }
        let no = self.not(yes);
        if self.proved(path, &no) {
            return b.clone();
        }
        // The value is not known, but it is one of both.
        let one_of = |r: &mut Self, path: &mut Path, new: &Poly, x: &Poly, y: &Poly| {
            let same = [x, y].map(|n| r.fact(Fact::equal(new, n, true)));
            let [x, y] = same;
            let both = [r.and(vec![yes.clone(), x]), r.and(vec![no.clone(), y])];
            r.assume(path, &B::Any(both.to_vec()));
        };
        match (a, b) {
            (V::Int(x), V::Int(y)) => {
                let new = Poly::atom(self.fresh());
                one_of(self, path, &new, x, y);
                V::Int(new)
            }
            (V::Bool(x), V::Bool(y)) => {
                let both = vec![self.and(vec![yes.clone(), x.clone()]), self.and(vec![no.clone(), y.clone()])];
                V::Bool(self.or(both))
            }
            (V::Thing(x), V::Thing(y)) if self.is_text(*x) && self.is_text(*y) => {
                let (x, y) = (self.known_length(*x, path), self.known_length(*y, path));
                let new = Poly::atom(self.fresh());
                one_of(self, path, &new, &x, &y);
                self.new_text(new)
            }
            _ => {
                let shape = self.shape(a, path, 0).with(&self.shape(b, path, 0));
                self.of_shape(&shape, path)
            }
        }
    }

    /// The built-in functions that take an Option or a Result.
    pub(super) fn choice_builtin(&mut self, name: &str, vs: &[V], path: &mut Path) -> Option<V> {
        let asks = matches!(name, "is_some" | "is_none" | "is_ok" | "is_err");
        if !asks && !matches!(name, "unwrap_or" | "ok_or" | "map" | "and_then") {
            return None;
        }
        let c = self.choice_of(vs.first()?)?;
        if asks {
            let kind = if matches!(name, "is_some" | "is_none") { Kind::Option } else { Kind::Result };
            let wanted = if matches!(name, "is_some" | "is_ok") { c.yes.clone() } else { self.not(&c.yes) };
            return Some(V::Bool(match c.kind {
                k if k == kind => wanted,
                // (It may be something else: only a true answer says something.)
                Kind::Unknown => self.meaning(Meaning { yes: vec![wanted], no: Vec::new() }),
                _ => B::Is(false),
            }));
        }
        if c.kind == Kind::Unknown {
            return None;
        }
        Some(match (name, &vs[1..]) {
            ("unwrap_or", [default]) => self.either(&c.yes, &c.value, default, path),
            ("ok_or", [error]) if c.kind == Kind::Option => self.choice(Choice { kind: Kind::Result, other: error.clone(), ..c }),
            ("map", [V::Func(f, around)]) => {
                let (given, more) = self.given(&c, f, around, path);
                let (value, yes) = match given {
                    Some([v]) => (v, self.with_more(c.yes.clone(), more, path)),
                    None => (self.thing(), c.yes.clone()),
                };
                self.choice(Choice { yes, value, ..c })
            }
            ("and_then", [V::Func(f, around)]) => {
                let (given, more) = self.given(&c, f, around, path);
                let inner = given.and_then(|[v]| self.choice_of(&v)).filter(|d| d.kind == c.kind)?;
                let yes = self.with_more(c.yes.clone(), more, path);
                let yes = self.and(vec![yes, inner.yes]);
                let other = self.thing();
                self.choice(Choice { kind: c.kind, yes, value: inner.value, other })
            }
            _ => return None,
        })
    }

    /// What the function gives for the value of `c`, and what is true when
    /// there is one.
    fn given(&mut self, c: &Choice, f: &Rc<FnDef>, around: &Names, path: &mut Path) -> (Option<[V; 1]>, Vec<B>) {
        let mut inside = path.clone();
        self.assume(&mut inside, &c.yes);
        let start = inside.clone();
        let Some(mut all) = self.apply(f, around, c.value.clone(), &inside) else { return (None, Vec::new()) };
        if let [(p, v)] = &mut all[..] {
            path.relies.append(&mut p.relies);
            return (Some([v.clone()]), learnt(&start, p));
        }
        let shape = self.common(&all);
        for (p, _) in &mut all {
            path.relies.append(&mut p.relies);
        }
        let v = self.of_shape(&shape, &mut inside);
        path.relies.append(&mut inside.relies.clone());
        (Some([v]), learnt(&start, &inside))
    }

    /// `first(xs)`, `get(xs i)`, `find(xs f)`: an element of a list or a
    /// character of a text, when there is one. And `min_by(xs f)`.
    pub(super) fn one_element(&mut self, name: &str, id: u32, more: &[V], path: &mut Path) -> Option<V> {
        let zero = Poly::constant(0);
        let len = self.known_length(id, path);
        let some = Fact::at_least(&len, &zero, 1);
        let (yes, of) = match (name, more) {
            ("first" | "last", []) => (self.fact(some), id),
            ("get", [V::Int(i)]) => {
                let low = self.fact(len.plus(1, i).and_then(|p| Fact::at_least(&p, &zero, 0)));
                let high = self.fact(Fact::at_least(&len, i, 1));
                (self.and(vec![low, high]), id)
            }
            ("find" | "find_last", [V::Func(f, around)]) if self.is_list(id) => {
                let some = self.fact(some);
                let yes = self.meaning(Meaning { yes: vec![some], no: Vec::new() });
                let V::Thing(kept) = self.part(Origin::Kept(id, f.clone(), around.clone()), &len, path) else { return None };
                (yes, kept)
            }
            // The element itself: with an empty list, the program stops.
            ("min_by" | "max_by", [_]) if self.is_list(id) => {
                let some = self.fact(some);
                self.after(path, &some);
                return Some(self.element(id, path));
            }
            _ => return None,
        };
        let (v, more) = self.aside(path, |r, p| r.element(of, p));
        let yes = self.with_more(yes, more, path);
        Some(self.some(yes, v))
    }

    /// `index_of(xs v)`: a position in it, when there is one.
    pub(super) fn position(&mut self, id: u32, piece: Option<&V>, path: &mut Path) -> V {
        let len = self.known_length(id, path);
        let at = Poly::atom(self.fresh());
        // (`""` is found in every text, even after its last character.)
        let (size, always) = match piece {
            Some(V::Thing(p)) if self.is_text(id) && self.is_text(*p) => (self.known_length(*p, path), self.is_empty_text(*p)),
            Some(_) if self.is_text(id) => (Poly::constant(0), false),
            _ => (Poly::constant(1), false),
        };
        let mut yes = vec![self.fact(Fact::at_least(&at, &Poly::constant(0), 0))];
        yes.push(self.fact(at.plus(1, &size).and_then(|end| Fact::at_least(&len, &end, 0))));
        let yes = if always {
            yes.iter().for_each(|b| self.assume(path, b));
            B::Is(true)
        } else {
            self.meaning(Meaning { yes, no: Vec::new() })
        };
        self.some(yes, V::Int(at))
    }

    /// `a == b`, for two Options or two Results.
    pub(super) fn equal_choices(&mut self, a: u32, b: u32) -> Option<B> {
        let (x, y) = (self.choices.get(&a)?.clone(), self.choices.get(&b)?.clone());
        if x.kind == Kind::Unknown || y.kind == Kind::Unknown || a == b {
            return None;
        }
        if x.kind != y.kind {
            return Some(B::Is(false));
        }
        let mut found = Vec::new();
        for yes in [true, false] {
            let sides = [&x.yes, &y.yes].map(|b| if yes { b.clone() } else { self.not(b) });
            if sides.iter().any(|b| matches!(b, B::Is(false))) {
                continue;
            }
            let equal = match (yes, x.kind) {
                (true, _) => self.equal(&x.value, &y.value),
                (_, Kind::Option) => B::Is(true),
                _ => self.equal(&x.other, &y.other),
            };
            let [p, q] = sides;
            found.push(self.and(vec![p, q, equal]));
        }
        Some(self.or(found))
    }

    /// The kind of a value which is an Option or a Result.
    pub(super) fn choice_shape(&mut self, c: &Choice, path: &Path, depth: u32) -> Shape {
        let no = self.not(&c.yes);
        let (always, never) = (self.proved(path, &c.yes), self.proved(path, &no));
        let value = if never { Shape::None } else { self.shape(&c.value, path, depth) };
        let other = if always || c.kind == Kind::Option { Shape::None } else { self.shape(&c.other, path, depth) };
        let yes = if always {
            Some(true)
        } else if never {
            Some(false)
        } else {
            None
        };
        Shape::Choice(c.kind, yes, Box::new([value, other]))
    }

    pub(super) fn choice_of_shape(&mut self, kind: Kind, yes: Option<bool>, parts: &[Shape; 2], path: &mut Path) -> V {
        let yes = yes.map_or_else(|| B::Sure(self.fresh(), true), B::Is);
        let (value, more) = self.aside(path, |r, p| r.of_shape(&parts[0], p));
        let yes = self.with_more(yes, more, path);
        let (other, _) = self.aside(path, |r, p| r.of_shape(&parts[1], p));
        self.choice(Choice { kind, yes, value, other })
    }

    // ----- texts ---------------------------------------------------------

    /// Is it a text for sure?
    pub(super) fn is_text(&self, id: u32) -> bool {
        self.built_texts.contains(&id)
            || self.literal(id).is_some()
            || self.types.get(&id).is_some_and(|t| match &t.kind {
                TypeKind::Named(n, args) => args.is_empty() && &*n.name() == "Text" && self.type_named(*n, t.span).is_none(),
                _ => false,
            })
    }

    fn is_empty_text(&self, id: u32) -> bool {
        self.literal(id).is_some_and(|t| t.is_empty())
    }

    pub(super) fn new_text(&mut self, len: Poly) -> V {
        let id = self.fresh();
        self.built_texts.insert(id);
        self.lengths.insert(id, len);
        V::Thing(id)
    }

    /// A text written in the code, or known like one.
    pub(super) fn written_text(&mut self, t: &str) -> V {
        self.same_for(format!("text {t:?}"), |r| {
            let id = r.fresh();
            r.lengths.insert(id, Poly::constant(t.chars().count() as i128));
            r.text_value(id, t, false);
            V::Thing(id)
        })
    }

    /// The same text each time for the same question.
    fn text_about(&mut self, what: &str, vs: &[&V], len: Option<Poly>) -> u32 {
        let v = self.about(what, vs, |r| {
            let len = len.unwrap_or_else(|| Poly::atom(r.fresh()));
            r.new_text(len)
        });
        match v {
            V::Thing(id) => id,
            _ => self.fresh(),
        }
    }

    /// The text between these two lengths, both included.
    fn text_between(&mut self, what: &str, vs: &[&V], least: Option<Poly>, most: Option<Poly>, path: &mut Path) -> V {
        let id = self.text_about(what, vs, None);
        let len = self.known_length(id, path);
        for f in [least.map(|n| Fact::at_least(&len, &n, 0)), most.map(|n| Fact::at_least(&n, &len, 0))].into_iter().flatten() {
            let b = self.fact(f);
            self.assume(path, &b);
        }
        V::Thing(id)
    }

    /// The length of what `v` becomes in a text; `false`: at least this.
    fn written_length(&mut self, v: &V, path: &mut Path) -> (Poly, bool) {
        match v {
            V::Thing(id) if self.is_text(*id) => (self.known_length(*id, path), true),
            V::Int(n) => match n.value() {
                Some(n) => (Poly::constant(n.to_string().len() as i128), true),
                None => (Poly::constant(1), false),
            },
            V::Bool(_) | V::Float(_) | V::Number(_) => (Poly::constant(1), false),
            _ => (Poly::constant(0), false),
        }
    }

    /// `"{name}: {n}"`.
    pub(super) fn template(&mut self, parts: &[TemplatePart], vs: Vec<V>, path: &mut Path) -> V {
        let mut values = vs.into_iter();
        let (mut whole, mut exact, mut len) = (Some(String::new()), true, Some(Poly::default()));
        for part in parts {
            let (more, sure) = match part {
                TemplatePart::Lit(t) => {
                    whole = whole.map(|w| w + t);
                    (Poly::constant(t.chars().count() as i128), true)
                }
                TemplatePart::Expr(_) => {
                    let Some(v) = values.next() else { return self.thing() };
                    let text = match &v {
                        V::Thing(id) => self.literal(*id).map(|t| t.to_string()),
                        V::Int(n) => n.value().map(|n| n.to_string()),
                        _ => None,
                    };
                    whole = whole.zip(text).map(|(w, t)| w + &t);
                    self.written_length(&v, path)
                }
            };
            exact &= sure;
            len = len.and_then(|n| n.plus(1, &more));
        }
        if let Some(t) = whole.filter(|t| t.len() <= LONGEST) {
            return self.written_text(&t);
        }
        match len {
            Some(len) if exact => self.new_text(len),
            least => {
                let len = Poly::atom(self.fresh());
                let enough = least.and_then(|n| Fact::at_least(&len, &n, 0));
                let b = self.fact(enough);
                self.assume(path, &b);
                self.new_text(len)
            }
        }
    }

    /// `a + b`, when one of them is a text for sure.
    pub(super) fn joined_texts(&mut self, a: &V, b: &V, path: &mut Path) -> Option<V> {
        let text = |r: &Self, v: &V| matches!(v, V::Thing(id) if r.is_text(*id));
        let ready = |r: &Self, v: &V| text(r, v) || Self::is_number(v);
        if !(text(self, a) && ready(self, b) || text(self, b) && ready(self, a)) {
            return None;
        }
        if let (V::Thing(x), V::Thing(y)) = (a, b) {
            if let (Some(x), Some(y)) = (self.literal(*x), self.literal(*y)) {
                if x.len() + y.len() <= LONGEST {
                    return Some(self.written_text(&format!("{x}{y}")));
                }
            }
        }
        let ((n, exact), (m, too)) = (self.written_length(a, path), self.written_length(b, path));
        let len = n.plus(1, &m)?;
        if exact && too {
            return Some(V::Thing(self.text_about("join", &[a, b], Some(len))));
        }
        Some(self.text_between("join", &[a, b], Some(len), None, path))
    }

    /// `a == b`, for two texts: what their lengths say of it.
    pub(super) fn equal_texts(&mut self, a: &V, b: &V) -> Option<B> {
        let (V::Thing(x), V::Thing(y)) = (a, b) else { return None };
        if !self.is_text(*x) || !self.is_text(*y) {
            return None;
        }
        if x == y {
            return Some(B::Is(true));
        }
        if let (Some(x), Some(y)) = (self.literal(*x), self.literal(*y)) {
            return Some(B::Is(x == y));
        }
        let (n, m) = (self.length(*x), self.length(*y));
        let same = self.fact(Fact::equal(&n, &m, true));
        if self.is_empty_text(*x) || self.is_empty_text(*y) || matches!(same, B::Is(false)) {
            return Some(same);
        }
        let (first, second) = if x < y { (a, b) } else { (b, a) };
        let b = self.sure("equal", &[first, second]);
        self.says(&b, same);
        Some(b)
    }

    /// When the condition `b` is true, so is `then`.
    fn says(&mut self, b: &B, then: B) {
        if let (B::Sure(id, true), false) = (b, matches!(then, B::Is(true))) {
            self.meanings.entry(*id).or_insert_with(|| Meaning { yes: vec![then], no: Vec::new() });
        }
    }

    /// The built-in functions whose first argument is a text.
    pub(super) fn text_builtin(&mut self, name: &str, id: u32, more: &[V], path: &mut Path) -> Option<V> {
        let len = self.known_length(id, path);
        let me = V::Thing(id);
        let all: Vec<&V> = std::iter::once(&me).chain(more).collect();
        let zero = Poly::constant(0);
        let one_char = Shape::Text(Some(1));
        Some(match (name, more) {
            ("text", []) => me,
            ("first" | "last", []) | ("get", [V::Int(_)]) => return self.one_element(name, id, more, path),
            ("index_of" | "last_index_of", [piece]) => self.position(id, Some(piece), path),
            // (`"ß"` has two letters in uppercase.)
            ("upper" | "lower", []) => self.text_between(name, &all, Some(len), None, path),
            ("trim" | "trim_start" | "trim_end", []) => self.text_between(name, &all, None, Some(len), path),
            ("slice", _) => self.text_between(name, &all, None, Some(len), path),
            ("reverse", []) => V::Thing(self.text_about(name, &all, Some(len))),
            ("repeat", [V::Int(n)]) => {
                self.not_below_0(n, path);
                match len.times(n) {
                    Some(size) => V::Thing(self.text_about(name, &all, Some(size))),
                    None => self.text_between(name, &all, None, None, path),
                }
            }
            ("take" | "first" | "drop" | "last", [V::Int(n)]) => {
                let size = if name == "drop" {
                    self.one_of(&[len.plus(-1, n), Some(zero)], true, path)
                } else {
                    self.one_of(&[Some(n.clone()), Some(len)], false, path)
                };
                let V::Int(size) = size else { return None };
                self.not_below_0(n, path);
                self.new_text(size)
            }
            ("pad_left" | "pad_right" | "center", [V::Int(width), ..]) => {
                let size = self.one_of(&[Some(width.clone()), Some(len)], true, path);
                let V::Int(size) = size else { return None };
                self.new_text(size)
            }
            ("replace", [_, _]) => self.text_between(name, &all, None, None, path),
            ("chars", []) => self.list(Origin::Shaped(one_char), len),
            ("split", []) | ("lines" | "words", []) => self.texts(0, path),
            ("split", [V::Thing(by)]) => {
                // (`split("" "")` is empty; with another separator, there is always a part.)
                let least = self.literal(*by).is_some_and(|t| !t.is_empty());
                self.texts(i128::from(least), path)
            }
            ("contains" | "starts_with" | "ends_with", [piece @ V::Thing(p)]) if self.is_text(*p) => {
                if let (Some(t), Some(p)) = (self.literal(id), self.literal(*p)) {
                    return Some(V::Bool(B::Is(match name {
                        "contains" => t.contains(&*p),
                        "starts_with" => t.starts_with(&*p),
                        _ => t.ends_with(&*p),
                    })));
                }
                if self.is_empty_text(*p) {
                    return Some(V::Bool(B::Is(true)));
                }
                let size = self.length(*p);
                let b = self.sure(name, &[&me, piece]);
                let enough = self.fact(Fact::at_least(&len, &size, 0));
                self.says(&b, enough);
                V::Bool(b)
            }
            ("parse_int", []) => self.parsed(name, &me, true),
            ("parse_float", []) => self.parsed(name, &me, false),
            _ => return None,
        })
    }

    /// After `take(t n)`: below 0, the program stops.
    fn not_below_0(&mut self, n: &Poly, path: &mut Path) {
        let b = self.fact(Fact::at_least(n, &Poly::constant(0), 0));
        self.after(path, &b);
    }

    /// `text(n)`, and the texts made of a list.
    pub(super) fn as_text(&mut self, name: &str, vs: &[V], path: &mut Path) -> Option<V> {
        match (name, vs) {
            ("text", [V::Int(n)]) => match n.value() {
                Some(n) => Some(self.written_text(&n.to_string())),
                None => Some(self.text_between(name, &[&vs[0]], Some(Poly::constant(1)), None, path)),
            },
            ("join", [V::Thing(id)] | [V::Thing(id), _]) if self.is_list(*id) => {
                Some(self.text_between(name, &vs.iter().collect::<Vec<_>>(), None, None, path))
            }
            _ => None,
        }
    }

    /// A list of texts, with at least this number of them.
    fn texts(&mut self, least: i128, path: &mut Path) -> V {
        let len = Poly::atom(self.fresh());
        let b = self.fact(Fact::at_least(&len, &Poly::constant(least), 0));
        self.assume(path, &b);
        self.list(Origin::Shaped(Shape::Text(None)), len)
    }

    /// `parse_int(t)`: the same result each time for the same text.
    fn parsed(&mut self, name: &str, t: &V, whole: bool) -> V {
        self.about(name, &[t], |r| {
            let value = if whole { r.int() } else { r.thing() };
            let len = Poly::atom(r.fresh());
            let other = r.new_text(len);
            let yes = B::Sure(r.fresh(), true);
            r.choice(Choice { kind: Kind::Result, yes, value, other })
        })
    }

    /// The name of a pattern that takes every value.
    pub(super) fn takes_all(p: &Pattern) -> bool {
        matches!(p.kind, crate::ast::PatKind::Wildcard | crate::ast::PatKind::Bind(_))
    }
}

/// What is true on `after`, and was not said on `before`.
fn learnt(before: &Path, after: &Path) -> Vec<B> {
    let mut out: Vec<B> = Vec::new();
    // (Shorter: only what is common to several cases was kept.)
    let facts = after.facts.get(before.facts.len()..).unwrap_or(&after.facts);
    out.extend(facts.iter().cloned().map(B::Fact));
    let orders = after.orders.get(before.orders.len()..).unwrap_or(&after.orders);
    out.extend(orders.iter().copied().map(B::Order));
    let any = after.any.get(before.any.len()..).unwrap_or(&after.any);
    out.extend(any.iter().cloned().map(B::Any));
    out.extend(after.sure.iter().filter(|(id, _)| !before.sure.contains_key(id)).map(|(id, x)| B::Sure(*id, *x)));
    if after.dead && !before.dead {
        out.push(B::Is(false));
    }
    out
}
