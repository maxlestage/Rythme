//! The dicts and the sets of the machine code: the trees of `rythme`
//! (`crates/rythme-vm/src/dict.rs`), which hold values of the machine code.
//!
//! What the `unsafe` code relies on: the second word of a dict or of a set is
//! an address given by [`make`], counted by its `Rc`.

use std::cmp::Ordering;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use rythme::dict::{Item, Map};

use crate::{abi, count, list, order, Raw};

/// A value that the tree owns.
#[repr(transparent)]
pub struct Own(Raw);

/// These values, still owned there.
pub fn raws(all: &[Own]) -> &[Raw] {
    // SAFETY: an `Own` is a `Raw` and nothing else.
    unsafe { std::slice::from_raw_parts(all.as_ptr().cast(), all.len()) }
}

impl Own {
    pub fn new(r: Raw) -> Own {
        Own(r)
    }

    /// Another owner of the same value.
    pub fn of(r: Raw) -> Own {
        Own(list::dup(r))
    }

    /// The value, still owned here.
    pub fn raw(&self) -> Raw {
        self.0
    }

    /// The value, and its owner is the caller now.
    pub fn take(self) -> Raw {
        ManuallyDrop::new(self).0
    }
}

impl Clone for Own {
    fn clone(&self) -> Own {
        Own::of(self.0)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        list::forget(self.0);
    }
}

impl Item for Own {
    fn order(&self, other: &Own) -> Ordering {
        order::keys(self.0, other.0)
    }

    #[inline]
    fn mark(&self) -> u64 {
        order::mark(self.0)
    }

    fn holds_others(&self) -> bool {
        list::is_made(self.0)
    }

    fn free(parts: &mut Vec<Own>) {
        // (`forget` empties the maps itself: only what a removed node held
        // comes here, never nested.)
        parts.clear();
    }
}

pub type Tree = Map<Own>;

fn is_set(r: Raw) -> bool {
    r.kind == abi::SET
}

/// Is it a dict, or a set?
pub fn is(r: Raw) -> bool {
    matches!(r.kind, abi::DICT | abi::SET)
}

pub fn make(tree: Tree, set: bool) -> Raw {
    count(1);
    Raw { kind: if set { abi::SET } else { abi::DICT }, bits: Rc::into_raw(Rc::new(tree)) as i64 }
}

/// The tree of a dict or of a set, which must live as long as it is used.
pub fn tree<'a>(r: Raw) -> &'a Tree {
    debug_assert!(is(r));
    // SAFETY: an address given by `make`, still counted.
    unsafe { &*(r.bits as *const Tree) }
}

/// Does nothing else hold this dict or this set?
pub fn is_alone(r: Raw) -> bool {
    debug_assert!(is(r));
    // SAFETY: an address given by `make`, still counted; the `Rc` is only looked at.
    let tree = ManuallyDrop::new(unsafe { Rc::from_raw(r.bits as *const Tree) });
    Rc::strong_count(&tree) == 1
}

pub fn dup(r: Raw) {
    debug_assert!(is(r));
    // SAFETY: an address given by `make`, still counted.
    unsafe { Rc::increment_strong_count(r.bits as *const Tree) };
}

/// One owner less; after the last one, what it held goes to `todo`, to be
/// forgotten by the caller: nothing here recurses.
pub fn forget(r: Raw, todo: &mut Vec<Raw>) {
    debug_assert!(is(r));
    // SAFETY: an address given by `make`; the caller forgets it now.
    let tree = unsafe { Rc::from_raw(r.bits as *const Tree) };
    if let Ok(mut tree) = Rc::try_unwrap(tree) {
        count(-1);
        let mut parts = Vec::new();
        tree.dismantle(&mut parts);
        todo.extend(parts.into_iter().map(Own::take));
    }
}

/// This dict or this set, changed by `f`: where it is when nothing else holds
/// it, else a copy (which shares almost everything). Takes it over.
pub fn change(r: Raw, f: impl FnOnce(&mut Tree)) -> Raw {
    debug_assert!(is(r));
    // SAFETY: an address given by `make`; its owner is this `Rc` now.
    let mut tree = unsafe { Rc::from_raw(r.bits as *const Tree) };
    if Rc::strong_count(&tree) > 1 {
        count(1);
    }
    f(Rc::make_mut(&mut tree));
    Raw { kind: r.kind, bits: Rc::into_raw(tree) as i64 }
}

/// Can this value be a key? Not when it has a function or `nan` in it.
#[inline]
pub fn is_key(k: Raw) -> bool {
    let plain = matches!(k.kind, abi::INT | abi::OBJECT) || k.kind == abi::FLOAT && !f64::from_bits(k.bits as u64).is_nan();
    plain || has_key(k)
}

fn has_key(k: Raw) -> bool {
    let mut todo = vec![];
    let mut next = Some(k);
    while let Some(r) = next {
        if r.kind == abi::FLOAT && f64::from_bits(r.bits as u64).is_nan() || r.kind & 0xFF == abi::FUNCTION {
            return false;
        }
        if list::is_row(r) {
            todo.extend(list::all(r));
        } else if is(r) && !is_set(r) {
            todo.extend(tree(r).iter().map(|(_, x)| x.raw()));
        }
        next = todo.pop();
    }
    true
}

pub fn get(r: Raw, key: Raw) -> Option<Raw> {
    // (Only looked at: the tree never owns it.)
    let key = ManuallyDrop::new(Own(key));
    tree(r).get(&key).map(Own::raw)
}

/// The place of the value of this key in a dict, to change it; `None`: it has
/// no such key. What something else holds is copied first.
///
/// # Safety
/// The place lives until the dict changes again, or is forgotten.
pub unsafe fn only(m: &mut Raw, key: Raw) -> Option<*mut Raw> {
    let key = ManuallyDrop::new(Own(key));
    let mut place = None;
    *m = change(*m, |t| place = t.get_mut(&key).map(|x| &raw mut x.0));
    place
}

/// The place of the value of this key, in a dict that nothing else holds; no
/// address in the other cases, where the dict stays as it is.
pub fn rythme_place(bits: i64, kk: i64, kb: i64) -> *mut Raw {
    let (mut d, key) = (Raw { kind: abi::DICT, bits }, Raw { kind: kk, bits: kb });
    if !is_alone(d) || !is_key(key) {
        return std::ptr::null_mut();
    }
    // SAFETY: the machine code uses the place at once. (Held only once, the
    // dict changes where it is: the same address.)
    unsafe { only(&mut d, key) }.unwrap_or_default()
}

/// `d[k] = x`: takes over the three.
pub fn set(r: Raw, key: Raw, x: Raw) -> Raw {
    change(r, |t| t.set(Own(key), Own(x)))
}

pub fn unset(r: Raw, key: Raw) -> Raw {
    let key = ManuallyDrop::new(Own(key));
    change(r, |t| t.unset(&key))
}

pub const UNIT: Raw = Raw { kind: abi::UNIT, bits: 0 };

/// The keys, then the values between them for a dict.
pub fn parts(r: Raw) -> Vec<Raw> {
    if is_set(r) {
        return tree(r).keys().map(Own::raw).collect();
    }
    tree(r).iter().flat_map(|(k, x)| [k.raw(), x.raw()]).collect()
}
