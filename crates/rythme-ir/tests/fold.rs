//! What the pass `fold` computes is what the virtual machine computes; and it
//! leaves alone what is an error there.

mod common;

use rythme::ast::BinOp;
use rythme::interp::binop;
use rythme::value::Value;
use rythme_ir::hir::Const;
use rythme_ir::mir::{End, Op, Val};
use rythme_ir::pass;

/// Values on the edges, as a program writes them.
const VALUES: &[&str] = &[
    "0",
    "1",
    "-1",
    "2",
    "-2",
    "3",
    "-7",
    "63",
    "64",
    "1000000",
    "9223372036854775807",
    "-9223372036854775807",
    "-9223372036854775808",
    "9223372036854775808",
    "4611686018427387904",
    "3037000500",
    "0.0",
    "-0.0",
    "1.0",
    "-1.5",
    "0.1",
    "2.5",
    "1e308",
    "5e-324",
    "9007199254740993.0",
    "\"\"",
    "\"a\"",
    "\"é\"",
    "true",
    "false",
    "()",
    ":a",
    ":b",
];

const OPS: &[BinOp] = &[
    BinOp::Add,
    BinOp::Sub,
    BinOp::Mul,
    BinOp::Div,
    BinOp::IntDiv,
    BinOp::Mod,
    BinOp::Pow,
    BinOp::Eq,
    BinOp::Ne,
    BinOp::Lt,
    BinOp::Le,
    BinOp::Gt,
    BinOp::Ge,
];

fn value(c: &Const) -> Value {
    match c {
        Const::Unit => Value::Unit,
        Const::Bool(b) => Value::Bool(*b),
        Const::Int(n) => Value::Int(*n),
        Const::Float(x) => Value::Float(*x),
        Const::Big(n) => Value::Big(n.clone()),
        Const::Text(t) => Value::text(t),
        Const::Symbol(s) => Value::Symbol(*s),
    }
}

/// The same bits too: `-0.0` is not `0.0`.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Float(a), Value::Float(b)) => a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan(),
        _ => a.type_name() == b.type_name() && a.repr() == b.repr(),
    }
}

#[test]
fn the_same_as_the_virtual_machine() {
    // One line with two values: the operator between them changes.
    let mut done = 0;
    for a in VALUES {
        for b in VALUES {
            let mut m = common::mir(&format!("fn f() = [{a} {b}]"));
            pass::run(&mut m, &[pass::PASSES[0]]);
            let body = &m.bodies[0];
            let End::Return(list) = body.blocks[0].end else { panic!("a list") };
            let op = |v: Val| &body.blocks[0].insts.iter().find(|i| i.out == v).expect("computed here").op;
            let Op::List(vs) = op(list) else { panic!("a list") };
            let (Op::Const(x), Op::Const(y)) = (op(vs[0]), op(vs[1])) else { continue };
            for &o in OPS {
                let vm = binop(o, &value(x), &value(y), Default::default());
                let mut one = body.clone();
                let i = one.blocks[0].insts.iter().position(|i| i.out == list).expect("the list");
                one.blocks[0].insts[i].op = Op::Binary(o, vs[0], vs[1]);
                pass::fold(&mut one);
                if let Op::Const(c) = &one.blocks[0].insts[i].op {
                    let vm = vm.unwrap_or_else(|d| panic!("{a} {} {b} is an error: {}", o.symbol(), d.message));
                    assert!(same(&value(c), &vm), "{a} {} {b}: {} instead of {}", o.symbol(), value(c).repr(), vm.repr());
                    done += 1;
                }
            }
        }
    }
    println!("{done} operations computed");
    assert!(done > 2000, "only {done} operations computed");
}
