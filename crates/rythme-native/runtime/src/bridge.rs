//! Values from the machine code to `rythme` and back. A value that several
//! others hold is made once, and comes back as the one it was: what is shared
//! stays shared. The values received must live as long as the [`Bridge`].

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

use rythme::dict::Map;
use rythme::value::{List, Record, Value, Variant};

use crate::list::Numbers;
use crate::map::{Own, Tree, UNIT};
use crate::{abi, calls, list, map, raw, state, value, Raw};

#[derive(Default)]
pub struct Bridge<'a> {
    /// The one of the call in progress around this one: what it knows still lives.
    under: Option<&'a Bridge<'a>>,
    /// Is there a function among the values made for `rythme`?
    pub functions: bool,
    /// From the two words of a value.
    there: HashMap<(i64, i64), Value, Quick>,
    back: RefCell<Places>,
}

/// From the place of a value of `rythme` in memory, and its length.
#[derive(Default)]
struct Places {
    known: HashMap<Place, Raw, Quick>,
    /// Those that nobody asked for yet: many calls give nothing back.
    new: Vec<(Place, Raw)>,
}

type Place = (usize, usize);

impl Places {
    fn get(&mut self, at: Place) -> Option<Raw> {
        self.known.extend(self.new.drain(..));
        self.known.get(&at).copied()
    }
}

type Quick = BuildHasherDefault<Mix>;

/// Mixes two words, which are addresses of the program: nobody chooses them.
#[derive(Default)]
struct Mix(u64);

impl Hasher for Mix {
    fn write(&mut self, _: &[u8]) {
        unreachable!("only words");
    }

    fn write_i64(&mut self, n: i64) {
        self.write_u64(n as u64);
    }

    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(23) ^ n).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }

    fn finish(&self) -> u64 {
        self.0 ^ self.0 >> 32
    }
}

/// The values that are made at once: a function, a compact list, a list of
/// Floats.
fn whole(r: Raw) -> Option<Value> {
    if r.kind & 0xFF == abi::FUNCTION {
        return Some(calls::value(r));
    }
    match list::numbers(r) {
        Some(Numbers::Floats(xs)) if !xs.is_empty() => return Some(Value::List(List::floats(xs.to_vec()))),
        Some(_) => return Some(Value::list(list::all(r).map(|x| value(x.kind, x.bits)).collect())),
        None => {}
    }
    Some(Value::List(List::floats(floats(r)?)))
}

/// The numbers of a list of Floats only: `rythme` keeps them without the
/// kind of each one.
fn floats(r: Raw) -> Option<Vec<f64>> {
    let xs = if list::is_list(r) { list::elements(r) } else { &[] };
    let all = !xs.is_empty() && xs.iter().all(|x| x.kind == abi::FLOAT);
    all.then(|| xs.iter().map(|x| f64::from_bits(x.bits as u64)).collect())
}

/// Where a value made of others is in memory; two of them are never at the
/// same place while both live.
fn place(v: &Value) -> Option<Place> {
    Some(match v {
        Value::List(l) => match l.as_floats() {
            Some(xs) => (xs.as_ptr() as usize, l.len()),
            None => (l.as_slice().as_ptr() as usize, l.len()),
        },
        Value::Record(r) => (Rc::as_ptr(r) as usize, usize::MAX),
        Value::Variant(x) => (Rc::as_ptr(x) as usize, usize::MAX),
        _ => return None,
    })
}

/// A value being made for `rythme`.
struct There<'a> {
    from: Raw,
    parts: Parts<'a>,
    made: Vec<Value>,
}

enum Parts<'a> {
    Here(&'a [Raw]),
    Given(Vec<Raw>),
}

/// A value being made for the machine code.
struct Back<'a> {
    from: &'a Value,
    parts: Vec<&'a Value>,
    made: Vec<Raw>,
}

impl Bridge<'_> {
    /// For a call made now.
    pub fn now() -> Bridge<'static> {
        Bridge { under: calls::under(), ..Bridge::default() }
    }

    /// (`inside`: it is a part of another one.)
    fn keep(&mut self, r: Raw, v: &Value, inside: bool) {
        if let Some(at) = place(v) {
            self.back.get_mut().new.push((at, r));
        }
        // What only one value holds is not asked for twice.
        if !inside || !list::is_alone(r) {
            self.there.insert((r.kind, r.bits), v.clone());
        }
    }

    /// The same value for `rythme`.
    pub fn value(&mut self, r: Raw) -> Value {
        if !list::is_made(r) {
            return value(r.kind, r.bits);
        }
        // The values being made, the innermost one last.
        let mut open: Vec<There> = Vec::new();
        let mut next = Some(r);
        loop {
            if let Some(r) = next.take() {
                let under = || self.under.and_then(|b| b.there.get(&(r.kind, r.bits)));
                if let Some(v) = self.there.get(&(r.kind, r.bits)).or_else(under) {
                    match open.last_mut() {
                        Some(up) => up.made.push(v.clone()),
                        None => return v.clone(),
                    }
                } else if let Some(v) = whole(r) {
                    self.functions |= matches!(v, Value::Func(_));
                    self.keep(r, &v, !open.is_empty());
                    match open.last_mut() {
                        Some(up) => up.made.push(v),
                        None => return v,
                    }
                } else {
                    let parts = if map::is(r) { Parts::Given(map::parts(r)) } else { Parts::Here(list::elements(r)) };
                    let n = parts.all().len();
                    open.push(There { from: r, parts, made: Vec::with_capacity(n) });
                }
            }
            let now = open.last_mut().expect("a value being made");
            for x in &now.parts.all()[now.made.len()..] {
                if list::is_made(*x) {
                    next = Some(*x);
                    break;
                }
                now.made.push(value(x.kind, x.bits));
            }
            if next.is_some() {
                continue;
            }
            let There { from, made, .. } = open.pop().expect("a value being made");
            let v = there(from, made);
            self.keep(from, &v, !open.is_empty());
            match open.last_mut() {
                Some(up) => up.made.push(v),
                None => return v,
            }
        }
    }

    /// The same value for the machine code, which owns it.
    pub fn raw(&mut self, v: Value) -> Raw {
        let mut open: Vec<Back> = Vec::new();
        let mut made = Vec::new();
        let mut next = Some(&v);
        let whole = 'all: loop {
            if let Some(v) = next.take() {
                let under = |at: Place| self.under.and_then(|b| b.back.borrow_mut().get(at));
                let known = place(v).and_then(|at| self.back.get_mut().get(at).or_else(|| under(at))).map(list::dup);
                let known = known.or_else(|| simple(v)).or_else(|| {
                    let Value::List(l) = v else { return None };
                    let r = list::floats(l.as_floats()?);
                    // (Not when it is the whole value, or empty: see `place`.)
                    if let Some(at) = place(v).filter(|_| !open.is_empty() && !l.is_empty()) {
                        self.back.get_mut().known.insert(at, r);
                        made.push(at);
                    }
                    Some(r)
                });
                match known {
                    Some(r) => match open.last_mut() {
                        Some(up) => up.made.push(r),
                        None => break 'all r,
                    },
                    None => {
                        let parts = parts(v);
                        open.push(Back { from: v, made: Vec::with_capacity(parts.len()), parts });
                    }
                }
            }
            let now = open.last_mut().expect("a value being made");
            for x in &now.parts[now.made.len()..] {
                match simple(x) {
                    Some(r) => now.made.push(r),
                    None => {
                        next = Some(x);
                        break;
                    }
                }
            }
            if next.is_some() {
                continue;
            }
            let Back { from, made: values, .. } = open.pop().expect("a value being made");
            let r = back(from, values);
            let Some(up) = open.last_mut() else { break 'all r };
            // (Kept until the end, when another one may hold it too.)
            if let Some(at) = place(from) {
                self.back.get_mut().known.insert(at, r);
                made.push(at);
            }
            up.made.push(r);
        };
        // (Their places may soon be those of other values.)
        for at in made {
            self.back.get_mut().known.remove(&at);
        }
        whole
    }
}

impl Parts<'_> {
    fn all(&self) -> &[Raw] {
        match self {
            Parts::Here(s) => s,
            Parts::Given(v) => v,
        }
    }
}

/// The keys and the values that follow each other, two by two.
fn pairs<T>(all: Vec<T>) -> Vec<(T, T)> {
    let mut all = all.into_iter();
    std::iter::from_fn(|| Some((all.next()?, all.next()?))).collect()
}

fn there(from: Raw, made: Vec<Value>) -> Value {
    match from.kind & 0xFF {
        abi::LIST => Value::List(List::new(made)),
        abi::RECORD => Value::Record(Rc::new(Record::with_shape(list::shape_too(from), made))),
        abi::VARIANT => {
            let ctor = state().ctor(list::of(from)).clone();
            Value::Variant(Rc::new(Variant { ctor, fields: made.into() }))
        }
        abi::DICT => Value::Dict(Map::from_sorted(pairs(made))),
        _ => Value::Set(Map::from_sorted(made.into_iter().map(|k| (k, Value::Unit)).collect())),
    }
}

/// The value, when it is not made of others.
fn simple(v: &Value) -> Option<Raw> {
    match v {
        Value::Variant(_) if !rythme::tasks::is_hidden(v) => None,
        Value::List(_) | Value::Record(_) | Value::Dict(_) | Value::Set(_) => None,
        v => Some(raw(v.clone())),
    }
}

fn parts(v: &Value) -> Vec<&Value> {
    match v {
        Value::List(l) => l.iter().collect(),
        Value::Record(r) => (0..r.len()).map(|i| r.at(i)).collect(),
        Value::Variant(x) => x.fields.iter().collect(),
        Value::Dict(m) => m.iter().flat_map(|(k, v)| [k, v]).collect(),
        Value::Set(m) => m.keys().collect(),
        _ => unreachable!("a value made of others"),
    }
}

fn back(from: &Value, made: Vec<Raw>) -> Raw {
    let tree = |pairs: Vec<(Raw, Raw)>| Tree::from_sorted(pairs.into_iter().map(|(k, v)| (Own::new(k), Own::new(v))).collect());
    match from {
        Value::List(_) => list::make(made.into_iter()),
        Value::Record(r) => list::record(r.shape().clone(), made.into_iter()),
        Value::Variant(x) => list::variant(state().number(x.ctor.id), made.into_iter()),
        Value::Dict(_) => map::make(tree(pairs(made)), false),
        _ => map::make(tree(made.into_iter().map(|k| (k, UNIT)).collect()), true),
    }
}
