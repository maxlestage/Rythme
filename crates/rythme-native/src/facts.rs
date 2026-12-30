//! What is certain in a whole program. Nothing calls its functions but itself,
//! so the values that a parameter receives are all known: when each one is a
//! Float, it is a Float. (A function used as a value may receive anything.)
//!
//! This is also where what is not supported yet is refused, for every line and
//! every function that a line can reach.

use std::collections::{HashMap, HashSet};

use rythme::builtins::{at_place, outside, Outside, BUILTINS};
use rythme::interp::MAX_LIST;
use rythme::t;
use rythme::tasks::{body_name, starts_apart, SPAWN_NAME};
use rythme_ir::hir::{Const, FnId, Is, Step};
use rythme_ir::mir::{Block, BlockData, Body, Callee, End, Inst, Module, Op, Spread, Test, Val, Why};
use rythme_ir::syntax::{BinOp, Span, Sym, UnOp};

use crate::functions::{At, What, Wrong};
use crate::inline;
use crate::kinds::{self, Bounds, Kind, Of};
use crate::ways::{self, Loops, Said, Ways};
use crate::{counts, NotYet, Program};

/// Some code of the program: a function, or a line outside of any.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Id {
    Line(usize, usize),
    Fn(usize, FnId),
    /// The same function, for a call where some parameters (`Facts::small`) are
    /// whole numbers of 64 bits.
    Small(usize, FnId),
}

impl Id {
    /// The same, for `functions`.
    pub fn at(self) -> At {
        match self {
            Id::Line(_, i) => At::Line(i),
            Id::Fn(_, f) | Id::Small(_, f) => At::Fn(f),
        }
    }

    pub fn module(self) -> usize {
        match self {
            Id::Line(m, _) | Id::Fn(m, _) | Id::Small(m, _) => m,
        }
    }

    pub fn body(self, p: &Program) -> &Body {
        match self {
            Id::Line(m, i) => &p.modules[m].top[i],
            Id::Fn(m, f) | Id::Small(m, f) => &p.modules[m].bodies[f.0 as usize],
        }
    }
}

/// What is certain of some code.
#[derive(Clone, Debug)]
pub struct Known {
    pub vals: Vec<Kind>,
    /// The whole numbers written in the program.
    pub written: Vec<Option<i64>>,
    pub gives: Kind,
    /// What it gives by itself: `gives` is any value for a function used as a value.
    own: Kind,
    /// The lists written in the program: their elements; and the functions.
    lists: HashMap<Val, Vec<Val>>,
    pub made: HashMap<Val, FnId>,
    ways: Ways,
    /// The questions of patterns: what they ask, of which value.
    pub asked: HashMap<Val, (Val, Test)>,
    /// The blocks that may run.
    pub runs: Vec<bool>,
}

impl Known {
    /// Which ways may an `if` on `v` take?
    pub fn ways(&self, v: Val) -> (bool, bool) {
        let Some((x, test)) = self.asked.get(&v) else { return (true, true) };
        match self.vals[x.0 as usize] {
            // (Nothing comes here: `v` neither.)
            Kind::Never => (false, false),
            k => sure(k, test).map_or((true, true), |yes| (yes, !yes)),
        }
    }

    /// What `v` is in this block.
    pub fn there(&self, at: Block, v: Val) -> Kind {
        let Kind::Small(mut s) = self.vals[v.0 as usize] else { return self.vals[v.0 as usize] };
        let all = |y: Val| if let Kind::Small(s) = self.vals[y.0 as usize] { Some(s) } else { None };
        // (Of the others, only what the `for`s around say.)
        let other = |y: Val| {
            let followed = self.ways.there(at).filter(|s| matches!(s, Said::Followed(..)));
            all(y).map(|s| followed.fold(s, |s, said| ways::narrowed(said, y, s, all).unwrap_or(s)))
        };
        for said in self.ways.there(at) {
            match ways::narrowed(said, v, s, other) {
                Some(new) => s = new,
                None => return Kind::Never,
            }
        }
        Kind::Small(s)
    }

    pub fn loops(&self, body: &Body) -> Loops {
        Loops::of(body, &self.ways)
    }

    /// The next blocks that may run.
    pub fn next(&self, end: &End) -> Vec<Block> {
        let all = end.gotos().into_iter().map(|g| g.to);
        match end {
            End::If(v, ..) => {
                let (yes, no) = self.ways(*v);
                all.zip([yes, no]).filter(|(_, w)| *w).map(|(b, _)| b).collect()
            }
            _ => all.collect(),
        }
    }
}

/// The answer that every value of this kind gives.
pub fn sure(k: Kind, test: &Test) -> Option<bool> {
    match (test, k) {
        (Test::Callable, Kind::Ctor) => Some(true),
        (_, Kind::Any | Kind::Never | Kind::Range(_) | Kind::Arguments | Kind::Ctor) => None,
        (Test::Callable, _) => Some(false),
        (Test::List { n: 0, more: true }, Kind::List(_)) => Some(true),
        (Test::List { .. }, Kind::List(_)) => None,
        (Test::List { .. } | Test::Starts(_), _) => Some(false),
        (Test::Record | Test::Key(_) | Test::Field(_) | Test::Ctor(..) | Test::Good | Test::Bad, _) => Some(false),
        (Test::Same(_) | Test::Between(..), _) => None,
    }
}

#[derive(Default)]
pub struct Facts {
    /// The lines in their order, then the functions they reach.
    pub order: Vec<Id>,
    pub codes: HashMap<Id, Known>,
    /// The names of the program that have a value in memory.
    pub globals: Vec<Sym>,
    pub global: HashMap<Sym, Kind>,
    /// The functions that may be several times among the calls in progress.
    pub nested: HashSet<Id>,
    /// The functions used as values, and how many each one takes from around
    /// it: its last parameters. (Their numbers start at 1.)
    pub values: Vec<(Id, usize)>,
    /// Those that another file reads by their name, which receives its value
    /// when their file starts.
    pub shared: Vec<(Sym, Id)>,
    /// The bodies of the `async fn`s.
    pub tasks: Vec<Task>,
    /// For each name of `globals`, see `abi::Info::again`.
    pub again: Vec<Option<Vec<u32>>>,
    /// The code that a task may run.
    pub tasked: HashSet<Id>,
    /// The functions among them that may run again and again.
    pub endless: HashSet<Id>,
    /// The functions made twice, and the places of the parameters that are
    /// whole numbers of 64 bits in the second one (`Id::Small`).
    pub small: HashMap<Id, Vec<usize>>,
    /// The code made twice in one piece, and what is certain of the first one,
    /// as long as no calculation goes beyond 64 bits (see `found_quick`).
    pub quick: HashMap<Id, Known>,
    /// The parameters that receive any value, and those that surely receive
    /// something else than a whole number, sometimes.
    any: HashSet<(Id, usize)>,
    other: HashSet<(Id, usize)>,
}

/// The code that a call of a function runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    One(Id),
    /// The second one when each argument that it wants so is a whole number of
    /// 64 bits; it is seen when the program runs.
    Two(Id, Id),
}

impl Which {
    pub fn all(self) -> impl Iterator<Item = Id> {
        let (a, b) = match self {
            Which::One(a) => (a, None),
            Which::Two(a, b) => (a, Some(b)),
        };
        std::iter::once(a).chain(b)
    }
}

/// The body of an `async fn`.
pub struct Task {
    /// As `rythme` stores it.
    pub name: Sym,
    pub id: Id,
    /// The names of the program that it reads, by their places in `globals`.
    pub reads: Vec<u32>,
    /// The tasks that it starts run on threads too (`tasks::starts_apart`).
    pub apart: bool,
}

impl Facts {
    /// What a call of `f`, in the code `from`, runs for arguments of these kinds.
    pub fn which(&self, from: Id, f: FnId, args: &[Kind]) -> Which {
        let (general, small) = (Id::Fn(from.module(), f), Id::Small(from.module(), f));
        let Some(places) = self.small.get(&general) else { return Which::One(general) };
        let mut wanted = places.iter().filter_map(|i| args.get(*i)).peekable();
        if wanted.peek().is_none() || wanted.clone().any(|k| !matches!(k, Kind::Any | Kind::Small(_) | Kind::Never)) {
            return Which::One(general);
        }
        match wanted.any(|k| *k == Kind::Any) {
            true => Which::Two(general, small),
            false => Which::One(small),
        }
    }

    /// Which functions to make twice.
    fn twice(&self, p: &Program) -> HashMap<Id, Vec<usize>> {
        let mut out = HashMap::new();
        for id in &self.order {
            let body = id.body(p);
            let most = if self.nested.contains(id) || turns(body) { TWICE_LOOP } else { TWICE };
            if body.starts.is_empty() || body.vals.len() > most {
                continue;
            }
            let params = body.block(Block(0)).params.iter().enumerate();
            let places =
                params.filter(|(i, v)| self.any.contains(&(*id, *i)) && !self.other.contains(&(*id, *i)) && counts_with(body, **v));
            let places: Vec<usize> = places.map(|p| p.0).collect();
            if !places.is_empty() {
                out.insert(*id, places);
            }
        }
        out
    }

    /// The values that each turn of a loop gives to the next one.
    fn turned<'a>(&self, p: &'a Program, id: Id) -> impl Iterator<Item = Val> + 'a {
        let body = id.body(p);
        let order = body.order();
        let place: HashMap<Block, usize> = order.iter().copied().zip(0..).collect();
        let heads = order.into_iter().flat_map(move |b| {
            let back = |to: &Block| place[to] <= place[&b];
            body.block(b).end.gotos().into_iter().map(|g| g.to).filter(back).collect::<Vec<_>>()
        });
        heads.flat_map(|h| body.block(h).params.iter().copied())
    }

    /// Does a loop of this code change a value of any kind, and calculate?
    fn grows(&self, p: &Program, id: Id) -> bool {
        let (body, known) = (id.body(p), &self.codes[&id]);
        let kind = |v: Val| known.vals[v.0 as usize];
        let calculated = |i: &Inst| match i.op {
            Op::Call(Callee::Fn(_), _) => kind(i.out) == Kind::Any,
            Op::Binary(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IntDiv, ..) | Op::Unary(UnOp::Neg, _) => kind(i.out) == Kind::Any,
            _ => false,
        };
        body.vals.len() <= TWICE_LOOP
            && body.blocks.iter().flat_map(|b| &b.insts).any(calculated)
            && self.turned(p, id).any(|v| kind(v) == Kind::Any)
    }

    /// Keeps `quick` where a loop gains something.
    fn keep_quick(&mut self, p: &Program) {
        let mut quick = std::mem::take(&mut self.quick);
        quick.retain(|id, known| {
            let usual = &self.codes[id];
            let better = |v: Val| usual.vals[v.0 as usize] == Kind::Any && matches!(known.vals[v.0 as usize], Kind::Small(_));
            // (The code of a task says what it holds at each place, for both.)
            !self.tasked.contains(id) && self.turned(p, *id).any(better)
        });
        for (id, known) in &mut quick {
            known.gives = self.codes[id].gives;
        }
        self.quick = quick;
    }

    /// The number of a function used as a value.
    pub fn number(&self, id: Id) -> u32 {
        1 + self.values.iter().position(|v| v.0 == id).expect("a function used as a value") as u32
    }
}

/// May this function of the language call one that it receives?
fn calls_others(name: &str) -> bool {
    // (A task may run where it is started, or where it is waited for.)
    if name == SPAWN_NAME || name.starts_with("await") {
        return true;
    }
    let sig = BUILTINS.iter().find(|b| b.name == name).map_or("", |b| b.sig);
    sig.split(['(', ' ', ')']).skip(1).any(|w| matches!(w, "f" | "key"))
}

/// The most values of a function made twice, and of one that runs its code
/// again and again.
const TWICE: usize = 300;
const TWICE_LOOP: usize = 3000;

/// Does it hold a loop?
fn turns(body: &Body) -> bool {
    let order = body.order();
    let place: HashMap<Block, usize> = order.iter().copied().zip(0..).collect();
    order.iter().any(|b| body.block(*b).end.gotos().into_iter().any(|g| place[&g.to] <= place[b]))
}

/// Does it calculate with this value, or compare it?
fn counts_with(body: &Body, v: Val) -> bool {
    body.blocks.iter().flat_map(|b| &b.insts).any(|i| match &i.op {
        Op::Binary(_, a, b) | Op::Range(a, b) => *a == v || *b == v,
        Op::Unary(UnOp::Neg, a) | Op::Index(_, a) => *a == v,
        Op::Test(a, Test::Same(Const::Int(_)) | Test::Between(..)) => *a == v,
        _ => false,
    })
}

pub fn find(p: &Program) -> Result<Facts, NotYet> {
    let once = found(p, HashMap::new(), &[])?;
    let small = once.twice(p);
    let facts = if small.is_empty() { once } else { found(p, small.clone(), &[])? };
    let quick: Vec<Id> = facts.order.iter().copied().filter(|id| facts.grows(p, *id)).collect();
    if quick.is_empty() {
        return Ok(facts);
    }
    let mut facts = found(p, small, &quick)?;
    facts.keep_quick(p);
    Ok(facts)
}

/// `small`: see `Facts::small`; `quick`: the code for `Facts::quick`, where
/// `a + b`, `a - b`, `a * b`, `a // b` and `-a` give numbers of 64 bits. (The
/// machine code goes on in the usual code when one of them does not.)
fn found(p: &Program, small: HashMap<Id, Vec<usize>>, quick: &[Id]) -> Result<Facts, NotYet> {
    let ints = p.modules.iter().flat_map(|m| m.bodies.iter().chain(&m.top)).flat_map(|b| written(b).into_iter().flatten());
    let (stops, at) = (kinds::stops(ints), Block(0));
    let mut f = Finder {
        p,
        facts: Facts { small, ..Facts::default() },
        functions: HashSet::new(),
        changed: true,
        channels: false,
        stops,
        at,
        quick: false,
    };
    f.channels = p.uses(|name| name == "channel");
    for m in &p.modules {
        f.functions.extend(m.defs.iter().map(|d| m.globals[d.0 .0 as usize].stored));
    }
    for (m, module) in p.modules.iter().enumerate() {
        for line in 0..module.top.len() {
            f.reach(Id::Line(m, line));
        }
    }
    // Again until nothing changes: a kind only goes from `Never` to one kind,
    // whose bounds only grow, through few steps, then to `Any`.
    while std::mem::take(&mut f.changed) {
        let mut i = 0;
        while i < f.facts.order.len() {
            f.code(f.facts.order[i])?;
            i += 1;
        }
        f.quick = true;
        for id in quick {
            f.quick(*id)?;
        }
        f.quick = false;
    }
    f.facts.nested = f.facts.order.iter().copied().filter(|id| nested(p, *id, &f.facts)).collect();
    f.too_large()?;
    f.tasks();
    Ok(f.facts)
}

struct Finder<'a> {
    p: &'a Program,
    facts: Facts,
    /// The names of the functions of the program.
    functions: HashSet<Sym>,
    changed: bool,
    /// Something it goes through may be a channel.
    channels: bool,
    /// See `kinds::stops`.
    stops: Vec<i64>,
    /// The block that it looks at.
    at: Block,
    /// Does it look at the code of `Facts::quick`?
    quick: bool,
}

/// What some code uses, in the functions it calls or makes too.
#[derive(Default)]
struct Used {
    /// Names with a value in memory.
    globals: Vec<Sym>,
    natives: Vec<u32>,
}

fn no<T>(what: String, span: Span) -> Result<T, NotYet> {
    Err(NotYet { what, span })
}

/// A value of the MIR that never exists when the program runs.
fn is_absent(k: Kind) -> bool {
    matches!(k, Kind::Range(_) | Kind::Arguments | Kind::Ctor)
}

/// Is this range only read by a `for`? (Then it is never made as a list.)
fn only_followed(body: &Body, range: Val) -> bool {
    body.blocks.iter().all(|b| {
        b.insts.iter().all(|i| matches!(i.op, Op::Items(_, 1)) || !i.op.reads().contains(&range)) && !b.end.reads().contains(&range)
    })
}

impl Finder<'_> {
    /// What the runtime must know of the tasks.
    fn tasks(&mut self) {
        let p = self.p;
        let start = body_name(Sym::new("")).to_string();
        let defs = p
            .modules
            .iter()
            .enumerate()
            .flat_map(|(m, module)| module.defs.iter().map(move |(g, f)| (module.globals[g.0 as usize].stored, Id::Fn(m, *f))));
        let tasks: Vec<(Sym, Id)> =
            defs.filter(|(name, id)| name.to_string().starts_with(&start) && self.facts.codes.contains_key(id)).collect();
        if tasks.is_empty() {
            if p.goes_on() {
                self.facts.tasked = self.facts.order.iter().copied().collect();
            }
            return;
        }
        let at = |name: &Sym| self.facts.globals.iter().position(|g| g == name).map(|i| i as u32);
        let places = |used: &Used| used.globals.iter().filter_map(at).collect::<Vec<u32>>();
        let list = tasks.iter().map(|(name, id)| {
            let used = self.used(*id);
            let apart = used.natives.iter().any(|n| starts_apart(at_place(*n)));
            Task { name: *name, id: *id, reads: places(&used), apart }
        });
        let list: Vec<Task> = list.collect();
        let again = self.facts.globals.iter().map(|g| self.again(*g).map(|used| places(&used))).collect();
        let mut todo: Vec<Id> = tasks.iter().map(|t| t.1).collect();
        let mut tasked: HashSet<Id> = todo.iter().copied().collect();
        while let Some(id) = todo.pop() {
            todo.extend(calls(p, id, &self.facts).into_iter().map(|c| c.0).filter(|c| tasked.insert(*c)));
        }
        let stops = tasked.clone();
        // (What such a function calls stops too: any of them.)
        if p.goes_on() {
            tasked.extend(&self.facts.order);
        }
        let endless = |id: &Id| {
            let (mut seen, mut todo) = (HashSet::new(), vec![*id]);
            while let Some(at) = todo.pop() {
                todo.extend(calls(p, at, &self.facts).into_iter().map(|c| c.0).filter(|c| seen.insert(*c)));
            }
            seen.contains(id)
        };
        self.facts.endless = stops.iter().copied().filter(endless).collect();
        (self.facts.tasks, self.facts.again, self.facts.tasked) = (list, again, tasked);
    }

    fn used(&self, from: Id) -> Used {
        let (mut out, mut seen, mut todo) = (Used::default(), HashSet::from([from]), vec![from]);
        while let Some(id) = todo.pop() {
            let module = &self.p.written[id.module()];
            let own = |f: &FnId| Id::Fn(id.module(), *f);
            let mut found: Vec<Id> = Vec::new();
            let call = |out: &mut Used, f: &Callee| match f {
                Callee::Fn(f) | Callee::Sibling(f) => Some(own(f)),
                Callee::Native(n) => {
                    out.natives.push(*n);
                    None
                }
                Callee::Val(_) => None,
            };
            let body = match id {
                Id::Line(_, i) => &module.top[i],
                Id::Fn(_, f) | Id::Small(_, f) => &module.bodies[f.0 as usize],
            };
            for b in &body.blocks {
                for i in &b.insts {
                    match &i.op {
                        Op::Closure(f, _) | Op::Sibling(f) => found.push(own(f)),
                        Op::Call(f, _) => found.extend(call(&mut out, f)),
                        Op::Global(g, _) | Op::Defined(g) | Op::SetGlobal(g, _) => {
                            let global = &module.globals[g.0 as usize];
                            match global.is {
                                Is::Fn(f) => found.push(own(&f)),
                                Is::Native(n) => out.natives.push(n.at),
                                Is::Value => {
                                    if !out.globals.contains(&global.stored) {
                                        out.globals.push(global.stored);
                                    }
                                    found.extend(self.home(global.stored));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if let End::TailCall { f, .. } = &b.end {
                    found.extend(call(&mut out, f));
                }
            }
            todo.extend(found.into_iter().filter(|id| seen.insert(*id)));
        }
        out
    }

    /// What the definition of this name uses, when its value may go to a task
    /// although it holds functions (`Interp::made_again`).
    fn again(&self, name: Sym) -> Option<Used> {
        if let Some((_, id)) = self.facts.shared.iter().find(|s| s.0 == name) {
            return Some(self.used(*id));
        }
        if self.p.before.iter().any(|b| b.0 == name) {
            return Some(Used::default());
        }
        if self.p.changed.contains(&name) {
            return None;
        }
        // The line `name = value`, and the value.
        let sets = |m: usize, op: &Op| match op {
            Op::SetGlobal(g, v) if self.p.modules[m].globals[g.0 as usize].stored == name => Some(*v),
            _ => None,
        };
        let lines = self.facts.order.iter().filter(|id| matches!(id, Id::Line(..)));
        let (line, value) = lines.copied().find_map(|id| {
            let insts = id.body(self.p).blocks.iter().flat_map(|b| &b.insts);
            Some((id, insts.filter_map(|i| sets(id.module(), &i.op)).next()?))
        })?;
        let used = self.used(line);
        let written = line.body(self.p).blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == value);
        let function = matches!(written.map(|i| &i.op), Some(Op::Closure(_, taken)) if taken.is_empty());
        let outside = |n: &u32| matches!(outside(at_place(*n)), Outside::Talks | Outside::Varies | Outside::Host);
        (function || !used.globals.iter().any(|g| self.p.changed.contains(g)) && !used.natives.iter().any(outside)).then_some(used)
    }

    fn too_large(&self) -> Result<(), NotYet> {
        for id in &self.facts.order {
            let body = id.body(self.p);
            if counts::too_large(body, &self.facts.codes[id].vals) {
                let line = || body.blocks.iter().flat_map(|b| &b.insts).map(|i| i.span.0).next();
                let at = body.def.as_ref().map(|d| d.span).or_else(line);
                return no(
                    t!(
                        "code that holds this many values at once (make several functions of it)",
                        "du code qui garde autant de valeurs à la fois (faites-en plusieurs fonctions)"
                    ),
                    at.unwrap_or_default(),
                );
            }
        }
        Ok(())
    }

    fn reach(&mut self, id: Id) {
        if !self.facts.codes.contains_key(&id) {
            let known = self.nothing(id);
            self.facts.codes.insert(id, known);
            self.facts.order.push(id);
            self.changed = true;
        }
    }

    /// What is certain of a code that nothing reaches yet.
    fn nothing(&self, id: Id) -> Known {
        let body = id.body(self.p);
        Known {
            vals: vec![Kind::Never; body.vals.len()],
            written: written(body),
            gives: Kind::Never,
            own: Kind::Never,
            lists: lists(body),
            made: functions(&self.p.modules[id.module()], body),
            ways: Ways::of(body),
            asked: asked(body),
            runs: vec![false; body.blocks.len()],
        }
    }

    /// The same code with numbers that stay small: it starts with the same arguments.
    fn quick(&mut self, id: Id) -> Result<(), NotYet> {
        if !self.facts.codes.contains_key(&id) {
            // (Not yet.)
            return Ok(());
        }
        if !self.facts.quick.contains_key(&id) {
            let known = self.nothing(id);
            self.facts.quick.insert(id, known);
        }
        let body = id.body(self.p);
        for v in body.starts.iter().flat_map(|b| &body.block(*b).params) {
            self.give(id, *v, self.facts.codes[&id].vals[v.0 as usize]);
        }
        self.code(id)
    }

    /// What is certain of the code that it looks at.
    fn known(&self, id: Id) -> &Known {
        if self.quick {
            &self.facts.quick[&id]
        } else {
            &self.facts.codes[&id]
        }
    }

    fn known_mut(&mut self, id: Id) -> &mut Known {
        let all = if self.quick { &mut self.facts.quick } else { &mut self.facts.codes };
        all.get_mut(&id).expect("reached")
    }

    fn run(&mut self, id: Id, b: Block) {
        self.changed |= !std::mem::replace(&mut self.known_mut(id).runs[b.0 as usize], true);
    }

    /// A value of the code that it looks at may be this.
    fn give(&mut self, id: Id, v: Val, k: Kind) {
        let mut slot = self.known(id).vals[v.0 as usize];
        self.changed |= add(&mut slot, k, &self.stops);
        self.known_mut(id).vals[v.0 as usize] = slot;
    }

    /// An argument of a function called may be this.
    fn receive(&mut self, id: Id, v: Val, k: Kind) {
        let slot = &mut self.facts.codes.get_mut(&id).expect("reached").vals[v.0 as usize];
        self.changed |= add(slot, k, &self.stops);
    }

    fn gives(&mut self, id: Id, k: Kind) {
        let known = self.facts.codes.get_mut(&id).expect("reached");
        self.changed |= add(&mut known.gives, k, &self.stops);
    }

    fn gives_itself(&mut self, id: Id, k: Kind) {
        let known = self.facts.codes.get_mut(&id).expect("reached");
        self.changed |= add(&mut known.own, k, &self.stops);
        self.gives(id, k);
    }

    fn code(&mut self, id: Id) -> Result<(), NotYet> {
        let p = self.p;
        let (module, body) = (&p.modules[id.module()], id.body(p));
        for start in &body.starts {
            self.run(id, *start);
        }
        for at in body.order() {
            if !self.known(id).runs[at.0 as usize] {
                continue;
            }
            let block = body.block(at);
            self.at = at;
            for i in &block.insts {
                let k = self.op(id, module, body, &i.op, i.out, i.span)?;
                self.give(id, i.out, k);
            }
            self.end(id, body, &block.end)?;
            for next in self.known(id).next(&block.end) {
                self.run(id, next);
            }
        }
        Ok(())
    }

    /// What `v` is in the block that it looks at.
    fn kind(&self, id: Id, v: Val) -> Kind {
        self.known(id).there(self.at, v)
    }

    /// The kind of a value that something reads.
    fn read(&self, id: Id, v: Val, span: Span) -> Result<Kind, NotYet> {
        match self.kind(id, v) {
            Kind::Ctor => no(t!("a constructor used as a value", "un constructeur utilisé comme valeur"), span),
            k if is_absent(k) => no(t!("a list used in this way", "une liste utilisée de cette façon"), span),
            k => Ok(k),
        }
    }

    fn op(&mut self, id: Id, module: &Module, body: &Body, op: &Op, out: Val, (span, _): (Span, Span)) -> Result<Kind, NotYet> {
        Ok(match op {
            Op::Const(c) => match c {
                Const::Unit => Kind::Unit,
                Const::Bool(_) => Kind::Bool,
                Const::Int(n) => Kind::Small(Bounds::one(*n)),
                Const::Float(_) => Kind::Float,
                Const::Big(_) | Const::Text(_) | Const::Symbol(_) => Kind::Any,
            },
            Op::Global(g, _) => {
                let global = &module.globals[g.0 as usize];
                let name = global.stored;
                match global.is {
                    Is::Fn(f) => return Ok(self.escape(Id::Fn(id.module(), f), &[])),
                    Is::Native(_) => return Ok(Kind::Any),
                    Is::Value if self.functions.contains(&name) => {
                        let Some(f) = self.home(name).filter(|f| f.module() != id.module()) else {
                            return no(
                                t!("`{}`, a function whose name changes", "`{}`, une fonction dont le nom change", name.shown()),
                                span,
                            );
                        };
                        self.escape(f, &[]);
                        self.global(name, span)?;
                        if self.facts.shared.iter().all(|s| s.0 != name) {
                            self.facts.shared.push((name, f));
                            self.facts.global.insert(name, Kind::Any);
                            self.changed = true;
                        }
                    }
                    Is::Value => {}
                }
                if let Some(n) = self.p.ctor.get(&name) {
                    let ctor = &self.p.ctors[*n];
                    // (Without fields, it is a value.)
                    if ctor.fields.is_empty() {
                        return Ok(Kind::Any);
                    }
                    let condition = self.p.conditions[*n].filter(|_| !self.rule_here(id, *n));
                    if only_called(body, out, ctor.fields.len()) && condition.is_none() {
                        return Ok(Kind::Ctor);
                    }
                    // (What makes a value of it then asks its condition.)
                    if let Some(f) = self.p.conditions[*n] {
                        self.escape(f, &[]);
                    }
                    return Ok(Kind::Any);
                }
                self.global(name, span)?
            }
            Op::Defined(g) => {
                let name = module.globals[g.0 as usize].stored;
                if !self.p.ctor.contains_key(&name) {
                    self.global(name, span)?;
                }
                Kind::Bool
            }
            Op::SetGlobal(g, v) => {
                let k = self.read(id, *v, place(body, *v))?;
                let name = module.globals[g.0 as usize].stored;
                self.global(name, span)?;
                let slot = self.facts.global.get_mut(&name).expect("just there");
                self.changed |= add(slot, k, &self.stops);
                Kind::Unit
            }
            Op::Unary(op, x) => match (op, self.read(id, *x, span)?) {
                (UnOp::Not, _) => Kind::Bool,
                (UnOp::Neg, k) => self.small(kinds::minus(k), &[k]),
            },
            Op::Binary(op, a, b) => {
                let ka = self.read(id, *a, span)?;
                let kb = match self.kind(id, *b) {
                    Kind::Arguments => self.list(id, *b),
                    _ => self.read(id, *b, span)?,
                };
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::IntDiv => self.small(kinds::binary(*op, ka, kb), &[ka, kb]),
                    _ => kinds::binary(*op, ka, kb),
                }
            }
            Op::Range(a, b) => {
                // The numbers go up from the first one; `a..b` stops when there
                // are more than `MAX_LIST`.
                let numbers = match (self.read(id, *a, span)?, self.read(id, *b, span)?) {
                    (Kind::Never, _) | (_, Kind::Never) => return Ok(Kind::Never),
                    (Kind::Small(a), b) => a.hi.checked_add(MAX_LIST as i64).map(|most| {
                        let last = if let Kind::Small(b) = b { b.hi.min(most) } else { most };
                        Bounds::new(a.lo, last.max(a.lo))
                    }),
                    _ => None,
                };
                match only_followed(body, out) {
                    true => Kind::Range(numbers),
                    false => numbers.map_or(Kind::LIST, |s| Kind::list(Kind::Small(s))),
                }
            }
            Op::Items(x, names) => match self.kind(id, *x) {
                k @ (Kind::Range(_) | Kind::Never | Kind::List(_)) if *names == 1 => k,
                Kind::Any if *names == 1 && self.channels => Kind::Any,
                _ => Kind::LIST,
            },
            Op::Test(x, t) => {
                if !matches!(t, Test::Callable) {
                    self.read(id, *x, span)?;
                }
                Kind::Bool
            }
            Op::List(vs) => {
                vs.iter().try_for_each(|v| self.read(id, *v, span).map(drop))?;
                if only_refused(body, out) || only_added(body, out) {
                    Kind::Arguments
                } else {
                    self.list(id, out)
                }
            }
            Op::Append(l, x, spread) => {
                let (l, x) = (self.read(id, *l, span)?, self.read(id, *x, span)?);
                match (l, spread) {
                    (Kind::List(of), Spread::One) => Kind::List(of.with(x)),
                    (l @ Kind::List(_), Spread::All) if x.is_list() => l.join(x),
                    _ => Kind::LIST,
                }
            }
            Op::Sized(l) => self.read(id, *l, span)?,
            Op::Index(x, i) => {
                self.read(id, *i, span)?;
                element(self.read(id, *x, span)?)
            }
            Op::Part(x, _) => element(self.read(id, *x, span)?),
            Op::Rest(x, _) => self.read(id, *x, span)?,
            Op::Change { from, path, op, value } => {
                let k = self.read(id, *from, span)?;
                let new = self.read(id, *value, span)?;
                let mut way = Vec::with_capacity(path.len());
                for step in path {
                    way.push(match step {
                        Step::Index(i, ..) => {
                            self.read(id, *i, span)?;
                            Some(())
                        }
                        Step::Field(..) => None,
                    });
                }
                kinds::changed(k, &way, &|old| op.map_or(new, |(op, _)| kinds::binary(op, old, new)))
            }
            Op::Text(vs) => {
                vs.iter().try_for_each(|v| self.read(id, *v, span).map(drop))?;
                Kind::Any
            }
            Op::Call(f, args) => self.call(id, f, args, Some(out), span)?,
            Op::Turn => Kind::Unit,
            Op::Closure(f, taken) => {
                let kinds = taken.iter().map(|v| self.read(id, *v, span)).collect::<Result<Vec<_>, _>>()?;
                self.escape(Id::Fn(id.module(), *f), &kinds)
            }
            Op::Captured(_) | Op::Sibling(_) => {
                return no(t!("a function used as a value in this way", "une fonction utilisée comme valeur de cette façon"), span)
            }
            Op::Record(fields) => {
                fields.iter().try_for_each(|(_, v)| self.read(id, *v, span).map(drop))?;
                Kind::Any
            }
            Op::With(r, fields) => {
                self.read(id, *r, span)?;
                fields.iter().try_for_each(|(_, v)| self.read(id, *v, span).map(drop))?;
                Kind::Any
            }
            Op::Merge(a, b) => {
                self.read(id, *a, span)?;
                self.read(id, *b, span)?;
                Kind::Any
            }
            Op::Field(x, _) => {
                self.read(id, *x, span)?;
                Kind::Any
            }
        })
    }

    /// This function is a value, that takes these ones from around it: any
    /// code may call it, with any values.
    fn escape(&mut self, id: Id, taken: &[Kind]) -> Kind {
        self.reach(id);
        if self.facts.values.iter().all(|v| v.0 != id) {
            self.facts.values.push((id, taken.len()));
        }
        let body = id.body(self.p);
        for start in &body.starts {
            let params = &body.block(*start).params;
            let own = params.len() - taken.len();
            let kinds = std::iter::repeat_n(Kind::Any, own).chain(taken.iter().copied());
            params.iter().zip(kinds).for_each(|(p, k)| self.receive(id, *p, k));
        }
        self.gives(id, Kind::Any);
        Kind::Any
    }

    /// The function of this name, when it is always the same one.
    fn home(&self, name: Sym) -> Option<Id> {
        let all = self.p.modules.iter().enumerate().flat_map(|(n, m)| m.defs.iter().map(move |d| (n, &m.globals[d.0 .0 as usize], d.1)));
        let mut all = all.filter(|(_, g, _)| g.stored == name);
        let (m, global, f) = all.next()?;
        (all.next().is_none() && matches!(global.is, Is::Fn(_))).then_some(Id::Fn(m, f))
    }

    /// The kind of a name of the program, which has a value in memory.
    fn global(&mut self, name: Sym, span: Span) -> Result<Kind, NotYet> {
        if !self.facts.global.contains_key(&name) {
            let k = match self.p.before.iter().find(|b| b.0 == name) {
                Some((_, Some(_))) => Kind::Float,
                // (Before it has a value here, its name means that function.)
                Some(_) if BUILTINS.iter().any(|b| *b.name == *name.name()) => Kind::Any,
                Some(_) => return no(t!("`{}` used as a value", "`{}` utilisé comme valeur", name.shown()), span),
                None => Kind::Never,
            };
            self.facts.global.insert(name, k);
            self.facts.globals.push(name);
        }
        Ok(self.facts.global[&name])
    }

    /// `out`: the value of the call; none in tail position.
    #[allow(clippy::too_many_arguments)]
    fn call(&mut self, id: Id, f: &Callee, args: &[Val], out: Option<Val>, span: Span) -> Result<Kind, NotYet> {
        let kinds = args.iter().map(|a| self.read(id, *a, span)).collect::<Result<Vec<_>, _>>()?;
        match f {
            Callee::Fn(g) => {
                let which = self.facts.which(id, *g, &kinds);
                for (i, k) in kinds.iter().enumerate() {
                    match k {
                        Kind::Any => drop(self.facts.any.insert((Id::Fn(id.module(), *g), i))),
                        Kind::Small(_) | Kind::Never => {}
                        _ => drop(self.facts.other.insert((Id::Fn(id.module(), *g), i))),
                    }
                }
                let mut gives = Kind::Never;
                for to in which.all() {
                    self.reach(to);
                    let params = &to.body(self.p).block(start(to.body(self.p), args.len())).params;
                    for (i, (p, k)) in params.iter().zip(&kinds).enumerate() {
                        let small = matches!(to, Id::Small(..)) && *k == Kind::Any;
                        let small = small && self.facts.small[&Id::Fn(id.module(), *g)].contains(&i);
                        self.receive(to, *p, if small { Kind::SMALL } else { *k });
                    }
                    gives = gives.join(self.facts.codes[&to].gives);
                }
                // (Written in place, it gives a number of 64 bits, or the
                // machine code goes on in the usual code.)
                if self.quick && gives == Kind::Any {
                    if let Some(plan) = inline::plan(self.p, Id::Fn(id.module(), *g), &kinds) {
                        return Ok(plan.gives);
                    }
                }
                Ok(gives)
            }
            Callee::Native(n) => {
                let wrong = out.and_then(|out| self.p.loops[id.module()].errors.get(&(id.at(), out)));
                if let Some(wrong) = wrong {
                    return Ok(gives_when_wrong(wrong, at_place(*n).name));
                }
                let f = args.last().map_or(Kind::Any, |f| self.answers(id, *f));
                Ok(kinds::native(at_place(*n).name, &kinds, f))
            }
            Callee::Sibling(_) => {
                no(t!("a function used as a value in this way", "une fonction utilisée comme valeur de cette façon"), span)
            }
            Callee::Val(v) if self.kind(id, *v) == Kind::Ctor => Ok(Kind::Any),
            // (Another value is not a function: an error when it runs.)
            Callee::Val(v) => Ok(if self.kind(id, *v) == Kind::Any { Kind::Any } else { Kind::Never }),
        }
    }

    /// What a calculation on these gives, when it gives `k` for sure.
    fn small(&self, k: Kind, of: &[Kind]) -> Kind {
        if self.quick && k == Kind::Any && of.iter().all(|k| matches!(k, Kind::Small(_))) {
            return Kind::SMALL;
        }
        k
    }

    /// The kind of a list written in the program.
    fn list(&self, id: Id, list: Val) -> Kind {
        let elements = self.known(id).lists.get(&list);
        let of = elements.into_iter().flatten().fold(Of::none(), |of, v| of.with(self.kind(id, *v)));
        if elements.is_some() {
            Kind::List(of)
        } else {
            Kind::LIST
        }
    }

    /// What this function gives, when it is known.
    fn answers(&self, id: Id, f: Val) -> Kind {
        let made = self.known(id).made.get(&f).map(|f| Id::Fn(id.module(), *f));
        made.and_then(|f| self.facts.codes.get(&f)).map_or(Kind::Any, |f| f.own)
    }

    /// Does `functions` check the condition of this constructor in this code?
    fn rule_here(&self, id: Id, ctor: usize) -> bool {
        let name = Sym::new(&self.p.ctors[ctor].stored);
        let types = &self.p.modules[id.module()].types;
        types.iter().any(|t| t.variants.iter().any(|v| v.0 == name)) && self.p.loops[id.module()].done.contains(&id.at())
    }

    fn end(&mut self, id: Id, body: &Body, end: &End) -> Result<(), NotYet> {
        // (Where a value goes to another block has no place of its own.)
        let near = |v: Val| place(body, v);
        let runs = self.known(id).next(end);
        for (n, goto) in end.gotos().into_iter().enumerate() {
            if !runs.contains(&goto.to) {
                continue;
            }
            let params = &body.block(goto.to).params;
            if let (0, End::Next { list, .. }) = (n, end) {
                let elem = match self.kind(id, *list) {
                    Kind::Range(Some(s)) => Kind::Small(s),
                    Kind::Range(None) => Kind::Any,
                    k => element(k),
                };
                self.give(id, params[0], elem);
                self.give(id, params[1], Kind::Small(kinds::TURNS));
            }
            for (p, a) in params[end.given(n)..].iter().zip(&goto.args) {
                // (The place is looked for in the whole body: only for a refusal.)
                let k = match self.kind(id, *a) {
                    k if is_absent(k) => self.read(id, *a, near(*a))?,
                    k => k,
                };
                self.give(id, *p, k);
            }
        }
        match end {
            End::Goto(_) | End::Next { .. } => {}
            End::If(v, _, _, span) => drop(self.read(id, *v, *span)?),
            End::Return(v) => {
                let k = self.read(id, *v, near(*v))?;
                self.gives_itself(id, k);
            }
            End::TailCall { f, args, test, span } => {
                let k = self.call(id, f, args, None, *span)?;
                self.gives(id, k);
                let kinds: Vec<Kind> = args.iter().map(|a| self.kind(id, *a)).collect();
                let called = if let Callee::Fn(g) = f { Some(self.facts.which(id, *g, &kinds)) } else { None };
                // (A function that calls itself has just given these arguments new kinds, maybe.)
                called.into_iter().flat_map(Which::all).for_each(|f| self.reach(f));
                let own = called.map_or(k, |f| f.all().fold(Kind::Never, |k, f| k.join(self.facts.codes[&f].own)));
                self.gives_itself(id, own);
                if *test {
                    self.gives_itself(id, Kind::Bool);
                }
                // The function called gives its value in the same way.
                let k = self.facts.codes[&id].gives;
                called.into_iter().flat_map(Which::all).for_each(|f| self.gives(f, k));
            }
            End::Fail(Why::NoClause | Why::Rule(_), ..) => {}
            End::Fail(_, v, span) => drop(self.read(id, *v, *span)?),
        }
        Ok(())
    }
}

/// Adds a kind to what a place may have; does it change?
fn add(slot: &mut Kind, k: Kind, stops: &[i64]) -> bool {
    let new = slot.join(k);
    if new == *slot {
        return false;
    }
    *slot = new.wider(*slot, stops);
    true
}

/// One of the values that this one is made of.
fn element(k: Kind) -> Kind {
    match k {
        Kind::List(of) => of.element(),
        Kind::Never => Kind::Never,
        _ => Kind::Any,
    }
}

/// The number of the constructor that this value of the code `id` is.
pub fn constructor(p: &Program, id: Id, v: Val) -> Option<usize> {
    let mut insts = id.body(p).blocks.iter().flat_map(|b| &b.insts);
    match insts.find(|i| i.out == v)?.op {
        Op::Global(g, _) => p.ctor.get(&p.modules[id.module()].globals[g.0 as usize].stored).copied(),
        _ => None,
    }
}

/// What a call of `Loops::errors` gives when it is not an error: something
/// empty, that has nothing to call.
fn gives_when_wrong(wrong: &Wrong, name: &str) -> Kind {
    match wrong.what {
        What::Key => Kind::Unit,
        What::Answer => Kind::Never,
        What::Value => {
            let (min, max) = wrong.takes;
            let takes = |n: u32| (min..=max).contains(&n);
            let all = match name {
                "fold" | "scan" => takes(2),
                "each" | "filter" | "reject" => takes(1) && takes(2),
                _ => takes(1),
            };
            // (`map(None f)`)
            if all && name != "map" {
                Kind::Never
            } else {
                Kind::Any
            }
        }
    }
}

/// The lists written in this code, and their elements.
fn lists(body: &Body) -> HashMap<Val, Vec<Val>> {
    let insts = body.blocks.iter().flat_map(|b| &b.insts);
    insts.filter_map(|i| if let Op::List(vs) = &i.op { Some((i.out, vs.clone())) } else { None }).collect()
}

/// The functions made in this code, or read by their name.
fn functions(module: &Module, body: &Body) -> HashMap<Val, FnId> {
    let insts = body.blocks.iter().flat_map(|b| &b.insts);
    let function = |op: &Op| match op {
        Op::Closure(f, _) => Some(*f),
        Op::Global(g, _) => match module.globals[g.0 as usize].is {
            Is::Fn(f) => Some(f),
            _ => None,
        },
        _ => None,
    };
    insts.filter_map(|i| Some((i.out, function(&i.op)?))).collect()
}

/// The values that questions of patterns answer.
fn asked(body: &Body) -> HashMap<Val, (Val, Test)> {
    let insts = body.blocks.iter().flat_map(|b| &b.insts);
    insts.filter_map(|i| if let Op::Test(x, t) = &i.op { Some((i.out, (*x, t.clone()))) } else { None }).collect()
}

/// May a call of `id` be in progress under another one?
fn nested(p: &Program, id: Id, facts: &Facts) -> bool {
    // The functions in progress under it, and whether a call of the way keeps
    // the one that calls.
    let (mut seen, mut todo) = (HashSet::new(), vec![(id, false)]);
    while let Some((at, kept)) = todo.pop() {
        for (to, last) in calls(p, at, facts) {
            let next = (to, kept || !last);
            if next == (id, true) {
                return true;
            }
            if seen.insert(next) {
                todo.push(next);
            }
        }
    }
    false
}

/// Where a call with `n` arguments starts.
pub fn start(body: &Body, n: usize) -> Block {
    body.starts[body.arity() - n]
}

/// The functions that this code calls, and whether the call replaces it. A
/// value may be any of `facts.values`.
fn calls(p: &Program, id: Id, facts: &Facts) -> Vec<(Id, bool)> {
    let values = &facts.values;
    let body = id.body(p);
    let mut out = Vec::new();
    let mut add = |f: &Callee, last: bool| match f {
        Callee::Fn(f) => {
            let all = [Id::Fn(id.module(), *f), Id::Small(id.module(), *f)];
            out.extend(all.into_iter().filter(|f| facts.codes.contains_key(f)).map(|f| (f, last)));
        }
        Callee::Native(n) if calls_others(at_place(*n).name) => out.extend(values.iter().map(|v| (v.0, false))),
        Callee::Val(f) => match constructor(p, id, *f) {
            Some(n) => out.extend(p.conditions[n].map(|f| (f, last))),
            None => out.extend(values.iter().map(|v| (v.0, last))),
        },
        _ => {}
    };
    for b in body.order().into_iter().map(|b| body.block(b)) {
        for i in &b.insts {
            if let Op::Call(f, _) = &i.op {
                add(f, false);
            }
        }
        if let End::TailCall { f, .. } = &b.end {
            add(f, true);
        }
    }
    out
}

/// Is this value only called, with `n` arguments?
fn only_called(body: &Body, v: Val, n: usize) -> bool {
    let call = |f: &Callee, args: &[Val]| !args.contains(&v) && (*f != Callee::Val(v) || args.len() == n);
    body.blocks.iter().all(|b| {
        let insts = b.insts.iter().all(|i| match &i.op {
            Op::Call(f, args) => call(f, args),
            op => !op.reads().contains(&v),
        });
        let end = match &b.end {
            End::TailCall { f, args, .. } => call(f, args),
            end => !end.reads().contains(&v) && end.gotos().iter().all(|g| !g.args.contains(&v)),
        };
        insts && end
    })
}

/// Where `v` is computed; for a parameter of a block, the function.
fn place(body: &Body, v: Val) -> Span {
    let inst = body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == v);
    inst.map(|i| i.span.0).or(body.def.as_ref().map(|d| d.span)).unwrap_or_default()
}

/// For each value, the whole number that it surely is.
fn written(body: &Body) -> Vec<Option<i64>> {
    let mut out = vec![None; body.vals.len()];
    for i in body.blocks.iter().flat_map(|b| &b.insts) {
        if let Op::Const(Const::Int(n)) = i.op {
            out[i.out.0 as usize] = Some(n);
        }
    }
    out
}

/// Is this list only what `xs + [x]` adds, just after? (Then it is never made.)
fn only_added(body: &Body, list: Val) -> bool {
    let reads =
        |b: &BlockData| b.insts.iter().filter(|i| i.op.reads().contains(&list)).count() + usize::from(b.end.reads().contains(&list));
    let added = |b: &BlockData| {
        let at = b.insts.iter().position(|i| i.out == list);
        let next = at.and_then(|at| b.insts.get(at + 1));
        next.is_some_and(|i| matches!(i.op, Op::Binary(BinOp::Add, a, b) if b == list && a != list))
    };
    body.blocks.iter().any(added) && body.blocks.iter().map(reads).sum::<usize>() == 1
}

/// Is this list only the arguments that no definition accepts?
fn only_refused(body: &Body, list: Val) -> bool {
    body.blocks.iter().all(|b| {
        b.insts.iter().all(|i| !i.op.reads().contains(&list))
            && (!b.end.reads().contains(&list) || matches!(b.end, End::Fail(Why::NoClause | Why::Rule(_), ..)))
    })
}
