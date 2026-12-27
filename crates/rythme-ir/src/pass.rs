//! Simple passes over the MIR. None of them changes a result, an error or its
//! place: an instruction that can fail or act stays, in its order.

use std::collections::HashMap;

use crate::hir::Const;
use crate::mir::*;
use crate::syntax::{BinOp, Num, UnOp, BOOL, DATA, LIST, OPTION, RECORD, RESULT, TEXT};
use crate::types::{self, Facts};
use crate::verify;

/// A longer text is not made here: the program would only grow.
const LONGEST_TEXT: usize = 1024;

/// A pass changes a body and says whether it did.
pub type Pass = fn(&mut Body) -> bool;

/// The passes, in their order, with their names.
pub const PASSES: [(&str, Pass); 4] = [("fold", fold), ("copies", copies), ("dead", dead), ("jumps", jumps)];

/// Every pass on every body, again until nothing changes.
pub fn module(m: &mut Module) {
    run(m, &PASSES);
}

/// The same with some passes only, chosen in [`PASSES`]: each one works alone.
pub fn run(m: &mut Module, passes: &[(&str, Pass)]) {
    let arities = m.arities();
    let around = cfg!(debug_assertions).then(|| verify::Around::new(m));
    let run = |m: &Module, b: &Body, line: usize| {
        let facts = Facts { globals: &m.globals, arities: &arities };
        let mut b = b.clone();
        loop {
            let mut changed = false;
            for (name, pass) in passes {
                let before = around.as_ref().map(|_| b.clone());
                if !pass(&mut b) {
                    continue;
                }
                changed = true;
                let kept = before.map_or(Ok(()), |before| verify::kept(&before, &b));
                b.tidy();
                if let Err(why) = kept.and_then(|()| around.as_ref().map_or(Ok(()), |a| a.body(&b, line))) {
                    panic!("broken MIR after `{name}`: {why}\n{}", crate::show::body(m, &b));
                }
            }
            types::body(facts, &mut b);
            if !changed {
                return b;
            }
        }
    };
    let bodies = m.bodies.iter().enumerate().map(|(i, b)| run(m, b, around.as_ref().map_or(0, |a| a.lines[i]))).collect();
    let top = m.top.iter().enumerate().map(|(i, b)| run(m, b, i)).collect();
    let tests = m.tests.iter().map(|(name, b)| (name.clone(), run(m, b, verify::TESTS))).collect();
    drop(around);
    (m.bodies, m.top, m.tests) = (bodies, top, tests);
    verify::assert_mir(m, "passes");
}

/// Values that become others.
#[derive(Default)]
struct Same(HashMap<Val, Val>);

impl Same {
    fn find(&self, mut v: Val) -> Val {
        while let Some(to) = self.0.get(&v) {
            v = *to;
        }
        v
    }

    fn add(&mut self, b: &mut Body, from: Val, to: Val) {
        let name = b.vals[from.0 as usize].name;
        let kept = &mut b.vals[to.0 as usize].name;
        *kept = kept.or(name);
        self.0.insert(from, to);
    }

    /// Whoever read one of them reads the other.
    fn apply(&self, b: &mut Body) {
        for block in &mut b.blocks {
            block.insts.iter_mut().for_each(|i| i.op.each(&mut |v| *v = self.find(*v)));
            block.end.each(&mut |v| *v = self.find(*v));
        }
    }
}

// ----- constants ------------------------------------------------------------

/// Computes what is known without running the program, unless it is an error.
pub fn fold(b: &mut Body) -> bool {
    let mut known: HashMap<Val, Const> = HashMap::new();
    let mut changed = false;
    for at in b.order() {
        let mut data = std::mem::take(&mut b.blocks[at.0 as usize].insts);
        for i in &mut data {
            if let Op::Const(c) = &i.op {
                known.insert(i.out, c.clone());
            } else if let Some(c) = value(b, &known, &i.op) {
                i.op = Op::Const(c.clone());
                known.insert(i.out, c);
                changed = true;
            }
        }
        let block = &mut b.blocks[at.0 as usize];
        block.insts = data;
        if let End::If(c, yes, no, _) = &block.end {
            if let Some(Const::Bool(c)) = known.get(c) {
                block.end = End::Goto(if *c { yes } else { no }.clone());
                changed = true;
            }
        }
    }
    changed
}

/// What `op` gives, when it is known and written in a few words.
fn value(b: &Body, known: &HashMap<Val, Const>, op: &Op) -> Option<Const> {
    let get = |v: &Val| known.get(v);
    match op {
        Op::Unary(UnOp::Not, x) => match get(x)? {
            Const::Bool(x) => Some(Const::Bool(!x)),
            _ => None,
        },
        Op::Unary(UnOp::Neg, x) => match get(x)? {
            Const::Int(n) => n.checked_neg().map(Const::Int),
            Const::Float(x) => Some(Const::Float(-x)),
            _ => None,
        },
        Op::Binary(op, x, y) => binary(*op, get(x)?, get(y)?),
        Op::Test(x, t) => match get(x) {
            Some(c) => test(c, t),
            // (A test that says yes stays: it allows what follows.)
            None => never(b.ty(*x), t).then_some(Const::Bool(false)),
        },
        Op::Rest(x, n) => match get(x)? {
            Const::Text(t) => t.get(*n as usize..).map(|t| Const::Text(t.into())),
            _ => None,
        },
        Op::Text(xs) => {
            let mut out = String::new();
            for x in xs {
                match get(x)? {
                    Const::Text(t) => out.push_str(t),
                    Const::Int(n) => out.push_str(&n.to_string()),
                    _ => return None,
                }
                if out.len() > LONGEST_TEXT {
                    return None;
                }
            }
            Some(Const::Text(out.into()))
        }
        _ => None,
    }
}

/// The same as `interp::binop`; nothing when it fails, or gives a large number.
fn binary(op: BinOp, x: &Const, y: &Const) -> Option<Const> {
    if matches!(op, BinOp::Eq | BinOp::Ne) {
        return equal(x, y).map(|e| Const::Bool(e == (op == BinOp::Eq)));
    }
    let compared = |o: std::cmp::Ordering| match op {
        BinOp::Lt => Some(Const::Bool(o.is_lt())),
        BinOp::Le => Some(Const::Bool(o.is_le())),
        BinOp::Gt => Some(Const::Bool(o.is_gt())),
        BinOp::Ge => Some(Const::Bool(o.is_ge())),
        _ => None,
    };
    let (x, y) = match (x, y) {
        (Const::Text(x), Const::Text(y)) => {
            let fits = op == BinOp::Add && x.len() + y.len() <= LONGEST_TEXT;
            return fits.then(|| Const::Text(format!("{x}{y}").into()));
        }
        // (`"n: " + 1`.)
        (Const::Text(x), Const::Int(y)) if op == BinOp::Add && x.len() < LONGEST_TEXT => {
            return Some(Const::Text(format!("{x}{y}").into()))
        }
        (Const::Int(x), Const::Text(y)) if op == BinOp::Add && y.len() < LONGEST_TEXT => {
            return Some(Const::Text(format!("{x}{y}").into()))
        }
        (&Const::Int(x), &Const::Int(y)) => {
            let zero = y == 0;
            return match op {
                BinOp::Add => x.checked_add(y).map(Const::Int),
                BinOp::Sub => x.checked_sub(y).map(Const::Int),
                BinOp::Mul => x.checked_mul(y).map(Const::Int),
                BinOp::Div => (!zero).then_some(Const::Float(x as f64 / y as f64)),
                BinOp::IntDiv => x.checked_div(y).map(|q| Const::Int(if x % y != 0 && (x < 0) != (y < 0) { q - 1 } else { q })),
                BinOp::Mod => x.checked_rem(y).map(|m| Const::Int(if m != 0 && (m < 0) != (y < 0) { m + y } else { m })),
                BinOp::Pow => x.checked_pow(u32::try_from(y).ok()?).map(Const::Int),
                _ => compared(x.cmp(&y)),
            };
        }
        (&Const::Float(x), &Const::Float(y)) => {
            if let Some(c) = x.partial_cmp(&y).and_then(compared) {
                return Some(c);
            }
            (x, y)
        }
        (&Const::Float(x), &Const::Int(y)) => (x, y as f64),
        (&Const::Int(x), &Const::Float(y)) => (x as f64, y),
        _ => return None,
    };
    match op {
        BinOp::Add => Some(Const::Float(x + y)),
        BinOp::Sub => Some(Const::Float(x - y)),
        BinOp::Mul => Some(Const::Float(x * y)),
        BinOp::Div if y != 0.0 => Some(Const::Float(x / y)),
        _ => None,
    }
}

fn equal(x: &Const, y: &Const) -> Option<bool> {
    match (x, y) {
        (Const::Unit, Const::Unit) => Some(true),
        (Const::Bool(x), Const::Bool(y)) => Some(x == y),
        (Const::Int(x), Const::Int(y)) => Some(x == y),
        (Const::Text(x), Const::Text(y)) => Some(x == y),
        (Const::Symbol(x), Const::Symbol(y)) => Some(x == y),
        _ => None,
    }
}

fn test(c: &Const, t: &Test) -> Option<Const> {
    Some(Const::Bool(match (t, c) {
        (Test::Same(x), _) => equal(c, x)?,
        (Test::Between(Num::Int(lo), Num::Int(hi)), Const::Int(n)) => lo <= n && n <= hi,
        (Test::Between(..), _) => return None,
        (Test::Starts(t), Const::Text(c)) => c.starts_with(&**t),
        // None of the others is written as a constant.
        _ => false,
    }))
}

/// Does a value of this type always answer no?
fn never(t: &crate::syntax::Ty, test: &Test) -> bool {
    let kinds = match test {
        Test::Record | Test::Key(_) => RECORD,
        Test::Field(_) => RECORD | DATA | OPTION | RESULT,
        Test::Ctor(..) => DATA | OPTION | RESULT,
        Test::List { .. } => LIST,
        Test::Starts(_) => TEXT,
        Test::Good | Test::Bad => OPTION | RESULT,
        Test::Same(_) | Test::Between(..) | Test::Callable => return false,
    };
    t.is_known() && t.never(kinds)
}

// ----- copies ---------------------------------------------------------------

/// A parameter that always receives the same value is this value.
pub fn copies(b: &mut Body) -> bool {
    let sources = b.sources();
    let mut same = Same::default();
    for (at, from) in sources.iter().enumerate() {
        if b.starts.contains(&Block(at as u32)) {
            continue;
        }
        let given = given(b, from);
        let params = std::mem::take(&mut b.blocks[at].params);
        let mut kept = Vec::with_capacity(params.len());
        let mut gone = Vec::new();
        for (i, p) in params.iter().enumerate() {
            let mut one = None;
            let alone = i >= given
                && from.iter().all(|(s, n)| {
                    let v = same.find(b.block(*s).end.gotos()[*n].args[i - given]);
                    v == *p || *one.get_or_insert(v) == v
                });
            match one {
                Some(v) if alone => {
                    same.add(b, *p, v);
                    gone.push(i - given);
                }
                _ => kept.push(*p),
            }
        }
        b.blocks[at].params = kept;
        drop_args(b, from, &gone);
    }
    same.apply(b);
    !same.0.is_empty()
}

/// How many parameters a block receives without an argument (see `End::given`).
fn given(b: &Body, from: &[(Block, usize)]) -> usize {
    from.iter().map(|(s, n)| b.block(*s).end.given(*n)).max().unwrap_or(0)
}

/// The jumps `from` do not give these arguments anymore.
fn drop_args(b: &mut Body, from: &[(Block, usize)], gone: &[usize]) {
    if gone.is_empty() {
        return;
    }
    for (s, n) in from {
        let mut i = 0;
        b.blocks[s.0 as usize].end.gotos_mut()[*n].args.retain(|_| {
            i += 1;
            !gone.contains(&(i - 1))
        });
    }
}

// ----- dead code --------------------------------------------------------------

/// Takes away what computes a value that nothing reads, when it can neither
/// fail nor act.
pub fn dead(b: &mut Body) -> bool {
    let sources = b.sources();
    let mut read = vec![false; b.vals.len()];
    let mut todo: Vec<Val> = Vec::new();
    // Where each value comes from.
    let mut params: HashMap<Val, (usize, usize)> = HashMap::new();
    let mut insts: HashMap<Val, (usize, usize)> = HashMap::new();
    for (at, block) in b.blocks.iter().enumerate() {
        params.extend(block.params.iter().enumerate().map(|(i, p)| (*p, (at, i))));
        for (i, inst) in block.insts.iter().enumerate() {
            insts.insert(inst.out, (at, i));
            if inst.op.effect(|v| b.ty(v)) >= Effect::Fails {
                todo.push(inst.out);
            }
        }
        block.end.clone().each_own(&mut |v| todo.push(*v));
    }
    // Where a call starts, every parameter stays: so does what a jump gives it.
    todo.extend(b.starts.iter().flat_map(|s| &b.block(*s).params));
    while let Some(v) = todo.pop() {
        if std::mem::replace(&mut read[v.0 as usize], true) {
            continue;
        }
        if let Some((at, i)) = insts.get(&v) {
            todo.extend(b.blocks[*at].insts[*i].op.reads());
        } else if let Some((at, i)) = params.get(&v) {
            let from = &sources[*at];
            if let Some(i) = i.checked_sub(given(b, from)) {
                todo.extend(from.iter().map(|(s, n)| b.block(*s).end.gotos()[*n].args[i]));
            }
        }
    }
    let mut changed = false;
    for (at, from) in sources.iter().enumerate() {
        let insts = &mut b.blocks[at].insts;
        let before = insts.len();
        insts.retain(|i| read[i.out.0 as usize]);
        changed |= insts.len() < before;
        if b.starts.contains(&Block(at as u32)) {
            continue;
        }
        let given = given(b, from);
        let params = std::mem::take(&mut b.blocks[at].params);
        let keep = |i: usize| i < given || read[params[i].0 as usize];
        let gone: Vec<usize> = (0..params.len()).filter(|i| !keep(*i)).map(|i| i - given).collect();
        b.blocks[at].params = (0..params.len()).filter(|i| keep(*i)).map(|i| params[i]).collect();
        drop_args(b, from, &gone);
        changed |= !gone.is_empty();
    }
    changed
}

// ----- jumps ------------------------------------------------------------------

/// Goes straight to where a block that does nothing goes, and joins two
/// blocks when the second one always follows the first one.
pub fn jumps(b: &mut Body) -> bool {
    let mut changed = false;
    // Both ways go to the same place, and the condition is a Bool.
    for at in 0..b.blocks.len() {
        if let End::If(c, yes, no, _) = &b.blocks[at].end {
            if yes.to == no.to && yes.args == no.args && types::only(b.ty(*c), BOOL) {
                b.blocks[at].end = End::Goto(yes.clone());
                changed = true;
            }
        }
    }
    changed |= skip(b);
    changed | merge(b)
}

fn skip(b: &mut Body) -> bool {
    // How many times each value is read, besides in the jumps of the blocks
    // that do nothing else.
    let empty = |b: &Body, at: usize| b.blocks[at].insts.is_empty() && !b.starts.contains(&Block(at as u32));
    let mut inside = vec![true; b.vals.len()];
    for (at, block) in b.blocks.iter().enumerate() {
        let plain = empty(b, at) && matches!(block.end, End::Goto(_));
        for v in block.insts.iter().flat_map(|i| i.op.reads()).chain(block.end.reads()) {
            if !plain || !block.params.contains(&v) {
                inside[v.0 as usize] = false;
            }
        }
    }
    let mut changed = false;
    for at in 0..b.blocks.len() {
        let mut end = b.blocks[at].end.clone();
        let given: Vec<usize> = (0..end.gotos().len()).map(|i| end.given(i)).collect();
        for (g, given) in end.gotos_mut().into_iter().zip(given) {
            let to = &b.blocks[g.to.0 as usize];
            let End::Goto(next) = &to.end else { continue };
            let own = to.params.iter().all(|p| inside[p.0 as usize]);
            if given > 0 || !own || !empty(b, g.to.0 as usize) || next.to == g.to {
                continue;
            }
            let arg = |v: &Val| to.params.iter().position(|p| p == v).map_or(*v, |i| g.args[i]);
            *g = Goto { to: next.to, args: next.args.iter().map(arg).collect() };
            changed = true;
        }
        b.blocks[at].end = end;
    }
    changed
}

fn merge(b: &mut Body) -> bool {
    let sources = b.sources();
    let mut same = Same::default();
    let mut gone = vec![false; b.blocks.len()];
    let mut changed = false;
    for at in 0..b.blocks.len() {
        if gone[at] {
            continue;
        }
        while let End::Goto(g) = &b.blocks[at].end {
            let to = g.to.0 as usize;
            if to == at || sources[to].len() != 1 || b.starts.contains(&g.to) {
                break;
            }
            let args = g.args.clone();
            let params = std::mem::take(&mut b.blocks[to].params);
            for (p, v) in params.into_iter().zip(args) {
                let v = same.find(v);
                same.add(b, p, v);
            }
            let insts = std::mem::take(&mut b.blocks[to].insts);
            let end = std::mem::replace(&mut b.blocks[to].end, End::Goto(Goto { to: Block(to as u32), args: vec![] }));
            b.blocks[at].insts.extend(insts);
            b.blocks[at].end = end;
            gone[to] = true;
            changed = true;
        }
    }
    same.apply(b);
    changed
}
