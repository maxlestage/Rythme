//! Who frees what. A large number, a text or a list counts its owners; this says, for
//! a body of the MIR, where one more is counted and where one goes, so that
//! each value is freed once, as soon as nothing reads it anymore.
//!
//! Each value that may be counted has one owner: the code that holds it. The
//! function called, the name of the program, the block that receives it take
//! it over; what is read again later is counted once more before. Any
//! backend can follow this plan: nothing here knows of machine code.

use std::collections::{BTreeMap, BTreeSet};

use rythme::builtins::at_place;
use rythme_ir::hir::Const;
use rythme_ir::mir::{Body, Callee, End, Op, Spread, Val};

use crate::facts::Kind;

/// Values to count once more (one entry for each time), then to forget.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Change {
    pub dup: Vec<Val>,
    pub drop: Vec<Val>,
}

#[derive(Clone, Debug, Default)]
pub struct BlockCounts {
    /// At the start: the parameters that nothing reads.
    pub start: Vec<Val>,
    /// For each instruction, `dup` before it and `drop` after it.
    pub insts: Vec<Change>,
    /// The same for a call at the end.
    pub end: Change,
    /// For each jump, on the way.
    pub jumps: Vec<Change>,
}

type Set = BTreeSet<Val>;

/// A value written in the program lives as long as it: nobody owns it.
fn fixed(b: &Body) -> Vec<bool> {
    let mut out = vec![false; b.vals.len()];
    for i in b.blocks.iter().flat_map(|b| &b.insts) {
        out[i.out.0 as usize] = matches!(i.op, Op::Const(Const::Big(_) | Const::Text(_) | Const::Symbol(_)));
    }
    out
}

/// The values that `op` takes over; it only reads the others.
fn taken(op: &Op) -> Vec<Val> {
    match op {
        Op::Call(f, args) if takes(f) => with_function(f, args),
        Op::SetGlobal(_, v) | Op::Items(v, _) | Op::Sized(v) => vec![*v],
        // (Those that no definition accepts are kept until the message.)
        Op::List(vs) | Op::Closure(_, vs) => vs.clone(),
        // A list that nothing else holds changes where it is.
        Op::Append(l, x, Spread::One) => vec![*l, *x],
        Op::Append(l, _, Spread::All) | Op::Merge(l, _) => vec![*l],
        Op::Record(fields) => fields.iter().map(|f| f.1).collect(),
        Op::With(r, fields) => fields.iter().map(|f| f.1).chain([*r]).collect(),
        Op::Change { from, value, .. } => vec![*from, *value],
        _ => Vec::new(),
    }
}

/// The function of a call when it is a value, and its arguments.
fn with_function(f: &Callee, args: &[Val]) -> Vec<Val> {
    let f = if let Callee::Val(f) = f { Some(*f) } else { None };
    args.iter().copied().chain(f).collect()
}

/// Does this function take over its arguments? (Not when it only looks at them.)
pub fn takes(f: &Callee) -> bool {
    match f {
        Callee::Fn(_) | Callee::Val(_) => true,
        Callee::Native(n) => matches!(at_place(*n).name, "push" | "set_at" | "put" | "remove" | "update" | "update_at"),
        Callee::Sibling(_) => false,
    }
}

struct Plan<'a> {
    body: &'a Body,
    owned: Vec<bool>,
    fixed: Vec<bool>,
}

impl Plan<'_> {
    fn owned(&self, v: Val) -> bool {
        self.owned[v.0 as usize]
    }

    /// What a step must do, when it takes `taken`, reads `reads`, and `live`
    /// is read later.
    fn step(&self, taken: &[Val], reads: &[Val], live: &Set) -> Change {
        let mut c = Change::default();
        let each: Set = reads.iter().chain(taken).copied().collect();
        for v in each {
            let times = taken.iter().filter(|t| **t == v).count();
            if self.fixed[v.0 as usize] {
                c.dup.extend(vec![v; times]);
            } else if self.owned(v) {
                match times + usize::from(live.contains(&v)) {
                    0 => c.drop.push(v),
                    n => c.dup.extend(vec![v; n - 1]),
                }
            }
        }
        c
    }

    /// The values owned at the end of the block `b`, when `before` gives those
    /// that each block needs from outside of it.
    fn at_end(&self, b: usize, before: &[Set]) -> Set {
        let end = &self.body.blocks[b].end;
        let mut live: Set = end.reads().into_iter().filter(|v| self.owned(*v)).collect();
        end.gotos().iter().for_each(|g| live.extend(&before[g.to.0 as usize]));
        live
    }

    /// The values that each block needs from outside of it; nothing when more
    /// than `most` are held in all, over all the instructions.
    fn before(&self, most: usize) -> Option<Vec<Set>> {
        let blocks = &self.body.blocks;
        let mut before = vec![Set::new(); blocks.len()];
        let mut changed = true;
        while changed {
            changed = false;
            let mut held = 0;
            for b in (0..blocks.len()).rev() {
                let mut live = self.at_end(b, &before);
                for i in blocks[b].insts.iter().rev() {
                    held += live.len();
                    live.remove(&i.out);
                    live.extend(i.op.reads().into_iter().filter(|v| self.owned(*v)));
                }
                if held > most {
                    return None;
                }
                blocks[b].params.iter().for_each(|p| _ = live.remove(p));
                changed |= live != before[b];
                before[b] = live;
            }
        }
        Some(before)
    }
}

fn plan<'a>(body: &'a Body, kinds: &[Kind]) -> Plan<'a> {
    let fixed = fixed(body);
    let owned = kinds.iter().zip(&fixed).map(|(k, fixed)| k.counted() && !fixed).collect();
    Plan { body, owned, fixed }
}

/// The time and the memory that machine code asks for grow with the values
/// held at each instruction: a million takes about 1 GB.
const MOST: usize = 1_000_000;

/// Does this code hold too many values at once to become machine code?
pub fn too_large(body: &Body, kinds: &[Kind]) -> bool {
    plan(body, kinds).before(MOST).is_none()
}

pub fn of(body: &Body, kinds: &[Kind]) -> Vec<BlockCounts> {
    let plan = plan(body, kinds);
    let count = body.blocks.len();
    let before = plan.before(usize::MAX).expect("no limit");
    let counts: Vec<BlockCounts> = (0..count).map(|b| block(&plan, b, &before)).collect();
    // (A broken plan would free a value twice: better no program.)
    if let Err(why) = check(body, kinds, &counts) {
        panic!("broken counts: {why}");
    }
    counts
}

fn block(plan: &Plan, b: usize, before: &[Set]) -> BlockCounts {
    let data = &plan.body.blocks[b];
    let mut out = BlockCounts::default();
    let live = plan.at_end(b, before);
    // The jumps: each one gives its values, and forgets what the other needs.
    let reads: Vec<Val> = live.iter().copied().collect();
    for g in data.end.gotos() {
        out.jumps.push(plan.step(&g.args, &reads, &before[g.to.0 as usize]));
    }
    let none = Set::new();
    out.end = match &data.end {
        End::Return(v) => plan.step(&[*v], &[], &none),
        End::TailCall { f, args, .. } if takes(f) => plan.step(&with_function(f, args), &[], &none),
        End::TailCall { args, .. } => plan.step(&[], args, &none),
        _ => Change::default(),
    };
    let mut live = live;
    for i in data.insts.iter().rev() {
        let reads = i.op.reads();
        let unread = plan.owned(i.out) && !live.remove(&i.out);
        let mut c = plan.step(&taken(&i.op), &reads, &live);
        c.drop.extend(unread.then_some(i.out));
        out.insts.push(c);
        live.extend(reads.into_iter().filter(|v| plan.owned(*v)));
    }
    out.insts.reverse();
    out.start = data.params.iter().copied().filter(|p| plan.owned(*p) && !live.contains(p)).collect();
    out
}

/// What the frame of a function owns while something else runs, so that the
/// runtime can free it when a task stops there.
#[derive(Default)]
pub struct Frame {
    /// For each block: at its start, then at each instruction, then at its end,
    /// the values that it owns while the runtime works, each one as many times
    /// as it does. (Those that the runtime takes over are still there: it only
    /// has them when it succeeds.)
    pub held: Vec<Vec<Vec<Val>>>,
    /// The same while a function of the program, which has its arguments, runs.
    pub left: Vec<Vec<Vec<Val>>>,
    /// The place of each value in the frame. Two values held at the same time
    /// have different ones.
    pub homes: Vec<Option<u32>>,
    pub places: u32,
    /// The values written in the program: only held once they are counted
    /// more, and put in their place then.
    pub fixed: Vec<bool>,
}

/// May the runtime stop the program at this instruction?
fn may_stop(op: &Op) -> bool {
    let names = matches!(op, Op::Const(_) | Op::Global(_, true) | Op::Defined(_) | Op::Captured(_) | Op::Sibling(_) | Op::SetGlobal(..));
    let makes = matches!(op, Op::Closure(..) | Op::List(_) | Op::Record(_) | Op::With(..) | Op::Append(_, _, Spread::One));
    let reads = matches!(op, Op::Test(..) | Op::Field(..) | Op::Part(..) | Op::Rest(..));
    !(names || makes || reads)
}

pub fn frame(body: &Body, kinds: &[Kind], counts: &[BlockCounts]) -> Frame {
    let plan = plan(body, kinds);
    let before = plan.before(usize::MAX).expect("no limit");
    let mut out = Frame { homes: vec![None; body.vals.len()], fixed: plan.fixed.clone(), ..Frame::default() };
    // For each value, those that are there with it.
    let mut near: BTreeMap<Val, Set> = BTreeMap::new();
    // (Of a list that is not made, `Kind::Arguments`, its parts are held.)
    let mut parts: BTreeMap<Val, Vec<Val>> = BTreeMap::new();
    for (b, data) in body.blocks.iter().enumerate() {
        let mut held: BTreeMap<Val, usize> = BTreeMap::new();
        before[b].iter().chain(data.params.iter().filter(|p| plan.owned(**p))).for_each(|v| *held.entry(*v).or_default() += 1);
        let all = |held: &BTreeMap<Val, usize>| held.iter().flat_map(|(v, n)| vec![*v; *n]).collect::<Vec<Val>>();
        let mut meet = |held: &BTreeMap<Val, usize>, vs: &[Val]| {
            for v in vs.iter().filter(|v| held.contains_key(v)) {
                for x in held.keys().filter(|x| *x != v) {
                    near.entry(*v).or_default().insert(*x);
                    near.entry(*x).or_default().insert(*v);
                }
            }
        };
        let add = |held: &mut BTreeMap<Val, usize>, vs: &[Val]| {
            vs.iter().filter(|v| kinds[v.0 as usize].counted()).for_each(|v| *held.entry(*v).or_default() += 1);
        };
        let cut = |held: &mut BTreeMap<Val, usize>, vs: &[Val]| {
            for v in vs {
                if let Some(n) = held.get_mut(v) {
                    *n -= 1;
                    if *n == 0 {
                        held.remove(v);
                    }
                }
            }
        };
        // (Each one, the first time: this also says who meets whom.)
        let first: Vec<Val> = held.keys().copied().collect();
        meet(&held, &first);
        cut(&mut held, &counts[b].start);
        let (mut during, mut left) = (vec![all(&held)], vec![Vec::new()]);
        for (i, c) in data.insts.iter().zip(&counts[b].insts) {
            add(&mut held, &c.dup);
            meet(&held, &c.dup);
            during.push(if may_stop(&i.op) { all(&held) } else { Vec::new() });
            if kinds[i.out.0 as usize] == Kind::Arguments {
                let vs = taken(&i.op);
                parts.insert(i.out, vs.iter().copied().filter(|v| held.contains_key(v)).collect());
            } else {
                cut(&mut held, &taken(&i.op));
                let used: Vec<Val> = i.op.reads().iter().filter_map(|v| parts.get(v)).flatten().copied().collect();
                cut(&mut held, &used);
            }
            left.push(if matches!(i.op, Op::Call(..)) { all(&held) } else { Vec::new() });
            if plan.owned(i.out) {
                add(&mut held, &[i.out]);
                meet(&held, &[i.out]);
            }
            cut(&mut held, &c.drop);
        }
        add(&mut held, &counts[b].end.dup);
        meet(&held, &counts[b].end.dup);
        during.push(all(&held));
        left.push(Vec::new());
        out.held.push(during);
        out.left.push(left);
    }
    let wanted: Set = out.held.iter().chain(&out.left).flatten().flatten().copied().collect();
    for v in &wanted {
        let used: BTreeSet<u32> = near.get(v).into_iter().flatten().filter_map(|x| out.homes[x.0 as usize]).collect();
        let home = (0..).find(|n| !used.contains(n)).expect("a place");
        out.homes[v.0 as usize] = Some(home);
        out.places = out.places.max(home + 1);
    }
    out
}

/// Follows the plan along each block, counting the owners: a value is read
/// while it has one, and each block receives what it needs, no more. A value
/// written in the program only counts those it was given more.
pub fn check(body: &Body, kinds: &[Kind], counts: &[BlockCounts]) -> Result<(), String> {
    let fixed = fixed(body);
    let counted = |v: Val| kinds[v.0 as usize].counted();
    let owned = |v: Val| counted(v) && !fixed[v.0 as usize];
    let mut needs: Vec<Option<Set>> = vec![None; body.blocks.len()];
    // What holds at the start of a block is what its first jump gives.
    let mut todo: Vec<(usize, Set)> = body.starts.iter().map(|s| (s.0 as usize, Set::new())).collect();
    while let Some((b, given)) = todo.pop() {
        match &needs[b] {
            Some(old) if *old == given => continue,
            Some(old) => return Err(format!("b{b} receives {given:?} or {old:?}")),
            None => needs[b] = Some(given.clone()),
        }
        let (data, plan) = (&body.blocks[b], &counts[b]);
        // (Only the values that have an owner.)
        let mut held: BTreeMap<Val, i64> = BTreeMap::new();
        given.iter().chain(data.params.iter().filter(|p| owned(**p))).for_each(|v| *held.entry(*v).or_default() += 1);
        let change = |held: &mut BTreeMap<Val, i64>, vs: &[Val], by: i64| {
            vs.iter().filter(|v| counted(**v)).for_each(|v| *held.entry(*v).or_default() += by);
            for v in vs {
                match held.get(v) {
                    Some(n) if *n < 0 => return Err(format!("b{b}: v{} is freed twice", v.0)),
                    Some(0) => drop(held.remove(v)),
                    _ => {}
                }
            }
            Ok(())
        };
        let read = |held: &BTreeMap<Val, i64>, vs: &[Val]| match vs.iter().find(|v| owned(**v) && !held.contains_key(v)) {
            Some(v) => Err(format!("b{b}: v{} is read after it is freed", v.0)),
            None => Ok(()),
        };
        change(&mut held, &plan.start, -1)?;
        for (i, c) in data.insts.iter().zip(&plan.insts) {
            read(&held, &i.op.reads())?;
            change(&mut held, &c.dup, 1)?;
            change(&mut held, &taken(&i.op), -1)?;
            if owned(i.out) {
                change(&mut held, &[i.out], 1)?;
            }
            change(&mut held, &c.drop, -1)?;
        }
        read(&held, &data.end.reads())?;
        for (g, c) in data.end.gotos().iter().zip(&plan.jumps) {
            let mut held = held.clone();
            change(&mut held, &c.dup, 1)?;
            change(&mut held, &g.args, -1)?;
            change(&mut held, &c.drop, -1)?;
            if let Some((v, n)) = held.iter().find(|(_, n)| **n > 1) {
                return Err(format!("b{b}: v{} is counted {n} times", v.0));
            }
            todo.push((g.to.0 as usize, held.into_keys().collect()));
        }
        change(&mut held, &plan.end.dup, 1)?;
        match &data.end {
            End::Return(v) => change(&mut held, &[*v], -1)?,
            End::TailCall { f, args, .. } if takes(f) => change(&mut held, &with_function(f, args), -1)?,
            _ => {}
        }
        change(&mut held, &plan.end.drop, -1)?;
        // (The program stops: only what the message shows is still held.)
        let shown = if let End::Fail(_, v, _) = &data.end { Some(*v) } else { None };
        if data.end.gotos().is_empty() {
            if let Some(v) = held.keys().find(|v| Some(**v) != shown) {
                return Err(format!("b{b}: v{} is never freed", v.0));
            }
        }
    }
    Ok(())
}
