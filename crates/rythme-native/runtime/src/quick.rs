//! The functions of the language on lists, records, dicts, sets and Options,
//! in their usual cases: without a copy of what they receive, as in
//! `rythme`. The other cases, the errors too, are the code of `rythme`.

use std::cmp::Ordering;
use std::fmt::Write;
use std::rc::Rc;

use rythme::buffer::Text;
use rythme::builtins;
use rythme::interp::{MAX_LIST, MAX_TEXT};
use rythme::source::Span;
use rythme::value::{Shape, Value};

use crate::list::{All, Numbers};
use crate::map::{Own, Tree, UNIT};
use crate::{abi, list, made, map, numbers, object, order, text, with_interp, Raw};

/// The functions that take over their arguments (`counts::takes`).
pub fn takes(name: &str) -> bool {
    matches!(name, "push" | "set_at" | "put" | "remove" | "update" | "update_at")
}

fn int(n: usize) -> Raw {
    Raw { kind: abi::INT, bits: n as i64 }
}

fn bool(b: bool) -> Raw {
    Raw { kind: abi::BOOL, bits: b.into() }
}

fn written(s: &str) -> Raw {
    object(Value::Text(Text::from(s)))
}

fn wrapped(ctor: i64, x: Raw) -> Raw {
    list::variant(ctor, std::iter::once(x))
}

/// `Some(x)`, with one more owner of `x`, or `None`.
fn option(x: Option<Raw>) -> Raw {
    match x {
        Some(x) => wrapped(abi::SOME, list::dup(x)),
        None => list::variant(abi::NONE_VALUE, std::iter::empty()),
    }
}

fn option_int(n: Option<usize>) -> Raw {
    option(n.map(int))
}

fn equal(x: &Raw, y: &Raw) -> bool {
    order::same(std::slice::from_ref(x), std::slice::from_ref(y))
}

/// The texts and the whole numbers of `join`.
fn joined(xs: All, by: &str) -> Option<Raw> {
    let mut all = String::new();
    for (i, x) in xs.enumerate() {
        if i > 0 {
            all.push_str(by);
        }
        match x.kind {
            abi::INT => write!(all, "{}", x.bits).ok()?,
            _ => all.push_str(text(x)?),
        }
        if all.len() + by.len() > MAX_TEXT {
            return None;
        }
    }
    Some(written(&all))
}

/// What the function gives; `None`: `rythme` runs it.
pub fn run(name: &str, args: &[Raw]) -> Option<Raw> {
    let Some((x, rest)) = args.split_first() else {
        return match name {
            "dict" => Some(map::make(Tree::new(), false)),
            "set" => Some(map::make(Tree::new(), true)),
            _ => None,
        };
    };
    if let (true, "type_of", []) = (list::is_made(*x), name, rest) {
        return Some(written(&type_name(*x)));
    }
    match (name, rest) {
        ("is_date", []) if x.kind & 0xFF != abi::RECORD => return Some(bool(false)),
        ("dig", [path]) if list::is_list(*path) => return dig(*x, list::all(*path)),
        ("assert_eq", [y]) if list::is_made(*x) && equal(x, y) => return Some(UNIT),
        _ => {}
    }
    if let "min" | "max" = name {
        let want = if name == "min" { Ordering::Less } else { Ordering::Greater };
        return match rest {
            [] if list::is_list(*x) => order::best(list::all(*x), want),
            [] => None,
            _ => order::best(args.iter().copied(), want),
        }
        .map(list::dup);
    }
    match x.kind & 0xFF {
        abi::LIST => on_list(name, *x, rest, args),
        abi::RECORD => on_record(name, *x, rest),
        abi::VARIANT => on_option(name, *x, rest),
        abi::DICT | abi::SET => on_map(name, *x, rest),
        _ => None,
    }
}

fn dig(mut x: Raw, path: All) -> Option<Raw> {
    for k in path {
        let next = match x.kind & 0xFF {
            abi::RECORD if text(k).is_some() => list::shape(x).position(text(k)?).map(|i| list::at(x, i)),
            abi::DICT => map::is_key(k).then(|| map::get(x, k)).flatten(),
            abi::LIST if k.kind == abi::INT => list::position(x, k).map(|i| list::at(x, i)),
            _ => return None,
        };
        match next {
            Some(v) => x = v,
            None => return Some(option(None)),
        }
    }
    Some(option(Some(x)))
}

fn type_name(x: Raw) -> String {
    match x.kind & 0xFF {
        abi::LIST => "List",
        abi::RECORD => "Record",
        abi::DICT => "Dict",
        abi::SET => "Set",
        abi::FUNCTION => "Function",
        _ => &crate::state().info.ctors[list::of(x) as usize].type_name,
    }
    .into()
}

fn on_record(name: &str, r: Raw, rest: &[Raw]) -> Option<Raw> {
    let (names, values) = (list::shape(r), list::elements(r));
    let field = |k: &Raw| Some(names.position(text(*k)?).map(|i| values[i]));
    Some(match (name, rest) {
        ("len", []) => int(values.len()),
        ("is_empty", []) => bool(values.is_empty()),
        ("get", [k]) => option(field(k)?),
        ("contains", [k]) => bool(field(k)?.is_some()),
        ("put", [k, x]) => {
            let name = text(*k)?;
            let new = list::with(r, name, *x);
            list::forget(*k);
            new
        }
        ("keys", []) => list::make(names.names().iter().map(|k| written(k))),
        ("values", []) => made(values.len(), values.iter().copied()),
        ("entries", []) => list::make(names.names().iter().zip(values).map(|(k, x)| {
            let pair = [written(k), list::dup(*x)];
            list::make(pair.into_iter())
        })),
        ("remove", [k]) => {
            let Some(at) = names.position(text(*k)?) else {
                list::forget(*k);
                return Some(r);
            };
            let others = |i: &usize| *i != at;
            let left = Shape::new((0..values.len()).filter(others).map(|i| names.names()[i].clone()).collect());
            let new = list::record(Rc::new(left), (0..values.len()).filter(others).map(|i| list::dup(values[i])));
            list::forget(*k);
            list::forget(r);
            new
        }
        ("dict", []) => {
            let pairs = names.names().iter().zip(values).map(|(k, x)| (Own::new(written(k)), Own::of(*x)));
            map::make(Tree::from_pairs(pairs.collect()), false)
        }
        _ => return None,
    })
}

fn on_option(name: &str, x: Raw, rest: &[Raw]) -> Option<Raw> {
    let (of, held) = (list::of(x), list::elements(x).first());
    let good = matches!(of, abi::SOME | abi::OK);
    if of > abi::ERR {
        return None;
    }
    Some(match (name, rest) {
        ("is_some", []) => bool(of == abi::SOME),
        ("is_none", []) => bool(of == abi::NONE_VALUE),
        ("is_ok", []) => bool(of == abi::OK),
        ("is_err", []) => bool(of == abi::ERR),
        ("unwrap", []) if good => list::dup(*held?),
        ("expect", [m]) if good && text(*m).is_some() => list::dup(*held?),
        ("unwrap_or", [other]) => list::dup(if good { *held? } else { *other }),
        ("ok_or", [_]) if of == abi::SOME => wrapped(abi::OK, list::dup(*held?)),
        ("ok_or", [e]) if of == abi::NONE_VALUE => wrapped(abi::ERR, list::dup(*e)),
        _ => return None,
    })
}

fn on_map(name: &str, m: Raw, rest: &[Raw]) -> Option<Raw> {
    let (tree, set) = (map::tree(m), m.kind == abi::SET);
    // Another one of the same kind.
    let other = |x: &Raw| (x.kind == m.kind).then(|| map::tree(*x));
    let found = |k: &Raw| if map::is_key(*k) { map::get(m, *k) } else { None };
    Some(match (name, rest) {
        ("len", []) => int(tree.len()),
        ("is_empty", []) => bool(tree.is_empty()),
        ("contains", [k]) => bool(found(k).is_some()),
        ("get", [k]) if !set => option(found(k)),
        ("put", [k, x]) if !set && map::is_key(*k) => map::set(m, *k, *x),
        ("push", [x]) if set && map::is_key(*x) => {
            if map::get(m, *x).is_some() {
                list::forget(*x);
                return Some(m);
            }
            map::set(m, *x, UNIT)
        }
        ("remove", [k]) => {
            let new = if map::is_key(*k) && map::get(m, *k).is_some() { map::unset(m, *k) } else { m };
            list::forget(*k);
            new
        }
        ("dict", []) if !set => list::dup(m),
        ("set", []) if set => list::dup(m),
        ("keys", []) if !set => list::make_of(tree.len(), tree.keys().map(|k| list::dup(k.raw()))),
        ("values", []) if set => list::make_of(tree.len(), tree.keys().map(|k| list::dup(k.raw()))),
        ("values", []) => list::make_of(tree.len(), tree.iter().map(|(_, x)| list::dup(x.raw()))),
        ("entries", []) if !set => list::make(tree.iter().map(|(k, x)| made(2, [k.raw(), x.raw()].into_iter()))),
        ("union", [b]) => map::make(tree.union(other(b)?), set),
        ("intersection", [b]) => map::make(tree.filter_keys(other(b)?, true), set),
        ("difference", [b]) => map::make(tree.filter_keys(other(b)?, false), set),
        ("symmetric_difference", [b]) if set => {
            let b = other(b)?;
            map::make(tree.filter_keys(b, false).union(&b.filter_keys(tree, false)), set)
        }
        ("is_disjoint", [b]) if set => {
            let b = other(b)?;
            let (small, large) = if tree.len() <= b.len() { (tree, b) } else { (b, tree) };
            bool(!small.keys().any(|k| large.has(k)))
        }
        ("is_subset", [b]) if set => bool(tree.keys_within(other(b)?)),
        _ => return None,
    })
}

/// (`rest`: the other arguments.)
fn on_list(name: &str, l: Raw, rest: &[Raw], args: &[Raw]) -> Option<Raw> {
    let len = list::len(l);
    let index = |r: &Raw| (r.kind == abi::INT && r.bits >= 0).then(|| (r.bits as usize).min(len));
    Some(match (name, rest) {
        ("push", [x]) if len < MAX_LIST => list::append(l, *x),
        ("set_at", [i, x]) => {
            let (mut l, i) = (l, list::position(l, *i)?);
            list::forget(list::replace(&mut l, i, *x));
            l
        }
        ("take" | "first", [n]) => list::slice(l, 0, index(n)?),
        ("first", []) => option(list::all(l).first()),
        ("last", []) => option(list::all(l).next_back()),
        ("last", [n]) => list::slice(l, len - index(n)?, len),
        ("get", [i]) if i.kind == abi::INT => option(list::position(l, *i).map(|at| list::at(l, at))),
        ("drop", [n]) => list::slice(l, index(n)?, len),
        ("len" | "count", []) => int(len),
        ("is_empty", []) => bool(len == 0),
        ("contains", [x]) => bool(list::all(l).any(|y| equal(&y, x))),
        ("sort", []) => {
            if list::all(l).all(|x| x.kind == abi::INT) {
                let mut whole: Vec<i64> = list::all(l).map(|x| x.bits).collect();
                whole.sort_unstable();
                return Some(list::make(whole.into_iter().map(|bits| Raw { kind: abi::INT, bits })));
            }
            let xs: Vec<Raw> = list::all(l).collect();
            list::make(order::sorted(&xs, false)?.into_iter().map(|i| list::dup(xs[i])))
        }
        ("index_of", [x]) => option_int(list::all(l).position(|y| equal(&y, x))),
        ("last_index_of", [x]) => option_int(list::all(l).rposition(|y| equal(&y, x))),
        ("occurrences", [x]) => int(list::all(l).filter(|y| equal(y, x)).count()),
        ("repeat", [n]) if n.kind == abi::INT && n.bits >= 0 => {
            let size = usize::try_from(n.bits).ok()?.checked_mul(len).filter(|n| *n <= MAX_LIST)?;
            match list::all(l).first() {
                Some(x) if len == 1 && matches!(x.kind, abi::BOOL | abi::INT | abi::FLOAT) => list::repeated(x, size),
                _ => made(size, std::iter::repeat_n(list::all(l), n.bits as usize).flatten()),
            }
        }
        ("join", _) => return joined(list::all(l), if let [by] = rest { text(*by)? } else { "" }),
        ("rotate_by", _) if len > 0 => {
            let n = rest.first().map_or(Some(1), |n| (n.kind == abi::INT).then_some(n.bits))?;
            let (xs, n) = (list::all(l), n.rem_euclid(len as i64) as usize);
            made(len, xs.part(n, len).chain(xs.part(0, n)))
        }
        ("intersperse", [x]) if len <= MAX_LIST / 2 => {
            made(len * 2, list::all(l).enumerate().flat_map(|(i, y)| (i > 0).then_some(*x).into_iter().chain([y])))
        }
        ("interleave", [other]) if list::is_list(*other) && len + list::len(*other) <= MAX_LIST => {
            let (xs, ys) = (list::all(l), list::all(*other));
            let both = xs.len().min(ys.len());
            let pairs = xs.zip(ys).flat_map(|(x, y)| [x, y]);
            made(xs.len() + ys.len(), pairs.chain(xs.part(both, xs.len())).chain(ys.part(both, ys.len())))
        }
        ("unzip", []) => {
            let rows: Option<Vec<All>> = list::all(l).map(|r| list::is_list(r).then(|| list::all(r))).collect();
            let rows = rows?;
            let width = rows.iter().map(|r| r.len()).min().unwrap_or(0);
            list::make((0..width).map(|c| made(rows.len(), rows.iter().map(|r| r.at(c)))))
        }
        ("reverse", []) => list::make(list::all(l).rev().map(list::dup)),
        ("sum", []) => return sum(l),
        // `rythme` only moves the elements: a list among them may be long.
        ("slice", [start, ends @ ..]) => {
            let bound = |r: &Raw| (r.kind == abi::INT).then(|| from_end(r.bits, len));
            let start = bound(start)?;
            let end = ends.first().map_or(Some(len), bound)?;
            list::slice(l, start, end.max(start))
        }
        ("insert_at", [i, x]) => {
            // (One more place than there are elements.)
            let i = usize::try_from(if i.bits < 0 { i.bits + len as i64 + 1 } else { i.bits });
            let i = i.ok().filter(|i| rest[0].kind == abi::INT && *i <= len)?;
            let xs = list::all(l);
            made(len + 1, xs.part(0, i).chain([*x]).chain(xs.part(i, len)))
        }
        ("remove_at", [i]) => {
            let i = list::position(l, *i)?;
            let xs = list::all(l);
            made(len - 1, xs.part(0, i).chain(xs.part(i + 1, len)))
        }
        ("step_by", [n]) if n.kind == abi::INT && n.bits > 0 => {
            let n = n.bits as usize;
            made(len.div_ceil(n), list::all(l).step_by(n))
        }
        ("enumerate", []) => list::make(list::all(l).enumerate().map(|(i, x)| made(2, [int(i), x].into_iter()))),
        ("zip", others) if others.iter().all(|l| list::is_list(*l)) => {
            let lists: Vec<All> = args.iter().map(|l| list::all(*l)).collect();
            let n = lists.iter().map(|l| l.len()).min().unwrap_or(0);
            list::make((0..n).map(|i| made(lists.len(), lists.iter().map(|l| l.at(i)))))
        }
        ("flatten", []) => {
            let mut lists = list::all(l);
            let size = lists.try_fold(0, |n, l| list::is_list(l).then(|| n + list::len(l)))?;
            if size > MAX_LIST {
                return None;
            }
            made(size, list::all(l).flat_map(list::all))
        }
        ("split_at", [i]) if i.kind == abi::INT => {
            let i = from_end(i.bits, len);
            list::make([list::slice(l, 0, i), list::slice(l, i, len)].into_iter())
        }
        ("chunks", [n]) if n.kind == abi::INT && n.bits > 0 => {
            let n = n.bits as usize;
            list::make((0..len.div_ceil(n)).map(|i| list::slice(l, i * n, (i * n).saturating_add(n).min(len))))
        }
        ("windows", [n]) if n.kind == abi::INT && n.bits > 0 => {
            let n = n.bits as usize;
            list::make((0..(len + 1).saturating_sub(n)).map(|i| list::slice(l, i, i + n)))
        }
        ("dict", []) => {
            let pair = |p: Raw| list::is_list(p).then(|| list::all(p)).filter(|p| p.len() == 2 && map::is_key(p.at(0)));
            let pairs: Option<Vec<(Own, Own)>> = list::all(l).map(|p| pair(p).map(|p| (Own::of(p.at(0)), Own::of(p.at(1))))).collect();
            map::make(Tree::from_pairs(pairs?), false)
        }
        ("set", []) => {
            if !list::all(l).all(map::is_key) {
                return None;
            }
            map::make(Tree::from_pairs(list::all(l).map(|k| (Own::of(k), Own::new(UNIT))).collect()), true)
        }
        // (By chance: on the positions, so that nothing else is copied.)
        ("random", []) if len > 0 => {
            let Value::Int(i) = by_chance("random", &[Value::Int(0), Value::Int(len as i64 - 1)]) else { unreachable!("a position") };
            list::dup(list::at(l, i as usize))
        }
        ("shuffle", []) => {
            let Value::List(order) = by_chance("shuffle", &[Value::list((0..len as i64).map(Value::Int).collect())]) else {
                unreachable!("a list")
            };
            list::make(order.iter().map(|i| {
                let Value::Int(i) = i else { unreachable!("a position") };
                list::dup(list::at(l, *i as usize))
            }))
        }
        _ => return numbers::run(name, l, rest),
    })
}

/// A function of the language that never fails with these arguments.
fn by_chance(name: &str, args: &[Value]) -> Value {
    let f = builtins::lookup(name).expect("a function of the language");
    with_interp(|it| (f.func)(it, args, Span::default())).expect("right arguments")
}

/// A bound of `slice` (negative: from the end), brought into the list.
fn from_end(n: i64, len: usize) -> usize {
    let n = if n < 0 { n + len as i64 } else { n };
    n.clamp(0, len as i64) as usize
}

/// The sum of whole numbers and of Floats; nothing when it needs more.
fn sum(l: Raw) -> Option<Raw> {
    let of = |x: f64| Some(Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 });
    let whole = |xs: &[i64]| xs.iter().try_fold(0i64, |all, x| all.checked_add(*x));
    match list::numbers(l) {
        Some(Numbers::Ints(xs)) => return Some(Raw { kind: abi::INT, bits: whole(xs)? }),
        Some(Numbers::Floats(xs)) if !xs.is_empty() => return of(xs.iter().fold(0.0, |all, x| all + x)),
        _ => {}
    }
    let mut xs = list::all(l).peekable();
    let mut first = 0i64;
    while let Some(x) = xs.next_if(|x| x.kind == abi::INT) {
        first = first.checked_add(x.bits)?;
    }
    if xs.peek().is_none() {
        return Some(Raw { kind: abi::INT, bits: first });
    }
    let mut total = first as f64;
    for x in xs {
        total += match x.kind {
            abi::FLOAT => f64::from_bits(x.bits as u64),
            abi::INT => x.bits as f64,
            _ => return None,
        };
    }
    of(total)
}
