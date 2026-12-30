//! Small functions that only calculate, written where they are called.
//!
//! Nothing but its result shows that such a call ran: no name changes, nothing
//! is printed, nothing is counted. So the code written in place only knows the
//! common case. In any other one (a number that needs more than 64 bits, a
//! division by 0, a promise broken), it stops, and the usual call does
//! everything again from the start: it finds the long number, or the error
//! with its list of calls.

use std::collections::HashMap;

use rythme_ir::hir::Const;
use rythme_ir::mir::{Block, Body, Callee, End, Goto, Op, Test, Val};
use rythme_ir::syntax::{BinOp, UnOp};

use crate::facts::{self, Id};
use crate::kinds::{self, Kind};
use crate::Program;

/// The most values of all the functions written at one place.
const MOST: usize = 60;
/// The most calls one inside another.
const DEEP: usize = 4;

/// How a call is written in place, for arguments of some kinds.
pub struct Plan {
    pub id: Id,
    pub start: Block,
    /// The blocks that run, each one before those where it goes.
    pub order: Vec<Block>,
    pub kinds: HashMap<Val, Kind>,
    pub gives: Kind,
    /// The calls written in place inside of it, by what they give; the one
    /// that ends a block is with this block.
    pub calls: HashMap<Val, Plan>,
    pub last: HashMap<Block, Plan>,
}

/// A number or a Bool in one word.
pub fn plain(k: Kind) -> bool {
    matches!(k, Kind::Small(_) | Kind::Float | Kind::Bool)
}

/// How to write this call in place, when it is possible.
pub fn plan(p: &Program, id: Id, args: &[Kind]) -> Option<Plan> {
    planned(p, id, args, &[], &mut MOST.clone(), DEEP)
}

/// The same for a function given as a value: `args` and what it holds.
pub fn plan_of_value(p: &Program, id: Id, args: &[Kind], held: &[Kind]) -> Option<Plan> {
    let body = id.body(p);
    let good = body.starts.len() == 1 && body.block(body.starts[0]).params.len() == args.len() && held.iter().all(|k| plain(*k));
    good.then(|| planned(p, id, args, held, &mut MOST.clone(), DEEP))?
}

fn planned(p: &Program, id: Id, args: &[Kind], captures: &[Kind], left: &mut usize, deep: usize) -> Option<Plan> {
    let body = id.body(p);
    let known = body.captures.len() == captures.len() && args.iter().all(|k| plain(*k));
    if deep == 0 || body.starts.is_empty() || !known || body.vals.len() > *left {
        return None;
    }
    *left -= body.vals.len();
    let start = facts::start(body, args.len());
    let params = &body.block(start).params;
    let kinds = params.iter().copied().zip(args.iter().copied()).collect();
    let order = order(body, start)?;
    let mut plan = Plan { id, start, order, kinds, gives: Kind::Never, calls: HashMap::new(), last: HashMap::new() };
    let mut reached = vec![start];
    for at in plan.order.clone() {
        if reached.contains(&at) {
            plan.block(p, body, at, captures, left, deep)?;
            reached.extend(body.block(at).end.gotos().iter().map(|g| g.to));
        }
    }
    // (Without a way out, each call would run twice.)
    plain(plan.gives).then_some(plan)
}

/// The blocks from `start`, each one before those where it goes; none when
/// there is a loop.
fn order(body: &Body, start: Block) -> Option<Vec<Block>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Seen {
        No,
        Inside,
        Done,
    }
    fn visit(body: &Body, at: Block, seen: &mut [Seen], out: &mut Vec<Block>) -> Option<()> {
        match seen[at.0 as usize] {
            Seen::Inside => return None,
            Seen::Done => return Some(()),
            Seen::No => {}
        }
        seen[at.0 as usize] = Seen::Inside;
        for g in body.block(at).end.gotos() {
            visit(body, g.to, seen, out)?;
        }
        seen[at.0 as usize] = Seen::Done;
        out.push(at);
        Some(())
    }
    let mut out = Vec::new();
    visit(body, start, &mut vec![Seen::No; body.blocks.len()], &mut out)?;
    out.reverse();
    Some(out)
}

/// The kind of both, when one word holds both in the same way.
fn same(a: Kind, b: Kind) -> Option<Kind> {
    let k = a.join(b);
    (a == Kind::Never || plain(k)).then_some(k)
}

impl Plan {
    fn kind(&self, v: Val) -> Option<Kind> {
        self.kinds.get(&v).copied()
    }

    fn block(&mut self, p: &Program, body: &Body, at: Block, captures: &[Kind], left: &mut usize, deep: usize) -> Option<()> {
        for i in &body.block(at).insts {
            let k = match &i.op {
                Op::Captured(n) => captures[*n as usize],
                Op::Const(Const::Bool(_)) => Kind::Bool,
                Op::Const(Const::Int(n)) => Kind::Small(kinds::Bounds::one(*n)),
                Op::Const(Const::Float(_)) => Kind::Float,
                Op::Binary(op, a, b) => binary(*op, self.kind(*a)?, self.kind(*b)?)?,
                Op::Unary(UnOp::Not, x) => (self.kind(*x)? == Kind::Bool).then_some(Kind::Bool)?,
                Op::Unary(UnOp::Neg, x) => number(kinds::minus(self.kind(*x)?), self.kind(*x)?)?,
                Op::Test(x, Test::Same(Const::Int(_))) => matches!(self.kind(*x)?, Kind::Small(_)).then_some(Kind::Bool)?,
                Op::Test(x, Test::Same(Const::Bool(_))) => (self.kind(*x)? == Kind::Bool).then_some(Kind::Bool)?,
                Op::Call(Callee::Fn(f), args) => {
                    let args = args.iter().map(|a| self.kind(*a)).collect::<Option<Vec<_>>>()?;
                    let plan = planned(p, Id::Fn(self.id.module(), *f), &args, &[], left, deep - 1)?;
                    let k = plan.gives;
                    self.calls.insert(i.out, plan);
                    k
                }
                // (Who reads it looks at what it needs of it.)
                _ if matches!(&i.op, Op::List(_)) => continue,
                _ => return None,
            };
            self.kinds.insert(i.out, k);
        }
        match &body.block(at).end {
            End::Goto(g) => self.goes(body, g),
            End::If(v, yes, no, _) => {
                (self.kind(*v)? == Kind::Bool).then_some(())?;
                self.goes(body, yes)?;
                self.goes(body, no)
            }
            End::Return(v) => {
                self.gives = same(self.gives, self.kind(*v)?)?;
                Some(())
            }
            End::TailCall { f: Callee::Fn(f), args, test, .. } => {
                let args = args.iter().map(|a| self.kind(*a)).collect::<Option<Vec<_>>>()?;
                let plan = planned(p, Id::Fn(self.id.module(), *f), &args, &[], left, deep - 1)?;
                if *test && plan.gives != Kind::Bool {
                    return None;
                }
                self.gives = same(self.gives, plan.gives)?;
                self.last.insert(at, plan);
                Some(())
            }
            // (The call does it.)
            End::Fail(..) => Some(()),
            _ => None,
        }
    }

    fn goes(&mut self, body: &Body, g: &Goto) -> Option<()> {
        for (p, a) in body.block(g.to).params.iter().zip(&g.args) {
            let k = same(self.kind(*p).unwrap_or(Kind::Never), self.kind(*a)?)?;
            self.kinds.insert(*p, k);
        }
        Some(())
    }
}

/// `k` for sure, or a number of 64 bits when the result has 64 bits.
fn number(k: Kind, of: Kind) -> Option<Kind> {
    match (k, of) {
        (Kind::Float, _) => Some(Kind::Float),
        (Kind::Small(s), _) if !s.unsure() => Some(k),
        (Kind::Any | Kind::Small(_), Kind::Small(_)) => Some(Kind::SMALL),
        _ => None,
    }
}

fn binary(op: BinOp, a: Kind, b: Kind) -> Option<Kind> {
    let (small, float) = (|k| matches!(k, Kind::Small(_)), |k| k == Kind::Float);
    let both = small(a) && small(b);
    match op {
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => (both || float(a) && float(b)).then_some(Kind::Bool),
        BinOp::Add | BinOp::Sub | BinOp::Mul if both => number(kinds::binary(op, a, b), a),
        BinOp::IntDiv | BinOp::Mod if both => number(kinds::binary(op, a, b), a),
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => ((small(a) || float(a)) && (small(b) || float(b))).then_some(Kind::Float),
        _ => None,
    }
}
