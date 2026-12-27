//! The verifier refuses broken forms, and says what is wrong.

mod common;

use rythme::ast::BinOp;
use rythme::source::Span;
use rythme::types::Ty;
use rythme_ir::hir::{self, Const, FnId, GlobalId, Kind, LocalId, Pat, Taken};
use rythme_ir::mir::{Block, Callee, End, Goto, Inst, Op, Test, Val, ValData, Why};
use rythme_ir::{hir as expr, mir, verify};

const PROGRAM: &str = r#"
fn add(xs)
  total = 0
  for x in xs do
    total += x
  end
  total
end

fn name(p) = match p
  {name: n} -> n
  [a ..rest] -> [a rest]
  _ -> "none"
end

fn outer(k)
  fn even(n) = if n == k then true else odd(n - 1)
  fn odd(n) = if n == k then false else even(n - 1)
  even(9)
end

fn last(xs from = 0 by = from + 1)
  xs[from] = by
  xs
end

print(add([1 2]) last([1 2]))
late = 1
print(late)
"#;

/// Changes the MIR of `PROGRAM` (`add` is fn#0, `name` fn#1, `outer` fn#2,
/// `last` fn#3, `even` fn#4, `odd` fn#5) and gives what the verifier says.
#[track_caller]
fn mir_says(why: &str, change: impl FnOnce(&mut mir::Module)) {
    let mut m = common::mir(PROGRAM);
    verify::mir(&m).expect("right before");
    change(&mut m);
    let said = verify::mir(&m).expect_err("the verifier says nothing");
    assert!(said.contains(why), "it says: {said}\ninstead of: {why}");
}

#[track_caller]
fn hir_says(why: &str, change: impl FnOnce(&mut hir::Module)) {
    let mut m = common::hir(PROGRAM);
    verify::hir(&m).expect("right before");
    change(&mut m);
    let said = verify::hir(&m).expect_err("the verifier says nothing");
    assert!(said.contains(why), "it says: {said}\ninstead of: {why}");
}

fn at() -> Span {
    Span::new(0, 1, 2)
}

/// Adds `op` at the end of the block `b` of the function `f`.
fn push(m: &mut mir::Module, f: usize, b: usize, op: Op) {
    let body = &mut m.bodies[f];
    body.vals.push(ValData { ty: Ty::Any, name: None });
    let out = Val(body.vals.len() as u32 - 1);
    body.blocks[b].insts.push(Inst { out, op, span: (at(), at()) });
}

#[test]
fn broken_jumps() {
    mir_says("a jump to no block", |m| m.bodies[0].blocks[0].end = End::Goto(Goto { to: Block(99), args: vec![] }));
    mir_says("gives 0 values to b1, which has 2 parameters", |m| {
        m.bodies[0].blocks[0].end = End::Goto(Goto { to: Block(1), args: vec![] });
    });
    mir_says("blocks that nothing reaches", |m| m.bodies[0].blocks[0].end = End::Return(Val(0)));
    mir_says("the first start is not b0", |m| m.bodies[0].starts = vec![Block(1)]);
    mir_says("does not have 1 parameters less", |m| m.bodies[0].starts.push(Block(1)));
    mir_says("does not have 1 parameters less", |m| m.bodies[3].starts.swap(1, 2));
}

#[test]
fn broken_values() {
    mir_says("never computed", |m| {
        m.bodies[0].vals.push(ValData { ty: Ty::Any, name: None });
        let v = Val(m.bodies[0].vals.len() as u32 - 1);
        m.bodies[0].blocks[3].end = End::Return(v);
    });
    mir_says("computed twice", |m| {
        let first = m.bodies[0].blocks[0].insts[0].clone();
        m.bodies[0].blocks[3].insts.push(first);
    });
    // The sum of the body of the loop, read after the loop.
    mir_says("where it may not be computed", |m| {
        let sum = m.bodies[0].blocks[2].insts[0].out;
        m.bodies[0].blocks[3].end = End::Return(sum);
    });
    // Read before it is computed, in the same block.
    mir_says("where it may not be computed", |m| m.bodies[4].blocks[0].insts.reverse());
    mir_says("no value v", |m| m.bodies[0].blocks[0].params[0] = Val(500));
}

#[test]
fn broken_instructions() {
    mir_says("no captured value 0", |m| push(m, 0, 0, Op::Captured(0)));
    mir_says("no global 77", |m| push(m, 0, 0, Op::Global(GlobalId(77), true)));
    mir_says("not in the group", |m| push(m, 0, 0, Op::Sibling(FnId(4))));
    mir_says("takes 0 values instead of 1", |m| push(m, 0, 0, Op::Closure(FnId(4), vec![])));
    mir_says("`and` is a jump", |m| push(m, 0, 0, Op::Binary(BinOp::And, Val(0), Val(0))));
    mir_says("a field twice", |m| {
        let k = rythme::symbol::Sym::new("k");
        push(m, 0, 0, Op::Record(vec![(k, Val(0)), (k, Val(0))]));
    });
    mir_says("calls fn#3 with 0 arguments", |m| push(m, 0, 0, Op::Call(Callee::Fn(FnId(3)), vec![])));
    mir_says("calls fn#0 with 2 arguments", |m| push(m, 0, 0, Op::Call(Callee::Fn(FnId(0)), vec![Val(0), Val(0)])));
    mir_says("without the values it takes", |m| push(m, 0, 0, Op::Call(Callee::Fn(FnId(4)), vec![Val(0)])));
    mir_says("no function of the language", |m| push(m, 0, 0, Op::Call(Callee::Native(9999), vec![])));
    mir_says("calls the function of the language", |m| {
        let is = |g: &hir::Global| if let hir::Is::Native(n) = g.is { Some(n) } else { None };
        let odd = m.globals.iter().position(|g| &*g.stored.to_string() == "print").expect("print");
        let mut native = is(&m.globals[odd]).expect("of the language");
        native.max = 1;
        m.globals[odd].is = hir::Is::Native(native);
        push(m, 0, 0, Op::Call(Callee::Native(native.at), vec![Val(0), Val(0)]));
    });
    mir_says("nothing says that the global", |m| {
        let late = m.globals.iter().position(|g| !g.before).expect("a name that a line gives");
        push(m, 0, 0, Op::Global(GlobalId(late as u32), true));
    });
    mir_says("the condition v0 has no place", |m| {
        let End::Next { body, done, .. } = m.bodies[0].blocks[1].end.clone() else { panic!("a loop") };
        let (yes, no) = (Goto { args: vec![Val(0), Val(0)], ..body }, done);
        m.bodies[0].blocks[1].end = End::If(Val(0), yes, no, Span::default());
    });
    mir_says("it can fail and has no place", |m| {
        push(m, 0, 0, Op::Binary(BinOp::Add, Val(0), Val(0)));
        m.bodies[0].blocks[0].insts.last_mut().expect("pushed").span = Default::default();
    });
    mir_says("has no place", |m| m.bodies[0].blocks[3].end = End::Fail(Why::NoCase, Val(0), Span::default()));
    mir_says("a tail call outside of a function", |m| {
        m.top[0].blocks[0].end = End::TailCall { f: Callee::Fn(FnId(0)), args: vec![Val(0)], test: false, span: at() };
    });
}

#[test]
fn parts_without_their_test() {
    mir_says("nothing says that v0 has a part 0", |m| push(m, 0, 0, Op::Part(Val(0), 0)));
    mir_says("nothing says that v0 has a part name", |m| {
        push(m, 0, 0, Op::Field(Val(0), rythme::symbol::Sym::new("name")));
    });
    // The list has at least one element: not two, and not on the other side.
    let list = |m: &mir::Module| {
        let is = |i: &Inst| matches!(i.op, Op::Test(_, Test::List { .. }));
        let b = m.bodies[1].blocks.iter().position(|b| b.insts.iter().any(is)).expect("the test of the list");
        let End::If(_, yes, no, _) = &m.bodies[1].blocks[b].end else { panic!("a question") };
        (yes.to.0 as usize, no.to.0 as usize)
    };
    mir_says("has a part 1", |m| push(m, 1, list(m).0, Op::Part(Val(0), 1)));
    mir_says("has a part 2", |m| push(m, 1, list(m).0, Op::Rest(Val(0), 2)));
    mir_says("has a part 0", |m| push(m, 1, list(m).1, Op::Part(Val(0), 0)));
}

#[test]
fn what_goes_through_a_list_is_a_list() {
    mir_says("v0 may not be a list", |m| {
        let End::Next { list, .. } = &mut m.bodies[0].blocks[1].end else { panic!("a loop") };
        *list = Val(0);
    });
    mir_says("v0 may not be a whole number", |m| {
        let End::Next { at, .. } = &mut m.bodies[0].blocks[1].end else { panic!("a loop") };
        *at = Val(0);
    });
    mir_says("v0 may not be a record", |m| push(m, 0, 0, Op::With(Val(0), vec![])));
    mir_says("v0 may not be a list", |m| push(m, 0, 0, Op::Sized(Val(0))));
}

/// Changes the function `add` as a pass would, and gives what `kept` says.
#[track_caller]
fn pass_says(why: &str, change: impl FnOnce(&mut mir::Body)) {
    let m = common::mir(PROGRAM);
    let before = &m.bodies[0];
    let mut after = before.clone();
    verify::kept(before, &after).expect("right before");
    change(&mut after);
    let said = verify::kept(before, &after).expect_err("the verifier says nothing");
    assert!(said.contains(why), "it says: {said}\ninstead of: {why}");
}

#[test]
fn passes_that_lose_an_error() {
    // b2 is the body of the loop: `total + x`, then a turn.
    let is_turn = |i: &Inst| matches!(i.op, Op::Turn);
    pass_says("can fail or act, and is gone", |b| b.blocks[2].insts.retain(|i| !matches!(i.op, Op::Binary(..))));
    pass_says("can fail or act, and is gone", |b| b.blocks[2].insts.retain(|i| !is_turn(i)));
    pass_says("can fail or act, and moved", |b| b.blocks[2].insts.reverse());
    pass_says("can fail or act, and has another place", |b| b.blocks[2].insts[0].span = (at(), at()));
    pass_says("can fail or act, and is something else", |b| b.blocks[2].insts[0].op = Op::Range(Val(0), Val(0)));
    pass_says("acts, and became a constant", |b| {
        let turn = b.blocks[2].insts.iter().position(is_turn).expect("a turn");
        b.blocks[2].insts[turn].op = Op::Const(Const::Unit);
    });
    pass_says("can fail or act, and is new", |b| {
        b.vals.push(ValData { ty: Ty::Any, name: None });
        let out = Val(b.vals.len() as u32 - 1);
        b.blocks[0].insts.push(Inst { out, op: Op::Turn, span: (at(), at()) });
    });
    pass_says("a way out of the function is lost", |b| b.blocks[3].end = End::Fail(Why::NoCase, Val(0), at()));
}

#[test]
fn a_condition_that_may_fail_is_asked() {
    let m = common::mir("fn f(x) = if x then 1 else 1");
    let before = &m.bodies[0];
    let mut after = before.clone();
    let End::If(_, yes, ..) = before.blocks[0].end.clone() else { panic!("a condition") };
    after.blocks[0].end = End::Goto(yes);
    assert!(verify::kept(before, &after).expect_err("lost").contains("the condition v0 may fail, and is gone"));
}

#[test]
fn types_that_say_too_much() {
    mir_says("is said to be Text, and may be", |m| m.bodies[0].vals[0].ty = Ty::Text);
    mir_says("is said to be Never", |m| m.bodies[0].vals[1].ty = Ty::Never);
}

fn unit() -> expr::Expr {
    expr::Expr { kind: Kind::Const(Const::Unit), ty: Ty::Unit, span: at() }
}

fn new(kind: Kind) -> expr::Expr {
    expr::Expr { kind, ..unit() }
}

#[test]
fn broken_hir() {
    hir_says("#9 is read before", |m| {
        (0..10).for_each(|_| m.top[0].locals.push(hir::Local { name: None, ty: Ty::Any, span: at() }));
        m.top[0].body = new(Kind::Local(LocalId(9)));
    });
    hir_says("no local name #40", |m| m.top[0].body = new(Kind::Local(LocalId(40))));
    hir_says("no global 77", |m| m.top[0].body = new(Kind::Global(GlobalId(77), true)));
    hir_says("fn#0 is made at 2 places", |m| m.top[0].body = new(Kind::Closure(FnId(0))));
    hir_says("fn#5 is not in the group", |m| m.top[0].body = new(Kind::Sibling(FnId(5))));
    hir_says("outside of a loop", |m| m.top[0].body = new(Kind::Break));
    hir_says("a definition with 0 parameters instead of 1", |m| m.fns[0].clauses[0].params.clear());
    hir_says("the parameter 0 is named #1", |m| {
        m.fns[0].arity = 2;
        m.fns[0].clauses[0].params = vec![Pat::Bind(LocalId(1)), Pat::Any];
    });
    hir_says("does not take the same values", |m| m.fns[4].captures.clear());
    hir_says("takes fn#5, not in the group", |m| {
        m.fns[4].captures[0].0 = Taken::Sibling(FnId(5));
        m.fns[5].captures[0].0 = Taken::Sibling(FnId(5));
    });
    hir_says("gives #0 again", |m| {
        m.fns[0].clauses[0].body =
            new(Kind::Match(Box::new(unit()), vec![hir::Arm { pat: Pat::Bind(LocalId(0)), guard: None, body: unit() }]));
    });
    hir_says("a pattern with `|` gives a name", |m| {
        let pat = Pat::Or(vec![Pat::Any, Pat::Bind(LocalId(1))]);
        m.fns[0].clauses[0].body = new(Kind::Match(Box::new(unit()), vec![hir::Arm { pat, guard: None, body: unit() }]));
    });
    hir_says("may not have a value yet", |m| {
        let late = m.globals.iter().position(|g| !g.before).expect("a name that a line gives");
        m.fns[0].clauses[0].body = new(Kind::Global(GlobalId(late as u32), true));
    });
    hir_says("more default values than parameters", |m| m.fns[0].defaults = vec![unit(), unit()]);
    // The first default value cannot read the second one.
    hir_says("#2 is read before", |m| m.fns[3].defaults[0] = new(Kind::Local(LocalId(2))));
    hir_says("outside of a loop", |m| m.fns[3].defaults[0] = new(Kind::Continue));
    hir_says("default values with several definitions", |m| {
        let other = m.fns[5].clauses.pop().expect("a definition");
        m.fns[3].clauses.push(other);
    });
    hir_says("a change of no part", |m| {
        let (from, value) = (Box::new(new(Kind::Global(GlobalId(0), true))), Box::new(unit()));
        m.top[0].body = new(Kind::Change { from, path: vec![], op: None, value });
    });
}

#[test]
fn types_of_the_hir_that_say_too_much() {
    let mut m = common::hir(PROGRAM);
    verify::hir_types(&mut m).expect("right before");
    m.fns[0].locals[0].ty = Ty::Text;
    verify::hir_types(&mut m).expect_err("a parameter may be anything");
    verify::hir_types(&mut m).expect("put right");
    m.fns[0].clauses[0].body.ty = Ty::Text;
    verify::hir_types(&mut m).expect_err("the sum may be a number");
}
