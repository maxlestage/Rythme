//! What Rythme 4.1 adds: both forms can say it before the parser knows it.
//! The programs here write it with words of today (`print(:break)`),
//! put in their place in the HIR.

mod common;

use common::eval;
use rythme::ast::BinOp;
use rythme::interp::Interp;
use rythme::io;
use rythme_ir::hir::{Const, Expr, Item, Kind, Module, Step};
use rythme_ir::{pass, types, verify};

/// Calls `f` on each expression of `e`, the ones inside first.
fn each(e: &mut Expr, f: &mut dyn FnMut(&mut Expr)) {
    match &mut e.kind {
        Kind::New(_, x) | Kind::Set(_, x) | Kind::SetGlobal(_, x) | Kind::Return(x) | Kind::Take(_, x, _) => each(x, f),
        Kind::Binary(_, a, b, _) | Kind::While(a, b) => {
            each(a, f);
            each(b, f);
        }
        Kind::If(a, b, c) => [a, b, c].into_iter().for_each(|x| each(x, f)),
        Kind::Call(x, xs) => {
            each(x, f);
            xs.iter_mut().for_each(|x| each(x, f));
        }
        Kind::Block(xs) => xs.iter_mut().for_each(|x| each(x, f)),
        Kind::List(xs) => xs.iter_mut().for_each(|x| match x {
            Item::One(x) | Item::Spread(x) => each(x, f),
        }),
        Kind::For { items, body, .. } => {
            each(items, f);
            each(body, f);
        }
        _ => {}
    }
    f(e);
}

fn is(e: &Expr, word: &str) -> bool {
    matches!(&e.kind, Kind::Const(Const::Symbol(s)) if &*s.name() == word)
}

/// The words of 4.1: `print(:break)`, `print(:continue)`, `f(1 :default)` for `f(1)`, and
/// `[:change xs :at i :op value]` for `xs[i] += value` (`:none` for `=`).
fn words(e: &mut Expr) {
    if let Kind::Call(_, args) = &mut e.kind {
        match &args[..] {
            [a] if is(a, "break") => e.kind = Kind::Break,
            [a] if is(a, "continue") => e.kind = Kind::Continue,
            _ => args.retain(|a| !is(a, "default")),
        }
    } else if let Kind::List(items) = &mut e.kind {
        if matches!(items.first(), Some(Item::One(x)) if is(x, "change")) {
            let mut parts: Vec<Expr> = items
                .drain(..)
                .map(|i| match i {
                    Item::One(x) | Item::Spread(x) => x,
                })
                .collect();
            let value = Box::new(parts.pop().expect("a value"));
            let add = is(&parts.pop().expect("an operator"), "add");
            let from = Box::new(parts.remove(1));
            let path = parts
                .drain(1..)
                .map(|i| match i.kind {
                    Kind::Const(Const::Symbol(k)) => Step::Field(k, i.span),
                    _ => {
                        let at = i.span;
                        Step::Index(i, at, at)
                    }
                })
                .collect();
            e.kind = Kind::Change { from, path, op: add.then_some((BinOp::Add, e.span)), value };
        }
    }
}

/// What the program shows, once `change` put the words of 4.1 in its HIR.
fn output(src: &str, change: impl Fn(&mut Module)) -> String {
    let mut m = common::hir(src);
    for body in m.fns.iter_mut().flat_map(|f| &mut f.clauses).map(|c| &mut c.body).chain(m.top.iter_mut().map(|c| &mut c.body)) {
        each(body, &mut words);
    }
    change(&mut m);
    types::module(&mut m);
    verify::hir(&m).unwrap_or_else(|e| panic!("{e}\n{}", rythme_ir::show::hir(&m)));
    let before = rythme_ir::mir(&m);
    verify::mir(&before).expect("right");
    let mut after = before.clone();
    pass::module(&mut after);
    let shown = [before, after].map(|mir| {
        let mut it = Interp::new();
        let w = eval::start(&mut it, vec![mir]);
        io::captured_by(|| {
            for (g, f) in &w.modules[0].defs {
                let f = eval::closure(&mut it, &w, (0, *f), &[]);
                it.globals.insert(w.modules[0].globals[g.0 as usize].stored, f);
            }
            for line in &w.modules[0].top {
                if let Err(d) = eval::line(&mut it, &w, 0, line) {
                    io::out_line(&format!("{} at {}", d.code, rythme::source::location(d.span.unwrap_or_default())));
                }
            }
        })
        .1
    });
    assert_eq!(shown[0], shown[1], "the passes change the result");
    shown[0].clone()
}

#[test]
fn break_and_continue() {
    let src = "
fn f(xs)
  total = 0
  last = 0
  for x in xs do
    if x == 2 then
      last = 2
      print(:continue)
    end
    if x > 4 then
      last = x
      print(:break)
    end
    total += x
  end
  [total last]
end
print(f([1 2 3 4 5 6]) f([1 3]) f([]))

fn g(n)
  i = 0
  sum = 0
  while true do
    i += 1
    if i > n then print(:break) end
    j = 0
    while j < 10 do
      j += 1
      if j % 2 == 0 then print(:continue) end
      if j > i then print(:break) end
      sum += j
    end
  end
  [i j_or(sum)]
end
fn j_or(x) = x
print(g(0) g(5))
";
    assert_eq!(output(src, |_| {}), "[8 5] [4 0] [0 0]\n[1 0] [6 19]\n");
}

#[test]
fn default_values() {
    // `fn f(a b = a + 1 c = [a b])`: a default value sees what comes before.
    let src = "
fn f(a b c) = [a b c]
b_and_c = [1 2]
print(f(1 :default :default) f(1 5 :default) f(1 5 9))
print(f(\"x\" :default :default))
";
    let shown = output(src, |m| {
        let span = m.fns[0].span;
        let e = |kind| Expr { kind, ty: types::constant(&Const::Unit), span };
        let local = |l| e(Kind::Local(rythme_ir::hir::LocalId(l)));
        let one = e(Kind::Const(Const::Int(1)));
        let b = e(Kind::Binary(BinOp::Add, Box::new(local(0)), Box::new(one), span));
        let c = e(Kind::List(vec![Item::One(local(0)), Item::One(local(1))]));
        m.fns[0].defaults = vec![b, c];
    });
    assert_eq!(shown, "[1 2 [1 2]] [1 5 [1 5]] [1 5 9]\n[\"x\" \"x1\" [\"x\" \"x1\"]]\n");
}

#[test]
fn a_part_of_a_name_gets_a_value() {
    let src = "
fn f(xs)
  old = xs
  xs = [:change xs 0 :none 9]
  xs = [:change xs 1 :add 5]
  p = {x: 1 in_p: [1 2]}
  p = [:change p :in_p 0 :add 10]
  p = [:change p :y :none 3]
  [old xs p]
end
print(f([1 2 3]))
fn g(xs)
  xs = [:change xs 7 :none 9]
  xs
end
print(g([1]))
";
    let shown = output(src, |_| {});
    assert_eq!(shown, "[[1 2 3] [9 7 3] {x: 1 in_p: [11 2] y: 3}]\nE007 at test.ry:13:20\n");
}
