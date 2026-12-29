//! The lists, the records and the values of types of the machine code
//! (`abi.rs` says how they are made): the same choices as `rythme`
//! (`src/buffer.rs`, `src/value.rs`), so that nothing costs more there than here.
//!
//! What the `unsafe` code relies on: a `Raw` list, record or variant holds the
//! address of a row made by [`row`], counted by its `refs`; the first `used`
//! places of the row are written; a list is a part of them, the others are
//! the whole row. A written place changes only when its row has a single
//! owner ([`only`]). Nothing here recurses: values may be nested millions of
//! times.

use std::alloc::{alloc, dealloc, handle_alloc_error, realloc, Layout};
use std::rc::Rc;

use rythme::value::Shape;

use crate::{abi, count, map, Raw};

/// The start of a row, before its values.
#[repr(C)]
struct Head {
    /// How many lists share it.
    refs: usize,
    used: usize,
    cap: usize,
    /// In the row of a list: made by adding to it, it will likely grow again.
    /// For a record, a `Shape`, that the row owns; for a variant, the number
    /// of its constructor.
    of: usize,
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

/// A list, a record, a variant or a function.
pub fn is_row(r: Raw) -> bool {
    matches!(r.kind & 0xFF, abi::LIST | abi::RECORD | abi::VARIANT | abi::FUNCTION)
}

/// Made of other values, maybe: what the machine code never copies.
pub fn is_made(r: Raw) -> bool {
    r.kind & 0xFF >= abi::LIST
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
    debug_assert!(is_row(r));
    r.bits as *mut Head
}

/// The place `i` of a row, which has at least as many.
///
/// # Safety
/// `head` was given by `row`, and still counted.
unsafe fn place(head: *mut Head, i: usize) -> *mut Raw {
    head.cast::<u8>().add(HEAD).cast::<Raw>().add(i)
}

/// A new row, empty, for one owner.
fn row(cap: usize, of: usize) -> *mut Head {
    let layout = layout(cap);
    // SAFETY: the layout has a size (the head at least).
    let head = unsafe { alloc(layout) }.cast::<Head>();
    if head.is_null() {
        handle_alloc_error(layout);
    }
    // SAFETY: just allocated, with room for the head.
    unsafe { head.write(Head { refs: 1, used: 0, cap, of }) };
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
    let head = row(n, 0);
    // SAFETY: a new row, with room for `n` values.
    let used = unsafe {
        fill(head, n, items);
        (*head).used
    };
    list(head, 0, used)
}

/// A record with these fields, or a value of a `type`: owns the values now.
fn whole(tag: i64, of: usize, n: usize, items: impl Iterator<Item = Raw>) -> Raw {
    let head = row(n, of);
    // SAFETY: a new row, with room for `n` values.
    unsafe {
        fill(head, n, items);
        debug_assert_eq!((*head).used, n);
    }
    Raw { kind: tag | (n as i64) << 32, bits: head as i64 }
}

pub fn record(shape: Rc<Shape>, items: impl Iterator<Item = Raw>) -> Raw {
    let n = shape.len();
    whole(abi::RECORD, Rc::into_raw(shape) as usize, n, items)
}

pub fn variant(ctor: i64, items: impl ExactSizeIterator<Item = Raw>) -> Raw {
    whole(abi::VARIANT, ctor as usize, items.len(), items)
}

/// A function, with the values it takes from around it.
pub fn function(number: i64, items: impl ExactSizeIterator<Item = Raw>) -> Raw {
    whole(abi::FUNCTION, number as usize, items.len(), items)
}

/// The function whose row is at this address.
pub fn function_at(bits: i64) -> Raw {
    // SAFETY: the address of a row still counted (see `calls.rs`).
    let n = unsafe { (*(bits as *const Head)).used };
    Raw { kind: abi::FUNCTION | (n as i64) << 32, bits }
}

/// The fourth word of the row of a record, of a variant or of a function.
pub fn of(r: Raw) -> i64 {
    debug_assert!(is_row(r) && !is_list(r));
    // SAFETY: a row still counted.
    unsafe { (*head(r)).of as i64 }
}

/// The names of the fields of a record, which must live as long as they are used.
pub fn shape<'a>(r: Raw) -> &'a Shape {
    debug_assert_eq!(r.kind & 0xFF, abi::RECORD);
    // SAFETY: the address of a `Shape` that the row of this record owns.
    unsafe { &*(of(r) as *const Shape) }
}

/// The same, as one more owner.
pub fn shape_too(r: Raw) -> Rc<Shape> {
    let shape = std::ptr::from_ref(shape(r));
    // SAFETY: the address was given by `Rc::into_raw`, and is still counted.
    unsafe {
        Rc::increment_strong_count(shape);
        Rc::from_raw(shape)
    }
}

/// One more owner of a value.
pub fn dup(r: Raw) -> Raw {
    if is_row(r) {
        // SAFETY: a row still counted.
        unsafe { (*head(r)).refs += 1 };
    } else if r.kind == abi::OBJECT {
        crate::dup_object(r.bits);
    } else if is_made(r) {
        map::dup(r);
    }
    r
}

/// One owner less.
pub fn forget(r: Raw) {
    if !is_made(r) {
        if r.kind == abi::OBJECT {
            crate::drop_object(r.bits);
        }
        return;
    }
    let mut todo = Vec::new();
    let mut next = Some(r);
    while let Some(r) = next {
        if is_row(r) {
            forget_row(r, &mut todo);
        } else {
            map::forget(r, &mut todo);
        }
        next = todo.pop();
    }
}

/// The same for a row; what it held and is made of others goes to `todo`.
fn forget_row(r: Raw, todo: &mut Vec<Raw>) {
    let head = head(r);
    // SAFETY: a row still counted, that the caller (or the row freed
    // before) forgets now; nothing reads a row freed by its last owner.
    unsafe {
        (*head).refs -= 1;
        if (*head).refs == 0 {
            for i in 0..(*head).used {
                let x = *place(head, i);
                if is_row(x) && !alone(x) {
                    (*self::head(x)).refs -= 1;
                } else if is_made(x) {
                    todo.push(x);
                } else if x.kind == abi::OBJECT {
                    crate::drop_object(x.bits);
                }
            }
            if r.kind & 0xFF == abi::RECORD {
                drop(Rc::from_raw((*head).of as *const Shape));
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
}

/// Is this value one that only one other holds? (Dicts and sets, functions:
/// it is not known.)
pub fn is_alone(r: Raw) -> bool {
    matches!(r.kind & 0xFF, abi::LIST | abi::RECORD | abi::VARIANT) && alone(r)
}

/// Does nothing else hold this row?
fn alone(r: Raw) -> bool {
    // SAFETY: a list still counted.
    unsafe { (*head(r)).refs == 1 }
}

/// May one of these values hold the row of `r`? Those with many parts are not
/// looked at in full, nor are dicts and sets: they are assumed to.
fn holds(values: &[Raw], r: Raw) -> bool {
    let mut left = 64usize;
    let mut todo = vec![values];
    while let Some(vs) = todo.pop() {
        if !vs.iter().any(|v| is_made(*v)) {
            continue;
        }
        if vs.len() > left {
            return true;
        }
        left -= vs.len();
        for v in vs.iter().filter(|v| is_made(**v)) {
            if v.bits == r.bits || !is_row(*v) {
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
    let grows = unsafe { (*head(l)).of != 0 && (*head(l)).used == start(l) + self::len(l) };
    if grows {
        len.max(8).saturating_mul(2)
    } else {
        len
    }
}

/// The same row with more room, maybe at another address.
///
/// # Safety
/// `old` was given by `row`, a single value holds it, and `cap` is larger than its room.
unsafe fn grown(old: *mut Head, cap: usize) -> *mut Head {
    let new = realloc(old.cast(), layout((*old).cap), layout(cap).size()).cast::<Head>();
    if new.is_null() {
        handle_alloc_error(layout(cap));
    }
    (*new).cap = cap;
    new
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
    let new = row(room(l, n), 1);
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
        // SAFETY: nothing else holds the row, and `cap` is larger.
        let new = unsafe { grown(old, cap) };
        // SAFETY: the same row at another address, with more room.
        unsafe {
            (*new).of = 1;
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

/// The place of the element `i` of a list, a record or a variant, to change
/// it: it is copied first when something else holds its row.
///
/// # Safety
/// The place lives until the value changes again, or is forgotten.
pub unsafe fn only(l: &mut Raw, i: usize) -> *mut Raw {
    assert!(i < len(*l));
    if !alone(*l) {
        let items = elements(*l).iter().map(|x| dup(*x));
        let new = match l.kind & 0xFF {
            abi::LIST => make(items),
            abi::RECORD => record(shape_too(*l), items),
            _ => variant(of(*l), items),
        };
        forget(std::mem::replace(l, new));
    }
    place(head(*l), start(*l) + i)
}

/// This record with these values at these places: takes over all of them.
pub fn with_at(mut r: Raw, places: &[usize], values: &[Raw]) -> Raw {
    if places.is_empty() {
        return r;
    }
    // SAFETY: the record has these places, and its row is only its own after
    // the call; nothing else touches it before the end.
    unsafe {
        only(&mut r, 0);
        for (i, x) in places.iter().zip(values) {
            let old = place(head(r), *i).replace(*x);
            if old.kind == abi::OBJECT || is_made(old) {
                forget(old);
            }
        }
    }
    r
}

/// This record with `x` in its field `name`: takes over both.
pub fn with(mut r: Raw, name: &str, x: Raw) -> Raw {
    if let Some(i) = shape(r).position(name) {
        // SAFETY: the place is used at once.
        forget(unsafe { only(&mut r, i).replace(x) });
        return r;
    }
    let n = len(r);
    if !alone(r) {
        let mut names = (*shape_too(r)).clone();
        names.push(Rc::from(name));
        let new = record(Rc::new(names), elements(r).iter().map(|x| dup(*x)).chain([x]));
        forget(r);
        return new;
    }
    // Nothing else sees this row: it only needs more room, sometimes.
    let mut new = head(r);
    // SAFETY: the row was allocated with this layout, and `cap` is larger; its
    // `Shape` leaves it, then comes back.
    unsafe {
        if (*new).used == (*new).cap {
            let cap = (2 * n).max(4);
            new = grown(new, cap);
        }
        let mut names = Rc::from_raw((*new).of as *const Shape);
        Rc::make_mut(&mut names).push(Rc::from(name));
        (*new).of = Rc::into_raw(names) as usize;
        write(new, x);
    }
    Raw { kind: abi::RECORD | (n as i64 + 1) << 32, bits: new as i64 }
}

/// The position that this index names, when the list has it.
pub fn position(l: Raw, i: Raw) -> Option<usize> {
    let n = len(l) as i64;
    let at = if i.bits < 0 { i.bits.checked_add(n)? } else { i.bits };
    (i.kind == abi::INT && (0..n).contains(&at)).then_some(at as usize)
}
