//! Dictionaries and sets: `dict`, `set`, `union`, `intersection`,
//! `difference` and `is_subset`, and what the functions shared with lists
//! and records (`get`, `put`, `contains`, `filter`...) do with them.
//!
//! Both are [`Map`]s, persistent ordered trees: "changing" one builds a new
//! one in O(log n), sharing almost everything with the old one.

use super::{call_given1, call_given2, test, wrong, wrong_return, Expected};
use crate::diagnostic::{Diagnostic, Fallible};
use crate::dict::{bad_key, Map};
use crate::interp::Interp;
use crate::source::Span;
use crate::types::BOOL;
use crate::value::Value;

/// The error for a key (or an element of a set) that cannot be compared.
fn bad_key_error(f: &str, key: &Value, bad: &Value, span: Span) -> Box<Diagnostic> {
    let mut d = Diagnostic::error(
        "E023",
        t!(
            "`{f}`: {} cannot be a key of a dict, nor an element of a set",
            "`{f}` : {} ne peut pas être une clé de dictionnaire, ni un élément d'ensemble",
            key.describe()
        ),
    )
    .at(span);
    if !std::ptr::eq(key, bad) {
        d = d.note(t!("it holds {}", "il contient {}", bad.describe()));
    }
    d.help(t!(
        "keys and elements must be values that can be compared: anything but functions and `nan`",
        "les clés et les éléments doivent être des valeurs comparables : tout sauf les fonctions et `nan`"
    ))
    .boxed()
}

/// A value that may be a key, or the error of `f`.
pub(super) fn key<'a>(f: &str, k: &'a Value, span: Span) -> Fallible<&'a Value> {
    match k {
        // The usual keys, at once.
        Value::Int(_) | Value::Text(_) | Value::Bool(_) | Value::Unit => Ok(k),
        _ => match bad_key(k) {
            Some(bad) => Err(bad_key_error(f, k, bad, span)),
            None => Ok(k),
        },
    }
}

/// The same for `d[k] = x`, with `k` at `span`.
pub fn dict_key(k: &Value, span: Span) -> Fallible<&Value> {
    match bad_key(k) {
        None => Ok(k),
        Some(_) => {
            Err(Diagnostic::error("E023", t!("{} cannot be a key of a dict", "{} ne peut pas être une clé de dictionnaire", k.describe()))
                .at(span)
                .help(t!(
                    "keys and elements must be values that can be compared: anything but functions and `nan`",
                    "les clés et les éléments doivent être des valeurs comparables : tout sauf les fonctions et `nan`"
                ))
                .boxed())
        }
    }
}

/// Can this value be looked for in a dictionary or a set? (A function or
/// `nan` never is in one.)
pub(super) fn findable(k: &Value) -> bool {
    matches!(k, Value::Int(_) | Value::Text(_)) || bad_key(k).is_none()
}

fn pairs_error(f: &str, got: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "E023",
        t!(
            "`{f}` needs a list of [key value] pairs, but it contains {}",
            "`{f}` a besoin d'une liste de paires [clé valeur], mais elle contient {}",
            got.describe()
        ),
    )
    .at(span)
    .help(t!(
        "each pair is a list of two elements, like `dict([[\"Ada\" 36] [\"Alan\" 41]])`",
        "chaque paire est une liste de deux éléments, comme `dict([[\"Ada\" 36] [\"Alan\" 41]])`"
    ))
    .boxed()
}

/// `dict()`, `dict([[key, value], ...])`, `dict(record)`.
pub fn dict(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let Some(x) = a.first() else { return Ok(Value::Dict(Map::new())) };
    match x {
        Value::List(l) => {
            let mut pairs = Vec::with_capacity(l.len());
            for p in l.iter() {
                match p {
                    Value::List(p) if p.len() == 2 => {
                        let k = key("dict", &p.as_slice()[0], span)?;
                        pairs.push((k.clone(), p.as_slice()[1].clone()));
                    }
                    other => return Err(pairs_error("dict", other, span)),
                }
            }
            Ok(Value::Dict(Map::from_pairs(pairs)))
        }
        Value::Record(r) => Ok(Value::Dict(Map::from_pairs(r.iter().map(|(k, v)| (Value::Text(k.into()), v.clone())).collect()))),
        Value::Dict(_) => Ok(x.clone()),
        v => Err(wrong("dict", 0, Expected::Pairs, v, span)),
    }
}

/// `set()`, `set(list)`.
pub fn set(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let Some(x) = a.first() else { return Ok(Value::Set(Map::new())) };
    match x {
        Value::List(l) => {
            let mut items = Vec::with_capacity(l.len());
            for x in l.iter() {
                items.push((key("set", x, span)?.clone(), Value::Unit));
            }
            Ok(Value::Set(Map::from_pairs(items)))
        }
        Value::Set(_) => Ok(x.clone()),
        v => Err(wrong("set", 0, Expected::ListOrSet, v, span)),
    }
}

/// The two dictionaries, or the two sets, of `union`, `intersection` and
/// `difference`; and whether they are sets.
fn both<'a>(f: &str, a: &'a [Value], span: Span) -> Fallible<(&'a Map, &'a Map, bool)> {
    match (&a[0], &a[1]) {
        (Value::Set(x), Value::Set(y)) => Ok((x, y, true)),
        (Value::Dict(x), Value::Dict(y)) => Ok((x, y, false)),
        (Value::Set(_), v) => Err(wrong(f, 1, Expected::Set, v, span)),
        (Value::Dict(_), v) => Err(wrong(f, 1, Expected::Dict, v, span)),
        (v, _) => Err(wrong(f, 0, Expected::DictOrSet, v, span)),
    }
}

fn same_kind(m: Map, set: bool) -> Value {
    if set {
        Value::Set(m)
    } else {
        Value::Dict(m)
    }
}

pub fn union(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (x, y, set) = both("union", a, span)?;
    Ok(same_kind(x.union(y), set))
}

pub fn intersection(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (x, y, set) = both("intersection", a, span)?;
    Ok(same_kind(x.filter_keys(y, true), set))
}

pub fn difference(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (x, y, set) = both("difference", a, span)?;
    Ok(same_kind(x.filter_keys(y, false), set))
}

pub fn is_subset(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    match (&a[0], &a[1]) {
        (Value::Set(x), Value::Set(y)) => Ok(Value::Bool(x.keys_within(y))),
        (Value::Set(_), v) => Err(wrong("is_subset", 1, Expected::Set, v, span)),
        (v, _) => Err(wrong("is_subset", 0, Expected::Set, v, span)),
    }
}

// ----- the functions shared with lists and records ----------------------

/// `put(dict key value)`.
pub(super) fn put(m: &Map, k: &Value, v: &Value, span: Span) -> Fallible<Value> {
    let k = key("put", k, span)?;
    Ok(Value::Dict(m.insert(k.clone(), v.clone())))
}

/// `push(set x)`.
pub(super) fn push(m: &Map, x: &Value, span: Span) -> Fallible<Value> {
    let x = key("push", x, span)?;
    if m.has(x) {
        return Ok(Value::Set(m.clone()));
    }
    Ok(Value::Set(m.insert(x.clone(), Value::Unit)))
}

/// `remove(dict key)` and `remove(set x)`.
pub(super) fn remove(m: &Map, k: &Value) -> Map {
    if findable(k) {
        m.remove(k)
    } else {
        m.clone()
    }
}

/// `d = put(d key value)`, `seen = push(seen x)`...: a function that gives its
/// first argument with one part changed, called with a dict, a set or a
/// record that nothing else holds (`d` gets the result, so its old value left
/// it for the arguments, see `vm::gen::last_uses`): the value changes where
/// it is. `None`, with the arguments as they were: the function does it, or
/// says what is wrong.
pub fn change_alone(it: &mut Interp, name: &str, a: &mut [Value], span: Span) -> Option<Fallible<Value>> {
    let (whole, rest) = a.split_first_mut()?;
    let take = |v: &mut Value| std::mem::replace(v, Value::Unit);
    match (whole, name, rest) {
        (Value::Dict(m), "put", [k, x]) if findable(k) => m.set(take(k), take(x)),
        (Value::Dict(m), "update", [k, first, f]) if f.is_callable() && findable(k) => match m.get_mut(k) {
            Some(slot) => {
                let old = take(slot);
                match call_given1(it, "update", f, old, span) {
                    Ok(new) => *slot = new,
                    Err(e) => return Some(Err(e)),
                }
            }
            None => m.set(take(k), take(first)),
        },
        (Value::Dict(m) | Value::Set(m), "remove", [k]) if findable(k) => m.unset(k),
        (Value::Set(m), "push", [x]) if findable(x) => {
            if !m.has(x) {
                m.set(take(x), Value::Unit);
            }
        }
        (Value::Record(r), "put", [Value::Text(k), x]) => {
            let r = std::rc::Rc::get_mut(r)?;
            let x = take(x);
            match r.position(k) {
                Some(i) => *r.at_mut(i) = x,
                None => r.set(std::rc::Rc::from(&**k), x),
            }
        }
        _ => return None,
    }
    Some(Ok(take(&mut a[0])))
}

/// What a call changes in its first argument, a dict or a set (see `key_change`).
pub enum KeyChange {
    /// The key, the second argument, gets the value of this argument.
    Set(usize),
    /// It gets what `UPDATED_KEY` gives.
    Call,
    /// The set gets this element.
    Add,
    Remove,
}

/// For `d = put(d key value)`, where `d` is a name of the program: the
/// changes of `change_alone`, when the arguments are right.
pub fn key_change(name: &str, a: &[Value]) -> Option<KeyChange> {
    match (a.first()?, name, &a[1..]) {
        (Value::Dict(_), "put", [k, _]) if findable(k) => Some(KeyChange::Set(2)),
        (Value::Dict(m), "update", [k, _, f]) if f.is_callable() && findable(k) => {
            Some(if m.has(k) { KeyChange::Call } else { KeyChange::Set(2) })
        }
        (Value::Dict(_) | Value::Set(_), "remove", [k]) if findable(k) => Some(KeyChange::Remove),
        // (Not an element already there: it stays the same.)
        (Value::Set(m), "push", [x]) if findable(x) && !m.has(x) => Some(KeyChange::Add),
        _ => None,
    }
}

/// `update` of a key that the dict has, which gives its new value only.
pub static UPDATED_KEY: super::Builtin = super::Builtin {
    name: "update",
    sig: "update(dict key first f)",
    min: 4,
    max: 4,
    cat: super::Category::Dicts,
    en: "",
    fr: "",
    example: "",
    func: |it, a, span| match (&a[0], &a[3]) {
        (Value::Dict(m), f) => {
            let old = m.get(&a[1]).expect("a key of the dict").clone();
            call_given1(it, "update", f, old, span)
        }
        _ => unreachable!("a dict"),
    },
};

/// Can `change_alone` do something with this first argument?
#[inline(always)]
pub fn is_alone(v: &Value) -> bool {
    match v {
        Value::Dict(m) | Value::Set(m) => m.is_alone(),
        Value::Record(r) => std::rc::Rc::strong_count(r) == 1,
        _ => false,
    }
}

/// `get(dict key)`.
pub(super) fn get(it: &Interp, m: &Map, k: &Value) -> Value {
    it.option(if findable(k) { m.get(k).cloned() } else { None })
}

pub(super) fn has(m: &Map, k: &Value) -> bool {
    findable(k) && m.has(k)
}

/// `filter(dict f)`: f receives each key and its value. `keep`: false for
/// `reject`, which keeps the pairs for which f gives false.
pub(super) fn filter_dict(it: &mut Interp, name: &str, keep: bool, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    let mut out = Vec::new();
    for (k, v) in m.iter() {
        match call_given2(it, name, f, k.clone(), v.clone(), span)? {
            Value::Bool(b) if b == keep => out.push((k.clone(), v.clone())),
            Value::Bool(_) => {}
            other => return Err(wrong_return(name, BOOL, &other.describe(), span)),
        }
    }
    Ok(Value::Dict(Map::from_sorted(out)))
}

/// `filter(set f)` (or `reject`, with `keep` false).
pub(super) fn filter_set(it: &mut Interp, name: &str, keep: bool, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    let mut out = Vec::new();
    for x in m.keys() {
        if test(it, f, x, name, span)? == keep {
            out.push((x.clone(), Value::Unit));
        }
    }
    Ok(Value::Set(Map::from_sorted(out)))
}

/// `each(dict f)`: f receives each key and its value, in the order of the keys.
pub(super) fn each_dict(it: &mut Interp, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    for (k, v) in m.iter() {
        call_given2(it, "each", f, k.clone(), v.clone(), span)?;
    }
    Ok(Value::Unit)
}

/// `each(set f)`: f receives each element, in order.
pub(super) fn each_set(it: &mut Interp, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    for x in m.keys() {
        call_given1(it, "each", f, x.clone(), span)?;
    }
    Ok(Value::Unit)
}

/// `map(set f)`: the set of what f gives.
pub(super) fn map_set(it: &mut Interp, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    let mut out = Vec::with_capacity(m.len());
    for x in m.keys() {
        let y = call_given1(it, "map", f, x.clone(), span)?;
        key("map", &y, span)?;
        out.push((y, Value::Unit));
    }
    Ok(Value::Set(Map::from_pairs(out)))
}

/// `map_values(dict f)`.
pub(super) fn map_values(it: &mut Interp, m: &Map, f: &Value, span: Span) -> Fallible<Value> {
    let mut out = Vec::with_capacity(m.len());
    for (k, v) in m.iter() {
        out.push((k.clone(), call_given1(it, "map_values", f, v.clone(), span)?));
    }
    Ok(Value::Dict(Map::from_sorted(out)))
}

/// `entries(dict)`: the `[key value]` pairs, in the order of the keys.
pub(super) fn entries(m: &Map) -> Value {
    Value::list(m.iter().map(|(k, v)| Value::list(vec![k.clone(), v.clone()])).collect())
}
