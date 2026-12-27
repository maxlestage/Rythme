//! The functions that the program uses as values, when each one is known
//! before it runs: `f = fn(x) = x + k`, then `f(1)`; `map(xs fn(x) = x * 2)`.
//! After this step, nothing in the MIR makes or calls a function value:
//!
//! - a function written inside another one receives the values that it takes
//!   as more parameters, after its own, and is called as one of the file;
//! - `map`, `filter`, `fold`... become loops that call their function.
//!
//! What is not known (a function in a list, given to another function of the
//! program...) stays as it was, for `facts` to refuse it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use rythme::builtins::BUILTINS;
use rythme_ir::hir::{Const, FnId, GlobalId, Is};
use rythme_ir::mir::{Block, BlockData, Body, Callee, End, Goto, Inst, Module, Op, Spread, Test, Val, ValData};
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
    /// The calls that only show an error of the function of the language. With
    /// one argument: this value is not a list. With `()` and another one: this
    /// answer of the function it calls is not true or false.
    pub errors: HashSet<Place>,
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
/// this function and never another value. (`own`: no other file uses it.)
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
    out.into_iter().filter_map(|(g, f)| Some((g, f?))).collect()
}

/// Changes the functions and the lines of `m`; the tests are left.
pub fn module(m: &mut Module, own: &dyn Fn(Sym) -> bool) -> Loops {
    let named = named(m, own);
    let mut loops = Loops::default();
    let mut shapes = Shapes::new();
    let mut todo: VecDeque<At> = (0..m.top.len()).map(At::Line).collect();
    todo.extend(m.defs.iter().map(|d| At::Fn(d.1)));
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
        if body(m, &mut b, at, &own, &named, &mut shapes, &mut loops).is_none() {
            continue;
        }
        todo.extend(shapes.keys().map(|f| At::Fn(*f)).filter(|f| seen.insert(*f)));
        match at {
            At::Fn(f) => m.bodies[f.0 as usize] = b,
            At::Line(i) => m.top[i] = b,
        }
    }
    loops
}

/// `None`: this body stays as it was.
fn body(
    m: &Module,
    b: &mut Body,
    at: At,
    own: &[Taken],
    named: &HashMap<GlobalId, FnId>,
    shapes: &mut Shapes,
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
                    for v in vs {
                        let v = same.get(v).copied().unwrap_or(*v);
                        match known.get(&v) {
                            Some(Known::Fn(g, vs)) => {
                                shape.push(Taken::Fn(*g, vs.len()));
                                values.extend(vs);
                            }
                            Some(Known::Native(n)) => shape.push(Taken::Native(*n)),
                            None => {
                                shape.push(Taken::Value);
                                values.push(v);
                            }
                        }
                    }
                    let group = &m.bodies[f.0 as usize].group;
                    for g in group.iter().chain([f]) {
                        // (Made at two places, with other functions: refused.)
                        if shapes.get(g).is_some_and(|old| *old != shape) {
                            return None;
                        }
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
    let takes = |f: FnId, n: usize| {
        let (min, max) = m.bodies[f.0 as usize].arities();
        // (Its body may have received its new parameters already.)
        let more = shapes.get(&f).filter(|_| m.bodies[f.0 as usize].captures.is_empty()).map_or(0, |s| s.iter().map(width).sum());
        (min as usize - more..=max as usize - more).contains(&n)
    };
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

    // The functions of the language that call one of these.
    let mut maker = Maker { b, at, loops };
    let mut block = 0;
    while block < maker.b.blocks.len() {
        maker.last(block, &known);
        let mut i = 0;
        while i < maker.b.blocks[block].insts.len() {
            if maker.expand(block, i, &known, &takes) {
                // What follows it is in another block, seen later.
                break;
            }
            i += 1;
        }
        block += 1;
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
            // (One of these names read as a value: for `facts` to refuse.)
            for i in b.blocks.iter_mut().flat_map(|b| &mut b.insts).filter(|i| read.contains(&i.out)) {
                if let Op::Global(g, _) = &i.op {
                    if let Some(f) = named.get(g) {
                        i.op = Op::Closure(*f, vec![]);
                    }
                }
            }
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

    fn error(&mut self, call: Val, last: bool) {
        self.loops.errors.insert((self.at, call));
        if last {
            self.loops.last.insert((self.at, call));
        }
    }

    /// `map(xs f)` in tail position: the call, then its value.
    fn last(&mut self, block: usize, known: &HashMap<Val, Known>) {
        let End::TailCall { f: f @ Callee::Native(n), args, test, span } = &self.b.blocks[block].end else { return };
        let name = BUILTINS[*n as usize].name;
        // (`a and map(xs f)`: an error, which the others do not tell.)
        let made = args.last().is_some_and(|v| known.contains_key(v)) && (!test || matches!(name, "any" | "all"));
        if made && (LOOPS.contains(&name) || name == "sum") {
            let (op, span) = (Op::Call(*f, args.clone()), *span);
            let out = self.op(Block(block as u32), op, span);
            self.end(Block(block as u32), End::Return(out));
            self.loops.last.insert((self.at, out));
        }
    }

    /// Writes the loop for the instruction `i` when it is one of them.
    fn expand(&mut self, block: usize, i: usize, known: &HashMap<Val, Known>, takes: &dyn Fn(FnId, usize) -> bool) -> bool {
        let inst = &self.b.blocks[block].insts[i];
        let Op::Call(Callee::Native(native), args) = &inst.op else { return false };
        let (native, args, out, span) = (*native, args.clone(), inst.out, inst.span.0);
        let name = BUILTINS[native as usize].name;
        let more = usize::from(matches!(name, "fold" | "scan"));
        let right = LOOPS.contains(&name) && args.len() == 2 + more || name == "sum" && args.len() == 2;
        let Some(f) = args.last().and_then(|f| known.get(f)).filter(|_| right).cloned() else { return false };
        let fits = match &f {
            Known::Fn(g, _) => takes(*g, 1 + more),
            Known::Native(n) => (BUILTINS[*n as usize].min..=BUILTINS[*n as usize].max).contains(&(1 + more)),
        };
        if !fits {
            return false;
        }
        let last = self.loops.last.remove(&(self.at, out));
        let xs = args[0];
        let start = Block(block as u32);

        // What comes after: it receives the result.
        let rest = self.b.blocks[block].insts.split_off(i + 1);
        self.b.blocks[block].insts.pop();
        let (after, _) = self.block(0);
        let end = std::mem::replace(&mut self.b.blocks[block].end, End::Goto(go(after, vec![])));
        let data = &mut self.b.blocks[after.0 as usize];
        (data.params, data.insts, data.end) = (vec![out], rest, end);

        // A list, for sure or not.
        let range = self.b.blocks.iter().flat_map(|b| &b.insts).any(|i| i.out == xs && matches!(i.op, Op::Range(..) | Op::List(_)));
        let mut at = start;
        if !range {
            let is = self.op(at, Op::Test(xs, Test::List { n: 0, more: true }), span);
            let ((yes, _), (no, _)) = (self.block(0), self.block(0));
            self.end(at, End::If(is, go(yes, vec![]), go(no, vec![]), span));
            let wrong = self.op(no, Op::Call(Callee::Native(native), vec![xs]), span);
            self.error(wrong, last);
            self.end(no, End::Goto(go(after, vec![wrong])));
            at = yes;
        }
        let list = self.op(at, Op::Items(xs, 1), span);
        let zero = self.op(at, Op::Const(Const::Int(0)), span);
        // What the loop builds: a list, a value, nothing.
        let mut states = Vec::new();
        if matches!(name, "fold" | "scan") {
            states.push(args[1]);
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
        let call = |m: &mut Self, args: Vec<Val>| {
            let op = match &f {
                Known::Fn(g, vs) => Op::Call(Callee::Fn(*g), [args, vs.clone()].concat()),
                Known::Native(n) => Op::Call(Callee::Native(*n), args),
            };
            let y = m.op(inside, op, span);
            m.loops.calls.insert((m.at, y));
            if last {
                m.loops.last.insert((m.at, y));
            }
            y
        };
        let turn = |state: Vec<Val>| End::Goto(go(head, [vec![next], state].concat()));
        match name {
            "map" | "sum" => {
                let y = call(self, vec![x]);
                let more = self.op(inside, Op::Append(state[0], y, Spread::One), span);
                self.end(inside, turn(vec![more]));
            }
            "fold" => {
                let y = call(self, vec![state[0], x]);
                self.end(inside, turn(vec![y]));
            }
            "scan" => {
                let y = call(self, vec![state[0], x]);
                let more = self.op(inside, Op::Append(state[1], y, Spread::One), span);
                self.end(inside, turn(vec![y, more]));
            }
            "each" => {
                call(self, vec![x]);
                self.end(inside, turn(vec![]));
            }
            _ => {
                let y = call(self, vec![x]);
                let ((yes, _), (no, _)) = (self.block(0), self.block(0));
                let ((other, _), (wrong, _)) = (self.block(0), self.block(0));
                let c = self.op(inside, Op::Test(y, Test::Same(Const::Bool(true))), span);
                self.end(inside, End::If(c, go(yes, vec![]), go(other, vec![]), span));
                let c = self.op(other, Op::Test(y, Test::Same(Const::Bool(false))), span);
                self.end(other, End::If(c, go(no, vec![]), go(wrong, vec![]), span));
                let unit = self.op(wrong, Op::Const(Const::Unit), span);
                let v = self.op(wrong, Op::Call(Callee::Native(native), vec![unit, y]), span);
                self.error(v, last);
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
        let result = match name {
            "each" => self.op(done, Op::Const(Const::Unit), span),
            "any" | "all" => self.op(done, Op::Const(Const::Bool(name == "all")), span),
            "scan" => state[1],
            "sum" => {
                let total = self.op(done, Op::Call(Callee::Native(native), vec![state[0]]), span);
                if last {
                    self.loops.last.insert((self.at, total));
                }
                total
            }
            _ => state[0],
        };
        self.end(done, End::Goto(go(after, vec![result])));
        true
    }
}
