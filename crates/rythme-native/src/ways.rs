//! What the `if`s before some code say of the numbers there: under
//! `if i < n`, `i` is less than `n`.

use rythme::interp::MAX_LIST;
use rythme_ir::hir::Const;
use rythme_ir::mir::{Block, Body, End, Op, Test, Val};
use rythme_ir::syntax::{BinOp, Num};

use crate::kinds::Bounds;

/// What is true in a block.
#[derive(Clone, Copy, Debug)]
pub enum Said {
    /// A comparison of two values.
    Compared(BinOp, Val, Val),
    Within(Val, i64, i64),
    Not(Val, i64),
    /// A `for` goes through `first..last`: `last` is not far after `first`.
    Followed(Val, Val),
}

/// For each block, the block that every way to it goes through last, and what
/// the way from there says.
#[derive(Clone, Debug)]
pub struct Ways {
    before: Vec<Option<Block>>,
    said: Vec<Option<Said>>,
}

/// How far to look: the closest ones say the most.
const MOST: usize = 24;

impl Ways {
    pub fn of(body: &Body) -> Ways {
        let order = body.order();
        let n = body.blocks.len();
        let mut place = vec![usize::MAX; n];
        order.iter().enumerate().for_each(|(i, b)| place[b.0 as usize] = i);
        // The ways that come in each block: the block, and which way out of it.
        let mut from: Vec<Vec<(Block, usize)>> = vec![Vec::new(); n];
        for b in &order {
            for (i, g) in body.block(*b).end.gotos().into_iter().enumerate() {
                from[g.to.0 as usize].push((*b, i));
            }
        }
        // (A block where a call starts has no block before it for sure.)
        let starts = |b: Block| body.starts.contains(&b);
        let mut before: Vec<Option<Block>> = vec![None; n];
        let mut known = vec![false; n];
        body.starts.iter().for_each(|b| known[b.0 as usize] = true);
        let mut changed = true;
        while std::mem::take(&mut changed) {
            for b in order.iter().filter(|b| !starts(**b)) {
                let mut all = from[b.0 as usize].iter().map(|f| f.0).filter(|f| known[f.0 as usize]);
                let Some(first) = all.next() else { continue };
                let new = all.try_fold(first, |a, b| common(&before, &place, a, b));
                let slot = b.0 as usize;
                if !known[slot] || before[slot] != new {
                    (known[slot], before[slot], changed) = (true, new, true);
                }
            }
        }
        let said = (0..n).map(|b| match from[b][..] {
            [(up, way)] if !starts(Block(b as u32)) => said(body, up, way),
            _ => None,
        });
        Ways { said: said.collect(), before }
    }

    /// What is true in this block.
    pub fn there(&self, b: Block) -> impl Iterator<Item = Said> + '_ {
        let all = std::iter::successors(Some(b), |b| self.before[b.0 as usize]);
        all.take(MOST).filter_map(|b| self.said[b.0 as usize])
    }

    /// Does every way to `b` go through `a`?
    fn first(&self, a: Block, b: Block) -> bool {
        std::iter::successors(Some(b), |b| self.before[b.0 as usize]).any(|b| b == a)
    }
}

/// The loops of a body: the block where each turn starts, the blocks of a turn.
pub struct Loops(Vec<(Block, Vec<bool>)>);

impl Loops {
    pub fn of(body: &Body, ways: &Ways) -> Loops {
        let mut from: Vec<Vec<Block>> = vec![Vec::new(); body.blocks.len()];
        for b in body.order() {
            body.block(b).end.gotos().iter().for_each(|g| from[g.to.0 as usize].push(b));
        }
        let mut all = Vec::new();
        for (h, before) in from.iter().enumerate() {
            let h = Block(h as u32);
            let mut todo: Vec<Block> = before.iter().copied().filter(|b| ways.first(h, *b)).collect();
            if todo.is_empty() {
                continue;
            }
            let mut inside = vec![false; from.len()];
            inside[h.0 as usize] = true;
            while let Some(b) = todo.pop() {
                if !std::mem::replace(&mut inside[b.0 as usize], true) {
                    todo.extend(&from[b.0 as usize]);
                }
            }
            all.push((h, inside));
        }
        // (The outer ones first.)
        all.sort_by_key(|(_, inside)| std::cmp::Reverse(inside.iter().filter(|b| **b).count()));
        Loops(all)
    }

    pub fn none() -> Loops {
        Loops(Vec::new())
    }

    pub fn any(&self) -> bool {
        !self.0.is_empty()
    }

    /// The largest loop around the block `at`, but not around `made`.
    pub fn around(&self, at: Block, made: Block) -> Option<Block> {
        let has = |inside: &[bool], b: Block| inside[b.0 as usize];
        self.0.iter().find(|(_, inside)| has(inside, at) && !has(inside, made)).map(|l| l.0)
    }

    /// Does a jump from `b` to `to` enter a loop?
    pub fn entered(&self, b: Block, to: Block) -> bool {
        self.0.iter().any(|(h, inside)| *h == to && !inside[b.0 as usize])
    }
}

/// The last block that every way to `a` and every way to `b` go through.
fn common(before: &[Option<Block>], place: &[usize], mut a: Block, mut b: Block) -> Option<Block> {
    while a != b {
        if place[a.0 as usize] < place[b.0 as usize] {
            (a, b) = (b, a);
        }
        a = before[a.0 as usize]?;
    }
    Some(a)
}

/// What the way `way` out of a block says: 0 when the question of the `if` is
/// true.
fn said(body: &Body, b: Block, way: usize) -> Option<Said> {
    let made = |v: Val| body.blocks.iter().flat_map(|b| &b.insts).find(|i| i.out == v);
    if let End::Next { list, .. } = &body.block(b).end {
        let mut from = made(*list)?;
        if let Op::Items(all, _) = from.op {
            from = made(all)?;
        }
        return if let Op::Range(a, b) = from.op { Some(Said::Followed(a, b)) } else { None };
    }
    let End::If(v, yes, no, _) = &body.block(b).end else { return None };
    if yes.to == no.to {
        return None;
    }
    let yes = way == 0;
    Some(match &made(*v)?.op {
        Op::Binary(op, x, y) => {
            let op = match (op, yes) {
                (BinOp::Lt, true) | (BinOp::Ge, false) => BinOp::Lt,
                (BinOp::Le, true) | (BinOp::Gt, false) => BinOp::Le,
                (BinOp::Gt, true) | (BinOp::Le, false) => BinOp::Gt,
                (BinOp::Ge, true) | (BinOp::Lt, false) => BinOp::Ge,
                (BinOp::Eq, true) | (BinOp::Ne, false) => BinOp::Eq,
                (BinOp::Ne, true) | (BinOp::Eq, false) => BinOp::Ne,
                _ => return None,
            };
            Said::Compared(op, *x, *y)
        }
        Op::Test(x, Test::Same(Const::Int(n))) => match yes {
            true => Said::Within(*x, *n, *n),
            false => Said::Not(*x, *n),
        },
        Op::Test(x, Test::Between(Num::Int(a), Num::Int(b))) if yes && a <= b => Said::Within(*x, *a, *b),
        _ => return None,
    })
}

/// The bounds of `x`, which are `s` elsewhere, where this is true; `other`: the
/// bounds of the other values, when they are small numbers. `None`: this code
/// never runs.
pub fn narrowed(said: Said, x: Val, s: Bounds, other: impl Fn(Val) -> Option<Bounds>) -> Option<Bounds> {
    let without = |s: Bounds, n: i64| {
        let lo = if s.lo == n { n.checked_add(1)? } else { s.lo };
        let hi = if s.hi == n { n.checked_sub(1)? } else { s.hi };
        s.both(Bounds::new(lo, hi))
    };
    let (op, y) = match said {
        Said::Within(v, lo, hi) if v == x => return s.both(Bounds::new(lo, hi)),
        Said::Not(v, n) if v == x => return without(s, n),
        // (`rythme_range` refuses more.)
        Said::Followed(first, last) if last == x && first != x => {
            let most = other(first).and_then(|a| a.hi.checked_add(MAX_LIST as i64));
            return most.map_or(Some(s), |most| s.both(Bounds::new(i64::MIN, most)));
        }
        Said::Compared(op, a, b) if a == x && b != x => (op, other(b)),
        Said::Compared(op, a, b) if b == x && a != x => {
            let op = match op {
                BinOp::Lt => BinOp::Gt,
                BinOp::Le => BinOp::Ge,
                BinOp::Gt => BinOp::Lt,
                BinOp::Ge => BinOp::Le,
                op => op,
            };
            (op, other(a))
        }
        _ => return Some(s),
    };
    let Some(y) = y else { return Some(s) };
    let (min, max) = (i64::MIN, i64::MAX);
    match op {
        BinOp::Lt => s.both(Bounds::new(min, y.hi.checked_sub(1)?)),
        BinOp::Le => s.both(Bounds::new(min, y.hi)),
        BinOp::Gt => s.both(Bounds::new(y.lo.checked_add(1)?, max)),
        BinOp::Ge => s.both(Bounds::new(y.lo, max)),
        BinOp::Eq => s.both(y),
        BinOp::Ne if y.lo == y.hi => without(s, y.lo),
        _ => Some(s),
    }
}
