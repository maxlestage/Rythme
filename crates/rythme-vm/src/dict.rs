//! Persistent ordered maps: what dictionaries and sets are made of.
//!
//! A [`Map`] is a B-tree: a node holds up to [`MOST`] pairs, in the order of
//! their keys, and a node that is not a leaf has one node more than it has
//! pairs, for the keys between them. All the leaves are at the same depth, so
//! a dictionary of a million keys has five or six levels. Nodes are shared,
//! and a shared node never changes: adding a key copies the nodes from the
//! root to the key and shares everything else with the old map, which stays
//! as it was. The nodes that no other map shares change where they are
//! ([`Map::set`]).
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

/// The most pairs of a node.
const MOST: usize = 16;
/// A node with less than this many pairs takes some from the one beside it,
/// or joins it, when a key goes away.
const FEW: usize = 6;
/// The mark of the places without a pair: larger than those of all the keys.
const NO_MARK: u64 = u64::MAX;

struct Node<T: Item> {
    /// The marks of the keys, one after the other: most keys are found with
    /// them alone.
    marks: [u64; MOST],
    pairs: Vec<(T, T)>,
    /// None in a leaf; else one more than the pairs.
    kids: Vec<Rc<Node<T>>>,
    /// How many pairs there are from here, when it is the root.
    size: usize,
}

impl<T: Item> Clone for Node<T> {
    /// (With room for one more: most copies are for a new key.)
    fn clone(&self) -> Node<T> {
        let mut pairs = Vec::with_capacity((self.pairs.len() + 1).min(MOST));
        pairs.extend_from_slice(&self.pairs);
        let mut kids = Vec::new();
        if !self.kids.is_empty() {
            kids.reserve_exact((self.kids.len() + 1).min(MOST + 1));
            kids.extend_from_slice(&self.kids);
        }
        Node { marks: self.marks, pairs, kids, size: self.size }
    }
}

/// `Rc::make_mut`, without a call when nothing else holds the node.
#[inline(always)]
fn own<T: Item>(rc: &mut Rc<Node<T>>) -> &mut Node<T> {
    if Rc::strong_count(rc) != 1 {
        Rc::make_mut(rc);
    }
    Rc::get_mut(rc).expect("a node of one owner")
}

/// A pair and its mark, then the node after it: what a node that is too full
/// gives to the one above.
type Half<T> = (u64, (T, T), Rc<Node<T>>);

/// What adding a pair did.
enum Put<T: Item> {
    /// The key was there.
    Same,
    Added,
    Split(Half<T>),
}

impl<T: Item> Node<T> {
    fn new() -> Node<T> {
        Node { marks: [NO_MARK; MOST], pairs: Vec::new(), kids: Vec::new(), size: 0 }
    }

    /// The place of this key, of this mark, or where it would be.
    #[inline(always)]
    fn find(&self, mark: u64, key: &T) -> Result<usize, usize> {
        // (Without any branch: which way to go is not something that a
        // processor can guess.)
        let from = self.marks.iter().map(|m| usize::from(*m < mark)).sum::<usize>();
        if self.marks.get(from) != Some(&mark) {
            return Err(from);
        }
        self.find_among(from, mark, key)
    }

    /// The same among the keys of this mark, the first of which is at `from`.
    fn find_among(&self, from: usize, mark: u64, key: &T) -> Result<usize, usize> {
        let same = self.marks[from..].iter().take_while(|m| **m == mark).count();
        match self.pairs[from..from + same].binary_search_by(|p| key.order(&p.0).reverse()) {
            Ok(i) => Ok(from + i),
            Err(i) => Err(from + i),
        }
    }

    /// Writes a pair at the place `at`, and the node that comes after it when
    /// this one is not a leaf. `last`: after all the keys of the map. A node
    /// that is full gives its second half.
    fn add(&mut self, at: usize, mark: u64, pair: (T, T), kid: Option<Rc<Node<T>>>, last: bool) -> Option<Half<T>> {
        let n = self.pairs.len();
        if n < MOST {
            self.marks.copy_within(at..n, at + 1);
            self.marks[at] = mark;
            self.pairs.insert(at, pair);
            if let Some(kid) = kid {
                self.kids.insert(at + 1, kid);
            }
            return None;
        }
        // (Keys that come in order leave full nodes behind them.)
        let half = if last { MOST - 1 } else { MOST / 2 };
        if at < half {
            let up = self.split(half - 1);
            self.add(at, mark, pair, kid, false);
            return Some(up);
        }
        if at > half {
            let mut up = self.split(half);
            own(&mut up.2).add(at - half - 1, mark, pair, kid, false);
            return Some(up);
        }
        let mut right = Node::new();
        self.after(half, &mut right);
        if let Some(kid) = kid {
            self.kids.push(std::mem::replace(&mut right.kids[0], kid));
        }
        Some((mark, pair, Rc::new(right)))
    }

    /// Gives the pair at the place `at`, and what comes after it.
    fn split(&mut self, at: usize) -> Half<T> {
        let mut right = Node::new();
        self.after(at + 1, &mut right);
        let mark = std::mem::replace(&mut self.marks[at], NO_MARK);
        (mark, self.pairs.pop().expect("a pair"), Rc::new(right))
    }

    /// The pairs from the place `at`, and the nodes around them, go to `right`,
    /// which is empty.
    fn after(&mut self, at: usize, right: &mut Node<T>) {
        let n = self.pairs.len();
        right.marks[..n - at].copy_from_slice(&self.marks[at..n]);
        self.marks[at..].fill(NO_MARK);
        // (With room for more.)
        right.pairs.reserve_exact(MOST);
        right.pairs.extend(self.pairs.drain(at..));
        if !self.kids.is_empty() {
            right.kids.reserve_exact(MOST + 1);
            right.kids.extend(self.kids.drain(at..));
        }
    }

    fn put(&mut self, mark: u64, key: T, val: T, last: bool) -> Put<T> {
        let at = match self.find(mark, &key) {
            // The key stays the one already there (`1` when `1.0` is put).
            Ok(at) => {
                self.pairs[at].1 = val;
                return Put::Same;
            }
            Err(at) => at,
        };
        let last = last && at == self.pairs.len();
        let more = if self.kids.is_empty() {
            self.add(at, mark, (key, val), None, last)
        } else {
            match own(&mut self.kids[at]).put(mark, key, val, last) {
                Put::Split((mark, pair, kid)) => self.add(at, mark, pair, Some(kid), last),
                done => return done,
            }
        };
        more.map_or(Put::Added, Put::Split)
    }

    /// Takes the pair at the place `at` out of a leaf.
    fn take(&mut self, at: usize) -> (u64, (T, T)) {
        let (n, mark) = (self.pairs.len(), self.marks[at]);
        self.marks.copy_within(at + 1..n, at);
        self.marks[n - 1] = NO_MARK;
        (mark, self.pairs.remove(at))
    }

    /// Removes a key that is there.
    fn remove(&mut self, mark: u64, key: &T) {
        match self.find(mark, key) {
            Ok(at) if self.kids.is_empty() => drop(self.take(at)),
            Ok(at) => {
                // The last pair before it takes its place.
                let (mark, pair) = own(&mut self.kids[at]).take_last();
                (self.marks[at], self.pairs[at]) = (mark, pair);
                self.fill(at);
            }
            Err(at) => {
                own(&mut self.kids[at]).remove(mark, key);
                self.fill(at);
            }
        }
    }

    fn take_last(&mut self) -> (u64, (T, T)) {
        let last = self.pairs.len();
        if self.kids.is_empty() {
            return self.take(last - 1);
        }
        let pair = own(&mut self.kids[last]).take_last();
        self.fill(last);
        pair
    }

    /// The node at the place `at` lost a pair: when it has few of them, it
    /// takes one from a node beside it, or both become one.
    fn fill(&mut self, at: usize) {
        if self.kids[at].pairs.len() >= FEW {
            return;
        }
        let i = at.saturating_sub(1);
        let (a, b) = (self.kids[i].pairs.len(), self.kids[i + 1].pairs.len());
        if a + b < MOST {
            let right = self.kids.remove(i + 1);
            let (mark, pair) = self.take(i);
            let right = Rc::try_unwrap(right).unwrap_or_else(|n| (*n).clone());
            let left = own(&mut self.kids[i]);
            left.marks[a] = mark;
            left.marks[a + 1..a + 1 + b].copy_from_slice(&right.marks[..b]);
            left.pairs.push(pair);
            left.pairs.extend(right.pairs);
            left.kids.extend(right.kids);
            return;
        }
        // The pair between them goes down, another one takes its place.
        let [left, right] = &mut self.kids[i..i + 2] else { unreachable!("two nodes") };
        let (left, right) = (own(left), own(right));
        if a > b {
            let kid = left.kids.pop();
            let (mark, pair) = left.take(a - 1);
            let (mark, pair) = (std::mem::replace(&mut self.marks[i], mark), std::mem::replace(&mut self.pairs[i], pair));
            right.marks.copy_within(..b, 1);
            right.marks[0] = mark;
            right.pairs.insert(0, pair);
            if let Some(kid) = kid {
                right.kids.insert(0, kid);
            }
        } else {
            let kid = (!right.kids.is_empty()).then(|| right.kids.remove(0));
            let (mark, pair) = right.take(0);
            left.marks[a] = std::mem::replace(&mut self.marks[i], mark);
            left.pairs.push(std::mem::replace(&mut self.pairs[i], pair));
            left.kids.extend(kid);
        }
    }
}

/// The next `n` pairs, in order, in nodes as full as they can be, `depth`
/// levels above the leaves.
fn build<T: Item>(items: &mut impl Iterator<Item = (T, T)>, n: usize, depth: u32) -> Node<T> {
    let mut out = Node { size: n, ..Node::new() };
    let mut kids = 0;
    let mut left = n;
    if depth == 0 {
        out.pairs.reserve_exact(n);
    } else {
        // (Each one has `below` pairs at most, with the one after it.)
        let below = (MOST + 1).pow(depth);
        kids = (n + 1).div_ceil(below);
        left = n + 1 - kids;
        out.pairs.reserve_exact(kids - 1);
        out.kids.reserve_exact(kids);
    }
    while kids > 0 {
        let here = left.div_ceil(kids);
        out.kids.push(Rc::new(build(items, here, depth - 1)));
        (left, kids) = (left - here, kids - 1);
        if kids > 0 {
            out.pairs.extend(items.next());
        }
    }
    if depth == 0 {
        out.pairs.extend(items.take(left));
    }
    for (mark, pair) in out.marks.iter_mut().zip(&out.pairs) {
        *mark = pair.0.mark();
    }
    out
}

/// An immutable map from keys to values, ordered by its keys.
#[derive(Clone)]
pub struct Map<T: Item = Value> {
    root: Option<Rc<Node<T>>>,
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

impl<T: Item> Map<T> {
    pub fn new() -> Map<T> {
        Map::default()
    }

    /// A map of pairs whose keys are already in order, all different.
    pub fn from_sorted(pairs: Vec<(T, T)>) -> Map<T> {
        let n = pairs.len();
        let depth = n.checked_ilog(MOST + 1).unwrap_or(0);
        Map { root: (n > 0).then(|| Rc::new(build(&mut pairs.into_iter(), n, depth))) }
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
        self.root.as_ref().map_or(0, |n| n.size)
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// The key as it is stored, and its value.
    pub fn get_entry(&self, key: &T) -> Option<(&T, &T)> {
        let mark = key.mark();
        let mut n = self.root.as_ref()?;
        loop {
            match n.find(mark, key) {
                Ok(at) => return n.pairs.get(at).map(|(k, v)| (k, v)),
                Err(at) => n = n.kids.get(at)?,
            }
        }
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
        let mut rc = self.root.as_mut()?;
        loop {
            let n = own(rc);
            match n.find(mark, key) {
                Ok(at) => return n.pairs.get_mut(at).map(|p| &mut p.1),
                Err(at) => rc = n.kids.get_mut(at)?,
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
    /// others change where they are.
    pub fn set(&mut self, key: T, val: T) {
        let root = own(self.root.get_or_insert_with(|| Rc::new(Node::new())));
        match root.put(key.mark(), key, val, true) {
            Put::Same => {}
            Put::Added => root.size += 1,
            Put::Split((mark, pair, right)) => {
                let mut top = Node { size: root.size + 1, pairs: vec![pair], ..Node::new() };
                top.marks[0] = mark;
                top.kids.extend(self.root.take());
                top.kids.push(right);
                self.root = Some(Rc::new(top));
            }
        }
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
        if !self.has(key) {
            return;
        }
        let root = own(self.root.as_mut().expect("a key"));
        root.remove(key.mark(), key);
        root.size -= 1;
        if root.pairs.is_empty() {
            let size = root.size;
            self.root = root.kids.pop();
            if let Some(root) = &mut self.root {
                own(root).size = size;
            }
        }
    }

    /// The pairs, in the order of their keys.
    pub fn iter(&self) -> Iter<'_, T> {
        let mut it = Iter { above: Vec::new(), leaf: [].iter(), left: self.len() };
        if let Some(root) = &self.root {
            it.descend(root);
        }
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

    /// Is the tree right: keys in strictly increasing order with their marks,
    /// all the leaves at the same depth, no empty node, and the right size?
    /// (For the tests.)
    pub fn is_valid(&self) -> bool {
        fn depth<T: Item>(n: &Node<T>) -> Option<usize> {
            let (pairs, kids) = (n.pairs.len(), n.kids.len());
            let marks = n.marks.iter().enumerate().all(|(i, m)| *m == n.pairs.get(i).map_or(NO_MARK, |p| p.0.mark()));
            if !(1..=MOST).contains(&pairs) || !marks || kids != 0 && kids != pairs + 1 {
                return None;
            }
            let mut below = n.kids.iter().map(|k| depth(k));
            let Some(first) = below.next() else { return Some(0) };
            below.all(|d| d == first).then_some(first? + 1)
        }
        let Some(root) = &self.root else { return true };
        let keys: Vec<&T> = self.keys().collect();
        let ordered = keys.windows(2).all(|k| k[0].order(k[1]) == Ordering::Less && k[0].mark() <= k[1].mark());
        depth(root).is_some() && ordered && keys.len() == root.size
    }

    /// Takes the keys and values out of a map that nothing else shares,
    /// putting those that hold other values in `parts` (see `Item::free`).
    pub fn dismantle(&mut self, parts: &mut Vec<T>) {
        fn take<T: Item>(node: Rc<Node<T>>, parts: &mut Vec<T>) {
            if let Ok(n) = Rc::try_unwrap(node) {
                parts.extend(n.pairs.into_iter().flat_map(|(k, v)| [k, v]).filter(|x| x.holds_others()));
                n.kids.into_iter().for_each(|kid| take(kid, parts));
            }
        }
        if let Some(root) = self.root.take() {
            take(root, parts);
        }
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
    /// The nodes above the leaf, and the place of their next pair.
    above: Vec<(&'a Node<T>, usize)>,
    leaf: std::slice::Iter<'a, (T, T)>,
    left: usize,
}

impl<'a, T: Item> Iter<'a, T> {
    fn descend(&mut self, mut n: &'a Node<T>) {
        while let Some(kid) = n.kids.first() {
            self.above.push((n, 0));
            n = kid;
        }
        self.leaf = n.pairs.iter();
    }
}

impl<'a, T: Item> Iterator for Iter<'a, T> {
    type Item = (&'a T, &'a T);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if let Some((k, v)) = self.leaf.next() {
            self.left -= 1;
            return Some((k, v));
        }
        loop {
            let (n, at) = self.above.last_mut()?;
            let (n, i) = (*n, *at);
            let Some((k, v)) = n.pairs.get(i) else {
                self.above.pop();
                continue;
            };
            *at += 1;
            self.descend(&n.kids[i + 1]);
            self.left -= 1;
            return Some((k, v));
        }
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
