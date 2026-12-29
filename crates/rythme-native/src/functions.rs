//! The functions that the program uses as values, when each one is known
//! before it runs: `f = fn(x) = x + k`, then `f(1)`; `map(xs fn(x) = x * 2)`.
//! After this step, nothing in the MIR makes or calls a function value then:
//!
//! - a function written inside another one receives the values that it takes
//!   as more parameters, after its own, and is called as one of the file;
//! - `map`, `filter`, `fold`... become loops that call their function.
//!
//! What is not known (a function in a list, given to another function of the
//! program...) is a value: `Op::Closure` then has the values that become the
//! last parameters of its function, and the calls stay as they were.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use rythme::builtins::BUILTINS;
use rythme_ir::hir::{Const, FnId, GlobalId, Is};
use rythme_ir::mir::{Block, BlockData, Body, Callee, End, Goto, Inst, Module, Op, Spread, Test, Val, ValData, Why};
use rythme_ir::syntax::{BinOp, Span, Sym, Ty};

/// The functions of the language that are made of loops here (and `sum`, when
/// it receives a function).
pub const LOOPS: [&str; 9] = ["map", "filter", "reject", "fold", "scan", "each", "any", "all", "count"];

/// What the rest must know of these loops.
#[derive(Default)]
pub struct Loops {
    /// The calls that a function of the language makes.
    pub calls: HashSet<Place>,
    /// What a call in tail position became: the function that calls is not
    /// among the calls in progress anymore.
    pub last: HashSet<Place>,
    /// The calls, without the function to call, that show an error of the
    /// function of the language, or have nothing to call.
    pub errors: HashMap<Place, Wrong>,
    /// The bodies where all this was done.
    pub done: HashSet<At>,
}

/// What a call of `Loops::errors` is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wrong {
    pub what: What,
    /// The fewest and the most arguments of the function it was given.
    pub takes: (u32, u32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// It goes through the first value, which is of another kind, or empty.
    Value,
    /// This answer of the function it calls is not true or false.
    Answer,
    /// This answer goes in a set: an error when it cannot.
    Key,
}

/// What is gone through.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Over {
    List,
    Set,
    Dict,
}

/// A body (a function, or a line), and an instruction of it.
pub type Place = (At, Val);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum At {
    Fn(FnId),
    Line(usize),
}

/// A function known before the program runs.
#[derive(Clone, PartialEq, Debug)]
enum Known {
    /// A function of the file, and the values it takes from around.
    Fn(FnId, Vec<Val>),
    Native(u32),
    /// A constructor, this value, and how many values it takes.
    Ctor(Val, usize),
}

/// What a function takes from around it.
#[derive(Clone, PartialEq, Debug)]
enum Taken {
    /// A value: one parameter more.
    Value,
    /// A known function: as many parameters as this one takes.
    Fn(FnId, usize),
    Native(u32),
}

type Shapes = BTreeMap<FnId, Vec<Taken>>;

/// `double = fn(x) = x * 2`, outside of any function: the names that receive
/// this function and never another value, and that are only called. (`own`:
/// no other file uses it.)
fn named(m: &Module, own: &dyn Fn(Sym) -> bool) -> HashMap<GlobalId, FnId> {
    let mut out: HashMap<GlobalId, Option<FnId>> = HashMap::new();
    for b in m.top.iter().chain(&m.bodies) {
        let insts = || b.blocks.iter().flat_map(|b| &b.insts);
        for i in insts() {
            let Op::SetGlobal(g, v) = &i.op else { continue };
            let global = &m.globals[g.0 as usize];
            let value = insts().find(|i| i.out == *v).map(|i| &i.op);
            let f = match value {
                Some(Op::Closure(f, taken)) if taken.is_empty() => Some(*f),
                Some(Op::Global(g, true)) => match m.globals[g.0 as usize].is {
                    Is::Fn(f) => Some(f),
                    _ => None,
                },
                _ => None,
            };
            let sure = f.filter(|_| global.is == Is::Value && !global.before && own(global.stored));
            out.entry(*g).and_modify(|f| *f = None).or_insert(sure);
        }
    }
    let called = |(g, f): &(GlobalId, FnId)| {
        let takes = |n: usize| accepts(m, *f, n);
        m.top.iter().chain(&m.bodies).all(|b| all_called(m, b, &|op| matches!(op, Op::Global(h, _) if h == g), &takes))
    };
    out.into_iter().filter_map(|(g, f)| Some((g, f?))).filter(called).collect()
}

/// Can this function, as it is written, be called with `n` arguments?
fn accepts(m: &Module, f: FnId, n: usize) -> bool {
    let (min, max) = m.bodies[f.0 as usize].def.as_ref().expect("a function").arities();
    (min..=max).contains(&n)
}

/// Are the values of these instructions only called, with as many arguments as
/// they take, or given to `map`, `filter`... to be called?
fn all_called(m: &Module, b: &Body, which: &dyn Fn(&Op) -> bool, takes: &dyn Fn(usize) -> bool) -> bool {
    let insts = || b.blocks.iter().flat_map(|b| &b.insts);
    let vals: HashSet<Val> = insts().filter(|i| which(&i.op)).map(|i| i.out).collect();
    if vals.is_empty() {
        return true;
    }
    let none = |vs: &[Val]| !vs.iter().any(|v| vals.contains(v));
    let call = |f: &Callee, args: &[Val]| match f {
        Callee::Native(n) if loops(BUILTINS[*n as usize].name, args.len()) => none(&args[..args.len() - 1]),
        Callee::Val(f) if vals.contains(f) => none(args) && takes(args.len()),
        _ => none(args),
    };
    let inst = |op: &Op| match op {
        Op::Call(f, args) => call(f, args),
        Op::Closure(f, vs) => vs.iter().zip(0..).all(|(v, n)| {
            let group = &m.bodies[f.0 as usize].group;
            let inside = |g: &FnId| all_called(m, &m.bodies[g.0 as usize], &|op| matches!(op, Op::Captured(k) if *k == n), takes);
            !vals.contains(v) || group.iter().chain([f]).all(inside)
        }),
        op => none(&op.reads()),
    };
    let end = |end: &End| match end {
        End::TailCall { f, args, .. } => call(f, args),
        end => none(&end.reads()) && end.gotos().iter().all(|g| none(&g.args)),
    };
    insts().all(|i| inst(&i.op)) && b.blocks.iter().all(|b| end(&b.end))
}

/// Does a call of this function of the language with this many arguments
/// become a loop, when its function is known?
fn loops(name: &str, args: usize) -> bool {
    let more = usize::from(matches!(name, "fold" | "scan"));
    LOOPS.contains(&name) && args == 2 + more || name == "sum" && args == 2
}

/// A constructor of a type with a condition, the function that checks it, and
/// where the condition is written.
type Rule = (Sym, FnId, Span);

/// How many values a constructor takes, by its name; not those without any.
type Ctors<'a> = &'a dyn Fn(Sym) -> Option<usize>;

/// Changes the functions and the lines of `m`; the tests are left.
pub fn module(m: &mut Module, own: &dyn Fn(Sym) -> bool, ctors: Ctors) -> Loops {
    let (written, mut mixed) = (m.clone(), HashSet::new());
    loop {
        let count = mixed.len();
        let loops = once(m, own, ctors, &mut mixed);
        if mixed.len() == count {
            return loops;
        }
        *m = written.clone();
    }
}

/// `mixed`: the functions made at several places with different ones around
/// them, which are values for them, not known functions. Again from the start when there are more.
fn once(m: &mut Module, own: &dyn Fn(Sym) -> bool, ctors: Ctors, mixed: &mut HashSet<FnId>) -> Loops {
    let named = named(m, own);
    let mut loops = Loops::default();
    let mut shapes = Shapes::new();
    let rules: HashMap<Sym, FnId> = m.types.iter().flat_map(|t| t.variants.iter().filter_map(|v| Some((v.0, t.rule?)))).collect();
    let mut todo: VecDeque<At> = (0..m.top.len()).map(At::Line).collect();
    todo.extend(m.defs.iter().map(|d| d.1).chain(rules.values().copied()).map(At::Fn));
    let mut seen: HashSet<At> = todo.iter().copied().collect();
    // A function comes after the one that it is written in.
    while let Some(at) = todo.pop_front() {
        let old = match at {
            At::Fn(f) => &m.bodies[f.0 as usize],
            At::Line(i) => &m.top[i],
        };
        let mut b = old.clone();
        let own: Option<&[Taken]> = match at {
            At::Fn(f) if !b.captures.is_empty() => shapes.get(&f).map(Vec::as_slice),
            _ => Some(&[]),
        };
        let Some(own) = own.map(<[Taken]>::to_vec) else { continue };
        if body(m, &mut b, at, &own, &named, ctors, &rules, &mut shapes, mixed, &mut loops).is_none() {
            continue;
        }
        loops.done.insert(at);
        todo.extend(shapes.keys().map(|f| At::Fn(*f)).filter(|f| seen.insert(*f)));
        match at {
            At::Fn(f) => m.bodies[f.0 as usize] = b,
            At::Line(i) => m.top[i] = b,
        }
    }
    loops
}

/// `None`: this body stays as it was.
#[allow(clippy::too_many_arguments)]
fn body(
    m: &Module,
    b: &mut Body,
    at: At,
    own: &[Taken],
    named: &HashMap<GlobalId, FnId>,
    ctors: Ctors,
    rules: &HashMap<Sym, FnId>,
    shapes: &mut Shapes,
    mixed: &mut HashSet<FnId>,
    loops: &mut Loops,
) -> Option<()> {
    let regions = regions(b)?;
    // The new parameters of each start.
    let count: usize = own.iter().map(width).sum();
    let mut given: Vec<Vec<Val>> = Vec::new();
    for start in b.starts.clone() {
        let new: Vec<Val> = (0..count).map(|_| val(b)).collect();
        b.blocks[start.0 as usize].params.extend(&new);
        given.push(new);
    }
    for (block, region) in b.blocks.iter_mut().zip(&regions) {
        for g in block.end.gotos_mut() {
            if let (true, Some(n)) = (g.to == Block(0), region) {
                g.args.extend(&given[*n]);
            }
        }
    }
    // These names keep `()`, to know that they have a value.
    for block in 0..b.blocks.len() {
        for mut i in std::mem::take(&mut b.blocks[block].insts) {
            if let Op::SetGlobal(g, v) = &mut i.op {
                if named.contains_key(g) {
                    *v = val(b);
                    b.blocks[block].insts.push(Inst { out: *v, op: Op::Const(Const::Unit), span: i.span });
                }
            }
            b.blocks[block].insts.push(i);
        }
    }
    // What each value is, when it is a function; or another value.
    let mut known: HashMap<Val, Known> = HashMap::new();
    let mut same: HashMap<Val, Val> = HashMap::new();
    for block in b.order() {
        let taken = &given[regions[block.0 as usize].unwrap_or(0)];
        for i in &b.block(block).insts {
            match &i.op {
                Op::Captured(n) => {
                    let first: usize = own[..*n as usize].iter().map(width).sum();
                    match &own[*n as usize] {
                        Taken::Value => drop(same.insert(i.out, taken[first])),
                        Taken::Fn(f, n) => drop(known.insert(i.out, Known::Fn(*f, taken[first..first + n].to_vec()))),
                        Taken::Native(n) => drop(known.insert(i.out, Known::Native(*n))),
                    }
                }
                Op::Sibling(f) => drop(known.insert(i.out, Known::Fn(*f, taken.clone()))),
                Op::Global(g, _) if ctors(m.globals[g.0 as usize].stored).is_some() => {
                    let n = ctors(m.globals[g.0 as usize].stored).expect("a constructor");
                    known.insert(i.out, Known::Ctor(i.out, n));
                }
                Op::Global(g, true) => match m.globals[g.0 as usize].is {
                    Is::Fn(f) => drop(known.insert(i.out, Known::Fn(f, vec![]))),
                    Is::Native(n) => drop(known.insert(i.out, Known::Native(n.at))),
                    Is::Value => drop(named.get(g).map(|f| known.insert(i.out, Known::Fn(*f, vec![])))),
                },
                // (Reading it may be an error: it stays.)
                Op::Global(g, false) => drop(named.get(g).map(|f| known.insert(i.out, Known::Fn(*f, vec![])))),
                Op::Closure(f, vs) => {
                    let mut shape = Vec::new();
                    let mut values = Vec::new();
                    let group = &m.bodies[f.0 as usize].group;
                    // (Read as a value there, it is one: always the same.)
                    let called = |n: usize, takes: &dyn Fn(usize) -> bool| {
                        let which = |op: &Op| matches!(op, Op::Captured(k) if *k as usize == n);
                        !mixed.contains(f) && group.iter().chain([f]).all(|g| all_called(m, &m.bodies[g.0 as usize], &which, takes))
                    };
                    for (n, v) in vs.iter().enumerate() {
                        let v = same.get(v).copied().unwrap_or(*v);
                        match known.get(&v) {
                            Some(Known::Fn(g, vs)) if called(n, &|n| accepts(m, *g, n)) => {
                                shape.push(Taken::Fn(*g, vs.len()));
                                values.extend(vs);
                            }
                            Some(Known::Native(b))
                                if called(n, &|n| (BUILTINS[*b as usize].min..=BUILTINS[*b as usize].max).contains(&n)) =>
                            {
                                shape.push(Taken::Native(*b))
                            }
                            _ => {
                                shape.push(Taken::Value);
                                values.push(v);
                            }
                        }
                    }
                    if group.iter().chain([f]).any(|g| shapes.get(g).is_some_and(|old| *old != shape)) {
                        mixed.extend(group.iter().chain([f]));
                        return None;
                    }
                    group.iter().chain([f]).for_each(|g| drop(shapes.insert(*g, shape.clone())));
                    known.insert(i.out, Known::Fn(*f, values));
                }
                _ => {}
            }
        }
    }
    b.each_val(&mut |v| *v = same.get(v).copied().unwrap_or(*v));
    b.blocks.iter_mut().for_each(|block| block.insts.retain(|i| !matches!(i.op, Op::Captured(_))));
    // (The captured values are parameters now.)
    b.captures.clear();

    // The calls of these functions.
    let arities = |f: FnId| {
        let (min, max) = m.bodies[f.0 as usize].arities();
        // (Its body may have received its new parameters already.)
        let more = shapes.get(&f).filter(|_| m.bodies[f.0 as usize].captures.is_empty()).map_or(0, |s| s.iter().map(width).sum());
        (min - more as u32, max - more as u32)
    };
    let takes = |f: FnId, n: usize| (arities(f).0 as usize..=arities(f).1 as usize).contains(&n);
    for (block, region) in regions.iter().enumerate() {
        let taken = &given[region.unwrap_or(0)];
        let direct = |f: &mut Callee, args: &mut Vec<Val>| match f {
            Callee::Sibling(g) => {
                args.extend(taken);
                *f = Callee::Fn(*g);
            }
            Callee::Val(v) => match known.get(v) {
                Some(Known::Fn(g, vs)) if takes(*g, args.len()) => {
                    args.extend(vs);
                    *f = Callee::Fn(*g);
                }
                Some(Known::Native(n)) => {
                    let native = &BUILTINS[*n as usize];
                    if (native.min..=native.max).contains(&args.len()) {
                        *f = Callee::Native(*n);
                    }
                }
                _ => {}
            },
            _ => {}
        };
        let block = &mut b.blocks[block];
        for i in &mut block.insts {
            if let Op::Call(f, args) = &mut i.op {
                direct(f, args);
            }
        }
        if let End::TailCall { f, args, .. } = &mut block.end {
            direct(f, args);
        }
    }

    let insts = b.blocks.iter().flat_map(|b| &b.insts);
    let globals: HashMap<Val, GlobalId> = insts.filter_map(|i| if let Op::Global(g, _) = i.op { Some((i.out, g)) } else { None }).collect();

    // The functions of the language that call one of these.
    let mut maker = Maker { b, at, loops, checked: HashSet::new() };
    let mut block = 0;
    while block < maker.b.blocks.len() {
        maker.last(block, &known);
        let mut i = 0;
        while i < maker.b.blocks[block].insts.len() {
            if maker.expand(block, i, &known, &arities) {
                // What follows it is in another block, seen later.
                break;
            }
            i += 1;
        }
        block += 1;
    }

    // The values of a type with a condition.
    let rule = |v: &Val| {
        let g = globals.get(v).filter(|_| matches!(known.get(v), Some(Known::Ctor(..))))?;
        let name = m.globals[g.0 as usize].stored;
        let f = *rules.get(&name)?;
        Some((name, f, m.bodies[f.0 as usize].def.as_ref().expect("a function").span))
    };
    let mut block = 0;
    while block < maker.b.blocks.len() {
        maker.rules(Block(block as u32), &rule);
        block += 1;
    }

    // The functions that are values: made with all they take.
    for i in b.blocks.iter_mut().flat_map(|b| &mut b.insts) {
        if let (Op::Closure(..) | Op::Sibling(_), Some(Known::Fn(f, vs))) = (&i.op, known.get(&i.out)) {
            i.op = Op::Closure(*f, vs.clone());
        }
    }

    // Function values that nothing reads anymore.
    loop {
        let read: BTreeSet<Val> = b.blocks.iter().flat_map(|b| b.insts.iter().flat_map(|i| i.op.reads()).chain(b.end.reads())).collect();
        let mut gone = false;
        for block in &mut b.blocks {
            block.insts.retain(|i| {
                let keep = read.contains(&i.out) || !known.contains_key(&i.out) || matches!(i.op, Op::Global(_, false));
                gone |= !keep;
                keep
            });
        }
        if !gone {
            return Some(());
        }
    }
}

fn width(t: &Taken) -> usize {
    match t {
        Taken::Value => 1,
        Taken::Fn(_, n) => *n,
        Taken::Native(_) => 0,
    }
}

fn val(b: &mut Body) -> Val {
    b.vals.push(ValData { ty: Ty::Any, name: None });
    Val(b.vals.len() as u32 - 1)
}

/// For each block, the start that leads to it; the other starts end where
/// the first one begins. `None`: two of them share a block.
fn regions(b: &Body) -> Option<Vec<Option<usize>>> {
    let mut out = vec![None; b.blocks.len()];
    for (n, start) in b.starts.iter().enumerate() {
        let mut todo = vec![*start];
        while let Some(at) = todo.pop() {
            if n > 0 && at == Block(0) {
                continue;
            }
            match out[at.0 as usize] {
                Some(m) if m == n => continue,
                Some(_) if !b.captures.is_empty() => return None,
                _ => out[at.0 as usize] = Some(n),
            }
            todo.extend(b.block(at).end.gotos().iter().map(|g| g.to));
        }
    }
    Some(out)
}

/// Writes the loops of `map`, `filter`...
struct Maker<'a> {
    b: &'a mut Body,
    at: At,
    loops: &'a mut Loops,
    /// The blocks that start with a value whose condition was just checked.
    checked: HashSet<Block>,
}

fn go(to: Block, args: Vec<Val>) -> Goto {
    Goto { to, args }
}

impl Maker<'_> {
    fn block(&mut self, params: usize) -> (Block, Vec<Val>) {
        let params: Vec<Val> = (0..params).map(|_| val(self.b)).collect();
        let end = End::Goto(go(Block(0), vec![]));
        self.b.blocks.push(BlockData { params: params.clone(), insts: vec![], end });
        (Block(self.b.blocks.len() as u32 - 1), params)
    }

    fn op(&mut self, at: Block, op: Op, span: Span) -> Val {
        let out = val(self.b);
        self.b.blocks[at.0 as usize].insts.push(Inst { out, op, span: (span, span) });
        out
    }

    fn end(&mut self, at: Block, end: End) {
        self.b.blocks[at.0 as usize].end = end;
    }

    /// `map(xs f)` in tail position: the call, then its value.
    fn last(&mut self, block: usize, known: &HashMap<Val, Known>) {
        let End::TailCall { f: f @ Callee::Native(n), args, test, span } = &self.b.blocks[block].end else { return };
        let name = BUILTINS[*n as usize].name;
        // (`a and map(xs f)`: an error, which the others do not tell.)
        let made = args.last().is_some_and(|v| known.contains_key(v)) && (!test || matches!(name, "any" | "all"));
        if made && loops(name, args.len()) {
            let (op, span) = (Op::Call(*f, args.clone()), *span);
            let out = self.op(Block(block as u32), op, span);
            self.end(Block(block as u32), End::Return(out));
            self.loops.last.insert((self.at, out));
        }
    }

    /// Checks the condition of a type before the first value of it that this
    /// block makes; what follows is in another block, seen later.
    fn rules(&mut self, block: Block, rule: &dyn Fn(&Val) -> Option<Rule>) {
        let data = &self.b.blocks[block.0 as usize];
        let of = |f: &Callee| if let Callee::Val(v) = f { rule(v) } else { None };
        // (The one that was just checked is the first of its block.)
        let checked = |i: usize| i == 0 && self.checked.contains(&block);
        let mut made = data.insts.iter().enumerate().filter(|(i, _)| !checked(*i));
        let found = made.find_map(|(i, inst)| match &inst.op {
            Op::Call(f, args) => Some((i, of(f)?, args.clone(), inst.span.0, self.loops.last.contains(&(self.at, inst.out)))),
            _ => None,
        });
        let found = found.or_else(|| match &data.end {
            End::TailCall { f, args, span, .. } if !checked(data.insts.len()) => {
                Some((data.insts.len(), of(f)?, args.clone(), *span, true))
            }
            _ => None,
        });
        let Some((i, (name, f, cond), args, span, last)) = found else { return };
        let ((yes, _), (no, _)) = (self.block(0), self.block(0));
        let rest = self.b.blocks[block.0 as usize].insts.split_off(i);
        self.b.blocks[yes.0 as usize].insts = rest;
        self.checked.insert(yes);
        let c = self.op(block, Op::Call(Callee::Fn(f), args.clone()), cond);
        let end = std::mem::replace(&mut self.b.blocks[block.0 as usize].end, End::If(c, go(yes, vec![]), go(no, vec![]), cond));
        self.end(yes, end);
        let list = self.op(no, Op::List(args), span);
        self.end(no, End::Fail(Why::Rule(name), list, span));
        if last {
            self.loops.last.extend([(self.at, c), (self.at, list)]);
        }
    }

    /// Writes the loops for the instruction `i` when it is one of them.
    fn expand(&mut self, block: usize, i: usize, known: &HashMap<Val, Known>, takes: &dyn Fn(FnId) -> (u32, u32)) -> bool {
        let inst = &self.b.blocks[block].insts[i];
        let Op::Call(Callee::Native(native), args) = &inst.op else { return false };
        let (native, args, out, span) = (*native, args.clone(), inst.out, inst.span.0);
        let name = BUILTINS[native as usize].name;
        let more = u32::from(matches!(name, "fold" | "scan"));
        let right = loops(name, args.len());
        let Some(f) = args.last().and_then(|f| known.get(f)).filter(|_| right).cloned() else { return false };
        let (min, max) = match &f {
            Known::Fn(g, _) => takes(*g),
            Known::Native(n) => (BUILTINS[*n as usize].min as u32, BUILTINS[*n as usize].max as u32),
            Known::Ctor(_, n) => (*n as u32, *n as u32),
        };
        let fits = |n: u32| (min..=max).contains(&n);
        let last = self.loops.last.remove(&(self.at, out));
        let xs = args[0];

        // What comes after: it receives the result.
        let rest = self.b.blocks[block].insts.split_off(i + 1);
        self.b.blocks[block].insts.pop();
        let (after, _) = self.block(0);
        let end = std::mem::replace(&mut self.b.blocks[block].end, End::Goto(go(after, vec![])));
        let data = &mut self.b.blocks[after.0 as usize];
        (data.params, data.insts, data.end) = (vec![out], rest, end);

        let mut l = Loop { f, name, native, args, takes: (min, max), last, after, span, at: Block(block as u32) };
        // A list, for sure or not.
        let range = self.b.blocks.iter().flat_map(|b| &b.insts).any(|i| i.out == xs && matches!(i.op, Op::Range(..) | Op::List(_)));
        if fits(1 + more) {
            if range {
                self.through(&l, Over::List, xs);
                return true;
            }
            let yes = self.when(&mut l, Op::Test(xs, Test::List { n: 0, more: true }));
            self.through(&Loop { at: yes, ..l.clone() }, Over::List, xs);
        }
        let set = matches!(name, "each" | "map" | "filter" | "reject") && fits(1);
        let dict = matches!(name, "each" | "filter" | "reject") && fits(2);
        if set || dict {
            let kind = self.op(l.at, Op::Call(language("type_of"), vec![xs]), span);
            for (over, wanted, title, parts) in [(Over::Set, set, "Set", "values"), (Over::Dict, dict, "Dict", "entries")] {
                if wanted {
                    let yes = self.when(&mut l, Op::Test(kind, Test::Same(Const::Text(title.into()))));
                    let items = self.op(yes, Op::Call(language(parts), vec![xs]), span);
                    self.through(&Loop { at: yes, ..l.clone() }, over, items);
                }
            }
        }
        if name == "map" && fits(1) {
            for ctor in ["Some", "Ok"] {
                let yes = self.when(&mut l, Op::Test(xs, Test::Ctor(Sym::new(ctor), 1)));
                let x = self.op(yes, Op::Part(xs, 0), span);
                let y = self.call(&l, yes, vec![x]);
                // (`Some(y)`, then `Ok(y)`, without their names.)
                let list = self.op(yes, Op::List(vec![y]), span);
                let mut r = self.op(yes, Op::Call(language("first"), vec![list]), span);
                if ctor == "Ok" {
                    let unit = self.op(yes, Op::Const(Const::Unit), span);
                    r = self.op(yes, Op::Call(language("ok_or"), vec![r, unit]), span);
                }
                self.end(yes, End::Goto(go(after, vec![r])));
            }
        }
        let received = l.args[..l.args.len() - 1].to_vec();
        let r = self.wrong(&l, l.at, What::Value, received);
        self.end(l.at, End::Goto(go(after, vec![r])));
        true
    }

    /// Goes on in another block when the answer is no; gives the one for yes.
    fn when(&mut self, l: &mut Loop, question: Op) -> Block {
        let c = self.op(l.at, question, l.span);
        let ((yes, _), (no, _)) = (self.block(0), self.block(0));
        self.end(l.at, End::If(c, go(yes, vec![]), go(no, vec![]), l.span));
        l.at = no;
        yes
    }

    fn wrong(&mut self, l: &Loop, at: Block, what: What, args: Vec<Val>) -> Val {
        let v = self.op(at, Op::Call(Callee::Native(l.native), args), l.span);
        self.loops.errors.insert((self.at, v), Wrong { what, takes: l.takes });
        if l.last {
            self.loops.last.insert((self.at, v));
        }
        v
    }

    /// Calls the function that was given.
    fn call(&mut self, l: &Loop, at: Block, args: Vec<Val>) -> Val {
        let op = match &l.f {
            Known::Fn(g, vs) => Op::Call(Callee::Fn(*g), [args, vs.clone()].concat()),
            Known::Native(n) => Op::Call(Callee::Native(*n), args),
            Known::Ctor(v, _) => Op::Call(Callee::Val(*v), args),
        };
        let y = self.op(at, op, l.span);
        self.loops.calls.insert((self.at, y));
        if l.last {
            self.loops.last.insert((self.at, y));
        }
        y
    }

    /// The loop through the list `xs`: the one received, the elements of a
    /// set, or the pairs of a dict.
    fn through(&mut self, l: &Loop, over: Over, xs: Val) {
        let (name, at, span, after) = (l.name, l.at, l.span, l.after);
        let list = self.op(at, Op::Items(xs, 1), span);
        let zero = self.op(at, Op::Const(Const::Int(0)), span);
        // What the loop builds: a list, a value, nothing.
        let mut states = Vec::new();
        if matches!(name, "fold" | "scan") {
            states.push(l.args[1]);
        }
        match name {
            "map" | "filter" | "reject" | "scan" | "sum" => states.push(self.op(at, Op::List(vec![]), span)),
            "count" => states.push(zero),
            _ => {}
        }
        let (head, now) = self.block(1 + states.len());
        self.end(at, End::Goto(go(head, [vec![zero], states].concat())));
        let (inside, given) = self.block(2);
        let (done, _) = self.block(0);
        self.end(head, End::Next { list, at: now[0], body: go(inside, vec![]), done: go(done, vec![]) });
        let (x, next, state) = (given[0], given[1], now[1..].to_vec());

        // One turn.
        let args = match over {
            // (A key, then its value.)
            Over::Dict => vec![self.op(inside, Op::Part(x, 0), span), self.op(inside, Op::Part(x, 1), span)],
            _ if matches!(name, "fold" | "scan") => vec![state[0], x],
            _ => vec![x],
        };
        let y = self.call(l, inside, args);
        let turn = |state: Vec<Val>| End::Goto(go(head, [vec![next], state].concat()));
        match name {
            "map" | "sum" => {
                if over == Over::Set {
                    self.wrong(l, inside, What::Key, vec![y]);
                }
                let more = self.op(inside, Op::Append(state[0], y, Spread::One), span);
                self.end(inside, turn(vec![more]));
            }
            "fold" => self.end(inside, turn(vec![y])),
            "scan" => {
                let more = self.op(inside, Op::Append(state[1], y, Spread::One), span);
                self.end(inside, turn(vec![y, more]));
            }
            "each" => self.end(inside, turn(vec![])),
            _ => {
                let ((yes, _), (no, _)) = (self.block(0), self.block(0));
                let ((other, _), (wrong, _)) = (self.block(0), self.block(0));
                let c = self.op(inside, Op::Test(y, Test::Same(Const::Bool(true))), span);
                self.end(inside, End::If(c, go(yes, vec![]), go(other, vec![]), span));
                let c = self.op(other, Op::Test(y, Test::Same(Const::Bool(false))), span);
                self.end(other, End::If(c, go(no, vec![]), go(wrong, vec![]), span));
                let v = self.wrong(l, wrong, What::Answer, vec![y]);
                self.end(wrong, End::Goto(go(after, vec![v])));
                match name {
                    "filter" | "reject" => {
                        let (keep, leave) = if name == "filter" { (yes, no) } else { (no, yes) };
                        let more = self.op(keep, Op::Append(state[0], x, Spread::One), span);
                        self.end(keep, turn(vec![more]));
                        self.end(leave, turn(state.clone()));
                    }
                    "count" => {
                        let one = self.op(yes, Op::Const(Const::Int(1)), span);
                        let more = self.op(yes, Op::Binary(BinOp::Add, state[0], one), span);
                        self.end(yes, turn(vec![more]));
                        self.end(no, turn(state.clone()));
                    }
                    _ => {
                        let any = name == "any";
                        let (found, not) = if any { (yes, no) } else { (no, yes) };
                        let r = self.op(found, Op::Const(Const::Bool(any)), span);
                        self.end(found, End::Goto(go(after, vec![r])));
                        self.end(not, turn(vec![]));
                    }
                }
            }
        }
        let mut result = match name {
            "each" => self.op(done, Op::Const(Const::Unit), span),
            "any" | "all" => self.op(done, Op::Const(Const::Bool(name == "all")), span),
            "scan" => state[1],
            "sum" => {
                let total = self.op(done, Op::Call(Callee::Native(l.native), vec![state[0]]), span);
                if l.last {
                    self.loops.last.insert((self.at, total));
                }
                total
            }
            _ => state[0],
        };
        if name != "each" && over != Over::List {
            let made = if over == Over::Set { "set" } else { "dict" };
            result = self.op(done, Op::Call(language(made), vec![result]), span);
        }
        self.end(done, End::Goto(go(after, vec![result])));
    }
}

/// A function of the language that becomes loops: what they share.
#[derive(Clone)]
struct Loop {
    f: Known,
    name: &'static str,
    native: u32,
    args: Vec<Val>,
    /// The fewest and the most arguments of `f`.
    takes: (u32, u32),
    /// The call was in tail position.
    last: bool,
    /// The block that receives the result.
    after: Block,
    span: Span,
    /// Where it is being written.
    at: Block,
}

fn language(name: &str) -> Callee {
    let at = BUILTINS.iter().position(|b| b.name == name).expect("a function of the language");
    Callee::Native(at as u32)
}
