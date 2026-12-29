//! The functions of the language that call one they receive (`sort_by`,
//! `find`, `group_by`...), when it is a function of the program and what they
//! go through is a list, an option, a record or a dict: the machine code is
//! called at once, and no value is made for `rythme`.
//!
//! When what the function gives is an error (`any` wants true or false, the
//! keys of `sort_by` must compare), the function of `rythme` runs on the same
//! elements with the answers already given ([`replay`]), and says it.

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::ptr::null_mut;
use std::rc::Rc;

use rythme::builtins::Builtin;
use rythme::interp::MAX_LIST;
use rythme::value::Shape;
use rythme::value::Value;

use crate::bridge::Bridge;
use crate::calls::{self, Machine};
use crate::map::{Own, Tree, UNIT};
use crate::{abi, list, map, order, quick, with_interp, Here, Raw};

/// A call in progress of one of these functions.
struct Call<'a> {
    native: &'static Builtin,
    args: &'a [Raw],
    f: Machine,
    here: Here,
    /// See `rythme_after`.
    name: *mut Raw,
}

/// What the function gives; `None`, before any call: `rythme` runs it. (Those
/// of `quick::takes` take over their arguments.)
pub fn run(native: &'static Builtin, args: &[Raw], here: Here) -> Option<Raw> {
    let name = NAME.replace(null_mut());
    let (f, others) = args.split_last()?;
    if f.kind & 0xFF != abi::FUNCTION || others.is_empty() {
        return None;
    }
    let n = match native.name {
        "fold" | "scan" | "zip_with" => 2,
        // (`None` gives nothing to the function.)
        "unwrap_or_else" if is(others[0], abi::NONE_VALUE) => 0,
        _ => 1,
    };
    let f = Machine::new(*f, n, here)?;
    let call = Call { native, args, f, here, name };
    calls::inside(here, || match others[0].kind & 0xFF {
        abi::LIST => call.on_list(others[0], &others[1..]),
        abi::VARIANT => call.on_option(others[0], &others[1..]),
        abi::RECORD => call.on_record(others[0], &others[1..]),
        abi::DICT => call.on_dict(others[0], &others[1..]),
        _ if native.name == "iterate" => call.iterate(others),
        _ => None,
    })
}

/// Was it made by this constructor of the language?
fn is(x: Raw, ctor: i64) -> bool {
    x.kind & 0xFF == abi::VARIANT && list::of(x) == ctor
}

fn whole(xs: Vec<Raw>) -> Raw {
    list::make(xs.into_iter())
}

fn some(x: Raw) -> Raw {
    list::variant(abi::SOME, std::iter::once(x))
}

fn none() -> Raw {
    list::variant(abi::NONE_VALUE, std::iter::empty())
}

fn int(n: usize) -> Raw {
    Raw { kind: abi::INT, bits: n as i64 }
}

impl Call<'_> {
    fn ask1(&self, x: Raw) -> Raw {
        self.f.call(&[list::dup(x)])
    }

    /// A question about `x`: true or false.
    fn test(&self, x: Raw) -> bool {
        let r = self.ask1(x);
        if r.kind != abi::BOOL {
            self.replay(whole(vec![list::dup(x)]), vec![r]);
        }
        r.bits != 0
    }

    /// The function of `rythme` on `first` instead of the first argument, with
    /// one that gives these answers.
    fn replay(&self, first: Raw, answers: Vec<Raw>) -> Raw {
        calls::outside(|| replay(self.native, first, &self.args[1..self.args.len() - 1], answers, self.here))
    }

    fn on_list(&self, l: Raw, rest: &[Raw]) -> Option<Raw> {
        let xs = list::elements(l);
        let found = |i: Option<usize>| i.map_or_else(none, |i| some(list::dup(xs[i])));
        let place = |i: Option<usize>| i.map_or_else(none, |i| some(int(i)));
        let mut each = xs.iter().copied();
        Some(match (self.native.name, rest) {
            ("map", []) => {
                let mut out = Vec::with_capacity(xs.len());
                each.for_each(|x| out.push(self.ask1(x)));
                whole(out)
            }
            ("each", []) => {
                each.for_each(|x| list::forget(self.ask1(x)));
                UNIT
            }
            ("filter", []) => whole(each.filter(|x| self.test(*x)).map(list::dup).collect()),
            ("reject", []) => whole(each.filter(|x| !self.test(*x)).map(list::dup).collect()),
            ("any", []) => Raw { kind: abi::BOOL, bits: each.any(|x| self.test(x)).into() },
            ("all", []) => Raw { kind: abi::BOOL, bits: each.all(|x| self.test(x)).into() },
            ("count", []) => int(each.filter(|x| self.test(*x)).count()),
            ("find", []) => found(each.position(|x| self.test(x))),
            ("find_index", []) => place(each.position(|x| self.test(x))),
            ("find_last", []) => found((0..xs.len()).rev().find(|i| self.test(xs[*i]))),
            ("find_last_index", []) => place((0..xs.len()).rev().find(|i| self.test(xs[*i]))),
            ("take_while", []) => list::slice(l, 0, each.position(|x| !self.test(x)).unwrap_or(xs.len())),
            ("drop_while", []) => list::slice(l, each.position(|x| !self.test(x)).unwrap_or(xs.len()), xs.len()),
            ("partition", []) => {
                let (yes, no): (Vec<Raw>, Vec<Raw>) = each.map(list::dup).partition(|x| self.test(*x));
                whole(vec![whole(yes), whole(no)])
            }
            ("fold", [start]) => each.fold(list::dup(*start), |all, x| self.f.call(&[all, list::dup(x)])),
            ("scan", [start]) => {
                let mut out: Vec<Raw> = Vec::with_capacity(xs.len());
                for x in each {
                    let last = out.last().unwrap_or(start);
                    out.push(self.f.call(&[list::dup(*last), list::dup(x)]));
                }
                whole(out)
            }
            ("zip_with", [other]) if list::is_list(*other) && list::len(*other) == xs.len() => {
                let mut out = Vec::with_capacity(xs.len());
                for (x, y) in each.zip(list::elements(*other)) {
                    out.push(self.f.call(&[list::dup(x), list::dup(*y)]));
                }
                whole(out)
            }
            ("sum", []) => {
                let values = whole(each.map(|x| self.ask1(x)).collect());
                let total = calls::outside(|| crate::native_call(self.native, &[values], self.here));
                list::forget(values);
                total
            }
            ("sort_by" | "sort_by_desc", []) => self.sorted(xs),
            ("min_by", []) => return self.best(xs, Ordering::Less),
            ("max_by", []) => return self.best(xs, Ordering::Greater),
            ("flat_map", []) => self.flat(xs),
            ("filter_map", []) => {
                let mut out = Vec::new();
                for x in each {
                    let r = self.ask1(x);
                    if is(r, abi::SOME) {
                        out.push(list::dup(list::elements(r)[0]));
                    } else if !is(r, abi::NONE_VALUE) {
                        return Some(self.replay(whole(vec![list::dup(x)]), vec![r]));
                    }
                    list::forget(r);
                }
                whole(out)
            }
            ("group_by", []) => self.groups(xs),
            ("unique_by", []) => self.unique(xs),
            ("chunk_by", []) => {
                let (mut out, mut last): (Vec<Raw>, Option<Raw>) = (Vec::new(), None);
                let mut from = 0;
                for (i, x) in each.enumerate() {
                    let k = self.ask1(x);
                    if let Some(old) = last.replace(k) {
                        if !order::same(&[old], &[k]) {
                            out.push(list::slice(l, from, i));
                            from = i;
                        }
                        list::forget(old);
                    }
                }
                if let Some(k) = last {
                    list::forget(k);
                    out.push(list::slice(l, from, xs.len()));
                }
                whole(out)
            }
            ("update_at", [i]) => {
                let at = list::position(l, *i)?;
                self.at_place(l, at)
            }
            ("iterate", _) => return self.iterate(&[&[l], rest].concat()),
            _ => return None,
        })
    }

    /// The elements in the order of their keys (`builtins::sort_pairs`).
    fn sorted(&self, xs: &[Raw]) -> Raw {
        let mut keys = Vec::with_capacity(xs.len());
        xs.iter().for_each(|x| keys.push(self.ask1(*x)));
        let down = self.native.name == "sort_by_desc";
        let Some(mut order) = order::sorted(&keys, down) else {
            return self.replay(list::dup(self.args[0]), keys);
        };
        keys.into_iter().for_each(list::forget);
        if down {
            order.reverse();
        }
        list::make(order.into_iter().map(|i| list::dup(xs[i])))
    }

    fn best(&self, xs: &[Raw], want: Ordering) -> Option<Raw> {
        let (first, others) = xs.split_first()?;
        let mut best = (self.ask1(*first), *first);
        for x in others {
            let k = self.ask1(*x);
            match order::compare(k, best.0) {
                Some(o) if o == want => {
                    list::forget(best.0);
                    best = (k, *x);
                }
                Some(_) => list::forget(k),
                None => return Some(self.replay(whole(vec![list::dup(best.1), list::dup(*x)]), vec![best.0, k])),
            }
        }
        list::forget(best.0);
        Some(list::dup(best.1))
    }

    fn flat(&self, xs: &[Raw]) -> Raw {
        let mut parts = Vec::with_capacity(xs.len());
        let mut size = 0;
        for (i, x) in xs.iter().enumerate() {
            let part = self.ask1(*x);
            parts.push(part);
            size += if list::is_list(part) { list::len(part) } else { MAX_LIST + 1 };
            if size > MAX_LIST {
                return self.replay(whole(xs[..=i].iter().map(|x| list::dup(*x)).collect()), parts);
            }
        }
        let all = list::make_of(size, parts.iter().flat_map(|p| list::elements(*p)).map(|x| list::dup(*x)));
        parts.into_iter().for_each(list::forget);
        all
    }

    fn groups(&self, xs: &[Raw]) -> Raw {
        let mut names: Vec<Rc<str>> = Vec::new();
        let mut groups: Vec<Vec<Raw>> = Vec::new();
        let mut known: HashMap<Rc<str>, usize> = HashMap::new();
        for x in xs {
            let k = self.ask1(*x);
            let name = calls::display(k);
            list::forget(k);
            let at = known.get(&*name).copied().unwrap_or_else(|| {
                let name: Rc<str> = name.into();
                names.push(name.clone());
                groups.push(Vec::new());
                known.insert(name, groups.len() - 1);
                groups.len() - 1
            });
            groups[at].push(list::dup(*x));
        }
        list::record(Rc::new(Shape::new(names)), groups.into_iter().map(whole))
    }

    fn unique(&self, xs: &[Raw]) -> Raw {
        let (mut found, mut others, mut out) = (Tree::new(), Vec::new(), Vec::new());
        for x in xs {
            let k = self.ask1(*x);
            let new = if map::is_key(k) {
                let k = Own::new(k);
                let new = !found.has(&k);
                if new {
                    found.set(k, Own::new(UNIT));
                }
                new
            } else {
                let new = !others.iter().any(|o| order::same(&[*o], &[k]));
                if new {
                    others.push(k);
                } else {
                    list::forget(k);
                }
                new
            };
            if new {
                out.push(list::dup(*x));
            }
        }
        others.into_iter().for_each(list::forget);
        whole(out)
    }

    fn function(&self) -> Raw {
        self.args[self.args.len() - 1]
    }

    /// The name of the program that holds this value, the first argument,
    /// gives it away: it receives the new one next.
    fn let_go(&self, x: Raw) {
        // SAFETY: `rythme_after` received the address of a name, or this is
        // null; only this thread reads and writes it.
        if let Some(name) = unsafe { self.name.as_mut() } {
            if (name.kind, name.bits) == (x.kind, x.bits) {
                list::forget(std::mem::replace(name, UNIT));
            }
        }
    }

    /// This list or this record with the element `i` that the function gives.
    /// Takes over the list and the function.
    fn at_place(&self, mut l: Raw, i: usize) -> Raw {
        let new = if self.name.is_null() {
            // The old one is taken out first: when nothing else holds it, a
            // function that adds to it changes it where it is.
            // SAFETY: the place is used at once.
            let old = unsafe { list::only(&mut l, i).replace(UNIT) };
            self.f.call(&[old])
        } else {
            // (The function may look at the name.)
            let new = self.ask1(list::elements(l)[i]);
            self.let_go(l);
            new
        };
        // SAFETY: the place is used at once.
        list::forget(unsafe { list::only(&mut l, i).replace(new) });
        list::forget(self.function());
        l
    }

    fn iterate(&self, args: &[Raw]) -> Option<Raw> {
        let [start, n] = args else { return None };
        let n = usize::try_from(n.bits).ok().filter(|k| n.kind == abi::INT && *k <= MAX_LIST)?;
        let mut out: Vec<Raw> = Vec::with_capacity(n.min(1 << 16));
        for i in 0..n {
            out.push(if i == 0 { list::dup(*start) } else { self.ask1(out[i - 1]) });
        }
        Some(whole(out))
    }

    /// `Some(x)`, `None`, `Ok(x)`, `Err(e)`.
    fn on_option(&self, x: Raw, rest: &[Raw]) -> Option<Raw> {
        let of = list::of(x);
        let good = matches!(of, abi::SOME | abi::OK);
        let held = || list::elements(x)[0];
        if of > abi::ERR {
            return (self.native.name == "iterate").then(|| self.iterate(&[&[x], rest].concat()))?;
        }
        Some(match (self.native.name, rest) {
            ("map", []) if good => list::variant(of, std::iter::once(self.ask1(held()))),
            ("map" | "and_then", []) if !good => list::dup(x),
            ("and_then", []) => {
                let r = self.ask1(held());
                let alike = if of == abi::SOME { [abi::SOME, abi::NONE_VALUE] } else { [abi::OK, abi::ERR] };
                if !alike.iter().any(|of| is(r, *of)) {
                    return Some(self.replay(list::dup(x), vec![r]));
                }
                r
            }
            ("map_err", []) if of == abi::OK => list::dup(x),
            ("map_err", []) if of == abi::ERR => list::variant(abi::ERR, std::iter::once(self.ask1(held()))),
            ("unwrap_or_else", []) if good => list::dup(held()),
            ("unwrap_or_else", []) if of == abi::NONE_VALUE => self.f.call(&[]),
            ("unwrap_or_else", []) => self.ask1(held()),
            ("iterate", _) => return self.iterate(&[&[x], rest].concat()),
            _ => return None,
        })
    }

    fn on_record(&self, r: Raw, rest: &[Raw]) -> Option<Raw> {
        let xs = list::elements(r);
        Some(match (self.native.name, rest) {
            ("map_values", []) => {
                let new: Vec<Raw> = xs.iter().map(|x| self.ask1(*x)).collect();
                list::record(list::shape_too(r), new.into_iter())
            }
            ("update", [name, other]) => {
                let field = crate::text(*name)?;
                let new = match list::shape(r).position(field) {
                    Some(i) => {
                        list::forget(*other);
                        self.at_place(r, i)
                    }
                    None => {
                        self.let_go(r);
                        list::forget(self.function());
                        list::with(r, field, *other)
                    }
                };
                list::forget(*name);
                new
            }
            ("iterate", _) => return self.iterate(&[&[r], rest].concat()),
            _ => return None,
        })
    }

    fn on_dict(&self, m: Raw, rest: &[Raw]) -> Option<Raw> {
        Some(match (self.native.name, rest) {
            ("map_values", []) => {
                let pairs = map::tree(m).iter().map(|(k, x)| (k.clone(), Own::new(self.ask1(x.raw()))));
                map::make(Tree::from_sorted(pairs.collect()), false)
            }
            ("update", [k, other]) if map::is_key(*k) => {
                // (As `at_place`.)
                let (mut m, mut new) = (m, None);
                if !self.name.is_null() {
                    new = map::get(m, *k).map(|old| self.ask1(old));
                    self.let_go(m);
                }
                // SAFETY: after `only`, nothing else holds this dict: the
                // function can neither change it nor free it.
                unsafe {
                    let Some(place) = map::only(&mut m, *k) else {
                        list::forget(self.function());
                        return Some(map::set(m, *k, *other));
                    };
                    let old = place.replace(UNIT);
                    match new {
                        Some(_) => list::forget(old),
                        None => new = Some(self.f.call(&[old])),
                    }
                    place.write(new.expect("what the function gave"));
                }
                [*k, *other, self.function()].into_iter().for_each(list::forget);
                m
            }
            ("iterate", _) => return self.iterate(&[&[m], rest].concat()),
            _ => return None,
        })
    }
}

/// `d = update(d k x f)` outside of any function: `f` may look at `d`, which
/// gives its value away after `f`, and receives the new one next.
pub extern "C" fn rythme_after(name: *mut Raw) {
    NAME.set(name);
}

thread_local! {
    static NAME: Cell<*mut Raw> = const { Cell::new(null_mut()) };
    /// The answers left to give to each function of `rythme` that `replay`
    /// runs, the last one first.
    static ANSWERS: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

/// Gives the next answer.
static ANSWER: Builtin = Builtin {
    name: "#answer",
    func: |_, _, _| Ok(ANSWERS.with(|a| a.borrow_mut().pop()).expect("an answer for each call")),
    min: 0,
    max: usize::MAX,
    ..rythme::builtins::BUILTINS[0]
};

/// Runs the function of `rythme` on `first` and `rest` with a function that
/// gives these answers in turn: it calls no function of the program. Takes over
/// `first` and the answers.
fn replay(native: &'static Builtin, first: Raw, rest: &[Raw], mut answers: Vec<Raw>, here: Here) -> Raw {
    let mut lists = Bridge::now();
    let mut args: Vec<Value> = std::iter::once(&first).chain(rest).map(|r| lists.value(*r)).collect();
    args.push(Value::Builtin(&ANSWER));
    let values = answers.iter().rev().map(|r| lists.value(*r)).collect();
    ANSWERS.with(|a| a.replace(values));
    let r = with_interp(|it| (native.func)(it, &args, here.span()));
    let r = lists.raw(here.or_stop(r));
    answers.push(first);
    answers.into_iter().for_each(list::forget);
    debug_assert!(!quick::takes(native.name));
    r
}
