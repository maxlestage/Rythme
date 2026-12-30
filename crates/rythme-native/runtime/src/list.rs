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

/// The start of a row. In the row of a list, `of` is a `layout` and whether it
/// was made by adding to it (it will likely grow again), 32 bits each, and
/// the address of the values follows ([`ListHead`]); after the others, their
/// values.
#[repr(C)]
struct Head {
    /// How many values share it.
    refs: usize,
    used: usize,
    cap: usize,
    /// For a record, a `Shape`, that the row owns; for a variant, the number
    /// of its constructor.
    of: usize,
}

/// The start of the row of a list.
///
/// A list of whole numbers only, of Floats only or of Bools only is compact:
/// `layout` is their kind, and each one takes 8 bytes, or 1. The others have
/// `WIDE` ones. A compact row never becomes another compact one, but it may
/// become wide at any time ([`widen`]): what reads its values looks at `layout`
/// each time ([`at`]).
#[repr(C)]
struct ListHead {
    refs: usize,
    used: usize,
    cap: usize,
    layout: u32,
    grows: u32,
    /// Just after this, or in a block of its own when the row became wide.
    data: *mut u8,
}

const HEAD: usize = std::mem::size_of::<Head>();
const LIST_HEAD: usize = std::mem::size_of::<ListHead>();
const WIDE: i64 = abi::NOTHING;
const _: () = assert!(HEAD == abi::ELEMENTS as usize && std::mem::size_of::<Raw>() == 16 && LIST_HEAD == 40);
const _: () = assert!(std::mem::offset_of!(ListHead, layout) == abi::LAYOUT as usize);
const _: () = assert!(std::mem::offset_of!(ListHead, data) == abi::DATA as usize);

/// The first element of a list is before this place of its row.
const STARTS: usize = 1 << 24;

/// Lists this short stay wide: a pair, a point...
const SHORT: usize = 4;

/// The bytes of a value in a row of this layout.
fn size(layout: i64) -> usize {
    match layout {
        WIDE => 16,
        abi::BOOL => 1,
        _ => 8,
    }
}

fn is_compact(kind: i64) -> bool {
    matches!(kind, abi::BOOL | abi::INT | abi::FLOAT)
}

fn bytes(head: usize, cap: usize, size: usize) -> Layout {
    let size = cap.checked_mul(size).and_then(|n| n.checked_add(head)).expect("a list too large");
    Layout::from_size_align(size, 8).expect("a list too large")
}

fn layout(cap: usize) -> Layout {
    bytes(HEAD, cap, 16)
}

fn allocated(layout: Layout) -> *mut u8 {
    // SAFETY: every layout of this file has a size (a head at least).
    let at = unsafe { alloc(layout) };
    if at.is_null() {
        handle_alloc_error(layout);
    }
    at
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

/// The place `i` of a row that is not the one of a list, which has at least as many.
///
/// # Safety
/// `head` was given by `row`, and still counted.
unsafe fn place(head: *mut Head, i: usize) -> *mut Raw {
    head.cast::<u8>().add(HEAD).cast::<Raw>().add(i)
}

/// A new row, empty, for one owner.
fn row(cap: usize, of: usize) -> *mut Head {
    let head = allocated(layout(cap)).cast::<Head>();
    // SAFETY: just allocated, with room for the head.
    unsafe { head.write(Head { refs: 1, used: 0, cap, of }) };
    count(1);
    head
}

/// Writes these values, `most` at most, after the others of a row that is not
/// the one of a list.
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

// ----- the row of a list ---------------------------------------------------

/// The row of a list, still counted.
#[derive(Clone, Copy, PartialEq)]
struct Row(*mut ListHead);

impl Row {
    /// A new row, empty, for one owner.
    fn new(cap: usize, layout: i64) -> Row {
        let head = allocated(bytes(LIST_HEAD, cap, size(layout))).cast::<ListHead>();
        // SAFETY: just allocated, with room for the head and `cap` values.
        unsafe {
            let data = head.cast::<u8>().add(LIST_HEAD);
            head.write(ListHead { refs: 1, used: 0, cap, layout: layout as u32, grows: 0, data });
        }
        count(1);
        Row(head)
    }

    fn of(l: Raw) -> Row {
        debug_assert!(is_list(l));
        Row(l.bits as *mut ListHead)
    }

    fn head(&self) -> &ListHead {
        // SAFETY: a row still counted; nothing keeps this while it changes.
        unsafe { &*self.0 }
    }

    fn layout(self) -> i64 {
        self.head().layout.into()
    }

    /// Are the values just after the head?
    fn near(self) -> bool {
        self.head().data.addr() == self.0.addr() + LIST_HEAD
    }

    /// The value `i`, which is written.
    #[inline(always)]
    fn at(self, i: usize) -> Raw {
        let (head, layout) = (self.head(), self.layout());
        debug_assert!(i < head.used);
        // SAFETY: the values before `used` are written, as `layout` says.
        unsafe {
            match layout {
                WIDE => head.data.cast::<Raw>().add(i).read(),
                abi::BOOL => Raw { kind: layout, bits: head.data.add(i).read().into() },
                _ => Raw { kind: layout, bits: head.data.cast::<i64>().add(i).read() },
            }
        }
    }

    /// Writes the value `i`, which this row can hold as it is.
    ///
    /// # Safety
    /// `i < cap`, and nothing reads this place now.
    unsafe fn set(self, i: usize, x: Raw) {
        let data = self.head().data;
        debug_assert!(i < self.head().cap && (self.layout() == WIDE || x.kind == self.layout()));
        match self.layout() {
            WIDE => data.cast::<Raw>().add(i).write(x),
            abi::BOOL => data.add(i).write(x.bits as u8),
            _ => data.cast::<i64>().add(i).write(x.bits),
        }
    }

    /// Writes a value after the others: the row owns it now, and may become wide.
    ///
    /// # Safety
    /// `used < cap`.
    unsafe fn write(self, x: Raw) {
        let used = self.head().used;
        debug_assert!(used < self.head().cap);
        if self.layout() != WIDE && x.kind != self.layout() {
            self.widen();
        }
        self.set(used, x);
        (*self.0).used = used + 1;
    }

    /// The same with several values, `most` at most.
    ///
    /// # Safety
    /// There is room for `most` more.
    unsafe fn fill(self, most: usize, values: impl Iterator<Item = Raw>) {
        debug_assert!(self.head().used + most <= self.head().cap);
        let mut values = values.take(most);
        let layout = self.layout();
        if layout != WIDE {
            // (`self` is only read again after the last one.)
            let (from, mut n) = (self.head().used, 0);
            let data = self.head().data;
            let other = values.find(|x| {
                if x.kind != layout {
                    return true;
                }
                match layout {
                    abi::BOOL => data.add(from + n).write(x.bits as u8),
                    _ => data.cast::<i64>().add(from + n).write(x.bits),
                }
                n += 1;
                false
            });
            (*self.0).used = from + n;
            let Some(other) = other else { return };
            self.write(other);
        }
        let (from, mut n) = (self.head().data.cast::<Raw>().add(self.head().used), 0);
        values.for_each(|x| {
            from.add(n).write(x);
            n += 1;
        });
        (*self.0).used += n;
    }

    /// Makes the row wide, where it is: the lists that share it see nothing.
    #[cold]
    fn widen(self) {
        let head = self.head();
        let (cap, used, old) = (head.cap, head.used, self.block());
        let new = allocated(bytes(8, cap, 16));
        // SAFETY: a new block, with room for 8 bytes and `cap` values. (Those
        // of the row stay where they were, unused: its own block does not move,
        // and is freed with it, as large as it was made.)
        unsafe {
            new.cast::<usize>().write(old.size());
            let to = new.add(8).cast::<Raw>();
            (0..used).for_each(|i| to.add(i).write(self.at(i)));
            (*self.0).data = new.add(8);
            (*self.0).layout = WIDE as u32;
        }
    }

    /// The block of the head.
    fn block(self) -> Layout {
        let head = self.head();
        if self.near() {
            return bytes(LIST_HEAD, head.cap, size(self.layout()));
        }
        // SAFETY: `widen` wrote it.
        let size = unsafe { head.data.sub(8).cast::<usize>().read() };
        Layout::from_size_align(size, 8).expect("a layout made before")
    }

    /// The same row with more room, maybe at another address.
    ///
    /// # Safety
    /// A single value holds the row, and `cap` is larger than its room.
    unsafe fn grown(self, cap: usize) -> Row {
        let bigger = |at: *mut u8, old: Layout, new: Layout| {
            let new_at = realloc(at, old, new.size());
            if new_at.is_null() {
                handle_alloc_error(new);
            }
            new_at
        };
        let new = if self.near() {
            let new = bigger(self.0.cast(), self.block(), bytes(LIST_HEAD, cap, size(self.layout())));
            let new = new.cast::<ListHead>();
            (*new).data = new.cast::<u8>().add(LIST_HEAD);
            Row(new)
        } else {
            let old = self.head().data.sub(8);
            (*self.0).data = bigger(old, bytes(8, self.head().cap, 16), bytes(8, cap, 16)).add(8);
            self
        };
        (*new.0).cap = cap;
        new
    }

    /// Frees the row, whose values are owned by others now, or not counted.
    ///
    /// # Safety
    /// Nothing reads it again.
    unsafe fn free(self) {
        let block = self.block();
        if !self.near() {
            dealloc(self.head().data.sub(8), bytes(8, self.head().cap, 16));
        }
        if cfg!(debug_assertions) {
            // (So that reading it again does not look right.)
            self.0.cast::<u8>().write_bytes(0xAA, block.size());
        }
        dealloc(self.0.cast(), block);
        count(-1);
    }

    /// The list of its `len` values from `start`.
    fn list(self, start: usize, len: usize) -> Raw {
        list(self.0.cast(), start, len)
    }
}

/// The elements of a list, or the parts of another row, which must live as long
/// as they are used. A compact list becomes wide: for what is often used, see
/// [`all`].
pub fn elements<'a>(r: Raw) -> &'a [Raw] {
    if is_list(r) {
        let row = Row::of(r);
        if row.layout() != WIDE {
            row.widen();
        }
        // SAFETY: the elements of a list are written, and nothing changes them
        // while the runtime reads them (a wide row stays wide).
        return unsafe { std::slice::from_raw_parts(row.head().data.cast::<Raw>().add(start(r)), len(r)) };
    }
    // SAFETY: the same.
    unsafe { std::slice::from_raw_parts(place(head(r), 0), len(r)) }
}

/// The element `i` of a list, or the part of another row, which has it.
#[inline(always)]
pub fn at(r: Raw, i: usize) -> Raw {
    assert!(i < len(r));
    match is_list(r) {
        true => Row::of(r).at(start(r) + i),
        // SAFETY: the parts of a row are written.
        false => unsafe { place(head(r), i).read() },
    }
}

/// The elements of a list, or the parts of another row, one by one: the list
/// stays compact, and may become wide meanwhile. It must live as long as this.
#[derive(Clone, Copy)]
pub struct All {
    of: Raw,
    from: usize,
    to: usize,
}

pub fn all(r: Raw) -> All {
    All { of: r, from: 0, to: len(r) }
}

impl All {
    pub fn at(&self, i: usize) -> Raw {
        assert!(i < self.len());
        at(self.of, self.from + i)
    }

    /// Those from `from` to `to`.
    pub fn part(&self, from: usize, to: usize) -> All {
        assert!(from <= to && to <= self.len());
        All { of: self.of, from: self.from + from, to: self.from + to }
    }

    pub fn first(&self) -> Option<Raw> {
        { *self }.next()
    }
}

impl Iterator for All {
    type Item = Raw;

    #[inline(always)]
    fn next(&mut self) -> Option<Raw> {
        if self.from == self.to {
            return None;
        }
        self.from += 1;
        Some(at(self.of, self.from - 1))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.to - self.from, Some(self.to - self.from))
    }
}

impl DoubleEndedIterator for All {
    fn next_back(&mut self) -> Option<Raw> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        Some(at(self.of, self.to))
    }
}

impl ExactSizeIterator for All {}

/// Its elements, all whole numbers, all Floats or all Bools (which nothing reads
/// together).
pub enum Numbers<'a> {
    Ints(&'a [i64]),
    Floats(&'a [f64]),
    Bools,
}

/// The elements of a compact list, which must live, and stay compact, as long
/// as they are used: only where nothing else runs.
pub fn numbers<'a>(l: Raw) -> Option<Numbers<'a>> {
    if !is_list(l) {
        return None;
    }
    let row = Row::of(l);
    let (data, start, len) = (row.head().data, start(l), len(l));
    // SAFETY: the elements of a list are written, as `layout` says, and nothing
    // changes them while the runtime reads them. (Every bit pattern is a Float.)
    unsafe {
        Some(match row.layout() {
            abi::INT => Numbers::Ints(std::slice::from_raw_parts(data.cast::<i64>().add(start), len)),
            abi::FLOAT => Numbers::Floats(std::slice::from_raw_parts(data.cast::<f64>().add(start), len)),
            abi::BOOL => Numbers::Bools,
            _ => return None,
        })
    }
}

/// A list that owns these values now.
pub fn make(items: impl ExactSizeIterator<Item = Raw>) -> Raw {
    make_of(items.len(), items)
}

/// A list of Floats.
pub fn floats(xs: &[f64]) -> Raw {
    make(xs.iter().map(|x| Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 }))
}

/// The same with `n` values at most.
pub fn make_of(n: usize, items: impl Iterator<Item = Raw>) -> Raw {
    let mut items = items.take(n).peekable();
    let layout = items.peek().map_or(WIDE, |x| x.kind);
    let row = Row::new(n, if n > SHORT && is_compact(layout) { layout } else { WIDE });
    // SAFETY: a new row, with room for `n` values.
    unsafe { row.fill(n, items) };
    row.list(0, row.head().used)
}

/// The list of `n` times `x`, which is neither counted nor made of others.
pub fn repeated(x: Raw, n: usize) -> Raw {
    if n <= SHORT || !is_compact(x.kind) {
        return make(std::iter::repeat_n(x, n));
    }
    let row = Row::new(n, x.kind);
    // SAFETY: a new row, with room for `n` numbers or Bools.
    unsafe {
        let data = row.head().data;
        match x.kind {
            abi::BOOL => data.write_bytes(x.bits as u8, n),
            _ => (0..n).for_each(|i| data.cast::<i64>().add(i).write(x.bits)),
        }
        (*row.0).used = n;
    }
    row.list(0, n)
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
        if (*head).refs > 0 {
            return;
        }
        let mut part = |x: Raw| {
            if is_row(x) && !alone(x) {
                (*self::head(x)).refs -= 1;
            } else if is_made(x) {
                todo.push(x);
            } else if x.kind == abi::OBJECT {
                crate::drop_object(x.bits);
            }
        };
        if is_list(r) {
            let row = Row::of(r);
            if row.layout() == WIDE {
                (0..(*head).used).for_each(|i| part(row.at(i)));
            }
            return row.free();
        }
        (0..(*head).used).for_each(|i| part(*place(head, i)));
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

/// Values that follow a list: some, or those of another one.
#[derive(Clone, Copy)]
pub enum Tail<'a> {
    These(&'a [Raw]),
    List(Raw),
}

impl<'a> Tail<'a> {
    fn len(&self) -> usize {
        match self {
            Tail::These(xs) => xs.len(),
            Tail::List(l) => self::len(*l),
        }
    }

    fn at(&self, i: usize) -> Raw {
        match self {
            Tail::These(xs) => xs[i],
            Tail::List(l) => at(*l, i),
        }
    }

    fn all(self) -> impl Iterator<Item = Raw> + use<'a> {
        (0..self.len()).map(move |i| self.at(i))
    }

    /// May one of them hold the row of `r`? Those with many parts are not
    /// looked at in full, nor are dicts and sets: they are assumed to.
    fn holds(self, r: Raw) -> bool {
        let mut left = 64usize;
        let mut todo = vec![self];
        while let Some(vs) = todo.pop() {
            if matches!(vs, Tail::List(l) if is_list(l) && Row::of(l).layout() != WIDE) || !vs.all().any(is_made) {
                continue;
            }
            if vs.len() > left {
                return true;
            }
            left -= vs.len();
            for v in vs.all().filter(|v| is_made(*v)) {
                if v.bits == r.bits || !is_row(v) {
                    return true;
                }
                todo.push(Tail::List(v));
            }
        }
        false
    }
}

/// May these values be written after those of the list, in its row? Not when
/// they hold this row, which would then hold itself and never be freed.
fn fits(l: Raw, tail: Tail) -> bool {
    let row = Row::of(l);
    let (used, cap) = (row.head().used, row.head().cap);
    used == start(l) + len(l) && cap - used >= tail.len() && (alone(l) || !tail.holds(l))
}

/// The room of a row of `len` values made from this one.
fn room(l: Raw, len: usize) -> usize {
    let row = Row::of(l);
    if row.head().grows != 0 && row.head().used == start(l) + self::len(l) {
        len.max(8).saturating_mul(2)
    } else {
        len
    }
}

/// The layout of a new row for the elements of `l`, then `next` and maybe
/// others. (A long wide list is not looked at again.)
fn layout_for(l: Raw, next: Raw, room: usize) -> i64 {
    let (row, n) = (Row::of(l), len(l));
    let layout = if n > 0 { at(l, 0).kind } else { next.kind };
    let looked_at = row.layout() != WIDE || n <= 2 * SHORT && all(l).all(|x| x.kind == layout);
    let good = room > SHORT && looked_at && next.kind == layout && is_compact(layout);
    if good {
        layout
    } else {
        WIDE
    }
}

/// `l` followed by these values: the caller keeps both.
pub fn concat(l: Raw, tail: Tail) -> Raw {
    let n = len(l) + tail.len();
    if tail.len() == 0 {
        return dup(l);
    }
    if fits(l, tail) {
        let row = Row::of(dup(l));
        // (`tail` may be among the values of this row: not those written now.)
        // SAFETY: the row has room for `tail`.
        unsafe { row.fill(tail.len(), tail.all().map(dup)) };
        return row.list(start(l), n);
    }
    let cap = room(l, n);
    let new = Row::new(cap, layout_for(l, tail.at(0), cap));
    // SAFETY: a new row, with room for all of them.
    unsafe {
        new.fill(len(l), all(l).map(dup));
        new.fill(tail.len(), tail.all().map(dup));
        (*new.0).grows = 1;
    }
    new.list(0, n)
}

/// `[..l x]`: takes over both.
pub fn append(l: Raw, x: Raw) -> Raw {
    let n = len(l) + 1;
    let row = Row::of(l);
    if fits(l, Tail::These(&[x])) {
        // SAFETY: the row has room for one more.
        unsafe { row.write(x) };
        return row.list(start(l), n);
    }
    let whole = alone(l) && start(l) == 0 && row.head().used == len(l);
    let cap = room(l, n);
    if whole && (row.layout() != WIDE || layout_for(l, x, cap) == WIDE) {
        // Nothing else sees this row: it only needs more room.
        // SAFETY: nothing else holds the row, and `cap` is larger.
        let new = unsafe { row.grown(cap) };
        // SAFETY: the same row, with more room.
        unsafe {
            (*new.0).grows = 1;
            new.write(x);
        }
        return new.list(0, n);
    }
    let new = concat(l, Tail::These(&[x]));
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
        return make(all(l).part(from, to).map(dup));
    }
    list(head(dup(l)), first, to - from)
}

/// Another owner of its own row for this list, this record or this variant,
/// which something else holds: it is copied.
fn alone_now(l: &mut Raw) {
    if !alone(*l) {
        let items = all(*l).map(dup);
        let new = match l.kind & 0xFF {
            abi::LIST => make(items),
            abi::RECORD => record(shape_too(*l), items),
            _ => variant(of(*l), items),
        };
        forget(std::mem::replace(l, new));
    }
}

/// Puts `x` at the place `i` of a list, a record or a variant, which is copied
/// first when something else holds its row: gives the old value.
pub fn replace(l: &mut Raw, i: usize, x: Raw) -> Raw {
    assert!(i < len(*l));
    alone_now(l);
    if !is_list(*l) {
        // SAFETY: a part of the row, that only this value holds.
        return unsafe { place(head(*l), i).replace(x) };
    }
    let (row, i) = (Row::of(*l), start(*l) + i);
    if row.layout() != WIDE && x.kind != row.layout() {
        row.widen();
    }
    let old = row.at(i);
    // SAFETY: the same, and the row can hold `x`.
    unsafe { row.set(i, x) };
    old
}

/// The value at the place `i`, which leaves it until `replace` brings another
/// one there. (Where nothing is counted, it only stays.)
pub fn leave(l: &mut Raw, i: usize) -> Raw {
    if is_list(*l) && Row::of(*l).layout() != WIDE {
        return at(*l, i);
    }
    replace(l, i, map::UNIT)
}

/// This record with these values at these places: takes over all of them.
pub fn with_at(mut r: Raw, places: &[usize], values: &[Raw]) -> Raw {
    if places.is_empty() {
        return r;
    }
    alone_now(&mut r);
    for (i, x) in places.iter().zip(values) {
        assert!(*i < len(r));
        // SAFETY: the record has this place, and its row is only its own.
        let old = unsafe { place(head(r), *i).replace(*x) };
        if old.kind == abi::OBJECT || is_made(old) {
            forget(old);
        }
    }
    r
}

/// This record with `x` in its field `name`: takes over both.
pub fn with(mut r: Raw, name: &str, x: Raw) -> Raw {
    if let Some(i) = shape(r).position(name) {
        forget(replace(&mut r, i, x));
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
            let block = layout(cap);
            new = realloc(new.cast(), layout((*new).cap), block.size()).cast::<Head>();
            if new.is_null() {
                handle_alloc_error(block);
            }
            (*new).cap = cap;
        }
        let mut names = Rc::from_raw((*new).of as *const Shape);
        Rc::make_mut(&mut names).push(Rc::from(name));
        (*new).of = Rc::into_raw(names) as usize;
        fill(new, 1, std::iter::once(x));
    }
    Raw { kind: abi::RECORD | (n as i64 + 1) << 32, bits: new as i64 }
}

/// The position that this index names, when the list has it.
pub fn position(l: Raw, i: Raw) -> Option<usize> {
    let n = len(l) as i64;
    let at = if i.bits < 0 { i.bits.checked_add(n)? } else { i.bits };
    (i.kind == abi::INT && (0..n).contains(&at)).then_some(at as usize)
}
