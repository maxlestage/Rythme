//! Persistent ordered maps: what dictionaries and sets are made of.
//!
//! A [`Map`] is a weight-balanced binary search tree (the kind Haskell's
//! `Data.Map` uses): every node knows the size of its subtree, and no side
//! of a node is more than three times larger than the other, so the tree is
//! never deeper than about 2.5 log2(n). Nodes are shared, and a shared node
//! never changes: adding a key builds a new path from the root to the key
//! (O(log n) new nodes) and shares everything else with the old map, which
//! stays as it was. Only the nodes that no other map shares change where
//! they are ([`Map::set`]).
//!
//! Keys are ordered by [`key_cmp`], a total order over the values that can
//! be keys (all of them but functions and `nan`), which agrees with `==`:
//! two keys are the same key exactly when they are equal (`1` and `1.0` too).
//! A set is a map whose values are all `()`.

use std::cmp::Ordering;
use std::rc::Rc;

use crate::value::Value;

/// What a map holds, as keys and as values: a [`Value`], or the value of the
/// machine code (`crates/rythme-native/runtime`).
pub trait Item: Clone {
    /// The order of the keys (see [`key_cmp`]).
    fn order(&self, other: &Self) -> Ordering;
    /// A number that puts most keys in this order at once, without reading
    /// them again: a key of a smaller mark comes before, and equal keys have
    /// the same mark (see [`mark`]).
    fn mark(&self) -> u64;
    /// Is it made of other values?
    fn holds_others(&self) -> bool;
    /// Frees values, however deep they are nested (see `value::free_parts`).
    fn free(parts: &mut Vec<Self>);
}

impl Item for Value {
    #[inline(always)]
    fn order(&self, other: &Value) -> Ordering {
        key_cmp(self, other)
    }

    #[inline]
    fn mark(&self) -> u64 {
        mark(self)
    }

    #[inline(always)]
    fn holds_others(&self) -> bool {
        crate::value::is_container(self)
    }

    fn free(parts: &mut Vec<Value>) {
        crate::value::free_parts(parts);
    }
}

type Link<T> = Option<Rc<Node<T>>>;

#[derive(Clone)]
struct Node<T: Item> {
    key: T,
    val: T,
    /// The mark of the key.
    mark: u64,
    size: usize,
    left: Link<T>,
    right: Link<T>,
}

impl<T: Item> Node<T> {
    /// Where is this key, of this mark, seen from the node?
    #[inline(always)]
    fn side(&self, mark: u64, key: &T) -> Ordering {
        match mark.cmp(&self.mark) {
            Ordering::Equal => key.order(&self.key),
            side => side,
        }
    }
}

/// An immutable map from keys to values, ordered by its keys.
#[derive(Clone)]
pub struct Map<T: Item = Value> {
    root: Link<T>,
}

impl<T: Item> Default for Map<T> {
    fn default() -> Map<T> {
        Map { root: None }
    }
}

impl<T: Item> Map<T> {
    /// The same memory (see `Value::is_same`).
    pub fn is_same(&self, other: &Map<T>) -> bool {
        match (&self.root, &other.root) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

/// A side is rebalanced when it is more than `DELTA` times larger than the
/// other; `RATIO` chooses between a single and a double rotation. These are
/// the values proven correct for insertion and deletion (Hirai and Yamamoto, 2011).
const DELTA: usize = 3;
const RATIO: usize = 2;

fn size<T: Item>(l: &Link<T>) -> usize {
    l.as_ref().map_or(0, |n| n.size)
}

fn node<T: Item>(key: T, val: T, mark: u64, left: Link<T>, right: Link<T>) -> Link<T> {
    Some(Rc::new(Node { size: size(&left) + size(&right) + 1, key, val, mark, left, right }))
}

/// A node whose sides were balanced, but one of which may have grown or
/// shrunk by one element since: its size is set right, and it is rotated
/// when a side became too large. Nodes that nothing else shares change
/// where they are; the others are copied first.
fn balance<T: Item>(t: &mut Link<T>) {
    let Some(rc) = t else { return };
    let n = Rc::make_mut(rc);
    let (sl, sr) = (size(&n.left), size(&n.right));
    n.size = sl + sr + 1;
    if sl + sr <= 1 {
        return;
    }
    if sr > DELTA * sl {
        let r = Rc::make_mut(n.right.as_mut().expect("the larger side"));
        if size(&r.left) >= RATIO * size(&r.right) {
            rotate_right(&mut n.right);
        }
        rotate_left(t);
    } else if sl > DELTA * sr {
        let l = Rc::make_mut(n.left.as_mut().expect("the larger side"));
        if size(&l.right) >= RATIO * size(&l.left) {
            rotate_left(&mut n.left);
        }
        rotate_right(t);
    }
}

/// The right side of a node takes its place, and the node becomes its left side.
fn rotate_left<T: Item>(t: &mut Link<T>) {
    let Some(mut top) = t.take() else { return };
    let n = Rc::make_mut(&mut top);
    let Some(mut up) = n.right.take() else { unreachable!("a side to rotate") };
    let u = Rc::make_mut(&mut up);
    n.right = u.left.take();
    n.size = size(&n.left) + size(&n.right) + 1;
    u.size = n.size + size(&u.right) + 1;
    u.left = Some(top);
    *t = Some(up);
}

/// The left side of a node takes its place, and the node becomes its right side.
fn rotate_right<T: Item>(t: &mut Link<T>) {
    let Some(mut top) = t.take() else { return };
    let n = Rc::make_mut(&mut top);
    let Some(mut up) = n.left.take() else { unreachable!("a side to rotate") };
    let u = Rc::make_mut(&mut up);
    n.left = u.right.take();
    n.size = size(&n.left) + size(&n.right) + 1;
    u.size = n.size + size(&u.left) + 1;
    u.right = Some(top);
    *t = Some(up);
}

fn insert<T: Item>(t: &mut Link<T>, mark: u64, key: T, val: T) {
    let Some(rc) = t else {
        *t = node(key, val, mark, None, None);
        return;
    };
    let n = Rc::make_mut(rc);
    let before = n.size;
    let side = match n.side(mark, &key) {
        Ordering::Less => &mut n.left,
        Ordering::Greater => &mut n.right,
        // The key stays the one already there (`1` when `1.0` is put).
        Ordering::Equal => return n.val = val,
    };
    insert(side, mark, key, val);
    // The key was there already: the same shape.
    if size(&n.left) + size(&n.right) + 1 != before {
        balance(t);
    }
}

/// Removes a key that is there.
fn remove<T: Item>(t: &mut Link<T>, mark: u64, key: &T) {
    let Some(rc) = t else { return };
    let n = Rc::make_mut(rc);
    match n.side(mark, key) {
        Ordering::Less => remove(&mut n.left, mark, key),
        Ordering::Greater => remove(&mut n.right, mark, key),
        Ordering::Equal => {
            let (left, right) = (n.left.take(), n.right.take());
            return *t = glue(left, right);
        }
    }
    balance(t);
}

/// The two sides of a removed node, joined.
fn glue<T: Item>(mut left: Link<T>, mut right: Link<T>) -> Link<T> {
    if left.is_none() {
        return right;
    }
    if right.is_none() {
        return left;
    }
    let mut top = if size(&left) > size(&right) { take_max(&mut left) } else { take_min(&mut right) };
    let n = Rc::make_mut(top.as_mut().expect("a side that is not empty"));
    (n.left, n.right) = (left, right);
    balance(&mut top);
    top
}

/// Takes the node of the smallest key out, without its sides.
fn take_min<T: Item>(t: &mut Link<T>) -> Link<T> {
    let n = Rc::make_mut(t.as_mut()?);
    if n.left.is_some() {
        let min = take_min(&mut n.left);
        balance(t);
        return min;
    }
    let rest = n.right.take();
    std::mem::replace(t, rest)
}

/// Takes the node of the greatest key out, without its sides.
fn take_max<T: Item>(t: &mut Link<T>) -> Link<T> {
    let n = Rc::make_mut(t.as_mut()?);
    if n.right.is_some() {
        let max = take_max(&mut n.right);
        balance(t);
        return max;
    }
    let rest = n.left.take();
    std::mem::replace(t, rest)
}

/// A perfectly balanced tree of the next `n` pairs, in order.
fn build<T: Item>(items: &mut impl Iterator<Item = (T, T)>, n: usize) -> Link<T> {
    if n == 0 {
        return None;
    }
    let left = build(items, n / 2);
    let (k, v) = items.next()?;
    let right = build(items, n - n / 2 - 1);
    let mark = k.mark();
    node(k, v, mark, left, right)
}

impl<T: Item> Map<T> {
    pub fn new() -> Map<T> {
        Map::default()
    }

    /// A map of pairs whose keys are already in order, all different.
    pub fn from_sorted(pairs: Vec<(T, T)>) -> Map<T> {
        let n = pairs.len();
        Map { root: build(&mut pairs.into_iter(), n) }
    }

    /// A map of pairs in any order: when a key comes several times, its last
    /// value wins (and its first key stays, `1` for `1` then `1.0`). The
    /// keys must be valid (see [`bad_key`]).
    pub fn from_pairs(mut pairs: Vec<(T, T)>) -> Map<T> {
        // A stable sort keeps the pairs of one key in their order.
        pairs.sort_by(|a, b| a.0.order(&b.0));
        let mut out: Vec<(T, T)> = Vec::with_capacity(pairs.len());
        for (k, v) in pairs {
            match out.last_mut() {
                Some(last) if last.0.order(&k) == Ordering::Equal => last.1 = v,
                _ => out.push((k, v)),
            }
        }
        Map::from_sorted(out)
    }

    pub fn len(&self) -> usize {
        size(&self.root)
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// The key as it is stored, and its value.
    pub fn get_entry(&self, key: &T) -> Option<(&T, &T)> {
        let mark = key.mark();
        let mut t = &self.root;
        while let Some(n) = t {
            match n.side(mark, key) {
                Ordering::Less => t = &n.left,
                Ordering::Greater => t = &n.right,
                Ordering::Equal => return Some((&n.key, &n.val)),
            }
        }
        None
    }

    pub fn get(&self, key: &T) -> Option<&T> {
        self.get_entry(key).map(|(_, v)| v)
    }

    pub fn has(&self, key: &T) -> bool {
        self.get_entry(key).is_some()
    }

    /// The value of `key`, to change it: the nodes on the way to it that
    /// another map shares are copied first.
    pub fn get_mut(&mut self, key: &T) -> Option<&mut T> {
        let mark = key.mark();
        let mut t = &mut self.root;
        loop {
            let n = Rc::make_mut(t.as_mut()?);
            match n.side(mark, key) {
                Ordering::Less => t = &mut n.left,
                Ordering::Greater => t = &mut n.right,
                Ordering::Equal => return Some(&mut n.val),
            }
        }
    }

    /// A new map where `key` gives `val`.
    pub fn insert(&self, key: T, val: T) -> Map<T> {
        let mut m = self.clone();
        m.set(key, val);
        m
    }

    /// `key` gives `val`. The nodes that another map shares are copied, the
    /// others change where they are: filling a map that nothing else shares
    /// makes one new node by key.
    pub fn set(&mut self, key: T, val: T) {
        insert(&mut self.root, key.mark(), key, val);
    }

    /// Does nothing else share its first node (so most of the others)?
    pub fn is_alone(&self) -> bool {
        self.root.as_ref().is_none_or(|n| Rc::strong_count(n) == 1)
    }

    /// A new map without `key` (the same map if it has no such key).
    pub fn remove(&self, key: &T) -> Map<T> {
        let mut m = self.clone();
        m.unset(key);
        m
    }

    /// Without `key` any more (see `set`).
    pub fn unset(&mut self, key: &T) {
        if self.has(key) {
            remove(&mut self.root, key.mark(), key);
        }
    }

    /// The pairs, in the order of their keys.
    pub fn iter(&self) -> Iter<'_, T> {
        let mut it = Iter { stack: Vec::new(), left: self.len() };
        it.descend(&self.root);
        it
    }

    pub fn keys(&self) -> impl Iterator<Item = &T> {
        self.iter().map(|(k, _)| k)
    }

    /// The pairs of both maps; for a key in both, the value of `other` wins
    /// (and the key of `self` stays).
    pub fn union(&self, other: &Map<T>) -> Map<T> {
        let (n, m) = (self.len(), other.len());
        if m == 0 {
            return self.clone();
        }
        if n == 0 {
            return other.clone();
        }
        // Few new keys: add them one by one.
        if m * log2(n) < n {
            let mut out = self.clone();
            for (k, v) in other.iter() {
                let key = match self.get_entry(k) {
                    Some((mine, _)) => mine.clone(),
                    None => k.clone(),
                };
                out.set(key, v.clone());
            }
            return out;
        }
        let mut out = Vec::with_capacity(n + m);
        let (mut a, mut b) = (self.iter().peekable(), other.iter().peekable());
        loop {
            let order = match (a.peek(), b.peek()) {
                (Some(x), Some(y)) => x.0.order(y.0),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => break,
            };
            match order {
                Ordering::Less => {
                    let (k, v) = a.next().unwrap();
                    out.push((k.clone(), v.clone()));
                }
                Ordering::Greater => {
                    let (k, v) = b.next().unwrap();
                    out.push((k.clone(), v.clone()));
                }
                Ordering::Equal => {
                    let (k, _) = a.next().unwrap();
                    let (_, v) = b.next().unwrap();
                    out.push((k.clone(), v.clone()));
                }
            }
        }
        Map::from_sorted(out)
    }

    /// The pairs of `self` whose key is in `other` (`keep`), or is not (`!keep`).
    pub fn filter_keys(&self, other: &Map<T>, keep: bool) -> Map<T> {
        let (n, m) = (self.len(), other.len());
        let pairs: Vec<(T, T)> = if n * log2(m) < m + n {
            // Few keys to look for.
            self.iter().filter(|(k, _)| other.has(k) == keep).map(|(k, v)| (k.clone(), v.clone())).collect()
        } else if !keep && m * log2(n) < n {
            // Few keys to take away.
            let mut out = self.clone();
            for k in other.keys() {
                out.unset(k);
            }
            return out;
        } else {
            let mut out = Vec::new();
            let mut b = other.keys().peekable();
            for (k, v) in self.iter() {
                while b.peek().is_some_and(|x| x.order(k) == Ordering::Less) {
                    b.next();
                }
                let found = b.peek().is_some_and(|x| x.order(k) == Ordering::Equal);
                if found == keep {
                    out.push((k.clone(), v.clone()));
                }
            }
            out
        };
        Map::from_sorted(pairs)
    }

    /// Is every key of `self` a key of `other`?
    pub fn keys_within(&self, other: &Map<T>) -> bool {
        self.len() <= other.len() && self.keys().all(|k| other.has(k))
    }

    /// Is the tree right: keys in strictly increasing order, the size of
    /// every node right, and every node balanced? (For the tests.)
    pub fn is_valid(&self) -> bool {
        fn check<T: Item>(t: &Link<T>, low: Option<&T>, high: Option<&T>) -> bool {
            let Some(n) = t else { return true };
            let (sl, sr) = (size(&n.left), size(&n.right));
            n.size == sl + sr + 1
                && n.mark == n.key.mark()
                && (sl + sr <= 1 || (sl <= DELTA * sr && sr <= DELTA * sl))
                && low.is_none_or(|k| k.order(&n.key) == Ordering::Less && k.mark() <= n.mark)
                && high.is_none_or(|k| n.key.order(k) == Ordering::Less)
                && check(&n.left, low, Some(&n.key))
                && check(&n.right, Some(&n.key), high)
        }
        check(&self.root, None, None)
    }

    /// Takes the keys and values out of a map that nothing else shares,
    /// putting those that hold other values in `parts` (see `Item::free`).
    pub fn dismantle(&mut self, parts: &mut Vec<T>) {
        fn take<T: Item>(link: Link<T>, parts: &mut Vec<T>) {
            if let Some(rc) = link {
                if let Ok(n) = Rc::try_unwrap(rc) {
                    let Node { key, val, left, right, .. } = n;
                    for v in [key, val] {
                        if v.holds_others() {
                            parts.push(v);
                        }
                    }
                    take(left, parts);
                    take(right, parts);
                }
            }
        }
        take(self.root.take(), parts);
    }
}

/// log2(n) rounded up, at least 1.
fn log2(n: usize) -> usize {
    (usize::BITS - n.leading_zeros()).max(1) as usize
}

impl<T: Item> Drop for Map<T> {
    fn drop(&mut self) {
        if self.root.as_ref().is_some_and(|r| Rc::strong_count(r) == 1) {
            let mut parts = Vec::new();
            self.dismantle(&mut parts);
            if !parts.is_empty() {
                T::free(&mut parts);
            }
        }
    }
}

/// The pairs of a map, in order.
pub struct Iter<'a, T: Item = Value> {
    stack: Vec<&'a Node<T>>,
    left: usize,
}

impl<'a, T: Item> Iter<'a, T> {
    fn descend(&mut self, mut t: &'a Link<T>) {
        while let Some(n) = t {
            self.stack.push(n);
            t = &n.left;
        }
    }
}

impl<'a, T: Item> Iterator for Iter<'a, T> {
    type Item = (&'a T, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        let n = self.stack.pop()?;
        self.descend(&n.right);
        self.left -= 1;
        Some((&n.key, &n.val))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl<T: Item> ExactSizeIterator for Iter<'_, T> {}

// ----- the order of keys ----------------------------------------------------

/// The part of a value that keeps it from being a key of a dictionary or an
/// element of a set: a function (functions cannot be compared) or `nan`
/// (which is not equal to itself).
pub fn bad_key(v: &Value) -> Option<&Value> {
    let mut todo = vec![v];
    while let Some(v) = todo.pop() {
        match v {
            Value::Func(_) | Value::Builtin(_) | Value::Ctor(_) => return Some(v),
            Value::Float(f) if f.is_nan() => return Some(v),
            Value::List(l) => todo.extend(l.iter()),
            Value::Record(r) => todo.extend(r.iter().map(|(_, x)| x)),
            Value::Variant(var) => todo.extend(var.fields.iter()),
            // The keys of a dict and the elements of a set are keys already.
            Value::Dict(m) => todo.extend(m.iter().map(|(_, x)| x)),
            Value::Set(_) => {}
            Value::Unit | Value::Bool(_) | Value::Int(_) | Value::Big(_) | Value::Float(_) | Value::Text(_) | Value::Symbol(_) => {}
        }
    }
    None
}

fn rank(v: &Value) -> u8 {
    match v {
        Value::Unit => 0,
        Value::Bool(_) => 1,
        Value::Int(_) | Value::Big(_) | Value::Float(_) => 2,
        Value::Text(_) => 3,
        Value::Symbol(_) => 4,
        Value::List(_) => 5,
        Value::Record(_) => 6,
        Value::Variant(_) => 7,
        Value::Dict(_) => 8,
        Value::Set(_) => 9,
        Value::Func(_) | Value::Builtin(_) | Value::Ctor(_) => 10,
    }
}

fn seq_cmp<'a>(a: impl Iterator<Item = &'a Value>, b: impl Iterator<Item = &'a Value>) -> Ordering {
    let mut b = b;
    for x in a {
        match b.next() {
            None => return Ordering::Greater,
            Some(y) => match key_cmp(x, y) {
                Ordering::Equal => continue,
                o => return o,
            },
        }
    }
    if b.next().is_some() {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

/// The mark of a key (see [`Item::mark`]): what [`key_cmp`] compares first,
/// its kind, then the beginning of a text or about the worth of a number.
#[inline]
pub fn mark(v: &Value) -> u64 {
    match v {
        Value::Int(n) => mark_number(*n as f64),
        Value::Text(t) => mark_text(t.as_bytes()),
        Value::Float(f) => mark_number(*f),
        Value::Big(n) => mark_number(if n.is_negative() { f64::NEG_INFINITY } else { f64::INFINITY }),
        Value::Bool(b) => mark_kind(1) | u64::from(*b),
        _ => mark_kind(rank(v)),
    }
}

/// The mark of the values of this [`rank`] whose marks are all the same.
pub fn mark_kind(rank: u8) -> u64 {
    u64::from(rank) << 60
}

/// The mark of a number. Those too large for an `Int`, or near, all have the
/// same one: how a large number becomes a Float does not matter then.
#[inline]
pub fn mark_number(f: f64) -> u64 {
    const LARGE: f64 = (1u64 << 62) as f64;
    // (`+ 0.0`: -0.0 and 0.0 are the same key.)
    let bits = (f.clamp(-LARGE, LARGE) + 0.0).to_bits();
    // The bits of a Float, in the order of the Floats.
    let ordered = if bits >> 63 == 1 { !bits } else { bits | 1 << 63 };
    mark_kind(2) | ordered >> 4
}

/// The mark of a text: its first 7 bytes.
#[inline]
pub fn mark_text(t: &[u8]) -> u64 {
    let mut first = [0; 8];
    let n = t.len().min(7);
    first[1..1 + n].copy_from_slice(&t[..n]);
    mark_kind(3) | u64::from_be_bytes(first)
}

/// The order of the keys of dictionaries and of the elements of sets: a
/// total order over the values without functions nor `nan`, where two values
/// are in the same place exactly when they are equal (`==`). Where `<` works,
/// it agrees with it: numbers by their worth, texts alphabetically, lists
/// element by element... Values of different kinds go in the order: `()`,
/// Bool, numbers, Text, Symbol, List, Record, values of types, Dict, Set.
pub fn key_cmp(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Text(x), Value::Text(y)) => x.cmp(y),
        (Value::Int(_) | Value::Big(_) | Value::Float(_), Value::Int(_) | Value::Big(_) | Value::Float(_)) => {
            a.compare(b).unwrap_or(Ordering::Equal)
        }
        // Symbols by their names, like `<`.
        (Value::Symbol(x), Value::Symbol(y)) => {
            if x == y {
                Ordering::Equal
            } else {
                x.name().cmp(&y.name())
            }
        }
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Unit, Value::Unit) => Ordering::Equal,
        (Value::List(x), Value::List(y)) => seq_cmp(x.iter(), y.iter()),
        (Value::Record(x), Value::Record(y)) => {
            // Records are equal whatever the order of their fields: compare
            // them by their names in order, then by their values.
            fn sorted(r: &crate::value::Record) -> Vec<(&str, &Value)> {
                let mut f: Vec<(&str, &Value)> = r.iter().map(|(k, v)| (&**k, v)).collect();
                f.sort_by(|p, q| p.0.cmp(q.0));
                f
            }
            let (fx, fy) = (sorted(x), sorted(y));
            fx.len()
                .cmp(&fy.len())
                .then_with(|| fx.iter().map(|p| p.0).cmp(fy.iter().map(|p| p.0)))
                .then_with(|| seq_cmp(fx.iter().map(|p| p.1), fy.iter().map(|p| p.1)))
        }
        (Value::Variant(x), Value::Variant(y)) => x
            .ctor
            .type_name
            .name()
            .cmp(&y.ctor.type_name.name())
            .then_with(|| x.ctor.type_id.name().cmp(&y.ctor.type_id.name()))
            .then(x.ctor.index.cmp(&y.ctor.index))
            .then_with(|| x.ctor.name.name().cmp(&y.ctor.name.name()))
            .then_with(|| seq_cmp(x.fields.iter(), y.fields.iter())),
        (Value::Dict(x), Value::Dict(y)) => seq_cmp(x.iter().flat_map(|(k, v)| [k, v]), y.iter().flat_map(|(k, v)| [k, v])),
        (Value::Set(x), Value::Set(y)) => seq_cmp(x.keys(), y.keys()),
        _ => rank(a).cmp(&rank(b)),
    }
}
