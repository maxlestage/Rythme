//! What is certain in a whole program. Nothing calls its functions but itself
//! (`functions` left no function value, or it is refused), so the values that a parameter
//! receives are all known: when each one is a Float, it is a Float.
//!
//! This is also where what is not supported yet is refused, for every line and
//! every function that a line can reach.

use std::collections::{HashMap, HashSet};

use rythme::builtins::BUILTINS;
use rythme::interp::MAX_LIST;
use rythme_ir::hir::{Const, FnId, Is, Step};
use rythme_ir::mir::{Block, BlockData, Body, Callee, End, Module, Op, Test, Val, Why};
use rythme_ir::syntax::{BinOp, Span, Sym, UnOp};

use crate::functions::At;
use crate::functions::LOOPS;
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
    /// One of these, a large number, a text or a symbol: known when it runs.
    Any,
    /// `a..b` for a `for`, never made as a list; its numbers are `Small`.
    Range(bool),
    /// The arguments that no definition accepts, for the message.
    Arguments,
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
}

/// The functions of the language that may be called, and what they give. They
/// call nothing, and what they give is supported when what they receive is.
const NATIVES: [(&str, Kind); 25] = [
    ("print", Kind::Unit),
    ("args", Kind::List),
    ("int", Kind::Any),
    ("float", Kind::Float),
    ("len", Kind::Small),
    ("count", Kind::Small),
    ("sum", Kind::Any),
    ("product", Kind::Any),
    ("is_empty", Kind::Bool),
    ("contains", Kind::Bool),
    ("join", Kind::Any),
    ("push", Kind::List),
    ("set_at", Kind::List),
    ("insert_at", Kind::List),
    ("remove_at", Kind::List),
    ("sort", Kind::List),
    ("unique", Kind::List),
    ("zip", Kind::List),
    ("enumerate", Kind::List),
    ("flatten", Kind::List),
    ("reverse", Kind::Any),
    ("take", Kind::Any),
    ("drop", Kind::Any),
    ("slice", Kind::Any),
    ("step_by", Kind::Any),
];

/// What the function of the language of this name gives, when it is supported.
pub fn native(name: &str) -> Option<Kind> {
    NATIVES.iter().find(|n| n.0 == name).map(|n| n.1)
}

/// The most values that one call may hold for the number of nested calls to be
/// the only limit: the machine of `rythme` allows 983,040 calls, and 24 bytes
/// for each value in the same 960 MB (42), less a margin.
const MOST_HELD: usize = 40;

pub fn find(p: &Program) -> Result<Facts, NotYet> {
    let mut f = Finder { p, facts: Facts::default(), functions: HashSet::new(), others: HashSet::new(), changed: true };
    for m in &p.modules {
        f.functions.extend(m.defs.iter().map(|d| m.globals[d.0 .0 as usize].stored));
        f.others.extend(m.types.iter().flat_map(|t| t.variants.iter().map(|v| v.0)));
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
    f.through()?;
    f.facts.nested = f.facts.order.iter().copied().filter(|id| nested(p, *id)).collect();
    f.too_wide()?;
    f.too_large()?;
    Ok(f.facts)
}

struct Finder<'a> {
    p: &'a Program,
    facts: Facts,
    /// The names of the functions of the program, and of its constructors.
    functions: HashSet<Sym>,
    others: HashSet<Sym>,
    changed: bool,
}

fn no<T>(what: impl Into<String>, span: Span) -> Result<T, NotYet> {
    Err(NotYet { what: what.into(), span })
}

/// A value of the MIR that never exists when the program runs.
fn is_absent(k: Kind) -> bool {
    matches!(k, Kind::Range(_) | Kind::Arguments)
}

/// Is this range only read by a `for`? (Then it is never made as a list.)
fn only_followed(body: &Body, range: Val) -> bool {
    body.blocks.iter().all(|b| {
        b.insts.iter().all(|i| matches!(i.op, Op::Items(_, 1)) || !i.op.reads().contains(&range)) && !b.end.reads().contains(&range)
    })
}

impl Finder<'_> {
    /// A function that holds many values and is nested in itself reaches the
    /// limit of `rythme` (E014) before the number of calls says so.
    fn too_wide(&self) -> Result<(), NotYet> {
        for &id in &self.facts.order {
            let (Id::Fn(..), Some(def)) = (id, &id.body(self.p).def) else { continue };
            let held = self.p.held.get(&(def.span.file, def.span.start, def.span.end));
            if held.is_none_or(|n| *n > MOST_HELD) && self.facts.nested.contains(&id) {
                return no("a function that calls itself and holds many values (more than 40 names and steps at once)", def.span);
            }
        }
        Ok(())
    }

    /// A function called by `map`... that leads to the same call again: the
    /// machine of `rythme` then nests its own code, and has another limit.
    fn through(&self) -> Result<(), NotYet> {
        for &id in &self.facts.order {
            let body = id.body(self.p);
            for i in body.blocks.iter().flat_map(|b| &b.insts) {
                let Op::Call(Callee::Fn(f), _) = &i.op else { continue };
                let made = self.p.loops[id.module()].calls.contains(&(id.at(), i.out));
                if made && leads(self.p, Id::Fn(id.module(), *f), id) {
                    return no("a function that calls itself through `map`, `filter`, `fold`...", i.span.0);
                }
            }
        }
        Ok(())
    }

    fn too_large(&self) -> Result<(), NotYet> {
        for id in &self.facts.order {
            let body = id.body(self.p);
            if counts::too_large(body, &self.facts.codes[id].vals) {
                let line = || body.blocks.iter().flat_map(|b| &b.insts).map(|i| i.span.0).next();
                let at = body.def.as_ref().map(|d| d.span).or_else(line);
                return no("code that holds this many values at once (make several functions of it)", at.unwrap_or_default());
            }
        }
        Ok(())
    }

    fn reach(&mut self, id: Id) {
        if !self.facts.codes.contains_key(&id) {
            let vals = vec![Kind::Never; id.body(self.p).vals.len()];
            self.facts.codes.insert(id, Known { vals, written: written(id.body(self.p)), gives: Kind::Never });
            self.facts.order.push(id);
            self.changed = true;
        }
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
        for at in body.order() {
            let block = body.block(at);
            for i in &block.insts {
                let k = self.op(id, module, body, &i.op, i.out, i.span)?;
                self.give(id, i.out, k);
            }
            self.end(id, module, body, &block.end)?;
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
            k if is_absent(k) => no("a list used in this way", span),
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
                if self.functions.contains(&name) || !matches!(global.is, Is::Value) {
                    given_to(body, out)?;
                    let here = !self.functions.contains(&name) || module.defs.iter().any(|d| d.0 == *g);
                    let what = match here {
                        true => format!("the function `{}` used as a value", name.shown()),
                        false => format!("the function `{}` of another file", name.shown()),
                    };
                    return no(what, span);
                }
                if self.others.contains(&name) {
                    return no(format!("a value of a `type` (`{}`)", name.shown()), span);
                }
                self.global(name, span)?
            }
            Op::Defined(g) => {
                self.global(module.globals[g.0 as usize].stored, span)?;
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
                _ if *names == 1 => Kind::List,
                // (Those of a dict: an error.)
                _ => Kind::Never,
            },
            Op::Test(x, t) => {
                self.read(id, *x, span)?;
                match t {
                    Test::Same(_) | Test::Between(..) | Test::List { .. } | Test::Starts(_) => Kind::Bool,
                    Test::Good | Test::Bad => return no("`?`", span),
                    Test::Field(_) | Test::Callable => return no("`x.name`", span),
                    Test::Record | Test::Key(_) => return no("a record", span),
                    Test::Ctor(..) => return no("a value of a `type`", span),
                }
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
                        Step::Field(_, at) => return no("a record", *at),
                    }
                }
                k
            }
            Op::Text(vs) => {
                vs.iter().try_for_each(|v| self.read(id, *v, span).map(drop))?;
                Kind::Any
            }
            Op::Call(f, args) => self.call(id, module, body, f, args, Some(out), span)?,
            Op::Turn => Kind::Unit,
            Op::Captured(_) | Op::Sibling(_) | Op::Closure(..) => {
                given_to(body, out)?;
                return no("a function used as a value in this way", span);
            }
            Op::Record(_) | Op::With(..) | Op::Merge(..) => return no("a record", span),
            Op::Field(..) => return no("`x.name`", span),
        })
    }

    /// The kind of a name of the program, which has a value in memory.
    fn global(&mut self, name: Sym, span: Span) -> Result<Kind, NotYet> {
        if !self.facts.global.contains_key(&name) {
            let k = match self.p.before.iter().find(|b| b.0 == name) {
                Some((_, Some(_))) => Kind::Float,
                // (Before it has a value here, its name means that function.)
                Some(_) if BUILTINS.iter().any(|b| *b.name == *name.name()) => {
                    return no(
                        format!("the name `{}`, which is also a function of the language (another name is supported)", name.shown()),
                        span,
                    )
                }
                Some(_) => return no(format!("`{}` used as a value", name.shown()), span),
                None => Kind::Never,
            };
            self.facts.global.insert(name, k);
            self.facts.globals.push(name);
        }
        Ok(self.facts.global[&name])
    }

    /// `out`: the value of the call; none in tail position.
    #[allow(clippy::too_many_arguments)]
    fn call(
        &mut self,
        id: Id,
        module: &Module,
        body: &Body,
        f: &Callee,
        args: &[Val],
        out: Option<Val>,
        span: Span,
    ) -> Result<Kind, NotYet> {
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
                if out.is_some_and(|out| self.p.loops[id.module()].errors.contains(&(id.at(), out))) {
                    return Ok(Kind::Never);
                }
                let name = BUILTINS[*n as usize].name;
                match native(name) {
                    // (They are loops when their function is known.)
                    Some(_) if matches!(name, "sum" | "count") && args.len() == 2 => no(format!("this function given to `{name}`"), span),
                    Some(k) => Ok(k),
                    None => no(of_the_language(name), span),
                }
            }
            Callee::Sibling(_) => no("a function used as a value in this way", span),
            Callee::Val(v) => {
                // Say its name when it has one.
                let op = body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == *v).map(|i| &i.op);
                match op {
                    Some(Op::Global(g, _)) => {
                        let name = module.globals[g.0 as usize].stored;
                        let whose = if self.functions.contains(&name) { ", of another file, `async`, or given twice" } else { "" };
                        no(format!("calling `{}`{whose}", name.shown()), span)
                    }
                    _ => no("calling a function that is a value", span),
                }
            }
        }
    }

    fn end(&mut self, id: Id, module: &Module, body: &Body, end: &End) -> Result<(), NotYet> {
        // (Where a value goes to another block has no place of its own.)
        let near = |v: Val| place(body, v);
        for (n, goto) in end.gotos().into_iter().enumerate() {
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
                let k = self.call(id, module, body, f, args, None, *span)?;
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
            End::Fail(why, v, span) => match why {
                Why::NoCase | Why::NoMatch => drop(self.read(id, *v, *span)?),
                Why::NoClause => {}
                Why::NoField(_) | Why::NoMethod(_) => return no("`x.name`", *span),
                Why::NotWrapped | Why::Outside => return no("`?`", *span),
            },
        }
        Ok(())
    }
}

/// May a call of `id` be in progress under another one?
fn nested(p: &Program, id: Id) -> bool {
    // The functions in progress under it, and whether a call of the way keeps
    // the one that calls.
    let (mut seen, mut todo) = (HashSet::new(), vec![(id, false)]);
    while let Some((at, kept)) = todo.pop() {
        for (to, last) in calls(at, at.body(p)) {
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

/// May a call of `from` lead to one of `to`?
fn leads(p: &Program, from: Id, to: Id) -> bool {
    let (mut seen, mut todo) = (HashSet::from([from]), vec![from]);
    while let Some(at) = todo.pop() {
        if at == to {
            return true;
        }
        todo.extend(calls(at, at.body(p)).into_iter().map(|c| c.0).filter(|c| seen.insert(*c)));
    }
    false
}

/// Where a call with `n` arguments starts.
pub fn start(body: &Body, n: usize) -> Block {
    body.starts[body.arity() - n]
}

/// The functions that this code calls, and whether the call replaces it.
fn calls(id: Id, body: &Body) -> Vec<(Id, bool)> {
    let mut out = Vec::new();
    for b in body.order().into_iter().map(|b| body.block(b)) {
        out.extend(b.insts.iter().filter_map(|i| match &i.op {
            Op::Call(Callee::Fn(f), _) => Some((Id::Fn(id.module(), *f), false)),
            _ => None,
        }));
        if let End::TailCall { f: Callee::Fn(f), .. } = &b.end {
            out.push((Id::Fn(id.module(), *f), true));
        }
    }
    out
}

fn of_the_language(name: &str) -> String {
    match LOOPS.contains(&name) {
        // (The others are loops now.)
        true => format!("this function given to `{name}`"),
        false => format!("the function `{name}` of the language"),
    }
}

/// A function given to one of the language that is not supported: this is
/// what is said, at its call.
fn given_to(body: &Body, f: Val) -> Result<(), NotYet> {
    let name = |c: &Callee, args: &[Val]| match c {
        Callee::Native(n) if args.contains(&f) => Some(BUILTINS[*n as usize].name).filter(|n| native(n).is_none()),
        _ => None,
    };
    for b in &body.blocks {
        let calls = b.insts.iter().filter_map(|i| match &i.op {
            Op::Call(c, args) => Some((name(c, args)?, i.span.0)),
            _ => None,
        });
        let last = match &b.end {
            End::TailCall { f, args, span, .. } => name(f, args).map(|n| (n, *span)),
            _ => None,
        };
        if let Some((n, span)) = calls.chain(last).next() {
            return no(of_the_language(n), span);
        }
    }
    Ok(())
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
            && (!b.end.reads().contains(&list) || matches!(b.end, End::Fail(Why::NoClause, ..)))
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
