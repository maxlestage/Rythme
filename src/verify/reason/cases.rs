//! What is known of the values of a type with several cases, and of the
//! functions with several definitions.
//!
//! Which case a value is, is a whole number: the place of its constructor in
//! its type, or -1 when it may be a value of another type. A pattern that
//! does not take the value says that this number is another one: after all
//! the cases, nothing is left. The fields of a case are the same ones each
//! time, and what is known of them is only true in this case.
//!
//! Each value has a weight: 0 for a number, a text or a function, 1 more than
//! all its parts for a value of a type, a record or an Option, and for a
//! list, one more for each element than its own. A part always weighs less
//! than the whole: a function that calls itself on parts ends.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use crate::ast::{self, Expr, PatKind, Pattern, TypeExpr, TypeKind};
use crate::symbol::Sym;

use super::options::Kind;
use super::{Fact, Known, Path, Poly, Reasoner, B, V};

/// What is known of a value as one of this type.
#[derive(Clone)]
pub(super) struct Cases {
    which: Poly,
    /// It is of this type for sure.
    sure: bool,
    fields: HashMap<usize, Held>,
}

/// The fields of a case, what is true of them, and what this relies on.
type Held = (Vec<V>, Vec<B>, BTreeSet<Rc<str>>);

/// `t`, with these types in the place of its variables.
fn filled(t: &TypeExpr, by: &HashMap<Sym, &TypeExpr>) -> TypeExpr {
    let all = |ts: &[TypeExpr]| ts.iter().map(|t| filled(t, by)).collect();
    let kind = match &t.kind {
        TypeKind::Var(s) => return by.get(s).map_or_else(|| t.clone(), |t| (*t).clone()),
        TypeKind::Named(n, args) => TypeKind::Named(*n, all(args)),
        TypeKind::List(of) => TypeKind::List(Box::new(filled(of, by))),
        TypeKind::Record(fields) => TypeKind::Record(fields.iter().map(|(k, t)| (k.clone(), filled(t, by))).collect()),
        TypeKind::Func(args, ret) => TypeKind::Func(all(args), Box::new(filled(ret, by))),
    };
    TypeExpr { kind, span: t.span }
}

/// The types of the fields of a constructor, in a type with these arguments.
pub(super) fn field_types(known: &Known, i: usize, args: &[TypeExpr]) -> Vec<Option<Rc<TypeExpr>>> {
    let types = &known.variants[i].2;
    if args.is_empty() || args.len() != known.params.len() {
        return types.clone();
    }
    let by: HashMap<Sym, &TypeExpr> = known.params.iter().copied().zip(args).collect();
    types.iter().map(|t| t.as_ref().map(|t| Rc::new(filled(t, &by)))).collect()
}

/// More paths than this are not followed after a pattern.
const MOST: usize = 8;

impl Reasoner<'_> {
    /// The type of the program that this value has for sure, and its arguments.
    pub(super) fn own_type(&self, id: u32) -> Option<(Rc<Known>, Vec<TypeExpr>)> {
        if let Some(known) = self.own.get(&id) {
            return Some((known.clone(), Vec::new()));
        }
        let t = self.types.get(&id)?;
        match &t.kind {
            TypeKind::Named(n, args) => Some((self.type_named(*n, t.span)?, args.clone())),
            _ => None,
        }
    }

    /// A value of this type, any of its cases.
    pub(super) fn of_known(&mut self, known: &Rc<Known>) -> V {
        let id = self.fresh();
        self.own.insert(id, known.clone());
        V::Thing(id)
    }

    /// What is known of `id` as a value of this type; `None`: it is never one.
    fn cases(&mut self, id: u32, known: &Rc<Known>) -> Option<Cases> {
        let key = (id, Rc::as_ptr(known) as usize);
        if let Some(c) = self.cases.get(&key) {
            return Some(c.clone());
        }
        let own = self.own_type(id);
        let sure = own.as_ref().is_some_and(|(k, _)| Rc::ptr_eq(k, known));
        let other = own.is_some() || self.is_counted(id) || self.is_dict(id) || self.is_record(id) || self.kind_of(id) != Kind::Unknown;
        if !sure && (other || self.is_word(id)) {
            return None;
        }
        let c = Cases { which: Poly::atom(self.fresh()), sure, fields: HashMap::new() };
        self.cases.insert(key, c.clone());
        Some(c)
    }

    /// Is `v` made by the constructor `i` of this type?
    pub(super) fn is_case(&mut self, v: &V, known: &Rc<Known>, i: usize, path: &mut Path) -> B {
        let id = match v {
            V::Made(k, j, _) => return B::Is(Rc::ptr_eq(k, known) && i == *j),
            V::Thing(id) => *id,
            _ => return B::Is(false),
        };
        let Some(c) = self.cases(id, known) else { return B::Is(false) };
        let least = if c.sure { 0 } else { -1 };
        let most = Poly::constant(known.variants.len() as i128 - 1);
        for f in [Fact::at_least(&c.which, &Poly::constant(least), 0), Fact::at_least(&most, &c.which, 0)] {
            let b = self.fact(f);
            if !matches!(&b, B::Fact(f) if path.facts.contains(f)) {
                self.assume(path, &b);
            }
        }
        if c.sure && known.variants.len() == 1 {
            return B::Is(true);
        }
        self.fact(Fact::equal(&c.which, &Poly::constant(i as i128), true))
    }

    /// The fields of the constructor `i` in `v`, and what is true of them, when
    /// it is this case.
    fn held(&mut self, v: &V, known: &Rc<Known>, i: usize) -> Held {
        let count = known.variants[i].1.len();
        let unknown = |r: &mut Self| ((0..count).map(|_| r.thing()).collect(), Vec::new(), BTreeSet::new());
        let id = match v {
            V::Made(k, j, parts) if Rc::ptr_eq(k, known) && i == *j => return (parts.clone(), Vec::new(), BTreeSet::new()),
            V::Thing(id) => *id,
            _ => return unknown(self),
        };
        let Some(c) = self.cases(id, known) else { return unknown(self) };
        if let Some(held) = c.fields.get(&i) {
            return held.clone();
        }
        let args = self.own_type(id).map(|(_, args)| args).unwrap_or_default();
        let types = field_types(known, i, &args);
        let mut clean = Path::default();
        let (parts, more) = self.aside(&mut clean, |r, p| {
            let (ctor, fields, _) = &known.variants[i];
            let parts: Vec<V> = fields.iter().zip(&types).map(|(f, t)| r.of_type(t.as_ref(), &format!("{ctor}.{f}"), p)).collect();
            r.assume_rule(known, *ctor, fields, &parts, p);
            parts
        });
        let held: Held = (parts, more, clean.relies);
        if let Some(c) = self.cases.get_mut(&(id, Rc::as_ptr(known) as usize)) {
            c.fields.insert(i, held.clone());
        }
        held
    }

    /// The fields of `v`, on a path where it is made by the constructor `i`.
    pub(super) fn fields_of(&mut self, v: &V, known: &Rc<Known>, i: usize, path: &mut Path) -> Vec<V> {
        let (parts, more, mut relies) = self.held(v, known, i);
        for b in &more {
            if !matches!(b, B::Fact(f) if path.facts.contains(f)) {
                self.assume(path, b);
            }
        }
        path.relies.append(&mut relies);
        self.weighs_more(v, &parts, path);
        parts
    }

    /// `v.name` for a value of a type with several cases: those that have this
    /// field. `None`: it is not known to have such a type.
    pub(super) fn case_field(&mut self, v: &V, name: Sym, path: &mut Path) -> Option<V> {
        let V::Thing(id) = v else { return None };
        let (known, _) = self.own_type(*id)?;
        let with: Vec<(usize, usize)> = known
            .variants
            .iter()
            .enumerate()
            .filter_map(|(i, (_, fields, _))| Some((i, fields.iter().position(|f| *f == name)?)))
            .collect();
        match with[..] {
            // (In another case, the program stops there.)
            [(i, at)] => {
                let b = self.is_case(v, &known, i, path);
                self.after(path, &b);
                self.fields_of(v, &known, i, path).get(at).cloned()
            }
            _ => None,
        }
    }

    /// The parts of two values of this type are equal.
    pub(super) fn equal_cases(&mut self, a: &V, b: &V) -> Option<B> {
        let (made, other) = match (a, b) {
            (V::Made(..), _) => (a, b),
            (_, V::Made(..)) => (b, a),
            _ => return None,
        };
        let V::Made(known, i, parts) = made else { return None };
        if !matches!(other, V::Made(..) | V::Thing(_)) {
            return Some(B::Is(false));
        }
        let mut all = vec![self.is_case(other, known, *i, &mut Path::default())];
        if let [B::Is(false)] = all[..] {
            return Some(B::Is(false));
        }
        let (others, ..) = self.held(other, known, *i);
        for (x, y) in parts.iter().zip(&others) {
            all.push(self.equal(x, y));
        }
        Some(self.and(all))
    }

    /// Is it the number written in this pattern?
    pub(super) fn is_written(&mut self, pat: &Pattern, v: &V) -> Option<B> {
        let written = match &pat.kind {
            PatKind::Int(n) => V::Int(Poly::constant(i128::from(*n))),
            PatKind::Float(x) => V::Float(*x),
            _ => return None,
        };
        Some(self.equal(v, &written))
    }

    /// What is true when `v` has not the shape of this pattern; `None`: not known.
    pub(super) fn not_taken(&mut self, pat: &Pattern, v: &V, path: &mut Path) -> Option<B> {
        Some(match (&pat.kind, v) {
            (PatKind::Wildcard | PatKind::Bind(_), _) | (PatKind::Unit, V::Unit) => B::Is(false),
            (PatKind::Int(n), V::Int(q)) => self.fact(Fact::equal(q, &Poly::constant(i128::from(*n)), false)),
            (PatKind::Int(_) | PatKind::Float(_), v) if Self::is_number(v) => {
                let is = self.is_written(pat, v)?;
                self.not(&is)
            }
            // (Another value than `true` and `false` is neither.)
            (PatKind::Bool(x), V::Bool(b)) => {
                if *x {
                    self.not(b)
                } else {
                    b.clone()
                }
            }
            (PatKind::Range(ast::Num::Int(a), ast::Num::Int(b)), V::Int(p)) => {
                let below = self.fact(Fact::at_least(&Poly::constant(i128::from(*a)), p, 1));
                let above = self.fact(Fact::at_least(p, &Poly::constant(i128::from(*b)), 1));
                self.or(vec![below, above])
            }
            (PatKind::Or(pats), v) => {
                let mut all = Vec::new();
                for p in pats {
                    all.push(self.not_taken(p, v, path)?);
                }
                self.and(all)
            }
            // (Another empty value, like `""`, is not `[]`.)
            (PatKind::List(pats, None), V::Thing(id)) if pats.is_empty() && self.is_list(*id) => {
                let len = self.length(*id);
                self.fact(Fact::equal(&len, &Poly::constant(0), false))
            }
            (PatKind::List(pats, Some(_)), V::Thing(id)) if self.is_list(*id) && pats.iter().all(Self::takes_all) => {
                let len = self.length(*id);
                self.fact(Fact::at_least(&Poly::constant(pats.len() as i128), &len, 1))
            }
            (PatKind::Text(t), V::Thing(id)) if self.is_text(*id) => {
                let t = self.written_text(t);
                let b = self.equal(v, &t);
                self.not(&b)
            }
            (PatKind::Ctor(name, pats), v) => {
                let (parts, b) = match self.ctor(*name, pat.span) {
                    Some((known, i)) if known.variants[i].1.len() == pats.len() => {
                        let b = self.is_case(v, &known, i, path);
                        (self.held(v, &known, i).0, b)
                    }
                    Some(_) => return None,
                    None if matches!(v, V::Thing(id) if self.kind_of(*id) != Kind::Unknown) => {
                        self.choice_pattern(&name.name(), pats, v)?
                    }
                    None => return None,
                };
                let mut any = vec![self.not(&b)];
                for (p, v) in pats.iter().zip(&parts) {
                    any.push(self.not_taken(p, v, path)?);
                }
                self.or(any)
            }
            _ => return None,
        })
    }

    /// Those of these paths where the values are not taken by the patterns,
    /// followed by their condition.
    pub(super) fn others(&mut self, pats: &[Pattern], guard: Option<&Expr>, vs: &[V], paths: Vec<Path>) -> Vec<Path> {
        let mut out = Vec::new();
        for path in &paths {
            let mut path = Path { certain: false, ..path.clone() };
            let mut any = Vec::new();
            for (p, v) in pats.iter().zip(vs) {
                any.push(self.not_taken(p, v, &mut path));
            }
            let Some(any) = any.into_iter().collect::<Option<Vec<B>>>() else {
                out.push(path);
                continue;
            };
            let b = self.or(any);
            if let Some(g) = guard {
                let around = path.names.clone();
                for p in self.bind_all(pats, vs, path.clone(), false) {
                    out.extend(self.decided(g, p, false).into_iter().map(|p| Path { names: around.clone(), ..p }));
                }
            }
            self.assume(&mut path, &b);
            if !path.dead {
                out.extend(self.alive(path));
            }
        }
        // (Too many: what these patterns say is not kept.)
        if out.len() > MOST.max(paths.len()) {
            return paths;
        }
        out
    }

    // ----- weights -------------------------------------------------------

    /// How much a value weighs.
    pub(super) fn weight(&mut self, v: &V, path: &mut Path) -> Option<Poly> {
        self.weight_in(v, path, 0)
    }

    fn weight_in(&mut self, v: &V, path: &mut Path, depth: usize) -> Option<Poly> {
        let id = match v {
            V::Made(_, _, parts) => return self.weight_of(parts, 1, path, depth),
            V::Thing(id) => *id,
            _ => return Some(Poly::constant(0)),
        };
        // (One written there: its parts are known.)
        if depth < 3 {
            if let Some(all) = self.lists.get(&id).filter(|all| all.len() <= MOST).cloned() {
                return self.weight_of(&all, 1 + all.len(), path, depth);
            }
            if let Some(c) = self.choices.get(&id).filter(|c| matches!(c.yes, B::Is(true))).cloned() {
                return self.weight_of(&[c.value], 1, path, depth);
            }
        }
        let w = match self.weights.get(&id) {
            Some(w) => *w,
            None => {
                let w = self.fresh();
                self.weights.insert(id, w);
                w
            }
        };
        let w = Poly::atom(w);
        let b = self.fact(Fact::at_least(&w, &Poly::constant(0), 0));
        if !matches!(&b, B::Fact(f) if path.facts.contains(f)) {
            self.assume(path, &b);
        }
        Some(w)
    }

    /// The parts, and `more`.
    fn weight_of(&mut self, parts: &[V], more: usize, path: &mut Path, depth: usize) -> Option<Poly> {
        let mut sum = Poly::constant(more as i128);
        for p in parts {
            sum = sum.plus(1, &self.weight_in(p, path, depth + 1)?)?;
        }
        Some(sum)
    }

    /// These are different parts of `whole`.
    pub(super) fn weighs_more(&mut self, whole: &V, parts: &[V], path: &mut Path) {
        if parts.is_empty() || !matches!(whole, V::Thing(_)) || !self.comes_back() {
            return;
        }
        let mut sum = Some(Poly::constant(1));
        for p in parts {
            // (A number weighs nothing.)
            let w = self.weight(p, path);
            sum = sum.and_then(|s| s.plus(1, &w?));
        }
        if let (Some(w), Some(sum)) = (self.weight(whole, path), sum) {
            let b = self.fact(Fact::at_least(&w, &sum, 0));
            self.assume(path, &b);
        }
    }
}
