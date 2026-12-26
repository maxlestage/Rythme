//! The MIR says what the virtual machine does: the same output, the same
//! values, the same error at the same place, before and after the passes.

mod common;

use std::path::Path;
use std::rc::Rc;

use common::eval::{self, LIMIT};
use rythme::ast::{Item, Stmt};
use rythme::diagnostic::Diagnostic;
use rythme::driver::{Driver, Module};
use rythme::interp::{Interp, Mode, TestCase};
use rythme::symbol::Sym;
use rythme::{io, source};
use rythme_ir::pass::{self, Pass, PASSES};

/// Calls and turns allowed to the virtual machine.
const STEPS: u64 = 100_000;

/// What a program shows, then its error, then the values of its names.
#[derive(PartialEq, Debug, Clone)]
struct Outcome {
    output: String,
    error: Option<String>,
    values: Vec<String>,
    stopped: bool,
}

/// The error as one line: its code, its message, its place.
fn error(d: &Diagnostic) -> String {
    let end = d.span.map_or(0, |s| s.end - s.start);
    format!("{} {} at {}, {end} bytes", d.code, d.message, d.span.map(source::location).unwrap_or_default())
}

fn too_long(d: &Diagnostic, it: &Interp) -> bool {
    d.code == LIMIT || d.code == "E014" || it.out_of_steps()
}

/// Runs a program: `lines` runs the lines of a file, `test` one of its tests.
fn play(
    d: &mut Driver,
    files: &[common::load::File],
    mut lines: impl FnMut(&mut Interp, usize, &Module) -> Result<(), Box<Diagnostic>>,
    mut test: impl FnMut(&mut Interp, usize, usize, &TestCase) -> Result<(), Box<Diagnostic>>,
) -> Outcome {
    let _ = io::take_captured();
    io::capture();
    let mut errors = Vec::new();
    let mut stopped = false;
    let mut values = Vec::new();
    for (i, f) in files.iter().enumerate() {
        d.prepare(&f.module, Mode::Run).expect("the files it uses ran");
        if let Err(e) = lines(&mut d.interp, i, &f.module) {
            stopped = too_long(&e, &d.interp);
            errors.push(error(&e));
            break;
        }
        if i + 1 < files.len() {
            continue;
        }
        let mut n = 0;
        for item in &f.module.items {
            if let Item::Test(name, body, span) = item {
                let t = TestCase { name: name.clone(), body: body.clone(), span: *span, names: f.names.clone() };
                if let Err(e) = test(&mut d.interp, i, n, &t) {
                    stopped |= too_long(&e, &d.interp);
                    errors.push(error(&e));
                }
                n += 1;
            }
        }
    }
    let output = io::take_captured();
    for f in files {
        for item in &f.module.items {
            if let Item::Stmt(Stmt::Let(p, _)) = item {
                let mut names = Vec::new();
                p.bindings(&mut names);
                for (s, _) in names {
                    let s = f.names.get(&s).copied().unwrap_or(s);
                    values.push(format!("{s} = {}", d.interp.globals.get(&s).map_or("nothing".into(), |v| v.repr())));
                }
            }
        }
    }
    Outcome { output, error: (!errors.is_empty()).then(|| errors.join("\n")), values, stopped }
}

type Load<'a> = &'a dyn Fn(&mut Driver) -> Option<Rc<Module>>;

/// The names that a run may not use: they give other results each time.
fn calm(it: &mut Interp, steps: u64) {
    it.sandboxed = true;
    it.seed_random(7);
    it.property_seed = 7;
    for b in common::fuzz::fakes() {
        if !["print", "debug", "random", "shuffle"].contains(&b.name) {
            it.globals.insert(Sym::new(b.name), rythme::value::Value::Builtin(b));
        }
    }
    it.set_step_limit(steps);
}

fn vm(load: Load) -> Option<Outcome> {
    let mut d = common::quiet();
    let m = load(&mut d)?;
    let files = common::load::files(&mut names_only(load), &m);
    calm(&mut d.interp, STEPS);
    Some(play(&mut d, &files, |it, _, m| it.exec_items(&m.items, Mode::Run).map(drop), |it, _, _, t| it.eval_test(t).map(drop)))
}

/// A driver that loaded the program too, to ask it for the names of each file.
fn names_only(load: Load) -> Driver {
    let mut d = common::quiet();
    load(&mut d);
    d
}

/// The same with the MIR, after these passes.
fn mir(load: Load, passes: &[(&str, Pass)]) -> Option<Outcome> {
    let mut d = common::quiet();
    let m = load(&mut d)?;
    let files = common::load::files(&mut names_only(load), &m);
    let forms = common::load::hir(&files, &Interp::new()).expect("a form for everything");
    let modules: Vec<_> = forms
        .iter()
        .map(|hir| {
            let mut mir = rythme_ir::mir(hir);
            pass::run(&mut mir, passes);
            mir
        })
        .collect();
    calm(&mut d.interp, u64::MAX / 2);
    let w = eval::start(&mut d.interp, modules);
    Some(play(
        &mut d,
        &files,
        |it, i, m| {
            it.define_items(&m.items);
            let mir = &w.modules[i];
            for (g, f) in &mir.defs {
                let v = eval::closure(it, &w, (i, *f), &[]);
                it.globals.insert(mir.globals[g.0 as usize].stored, v);
            }
            mir.top.iter().try_for_each(|line| eval::line(it, &w, i, line).map(drop))
        },
        |it, i, n, _| eval::line(it, &w, i, &w.modules[i].tests[n].1).map(drop),
    ))
}

#[derive(Default, Debug)]
struct Counts {
    refused: u32,
    /// With `async fn`: a call runs in another thread.
    tasks: u32,
    too_long: u32,
    same: u32,
    errors: u32,
    /// Try each pass alone on each program.
    each: bool,
}

fn compare(what: &str, text: &str, load: Load, counts: &mut Counts) -> Result<(), String> {
    if text.contains("async") {
        counts.tasks += 1;
        return Ok(());
    }
    let Some(expected) = vm(load) else {
        counts.refused += 1;
        return Ok(());
    };
    if expected.stopped {
        counts.too_long += 1;
        return Ok(());
    }
    // Without a pass, with all of them, with a single one: another one for the
    // next program, or all four when there are few programs.
    let one = (counts.same + counts.errors) as usize % PASSES.len();
    let alone = if counts.each { 0..PASSES.len() } else { one..one + 1 };
    for passes in [0..0, 0..PASSES.len()].into_iter().chain(alone.map(|i| i..i + 1)) {
        let passes = &PASSES[passes];
        let got = mir(load, passes).expect("the same program");
        if got.stopped {
            counts.too_long += 1;
            return Ok(());
        }
        if got != expected {
            let passes: Vec<&str> = passes.iter().map(|p| p.0).collect();
            return Err(format!("{what} (passes: {passes:?})\n{text}\n--- VM\n{expected:#?}\n--- MIR\n{got:#?}"));
        }
    }
    counts.same += 1;
    counts.errors += expected.error.is_some() as u32;
    Ok(())
}

fn compare_text(src: &str) -> Result<(), String> {
    let mut counts = Counts { each: true, ..Counts::default() };
    let load = |d: &mut Driver| common::load(d, src);
    compare("a program", src, &load, &mut counts)?;
    if counts.refused > 0 {
        return Err(format!("refused:\n{src}\n{}", common::refusal(src)));
    }
    Ok(())
}

fn show(failures: Vec<String>) {
    let first: Vec<&String> = failures.iter().take(4).collect();
    assert!(
        failures.is_empty(),
        "{} programs differ:\n{}",
        failures.len(),
        first.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n\n")
    );
}

#[test]
fn the_programs_of_the_repository() {
    common::with_stack(|| {
        let mut counts = Counts::default();
        let mut failures = Vec::new();
        for path in common::programs() {
            // Windows, and programs that measure the time.
            let at = path.strip_prefix(common::root()).unwrap_or(&path);
            if at.starts_with(Path::new("examples/window")) {
                continue;
            }
            let text = String::from_utf8_lossy(&std::fs::read(&path).expect("a program")).into_owned();
            let load = |d: &mut Driver| d.load_file(&path);
            if let Err(e) = compare(&at.display().to_string(), &text, &load, &mut counts) {
                failures.push(e);
            }
        }
        println!("{counts:?}");
        show(failures);
        assert!(counts.same > 900);
    });
}

/// Compares on `cases` programs, those that `program` makes from their numbers.
fn random(what: &str, cases: u64, program: impl Fn(u64) -> String + Send + 'static) {
    let what = what.to_string();
    common::with_stack(move || {
        let mut counts = Counts::default();
        let mut failures = Vec::new();
        for i in 0..cases {
            let src = program(i);
            let load = |d: &mut Driver| common::load(d, &src);
            if let Err(e) = compare(&format!("case {i} of {what}"), &src, &load, &mut counts) {
                failures.push(e);
            }
        }
        println!("{cases} cases of {what}: {counts:?}");
        show(failures);
        assert!(u64::from(counts.same) * 10 > cases, "too few programs ran: {counts:?}");
    });
}

fn setting(name: &str, usual: u64) -> u64 {
    std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(usual)
}

#[test]
fn random_programs() {
    let seed = setting("RYTHME_FUZZ_SEED", 5);
    random(&format!("the seed {seed}"), setting("RYTHME_FUZZ_CASES", 4000), move |i| common::fuzz::program(seed, i));
}

/// Those of `common/deep.rs`, always the same ones.
#[test]
fn deep_random_programs() {
    let first = setting("RYTHME_SEED", 1);
    random("deep.rs", setting("RYTHME_RANDOM", 100), move |i| common::deep::program(first + i));
}

#[test]
fn small_programs() {
    common::with_stack(|| {
        show(SMALL.iter().filter_map(|src| compare_text(&format!("{src}\nfn hide(v) = v")).err()).collect());
    });
}

/// What the lowering must not get wrong.
const SMALL: &[&str] = &[
    // Names that change in one branch, in a loop, in a condition.
    "fn f(n)\n  a = 1\n  b = 2\n  if n > 0 then\n    a = 10\n  else\n    b = 20\n  end\n  [a b]\nend\nprint(f(1) f(0))",
    "fn f(n)\n  a = 0\n  i = 0\n  while i < n do\n    i += 1\n    if i % 2 == 0 then a += i end\n  end\n  [a i]\nend\nprint(f(7))",
    "fn f(xs)\n  last = ()\n  for x in xs do\n    last = x\n  end\n  last\nend\nprint(f([]) f([1 2 3]))",
    "fn f(n)\n  a = n\n  if do\n    a += 1\n    a > 3\n  end and do\n    a += 10\n    a > 20\n  end then\n    [:yes a]\n  else\n    [:no a]\n  end\nend\nprint(f(1) f(5) f(50))",
    "fn f(n)\n  a = 1\n  x = a + do\n    a = n\n    a\n  end\n  [x a]\nend\nprint(f(5))",
    "fn f(n)\n  i = 0\n  while do\n    i += 1\n    i < n\n  end do\n    n -= 1\n  end\n  [i n]\nend\nprint(f(9))",
    // A guard that changes a name, then the next cases.
    "fn f(n)\n  a = 0\n  r = match n\n    x if do\n      a += x\n      false\n    end -> :first\n    x if a > 3 -> [:second a x]\n    _ -> [:third a]\n  end\n  [r a]\nend\nprint(f(1) f(5))",
    "fn f(n) if do\n  n = n + 1\n  n > 10\nend = [:big n]\nfn f(n) = [:small n]\nprint(f(1) f(10))",
    // Functions of a block: they see each other, and what is around.
    "fn f(n)\n  k = 3\n  fn even(n) = if n == 0 then true else odd(n - 1)\n  fn odd(n) = if n == 0 then false else even(n - 1)\n  fn both(n) = [even(n) odd(n) k]\n  g = [even odd]\n  both(n) + map(g fn(h) = h(n))\nend\nprint(f(10) f(7))",
    "fn f(n)\n  k = 1\n  fact = fn(n) = if n <= k then 1 else n * fact(n - 1)\n  k = 100\n  fact(n)\nend\nprint(f(20) f(25))",
    "fn f(n)\n  k = 1\n  g = fn() = do\n    j = k + 1\n    j\n  end\n  [g() g() k]\nend\nprint(f(1))",
    "make = fn(a) = fn(b) = fn(c) = [a b c]\nprint(make(1)(2)(3))",
    "fn loop(n t) = if n == 0 then t else loop(n - 1 t + n)\nprint(loop(3000 0))",
    // `x.f` and `x.f(a)`: a field, a function, none of them.
    "r = {f: fn(x) = x * 2 v: 3}\nfn f(x a) = [:function a]\nprint(r.f(4) r.v {g: 1}.f(5) [1 2].len)",
    "fn g(x) = x.size\nfn size(x) = :mine\nprint(g({size: 1}) g(5))",
    "type Shape = Circle(r) | Dot\nfn f(s) = s.r\nprint(f(Circle(2)))\nprint(f(Dot))",
    "fn f(x) = x.nothing\nprint(f(hide(1)))",
    "fn f(x) = x.nothing(print(:hidden))\nprint(f(1))",
    "k = 5\nfn f(x) = x.k\nprint(f({k: 1}))\nprint(f(1))",
    "fn f(x)\n  k = 5\n  x.k\nend\nf([1])",
    "fn f(x)\n  k = 5\n  x.k(2)\nend\nf([1])",
    "fn f(x g) = x.g(print(:first))\nf(1 hide(fn(a) = a))",
    // A condition of one of two ways, when the other one never runs.
    "fn f(a) = a\nn = 0\nwhile n < 2 and (if false then f(1) else true) do n += 1 end\nprint(n)",
    // `?`, `return`, in a function, a test and outside.
    "fn f(x) = Some(x? + 1)\nprint(f(Some(1)) f(None) f(Ok(1)) f(Err(:no)))",
    "fn f(x) = [x?]\nprint(f(hide(3)))",
        "test \"a\" = do\n  x = None?\n  assert(false)\nend\ntest \"b\" = assert_eq(1 2)",
    "fn f(xs)\n  for x in xs do\n    if x > 2 then return x * 10 end\n  end\n  :none\nend\nprint(f([1 2 3 4]) f([1]))",
    "fn f(x)\n  y = if x then return 1 else 2 end\n  y + 1\nend\nprint(f(true) f(false))",
    "fn f(x) = x or return :early\nprint(f(true) f(false))",
    // Conditions that are not true or false, and their place.
    "fn f(x) = if x then 1 else 2\nf(hide(3))",
    "fn f(x y) = if not x and y then 1 else 2\nprint(f(true 1))\nf(false 1)",
    "fn f(x y) = x or not y\nprint(f(true 1))\nf(false :a)",
    "fn g(x) = x\nfn f(x) = x > 0 and g(x)\nprint(f(0))\nf(1)",
    "fn f(x) = -x\nprint(f(2) f(-9223372036854775807 - 1))\nf(hide(\"a\"))",
    "fn f(x)\n  while x do print(x) end\nend\nf(hide(1))",
    // Patterns.
    "fn f(x) = match x\n  1 | 2 -> :small\n  3..9 -> :middle\n  1.5 -> :float\n  \"Mr \" + name -> name\n  [] -> :empty\n  [a] -> [:one a]\n  [a b ..rest] -> [a b rest]\n  {name: \"Ada\"} -> :ada\n  {name: n} -> n\n  :ok | :fine -> :good\n  Some([x _]) -> x\n  () -> :unit\n  _ -> :other\nend\nprint(map([1 1.0 5 5.5 1.5 \"Mr X\" [] [1] [1 2] [1 2 3] {name: \"Ada\"} {name: 1} :fine Some([1 2]) () true] f))",
    "fn f(0) = :zero\nfn f([x]) = x\nprint(f(0) f([5]))\nf([1 2])",
    "fn f(0 y) = y\nprint(map([0 1] fn(x) = f(x 2)))",
    "fn f(x)\n  match x\n    1 -> :one\n  end\nend\nprint(f(1))\nf(hide(\"two\"))",
    "[a b] = [1 2]\n[b a] = [a b]\nprint(a b)\n[a] = [a b]",
    "fn f(p)\n  a = 0\n  {x: a y: b} = p\n  a + b\nend\nprint(f({x: 1 y: 2}))\nf({x: 1})",
    "fn f(xs)\n  [x ..xs] = xs\n  [x xs]\nend\nprint(f([1 2 3]))",
    // Loops: lists, dicts, sets, what is none of them.
    "for [a b] in [[1 2] [3 4]] do print(a + b) end\nfor k v in dict([[:a 1] [:b 2]]) do print(k v) end\nfor x in set([3 1 3]) do print(x) end",
    "for [a b] in [[1 2] [3]] do print(a + b) end",
    "for x in hide(5) do print(x) end",
    "for a b in hide([1 2]) do print(a) end",
    "fn f(d)\n  for x in d do print(x) end\nend\nf(dict([[:a 1]]))",
    "total = 0\nfor i in 1..4 do\n  for j in i..4 do\n    total += i * j\n  end\nend\nprint(total)",
    // Lists, records and texts made from others.
    "xs = [1 2]\nr = {a: 1 b: 2}\nprint([..xs] [..xs 3] [0 ..xs 3 ..xs] {..r} {..r a: 5 c: 6} {z: 0 ..r a: 9})",
    "fn f(x) = [1 ..x 2]\nprint(f([]))\nf(hide(5))",
    "fn f(x) = [..x 2]\nf(hide({a: 1}))",
    "fn f(x) = {a: 1 ..x}\nf(hide([1]))",
    "fn f(x) = \"{x}: {x + 1}{if x > 1 then \"!\" else \"\"}\"\nprint(f(1) f(2.5) \"\" \"{1}\")\nf(hide([]))",
    "fn f(x y) = \"{x}{y}\"\nprint(f(:a [1 \"b\"]))",
    // Operators and their errors.
    "fn f(a b) = [a + b a - b a * b a / b a // b a % b a < b a == b]\nprint(f(7 -2) f(7.5 2) f(1e300 10) f(9223372036854775807 2))\nf(1 0)",
    "print(1 + 2 * 3 - 4 // 3 % 5 2 ** 10 2 ** 100 -7 // 2 -7 % 3 7 / 2 1.5 * 2 \"a\" + \"b\" 1 == 1.0 \"a\" + 1)",
    "print(1 / 0)",
    "print(2 ** 63 9223372036854775807 + 1 -9223372036854775807 - 2)",
    "fn f(x) = x < nan()\nfn nan() = inf() - inf()\nfn inf() = 1e308 * 10\nf(1.0)",
    "fn f(a b) = a..b\nprint(f(1 3) f(3 1))\nf(1 hide(:a))",
    "fn f(x i) = x[i]\nprint(f([1 2] -1) f(\"abc\" 1) f({a: 1} \"a\") f(dict([[:a 1]]) :a))\nf([1] 5)",
    "fn f(x i) = x[i]\nf(hide(5) 5)",
    // A line that always fails: the next ones never run.
    "[who] = if true then \"Mr X\" else [1]\nprint(who)",
    // The names of the program: before their value, in a block, in a call.
    "fn f() = later\nprint(f())\nlater = 1",
    "x = 1\nif true then\n  x = 2\n  y = 3\nend\nprint(x)\nfn g()\n  x = 5\n  x\nend\nprint(g() x)",
    "f = fn(x) = x\ng = fn(x) = x * 2\nprint(f(do\n  f = g\n  4\nend) f(4))",
    "x = 1\nfor i in 1..3 do\n  x += i\n  [a b] = [x i]\nend\nprint(x)",
    "print = fn(x) = x\nprint(1)",
    "fn len(x) = :mine\nprint(len([1]) [1 2].len)",
    // What fails before what.
    "fn f(x) = later(print(:hidden))\nf(1)\nlater = fn(x) = x",
    "fn f(x) = x(print(:first))\nf(hide(1))",
    "fn f(a) = a\nhide(f)(print(:first) 2)",
    "fn f(a) = [print(:a) a.b print(:c)]\nf(hide(1))",
];
