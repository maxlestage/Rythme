//! What is known of records and dictionaries, and of the kind of a value that
//! a loop changes.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use crate::ast::{BinOp, Change, Pattern, RecordItem, Step, TypeKind};
use crate::source::Span;

use super::options::Kind;
use super::{Fact, Known, Names, Origin, Out, Path, Paths, Poly, Reasoner, What, Why, B, V};
use crate::ast::FnDef;

/// The fields known of a record. The others are those of `rest`; `None`: there
/// are no others.
#[derive(Clone, Debug)]
pub(super) struct Fields {
    known: BTreeMap<Rc<str>, V>,
    rest: Option<u32>,
}

/// Where the keys and the values of a dictionary come from.
#[derive(Clone)]
pub(super) enum Dict {
    /// The kind of its values; its keys are not known.
    Of(Shape),
    Empty,
    /// Those of this one, with this value for this key.
    Put(u32, V, V),
    /// Those of this one, but this key.
    Without(u32, V),
    /// The keys of this one, with other values.
    SameKeys(u32),
}

/// The kind of a value: what stays the same at each turn of a loop.
#[derive(Clone, Debug)]
pub(super) enum Shape {
    /// Of no value: the elements of an empty list.
    None,
    Any,
    Int,
    /// A decimal number; `true`: or a whole one.
    Number(bool),
    Bool,
    List(Box<Shape>),
    Dict(Box<Shape>),
    /// Its fields; `true`: it has no others.
    Record(BTreeMap<Rc<str>, Shape>, bool),
    Made(Rc<Known>, usize, Vec<Shape>),
    /// One of the cases of this type.
    Of(Rc<Known>),
    /// A text, and its length when it is always the same.
    Text(Option<i128>),
    /// An Option or a Result: is there a value, and the kinds of what it may
    /// hold.
    Choice(Kind, Option<bool>, Box<[Shape; 2]>),
}

impl Shape {
    /// The kind that values of both have.
    pub(super) fn with(&self, other: &Shape) -> Shape {
        match (self, other) {
            (Shape::None, s) | (s, Shape::None) => s.clone(),
            (Shape::Int, Shape::Int) => Shape::Int,
            (Shape::Int, Shape::Number(_)) | (Shape::Number(_), Shape::Int) => Shape::Number(true),
            (Shape::Number(a), Shape::Number(b)) => Shape::Number(*a || *b),
            (Shape::Bool, Shape::Bool) => Shape::Bool,
            (Shape::Text(a), Shape::Text(b)) => Shape::Text(a.filter(|_| a == b)),
            (Shape::Choice(k, a, x), Shape::Choice(l, b, y)) if k == l => {
                Shape::Choice(*k, a.filter(|_| a == b), Box::new([x[0].with(&y[0]), x[1].with(&y[1])]))
            }
            (Shape::List(a), Shape::List(b)) => Shape::List(Box::new(a.with(b))),
            (Shape::Dict(a), Shape::Dict(b)) => Shape::Dict(Box::new(a.with(b))),
            (Shape::Record(a, no_others), Shape::Record(b, none_too)) => {
                let both: BTreeMap<Rc<str>, Shape> = a.iter().filter_map(|(k, s)| Some((k.clone(), s.with(b.get(k)?)))).collect();
                let same = both.len() == a.len() && both.len() == b.len();
                Shape::Record(both, *no_others && *none_too && same)
            }
            (Shape::Made(a, i, xs), Shape::Made(b, j, ys)) if Rc::ptr_eq(a, b) && i == j => {
                Shape::Made(a.clone(), *i, xs.iter().zip(ys).map(|(x, y)| x.with(y)).collect())
            }
            (Shape::Made(a, ..) | Shape::Of(a), Shape::Made(b, ..) | Shape::Of(b)) if Rc::ptr_eq(a, b) => Shape::Of(a.clone()),
            _ => Shape::Any,
        }
    }

    pub(super) fn same(&self, other: &Shape) -> bool {
        match (self, other) {
            (Shape::None, Shape::None) | (Shape::Any, Shape::Any) | (Shape::Int, Shape::Int) | (Shape::Bool, Shape::Bool) => true,
            (Shape::Number(a), Shape::Number(b)) => a == b,
            (Shape::Text(a), Shape::Text(b)) => a == b,
            (Shape::Of(a), Shape::Of(b)) => Rc::ptr_eq(a, b),
            (Shape::Choice(k, a, x), Shape::Choice(l, b, y)) => k == l && a == b && x[0].same(&y[0]) && x[1].same(&y[1]),
            (Shape::List(a), Shape::List(b)) | (Shape::Dict(a), Shape::Dict(b)) => a.same(b),
            (Shape::Record(a, x), Shape::Record(b, y)) => {
                x == y && a.len() == b.len() && a.iter().zip(b).all(|((k, s), (l, t))| k == l && s.same(t))
            }
            (Shape::Made(a, i, xs), Shape::Made(b, j, ys)) => Rc::ptr_eq(a, b) && i == j && xs.iter().zip(ys).all(|(x, y)| x.same(y)),
            _ => false,
        }
    }
}

/// What is known of the values that have several parts, by their number.
#[derive(Default)]
pub(super) struct Parts {
    records: HashMap<u32, Fields>,
    dicts: HashMap<u32, Dict>,
    /// The texts written in the code, and the symbols (`true`).
    texts: HashMap<u32, (Rc<str>, bool)>,
}

/// More fields than this, or more keys written one after the other: not followed.
const MOST: usize = 40;

impl Reasoner<'_> {
    /// The text written in the code with this number.
    pub(super) fn literal(&self, id: u32) -> Option<Rc<str>> {
        self.parts.texts.get(&id).filter(|(_, symbol)| !symbol).map(|(t, _)| t.clone())
    }

    /// Is it a text of the code, or a symbol?
    pub(super) fn is_word(&self, id: u32) -> bool {
        self.parts.texts.contains_key(&id)
    }

    pub(super) fn text_value(&mut self, id: u32, text: &str, symbol: bool) {
        self.parts.texts.insert(id, (text.into(), symbol));
    }

    fn text_of(&self, v: &V) -> Option<Rc<str>> {
        let V::Thing(id) = v else { return None };
        self.literal(*id)
    }

    /// Is it a dictionary for sure?
    pub(super) fn is_dict(&self, id: u32) -> bool {
        self.parts.dicts.contains_key(&id) || self.dict_type(id).is_some()
    }

    fn dict_type(&self, id: u32) -> Option<(Rc<super::TypeExpr>, Rc<super::TypeExpr>)> {
        let t = self.types.get(&id)?;
        match &t.kind {
            TypeKind::Named(n, args) if &*n.name() == "Dict" && args.len() == 2 && self.type_named(*n, t.span).is_none() => {
                Some((Rc::new(args[0].clone()), Rc::new(args[1].clone())))
            }
            _ => None,
        }
    }

    pub(super) fn is_record(&self, id: u32) -> bool {
        self.parts.records.contains_key(&id)
    }

    /// `x.name` is a call of the function `name` for sure, not a field.
    pub(super) fn has_no_field(&self, id: u32, name: &str) -> bool {
        match self.parts.records.get(&id) {
            Some(r) => r.rest.is_none() && !r.known.contains_key(name),
            None => {
                let own =
                    self.own_type(id).is_some_and(|(known, _)| !known.variants.iter().any(|v| v.1.iter().any(|f| *f.name() == *name)));
                own || self.is_counted(id) || self.is_dict(id) || self.kind_of(id) != Kind::Unknown
            }
        }
    }

    // ----- records -----------------------------------------------------

    /// The fields of a record that are whole numbers.
    pub(super) fn number_fields(&self, id: u32) -> Vec<Rc<str>> {
        let fields = self.parts.records.get(&id).into_iter().flat_map(|r| &r.known);
        fields.filter(|(_, v)| matches!(v, V::Int(_))).map(|(k, _)| k.clone()).collect()
    }

    pub(super) fn record(&mut self, known: BTreeMap<Rc<str>, V>, rest: Option<u32>) -> V {
        let id = self.fresh();
        if rest.is_none() {
            self.lengths.insert(id, Poly::constant(known.len() as i128));
        }
        self.parts.records.insert(id, Fields { known, rest });
        V::Thing(id)
    }

    /// `{..r a: 1}`: the last one gives the value.
    pub(super) fn record_of(&mut self, items: &[RecordItem], vs: Vec<V>) -> V {
        let (mut known, mut rest) = (BTreeMap::new(), None);
        if items.len() > MOST {
            return self.thing();
        }
        for (it, v) in items.iter().zip(vs) {
            match (it, v) {
                (RecordItem::Field(name, _, _), v) => drop(known.insert(name.clone(), v)),
                (RecordItem::Spread(_), V::Thing(id)) => {
                    let more = self.parts.records.get(&id).cloned().unwrap_or(Fields { known: BTreeMap::new(), rest: Some(id) });
                    if more.rest.is_some() {
                        // Its other fields may take the place of those before.
                        rest = if known.is_empty() && rest.is_none() { more.rest } else { Some(self.fresh()) };
                        known.clear();
                    }
                    known.extend(more.known);
                }
                // (Not a record: the program stops there.)
                _ => return self.thing(),
            }
        }
        self.record(known, rest)
    }

    /// `x.name`. `function`: a function has this name too, which `x.name`
    /// calls when `x` has no such field.
    pub(super) fn field(&mut self, id: u32, name: &str, function: bool) -> V {
        let mut id = id;
        while let Some(r) = self.parts.records.get(&id) {
            match (r.known.get(name), r.rest) {
                (Some(v), _) => return v.clone(),
                (None, Some(rest)) if !function => id = rest,
                // (No such field: the program stops there.)
                _ => return self.thing(),
            }
        }
        self.about(&format!("field {name}"), &[&V::Thing(id)], Self::thing)
    }

    fn with_field(&mut self, id: u32, name: Rc<str>, v: V) -> V {
        let mut r = self.parts.records.get(&id).cloned().unwrap_or(Fields { known: BTreeMap::new(), rest: Some(id) });
        if r.known.len() > MOST {
            return self.thing();
        }
        r.known.insert(name, v);
        self.record(r.known, r.rest)
    }

    /// `{name age: 3}` as a pattern; `None`: this value never has this shape.
    pub(super) fn field_patterns<'a>(&mut self, id: u32, fields: &'a [(Rc<str>, Pattern)]) -> Option<Vec<(&'a Pattern, V)>> {
        let mut out = Vec::new();
        for (name, p) in fields {
            if self.is_record(id) && self.has_no_field(id, name) {
                return None;
            }
            out.push((p, self.field(id, name, false)));
        }
        Some(out)
    }

    /// `a == b`, for two records or two values in them.
    pub(super) fn equal_records(&mut self, a: u32, b: u32) -> Option<B> {
        let (x, y) = (self.parts.records.get(&a)?.clone(), self.parts.records.get(&b)?.clone());
        if x.rest.is_some() || y.rest.is_some() {
            return None;
        }
        if !x.known.keys().eq(y.known.keys()) {
            return Some(B::Is(false));
        }
        let mut left = Vec::new();
        for (v, w) in x.known.values().zip(y.known.values()) {
            match self.equal(v, w) {
                B::Is(true) => {}
                B::Is(false) => return Some(B::Is(false)),
                b => left.push(b),
            }
        }
        match left.len() {
            0 => Some(B::Is(true)),
            1 => left.pop(),
            _ => None,
        }
    }

    pub(super) fn equal(&mut self, a: &V, b: &V) -> B {
        if let Some(b) = self.equal_cases(a, b) {
            return b;
        }
        if let Some(b) = self.equal_numbers(a, b) {
            return b;
        }
        match (a, b) {
            (V::Int(x), V::Int(y)) => self.fact(Fact::equal(x, y, true)),
            (V::Bool(B::Is(x)), V::Bool(B::Is(y))) => B::Is(x == y),
            (V::Bool(x), V::Bool(B::Is(y))) => {
                if *y {
                    x.clone()
                } else {
                    self.not(x)
                }
            }
            (V::Bool(x), V::Bool(y)) => {
                let (no_x, no_y) = (self.not(x), self.not(y));
                let both = vec![self.and(vec![x.clone(), y.clone()]), self.and(vec![no_x, no_y])];
                self.or(both)
            }
            (V::Thing(x), V::Thing(y)) => {
                if let (Some(x), Some(y)) = (self.parts.texts.get(x), self.parts.texts.get(y)) {
                    return B::Is(x == y);
                }
                let known = self.equal_records(*x, *y).or_else(|| self.equal_choices(*x, *y));
                match known.or_else(|| self.equal_texts(a, b)) {
                    Some(b) => b,
                    None => self.sure("equal", &[a, b]),
                }
            }
            _ => self.sure("equal", &[a, b]),
        }
    }

    // ----- dictionaries --------------------------------------------------

    pub(super) fn dict(&mut self, d: Dict) -> V {
        let id = self.fresh();
        if let Dict::Empty = d {
            self.lengths.insert(id, Poly::constant(0));
        }
        self.parts.dicts.insert(id, d);
        V::Thing(id)
    }

    /// `d[key] = v`.
    fn put(&mut self, id: u32, key: V, v: V, path: &mut Path) -> V {
        let old = self.known_length(id, path);
        let had = self.has(id, &key, path, 0);
        let more = old.plus(1, &Poly::constant(1));
        let len = if self.proved(path, &had) {
            Some(old)
        } else if matches!(had, B::Is(false)) {
            more
        } else {
            let len = Poly::atom(self.fresh());
            let most = more.and_then(|m| Fact::at_least(&m, &len, 0));
            for f in [Fact::at_least(&len, &old, 0), most, Fact::at_least(&len, &Poly::constant(1), 0)] {
                let b = self.fact(f);
                self.assume(path, &b);
            }
            Some(len)
        };
        let new = self.dict(Dict::Put(id, key, v));
        if let (V::Thing(id), Some(len)) = (&new, len) {
            self.lengths.insert(*id, len);
        }
        new
    }

    /// Are these two keys the same one? `None`: not known.
    fn same_key(&mut self, a: &V, b: &V, path: &Path) -> Option<bool> {
        if let (V::Thing(x), V::Thing(y)) = (a, b) {
            if x == y {
                // (`nan` is no key.)
                return Some(true);
            }
        }
        let word = |r: &Self, v: &V| matches!(v, V::Thing(id) if r.is_word(*id) || r.is_text(*id));
        if matches!(a, V::Int(_)) && word(self, b) || matches!(b, V::Int(_)) && word(self, a) {
            return Some(false);
        }
        let equal = self.equal(a, b);
        if self.proved(path, &equal) {
            return Some(true);
        }
        let not = self.not(&equal);
        self.proved(path, &not).then_some(false)
    }

    /// Does this dictionary have this key, or this record this field?
    pub(super) fn has(&mut self, id: u32, key: &V, path: &Path, depth: usize) -> B {
        if let Some(r) = self.parts.records.get(&id).cloned() {
            return match (self.text_of(key), r.rest) {
                (Some(name), _) if r.known.contains_key(&name) => B::Is(true),
                (Some(_), None) => B::Is(false),
                (Some(_), Some(rest)) if depth <= MOST => self.has(rest, key, path, depth + 1),
                _ => self.sure("has", &[&V::Thing(id), key]),
            };
        }
        if depth > MOST {
            return B::Sure(self.fresh(), true);
        }
        match self.parts.dicts.get(&id).cloned() {
            Some(Dict::Empty) => B::Is(false),
            Some(Dict::SameKeys(of)) => self.has(of, key, path, depth + 1),
            Some(Dict::Put(of, k, _)) => match self.same_key(&k, key, path) {
                Some(true) => B::Is(true),
                Some(false) => self.has(of, key, path, depth + 1),
                None => {
                    let equal = self.equal(&k, key);
                    match self.has(of, key, path, depth + 1) {
                        B::Is(true) => B::Is(true),
                        B::Is(false) => equal,
                        B::Any(mut all) => {
                            all.push(equal);
                            B::Any(all)
                        }
                        b => B::Any(vec![b, equal]),
                    }
                }
            },
            Some(Dict::Without(of, k)) => match self.same_key(&k, key, path) {
                Some(true) => B::Is(false),
                Some(false) => self.has(of, key, path, depth + 1),
                None => self.sure("has", &[&V::Thing(id), key]),
            },
            Some(Dict::Of(_)) | None => self.sure("has", &[&V::Thing(id), key]),
        }
    }

    /// The value of this key, which is there.
    pub(super) fn value_at(&mut self, id: u32, key: &V, path: &mut Path, depth: usize) -> V {
        if depth > MOST {
            return self.thing();
        }
        match self.parts.dicts.get(&id).cloned() {
            Some(Dict::Put(of, k, v)) => match self.same_key(&k, key, path) {
                Some(true) => v,
                Some(false) => self.value_at(of, key, path, depth + 1),
                None => {
                    let old = self.value_at(of, key, path, depth + 1);
                    let shape = self.shape(&old, path, 0).with(&self.shape(&v, path, 0));
                    self.of_shape(&shape, path)
                }
            },
            Some(Dict::Without(of, _)) => self.value_at(of, key, path, depth + 1),
            // (None has the key.)
            Some(Dict::Empty) => self.of_shape(&Shape::None, path),
            Some(Dict::SameKeys(_)) => self.about("value", &[&V::Thing(id), key], Self::thing),
            Some(Dict::Of(shape)) => self.once("value", id, key, path, |r, path| r.of_shape(&shape, path)),
            None => {
                let ty = self.dict_type(id).map(|(_, v)| v);
                self.once("value", id, key, path, |r, path| r.of_type(ty.as_ref(), "a value", path))
            }
        }
    }

    /// The same value each time for the same key.
    fn once(&mut self, what: &str, id: u32, key: &V, path: &mut Path, make: impl FnOnce(&mut Self, &mut Path) -> V) -> V {
        let new = make(self, path);
        self.about(what, &[&V::Thing(id), key], |_| new)
    }

    /// A key of this dictionary, any of them.
    pub(super) fn any_key(&mut self, id: u32, path: &mut Path) -> V {
        let ty = self.dict_type(id).map(|(k, _)| k);
        let key = self.of_type(ty.as_ref(), "a key", path);
        let has = self.has(id, &key, path, 0);
        self.assume(path, &has);
        key
    }

    /// The built-in functions that speak of a dictionary or of a record.
    pub(super) fn parts_builtin(&mut self, name: &str, vs: &[V], path: &mut Path) -> Option<V> {
        if let ("dict", []) = (name, vs) {
            return Some(self.dict(Dict::Empty));
        }
        let V::Thing(id) = vs.first()? else { return None };
        let id = *id;
        let (dict, record) = (self.is_dict(id), self.is_record(id));
        if name == "dict" {
            if let Some(pairs) = self.lists.get(&id).cloned().filter(|all| all.len() <= MOST) {
                let mut d = self.dict(Dict::Empty);
                for pair in pairs {
                    let (V::Thing(d_id), V::Thing(pair)) = (&d, &pair) else { return None };
                    let Some([k, v]) = self.lists.get(pair).map(|p| &p[..]) else {
                        return Some(self.dict(Dict::Of(Shape::Any)));
                    };
                    let (k, v) = (k.clone(), v.clone());
                    d = self.put(*d_id, k, v, path);
                }
                return Some(d);
            }
            return Some(self.dict(Dict::Of(Shape::Any)));
        }
        if name == "tally" && self.is_list(id) {
            return Some(self.dict(Dict::Of(Shape::Int)));
        }
        if name == "group_by" && self.is_list(id) {
            let shape = self.elements_shape(id, path, 0);
            return Some(self.dict(Dict::Of(Shape::List(Box::new(shape)))));
        }
        if !dict && !record {
            return None;
        }
        Some(match (name, &vs[1..]) {
            ("contains", [k]) => V::Bool(self.has(id, k, path, 0)),
            ("get", [k]) => {
                let has = self.has(id, k, path, 0);
                let (v, more) = if dict {
                    self.aside(path, |r, p| r.value_at(id, k, p, 0))
                } else {
                    let name = self.text_of(k)?;
                    (self.field(id, &name, false), Vec::new())
                };
                let yes = self.with_more(has, more, path);
                self.some(yes, v)
            }
            ("put", [k, v]) if dict => self.put(id, k.clone(), v.clone(), path),
            ("put", [k, v]) => {
                let name = self.text_of(k)?;
                self.with_field(id, name, v.clone())
            }
            ("remove", [k]) if dict => {
                let len = self.known_length(id, path);
                let new = self.dict(Dict::Without(id, k.clone()));
                if let V::Thing(new) = new {
                    let left = self.known_length(new, path);
                    let less = self.fact(Fact::at_least(&len, &left, 0));
                    self.assume(path, &less);
                }
                new
            }
            ("remove", [k]) => {
                let (name, mut r) = (self.text_of(k)?, self.parts.records.get(&id)?.clone());
                if r.rest.is_some() {
                    return None;
                }
                r.known.remove(&name);
                self.record(r.known, None)
            }
            ("keys", []) if dict => {
                let len = self.known_length(id, path);
                self.list(Origin::Keys(id), len)
            }
            ("values", []) if dict => {
                let len = self.known_length(id, path);
                self.list(Origin::Values(id), len)
            }
            ("keys" | "values" | "entries", []) => {
                let len = self.known_length(id, path);
                self.list(Origin::Unknown, len)
            }
            ("map_values", [_]) if dict => {
                let len = self.known_length(id, path);
                let new = self.dict(Dict::SameKeys(id));
                if let V::Thing(new) = new {
                    self.lengths.insert(new, len);
                }
                new
            }
            ("update", [k, default, V::Func(f, around)]) if dict => {
                let old = self.value_at(id, k, path, 0);
                let mut shape = self.shape(default, path, 0);
                for v in [old, default.clone()] {
                    let given = self.shape_given(f, around, v, path);
                    shape = shape.with(&given);
                }
                let v = self.of_shape(&shape, path);
                self.put(id, k.clone(), v, path)
            }
            _ => return None,
        })
    }

    /// The kind of what a function gives for this value.
    fn shape_given(&mut self, f: &Rc<FnDef>, around: &Names, v: V, path: &Path) -> Shape {
        let Some(all) = self.apply(f, around, v, path) else { return Shape::Any };
        let mut shape = Shape::None;
        for (p, v) in all {
            shape = shape.with(&self.shape(&v, &p, 0));
        }
        shape
    }

    // ----- a part that changes -------------------------------------------

    /// `x.a[i] += v`: what `x` becomes. `given`: the values between brackets,
    /// then `v`.
    pub(super) fn change(&mut self, c: &Change, vs: &[V], path: Path) -> Paths {
        let Some((base, rest)) = vs.split_first() else { return Vec::new() };
        let Some((new, given)) = rest.split_last() else { return Vec::new() };
        self.changed_part(c, base, &c.path, given, new, path)
    }

    fn changed_part(&mut self, c: &Change, base: &V, steps: &[Step], given: &[V], new: &V, path: Path) -> Paths {
        let Some((step, steps)) = steps.split_first() else {
            return match c.op {
                Some((op, at)) => self.operation(op, at, base, new, path),
                None => vec![(path, Out::Value(new.clone()))],
            };
        };
        let last = steps.is_empty() && c.op.is_none();
        let V::Thing(id) = base else { return self.not_followed(c, step, steps, new, path) };
        let id = *id;
        let mut out = Vec::new();
        match step {
            Step::Field(name, _) => {
                let old = if last { V::Unit } else { self.field(id, name, false) };
                for (p, v) in self.changed_part(c, &old, steps, given, new, path) {
                    let Out::Value(v) = v else { continue };
                    let v = self.with_field(id, name.clone(), v);
                    out.push((p, Out::Value(v)));
                }
            }
            Step::Index(_, at) => {
                let Some((key, given)) = given.split_first() else { return Vec::new() };
                let (dict, record) = (self.is_dict(id), self.is_record(id));
                if !dict && !record && !self.is_list(id) {
                    return self.not_followed(c, step, steps, new, path);
                }
                let olds = if last && (dict || record) {
                    // A new key is added.
                    self.judge((*at, What::Index, *at), &B::Is(true), &path, &[]);
                    vec![(path, Out::Value(V::Unit))]
                } else {
                    self.index(*at, base, key, path)
                };
                for (p, old) in olds {
                    let Out::Value(old) = old else { continue };
                    for (mut p, v) in self.changed_part(c, &old, steps, given, new, p) {
                        let Out::Value(v) = v else { continue };
                        let v = if dict {
                            self.put(id, key.clone(), v, &mut p)
                        } else if record {
                            match self.text_of(key) {
                                Some(name) => self.with_field(id, name, v),
                                None => self.thing(),
                            }
                        } else {
                            let len = self.known_length(id, &mut p);
                            self.list(Origin::Both(vec![id], vec![v]), len)
                        };
                        out.push((p, Out::Value(v)));
                    }
                }
            }
        }
        out
    }

    /// Nothing is known of what changes: its places are not proved.
    fn not_followed(&mut self, c: &Change, step: &Step, steps: &[Step], new: &V, mut path: Path) -> Paths {
        for s in std::iter::once(step).chain(steps) {
            if let Step::Index(_, at) = s {
                self.unproved((*at, What::Index, *at), Why::Unknown);
            }
        }
        if let Some((BinOp::Div | BinOp::IntDiv | BinOp::Mod, at)) = c.op {
            self.divides(at, new, &mut path);
        }
        vec![(path, Out::Value(self.thing()))]
    }

    /// `d[key]`, for a dictionary or a record.
    pub(super) fn key_index(&mut self, at: Span, id: u32, key: &V, mut path: Path) -> Paths {
        let has = self.has(id, key, &path, 0);
        self.judge((at, What::Index, at), &has, &path, &[]);
        self.after(&mut path, &has);
        let v = if self.is_dict(id) {
            self.value_at(id, key, &mut path, 0)
        } else {
            match self.text_of(key) {
                Some(name) => self.field(id, &name, false),
                None => self.thing(),
            }
        };
        vec![(path, Out::Value(v))]
    }

    // ----- kinds ---------------------------------------------------------

    pub(super) fn shape(&mut self, v: &V, path: &Path, depth: u32) -> Shape {
        if depth > 3 {
            return Shape::Any;
        }
        match v {
            V::Int(_) => Shape::Int,
            V::Float(_) | V::Number(_) => self.number_shape(v),
            V::Bool(_) => Shape::Bool,
            V::Made(known, i, parts) => {
                let parts = parts.iter().map(|v| self.shape(v, path, depth + 1)).collect();
                Shape::Made(known.clone(), *i, parts)
            }
            V::Thing(id) if self.own_type(*id).is_some() => self.own_type(*id).map_or(Shape::Any, |(known, _)| Shape::Of(known)),
            V::Thing(id) if self.is_record(*id) => {
                let Some(r) = self.parts.records.get(id).cloned() else { return Shape::Any };
                let known = r.known.iter().map(|(k, v)| (k.clone(), self.shape(v, path, depth + 1))).collect();
                Shape::Record(known, r.rest.is_none())
            }
            V::Thing(id) if self.kind_of(*id) != Kind::Unknown => {
                let Some(c) = self.choice_of(v) else { return Shape::Any };
                self.choice_shape(&c, path, depth + 1)
            }
            V::Thing(id) if self.is_text(*id) => Shape::Text(self.length(*id).value()),
            V::Thing(id) if self.is_list(*id) => Shape::List(Box::new(self.elements_shape(*id, path, depth + 1))),
            V::Thing(id) if self.is_dict(*id) => Shape::Dict(Box::new(self.values_shape(*id, path, depth + 1))),
            _ => Shape::Any,
        }
    }

    /// The kind of all the elements of a list.
    pub(super) fn elements_shape(&mut self, id: u32, path: &Path, depth: u32) -> Shape {
        if depth > 6 {
            return Shape::Any;
        }
        let (lists, values) = match (self.lists.get(&id), self.origins.get(&id)) {
            (Some(all), _) => (Vec::new(), all.clone()),
            (_, Some(Origin::Both(lists, all))) => (lists.clone(), all.clone()),
            (_, Some(Origin::Of(of) | Origin::Kept(of, ..))) => (vec![*of], Vec::new()),
            (_, Some(Origin::Shaped(s))) => return s.clone(),
            _ => {
                let mut shape = Shape::None;
                for (p, v) in self.elements(id, path, 0) {
                    shape = shape.with(&self.shape(&v, &p, depth));
                }
                return shape;
            }
        };
        let mut shape = Shape::None;
        for of in lists {
            shape = shape.with(&self.elements_shape(of, path, depth + 1));
        }
        for v in values {
            shape = shape.with(&self.shape(&v, path, depth));
        }
        shape
    }

    /// The kind of all the values of a dictionary.
    fn values_shape(&mut self, id: u32, path: &Path, depth: u32) -> Shape {
        let (mut id, mut shape) = (id, Shape::None);
        for _ in 0..MOST {
            match self.parts.dicts.get(&id).cloned() {
                Some(Dict::Empty) => return shape,
                Some(Dict::Of(s)) => return shape.with(&s),
                Some(Dict::SameKeys(_)) => return Shape::Any,
                Some(Dict::Without(of, _)) => id = of,
                Some(Dict::Put(of, _, v)) => {
                    shape = shape.with(&self.shape(&v, path, depth));
                    id = of;
                }
                None => {
                    let (key, mut path) = (self.thing(), path.clone());
                    let v = self.value_at(id, &key, &mut path, 0);
                    return shape.with(&self.shape(&v, &path, depth));
                }
            }
        }
        Shape::Any
    }

    /// Any value of this kind.
    pub(super) fn of_shape(&mut self, shape: &Shape, path: &mut Path) -> V {
        match shape {
            // (There is no such value: all that is said of it is true.)
            Shape::None | Shape::Int => self.int(),
            Shape::Any => self.thing(),
            Shape::Number(whole) => self.number(*whole),
            Shape::Of(known) => self.of_known(known),
            Shape::Bool => V::Bool(B::Sure(self.fresh(), true)),
            Shape::List(of) => {
                let id = self.fresh();
                self.origins.insert(id, Origin::Shaped((**of).clone()));
                V::Thing(id)
            }
            Shape::Dict(of) => self.dict(Dict::Of((**of).clone())),
            Shape::Text(len) => {
                let len = len.map_or_else(|| Poly::atom(self.fresh()), Poly::constant);
                self.new_text(len)
            }
            Shape::Choice(kind, yes, parts) => self.choice_of_shape(*kind, *yes, parts, path),
            Shape::Record(fields, no_others) => {
                let known = fields.iter().map(|(k, s)| (k.clone(), self.of_shape(s, path))).collect();
                let rest = if *no_others { None } else { Some(self.fresh()) };
                self.record(known, rest)
            }
            Shape::Made(known, i, parts) => {
                let parts: Vec<V> = parts.iter().map(|s| self.of_shape(s, path)).collect();
                let (ctor, fields, _) = &known.variants[*i];
                self.assume_rule(known, *ctor, fields, &parts, path);
                V::Made(known.clone(), *i, parts)
            }
        }
    }
}
