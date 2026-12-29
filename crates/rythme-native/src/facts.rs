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
use rythme_ir::mir::{Block, BlockData, Body, Callee, End, Module, Op, Test, Val, Why};
use rythme_ir::syntax::{BinOp, Span, Sym, UnOp};

use crate::functions::{At, What, Wrong};
use crate::{counts, NotYet, Program};

/// How a value travels in the machine code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// No value comes here.
    Never,
    Unit,
    Bool,
    /// A whole number of 64 bits, for sure. (An `Int` of the MIR may be larger.)
    Small,
    Float,
    List,
    /// One of these, a large number, a text, a symbol, a record, a value of a
    /// `type`, a dict or a set: known when it runs.
    Any,
    /// `a..b` for a `for`, never made as a list; its numbers are `Small`.
    Range(bool),
    /// The arguments that no definition accepts, for the message.
    Arguments,
    /// A constructor, to call.
    Ctor,
}

impl Kind {
    fn join(self, other: Kind) -> Kind {
        match (self, other) {
            (Kind::Never, k) | (k, Kind::Never) => k,
            (a, b) if a == b => a,
            _ => Kind::Any,
        }
    }

    /// May it be a value that is counted, or hold one (the start of a range)?
    pub fn counted(self) -> bool {
        matches!(self, Kind::Any | Kind::List | Kind::Never | Kind::Range(false))
    }
}

/// Some code of the program: a function, or a line outside of any.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Id {
    Line(usize, usize),
    Fn(usize, FnId),
}

impl Id {
    /// The same, for `functions`.
    pub fn at(self) -> At {
        match self {
            Id::Line(_, i) => At::Line(i),
            Id::Fn(_, f) => At::Fn(f),
        }
    }

    pub fn module(self) -> usize {
        match self {
            Id::Line(m, _) | Id::Fn(m, _) => m,
        }
    }

    pub fn body(self, p: &Program) -> &Body {
        match self {
            Id::Line(m, i) => &p.modules[m].top[i],
            Id::Fn(m, f) => &p.modules[m].bodies[f.0 as usize],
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
        (Test::List { n: 0, more: true }, Kind::List) => Some(true),
        (Test::List { .. }, Kind::List) => None,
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
    /// The number of a function used as a value.
    pub fn number(&self, id: Id) -> u32 {
        1 + self.values.iter().position(|v| v.0 == id).expect("a function used as a value") as u32
    }
}

/// What these functions of the language surely give; the others: any value.
const GIVES: [(&str, Kind); 61] = [
    ("print", Kind::Unit),
    ("args", Kind::List),
    ("float", Kind::Float),
    ("len", Kind::Small),
    ("count", Kind::Small),
    ("is_empty", Kind::Bool),
    ("contains", Kind::Bool),
    ("set_at", Kind::List),
    ("insert_at", Kind::List),
    ("remove_at", Kind::List),
    ("sort", Kind::List),
    ("unique", Kind::List),
    ("zip", Kind::List),
    ("enumerate", Kind::List),
    ("flatten", Kind::List),
    ("shuffle", Kind::List),
    ("chunks", Kind::List),
    ("windows", Kind::List),
    ("split_at", Kind::List),
    ("keys", Kind::List),
    ("values", Kind::List),
    ("entries", Kind::List),
    ("split", Kind::List),
    ("chars", Kind::List),
    ("lines", Kind::List),
    ("words", Kind::List),
    ("starts_with", Kind::Bool),
    ("ends_with", Kind::Bool),
    ("is_digit", Kind::Bool),
    ("is_letter", Kind::Bool),
    ("is_space", Kind::Bool),
    ("is_even", Kind::Bool),
    ("is_odd", Kind::Bool),
    ("is_subset", Kind::Bool),
    ("is_disjoint", Kind::Bool),
    ("is_some", Kind::Bool),
    ("is_none", Kind::Bool),
    ("is_ok", Kind::Bool),
    ("is_err", Kind::Bool),
    ("is_nan", Kind::Bool),
    ("is_finite", Kind::Bool),
    ("sqrt", Kind::Float),
    ("sin", Kind::Float),
    ("cos", Kind::Float),
    ("tan", Kind::Float),
    ("asin", Kind::Float),
    ("acos", Kind::Float),
    ("atan", Kind::Float),
    ("log", Kind::Float),
    ("exp", Kind::Float),
    ("cbrt", Kind::Float),
    ("hypot", Kind::Float),
    ("time", Kind::Float),
    ("char_code", Kind::Small),
    ("assert", Kind::Unit),
    ("assert_eq", Kind::Unit),
    ("random_seed", Kind::Unit),
    ("await_all", Kind::List),
    ("cancel", Kind::Unit),
    ("send", Kind::Unit),
    ("close", Kind::Unit),
];

/// Those that need the text of the program (`help`), a window, or to go on after
/// an error of a function of the program.
const REFUSED: [&str; 5] = ["help", "check_all", "serve", "play", "app"];

/// What the function of the language of this name gives, when it is supported.
/// `first`: the kind of its first argument.
pub fn native(name: &str, first: Option<Kind>) -> Option<Kind> {
    match name {
        // (On a set, a set.)
        "push" => Some(if first == Some(Kind::List) { Kind::List } else { Kind::Any }),
        "reverse" | "take" | "drop" | "slice" | "step_by" if first == Some(Kind::List) => Some(Kind::List),
        // (`log` of a large number... are Floats too.)
        name if REFUSED.contains(&name) => None,
        name => Some(GIVES.iter().find(|n| n.0 == name).map_or(Kind::Any, |n| n.1)),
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

pub fn find(p: &Program) -> Result<Facts, NotYet> {
    let mut f = Finder { p, facts: Facts::default(), functions: HashSet::new(), changed: true, channels: false };
    f.channels = p.modules.iter().flat_map(|m| &m.globals).any(|g| matches!(g.is, Is::Native(n) if at_place(n.at).name == "channel"));
    for m in &p.modules {
        f.functions.extend(m.defs.iter().map(|d| m.globals[d.0 .0 as usize].stored));
    }
    for (m, module) in p.modules.iter().enumerate() {
        for line in 0..module.top.len() {
            f.reach(Id::Line(m, line));
        }
    }
    // Again until nothing changes: a kind only goes from `Never` to one kind,
    // then to `Any`.
    while std::mem::take(&mut f.changed) {
        let mut i = 0;
        while i < f.facts.order.len() {
            f.code(f.facts.order[i])?;
            i += 1;
        }
    }
    f.facts.nested = f.facts.order.iter().copied().filter(|id| nested(p, *id, &f.facts.values)).collect();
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
        let defs = p.modules.iter().enumerate().flat_map(|(m, module)| {
            module.defs.iter().map(move |(g, f)| (module.globals[g.0 as usize].stored, Id::Fn(m, *f)))
        });
        let tasks: Vec<(Sym, Id)> =
            defs.filter(|(name, id)| name.to_string().starts_with(&start) && self.facts.codes.contains_key(id)).collect();
        if tasks.is_empty() {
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
            todo.extend(calls(p, id, &self.facts.values).into_iter().map(|c| c.0).filter(|c| tasked.insert(*c)));
        }
        let endless = |id: &Id| {
            let (mut seen, mut todo) = (HashSet::new(), vec![*id]);
            while let Some(at) = todo.pop() {
                todo.extend(calls(p, at, &self.facts.values).into_iter().map(|c| c.0).filter(|c| seen.insert(*c)));
            }
            seen.contains(id)
        };
        self.facts.endless = tasked.iter().copied().filter(endless).collect();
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
                Id::Fn(_, f) => &module.bodies[f.0 as usize],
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
            let vals = vec![Kind::Never; id.body(self.p).vals.len()];
            let body = id.body(self.p);
            let known =
                Known { vals, written: written(body), gives: Kind::Never, asked: asked(body), runs: vec![false; body.blocks.len()] };
            self.facts.codes.insert(id, known);
            self.facts.order.push(id);
            self.changed = true;
        }
    }

    fn run(&mut self, id: Id, b: Block) {
        let runs = &mut self.facts.codes.get_mut(&id).expect("reached").runs[b.0 as usize];
        self.changed |= !std::mem::replace(runs, true);
    }

    fn give(&mut self, id: Id, v: Val, k: Kind) {
        let slot = &mut self.facts.codes.get_mut(&id).expect("reached").vals[v.0 as usize];
        let new = slot.join(k);
        self.changed |= new != *slot;
        *slot = new;
    }

    fn gives(&mut self, id: Id, k: Kind) {
        let slot = &mut self.facts.codes.get_mut(&id).expect("reached").gives;
        let new = slot.join(k);
        self.changed |= new != *slot;
        *slot = new;
    }

    fn code(&mut self, id: Id) -> Result<(), NotYet> {
        let p = self.p;
        let (module, body) = (&p.modules[id.module()], id.body(p));
        for start in &body.starts {
            self.run(id, *start);
        }
        for at in body.order() {
            if !self.facts.codes[&id].runs[at.0 as usize] {
                continue;
            }
            let block = body.block(at);
            for i in &block.insts {
                let k = self.op(id, module, body, &i.op, i.out, i.span)?;
                self.give(id, i.out, k);
            }
            self.end(id, body, &block.end)?;
            for next in self.facts.codes[&id].next(&block.end) {
                self.run(id, next);
            }
        }
        Ok(())
    }

    /// The whole number that `v` surely is.
    fn constant(&self, id: Id, v: Val) -> Option<i64> {
        self.facts.codes[&id].written[v.0 as usize]
    }

    fn kind(&self, id: Id, v: Val) -> Kind {
        self.facts.codes[&id].vals[v.0 as usize]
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
                Const::Int(_) => Kind::Small,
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
                                t!(
                                    "`{}`, a function whose name changes",
                                    "`{}`, une fonction dont le nom change",
                                    name.shown()
                                ),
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
                    if only_called(body, out, ctor.fields.len()) {
                        return Ok(Kind::Ctor);
                    }
                    if ctor.rule.is_some() {
                        return no(
                            t!(
                                "`{}`, whose type has a condition (`where`), used as a value",
                                "`{}`, dont le type a une condition (`where`), utilisé comme valeur",
                                name.shown()
                            ),
                            span,
                        );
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
                let new = self.facts.global[&name].join(k);
                self.changed |= self.facts.global.insert(name, new) != Some(new);
                Kind::Unit
            }
            Op::Unary(op, x) => match (op, self.read(id, *x, span)?) {
                (UnOp::Not, _) => Kind::Bool,
                (UnOp::Neg, Kind::Float) => Kind::Float,
                (UnOp::Neg, Kind::Never) => Kind::Never,
                (UnOp::Neg, _) => Kind::Any,
            },
            Op::Binary(op, a, b) => {
                let ka = self.read(id, *a, span)?;
                let kb = match self.kind(id, *b) {
                    Kind::Arguments => Kind::List,
                    _ => self.read(id, *b, span)?,
                };
                let positive = self.constant(id, *b).is_some_and(|n| n > 0);
                binary(*op, ka, kb, positive)
            }
            Op::Range(a, b) => {
                self.read(id, *a, span)?;
                self.read(id, *b, span)?;
                if !only_followed(body, out) {
                    return Ok(Kind::List);
                }
                // The numbers go up from the first one; `a..b` stops when there
                // are more than `MAX_LIST`.
                Kind::Range(self.constant(id, *a).is_some_and(|n| n < i64::MAX - MAX_LIST as i64))
            }
            Op::Items(x, names) => match self.kind(id, *x) {
                k @ (Kind::Range(_) | Kind::Never) if *names == 1 => k,
                Kind::Any if *names == 1 && self.channels => Kind::Any,
                _ => Kind::List,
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
                    Kind::List
                }
            }
            Op::Append(l, x, _) => {
                self.read(id, *l, span)?;
                self.read(id, *x, span)?;
                Kind::List
            }
            Op::Sized(l) => self.read(id, *l, span)?,
            Op::Index(x, i) => {
                self.read(id, *x, span)?;
                self.read(id, *i, span)?;
                Kind::Any
            }
            Op::Part(x, _) => {
                self.read(id, *x, span)?;
                Kind::Any
            }
            Op::Rest(x, _) => self.read(id, *x, span)?,
            Op::Change { from, path, value, .. } => {
                let k = self.read(id, *from, span)?;
                self.read(id, *value, span)?;
                for step in path {
                    match step {
                        Step::Index(i, ..) => drop(self.read(id, *i, span)?),
                        Step::Field(..) => {}
                    }
                }
                k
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
            params.iter().zip(kinds).for_each(|(p, k)| self.give(id, *p, k));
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
                let to = Id::Fn(id.module(), *g);
                self.reach(to);
                let params = &to.body(self.p).block(start(to.body(self.p), args.len())).params;
                params.iter().zip(kinds).for_each(|(p, k)| self.give(to, *p, k));
                Ok(self.facts.codes[&to].gives)
            }
            Callee::Native(n) => {
                let wrong = out.and_then(|out| self.p.loops[id.module()].errors.get(&(id.at(), out)));
                if let Some(wrong) = wrong {
                    return Ok(gives_when_wrong(wrong, at_place(*n).name));
                }
                let name = at_place(*n).name;
                match native(name, kinds.first().copied()) {
                    Some(k) => Ok(k),
                    None => no(t!("the function `{name}` of the language", "la fonction `{name}` du langage"), span),
                }
            }
            Callee::Sibling(_) => {
                no(t!("a function used as a value in this way", "une fonction utilisée comme valeur de cette façon"), span)
            }
            Callee::Val(v) if self.kind(id, *v) == Kind::Ctor => match self.constructor(id, *v) {
                Some(n) if self.p.ctors[n].rule.is_some() && !self.rule_here(id, n) => no(
                    t!("a type of another file with a condition (`where`)", "un type d'un autre fichier avec une condition (`where`)"),
                    span,
                ),
                _ => Ok(Kind::Any),
            },
            // (Another value is not a function: an error when it runs.)
            Callee::Val(v) => Ok(if self.kind(id, *v) == Kind::Any { Kind::Any } else { Kind::Never }),
        }
    }

    /// Does `functions` check the condition of this constructor in this code?
    fn rule_here(&self, id: Id, ctor: usize) -> bool {
        let name = Sym::new(&self.p.ctors[ctor].stored);
        let types = &self.p.modules[id.module()].types;
        types.iter().any(|t| t.variants.iter().any(|v| v.0 == name)) && self.p.loops[id.module()].done.contains(&id.at())
    }

    /// The number of the constructor that this value is.
    fn constructor(&self, id: Id, v: Val) -> Option<usize> {
        constructor(self.p, id, v)
    }

    fn end(&mut self, id: Id, body: &Body, end: &End) -> Result<(), NotYet> {
        // (Where a value goes to another block has no place of its own.)
        let near = |v: Val| place(body, v);
        let runs = self.facts.codes[&id].next(end);
        for (n, goto) in end.gotos().into_iter().enumerate() {
            if !runs.contains(&goto.to) {
                continue;
            }
            let params = &body.block(goto.to).params;
            if let (0, End::Next { list, .. }) = (n, end) {
                let elem = match self.kind(id, *list) {
                    Kind::Range(true) => Kind::Small,
                    Kind::Range(false) => Kind::Any,
                    Kind::Never => Kind::Never,
                    _ => Kind::Any,
                };
                self.give(id, params[0], elem);
                self.give(id, params[1], Kind::Small);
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
                self.gives(id, k);
            }
            End::TailCall { f, args, test, span } => {
                let k = self.call(id, f, args, None, *span)?;
                self.gives(id, k);
                if *test {
                    self.gives(id, Kind::Bool);
                }
                // The function called gives its value in the same way.
                if let Callee::Fn(g) = f {
                    let k = self.facts.codes[&id].gives;
                    self.gives(Id::Fn(id.module(), *g), k);
                }
            }
            End::Fail(Why::NoClause | Why::Rule(_), ..) => {}
            End::Fail(_, v, span) => drop(self.read(id, *v, *span)?),
        }
        Ok(())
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

/// The values that questions of patterns answer.
fn asked(body: &Body) -> HashMap<Val, (Val, Test)> {
    let insts = body.blocks.iter().flat_map(|b| &b.insts);
    insts.filter_map(|i| if let Op::Test(x, t) = &i.op { Some((i.out, (*x, t.clone()))) } else { None }).collect()
}

/// May a call of `id` be in progress under another one?
fn nested(p: &Program, id: Id, values: &[(Id, usize)]) -> bool {
    // The functions in progress under it, and whether a call of the way keeps
    // the one that calls.
    let (mut seen, mut todo) = (HashSet::new(), vec![(id, false)]);
    while let Some((at, kept)) = todo.pop() {
        for (to, last) in calls(p, at, values) {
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
/// value may be any of `values`.
fn calls(p: &Program, id: Id, values: &[(Id, usize)]) -> Vec<(Id, bool)> {
    let body = id.body(p);
    let mut out = Vec::new();
    let mut add = |f: &Callee, last: bool| match f {
        Callee::Fn(f) => out.push((Id::Fn(id.module(), *f), last)),
        Callee::Native(n) if calls_others(at_place(*n).name) => out.extend(values.iter().map(|v| (v.0, false))),
        Callee::Val(f) if constructor(p, id, *f).is_none() => out.extend(values.iter().map(|v| (v.0, last))),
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

/// What `a op b` gives when it gives a value; `positive`: `b` is written, and
/// more than 0.
fn binary(op: BinOp, a: Kind, b: Kind, positive: bool) -> Kind {
    let float = a == Kind::Float || b == Kind::Float;
    let small = a == Kind::Small && b == Kind::Small;
    let numbers = matches!(a, Kind::Small | Kind::Float) && matches!(b, Kind::Small | Kind::Float);
    match op {
        _ if a == Kind::Never || b == Kind::Never => Kind::Never,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or => Kind::Bool,
        // (A number and a text give a text.)
        BinOp::Add if numbers && float => Kind::Float,
        BinOp::Add if a == Kind::List && b == Kind::List => Kind::List,
        BinOp::Add => Kind::Any,
        _ if float => Kind::Float,
        BinOp::Div => Kind::Float,
        // (`-9223372036854775808 // -1` is a large number.)
        BinOp::IntDiv if small && positive => Kind::Small,
        BinOp::Mod if small => Kind::Small,
        _ => Kind::Any,
    }
}
