//! Do the functions that call each other end each time?
//!
//! Each one gets a measure: a whole number made from its parameters. A call
//! from one to another never makes it larger. To go on for ever, the functions
//! would come back to themselves: on each way back, a call must make it
//! smaller, and a call (this one or another) must be made with a number not
//! below 0. This cannot happen for ever.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::ast::{Expr, ExprKind, FnDef, Item, Stmt};
use crate::source::Span;
use crate::symbol::Sym;

use super::{each_expr, each_inner, Fact, Path, Poly, Reasoner, Scope, V};

/// What gets smaller, made from the parameters. (A list counts for its length.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Measure {
    One(usize),
    /// The first one minus the second one.
    Minus(usize, usize),
    /// Both together.
    Plus(usize, usize),
    /// How much it weighs (`cases.rs`).
    Weight(usize),
}

/// The measures of a function with this number of parameters; `all`: those of
/// two parameters too.
fn measures(n: usize, all: bool) -> Vec<Measure> {
    let mut out: Vec<Measure> = (0..n).flat_map(|i| [Measure::One(i), Measure::Weight(i)]).collect();
    if all {
        out.extend((0..n).flat_map(|i| (0..n).filter(move |j| *j != i).map(move |j| Measure::Minus(i, j))));
        out.extend((0..n).flat_map(|i| (i + 1..n).map(move |j| Measure::Plus(i, j))));
    }
    out
}

/// The sizes and the weights of some values.
type Sizes = Vec<(Option<Poly>, Option<Poly>)>;

fn measured(sizes: &Sizes, m: Measure) -> Option<Poly> {
    let size = |i: usize| sizes.get(i)?.0.clone();
    match m {
        Measure::One(i) => size(i),
        Measure::Minus(i, j) => size(i)?.plus(-1, &size(j)?),
        Measure::Plus(i, j) => size(i)?.plus(1, &size(j)?),
        Measure::Weight(i) => sizes.get(i)?.1.clone(),
    }
}

/// The function being followed, for the calls it makes of itself.
pub(super) struct Frame {
    pub(super) def: Rc<FnDef>,
    /// Its parameters, for the call followed.
    pub(super) given: Vec<V>,
}

/// From a function to one that comes back to it: the measures of both that
/// never get larger.
type Call = HashMap<(Measure, Measure), Kept>;

/// What is true of each of these calls.
#[derive(Clone, Copy, PartialEq)]
struct Kept {
    /// The measure gets smaller.
    smaller: bool,
    /// It was not below 0 before the call.
    positive: bool,
}

#[derive(Default)]
pub(super) struct Ends {
    /// The functions that come back to themselves, with those on the way.
    groups: HashMap<Sym, Rc<BTreeSet<Sym>>>,
    pub(super) frame: Option<Frame>,
    /// The places of the calls that were followed.
    seen: HashSet<Span>,
    /// Those where a function goes elsewhere: its calls are not followed.
    left: HashSet<Span>,
    calls: HashMap<(Sym, Sym), Call>,
    /// The functions followed to their end.
    followed: HashSet<Sym>,
}

/// The functions of the file that each function names.
fn named_by(items: &[Item], scope: &Scope) -> HashMap<Sym, HashSet<Sym>> {
    let mut uses: HashMap<Sym, HashSet<Sym>> = HashMap::new();
    for item in items {
        let Item::Stmt(Stmt::Fn(d)) = item else { continue };
        let Some(name) = d.name else { continue };
        let found = uses.entry(name).or_default();
        each_expr(std::slice::from_ref(item), &mut |e| match &e.kind {
            ExprKind::Var(s) | ExprKind::Method(_, s, _, _) if scope.has_function(*s) => drop(found.insert(*s)),
            ExprKind::Field(_, s, _) if scope.has_function(Sym::new(s)) => drop(found.insert(Sym::new(s))),
            _ => {}
        });
    }
    uses
}

/// Those that `from` leads to.
fn reached(from: Sym, uses: &HashMap<Sym, HashSet<Sym>>) -> HashSet<Sym> {
    let (mut seen, mut next) = (HashSet::new(), vec![from]);
    while let Some(s) = next.pop() {
        next.extend(uses.get(&s).into_iter().flatten().copied().filter(|t| seen.insert(*t)));
    }
    seen
}

impl Ends {
    /// A function goes elsewhere from there. (Without a frame, this code is
    /// only followed for what it gives: its places are looked at elsewhere.)
    pub(super) fn leaves(&mut self, at: Span) {
        if self.frame.is_some() {
            self.left.insert(at);
        }
    }

    /// Is this call, or the function given there, followed each time?
    fn is_seen(&self, at: Span) -> bool {
        self.seen.contains(&at) && !self.left.contains(&at)
    }
}

impl Reasoner<'_> {
    /// Does the function being followed come back to itself?
    pub(super) fn comes_back(&self) -> bool {
        let name = self.ends.frame.as_ref().and_then(|f| f.def.name);
        name.is_some_and(|n| self.ends.groups.contains_key(&n))
    }

    /// Which functions come back to themselves?
    pub(super) fn find_groups(&mut self, items: &[Item], scope: &Scope) {
        let uses = named_by(items, scope);
        let reach: HashMap<Sym, HashSet<Sym>> = uses.keys().map(|s| (*s, reached(*s, &uses))).collect();
        for (s, all) in reach.iter().filter(|(s, all)| all.contains(s)) {
            let group = all.iter().copied().filter(|t| reach.get(t).is_some_and(|r| r.contains(s))).collect();
            self.ends.groups.insert(*s, Rc::new(group));
        }
    }

    /// The functions that may go on for ever by calling each other.
    pub fn endless_functions(&self, items: &[Item]) -> Vec<Sym> {
        let defs: Vec<(Sym, &Rc<FnDef>)> = items
            .iter()
            .filter_map(|i| match i {
                Item::Stmt(Stmt::Fn(d)) => Some((d.name?, d)),
                _ => None,
            })
            .collect();
        let mut known: HashMap<*const BTreeSet<Sym>, bool> = HashMap::new();
        let mut out: Vec<Sym> = Vec::new();
        for (s, group) in &self.ends.groups {
            let least = group.iter().next().map_or(Rc::as_ptr(group), |s| self.ends.groups.get(s).map_or(Rc::as_ptr(group), Rc::as_ptr));
            if !*known.entry(least).or_insert_with(|| self.group_ends(group, &defs)) {
                out.push(*s);
            }
        }
        out.sort_by_key(|s| s.name());
        out
    }

    fn group_ends(&self, group: &BTreeSet<Sym>, defs: &[(Sym, &Rc<FnDef>)]) -> bool {
        if !group.iter().all(|s| self.ends.followed.contains(s)) {
            return false;
        }
        // Each place where one of their names is written must be a call that
        // was followed.
        let mut ok = true;
        for (_, def) in defs.iter().filter(|(s, _)| group.contains(s)) {
            def.clauses.iter().for_each(|c| {
                c.guard.iter().chain(&c.defaults).chain([&c.body]).for_each(|e| self.only_called(e, group, &mut ok));
            });
        }
        let names: Vec<Sym> = group.iter().copied().collect();
        ok && self.chosen(&names, &mut Vec::new(), &mut 20_000)
    }

    fn only_called(&self, e: &Expr, group: &BTreeSet<Sym>, ok: &mut bool) {
        match &e.kind {
            ExprKind::Call(f, args) if matches!(f.kind, ExprKind::Var(s) if group.contains(&s)) => {
                *ok &= self.ends.is_seen(e.span);
                args.iter().for_each(|a| self.only_called(a, group, ok));
                return;
            }
            // `map(xs f)`: `f` only gets the elements of `xs`, which were looked at.
            ExprKind::Var(s) => *ok &= !group.contains(s) || self.ends.is_seen(e.span),
            ExprKind::Method(_, s, _, _) if group.contains(s) => *ok &= self.ends.is_seen(e.span),
            ExprKind::Field(_, s, _) => *ok &= !group.contains(&Sym::new(s)) || self.ends.is_seen(e.span),
            _ => {}
        }
        each_inner(e, &mut |x| self.only_called(x, group, ok));
    }

    /// Is there a measure for each function, with those already chosen?
    fn chosen(&self, names: &[Sym], done: &mut Vec<Measure>, tries: &mut u32) -> bool {
        if *tries == 0 {
            return false;
        }
        *tries -= 1;
        let Some(name) = names.get(done.len()) else { return self.always_smaller(names, done) };
        // Those that the calls it makes and gets leave possible.
        let own = self.ends.calls.iter().filter(|((from, to), _)| from == name || to == name);
        let mut possible: Option<BTreeSet<Measure>> = None;
        for ((from, _), call) in own {
            let some: BTreeSet<Measure> = call.keys().map(|(a, b)| if from == name { *a } else { *b }).collect();
            possible = Some(match possible {
                Some(p) => p.intersection(&some).copied().collect(),
                None => some,
            });
        }
        for m in possible.unwrap_or_default() {
            done.push(m);
            let fits = names[..done.len()].iter().enumerate().all(|(i, other)| {
                let ok =
                    |from: Sym, to: Sym, a: Measure, b: Measure| self.ends.calls.get(&(from, to)).is_none_or(|c| c.contains_key(&(a, b)));
                ok(*name, *other, m, done[i]) && ok(*other, *name, done[i], m)
            });
            if fits && self.chosen(names, done, tries) {
                return true;
            }
            done.pop();
        }
        false
    }

    /// Without the calls that make the measure smaller, no function comes back
    /// to itself; nor without those of a number not below 0.
    fn always_smaller(&self, names: &[Sym], measures: &[Measure]) -> bool {
        let of: HashMap<Sym, Measure> = names.iter().copied().zip(measures.iter().copied()).collect();
        let without = |kept: fn(&Kept) -> bool| {
            let mut left: HashMap<Sym, HashSet<Sym>> = HashMap::new();
            for ((from, to), call) in &self.ends.calls {
                let (Some(a), Some(b)) = (of.get(from), of.get(to)) else { continue };
                if !call.get(&(*a, *b)).is_some_and(kept) {
                    left.entry(*from).or_default().insert(*to);
                }
            }
            names.iter().all(|s| !reached(*s, &left).contains(s))
        };
        without(|k| k.smaller) && without(|k| k.positive)
    }

    /// A call seen in the function being followed: does it lead back to it,
    /// and what gets smaller?
    pub(super) fn may_come_back(&mut self, to: &Rc<FnDef>, args: &[V], at: Span, path: &Path) {
        let Some(frame) = &self.ends.frame else { return };
        let (Some(from), Some(name)) = (frame.def.name, to.name) else { return };
        if !self.ends.groups.get(&from).is_some_and(|g| g.contains(&name)) || !self.is_of_file(to) {
            return;
        }
        let (itself, given) = (Rc::ptr_eq(&frame.def, to), frame.given.clone());
        self.ends.seen.insert(at);
        let new = Kept { smaller: true, positive: true };
        let all: Vec<((Measure, Measure), Kept)> = match self.ends.calls.get(&(from, name)) {
            Some(left) => left.iter().map(|(m, kept)| (*m, *kept)).collect(),
            None if given.len() > 5 || args.len() > 5 => Vec::new(),
            None if itself => measures(given.len(), true).into_iter().map(|m| ((m, m), new)).collect(),
            None => {
                let few = given.len() <= 3 && args.len() <= 3;
                let to = measures(args.len(), few);
                measures(given.len(), few).into_iter().flat_map(|a| to.iter().map(move |b| ((a, *b), new)).collect::<Vec<_>>()).collect()
            }
        };
        let mut path = path.clone();
        let sizes =
            |r: &mut Self, vs: &[V], path: &mut Path| -> Sizes { vs.iter().map(|v| (r.size(v, path), r.weight(v, path))).collect() };
        let (before, after) = (sizes(self, &given, &mut path), sizes(self, args, &mut path));
        let mut left = Call::new();
        for ((a, b), old) in all {
            let (Some(before), Some(after)) = (measured(&before, a), measured(&after, b)) else { continue };
            let mut is = |a: &Poly, b: &Poly, more| {
                let b = self.fact(Fact::at_least(a, b, more));
                self.proved(&path, &b)
            };
            let smaller = old.smaller && is(&before, &after, 1);
            // (A call of itself must have both.)
            if !smaller && (itself || !is(&before, &after, 0)) {
                continue;
            }
            let positive = old.positive && is(&before, &Poly::constant(0), 0);
            if positive || !itself {
                left.insert((a, b), Kept { smaller, positive });
            }
        }
        self.ends.calls.insert((from, name), left);
    }

    /// The function followed, after its piece of code.
    pub(super) fn frame_ends(&mut self, tired: bool) {
        if let Some(name) = self.ends.frame.take().and_then(|f| f.def.name) {
            if !tired {
                self.ends.followed.insert(name);
            }
        }
    }

    /// Is `after` smaller than `before`, which is not below 0? Then it cannot
    /// happen for ever.
    pub(super) fn decreases(&mut self, before: Option<Poly>, after: Option<Poly>, path: &Path) -> bool {
        let (Some(before), Some(after)) = (before, after) else { return false };
        let less = self.fact(Fact::at_least(&before, &after, 1));
        let floor = self.fact(Fact::at_least(&before, &Poly::constant(0), 0));
        self.proved(path, &less) && self.proved(path, &floor)
    }

    /// Is it the function that its name means, in its file?
    pub(super) fn is_of_file(&self, def: &Rc<FnDef>) -> bool {
        let of = |s: &Sym| self.world.get(&def.span.file).and_then(|w| w.functions.get(s)).is_some_and(|d| Rc::ptr_eq(d, def));
        def.name.as_ref().is_some_and(of)
    }
}
