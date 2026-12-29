//! Decimal numbers: which one is below which other.
//!
//! What is known of them is an order, never a calculation: `a <= b`, `a < 1.5`.
//! The rules follow the rounding of the machine: `a + b` is not below `a` when
//! `b >= 0.0`, and it may be `a`; `a * b` may be `0.0` when both are above it.
//!
//! `nan` is no number, and the program stops where it compares it. Up to
//! there, the rules speak of `inf - inf` and of `0.0 * inf` as if it were 0,
//! and of `inf / inf` as if it were 1: any number that keeps them all would do.
//! That is why two numbers are never said to be equal here: `nan` is not.

use std::cmp::Ordering;

use crate::ast::BinOp;

use super::fields::Shape;
use super::options::Meaning;
use super::{Fact, Path, Poly, Reasoner, B, V};

/// A number: one that is not known, or this one (never `nan`, nor `-0.0`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum T {
    Any(u32),
    Is(f64),
}

/// `low <= high`, or `low < high`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Order {
    low: T,
    high: T,
    strict: bool,
}

impl Order {
    pub(super) fn not(&self) -> Order {
        Order { low: self.high, high: self.low, strict: !self.strict }
    }

    /// True or false, whatever the numbers are.
    fn value(&self) -> Option<bool> {
        match (self.low, self.high) {
            (T::Is(a), T::Is(b)) => Some(a < b || a == b && !self.strict),
            _ => None,
        }
    }
}

/// The numbers written that are around one: `true` when it is never that one.
#[derive(Clone, Copy, Debug)]
struct Around {
    low: (f64, bool),
    high: (f64, bool),
}

const ALL: Around = Around { low: (f64::NEG_INFINITY, false), high: (f64::INFINITY, false) };

/// The most numbers looked at together: the others are left out.
const MOST: usize = 128;

/// Which of these numbers are not above which others.
struct Graph {
    all: Vec<T>,
    /// For each one, those that are not below it.
    above: Vec<u128>,
    strict: Vec<(usize, usize)>,
}

impl Graph {
    fn new(orders: &[Order]) -> Graph {
        let mut g = Graph { all: Vec::new(), above: Vec::new(), strict: Vec::new() };
        for o in orders {
            if let (Some(low), Some(high)) = (g.place(o.low), g.place(o.high)) {
                g.link(low, high, o.strict);
            }
        }
        let mut written: Vec<(f64, usize)> = Vec::new();
        for (i, t) in g.all.iter().enumerate() {
            if let T::Is(x) = t {
                written.push((*x, i));
            }
        }
        written.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(Ordering::Equal));
        for two in written.windows(2) {
            g.link(two[0].1, two[1].1, true);
        }
        for k in 0..g.all.len() {
            let through = g.above[k];
            for row in &mut g.above {
                if *row >> k & 1 == 1 {
                    *row |= through;
                }
            }
        }
        g
    }

    fn place(&mut self, t: T) -> Option<usize> {
        if let Some(i) = self.all.iter().position(|x| *x == t) {
            return Some(i);
        }
        if self.all.len() == MOST {
            return None;
        }
        self.all.push(t);
        self.above.push(1 << (self.all.len() - 1));
        Some(self.all.len() - 1)
    }

    fn link(&mut self, low: usize, high: usize, strict: bool) {
        self.above[low] |= 1 << high;
        if strict {
            self.strict.push((low, high));
        }
    }

    fn goes(&self, low: usize, high: usize) -> bool {
        self.above[low] >> high & 1 == 1
    }

    fn goes_strictly(&self, low: usize, high: usize) -> bool {
        self.strict.iter().any(|(a, b)| self.goes(low, *a) && self.goes(*b, high))
    }
}

/// Can these never be all true?
pub(super) fn no_order(orders: &[Order]) -> bool {
    if orders.is_empty() {
        return false;
    }
    let g = Graph::new(orders);
    g.strict.iter().any(|(low, high)| g.goes(*high, *low))
}

fn around(orders: &[Order], t: T) -> Around {
    if let T::Is(x) = t {
        return Around { low: (x, false), high: (x, false) };
    }
    let g = Graph::new(orders);
    let Some(at) = g.all.iter().position(|x| *x == t) else { return ALL };
    let mut out = ALL;
    for (i, other) in g.all.iter().enumerate() {
        let T::Is(x) = *other else { continue };
        if g.goes(i, at) && x >= out.low.0 {
            out.low = (x, g.goes_strictly(i, at));
        }
        if g.goes(at, i) && x <= out.high.0 {
            out.high = (x, g.goes_strictly(at, i));
        }
    }
    out
}

/// `-0.0` is `0.0`.
fn written(x: f64) -> Option<T> {
    (!x.is_nan()).then_some(T::Is(x + 0.0))
}

/// The whole numbers that a decimal number holds exactly.
const EXACT: i128 = 1 << 53;

/// A calculation on two numbers written in the code; `None`: not done here.
fn calculated(op: BinOp, a: f64, b: f64) -> Option<f64> {
    Some(match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div if b != 0.0 => a / b,
        BinOp::IntDiv if b != 0.0 => (a / b).floor(),
        BinOp::Mod if b != 0.0 => {
            let m = a % b;
            if m != 0.0 && (m < 0.0) != (b < 0.0) {
                m + b
            } else {
                m
            }
        }
        _ => return None,
    })
}

/// The number of the machine just after this one.
fn next_up(x: f64) -> f64 {
    let bits = x.to_bits();
    if x == f64::INFINITY || x.is_nan() {
        x
    } else if x == 0.0 {
        f64::from_bits(1)
    } else {
        f64::from_bits(if x > 0.0 { bits + 1 } else { bits - 1 })
    }
}

/// Where `a / b` is, for a `b` above 0.
fn quotient(a: Around, b: Around) -> (f64, f64) {
    let (small, large) = (b.low.0.max(0.0), b.high.0);
    let low = if a.low.0 >= 0.0 { a.low.0 / large } else { a.low.0 / small };
    let high = if a.high.0 >= 0.0 { a.high.0 / small } else { a.high.0 / large };
    let or = |x: f64, y: f64| if x.is_nan() { y } else { x };
    // (0.0 / 0.0: `small` is not reached, and it is 0.)
    let (low, high) = (or(low, if a.low.0 >= 0.0 { 0.0 } else { f64::NEG_INFINITY }), or(high, f64::INFINITY));
    (low, if a.high.0 == 0.0 { 0.0 } else { high })
}

/// A whole number from a decimal one, when it is not too large.
fn as_whole(x: f64) -> Option<i128> {
    (x.abs() < 1e30).then_some(x as i128)
}

impl Reasoner<'_> {
    /// A decimal number, any one. `whole`: it may be a whole number.
    pub(super) fn number(&mut self, whole: bool) -> V {
        let id = self.fresh();
        if whole {
            self.whole.insert(id);
        }
        V::Number(id)
    }

    pub(super) fn is_number(v: &V) -> bool {
        matches!(v, V::Int(_) | V::Float(_) | V::Number(_))
    }

    fn may_be_whole(&self, v: &V) -> bool {
        match v {
            V::Int(_) => true,
            V::Number(id) => self.whole.contains(id),
            _ => false,
        }
    }

    pub(super) fn order(&mut self, low: T, high: T, strict: bool) -> B {
        let o = Order { low, high, strict };
        o.value().map_or(B::Order(o), B::Is)
    }

    /// Is this order known on this path?
    fn ordered(&mut self, path: &Path, low: T, high: T, strict: bool) -> bool {
        let b = self.order(low, high, strict);
        self.proved(path, &b)
    }

    /// The number that `v` is, exactly.
    pub(super) fn exactly(&mut self, v: &V, path: &mut Path) -> Option<T> {
        match v {
            V::Float(x) => written(*x),
            V::Number(id) => Some(T::Any(*id)),
            V::Int(p) => Some(self.of_whole("exactly", p, path)),
            _ => None,
        }
    }

    /// The decimal number that `v` becomes in a calculation with another one:
    /// a large whole number is rounded.
    fn rounded(&mut self, v: &V, path: &mut Path) -> Option<T> {
        match v {
            V::Int(p) => Some(self.of_whole("rounded", p, path)),
            V::Number(id) if self.whole.contains(id) => {
                let V::Number(new) = self.same_for(format!("rounded number {id}"), |r| r.number(false)) else { return None };
                let known = around(&path.orders, T::Any(*id));
                // (These numbers are exact ones: rounding does not go past them.)
                self.between(T::Any(new), known.low.0, known.high.0, path);
                Some(T::Any(new))
            }
            _ => self.exactly(v, path),
        }
    }

    fn of_whole(&mut self, what: &str, p: &Poly, path: &mut Path) -> T {
        if let Some(n) = p.value().filter(|n| n.abs() <= EXACT) {
            return T::Is(n as f64);
        }
        let V::Number(id) = self.same_for(format!("{what} {p:?}"), |r| r.number(false)) else { return T::Is(0.0) };
        let t = T::Any(id);
        self.from_whole.insert(id, (p.clone(), what == "exactly"));
        for n in [1, 0] {
            let b = self.fact(Fact::at_least(p, &Poly::constant(n), 0));
            if self.proved(path, &b) {
                self.know(T::Is(n as f64), t, false, path);
                return t;
            }
        }
        for n in [-1, 0] {
            let b = self.fact(Fact::at_least(&Poly::constant(n), p, 0));
            if self.proved(path, &b) {
                self.know(t, T::Is(n as f64), false, path);
                break;
            }
        }
        t
    }

    fn know(&mut self, low: T, high: T, strict: bool, path: &mut Path) {
        let o = Order { low, high, strict };
        if o.value().is_none() && !path.orders.contains(&o) {
            path.orders.push(o);
        }
    }

    fn between(&mut self, t: T, low: f64, high: f64, path: &mut Path) {
        if let Some(low) = written(low).filter(|_| low > f64::NEG_INFINITY) {
            self.know(low, t, false, path);
        }
        if let Some(high) = written(high).filter(|_| high < f64::INFINITY) {
            self.know(t, high, false, path);
        }
    }

    /// `a == b`, when one of them is a decimal number.
    pub(super) fn equal_numbers(&mut self, a: &V, b: &V) -> Option<B> {
        let (x, y) = match (a, b) {
            (V::Int(_), V::Int(_)) => return None,
            _ if Self::is_number(a) && Self::is_number(b) => (format!("{a:?}"), format!("{b:?}")),
            _ => return None,
        };
        // (No path here: nothing more is known of a whole number.)
        let mut none = Path::default();
        let (t, u) = (self.exactly(a, &mut none), self.exactly(b, &mut none));
        let (Some(t), Some(u)) = (t, u) else { return Some(B::Is(false)) };
        if let (T::Is(x), T::Is(y)) = (t, u) {
            return Some(B::Is(x == y));
        }
        let question = if x <= y { format!("same {x} {y}") } else { format!("same {y} {x}") };
        let v = self.same_for(question, |r| {
            let yes = vec![B::Order(Order { low: t, high: u, strict: false }), B::Order(Order { low: u, high: t, strict: false })];
            V::Bool(r.meaning(Meaning { yes, no: Vec::new() }))
        });
        match v {
            V::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// They are the same one.
    pub(super) fn same_number(&mut self, a: &V, b: &V, path: &mut Path) {
        if let (Some(a), Some(b)) = (self.exactly(a, path), self.exactly(b, path)) {
            self.know(a, b, false, path);
            self.know(b, a, false, path);
        }
    }

    /// `a < b` and the others.
    pub(super) fn compared(&mut self, op: BinOp, a: &V, b: &V, path: &mut Path) -> Option<B> {
        if !Self::is_number(a) || !Self::is_number(b) {
            return None;
        }
        let (Some(a), Some(b)) = (self.exactly(a, path), self.exactly(b, path)) else {
            // (`nan`: the program stops there.)
            return Some(B::Sure(self.fresh(), true));
        };
        Some(match op {
            BinOp::Lt => self.order(a, b, true),
            BinOp::Le => self.order(a, b, false),
            BinOp::Gt => self.order(b, a, true),
            BinOp::Ge => self.order(b, a, false),
            _ => return None,
        })
    }

    /// `a + b` and the others, when the result is a decimal number.
    pub(super) fn calculation(&mut self, op: BinOp, a: &V, b: &V, path: &mut Path) -> Option<V> {
        use BinOp::{Add, Div, IntDiv, Mod, Mul, Pow, Sub};
        if !matches!(op, Add | Sub | Mul | Div | IntDiv | Mod | Pow) {
            return None;
        }
        let both_whole = matches!((a, b), (V::Int(_), V::Int(_)));
        if !Self::is_number(a) || !Self::is_number(b) || both_whole && op != BinOp::Div {
            return None;
        }
        let constant = |v: &V| match v {
            V::Float(x) => Some(*x),
            V::Int(p) => p.value().filter(|n| n.abs() <= EXACT).map(|n| n as f64),
            _ => None,
        };
        if let (Some(x), Some(y)) = (constant(a), constant(b)) {
            if let Some(z) = calculated(op, x, y) {
                return Some(V::Float(z));
            }
        }
        // (Two whole numbers: the calculation is exact, and it is not on the
        // rounded ones.)
        let exact = op != BinOp::Div && self.may_be_whole(a) && self.may_be_whole(b);
        let whole = exact || op == BinOp::Pow && self.may_be_whole(a) && self.may_be_whole(b);
        let v = self.same_for(format!("number {op:?} {a:?} {b:?}"), |r| r.number(whole));
        let V::Number(id) = v else { return Some(v) };
        let r = T::Any(id);
        let (Some(a), Some(b)) = (self.rounded(a, path), self.rounded(b, path)) else { return Some(v) };
        let zero = T::Is(0.0);
        let one = T::Is(1.0);
        let (mut x, mut y) = (around(&path.orders, a), around(&path.orders, b));
        for n in [&mut x, &mut y] {
            // `x < 1.0`: at most the number of the machine just before 1.0.
            // (These two are never large whole numbers, which may be between.)
            n.low = (if n.low.1 { next_up(n.low.0) } else { n.low.0 }, false);
            n.high = (if n.high.1 { -next_up(-n.high.0) } else { n.high.0 }, false);
        }
        if exact {
            // Only their signs: nothing is rounded then.
            for n in [&mut x, &mut y] {
                n.low = if n.low.0 >= 1.0 {
                    (1.0, false)
                } else if n.low.0 >= 0.0 {
                    (0.0, false)
                } else {
                    ALL.low
                };
                n.high = if n.high.0 <= -1.0 {
                    (-1.0, false)
                } else if n.high.0 <= 0.0 {
                    (0.0, false)
                } else {
                    ALL.high
                };
            }
        }
        let (over, under) = (|n: Around| n.low.0 >= 0.0, |n: Around| n.high.0 <= 0.0);
        let mut known: Vec<(T, T, bool)> = Vec::new();
        match op {
            BinOp::Add => {
                self.between(r, x.low.0 + y.low.0, x.high.0 + y.high.0, path);
                for (n, other) in [(y, a), (x, b)] {
                    known.extend(over(n).then_some((other, r, false)));
                    known.extend(under(n).then_some((r, other, false)));
                }
            }
            BinOp::Sub => {
                self.between(r, x.low.0 - y.high.0, x.high.0 - y.low.0, path);
                known.extend(over(y).then_some((r, a, false)));
                known.extend(under(y).then_some((a, r, false)));
                if !exact {
                    for (low, high, result) in [(b, a, (zero, r)), (a, b, (r, zero))] {
                        if self.ordered(path, low, high, false) {
                            let strict = self.ordered(path, low, high, true);
                            known.push((result.0, result.1, strict));
                        }
                    }
                }
            }
            BinOp::Mul => {
                let mut all = Vec::new();
                for m in [x.low.0, x.high.0] {
                    for n in [y.low.0, y.high.0] {
                        let z = m * n;
                        all.push(if z.is_nan() { 0.0 } else { z });
                    }
                }
                let least = all.iter().copied().fold(f64::INFINITY, f64::min);
                let most = all.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                self.between(r, if a == b { least.max(0.0) } else { least }, most, path);
                for (n, m, other) in [(x, y, b), (y, x, a)] {
                    // (Rounded, it does not go back to `other`: it is one of
                    // the numbers before it, unless `other` is almost 0.)
                    let less = !exact && over(n) && n.high.0 < 1.0 && m.low.0 >= 1.0;
                    known.extend(less.then_some((r, other, true)));
                    if over(m) {
                        known.extend((n.low.0 >= 1.0).then_some((other, r, false)));
                        known.extend((over(n) && n.high.0 <= 1.0).then_some((r, other, false)));
                    }
                }
            }
            BinOp::Div | BinOp::IntDiv => {
                let above = self.ordered(path, zero, b, true);
                let below = !above && self.ordered(path, b, zero, true);
                if above || below {
                    let (mut low, mut high) = if above {
                        quotient(x, y)
                    } else {
                        let minus = Around { low: (-y.high.0, false), high: (-y.low.0, false) };
                        let (low, high) = quotient(x, minus);
                        (-high, -low)
                    };
                    if op == BinOp::IntDiv {
                        (low, high) = (low.floor(), high.floor());
                    }
                    self.between(r, low, high, path);
                }
                if above && over(x) {
                    known.extend((y.low.0 >= 1.0).then_some((r, a, false)));
                    if op == BinOp::Div {
                        known.extend((y.high.0 <= 1.0).then_some((a, r, false)));
                        known.extend(self.ordered(path, a, b, false).then_some((r, one, false)));
                    }
                    known.extend(self.ordered(path, b, a, false).then_some((one, r, false)));
                }
            }
            BinOp::Mod => {
                if self.ordered(path, zero, b, true) {
                    known.push((zero, r, false));
                    // (`-0.00000001 % 1.0` may be rounded to 1.0.)
                    known.push((r, b, over(x)));
                    known.extend(over(x).then_some((r, a, false)));
                } else if self.ordered(path, b, zero, true) {
                    known.extend([(r, zero, false), (b, r, false)]);
                }
            }
            BinOp::Pow => {
                let even = matches!(b, T::Is(n) if n >= 0.0 && n % 2.0 == 0.0);
                known.extend((over(x) || even).then_some((zero, r, false)));
            }
            _ => {}
        }
        for (low, high, strict) in known {
            let on_signs = matches!(low, T::Is(_)) || matches!(high, T::Is(_));
            if !exact || on_signs {
                self.know(low, high, strict, path);
            }
        }
        Some(v)
    }

    /// `-x`.
    pub(super) fn minus(&mut self, v: &V, path: &mut Path) -> Option<V> {
        let V::Number(id) = v else { return None };
        let (whole, x) = (self.whole.contains(id), around(&path.orders, T::Any(*id)));
        let v = self.same_for(format!("minus {id}"), |r| r.number(whole));
        if let V::Number(id) = v {
            self.near(T::Any(id), (-x.high.0, x.high.1), (-x.low.0, x.low.1), path);
        }
        Some(v)
    }

    /// The same as `between`, for a result that is not rounded.
    fn near(&mut self, t: T, low: (f64, bool), high: (f64, bool), path: &mut Path) {
        if let Some(x) = written(low.0).filter(|_| low.0 > f64::NEG_INFINITY || low.1) {
            self.know(x, t, low.1, path);
        }
        if let Some(x) = written(high.0).filter(|_| high.0 < f64::INFINITY || high.1) {
            self.know(t, x, high.1, path);
        }
    }

    /// The built-in functions on decimal numbers.
    pub(super) fn number_builtin(&mut self, name: &str, vs: &[V], path: &mut Path) -> Option<V> {
        let zero = T::Is(0.0);
        match (name, vs) {
            ("random", []) => {
                let v = self.number(false);
                let V::Number(id) = v else { return None };
                self.near(T::Any(id), (0.0, false), (1.0, true), path);
                return Some(v);
            }
            ("floor" | "ceil" | "round" | "int", [V::Int(_)]) => return Some(vs[0].clone()),
            ("float", [v]) if !Self::is_number(v) => return Some(self.about(name, &[v], |r| r.number(false))),
            _ => {}
        }
        if vs.is_empty() || !vs.iter().all(Self::is_number) {
            return None;
        }
        let decimal = !vs.iter().all(|v| matches!(v, V::Int(_)));
        Some(match (name, vs) {
            ("float", [v]) => match self.rounded(v, path)? {
                T::Any(id) => V::Number(id),
                T::Is(x) => V::Float(x),
            },
            ("abs", [V::Float(x)]) => V::Float(x.abs()),
            ("abs", [V::Number(id)]) => {
                let (id, whole) = (*id, self.whole.contains(id));
                let v = self.same_for(format!("abs {id}"), |r| r.number(whole));
                let V::Number(new) = v else { return None };
                let (t, r) = (T::Any(id), T::Any(new));
                let x = around(&path.orders, t);
                self.know(zero, r, false, path);
                self.know(t, r, false, path);
                if x.low.0 >= 0.0 {
                    self.know(r, t, false, path);
                }
                let below = self.ordered(path, t, zero, true);
                self.near(r, (-x.high.0, x.high.1), ((-x.low.0).max(x.high.0), false), path);
                if below {
                    self.know(zero, r, true, path);
                }
                v
            }
            ("sqrt", [v]) => {
                let x = self.rounded(v, path)?;
                self.know(zero, x, false, path);
                let new = self.same_for(format!("sqrt {x:?}"), |r| r.number(false));
                let V::Number(id) = new else { return None };
                let near = around(&path.orders, x);
                self.between(T::Any(id), near.low.0.max(0.0).sqrt(), near.high.0.max(0.0).sqrt(), path);
                if self.ordered(path, zero, x, true) {
                    self.know(zero, T::Any(id), true, path);
                }
                new
            }
            ("exp", [_]) => {
                let v = self.about(name, &[&vs[0]], |r| r.number(false));
                if let V::Number(id) = v {
                    self.know(zero, T::Any(id), false, path);
                }
                v
            }
            ("sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "log" | "cbrt" | "hypot", _) => {
                self.about(name, &vs.iter().collect::<Vec<_>>(), |r| r.number(false))
            }
            ("max" | "min", [_, _, ..]) if decimal => self.extreme(name == "max", vs, path)?,
            ("constrain", [v, low, high]) if decimal => {
                let whole = vs.iter().any(|v| self.may_be_whole(v));
                let (t, low, high) = (self.exactly(v, path)?, self.exactly(low, path)?, self.exactly(high, path)?);
                let new = self.about(name, &vs.iter().collect::<Vec<_>>(), |r| r.number(whole));
                let V::Number(id) = new else { return None };
                self.know(low, T::Any(id), false, path);
                self.know(T::Any(id), high, false, path);
                if self.ordered(path, low, t, false) && self.ordered(path, t, high, false) {
                    self.know(t, T::Any(id), false, path);
                    self.know(T::Any(id), t, false, path);
                }
                new
            }
            ("floor" | "ceil" | "round" | "int", [v]) => {
                let t = self.exactly(v, path)?;
                let near = around(&path.orders, t);
                let v = self.about(name, &[v], Self::int);
                let V::Int(n) = &v else { return Some(v) };
                let to = |x: f64| match name {
                    "floor" => x.floor(),
                    "ceil" => x.ceil(),
                    "round" => x.round(),
                    _ => x.trunc(),
                };
                let (mut low, mut high) = (as_whole(to(near.low.0)), as_whole(to(near.high.0)));
                // `x < 5.0`: `floor(x)` is not 5.
                if name == "ceil" && near.low.1 && near.low.0.fract() == 0.0 {
                    low = low.map(|n| n + 1);
                }
                if name == "floor" && near.high.1 && near.high.0.fract() == 0.0 {
                    high = high.map(|n| n - 1);
                }
                let mut facts = vec![
                    low.and_then(|x| Fact::at_least(n, &Poly::constant(x), 0)),
                    high.and_then(|x| Fact::at_least(&Poly::constant(x), n, 0)),
                ];
                let down = name == "floor" || name == "int" && near.low.0 >= 0.0;
                for (m, exact, strict) in self.whole_around(&path.orders, t, true) {
                    // (Below a whole number that was rounded: below it too.)
                    if exact || strict {
                        facts.push(Fact::at_least(&m, n, i128::from(strict && down)));
                    }
                }
                for (m, exact, strict) in self.whole_around(&path.orders, t, false) {
                    if exact || strict {
                        facts.push(Fact::at_least(n, &m, i128::from(strict && name == "ceil")));
                    }
                }
                for f in facts.into_iter().flatten() {
                    let b = self.fact(Some(f));
                    self.assume(path, &b);
                }
                v
            }
            ("round", [v, V::Int(_)]) if decimal => {
                let sign = self.exactly(v, path).map(|t| around(&path.orders, t));
                let whole = self.may_be_whole(v);
                let v = self.about(name, &[v, &vs[1]], |r| r.number(whole));
                if let (V::Number(id), Some(near)) = (&v, sign) {
                    if near.low.0 >= 0.0 {
                        self.know(zero, T::Any(*id), false, path);
                    }
                    if near.high.0 <= 0.0 {
                        self.know(T::Any(*id), zero, false, path);
                    }
                }
                v
            }
            _ => return None,
        })
    }

    /// The whole numbers that are above `t`, or below it: `true` when they were
    /// not rounded, then when `t` is never one of them.
    fn whole_around(&self, orders: &[Order], t: T, above: bool) -> Vec<(Poly, bool, bool)> {
        let g = Graph::new(orders);
        let Some(at) = g.all.iter().position(|x| *x == t) else { return Vec::new() };
        let mut out = Vec::new();
        for (i, other) in g.all.iter().enumerate() {
            let T::Any(id) = other else { continue };
            let Some((n, exact)) = self.from_whole.get(id) else { continue };
            let (low, high) = if above { (at, i) } else { (i, at) };
            if g.goes(low, high) {
                out.push((n.clone(), *exact, g.goes_strictly(low, high)));
            }
        }
        out
    }

    /// The largest of these numbers, or the smallest.
    fn extreme(&mut self, largest: bool, vs: &[V], path: &mut Path) -> Option<V> {
        let whole = vs.iter().any(|v| self.may_be_whole(v));
        let v = self.about(if largest { "largest" } else { "smallest" }, &vs.iter().collect::<Vec<_>>(), |r| r.number(whole));
        let V::Number(id) = v else { return None };
        let r = T::Any(id);
        let mut any = Vec::new();
        for v in vs {
            let t = self.exactly(v, path)?;
            let (one, other) = if largest { ((t, r), (r, t)) } else { ((r, t), (t, r)) };
            self.know(one.0, one.1, false, path);
            any.push(self.order(other.0, other.1, false));
        }
        self.assume(path, &B::Any(any));
        Some(v)
    }

    /// The sum of the numbers of a list, one of them being a decimal one:
    /// their sign is its own.
    pub(super) fn sum_of(&mut self, all: &[(Path, V)], path: &mut Path) -> Option<V> {
        if !all.iter().all(|(_, v)| Self::is_number(v)) {
            return None;
        }
        // (`sum([])` is the whole number 0.)
        let v = self.number(true);
        let V::Number(id) = v else { return None };
        for over in [true, false] {
            let signs = all.iter().all(|(p, v)| {
                let mut p = p.clone();
                let zero = T::Is(0.0);
                self.exactly(v, &mut p)
                    .is_some_and(|t| if over { self.ordered(&p, zero, t, false) } else { self.ordered(&p, t, zero, false) })
            });
            if signs {
                let (low, high) = if over { (T::Is(0.0), T::Any(id)) } else { (T::Any(id), T::Is(0.0)) };
                self.know(low, high, false, path);
                break;
            }
        }
        Some(v)
    }

    /// One of these numbers written in the code, one of them being a decimal one.
    pub(super) fn one_number(&mut self, all: &[V], path: &mut Path) -> Option<V> {
        let mut near = (f64::INFINITY, f64::NEG_INFINITY);
        let mut whole = false;
        for v in all {
            let T::Is(x) = self.exactly(v, &mut Path::default())? else { return None };
            near = (near.0.min(x), near.1.max(x));
            whole |= matches!(v, V::Int(_));
        }
        let v = self.number(whole);
        if let (V::Number(id), false) = (&v, all.is_empty()) {
            self.between(T::Any(*id), near.0, near.1, path);
        }
        Some(v)
    }

    pub(super) fn number_shape(&self, v: &V) -> Shape {
        Shape::Number(self.may_be_whole(v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small generator of numbers, the same ones each time.
    struct Chance(u64);

    impl Chance {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (self.0 >> 33) as usize % n
        }
    }

    const NUMBERS: [f64; 19] = [
        f64::NEG_INFINITY,
        -1e308,
        -7.5,
        -2.0,
        -1.0,
        -0.1,
        -5e-324,
        0.0,
        5e-324,
        1e-200,
        0.1,
        0.5,
        1.0,
        1.0000000000000002,
        3.0,
        7.5,
        1e200,
        f64::MAX,
        f64::INFINITY,
    ];

    /// What is called impossible is false for all the numbers tried.
    #[test]
    fn no_order_is_never_said_of_what_is_true() {
        let mut chance = Chance(11);
        let mut found = 0;
        for _ in 0..20_000 {
            let one = |c: &mut Chance| if c.below(3) == 0 { T::Is(NUMBERS[c.below(19)]) } else { T::Any(c.below(3) as u32) };
            let orders: Vec<Order> = (0..2 + chance.below(4))
                .map(|_| Order { low: one(&mut chance), high: one(&mut chance), strict: chance.below(2) == 0 })
                .collect();
            let at = |t: T, n: usize| match t {
                T::Is(x) => x,
                T::Any(i) => NUMBERS[[n % 19, n / 19 % 19, n / 361][i as usize]],
            };
            let holds =
                |n: usize| orders.iter().all(|o| if o.strict { at(o.low, n) < at(o.high, n) } else { at(o.low, n) <= at(o.high, n) });
            let all = (0..19 * 19 * 19).filter(|n| holds(*n));
            if no_order(&orders) {
                found += 1;
                assert_eq!(all.count(), 0, "{orders:?}");
            } else if chance.below(10) == 0 {
                for n in all.take(200) {
                    for t in [T::Any(0), T::Any(1), T::Any(2)] {
                        let (near, x) = (around(&orders, t), at(t, n));
                        assert!(near.low.0 < x || near.low.0 == x && !near.low.1, "{orders:?} {near:?} {x}");
                        assert!(near.high.0 > x || near.high.0 == x && !near.high.1, "{orders:?} {near:?} {x}");
                    }
                }
            }
        }
        assert!(found > 1000, "{found}");
    }
}
