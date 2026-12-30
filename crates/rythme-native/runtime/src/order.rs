//! Equal, before, after: as `rythme` says it (`src/value.rs`, `src/dict.rs`),
//! without copies of the lists, the records, the values of types, the dicts
//! and the sets.

use std::cmp::Ordering;
use std::mem::ManuallyDrop;

use rythme::dict::{self, key_cmp};
use rythme::value::Value;

use crate::bridge::Bridge;
use crate::{abi, list, map, value, Raw};

/// Does `f` with these two values, neither made of others.
fn seen<T>(a: Raw, b: Raw, f: impl FnOnce(&Value, &Value) -> T) -> T {
    // SAFETY: an `OBJECT` is an address given by `object`, still counted; the
    // copy of a value that is not one owns nothing.
    let of = |r: Raw| match r.kind {
        abi::OBJECT => unsafe { ManuallyDrop::new(std::ptr::read(r.bits as *const Value)) },
        _ => ManuallyDrop::new(value(r.kind, r.bits)),
    };
    f(&of(a), &of(b))
}

fn tag(r: Raw) -> i64 {
    r.kind & 0xFF
}

/// `Value::total_cmp` of two values not made of others, or of two lists of
/// such values without Floats.
pub fn total(a: Raw, b: Raw) -> Ordering {
    if !list::is_made(a) {
        return seen(a, b, Value::total_cmp);
    }
    let (xs, ys) = (list::all(a), list::all(b));
    let first = xs.zip(ys).map(|(x, y)| if x.kind == abi::INT && y.kind == abi::INT { x.bits.cmp(&y.bits) } else { total(x, y) });
    first.into_iter().find(|o| o.is_ne()).unwrap_or(xs.len().cmp(&ys.len()))
}

/// The positions of these keys once sorted (the last ones first among equal
/// ones, when `back`); `None`: `rythme` sorts them, or says what is wrong.
pub fn sorted(keys: &[Raw], back: bool) -> Option<Vec<usize>> {
    let mut order: Vec<usize> = (0..keys.len()).collect();
    if back {
        order.reverse();
    }
    if keys.iter().all(|k| k.kind == abi::INT) {
        order.sort_by_key(|i| keys[*i].bits);
        return Some(order);
    }
    // (What `Value::total_cmp` says of numbers of two kinds in lists is not
    // that of each one.)
    let plain = |k: &Raw| !list::is_made(*k);
    let easy = |k: &Raw| list::is_list(*k) && list::all(*k).all(|x| plain(&x) && x.kind != abi::FLOAT);
    if !keys.iter().all(plain) && !keys.iter().all(easy) {
        return None;
    }
    order.sort_by(|i, j| total(keys[*i], keys[*j]));
    order.windows(2).all(|w| compare(keys[w[0]], keys[w[1]]).is_some()).then_some(order)
}

/// The smallest of these values, or the largest, the first of the equal ones.
pub fn best(mut xs: impl Iterator<Item = Raw>, want: Ordering) -> Option<Raw> {
    let first = xs.next()?;
    xs.try_fold(first, |best, x| Some(if compare(x, best)? == want { x } else { best }))
}

/// `a == b`.
pub fn same(a: &[Raw], b: &[Raw]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    // (Two lists of the same length.)
    let mut todo = vec![(a, b)];
    while let Some((a, b)) = todo.pop() {
        for (x, y) in a.iter().zip(b) {
            let good = match (list::is_made(*x), list::is_made(*y)) {
                (true, true) if tag(*x) != tag(*y) => false,
                (true, true) if map::is(*x) => same_map(*x, *y),
                (true, true) if tag(*x) == abi::FUNCTION => x.bits == y.bits || same_language(*x, *y),
                (true, true) if list::numbers(*x).is_some() || list::numbers(*y).is_some() => {
                    let alike = |x: Raw, y: Raw| !list::is_made(x) && !list::is_made(y) && same(&[x], &[y]);
                    list::len(*x) == list::len(*y) && list::all(*x).zip(list::all(*y)).all(|(x, y)| alike(x, y))
                }
                (true, true) => {
                    let (xs, ys) = (list::elements(*x), list::elements(*y));
                    let alike = list::is_list(*x) || list::of(*x) == list::of(*y);
                    if !alike && tag(*x) == abi::RECORD {
                        same_record(*x, *y, &mut todo)
                    } else {
                        todo.push((xs, ys));
                        alike && xs.len() == ys.len()
                    }
                }
                (false, false) if x.kind == abi::INT && y.kind == abi::INT => x.bits == y.bits,
                (false, false) => seen(*x, *y, Value::equals),
                _ => false,
            };
            if !good {
                return false;
            }
        }
    }
    true
}

/// Two records whose fields are not in the same order, maybe.
fn same_record<'a>(x: Raw, y: Raw, todo: &mut Vec<(&'a [Raw], &'a [Raw])>) -> bool {
    let (xs, ys) = (list::elements(x), list::elements(y));
    let names = list::shape(y);
    xs.len() == ys.len()
        && xs.iter().zip(list::shape(x).names()).all(|(x, name)| {
            let at = names.position(name);
            at.inspect(|i| todo.push((std::slice::from_ref(x), std::slice::from_ref(&ys[*i])))).is_some()
        })
}

/// The same function of the language, the same constructor.
fn same_language(x: Raw, y: Raw) -> bool {
    let whose = |f| list::of(f) == abi::LANGUAGE;
    whose(x) && whose(y) && seen(list::elements(x)[0], list::elements(y)[0], Value::equals)
}

/// Two dicts, or two sets. (This recurses once for each dict in a dict.)
fn same_map(x: Raw, y: Raw) -> bool {
    map::tree(x).len() == map::tree(y).len() && same(&map::parts(x), &map::parts(y))
}

/// What is left to compare of two values.
struct Pair {
    a: Parts,
    b: Parts,
}

enum Parts {
    Row(list::All),
    Made(std::vec::IntoIter<Raw>),
}

impl Parts {
    fn of(r: Raw) -> Parts {
        match map::is(r) {
            true => Parts::Made(map::parts(r).into_iter()),
            false => Parts::Row(list::all(r)),
        }
    }

    fn len(&self) -> usize {
        match self {
            Parts::Row(xs) => xs.len(),
            Parts::Made(v) => v.len(),
        }
    }

    fn next(&mut self) -> Option<Raw> {
        match self {
            Parts::Row(xs) => xs.next(),
            Parts::Made(v) => v.next(),
        }
    }
}

/// The order of two values made of others; `None`: two of their parts have none.
pub fn compare(a: Raw, b: Raw) -> Option<Ordering> {
    // What is left to compare; the innermost ones last.
    let mut todo: Vec<Pair> = Vec::new();
    let mut next = Some((a, b));
    loop {
        if let Some((x, y)) = next.take() {
            match (list::is_made(x), list::is_made(y)) {
                (true, true) if tag(x) == tag(y) && !matches!(tag(x), abi::RECORD | abi::FUNCTION) => {
                    if tag(x) == abi::VARIANT && list::of(x) != list::of(y) {
                        return ctors(x, y);
                    }
                    todo.push(Pair { a: Parts::of(x), b: Parts::of(y) });
                }
                (false, false) => match seen(x, y, Value::compare)? {
                    Ordering::Equal => {}
                    o => return Some(o),
                },
                _ => return None,
            }
        }
        let Some(pair) = todo.last_mut() else { return Some(Ordering::Equal) };
        let lengths = pair.a.len().cmp(&pair.b.len());
        match (pair.a.next(), pair.b.next()) {
            (Some(x), Some(y)) => next = Some((x, y)),
            _ if lengths == Ordering::Equal => drop(todo.pop()),
            _ => return Some(lengths),
        }
    }
}

/// Two values made by two constructors.
fn ctors(x: Raw, y: Raw) -> Option<Ordering> {
    let ctors = &crate::state().info.ctors;
    let (x, y) = (&ctors[list::of(x) as usize], &ctors[list::of(y) as usize]);
    (x.type_stored == y.type_stored).then(|| x.index.cmp(&y.index))
}

/// The order of the keys of a dict (`rythme::dict::key_cmp`).
#[inline(always)]
pub fn keys(a: Raw, b: Raw) -> Ordering {
    if a.kind == abi::INT && b.kind == abi::INT {
        return a.bits.cmp(&b.bits);
    }
    if let (Some(x), Some(y)) = (crate::text(a), crate::text(b)) {
        return x.cmp(y);
    }
    other_keys(a, b)
}

/// The mark of a key (`rythme::dict::mark`).
#[inline]
pub fn mark(r: Raw) -> u64 {
    // (The kinds of the values that are made are in the order of the keys.)
    const RANK: i64 = 5 - abi::LIST;
    match tag(r) {
        abi::INT => dict::mark_number(r.bits as f64),
        abi::LIST | abi::RECORD | abi::VARIANT | abi::DICT | abi::SET => dict::mark_kind((tag(r) + RANK) as u8),
        _ => match crate::text(r) {
            Some(t) => dict::mark_text(t.as_bytes()),
            None => seen(r, r, |v, _| dict::mark(v)),
        },
    }
}

#[inline(never)]
fn other_keys(a: Raw, b: Raw) -> Ordering {
    match (list::is_made(a), list::is_made(b)) {
        (false, false) => seen(a, b, key_cmp),
        // (The others come before those that are made.)
        (false, true) => Ordering::Less,
        (true, false) => Ordering::Greater,
        _ if tag(a) != tag(b) => tag(a).cmp(&tag(b)),
        _ if list::is_list(a) => {
            let (xs, ys) = (list::all(a), list::all(b));
            let first = xs.zip(ys).map(|(x, y)| keys(x, y)).find(|o| *o != Ordering::Equal);
            first.unwrap_or_else(|| xs.len().cmp(&ys.len()))
        }
        _ => {
            let mut there = Bridge::default();
            key_cmp(&there.value(a), &there.value(b))
        }
    }
}
