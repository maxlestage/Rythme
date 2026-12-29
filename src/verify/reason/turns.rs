//! Loops: the names that they change may have any value at the start of a turn,
//! where what every turn keeps is true: the kinds of the values, the
//! `invariant`s written, and simple facts looked for here.
//!
//! These facts are first those that are true before the loop, among a few
//! that loops often keep: `n` is never below what it was, `i` is not more than
//! `len(xs)`, `found` got no longer than the number of turns. The turn is
//! followed with all of them; those not proved at its end are taken out, and it
//! is followed again, until it keeps all those that it starts with.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::ast::{self, BinOp, Expr, ExprKind, FnDef, PatKind, PromiseKind};
use crate::source::Span;
use crate::symbol::Sym;

use super::decimals::T;
use super::fields::Shape;
use super::{changed, impossible, used, Fact, Names, Out, Path, Paths, Poly, Reasoner, What, B, V};

/// More numbers than this in a loop: the others are left out.
const NUMBERS: usize = 6;
/// The most facts looked for in one loop.
const HOPES: usize = 60;

/// Something that a turn may keep, on the numbers of a loop.
#[derive(Clone)]
enum Hope {
    /// The number is at least this one, or at most.
    AtLeast(usize, Poly),
    AtMost(usize, Poly),
    /// The first one did not grow more than the second one.
    Slower(usize, usize),
    /// What one lost, the other one got, or more (`true`); or less.
    Given(usize, usize, bool),
    /// The difference that the condition looks at is at least this.
    Left(usize, i128),
    /// The decimal number is not below this one, or not above it.
    Over(usize, T),
    Under(usize, T),
    /// The first one is not above the second one.
    Below(usize, usize),
}

/// Which fact it is, whatever the values are.
pub(super) type Key = (u8, usize, usize);

/// What is remembered of the loops inside a loop, which is followed several
/// times: a fact that a turn did not keep is not looked for again.
#[derive(Default)]
pub(super) struct Again {
    /// How many loops are being followed, one in another.
    deep: u32,
    /// How many times each loop was met in this turn of the one around it.
    met: HashMap<Span, u32>,
    lost: HashSet<(Span, u32, Key)>,
}

/// A number of a loop: a name that it changes, or a field of it. For what is
/// not a number, its length.
#[derive(Clone, PartialEq)]
struct Number {
    slot: usize,
    field: Option<Rc<str>>,
}

/// The numbers at one moment, then the differences of the condition.
#[derive(Clone)]
struct Moment {
    /// The last one: how many turns were done.
    numbers: Vec<Option<Poly>>,
    left: Vec<Option<Poly>>,
    decimals: Vec<Option<T>>,
}

/// What does not change in a loop.
struct Loop<'a> {
    /// The place of each name that changes: the last one with this name.
    slots: Vec<usize>,
    numbers: Vec<Number>,
    /// Those that are decimal numbers after some turns.
    decimals: Vec<Number>,
    /// What the condition compares.
    sizes: Vec<(&'a Expr, &'a Expr)>,
    /// The numbers before the first turn.
    first: Moment,
}

/// The functions of `all(... f)` in this condition.
pub(super) fn told_of_all(cond: &Expr) -> Vec<Rc<FnDef>> {
    match &cond.kind {
        ExprKind::Binary(BinOp::And, a, b, _) => [told_of_all(a), told_of_all(b)].concat(),
        ExprKind::Call(f, args) => match (&f.kind, &args[..]) {
            (ExprKind::Var(s), [_, Expr { kind: ExprKind::Lambda(def), .. }]) if &*s.name() == "all" => vec![def.clone()],
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// The numbers compared by a condition, the one that must stay larger first.
fn differences(cond: &Expr) -> Vec<(&Expr, &Expr)> {
    match &cond.kind {
        ExprKind::Binary(BinOp::And, a, b, _) => [differences(a), differences(b)].concat(),
        ExprKind::Binary(BinOp::Lt | BinOp::Le, a, b, _) => vec![(&**b, &**a)],
        ExprKind::Binary(BinOp::Gt | BinOp::Ge, a, b, _) => vec![(&**a, &**b)],
        ExprKind::Binary(BinOp::Ne, a, b, _) => vec![(&**a, &**b), (&**b, &**a)],
        _ => Vec::new(),
    }
}

impl Reasoner<'_> {
    pub(super) fn turns(&mut self, xs: Option<&V>, cond: Option<&Expr>, body: &Expr, at: Span, path: Path) -> Paths {
        let (pat, body) = match (&body.kind, xs) {
            (ExprKind::Lambda(def), Some(_)) => (Some(&def.clauses[0].params), &def.clauses[0].body),
            _ => (None, body),
        };
        self.looked = true;
        let mark = path.names.len();
        let invariants: Vec<&ast::Promise> = ast::promises(body).filter(|p| p.kind == PromiseKind::Invariant).collect();
        let mut starts = vec![path];
        for p in &invariants {
            starts = self.kept(p, starts);
        }
        let new: HashSet<Sym> = changed(body).into_iter().collect();
        let mut out = Vec::new();
        let mut ends_each_time = true;
        for mut start in starts {
            let met = *self.again.met.entry(at).and_modify(|n| *n += 1).or_default();
            self.again.deep += 1;
            let around = self.again.met.clone();
            let mut slots: Vec<usize> = new.iter().filter_map(|s| start.names.iter().rposition(|(n, _)| n == s)).collect();
            slots.sort_unstable();
            // The kind of their values, that all the turns keep.
            let mut shapes: Vec<Shape> = slots.iter().map(|&i| self.shape(&start.names[i].1, &start, 0)).collect();
            let mut this = Loop {
                numbers: self.numbers_of(&slots, &start),
                sizes: cond.map(differences).unwrap_or_default(),
                decimals: Vec::new(),
                first: Moment { numbers: Vec::new(), left: Vec::new(), decimals: Vec::new() },
                slots,
            };
            this.first = self.moment(&this, &mut start, Poly::constant(0));
            let mut hopes = self.first_hopes(&this, cond, body, &start);
            hopes.retain(|(key, _)| !self.again.lost.contains(&(at, met, *key)));
            let mut told = self.first_told(&this, &start);
            let before = self.now.clone();
            'again: loop {
                self.decimal_hopes(&mut this, &shapes, body, &start, &mut hopes);
                self.now = before.clone();
                self.again.met.clone_from(&around);
                let mut head = Path { certain: false, ..start.clone() };
                for (&i, shape) in this.slots.iter().zip(&shapes) {
                    head.names[i].1 = self.of_shape(shape, &mut head);
                }
                let turn = Poly::atom(self.fresh());
                if self.hopes {
                    let b = self.fact(Fact::at_least(&turn, &Poly::constant(0), 0));
                    self.assume(&mut head, &b);
                }
                let needed = self.hoped(&this, &hopes, &told, &turn, &mut head);
                // What may get smaller at each turn.
                let mut left: Vec<bool> = vec![true; this.sizes.len() + this.slots.len()];
                let mut heads = vec![head];
                for p in &invariants {
                    heads = self.believed(p, heads);
                }
                let mut ends = Vec::new();
                // The places of the facts that a turn does not keep.
                let mut gone: HashSet<usize> = HashSet::new();
                let mut lost = false;
                let mut relies = BTreeSet::new();
                for head in heads {
                    let known = head.relies.clone();
                    let ready = match (cond, pat, xs) {
                        (Some(c), _, _) => {
                            // The loop ends when its condition is false.
                            let left = self.decided(c, head.clone(), false);
                            ends.extend(left.into_iter().map(|p| (p, Out::Value(V::Unit))));
                            self.decided(c, head, true)
                        }
                        (None, Some(pats), Some(xs)) => {
                            let (done, inside) = self.counted(xs, &turn, head);
                            ends.push((done, Out::Value(V::Unit)));
                            self.given_to(pats, xs, &turn, inside)
                        }
                        _ => Vec::new(),
                    };
                    for p in ready {
                        let first = p.names.clone();
                        for (mut p, end) in self.eval(body, p) {
                            p.names.truncate(mark);
                            match end {
                                Out::Value(_) | Out::Continue => {
                                    // A name that no longer has the same kind of value: start again.
                                    let mut worse = false;
                                    for (&i, shape) in this.slots.iter().zip(&mut shapes) {
                                        let both = shape.with(&self.shape(&p.names[i].1, &p, 0));
                                        if !both.same(shape) {
                                            *shape = both;
                                            worse = true;
                                        }
                                    }
                                    if worse {
                                        continue 'again;
                                    }
                                    lost |= self.dropped(&this, &hopes, &needed, &mut gone, &mut told, &turn, &p);
                                    if lost {
                                        // (The others may be lost too: they are looked at.)
                                        continue;
                                    }
                                    relies.extend(p.relies.difference(&known).cloned());
                                    if cond.is_some() {
                                        self.smaller_turn(&this, &first, &p, &mut left);
                                    }
                                    let mut last = vec![p];
                                    for q in &invariants {
                                        last = self.kept(q, last);
                                    }
                                }
                                Out::Break => ends.push((p, Out::Value(V::Unit))),
                                Out::Return(v) => ends.push((p, Out::Return(v))),
                            }
                        }
                    }
                }
                if self.steps > 0 && lost {
                    let mut i = 0;
                    hopes.retain(|(key, _)| {
                        i += 1;
                        let lost = gone.contains(&(i - 1));
                        if lost {
                            self.again.lost.insert((at, met, *key));
                        }
                        !lost
                    });
                    continue 'again;
                }
                // What these facts rely on, the code after them does too.
                if self.steps > 0 && !relies.is_empty() && !(needed.is_empty() && told.is_empty()) {
                    start.relies.append(&mut relies);
                    continue 'again;
                }
                out.extend(ends);
                ends_each_time &= left.contains(&true);
                break;
            }
            self.again.deep -= 1;
            if self.again.deep == 0 {
                self.again = Again::default();
            }
        }
        if cond.is_some() {
            let known = self.loops.entry(at).or_insert(true);
            *known &= ends_each_time;
        }
        out
    }

    /// A `for` over `xs`, after `turn` turns: when it is over, and when there
    /// is one more.
    fn counted(&mut self, xs: &V, turn: &Poly, mut head: Path) -> (Path, Path) {
        let len = match xs {
            V::Thing(id) if self.hopes && (self.is_counted(*id) || self.is_dict(*id)) => self.known_length(*id, &mut head),
            _ => return (head.clone(), head),
        };
        let (mut done, mut inside) = (head.clone(), head);
        let all = self.fact(Fact::equal(turn, &len, true));
        self.assume(&mut done, &all);
        let more = self.fact(Fact::at_least(&len, turn, 1));
        self.assume(&mut inside, &more);
        (done, inside)
    }

    /// The names of a `for` get one of the elements.
    fn given_to(&mut self, pats: &[ast::Pattern], xs: &V, turn: &Poly, mut inside: Path) -> Vec<Path> {
        match (pats, xs) {
            ([p], V::Thing(id)) => {
                let v = self.element(*id, &mut inside);
                if let (V::Int(n), Some((from, _)), true) = (&v, self.ranges.get(id).cloned(), self.hopes) {
                    // (`3..9` gives them in order.)
                    let b = self.fact(from.plus(1, turn).and_then(|m| Fact::equal(n, &m, true)));
                    self.assume(&mut inside, &b);
                }
                if self.never(&inside, 1) {
                    Vec::new()
                } else {
                    self.bind(p, &v, inside, false)
                }
            }
            // `for key value in d`
            ([_, _], V::Thing(id)) if self.is_dict(*id) => {
                let key = self.any_key(*id, &mut inside);
                let v = self.value_at(*id, &key, &mut inside, 0);
                if self.never(&inside, 1) {
                    Vec::new()
                } else {
                    self.bind_all(pats, &[key, v], inside, false)
                }
            }
            _ => {
                let parts: Vec<V> = pats.iter().map(|_| self.thing()).collect();
                self.bind_all(pats, &parts, inside, false)
            }
        }
    }

    // ----- what every turn keeps -----------------------------------------

    fn numbers_of(&mut self, slots: &[usize], start: &Path) -> Vec<Number> {
        if !self.hopes {
            return Vec::new();
        }
        let mut out = Vec::new();
        for &slot in slots {
            match &start.names[slot].1 {
                V::Int(_) => out.push(Number { slot, field: None }),
                V::Thing(id) if self.is_record(*id) => {
                    let fields = self.number_fields(*id).into_iter();
                    out.extend(fields.map(|f| Number { slot, field: Some(f) }));
                }
                V::Thing(id) if self.is_counted(*id) || self.is_dict(*id) => out.push(Number { slot, field: None }),
                _ => {}
            }
        }
        out.truncate(NUMBERS);
        out
    }

    fn value_of(&mut self, n: &Number, path: &Path) -> Option<V> {
        let v = path.names[n.slot].1.clone();
        match (&n.field, &v) {
            (None, _) => Some(v),
            (Some(f), V::Thing(id)) if self.is_record(*id) => Some(self.field(*id, f, false)),
            _ => None,
        }
    }

    /// A number that is a decimal one after some turns: what it may keep, if
    /// it was not one yet.
    fn decimal_hopes(&mut self, this: &mut Loop, shapes: &[Shape], body: &Expr, start: &Path, hopes: &mut Vec<(Key, Hope)>) {
        let mut all = Vec::new();
        for (&slot, shape) in this.slots.iter().zip(shapes) {
            match shape {
                Shape::Number(_) => all.push(Number { slot, field: None }),
                Shape::Record(fields, _) => {
                    let fields = fields.iter().filter(|(_, s)| matches!(s, Shape::Number(_)));
                    all.extend(fields.map(|(f, _)| Number { slot, field: Some(f.clone()) }));
                }
                _ => {}
            }
        }
        for n in all {
            if !self.hopes || this.decimals.len() >= NUMBERS || this.decimals.contains(&n) {
                continue;
            }
            let i = this.decimals.len();
            this.decimals.push(n.clone());
            let mut path = start.clone();
            let first = self.value_of(&n, &path).and_then(|v| self.exactly(&v, &mut path));
            this.first.decimals.push(first);
            let Some(first) = first else { continue };
            let mut near = vec![first, T::Is(0.0), T::Is(1.0)];
            let mut free = Vec::new();
            crate::compile::used_names(body, &mut free);
            for s in free {
                let Some(at) = start.names.iter().rposition(|(n, _)| *n == s) else { continue };
                if matches!(start.names[at].1, V::Float(_) | V::Number(_)) && !this.slots.contains(&at) && near.len() < 6 {
                    near.extend(self.exactly(&start.names[at].1, &mut path));
                }
            }
            let near = near.into_iter().enumerate();
            let mut tried: Vec<(Key, Hope)> =
                near.flat_map(|(k, t)| [((9, i, k), Hope::Over(i, t)), ((10, i, k), Hope::Under(i, t))]).collect();
            tried.extend((0..i).flat_map(|j| [((11, i, j), Hope::Below(i, j)), ((11, j, i), Hope::Below(j, i))]));
            for (key, h) in tried {
                let b = self.hope(this, &h, &this.first);
                if self.proved(&path, &b) {
                    hopes.push((key, h));
                }
            }
        }
    }

    fn moment(&mut self, this: &Loop, path: &mut Path, turn: Poly) -> Moment {
        let mut numbers: Vec<Option<Poly>> = Vec::new();
        for n in &this.numbers {
            let v = self.value_of(n, path);
            numbers.push(v.and_then(|v| self.size(&v, path)));
        }
        numbers.push(Some(turn));
        let mut left = Vec::new();
        if self.hopes {
            for (a, b) in &this.sizes {
                if !self.never_stops(a, path) || !self.never_stops(b, path) {
                    left.push(None);
                    continue;
                }
                let names = path.names.clone();
                left.push(self.difference(a, b, names.clone(), path));
                path.names = names;
            }
        }
        let mut decimals = Vec::new();
        for n in &this.decimals {
            let v = self.value_of(n, path);
            decimals.push(v.and_then(|v| self.exactly(&v, path)));
        }
        Moment { numbers, left, decimals }
    }

    /// Those that are true before the first turn.
    fn first_hopes(&mut self, this: &Loop, cond: Option<&Expr>, body: &Expr, start: &Path) -> Vec<(Key, Hope)> {
        if !self.hopes || this.numbers.is_empty() {
            return Vec::new();
        }
        let first = &this.first;
        let turn = first.numbers.len() - 1;
        let real: Vec<usize> = (0..turn).filter(|&i| first.numbers[i].is_some()).collect();
        let mut out: Vec<(Key, Hope)> = Vec::new();
        // (The turns of a `while` say nothing.)
        let with: Vec<usize> = real.iter().copied().chain(cond.is_none().then_some(turn)).collect();
        for &i in &with {
            for &j in &with {
                if i != j {
                    out.push(((0, i, j), Hope::Slower(i, j)));
                }
                if i < j {
                    out.extend([((1, i, j), Hope::Given(i, j, true)), ((2, i, j), Hope::Given(i, j, false))]);
                }
            }
        }
        for &i in &real {
            let Some(n) = &first.numbers[i] else { continue };
            out.extend([((3, i, 0), Hope::AtLeast(i, n.clone())), ((4, i, 0), Hope::AtMost(i, n.clone()))]);
        }
        let mut tried: Vec<(Key, Hope)> =
            (0..first.left.len()).flat_map(|i| [((5, i, 0), Hope::Left(i, 0)), ((5, i, 1), Hope::Left(i, -1))]).collect();
        let others = self.others_named(this, cond, body, start);
        for &i in &real {
            tried.extend([1, 0].map(|n| ((6, i, n), Hope::AtLeast(i, Poly::constant(n as i128)))));
            for (k, n) in others.iter().enumerate() {
                tried.extend([((7, i, k), Hope::AtLeast(i, n.clone())), ((8, i, k), Hope::AtMost(i, n.clone()))]);
            }
        }
        for (key, h) in tried {
            let b = self.hope(this, &h, first);
            if self.proved(start, &b) {
                out.push((key, h));
            }
        }
        out.truncate(HOPES);
        out
    }

    /// The numbers that the loop names and does not change.
    fn others_named(&mut self, this: &Loop, cond: Option<&Expr>, body: &Expr, start: &Path) -> Vec<Poly> {
        let mut free = Vec::new();
        cond.into_iter().chain([body]).for_each(|e| crate::compile::used_names(e, &mut free));
        let mut out: Vec<Poly> = Vec::new();
        for s in free {
            let Some(i) = start.names.iter().rposition(|(n, _)| *n == s) else { continue };
            if this.slots.contains(&i) {
                continue;
            }
            let mut path = start.clone();
            if let Some(n) = self.size(&start.names[i].1, &mut path).filter(|n| n.value().is_none() && !out.contains(n)) {
                out.push(n);
            }
        }
        out.truncate(4);
        out
    }

    fn hope(&mut self, this: &Loop, h: &Hope, now: &Moment) -> B {
        let gone = |i: usize| now.numbers[i].as_ref()?.plus(-1, this.first.numbers[i].as_ref()?);
        let zero = Poly::constant(0);
        let f = match h {
            Hope::Over(i, t) | Hope::Under(i, t) => {
                let Some(Some(x)) = now.decimals.get(*i) else { return B::Sure(self.fresh(), true) };
                let (low, high) = if matches!(h, Hope::Over(..)) { (*t, *x) } else { (*x, *t) };
                return self.order(low, high, false);
            }
            Hope::Below(i, j) => {
                let (Some(Some(x)), Some(Some(y))) = (now.decimals.get(*i), now.decimals.get(*j)) else {
                    return B::Sure(self.fresh(), true);
                };
                return self.order(*x, *y, false);
            }
            Hope::AtLeast(i, n) => now.numbers[*i].as_ref().and_then(|m| Fact::at_least(m, n, 0)),
            Hope::AtMost(i, n) => now.numbers[*i].as_ref().and_then(|m| Fact::at_least(n, m, 0)),
            Hope::Slower(i, j) => gone(*i).and_then(|a| Fact::at_least(&gone(*j)?, &a, 0)),
            Hope::Given(i, j, more) => gone(*i).and_then(|a| {
                let sum = a.plus(1, &gone(*j)?)?;
                if *more {
                    Fact::at_least(&sum, &zero, 0)
                } else {
                    Fact::at_least(&zero, &sum, 0)
                }
            }),
            Hope::Left(i, n) => now.left.get(*i).and_then(|d| Fact::at_least(d.as_ref()?, &Poly::constant(*n), 0)),
        };
        self.fact(f)
    }

    /// At the start of a turn, all of them are true. Gives the place of those
    /// that say something more than the others.
    fn hoped(
        &mut self,
        this: &Loop,
        hopes: &[(Key, Hope)],
        told: &[(usize, Rc<FnDef>, Names)],
        turn: &Poly,
        head: &mut Path,
    ) -> Vec<usize> {
        let mut needed = Vec::new();
        if !hopes.is_empty() {
            let now = self.moment(this, head, turn.clone());
            let mut facts: Vec<Fact> = Vec::new();
            for (i, (_, h)) in hopes.iter().enumerate() {
                match self.hope(this, h, &now) {
                    B::Is(true) => {}
                    B::Fact(f) => {
                        let implied = f.not().is_some_and(|not| {
                            let mut with = facts.clone();
                            with.push(not);
                            impossible(&with, &mut self.work)
                        });
                        if !implied {
                            facts.push(f);
                            needed.push(i);
                        }
                    }
                    B::Order(o) => {
                        head.orders.push(o);
                        needed.push(i);
                    }
                    // (Not said here: it must still be true at the end.)
                    _ => needed.push(i),
                }
            }
            head.facts.append(&mut facts);
        }
        for (slot, def, around) in told {
            if let V::Thing(id) = head.names[*slot].1 {
                let b = self.every(id, def, around, head);
                self.assume(head, &b);
            }
        }
        needed
    }

    /// Notes in `gone` what is not true after a turn; is there any?
    #[allow(clippy::too_many_arguments)]
    fn dropped(
        &mut self,
        this: &Loop,
        hopes: &[(Key, Hope)],
        needed: &[usize],
        gone: &mut HashSet<usize>,
        told: &mut Vec<(usize, Rc<FnDef>, Names)>,
        turn: &Poly,
        path: &Path,
    ) -> bool {
        let count = (gone.len(), told.len());
        if !needed.is_empty() {
            let mut path = path.clone();
            let next = turn.plus(1, &Poly::constant(1)).unwrap_or_default();
            let now = self.moment(this, &mut path, next);
            for &i in needed {
                if !gone.contains(&i) {
                    let b = self.hope(this, &hopes[i].1, &now);
                    if !self.proved(&path, &b) {
                        gone.insert(i);
                    }
                }
            }
        }
        told.retain(|(slot, def, around)| match path.names[*slot].1 {
            V::Thing(id) if self.is_list(id) => matches!(self.every(id, def, around, path), B::Is(true)),
            _ => false,
        });
        count != (gone.len(), told.len())
    }

    /// What the function ensures of all the elements of its result, for each
    /// list of the loop of which it is true.
    fn first_told(&mut self, this: &Loop, start: &Path) -> Vec<(usize, Rc<FnDef>, Names)> {
        let mut out = Vec::new();
        for def in self.wanted.clone() {
            // (Nothing runs it here: it must not say more than what it answers.)
            let simple = matches!(def.clauses[0].params[..], [ast::Pattern { kind: PatKind::Bind(_), .. }]);
            if !self.hopes || !simple || !self.never_stops(&def.clauses[0].body, start) {
                continue;
            }
            for &slot in &this.slots {
                let V::Thing(id) = start.names[slot].1 else { continue };
                let around = self.around(start, def.span);
                if self.is_list(id) && matches!(self.every(id, &def, &around, start), B::Is(true)) {
                    out.push((slot, def.clone(), around));
                }
            }
        }
        out
    }

    /// Does computing it never stop the program, for whole numbers and lists?
    ///
    /// (Else to compute it says something: `xs[i]`, that `i` is a place of `xs`.)
    fn never_stops(&self, e: &Expr, path: &Path) -> bool {
        use BinOp::*;
        let len = |s: Sym| &*s.name() == "len" && self.is_builtin(s, e.span, path);
        let name = |x: &Expr| matches!(x.kind, ExprKind::Var(_));
        match &e.kind {
            ExprKind::Int(_) | ExprKind::Float(_) | ExprKind::Bool(_) | ExprKind::Var(_) => true,
            ExprKind::Unary(_, a) => self.never_stops(a, path),
            ExprKind::Binary(IntDiv | Mod, a, b, _) => self.never_stops(a, path) && matches!(b.kind, ExprKind::Int(n) if n > 0),
            ExprKind::Binary(Add | Sub | Mul | Lt | Le | Gt | Ge | Eq | Ne | And | Or, a, b, _) => {
                self.never_stops(a, path) && self.never_stops(b, path)
            }
            ExprKind::Field(x, s, _) => len(Sym::new(s)) && name(x),
            ExprKind::Call(f, args) => matches!((&f.kind, &args[..]), (ExprKind::Var(s), [x]) if len(*s) && name(x)),
            _ => false,
        }
    }

    // ----- the end of a loop ----------------------------------------------

    /// Keeps in `left` what got smaller in a turn, from the names `first` to
    /// those at the end of `path`: the differences that the condition looks
    /// at, then the names that change.
    fn smaller_turn(&mut self, this: &Loop, first: &[(Sym, V)], path: &Path, left: &mut [bool]) {
        let (sizes, slots) = (&this.sizes, &this.slots);
        for (i, (a, b)) in sizes.iter().enumerate() {
            if !left[i] {
                continue;
            }
            let mut path = path.clone();
            let names = std::mem::take(&mut path.names);
            let before = self.difference(a, b, first.to_vec(), &mut path);
            let after = self.difference(a, b, names, &mut path);
            left[i] = self.decreases(before, after, &path);
        }
        for (i, &slot) in slots.iter().enumerate() {
            let i = sizes.len() + i;
            if left[i] {
                let mut path = path.clone();
                let before = self.size(&first[slot].1, &mut path);
                let after = self.size(&path.names[slot].1.clone(), &mut path);
                left[i] = self.decreases(before, after, &path);
            }
        }
    }

    /// `a - b`, for these names.
    fn difference(&mut self, a: &Expr, b: &Expr, names: Vec<(Sym, V)>, path: &mut Path) -> Option<Poly> {
        let now = self.now.clone();
        let mut inside = path.clone();
        inside.names = names;
        let mut all = self.then_all(&[a, b], inside, &mut |r, vs, p| {
            let v = match (&vs[0], &vs[1]) {
                (V::Int(a), V::Int(b)) => a.plus(-1, b).map(V::Int),
                _ => None,
            };
            vec![(p, Out::Value(v.unwrap_or_else(|| r.thing())))]
        });
        self.now = now;
        let [(p, Out::Value(V::Int(n)))] = &mut all[..] else { return None };
        let n = n.clone();
        *path = std::mem::take(p);
        path.names = Vec::new();
        Some(n)
    }

    /// The invariant must be true on these paths; it is, after it.
    fn kept(&mut self, p: &ast::Promise, paths: Vec<Path>) -> Vec<Path> {
        self.invariant(p, paths, true)
    }

    fn believed(&mut self, p: &ast::Promise, paths: Vec<Path>) -> Vec<Path> {
        self.invariant(p, paths, false)
    }

    fn invariant(&mut self, p: &ast::Promise, paths: Vec<Path>, judged: bool) -> Vec<Path> {
        let mut out = Vec::new();
        for path in paths {
            let names = path.names.clone();
            for (mut q, b) in self.condition(p.written(), names.clone(), &path) {
                if judged {
                    self.judge((p.at, What::Invariant, p.at), &b, &q, &used(p.written(), &names));
                }
                self.after(&mut q, &b);
                q.relies.insert(format!("invariant {}", ast::short_text(p.at)).into());
                if !self.never(&q, 1) {
                    out.push(q);
                }
            }
        }
        self.few(out)
    }
}
