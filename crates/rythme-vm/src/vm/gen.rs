//! Turns the tree that `compile` prepares (local names as slots) into the
//! instructions of the virtual machine.
//!
//! Each expression is written to a register given by its parent (`expr`), or
//! read from the register of a local name when it is one (`operand`): `x + 1`
//! reads `x` where it is. Temporary values take the registers after the slots
//! of the local names, one after the other, and give them back when their
//! expression is done. The arguments of a call take the registers right
//! after the callee: they become the first slots of the callee's frame.
//!
//! The order of evaluation is the one of the tree-walking interpreter it
//! replaces: left to right, the function of a call before its arguments, so
//! that the same error is reported first.

use std::rc::Rc;

use super::{
    Callee, ChangeSite, ChangeStep, Chunk, FieldSite, GroupSite, MethodSite, Op, Pc, Reg, ReplaceFn, ReplaceName, ReplaceSite, SiblingSite,
};
use crate::ast::{BinOp, UnOp};
use crate::compile::{Arm, Change, ClauseCode, Ensured, Field, Item, Kind, Method, Node, Part, Pat, Shown, Step, Stmt};
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::{Record, Shape, Value};

/// The instructions of a function whose local names take `slots` slots, and
/// where a call starts when it gives fewer arguments (`FnCode::entries`).
/// `self_slot`: where it sees itself by its name; `simple`: one definition
/// whose parameters are plain names, without guard.
pub fn function(
    slots: usize,
    self_slot: Option<u32>,
    simple: bool,
    arity: usize,
    clauses: &[ClauseCode],
    changed: &[u32],
) -> (Chunk, Box<[Pc]>) {
    let mut g = Gen::new(slots, changed);
    let argc = |n: usize| u32::try_from(n).expect("fewer than 4 billion parameters");
    let mut entries = Vec::new();
    // What a call does first, with all its arguments; then, each on its own
    // way to the same place, those that lack some: their default values.
    g.set_self(self_slot);
    for clause in clauses {
        let mut fails = g.tests(clause);
        if !clause.defaults.is_empty() {
            let mut ready = vec![g.emit(Op::Jump { to: 0 }, Span::default())];
            for n in 1..=clause.defaults.len() {
                let given = arity - n;
                entries.push(g.here());
                g.set_self(self_slot);
                let fails = g.tests(clause);
                for (i, value) in clause.defaults[clause.defaults.len() - n..].iter().enumerate() {
                    let mark = g.next;
                    g.expr(value, argc(given + i));
                    g.next = mark;
                }
                ready.push(g.emit(Op::Jump { to: 0 }, Span::default()));
                if !fails.is_empty() {
                    g.land(fails);
                    g.emit(Op::NoClause { argc: argc(given) }, Span::default());
                }
            }
            g.land(ready);
        }
        if let Some(guard) = &clause.guard {
            let start = g.here();
            g.cond(guard, false, &mut fails);
            g.chose(start);
        }
        g.tail(&clause.body);
        g.land(fails);
    }
    if !simple {
        g.emit(Op::NoClause { argc: argc(arity) }, Span::default());
    }
    // Code prepared for the debugger shows the local names of the frame at
    // each pause: they keep their values there.
    if g.c.stops.is_empty() {
        last_uses(&mut g.c);
    }
    finish(&mut g.c, arity, &entries);
    entries.iter().for_each(|&pc| assert!((pc as usize) < g.c.ops.len()));
    (g.c, entries.into())
}

/// The instructions of an expression outside of any function, whose local
/// names take `slots` slots: it gives its value.
pub fn top(node: &Node, slots: usize, changed: &[u32]) -> Chunk {
    let mut g = Gen::new(slots, changed);
    g.top = true;
    let r = g.operand(node);
    g.emit(Op::Return { src: r, free: 0 }, node.span);
    finish(&mut g.c, slots, &[]);
    g.c
}

/// The last pass over the instructions: what `run` relies on is checked, then
/// the ends of the function are told which registers they free, and each jump
/// counts from the instruction after it.
fn finish(c: &mut Chunk, given: usize, entries: &[Pc]) {
    c.check();
    frees(c, given, entries);
    for i in 0..c.ops.len() {
        if let Some(to) = target_mut(&mut c.ops[i]) {
            *to = to.wrapping_sub(i as u32 + 1);
        }
    }
}

/// Gives each `Return` and each call in tail position the register from which
/// the registers of the frame surely hold no memory there: they need not be
/// freed one by one. Most registers above the names are the arguments of
/// calls, which the functions called used up.
///
/// Followed from the starts of the function (its first instruction and those
/// of `entries`), where its first `given` registers hold its arguments, along
/// each way it may take. (The others may still hold what the caller left in
/// them: these are registers of the caller too, which frees them.)
fn frees(c: &mut Chunk, given: usize, entries: &[Pc]) {
    let regs = c.regs as Reg;
    let words = c.regs.div_ceil(64).max(1);
    let mut start = vec![0u64; words];
    (0..given.min(c.regs)).for_each(|r| start[r / 64] |= 1 << (r % 64));
    // The registers that may hold memory before each instruction met.
    let mut before: Vec<Option<Box<[u64]>>> = vec![None; c.ops.len()];
    let mut ready = Vec::new();
    // One more way to the instruction `to`: read (again) when it adds a register.
    let mut go = |to: usize, held: &[u64], ready: &mut Vec<usize>| match &mut before[to] {
        Some(old) => {
            let mut more = false;
            for (w, x) in old.iter_mut().zip(held) {
                more |= x & !*w != 0;
                *w |= x;
            }
            if more {
                ready.push(to);
            }
            old.clone()
        }
        none => {
            ready.push(to);
            none.insert(held.into()).clone()
        }
    };
    let _ = go(0, &start, &mut ready);
    for &pc in entries {
        let _ = go(pc as usize, &start, &mut ready);
    }
    while let Some(i) = ready.pop() {
        let mut held = go(i, &[], &mut ready);
        let op = c.ops[i];
        match op {
            Op::Return { .. }
            | Op::TailCall { .. }
            | Op::TailCallGlobal { .. }
            | Op::TailCallSibling { .. }
            | Op::TailCallMethod { .. }
            | Op::NoCase { .. }
            | Op::NoClause { .. }
            | Op::Broken { .. } => continue,
            _ => {}
        }
        after(c, &op, &mut held);
        if let Some(to) = target(&op) {
            go(to as usize, &held, &mut ready);
        }
        if let Op::SetItem { .. } | Op::ItemOp { .. } = op {
            go(i + 2, &held, &mut ready);
        }
        if !matches!(op, Op::Jump { .. } | Op::Loop { .. }) {
            go(i + 1, &held, &mut ready);
        }
    }
    for (i, held) in before.into_iter().enumerate() {
        // (An instruction that no way leads to never runs.)
        let Some(mut held) = held else { continue };
        let clear = |held: &mut [u64], from: Reg, len: u32| (from..from + len).for_each(|r| held[r as usize / 64] &= !(1 << (r % 64)));
        match c.ops[i] {
            Op::Return { src, .. } => clear(&mut held, src, 1),
            Op::TailCall { f, argc, .. } => clear(&mut held, f + 1, argc),
            Op::TailCallGlobal { site, .. } => clear(&mut held, c.calls[site as usize].args, c.calls[site as usize].argc),
            Op::TailCallSibling { site, .. } => clear(&mut held, c.siblings[site as usize].args, c.siblings[site as usize].argc),
            _ => continue,
        }
        let last = held.iter().enumerate().rev().find(|(_, w)| **w != 0);
        // (`after` may name registers above those of the frame.)
        let from = last.map_or(0, |(i, w)| i as u32 * 64 + (64 - w.leading_zeros())).min(regs);
        if let Op::Return { free, .. } | Op::TailCall { free, .. } | Op::TailCallGlobal { free, .. } | Op::TailCallSibling { free, .. } =
            &mut c.ops[i]
        {
            *free = from;
        }
    }
}

/// The registers that may hold memory after the instruction `op`, for
/// `frees`: `held` were those before it. (An instruction not named here may
/// leave some in any register.)
fn after(c: &Chunk, op: &Op, held: &mut [u64]) {
    let mut set = |r: Reg, holds: bool| {
        let (w, bit) = (&mut held[r as usize / 64], 1 << (r % 64));
        *w = if holds { *w | bit } else { *w & !bit };
    };
    // The arguments of a call are used up; its result may be anything.
    let mut call = |from: Reg, len: u32, dst: Reg| {
        (from..from + len).for_each(|r| set(r, false));
        set(dst, true);
    };
    match *op {
        Op::Call { dst, f, argc } => call(f, argc + 1, dst),
        Op::CallGlobal { argc, dst, args, .. } => call(args, argc as u32, dst),
        Op::CallSibling { dst, site } => call(c.siblings[site as usize].args, c.siblings[site as usize].argc, dst),
        Op::CallMethod { dst, site, f } => call(f, c.methods[site as usize].argc + 2, dst),
        Op::MethodFn { f, .. } => set(f, true),
        Op::Int { dst, .. } => set(dst, false),
        Op::Const { dst, k } => set(dst, !crate::value::is_plain(&c.consts[k as usize])),
        Op::Take { dst, src } => {
            set(dst, true);
            set(src, false);
        }
        Op::Move { dst, .. }
        | Op::Captured { dst, .. }
        | Op::Global { dst, .. }
        | Op::Sibling { dst, .. }
        | Op::Closure { dst, .. }
        | Op::SetSelf { dst }
        | Op::Binary { dst, .. }
        | Op::BinaryInt { dst, .. }
        | Op::Add { dst, .. }
        | Op::Sub { dst, .. }
        | Op::Mul { dst, .. }
        | Op::AddInt { dst, .. }
        | Op::SubInt { dst, .. }
        | Op::MulInt { dst, .. }
        | Op::ModInt { dst, .. }
        | Op::DivInt { dst, .. }
        | Op::Unary { dst, .. }
        | Op::Index { dst, .. }
        | Op::Range { dst, .. }
        | Op::Try { dst, .. }
        | Op::TryOr { dst, .. }
        | Op::List { dst, .. }
        | Op::ListNew { dst, .. }
        | Op::ListFrom { dst, .. }
        | Op::ListPush { dst, .. }
        | Op::ListSpread { dst, .. }
        | Op::Record { dst, .. }
        | Op::RecordNew { dst }
        | Op::RecordSet { dst, .. }
        | Op::RecordSets { dst, .. }
        | Op::RecordSpread { dst, .. }
        | Op::TextLit { dst, .. }
        | Op::TextVal { dst, .. }
        | Op::ForNext { dst, .. }
        | Op::ForTurn { dst, .. }
        | Op::ForPrep { list: dst, .. }
        | Op::ForRange { list: dst, .. } => set(dst, true),
        Op::Field { dst, site, .. } => {
            set(c.fields[site as usize].arg, true);
            set(dst, true);
        }
        Op::MatchCtor { site, .. } => c.ctors[site as usize].binds.iter().flatten().for_each(|&slot| set(slot, true)),
        Op::ListCheck { .. }
        | Op::Jump { .. }
        | Op::Loop { .. }
        | Op::JumpIf { .. }
        | Op::JumpCmp { .. }
        | Op::JumpCmpInt { .. }
        | Op::LoopCmp { .. }
        | Op::LoopCmpInt { .. }
        | Op::SetGlobal { .. }
        | Op::SetItem { .. }
        | Op::ItemOp { .. } => {}
        _ => held.fill(u64::MAX),
    }
}

/// Turns each `Move` whose source is read by no instruction that may run
/// after it into a `Take`: the value goes to its new register instead of
/// being copied (one more count of its memory, freed again with the frame).
/// The arguments of a call are copies of local names, most often used for
/// the last time there (`insert(l x)`, `size(l) + size(r)`). The same for
/// the value matched by a constructor pattern (`CtorSite::last`) and for the
/// record that `{..r a: x}` updates (`UpdateSite::last`).
///
/// The registers read after each instruction are found in one pass from the
/// end, and in a few more when the function has loops, whose jumps go back
/// (a function that calls itself last starts again with new arguments in its
/// first registers and frees the others). Errors read nothing more: their
/// messages show the values that the instruction that fails reads, and the
/// debugger only shows the local names of code prepared for it (with
/// `Stop`), which keeps every `Move`.
fn last_uses(c: &mut Chunk) {
    let n = c.ops.len();
    let words = c.regs.div_ceil(64).max(1);
    // The registers read by the instruction `i` or after it: `n` sets of `words` words.
    let mut live = vec![0u64; (n + 1) * words];
    // With a jump back, what is read at its target is not known yet when the
    // jump is met: found again until nothing more is.
    let back = c.ops.iter().enumerate().any(|(i, op)| target(op).is_some_and(|to| to as usize <= i));
    if back {
        while pass(c, &mut live, words, false) {}
    }
    pass(c, &mut live, words, true);
}

/// Where the instruction may jump.
fn target(op: &Op) -> Option<Pc> {
    match *op {
        Op::Jump { to }
        | Op::Loop { to }
        | Op::ForNext { to, .. }
        | Op::ForTurn { to, .. }
        | Op::JumpIf { to, .. }
        | Op::JumpCmp { to, .. }
        | Op::JumpCmpInt { to, .. }
        | Op::LoopCmp { to, .. }
        | Op::LoopCmpInt { to, .. }
        | Op::TryOr { to, .. } => Some(to),
        Op::Match { fail, .. } | Op::MatchCtor { fail, .. } => Some(fail),
        Op::Replace { done, .. } => Some(done),
        _ => None,
    }
}

/// `target`, to change it.
fn target_mut(op: &mut Op) -> Option<&mut Pc> {
    match op {
        Op::Jump { to }
        | Op::Loop { to }
        | Op::ForNext { to, .. }
        | Op::ForTurn { to, .. }
        | Op::JumpIf { to, .. }
        | Op::JumpCmp { to, .. }
        | Op::JumpCmpInt { to, .. }
        | Op::LoopCmp { to, .. }
        | Op::LoopCmpInt { to, .. }
        | Op::TryOr { to, .. } => Some(to),
        Op::Match { fail, .. } | Op::MatchCtor { fail, .. } => Some(fail),
        Op::Replace { done, .. } => Some(done),
        _ => None,
    }
}

/// A pass of `last_uses`, from the last instruction to the first: whether
/// it found registers read that `live` had not. `apply`: they are all found,
/// the instructions change.
fn pass(c: &mut Chunk, live: &mut [u64], words: usize, apply: bool) -> bool {
    let n = c.ops.len();
    let mut found = false;
    let mut now = vec![0u64; words];
    for i in (0..n).rev() {
        let op = c.ops[i];
        now.fill(0);
        let here = &mut now[..];
        // What runs next: the next instruction, the target of a jump.
        let next = |pc: usize| &live[pc * words..(pc + 1) * words];
        let goes_on = !matches!(
            op,
            Op::Return { .. }
                | Op::TailCall { .. }
                | Op::TailCallGlobal { .. }
                | Op::TailCallSibling { .. }
                | Op::TailCallMethod { .. }
                | Op::NoCase { .. }
                | Op::NoClause { .. }
                | Op::Broken { .. }
                | Op::Jump { .. }
                | Op::Loop { .. }
        );
        if goes_on && i + 1 < n {
            here.copy_from_slice(next(i + 1));
        }
        // A constructor pattern whose value is read by nothing after it
        // matches (the instructions that follow; not those of the next
        // pattern, tried when it does not match).
        if let (Op::MatchCtor { src, site, .. }, true) = (op, apply) {
            c.ctors[site as usize].last = here[src as usize / 64] & 1 << (src % 64) == 0;
        }
        // `{..r a: x}` where nothing reads `r` after the update.
        if let (Op::RecordSets { dst, site }, true) = (op, apply) {
            let u = &mut c.updates[site as usize];
            let fields = u.first..u.first + u.keys.len() as u32;
            u.last = u.from != dst && !fields.contains(&u.from) && here[u.from as usize / 64] & 1 << (u.from % 64) == 0;
        }
        if let Some(to) = target(&op) {
            for (w, x) in here.iter_mut().zip(next(to as usize)) {
                *w |= x;
            }
        }
        // Done by the instruction before it, or by it.
        if let Op::SetItem { .. } | Op::ItemOp { .. } = op {
            for (w, x) in here.iter_mut().zip(next(i + 2)) {
                *w |= x;
            }
        }
        // `Move` turns into `Take` when nothing after it reads its source.
        if let (Op::Move { dst, src }, true) = (op, apply) {
            if here[src as usize / 64] & 1 << (src % 64) == 0 {
                c.ops[i] = Op::Take { dst, src };
            }
        }
        // What it writes was not read before it.
        if let Some(dst) = written(&op) {
            here[dst as usize / 64] &= !(1 << (dst % 64));
        }
        let read = |here: &mut [u64], r: Reg| here[r as usize / 64] |= 1 << (r % 64);
        let range = |here: &mut [u64], from: Reg, len: u32| (from..from + len).for_each(|r| read(here, r));
        match op {
            Op::Move { src, .. } | Op::Take { src, .. } => read(here, src),
            Op::Const { .. }
            | Op::Int { .. }
            | Op::Captured { .. }
            | Op::Global { .. }
            | Op::Sibling { .. }
            | Op::SetSelf { .. }
            | Op::ListNew { .. }
            | Op::RecordNew { .. }
            | Op::Jump { .. }
            | Op::Loop { .. } => {}
            Op::ForNext { list, .. } | Op::ForTurn { list, .. } => {
                read(here, list);
                read(here, list + 1);
            }
            Op::Closure { f, .. } => c.lambdas[f as usize].1.captures.iter().for_each(|cap| {
                if let crate::compile::Capture::Local(slot) = cap {
                    read(here, *slot);
                }
            }),
            Op::Group { g } => {
                for s in c.groups[g as usize].group.iter() {
                    for cap in &s.code.captures {
                        if let crate::compile::Capture::Local(slot) = cap {
                            read(here, *slot);
                        }
                    }
                }
            }
            Op::Binary { a, b, .. }
            | Op::Add { a, b, .. }
            | Op::Sub { a, b, .. }
            | Op::Mul { a, b, .. }
            | Op::ForRange { a, b, .. }
            | Op::LoopCmp { a, b, .. }
            | Op::Index { obj: a, idx: b, .. }
            | Op::Range { a, b, .. }
            | Op::JumpCmp { a, b, .. } => {
                read(here, a);
                read(here, b);
            }
            Op::BinaryInt { a, .. }
            | Op::AddInt { a, .. }
            | Op::SubInt { a, .. }
            | Op::MulInt { a, .. }
            | Op::ModInt { a, .. }
            | Op::DivInt { a, .. }
            | Op::LoopCmpInt { a, .. }
            | Op::Unary { src: a, .. }
            | Op::Try { src: a, .. }
            | Op::TryOr { src: a, .. }
            | Op::ListFrom { src: a, .. }
            | Op::ListCheck { dst: a }
            | Op::JumpIf { cond: a, .. }
            | Op::JumpCmpInt { a, .. }
            | Op::Match { src: a, .. }
            | Op::MatchCtor { src: a, .. }
            | Op::Let { src: a, .. }
            | Op::NoCase { src: a }
            | Op::ForPrep { list: a, .. }
            | Op::SetGlobal { src: a, .. }
            | Op::Return { src: a, .. } => read(here, a),
            Op::ListPush { dst, src }
            | Op::ListSpread { dst, src }
            | Op::RecordSet { dst, src, .. }
            | Op::RecordSpread { dst, src, .. }
            | Op::TextVal { dst, src, .. } => {
                read(here, dst);
                read(here, src);
            }
            Op::TextLit { dst, .. } => read(here, dst),
            Op::Field { src, site, .. } => {
                read(here, src);
                if let Callee::Local(r) = c.fields[site as usize].func {
                    read(here, r);
                }
            }
            Op::List { first, n, .. } => range(here, first, n),
            Op::Record { shape, first, .. } => range(here, first, c.shapes[shape as usize].len() as u32),
            Op::RecordSets { dst, site } => {
                read(here, dst);
                let u = &c.updates[site as usize];
                range(here, u.first, u.keys.len() as u32);
            }
            Op::Replace { site, .. } => {
                let s = &c.replaces[site as usize];
                range(here, s.args, s.argc);
                if let ReplaceFn::Reg(f) = s.func {
                    read(here, f);
                }
                // The name still has its list then: a copy went to the arguments.
                if let ReplaceName::Local(slot) = s.name {
                    read(here, slot);
                }
            }
            Op::SetItem { list, idx, src, .. } | Op::ItemOp { list, idx, src, .. } => {
                read(here, list);
                read(here, idx);
                read(here, src);
            }
            Op::Change { site } => {
                let s = &c.changes[site as usize];
                read(here, s.value);
                s.path.iter().for_each(|step| {
                    if let ChangeStep::Index(r, ..) = step {
                        read(here, *r);
                    }
                });
                if let ReplaceName::Local(slot) = s.name {
                    read(here, slot);
                }
            }
            Op::Call { f, argc, .. } | Op::TailCall { f, argc, .. } => range(here, f, argc + 1),
            Op::CallGlobal { args, argc, .. } => range(here, args, argc as u32),
            Op::TailCallGlobal { site, .. } => {
                let s = &c.calls[site as usize];
                range(here, s.args, s.argc);
            }
            Op::CallSibling { site, .. } | Op::TailCallSibling { site, .. } => {
                let s = &c.siblings[site as usize];
                range(here, s.args, s.argc);
            }
            Op::MethodFn { site, f } => {
                read(here, f + 1);
                if let Callee::Local(r) = c.methods[site as usize].func {
                    read(here, r);
                }
            }
            Op::CallMethod { site, f, .. } | Op::TailCallMethod { site, f, .. } => range(here, f, c.methods[site as usize].argc + 2),
            Op::Broken { p } => c.promises[p as usize].shown.iter().for_each(|(_, s)| {
                if let Shown::Local(slot) = s {
                    read(here, *slot);
                }
            }),
            // Every register: the arguments shown by the error, the names
            // shown by the debugger.
            Op::NoClause { .. } | Op::Stop { .. } => here.fill(u64::MAX),
        }
        let old = &mut live[i * words..(i + 1) * words];
        if *old != *here {
            found = true;
            old.copy_from_slice(here);
        }
    }
    found
}

/// The register that the instruction surely gives a new value, when it goes
/// on to the next one, without keeping any of the old one (only for the most
/// common instructions: the others are taken to read what they write).
fn written(op: &Op) -> Option<Reg> {
    match *op {
        Op::Move { dst, .. }
        | Op::Take { dst, .. }
        | Op::Const { dst, .. }
        | Op::Int { dst, .. }
        | Op::Captured { dst, .. }
        | Op::Global { dst, .. }
        | Op::Binary { dst, .. }
        | Op::BinaryInt { dst, .. }
        | Op::Add { dst, .. }
        | Op::Sub { dst, .. }
        | Op::Mul { dst, .. }
        | Op::AddInt { dst, .. }
        | Op::SubInt { dst, .. }
        | Op::MulInt { dst, .. }
        | Op::ModInt { dst, .. }
        | Op::DivInt { dst, .. }
        | Op::Unary { dst, .. }
        | Op::Index { dst, .. }
        | Op::Range { dst, .. }
        | Op::Field { dst, .. }
        | Op::List { dst, .. }
        | Op::Record { dst, .. }
        | Op::Call { dst, .. }
        | Op::CallGlobal { dst, .. }
        | Op::CallSibling { dst, .. }
        | Op::CallMethod { dst, .. } => Some(dst),
        _ => None,
    }
}

/// Does the code of `n` write its register last, once everything that it
/// reads is read? `x = if x > 0 then x - 1 else 0` then writes `x` itself.
fn writes_last(n: &Node) -> bool {
    match &n.kind {
        Kind::Const(_) | Kind::Local(_) | Kind::Binary(..) | Kind::Unary(..) | Kind::Index(..) | Kind::Field(..) | Kind::Range(..) => true,
        Kind::Call(..) | Kind::SiblingCall(..) | Kind::Method(_) => true,
        Kind::If(_, a, b) => writes_last(a) && writes_last(b),
        _ => false,
    }
}

/// `x` or a small whole number: an operand read where it is.
fn is_simple(n: &Node) -> bool {
    matches!(n.kind, Kind::Local(_)) || small_int(n).is_some()
}

struct Gen {
    c: Chunk,
    /// The first free register.
    next: Reg,
    /// The slots of the names that get a new value somewhere in the code.
    changed: Vec<u32>,
    /// The first register that is not the slot of a name.
    temps: Reg,
    /// Outside of any function: nothing there can run a tail call.
    top: bool,
    /// The loops around the code being written, the innermost last.
    loops: Vec<Jumps>,
    /// In a function with an `ensures`: the register of its result, and the
    /// jumps to where it is checked.
    finish: Option<(Reg, Vec<usize>)>,
}

/// The jumps of the `break` and the `continue` of a loop, to land later.
#[derive(Default)]
struct Jumps {
    breaks: Vec<usize>,
    continues: Vec<usize>,
}

/// Whether running `n` may give a new value to a name of the frame that has
/// one: only the statements of a block do (a function called changes none of
/// them, the names of the arm of a `match` are new ones).
fn may_assign(n: &Node) -> bool {
    match &n.kind {
        Kind::Const(_) | Kind::Local(_) | Kind::Captured(_) | Kind::Sibling(_) | Kind::Global(..) | Kind::Lambda(..) => false,
        Kind::Break | Kind::Continue => false,
        Kind::Binary(_, a, b, _) | Kind::Index(a, b) | Kind::Logic(_, a, b) | Kind::Range(a, b) => may_assign(a) || may_assign(b),
        Kind::Unary(_, a) | Kind::Field(a, ..) | Kind::Try(a) | Kind::Return(a) => may_assign(a),
        Kind::Call(f, args) => may_assign(f) || args.iter().any(may_assign),
        Kind::Method(m) => may_assign(&m.recv) || m.args.iter().any(may_assign),
        Kind::SiblingCall(_, xs) | Kind::NewRecord(_, xs) => xs.iter().any(may_assign),
        Kind::Template(parts) => parts.iter().any(|p| matches!(p, Part::Expr(x) if may_assign(x))),
        Kind::List(items) => items.iter().any(|(Item::One(x) | Item::Spread(x))| may_assign(x)),
        Kind::Record(fields) => fields.iter().any(|(Field::Field(_, x) | Field::Spread(x))| may_assign(x)),
        Kind::If(c, a, b) => may_assign(c) || may_assign(a) || may_assign(b),
        Kind::Match(x, arms) => may_assign(x) || arms.iter().any(|arm| arm.guard.as_ref().is_some_and(may_assign) || may_assign(&arm.body)),
        Kind::Block(stmts, last) => {
            let may = |s: &Stmt| match s {
                Stmt::Set(_, x) | Stmt::Expr(x) => may_assign(x),
                Stmt::Fn(..) | Stmt::Group(..) | Stmt::Stop(..) => false,
                Stmt::Assign(..) | Stmt::SetGlobal(..) | Stmt::Let(..) => true,
            };
            stmts.iter().any(may) || last.as_ref().is_some_and(|x| may_assign(x))
        }
        Kind::Promise(p) => may_assign(&p.cond),
        Kind::For(_) | Kind::While(..) | Kind::Change(_) | Kind::Ensured(_) => true,
    }
}

/// A small whole number written in the code, given inside an instruction.
fn small_int(n: &Node) -> Option<i32> {
    match &n.kind {
        Kind::Const(Value::Int(v)) => i32::try_from(*v).ok(),
        _ => None,
    }
}

fn is_comparison(op: BinOp) -> bool {
    matches!(op, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
}

/// A call (or a method call) whose result must be true or false when it
/// is the right side of `and` / `or` in tail position.
fn is_call(n: &Node) -> bool {
    matches!(n.kind, Kind::Call(..) | Kind::Method(_) | Kind::SiblingCall(..))
}

impl Gen {
    fn new(slots: usize, changed: &[u32]) -> Gen {
        let next = Reg::try_from(slots).expect("a function with fewer than 4 billion names");
        Gen {
            c: Chunk { regs: slots, ..Chunk::default() },
            next,
            changed: changed.to_vec(),
            temps: next,
            top: false,
            loops: Vec::new(),
            finish: None,
        }
    }

    fn set_self(&mut self, slot: Option<u32>) {
        if let Some(dst) = slot {
            self.emit(Op::SetSelf { dst }, Span::default());
        }
    }

    /// Tries the patterns of the parameters of a definition: the jumps when
    /// one does not match.
    fn tests(&mut self, clause: &ClauseCode) -> Vec<usize> {
        let start = self.here();
        let fails = clause.tests.iter().map(|(i, p)| self.test(*i as Reg, p, Span::default())).collect();
        self.chose(start);
        fails
    }

    /// The instructions from `start` on choose a definition (see `Chunk::choosing`).
    fn chose(&mut self, start: Pc) {
        let end = self.here();
        if end > start {
            self.c.choosing.push((start, end));
        }
    }

    fn emit(&mut self, op: Op, span: Span) -> usize {
        self.emit2(op, span, span)
    }

    fn emit2(&mut self, op: Op, span: Span, extra: Span) -> usize {
        self.c.ops.push(op);
        self.c.spans.push((span, extra));
        self.c.ops.len() - 1
    }

    fn here(&self) -> Pc {
        Pc::try_from(self.c.ops.len()).expect("fewer than 4 billion instructions")
    }

    /// The jumps at `from` go to the next instruction.
    fn land(&mut self, from: Vec<usize>) {
        let to = self.here();
        for at in from {
            *target_mut(&mut self.c.ops[at]).expect("a jump") = to;
        }
    }

    /// A new temporary register.
    fn temp(&mut self) -> Reg {
        let r = self.next;
        self.next += 1;
        self.c.regs = self.c.regs.max(self.next as usize);
        r
    }

    fn index<T>(table: &mut Vec<T>, x: T) -> u32 {
        table.push(x);
        u32::try_from(table.len() - 1).expect("fewer than 4 billion entries")
    }

    fn konst(&mut self, v: Value, dst: Reg, span: Span) {
        if let Value::Int(n) = v {
            if let Ok(n) = i32::try_from(n) {
                self.emit(Op::Int { dst, n }, span);
                return;
            }
        }
        let k = Gen::index(&mut self.c.consts, v);
        self.emit(Op::Const { dst, k }, span);
    }

    fn str(&mut self, s: &Rc<str>) -> u32 {
        Gen::index(&mut self.c.strs, s.clone())
    }

    fn pat(&mut self, p: &Pat) -> u32 {
        Gen::index(&mut self.c.pats, p.clone())
    }

    fn global(&mut self, s: Sym, scope: &crate::compile::Scope) -> u32 {
        let site = super::GlobalSite {
            name: s,
            scope: scope.clone(),
            seen: Default::default(),
            value: Default::default(),
            func: std::cell::Cell::new(std::ptr::null()),
        };
        Gen::index(&mut self.c.globals, site)
    }

    /// Jumps (the instruction returned, to land later) when the value of
    /// `src` does not match `p`, and gives its names their parts otherwise.
    fn test(&mut self, src: Reg, p: &Pat, span: Span) -> usize {
        match p {
            // A constructor whose parts are names or `_`: its fields go to
            // their slots at once.
            Pat::Ctor(id, parts) if parts.iter().all(|p| matches!(p, Pat::Bind(_) | Pat::Any)) => {
                let binds = parts.iter().map(|p| if let Pat::Bind(slot) = p { Some(*slot) } else { None }).collect();
                let site = Gen::index(&mut self.c.ctors, super::CtorSite { id: *id, binds, last: false });
                self.emit(Op::MatchCtor { src, site, fail: 0 }, span)
            }
            // A whole number matches the numbers equal to it: what `==` says.
            Pat::Int(n) if i32::try_from(*n).is_ok() => {
                let jumps = super::jumps(BinOp::Eq, false);
                self.emit(Op::JumpCmpInt { op: BinOp::Eq, jumps, when: false, a: src, n: *n as i32, to: 0 }, span)
            }
            p => {
                let pat = self.pat(p);
                self.emit(Op::Match { src, pat, fail: 0 }, span)
            }
        }
    }

    /// Where `Op::Field` and `Op::MethodFn` find the function named `func`.
    fn callee(&mut self, func: &Node) -> Callee {
        match &func.kind {
            Kind::Global(s, scope, _) => Callee::Global(self.global(*s, scope)),
            Kind::Local(slot) => Callee::Local(*slot),
            Kind::Captured(i) => Callee::Captured(*i),
            Kind::Sibling(i) => Callee::Sibling(*i),
            _ => unreachable!("a name"),
        }
    }

    /// The register that holds the value of `n`: the slot of a local name,
    /// or a new temporary.
    fn operand(&mut self, n: &Node) -> Reg {
        if let Kind::Local(slot) = n.kind {
            return slot;
        }
        let r = self.temp();
        self.expr(n, r);
        r
    }

    /// The register that holds the value of `n`, read before `later` runs:
    /// a name that `later` may change is copied first (`x + f()` reads `x`
    /// where it is; in `x + do x = 5; 1 end`, the left `x` is the old one).
    fn before(&mut self, n: &Node, later: &Node) -> Reg {
        match n.kind {
            Kind::Local(slot) if self.changed.contains(&slot) && may_assign(later) => {
                let r = self.temp();
                self.emit(Op::Move { dst: r, src: slot }, n.span);
                r
            }
            _ => self.operand(n),
        }
    }

    /// The register that holds the value of `n`, of which only a part goes
    /// to `dst` (see `reading`).
    fn whole(&mut self, n: &Node, dst: Reg) -> Reg {
        if dst < self.temps || matches!(n.kind, Kind::Local(_)) {
            return self.operand(n);
        }
        self.expr(n, dst);
        dst
    }

    /// The instruction `op(dst)`, which reads a part of the value in `whole`.
    /// When this register is a temporary one, the part takes its place: a
    /// list left there would count as shared, and `xs = set_at(xs i x)`
    /// would copy it (see `Op::Replace`).
    fn reading(&mut self, whole: Reg, dst: Reg, op: impl Fn(Reg) -> Op, span: Span, extra: Span) {
        if whole < self.temps || whole == dst {
            self.emit2(op(dst), span, extra);
        } else {
            self.emit2(op(whole), span, extra);
            self.emit(Op::Take { dst, src: whole }, span);
        }
    }

    /// Whether `x` is `set_at(xs i x)` or `update_at(xs i f)`, also written
    /// `xs.set_at(i x)`, where `xs` is the name that `is_name` knows; with
    /// `keys`, the functions that change a dict or a set too (a local name
    /// gives it to them, see `last_uses`; one of the program keeps it).
    fn replaces(&self, x: &Node, keys: bool, is_name: impl Fn(&Node) -> bool) -> bool {
        let named = |f: &Node, args: usize| {
            let Kind::Global(s, ..) = &f.kind else { return false };
            match &*s.name() {
                "set_at" | "update_at" => args == 3,
                "put" => keys && args == 3,
                "update" => keys && args == 4,
                "push" | "remove" => keys && args == 2,
                _ => false,
            }
        };
        match &x.kind {
            Kind::Call(f, args) => named(f, args.len()) && is_name(&args[0]),
            Kind::Method(m) => named(&m.func, m.args.len() + 1) && is_name(&m.recv),
            _ => false,
        }
    }

    /// `x`, when it is what `name.x = 3` gives to the name that `is_name`
    /// knows, and nothing computed there gives another value to a name: the
    /// name can then change where it is.
    fn changes<'n>(&self, x: &'n Node, is_name: impl Fn(&Node) -> bool) -> Option<&'n Change> {
        let Kind::Change(c) = &x.kind else { return None };
        let steps = c.path.iter().any(|s| matches!(s, Step::Index(i, _) if may_assign(i)));
        (is_name(&c.from) && !steps && !may_assign(&c.value)).then_some(c)
    }

    /// Puts an `Op::Replace` before the call just written (see `replaces`):
    /// the instruction to land where the name has its new value.
    fn replace(&mut self, name: ReplaceName) -> usize {
        let call = self.c.ops.pop().expect("a call");
        let (span, extra) = self.c.spans.pop().expect("its place");
        // The result may go to a register of its own, before the function.
        let result = match call {
            Op::Call { dst, .. } | Op::CallMethod { dst, .. } | Op::CallGlobal { dst, .. } if dst >= self.temps => dst,
            _ => Reg::MAX,
        };
        let (func, args, argc) = match call {
            Op::Call { f, argc, .. } => (ReplaceFn::Reg(f), f + 1, argc),
            Op::CallMethod { f, site, .. } => (ReplaceFn::Reg(f), f + 1, self.c.methods[site as usize].argc + 1),
            Op::CallGlobal { g, args, argc, .. } => (ReplaceFn::Global(g), args, argc as u32),
            _ => unreachable!("a call of a function of the program"),
        };
        let site = Gen::index(&mut self.c.replaces, ReplaceSite { func, args, argc, unused: result.min(args - 1), name });
        let at = self.emit2(Op::Replace { site, done: 0 }, span, extra);
        self.emit2(call, span, extra);
        at
    }

    /// Code that leaves the value of `n` in `dst`.
    fn expr(&mut self, n: &Node, dst: Reg) {
        let mark = self.next;
        let span = n.span;
        match &n.kind {
            Kind::Const(v) => self.konst(v.clone(), dst, span),
            Kind::Local(slot) => {
                if *slot != dst {
                    self.emit(Op::Move { dst, src: *slot }, span);
                }
            }
            Kind::Captured(i) => {
                self.emit(Op::Captured { dst, i: *i }, span);
            }
            Kind::Sibling(i) => {
                self.emit(Op::Sibling { dst, i: *i }, span);
            }
            Kind::Global(s, scope, _) => {
                let g = self.global(*s, scope);
                self.emit(Op::Global { dst, g }, span);
            }
            Kind::Template(parts) => self.template(parts, dst, span),
            Kind::List(items) => self.list(items, dst, span),
            Kind::NewRecord(shape, values) => self.new_record(shape, values, dst, span),
            Kind::Record(items) => self.record(items, dst, span),
            Kind::Lambda(def, code) => {
                let f = Gen::index(&mut self.c.lambdas, (def.clone(), code.clone()));
                self.emit(Op::Closure { dst, f }, span);
            }
            Kind::Call(callee, args) => self.call(callee, args, Some(dst), false, span),
            Kind::SiblingCall(i, args) => self.sibling_call(*i, args, Some(dst), false, span),
            Kind::Method(m) => self.method(m, Some(dst), false, span),
            Kind::Field(obj, name, name_span, func) => {
                let src = self.whole(obj, dst);
                let func = self.callee(func);
                let arg = self.temp();
                let site = Gen::index(&mut self.c.fields, FieldSite { key: name.clone(), func, arg, seen: Default::default() });
                self.reading(src, dst, |dst| Op::Field { dst, src, site }, span, *name_span);
            }
            Kind::Index(obj, idx) => {
                let o = match obj.kind {
                    Kind::Local(_) => self.before(obj, idx),
                    _ => self.whole(obj, dst),
                };
                let i = self.operand(idx);
                self.reading(o, dst, |dst| Op::Index { dst, obj: o, idx: i }, span, idx.span);
            }
            Kind::Unary(op, x) => {
                let src = self.operand(x);
                self.emit2(Op::Unary { op: *op, dst, src }, span, x.span);
            }
            Kind::Binary(op, l, r, op_span) => {
                let a = self.before(l, r);
                match (op, small_int(r)) {
                    (BinOp::Mul, Some(n)) => self.emit(Op::MulInt { dst, a, n }, *op_span),
                    (BinOp::Mod, Some(n)) if n > 0 => self.emit(Op::ModInt { dst, a, n }, *op_span),
                    (BinOp::IntDiv, Some(n)) if n > 0 => self.emit(Op::DivInt { dst, a, n }, *op_span),
                    (BinOp::Add, Some(n)) => self.emit(Op::AddInt { dst, a, n }, *op_span),
                    (BinOp::Sub, Some(n)) => self.emit(Op::SubInt { dst, a, n }, *op_span),
                    (_, Some(n)) => self.emit(Op::BinaryInt { op: *op, dst, a, n }, *op_span),
                    (BinOp::Add, None) => {
                        let b = self.operand(r);
                        self.emit(Op::Add { dst, a, b }, *op_span)
                    }
                    (BinOp::Sub, None) => {
                        let b = self.operand(r);
                        self.emit(Op::Sub { dst, a, b }, *op_span)
                    }
                    (BinOp::Mul, None) => {
                        let b = self.operand(r);
                        self.emit(Op::Mul { dst, a, b }, *op_span)
                    }
                    (_, None) => {
                        let b = self.operand(r);
                        self.emit(Op::Binary { op: *op, dst, a, b }, *op_span)
                    }
                };
            }
            Kind::Logic(..) => {
                // `a and b`: true or false, the right side only when needed.
                let mut no = Vec::new();
                self.cond(n, false, &mut no);
                self.konst(Value::Bool(true), dst, span);
                let done = self.emit(Op::Jump { to: 0 }, span);
                self.land(no);
                self.konst(Value::Bool(false), dst, span);
                self.land(vec![done]);
            }
            Kind::If(c, a, b) => {
                let mut no = Vec::new();
                self.cond(c, false, &mut no);
                self.expr(a, dst);
                let done = self.emit(Op::Jump { to: 0 }, span);
                self.land(no);
                self.expr(b, dst);
                self.land(vec![done]);
            }
            Kind::Match(subject, arms) => self.match_(subject, arms, Some(dst)),
            Kind::Block(stmts, last) => {
                self.stmts(stmts);
                match last {
                    Some(x) => self.expr(x, dst),
                    None => self.konst(Value::Unit, dst, span),
                }
            }
            Kind::Try(x) => {
                let src = self.operand(x);
                if self.finish.is_some() {
                    // What the function gives with `?` is checked too.
                    let r = self.finish.as_ref().map(|(r, _)| *r).expect("the result");
                    let at = self.emit(Op::TryOr { dst: r, src, to: 0 }, span);
                    self.finish.as_mut().expect("the result").1.push(at);
                    if dst != r {
                        self.emit(Op::Take { dst, src: r }, span);
                    }
                } else {
                    self.emit(Op::Try { dst, src }, span);
                }
            }
            Kind::Range(a, b) => {
                let a = self.before(a, b);
                let b = self.operand(b);
                self.emit(Op::Range { dst, a, b }, span);
            }
            Kind::For(_) | Kind::While(..) => {
                self.loop_(n);
                self.konst(Value::Unit, dst, span);
            }
            Kind::Promise(_) => {
                self.promise(n);
                self.konst(Value::Unit, dst, span);
            }
            Kind::Ensured(_) => unreachable!("the body of a function"),
            // The code after it never runs.
            Kind::Return(x) => self.tail(x),
            Kind::Break | Kind::Continue => self.jump(n),
            Kind::Change(c) => {
                let r = self.temp();
                self.expr(&c.from, r);
                self.change(ReplaceName::Local(r), c, span);
                self.emit(Op::Take { dst, src: r }, span);
            }
        }
        self.next = mark;
    }

    /// Code that runs `n` for what it does: nothing reads its value.
    fn effect(&mut self, n: &Node) {
        let mark = self.next;
        match &n.kind {
            Kind::Const(_) | Kind::Local(_) => {}
            Kind::Block(stmts, last) => {
                self.stmts(stmts);
                if let Some(x) = last {
                    self.effect(x);
                }
            }
            Kind::If(c, a, b) => {
                let mut no = Vec::new();
                self.cond(c, false, &mut no);
                self.effect(a);
                if matches!(b.kind, Kind::Const(_) | Kind::Local(_)) {
                    self.land(no);
                } else {
                    let done = self.emit(Op::Jump { to: 0 }, n.span);
                    self.land(no);
                    self.effect(b);
                    self.land(vec![done]);
                }
            }
            Kind::For(_) | Kind::While(..) => self.loop_(n),
            Kind::Promise(_) => self.promise(n),
            _ => {
                self.operand(n);
            }
        }
        self.next = mark;
    }

    /// A `for` or a `while`: nothing is written for its value, `()`.
    fn loop_(&mut self, n: &Node) {
        let span = n.span;
        match &n.kind {
            Kind::For(f) => {
                debug_assert_eq!(f.index, f.list + 1, "the position of a loop follows its list");
                match &f.items.kind {
                    Kind::Range(a, b) if f.pats.len() == 1 => {
                        let mark = self.next;
                        let a = self.before(a, b);
                        let b = self.operand(b);
                        self.emit(Op::ForRange { list: f.list, a, b }, f.items.span);
                        self.next = mark;
                    }
                    _ => {
                        self.expr(&f.items, f.list);
                        let names = u8::try_from(f.pats.len()).unwrap_or(u8::MAX);
                        self.emit2(Op::ForPrep { list: f.list, names }, f.items.span, f.head);
                        self.konst(Value::Int(0), f.index, span);
                    }
                }
                // One plain name receives each element; a pattern, or the
                // two names of a dict, take it apart.
                let (elem, pat) = match f.pats.as_slice() {
                    [Pat::Bind(slot)] => (*slot, None),
                    [Pat::Any] => (self.temp(), None),
                    [p] => (self.temp(), Some(self.pat(p))),
                    ps => (self.temp(), Some(self.pat(&Pat::List(ps.to_vec(), None)))),
                };
                let done = self.emit2(Op::ForNext { list: f.list, dst: elem, to: 0 }, span, f.items.span);
                let start = self.here();
                if let Some(pat) = pat {
                    self.emit(Op::Let { src: elem, pat }, f.head);
                }
                let mut out = self.body(&f.body);
                self.emit2(Op::ForTurn { list: f.list, dst: elem, to: start }, span, f.items.span);
                if f.after.is_empty() {
                    out.push(done);
                } else {
                    self.land(vec![done]);
                    f.after.iter().for_each(|p| self.promise(p));
                }
                self.land(out);
                // The loop does not keep the list: the name it comes from,
                // alone to have it again, can change it where it is.
                if !matches!(f.items.kind, Kind::Range(..) | Kind::Const(_)) {
                    self.konst(Value::Unit, f.list, span);
                }
            }
            Kind::While(c, body, after) => {
                let start = self.here();
                let mut done = Vec::new();
                self.cond(c, false, &mut done);
                let inside = self.here();
                let breaks = self.body(body);
                match &c.kind {
                    // `while x != 1`: looked at again without going back.
                    Kind::Binary(op, l, r, op_span) if is_comparison(*op) && matches!(l.kind, Kind::Local(_)) && is_simple(r) => {
                        let (a, jumps) = (self.operand(l), super::jumps(*op, true));
                        let again = match small_int(r) {
                            Some(n) => Op::LoopCmpInt { op: *op, jumps, a, n, to: inside },
                            None => Op::LoopCmp { op: *op, jumps, a, b: self.operand(r), to: inside },
                        };
                        self.emit2(again, span, *op_span);
                    }
                    _ => {
                        self.emit(Op::Loop { to: start }, span);
                    }
                }
                self.land(done);
                after.iter().for_each(|p| self.promise(p));
                self.land(breaks);
            }
            _ => unreachable!("a loop"),
        }
    }

    /// `requires n > 0`: nothing when the condition is true, or E029.
    fn promise(&mut self, n: &Node) {
        let Kind::Promise(p) = &n.kind else { unreachable!("a promise") };
        let mark = self.next;
        let mut kept = Vec::new();
        self.cond(&p.cond, true, &mut kept);
        let i = Gen::index(&mut self.c.promises, p.clone());
        self.emit(Op::Broken { p: i }, n.span);
        self.land(kept);
        self.next = mark;
    }

    /// The body of a function with an `ensures`: its result goes to a slot,
    /// wherever the function ends, and is checked there.
    fn ensured(&mut self, e: &Ensured, span: Span) {
        for &(slot, from) in &e.kept {
            self.emit(Op::Move { dst: slot, src: from }, span);
        }
        self.finish = Some((e.result, Vec::new()));
        self.expr(&e.body, e.result);
        let (_, jumps) = self.finish.take().expect("the result");
        self.land(jumps);
        self.stmts(&e.checks);
        self.emit(Op::Return { src: e.result, free: 0 }, span);
    }

    /// The body of a loop, whose jump to its start follows: the jumps of its
    /// `break`s, to land after the loop.
    fn body(&mut self, body: &Node) -> Vec<usize> {
        self.loops.push(Jumps::default());
        self.effect(body);
        let jumps = self.loops.pop().expect("the loop");
        self.land(jumps.continues);
        jumps.breaks
    }

    /// `break` or `continue`: the code after it never runs.
    fn jump(&mut self, n: &Node) {
        let at = self.emit(Op::Jump { to: 0 }, n.span);
        let jumps = self.loops.last_mut().expect("a loop around it");
        match n.kind {
            Kind::Break => jumps.breaks.push(at),
            _ => jumps.continues.push(at),
        }
    }

    /// `name.x = 3`: the name (with a value already) gets its value with
    /// another one for this part (see `Op::Change`).
    fn change(&mut self, name: ReplaceName, c: &Change, span: Span) {
        let mut path = Vec::with_capacity(c.path.len());
        for (k, step) in c.path.iter().enumerate() {
            path.push(match step {
                Step::Field(key, at) => ChangeStep::Field(key.clone(), *at),
                Step::Index(i, at) => {
                    // An index is read where it is, unless the name changed is
                    // one, or what is computed after it changes it.
                    let later = || {
                        let rest = c.path[k + 1..].iter().filter_map(|s| if let Step::Index(i, _) = s { Some(i) } else { None });
                        rest.chain([&c.value]).any(may_assign)
                    };
                    let copy = match (&i.kind, name) {
                        (Kind::Local(slot), ReplaceName::Local(n)) if *slot == n => true,
                        (Kind::Local(slot), _) => self.changed.contains(slot) && later(),
                        _ => false,
                    };
                    let r = if copy {
                        let r = self.temp();
                        self.expr(i, r);
                        r
                    } else {
                        self.operand(i)
                    };
                    ChangeStep::Index(r, i.span, *at)
                }
            });
        }
        // (The name is empty while a part of it changes: `node.parent = node`
        // reads it before.)
        let value = match (&c.value.kind, name) {
            (Kind::Local(slot), ReplaceName::Local(n)) if *slot == n => {
                let r = self.temp();
                self.expr(&c.value, r);
                r
            }
            _ => self.operand(&c.value),
        };
        let free = value >= self.temps;
        if let (ReplaceName::Local(list), [ChangeStep::Index(idx, ..)]) = (name, &path[..]) {
            let (idx, src) = (*idx, value);
            match c.op {
                None => self.emit(Op::SetItem { free, list, idx, src }, span),
                Some((op, _)) => self.emit(Op::ItemOp { op, list, idx, src }, span),
            };
        }
        let site = ChangeSite { name, from: c.from.span, path: path.into(), op: c.op, value, free, unused: self.next };
        let site = Gen::index(&mut self.c.changes, site);
        self.emit(Op::Change { site }, span);
    }

    /// Code that makes `n` the result of the function: a call there is a
    /// tail call.
    fn tail(&mut self, n: &Node) {
        // `return x` in a function with an `ensures`.
        if let Some(r) = self.finish.as_ref().map(|(r, _)| *r) {
            self.expr(n, r);
            let at = self.emit(Op::Jump { to: 0 }, n.span);
            return self.finish.as_mut().expect("the result").1.push(at);
        }
        let mark = self.next;
        match &n.kind {
            Kind::If(c, a, b) => {
                let mut no = Vec::new();
                self.cond(c, false, &mut no);
                self.tail(a);
                self.land(no);
                self.tail(b);
            }
            Kind::Return(x) => self.tail(x),
            Kind::Break | Kind::Continue => self.jump(n),
            _ if self.top => {
                let r = self.operand(n);
                self.emit(Op::Return { src: r, free: 0 }, n.span);
            }
            Kind::Ensured(e) => self.ensured(e, n.span),
            Kind::Match(subject, arms) => self.match_(subject, arms, None),
            Kind::Block(stmts, last) => {
                self.stmts(stmts);
                match last {
                    Some(x) => self.tail(x),
                    None => {
                        let r = self.temp();
                        self.konst(Value::Unit, r, n.span);
                        self.emit(Op::Return { src: r, free: 0 }, n.span);
                    }
                }
            }
            Kind::Call(callee, args) => self.call(callee, args, None, false, n.span),
            Kind::SiblingCall(i, args) => self.sibling_call(*i, args, None, false, n.span),
            Kind::Method(m) => self.method(m, None, false, n.span),
            Kind::Logic(op, l, r) if is_call(r) => {
                // `a and f(x)`: when `a` decides, it is the result; otherwise
                // `f(x)` is a tail call whose result must be true or false.
                let mut decided = Vec::new();
                let or = *op == BinOp::Or;
                self.cond(l, or, &mut decided);
                match &r.kind {
                    Kind::Call(callee, args) => self.call(callee, args, None, true, r.span),
                    Kind::SiblingCall(i, args) => self.sibling_call(*i, args, None, true, r.span),
                    Kind::Method(m) => self.method(m, None, true, r.span),
                    _ => unreachable!(),
                }
                self.land(decided);
                let res = self.temp();
                self.konst(Value::Bool(or), res, n.span);
                self.emit(Op::Return { src: res, free: 0 }, n.span);
            }
            _ => {
                let r = self.operand(n);
                self.emit(Op::Return { src: r, free: 0 }, n.span);
            }
        }
        self.next = mark;
    }

    /// Jumps (the instructions added to `out`, to land later) when the
    /// condition `c` is `when`; E005 when it is not true or false.
    fn cond(&mut self, c: &Node, when: bool, out: &mut Vec<usize>) {
        let mark = self.next;
        match &c.kind {
            Kind::Logic(op, l, r) => {
                let and = *op == BinOp::And;
                if and != when {
                    // `a and b` is false when either is, `a or b` true when either is.
                    self.cond(l, when, out);
                    self.cond(r, when, out);
                } else {
                    // `a and b` is true when both are, `a or b` false when both are.
                    let mut skip = Vec::new();
                    self.cond(l, !when, &mut skip);
                    self.cond(r, when, out);
                    self.land(skip);
                }
            }
            // `not x`: an error names `x`, as when it is evaluated.
            Kind::Unary(UnOp::Not, x) => self.cond(x, !when, out),
            Kind::Binary(op, l, r, op_span) if is_comparison(*op) => {
                let a = self.before(l, r);
                let jumps = super::jumps(*op, when);
                let at = match small_int(r) {
                    Some(n) => self.emit(Op::JumpCmpInt { op: *op, jumps, when, a, n, to: 0 }, *op_span),
                    None => {
                        let b = self.operand(r);
                        self.emit(Op::JumpCmp { op: *op, jumps, when, a, b, to: 0 }, *op_span)
                    }
                };
                out.push(at);
            }
            _ => {
                let cond = self.operand(c);
                out.push(self.emit(Op::JumpIf { cond, when, to: 0 }, c.span));
            }
        }
        self.next = mark;
    }

    fn stmts(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            let mark = self.next;
            match s {
                Stmt::Set(slot, x) => self.expr(x, *slot),
                Stmt::Expr(x) if matches!(x.kind, Kind::Promise(_)) => self.promise(x),
                // These write their register last, after they read the
                // name: the others may write it before, so they get one of
                // their own.
                Stmt::Assign(slot, x) if self.replaces(x, false, |n| matches!(n.kind, Kind::Local(s) if s == *slot)) => {
                    // (A call writes its result last too.)
                    self.expr(x, *slot);
                    let done = self.replace(ReplaceName::Local(*slot));
                    self.land(vec![done]);
                }
                Stmt::Assign(slot, x) if self.changes(x, |n| matches!(n.kind, Kind::Local(s) if s == *slot)).is_some() => {
                    let c = self.changes(x, |_| true).expect("a change");
                    self.change(ReplaceName::Local(*slot), c, x.span);
                }
                Stmt::Assign(slot, x) if writes_last(x) => self.expr(x, *slot),
                Stmt::Assign(slot, x) => {
                    let r = self.operand(x);
                    if r != *slot {
                        self.emit(Op::Move { dst: *slot, src: r }, x.span);
                    }
                }
                Stmt::SetGlobal(name, x) if self.changes(x, |n| matches!(&n.kind, Kind::Global(s, ..) if s == name)).is_some() => {
                    let c = self.changes(x, |_| true).expect("a change");
                    self.change(ReplaceName::Global(*name), c, x.span);
                }
                Stmt::SetGlobal(name, x) => {
                    let src = self.operand(x);
                    let done = self.replaces(x, true, |n| matches!(&n.kind, Kind::Global(s, ..) if s == name));
                    let done = done.then(|| self.replace(ReplaceName::Global(*name)));
                    let g = self.global(*name, &crate::compile::Scope::default());
                    self.emit(Op::SetGlobal { g, src, free: src >= self.temps }, x.span);
                    self.land(done.into_iter().collect());
                }
                Stmt::Let(p, x, span) => {
                    // The value is taken apart from a register of its own when
                    // the pattern may change the name that holds it (`[x ..xs] = xs`).
                    let src = match x.kind {
                        Kind::Local(slot) if self.changed.contains(&slot) => {
                            let r = self.temp();
                            self.emit(Op::Move { dst: r, src: slot }, x.span);
                            r
                        }
                        _ => self.operand(x),
                    };
                    let pat = self.pat(p);
                    self.emit(Op::Let { src, pat }, *span);
                }
                Stmt::Expr(x) => self.effect(x),
                Stmt::Fn(slot, def, code) => {
                    let f = Gen::index(&mut self.c.lambdas, (def.clone(), code.clone()));
                    self.emit(Op::Closure { dst: *slot, f }, def.span);
                }
                Stmt::Group(slots, group) => {
                    let g = Gen::index(&mut self.c.groups, GroupSite { slots: slots.clone(), group: group.clone() });
                    self.emit(Op::Group { g }, Span::default());
                }
                Stmt::Stop(info, at) => {
                    let info = Gen::index(&mut self.c.stops, info.clone());
                    self.emit(Op::Stop { info }, *at);
                }
            }
            self.next = mark;
        }
    }

    /// `callee(args)`: the result to `dst`, or a tail call (`None`).
    fn call(&mut self, callee: &Node, args: &[Node], dst: Option<Reg>, test: bool, span: Span) {
        let f = self.temp();
        // A name that surely has a value is read at the call; any other
        // function first, so that an unknown name is reported before the
        // arguments run.
        let global = match &callee.kind {
            Kind::Global(s, scope, true) => Some(self.global(*s, scope)),
            _ => {
                self.expr(callee, f);
                None
            }
        };
        for a in args {
            let r = self.temp();
            self.expr(a, r);
        }
        let argc = u32::try_from(args.len()).expect("fewer than 4 billion arguments");
        match (dst, global) {
            (Some(dst), None) => self.emit(Op::Call { dst, f, argc }, span),
            (None, None) => self.emit(Op::TailCall { f, argc, test, free: 0 }, span),
            (Some(dst), Some(g)) => match u8::try_from(argc) {
                Ok(argc) => self.emit(Op::CallGlobal { argc, dst, g, args: f + 1 }, span),
                Err(_) => {
                    self.emit(Op::Global { dst: f, g }, span);
                    self.emit(Op::Call { dst, f, argc }, span)
                }
            },
            (None, Some(g)) => {
                let site = Gen::index(&mut self.c.calls, super::CallSite { g, args: f + 1, argc });
                self.emit(Op::TailCallGlobal { site, test, free: 0 }, span)
            }
        };
    }

    /// A call of the function number `i` of the group of the running function.
    fn sibling_call(&mut self, i: u32, args: &[Node], dst: Option<Reg>, test: bool, span: Span) {
        let first = self.next;
        for a in args {
            let r = self.temp();
            self.expr(a, r);
        }
        let argc = u32::try_from(args.len()).expect("fewer than 4 billion arguments");
        let site = Gen::index(&mut self.c.siblings, SiblingSite { i, args: first, argc });
        match dst {
            Some(dst) => self.emit(Op::CallSibling { dst, site }, span),
            None => self.emit(Op::TailCallSibling { site, test, free: 0 }, span),
        };
    }

    /// `recv.name(args)`: registers `f` (the function), `f + 1` (the
    /// receiver), then the arguments.
    fn method(&mut self, m: &Method, dst: Option<Reg>, test: bool, span: Span) {
        let f = self.temp();
        let recv = self.temp();
        self.expr(&m.recv, recv);
        let func = self.callee(&m.func);
        let argc = u32::try_from(m.args.len()).expect("fewer than 4 billion arguments");
        let site = Gen::index(&mut self.c.methods, MethodSite { name: m.name, key: m.key.clone(), func, argc });
        self.emit2(Op::MethodFn { site, f }, span, m.name_span);
        for a in &m.args {
            let r = self.temp();
            self.expr(a, r);
        }
        match dst {
            Some(dst) => self.emit(Op::CallMethod { dst, site, f }, span),
            None => self.emit(Op::TailCallMethod { site, f, test }, span),
        };
    }

    /// `match subject ... end`: the result to `dst`, or in tail position (`None`).
    fn match_(&mut self, subject: &Node, arms: &[Arm], dst: Option<Reg>) {
        let src = self.operand(subject);
        let mut done = Vec::new();
        for arm in arms {
            let mut fails = Vec::new();
            match &arm.pat {
                Pat::Any => {}
                Pat::Bind(slot) => {
                    self.emit(Op::Move { dst: *slot, src }, subject.span);
                }
                p => fails.push(self.test(src, p, subject.span)),
            }
            if let Some(g) = &arm.guard {
                self.cond(g, false, &mut fails);
            }
            match dst {
                Some(dst) => {
                    self.expr(&arm.body, dst);
                    done.push(self.emit(Op::Jump { to: 0 }, arm.body.span));
                }
                None => self.tail(&arm.body),
            }
            self.land(fails);
        }
        self.emit(Op::NoCase { src }, subject.span);
        self.land(done);
    }

    /// `"... {x} ..."`: each piece added in turn, so that a text that grows
    /// too large stops before the next piece is evaluated.
    fn template(&mut self, parts: &[Part], dst: Reg, span: Span) {
        if parts.is_empty() {
            self.konst(Value::text(""), dst, span);
            return;
        }
        // Room for the whole text, most of the time.
        let room: usize = parts.iter().map(|p| if let Part::Lit(l) = p { l.len() } else { 8 }).sum();
        let room = u32::try_from(room.max(1)).unwrap_or(u32::MAX);
        let head = parts.len() > 1;
        for (i, p) in parts.iter().enumerate() {
            let cap = if i == 0 { room } else { 0 };
            match p {
                Part::Lit(l) => {
                    let k = self.str(l);
                    self.emit(Op::TextLit { dst, k, cap }, span);
                }
                Part::Expr(x) => {
                    let mark = self.next;
                    let src = self.operand(x);
                    self.emit(Op::TextVal { dst, src, cap, head: head && i == 0 }, span);
                    self.next = mark;
                }
            }
        }
    }

    /// `[a ..xs b]`
    fn list(&mut self, items: &[Item], dst: Reg, span: Span) {
        if items.iter().all(|it| matches!(it, Item::One(_))) {
            // Values written in the code: one list, made once.
            if items.iter().all(|it| matches!(it, Item::One(Node { kind: Kind::Const(_), .. }))) {
                let values = items
                    .iter()
                    .map(|it| match it {
                        Item::One(Node { kind: Kind::Const(v), .. }) => v.clone(),
                        _ => unreachable!(),
                    })
                    .collect();
                self.konst(Value::list(values), dst, span);
                return;
            }
            let first = self.next;
            for it in items {
                if let Item::One(x) = it {
                    let r = self.temp();
                    self.expr(x, r);
                }
            }
            let n = u32::try_from(items.len()).expect("fewer than 4 billion elements");
            self.emit(Op::List { dst, first, n }, span);
            return;
        }
        let (rest, head) = match items {
            // `[..xs x]`: added after `xs`, in the room it has when it can.
            [Item::Spread(first), rest @ ..] if !rest.is_empty() => {
                let src = self.operand(first);
                self.emit(Op::ListFrom { dst, src }, first.span);
                (rest, true)
            }
            _ => {
                let cap = u32::try_from(items.len()).expect("fewer than 4 billion elements");
                self.emit(Op::ListNew { dst, cap }, span);
                (items, false)
            }
        };
        for it in rest {
            let mark = self.next;
            match it {
                Item::One(x) => {
                    let src = self.operand(x);
                    self.emit(Op::ListPush { dst, src }, span);
                }
                Item::Spread(x) => {
                    let src = self.operand(x);
                    self.emit2(Op::ListSpread { dst, src }, span, x.span);
                }
            }
            self.next = mark;
        }
        if head {
            self.emit(Op::ListCheck { dst }, span);
        }
    }

    /// `{a: x b: y}`: different names and no `..`.
    fn new_record(&mut self, shape: &Rc<Shape>, values: &[Node], dst: Reg, span: Span) {
        if values.iter().all(|x| matches!(x.kind, Kind::Const(_))) {
            let vals = values
                .iter()
                .map(|x| match &x.kind {
                    Kind::Const(v) => v.clone(),
                    _ => unreachable!(),
                })
                .collect();
            self.konst(Value::Record(Rc::new(Record::with_shape(shape.clone(), vals))), dst, span);
            return;
        }
        let first = self.next;
        for x in values {
            let r = self.temp();
            self.expr(x, r);
        }
        let shape = Gen::index(&mut self.c.shapes, shape.clone());
        self.emit(Op::Record { dst, shape, first }, span);
    }

    /// `{..r a: x}`, or names given twice.
    fn record(&mut self, items: &[Field], dst: Reg, span: Span) {
        // `{..r a: x b: y}`: a copy of `r`, then the fields, set at once.
        if let [Field::Spread(from), rest @ ..] = items {
            if !rest.is_empty() && rest.iter().all(|it| matches!(it, Field::Field(..))) {
                let src = self.operand(from);
                self.emit(Op::RecordSpread { dst, src, first: true }, from.span);
                let first = self.next;
                let mut keys = Vec::with_capacity(rest.len());
                for it in rest {
                    if let Field::Field(k, x) = it {
                        let r = self.temp();
                        self.expr(x, r);
                        keys.push(k.clone());
                    }
                }
                let site = Gen::index(
                    &mut self.c.updates,
                    super::UpdateSite { keys: keys.into(), first, from: src, last: false, seen: Default::default() },
                );
                self.emit(Op::RecordSets { dst, site }, span);
                return;
            }
        }
        self.emit(Op::RecordNew { dst }, span);
        for (i, it) in items.iter().enumerate() {
            let mark = self.next;
            match it {
                Field::Field(k, x) => {
                    let src = self.operand(x);
                    let key = self.str(k);
                    self.emit(Op::RecordSet { dst, key, src }, span);
                }
                Field::Spread(x) => {
                    let src = self.operand(x);
                    self.emit(Op::RecordSpread { dst, src, first: i == 0 }, x.span);
                }
            }
            self.next = mark;
        }
    }
}
