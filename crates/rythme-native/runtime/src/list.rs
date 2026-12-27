//! The lists of the machine code (`abi.rs` says how they are made): the same
//! choices as `rythme` (`src/buffer.rs`, `src/value.rs`), so that nothing
//! costs more there than here.
//!
//! What the `unsafe` code relies on: a `Raw` list holds the address of a row
//! made by [`row`], counted by its `refs`; the first `used` places of the row
//! are written; a list is a part of them. A written place changes only when
//! its row has a single list ([`only`]). Nothing here recurses: lists may be
//! nested millions of times.

use std::alloc::{alloc, dealloc, handle_alloc_error, realloc, Layout};
use std::cmp::Ordering;
use std::collections::HashMap;

use rythme::value::{List, Value};

use crate::{abi, count, raw, value, Raw};

/// The start of a row, before its values.
#[repr(C)]
struct Head {
    /// How many lists share it.
    refs: usize,
    used: usize,
    cap: usize,
    /// Made by adding to a list: it will likely grow again.
    grows: usize,
}

const HEAD: usize = std::mem::size_of::<Head>();
const _: () = assert!(HEAD == abi::ELEMENTS as usize && std::mem::size_of::<Raw>() == 16);

/// The first element of a list is before this place of its row.
const STARTS: usize = 1 << 24;

fn layout(cap: usize) -> Layout {
    let size = cap.checked_mul(16).and_then(|n| n.checked_add(HEAD)).expect("a list too large");
    Layout::from_size_align(size, 8).expect("a list too large")
}

pub fn is_list(r: Raw) -> bool {
    r.kind & 0xFF == abi::LIST
}

pub fn len(r: Raw) -> usize {
    (r.kind as u64 >> 32) as usize
}

fn start(r: Raw) -> usize {
    (r.kind as u64 >> 8) as usize & (STARTS - 1)
}

/// The list of the `len` values of the row `head` from `start`.
fn list(head: *mut Head, start: usize, len: usize) -> Raw {
    debug_assert!(start < STARTS);
    let len = u32::try_from(len).expect("a list of more than 4 billion elements");
    Raw { kind: abi::LIST | (start as i64) << 8 | ((u64::from(len) << 32) as i64), bits: head as i64 }
}

fn head(r: Raw) -> *mut Head {
    debug_assert!(is_list(r));
    r.bits as *mut Head
}

/// The place `i` of a row, which has at least as many.
///
/// # Safety
/// `head` was given by `row`, and still counted.
unsafe fn place(head: *mut Head, i: usize) -> *mut Raw {
    head.cast::<u8>().add(HEAD).cast::<Raw>().add(i)
}

/// A new row, empty, for one list.
fn row(cap: usize, grows: bool) -> *mut Head {
    let layout = layout(cap);
    // SAFETY: the layout has a size (the head at least).
    let head = unsafe { alloc(layout) }.cast::<Head>();
    if head.is_null() {
        handle_alloc_error(layout);
    }
    // SAFETY: just allocated, with room for the head.
    unsafe { head.write(Head { refs: 1, used: 0, cap, grows: grows.into() }) };
    count(1);
    head
}

/// Writes a value after the others: the row has room for it, and owns it now.
///
/// # Safety
/// `head` was given by `row`, is still counted, and `used < cap`.
unsafe fn write(head: *mut Head, x: Raw) {
    debug_assert!((*head).used < (*head).cap);
    place(head, (*head).used).write(x);
    (*head).used += 1;
}

/// The same with several values.
///
/// # Safety
/// `head` was given by `row`, is still counted, and has room for `most` more.
unsafe fn fill(head: *mut Head, most: usize, values: impl Iterator<Item = Raw>) {
    debug_assert!((*head).used + most <= (*head).cap);
    let (from, mut n) = (place(head, (*head).used), 0);
    values.take(most).for_each(|x| {
        from.add(n).write(x);
        n += 1;
    });
    (*head).used += n;
}

/// The elements of a list, which must live as long as they are used.
pub fn elements<'a>(r: Raw) -> &'a [Raw] {
    // SAFETY: the elements of a list are written, and nothing changes them
    // while the runtime reads them.
    unsafe { std::slice::from_raw_parts(place(head(r), start(r)), len(r)) }
}

/// A list that owns these values now.
pub fn make(items: impl ExactSizeIterator<Item = Raw>) -> Raw {
    make_of(items.len(), items)
}

/// The same with `n` values at most.
pub fn make_of(n: usize, items: impl Iterator<Item = Raw>) -> Raw {
    let head = row(n, false);
    // SAFETY: a new row, with room for `n` values.
    let used = unsafe {
        fill(head, n, items);
        (*head).used
    };
    list(head, 0, used)
}

/// One more owner of a value.
pub fn dup(r: Raw) -> Raw {
    if is_list(r) {
        // SAFETY: a list still counted.
        unsafe { (*head(r)).refs += 1 };
    } else if r.kind == abi::OBJECT {
        crate::dup_object(r.bits);
    }
    r
}

/// One owner less.
pub fn forget(r: Raw) {
    if !is_list(r) {
        if r.kind == abi::OBJECT {
            crate::drop_object(r.bits);
        }
        return;
    }
    let mut todo = Vec::new();
    let mut next = Some(r);
    while let Some(r) = next {
        let head = head(r);
        // SAFETY: a list still counted, that the caller (or the row freed
        // before) forgets now; nothing reads a row freed by its last list.
        unsafe {
            (*head).refs -= 1;
            if (*head).refs == 0 {
                for i in 0..(*head).used {
                    let x = *place(head, i);
                    if is_list(x) {
                        todo.push(x);
                    } else if x.kind == abi::OBJECT {
                        crate::drop_object(x.bits);
                    }
                }
                let layout = layout((*head).cap);
                if cfg!(debug_assertions) {
                    // (So that reading it again does not look right.)
                    head.cast::<u8>().write_bytes(0xAA, layout.size());
                }
                dealloc(head.cast(), layout);
                count(-1);
            }
        }
        next = todo.pop();
    }
}

/// Does nothing else hold the row of this list?
fn alone(r: Raw) -> bool {
    // SAFETY: a list still counted.
    unsafe { (*head(r)).refs == 1 }
}

/// May one of these values hold the row of `r`? Those with many parts are not
/// looked at in full: they are assumed to.
fn holds(values: &[Raw], r: Raw) -> bool {
    let mut left = 64usize;
    let mut todo = vec![values];
    while let Some(vs) = todo.pop() {
        if !vs.iter().any(|v| is_list(*v)) {
            continue;
        }
        if vs.len() > left {
            return true;
        }
        left -= vs.len();
        for v in vs.iter().filter(|v| is_list(**v)) {
            if v.bits == r.bits {
                return true;
            }
            todo.push(elements(*v));
        }
    }
    false
}

/// May these values be written after those of the list, in its row? Not when
/// they hold this row, which would then hold itself and never be freed.
fn fits(l: Raw, tail: &[Raw]) -> bool {
    // SAFETY: a list still counted.
    let (used, cap) = unsafe { ((*head(l)).used, (*head(l)).cap) };
    used == start(l) + len(l) && cap - used >= tail.len() && (alone(l) || !holds(tail, l))
}

/// The room of a row of `len` values made from this one.
fn room(l: Raw, len: usize) -> usize {
    // SAFETY: a list still counted.
    let grows = unsafe { (*head(l)).grows != 0 && (*head(l)).used == start(l) + self::len(l) };
    if grows {
        len.max(8).saturating_mul(2)
    } else {
        len
    }
}

/// `l + tail`: the caller keeps both.
pub fn concat(l: Raw, tail: &[Raw]) -> Raw {
    let n = len(l) + tail.len();
    if fits(l, tail) {
        let head = head(dup(l));
        // (`tail` may be among the values of this row: not those written now.)
        // SAFETY: the row has room for `tail`.
        unsafe { fill(head, tail.len(), tail.iter().map(|x| dup(*x))) };
        return list(head, start(l), n);
    }
    let new = row(room(l, n), true);
    // SAFETY: a new row, with room for all of them.
    unsafe {
        fill(new, len(l), elements(l).iter().map(|x| dup(*x)));
        fill(new, tail.len(), tail.iter().map(|x| dup(*x)));
    }
    list(new, 0, n)
}

/// `[..l x]`: takes over both.
pub fn append(l: Raw, x: Raw) -> Raw {
    let n = len(l) + 1;
    if fits(l, &[x]) {
        // SAFETY: the row has room for one more.
        unsafe { write(head(l), x) };
        return list(head(l), start(l), n);
    }
    let old = head(l);
    // SAFETY: a list still counted.
    let whole = alone(l) && start(l) == 0 && unsafe { (*old).used } == len(l);
    if whole {
        // Nothing else sees this row: it only needs more room.
        let cap = room(l, n);
        // SAFETY: the row was allocated with this layout, and `cap` is larger.
        let new = unsafe { realloc(old.cast(), layout((*old).cap), layout(cap).size()) }.cast::<Head>();
        if new.is_null() {
            handle_alloc_error(layout(cap));
        }
        // SAFETY: the same row at another address, with more room.
        unsafe {
            (*new).cap = cap;
            (*new).grows = 1;
            write(new, x);
        }
        return list(new, 0, n);
    }
    let new = concat(l, &[x]);
    forget(l);
    forget(x);
    new
}

/// The elements `from..to`, which the list has: the caller keeps `l`.
pub fn slice(l: Raw, from: usize, to: usize) -> Raw {
    debug_assert!(from <= to && to <= len(l));
    let first = start(l) + from;
    if first >= STARTS {
        // (Beyond what 24 bits hold.)
        return make(elements(l)[from..to].iter().map(|x| dup(*x)));
    }
    list(head(dup(l)), first, to - from)
}

/// The place of the element `i` of the list, to change it: the list is copied
/// first when something else holds its row.
///
/// # Safety
/// The place lives until the list changes again, or is forgotten.
pub unsafe fn only(l: &mut Raw, i: usize) -> *mut Raw {
    assert!(i < len(*l));
    if !alone(*l) {
        let new = make(elements(*l).iter().map(|x| dup(*x)));
        forget(std::mem::replace(l, new));
    }
    place(head(*l), start(*l) + i)
}

/// The position that this index names, when the list has it.
pub fn position(l: Raw, i: Raw) -> Option<usize> {
    let n = len(l) as i64;
    let at = if i.bits < 0 { i.bits.checked_add(n)? } else { i.bits };
    (i.kind == abi::INT && (0..n).contains(&at)).then_some(at as usize)
}

/// `a == b`.
pub fn same(a: &[Raw], b: &[Raw]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut todo = vec![(a, b)];
    while let Some((a, b)) = todo.pop() {
        for (x, y) in a.iter().zip(b) {
            let good = match (is_list(*x), is_list(*y)) {
                (true, true) => {
                    todo.push((elements(*x), elements(*y)));
                    len(*x) == len(*y)
                }
                (false, false) if x.kind == abi::INT && y.kind == abi::INT => x.bits == y.bits,
                (false, false) => value(x.kind, x.bits).equals(&value(y.kind, y.bits)),
                _ => false,
            };
            if !good {
                return false;
            }
        }
    }
    true
}

/// The order of two lists; `None`: two of their elements have none.
pub fn compare(a: &[Raw], b: &[Raw]) -> Option<Ordering> {
    // What is left to compare; the innermost ones last.
    let mut todo = vec![(a, b)];
    while let Some((a, b)) = todo.pop() {
        let ([x, xs @ ..], [y, ys @ ..]) = (a, b) else {
            match a.len().cmp(&b.len()) {
                Ordering::Equal => continue,
                o => return Some(o),
            }
        };
        todo.push((xs, ys));
        match (is_list(*x), is_list(*y)) {
            (true, true) => todo.push((elements(*x), elements(*y))),
            (false, false) => match value(x.kind, x.bits).compare(&value(y.kind, y.bits))? {
                Ordering::Equal => {}
                o => return Some(o),
            },
            _ => return None,
        }
    }
    Some(Ordering::Equal)
}

/// Lists from the machine code to `rythme` and back. A list that several
/// others hold is made once, and comes back as the one it was: what is shared
/// stays shared. The values received must live as long as this.
#[derive(Default)]
pub struct Bridge {
    /// From the two words of a list.
    there: HashMap<(i64, i64), List>,
    /// From the place and the length of the elements in `rythme`.
    back: HashMap<(usize, usize), Raw>,
}

impl Bridge {
    /// The same value for `rythme`.
    pub fn value(&mut self, r: Raw) -> Value {
        if !is_list(r) {
            return value(r.kind, r.bits);
        }
        // The lists being made, the innermost one last.
        let mut open: Vec<(Raw, Vec<Value>)> = Vec::new();
        let mut next = Some(r);
        loop {
            if let Some(r) = next.take() {
                match self.there.get(&(r.kind, r.bits)) {
                    Some(l) => match open.last_mut() {
                        Some((_, out)) => out.push(Value::List(l.clone())),
                        None => return Value::List(l.clone()),
                    },
                    None => open.push((r, Vec::with_capacity(len(r)))),
                }
            }
            let (r, out) = open.last_mut().expect("a list being made");
            for x in &elements(*r)[out.len()..] {
                if is_list(*x) {
                    next = Some(*x);
                    break;
                }
                out.push(value(x.kind, x.bits));
            }
            if next.is_some() {
                continue;
            }
            let (r, out) = open.pop().expect("a list being made");
            let l = List::new(out);
            self.back.insert((l.as_slice().as_ptr() as usize, l.len()), r);
            self.there.insert((r.kind, r.bits), l.clone());
            match open.last_mut() {
                Some((_, out)) => out.push(Value::List(l)),
                None => return Value::List(l),
            }
        }
    }

    /// The same value for the machine code, which owns it.
    pub fn raw(&mut self, v: Value) -> Raw {
        let Value::List(l) = v else { return raw(v) };
        let mut open: Vec<(&List, Vec<Raw>)> = Vec::new();
        let mut made = Vec::new();
        let mut next = Some(&l);
        let whole = 'all: loop {
            if let Some(l) = next.take() {
                let known = self.back.get(&(l.as_slice().as_ptr() as usize, l.len()));
                match known {
                    Some(r) => match open.last_mut() {
                        Some((_, out)) => out.push(dup(*r)),
                        None => break 'all dup(*r),
                    },
                    None => open.push((l, Vec::with_capacity(l.len()))),
                }
            }
            let (l, out) = open.last_mut().expect("a list being made");
            for x in &l.as_slice()[out.len()..] {
                if let Value::List(x) = x {
                    next = Some(x);
                    break;
                }
                out.push(raw(x.clone()));
            }
            if next.is_some() {
                continue;
            }
            let (l, out) = open.pop().expect("a list being made");
            let r = make(out.into_iter());
            let Some((_, out)) = open.last_mut() else { break 'all r };
            // (Kept until the end, when another one may hold it too.)
            self.back.insert((l.as_slice().as_ptr() as usize, l.len()), r);
            made.push(l);
            out.push(r);
        };
        for l in made {
            self.back.remove(&(l.as_slice().as_ptr() as usize, l.len()));
        }
        whole
    }
}
