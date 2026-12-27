//! What a program promises: `requires`, `ensures`, `invariant`, and `where`
//! on a type (`docs/language/CONTRACTS.md`).

mod common;

use common::{fails, ok, rythme, rythme_lang};

const HALF: &str = "fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
";

#[test]
fn a_program_that_keeps_its_promises_runs() {
    ok(&format!("{HALF}print(half(4) half(-6))"), "2 -3");
    ok(
        "fn sum_of_squares(xs)
  sum = 0
  for x in xs do
    invariant sum >= 0
    sum += x * x
  end
  sum
end
print(sum_of_squares([1 -2 3]))",
        "14",
    );
    ok("type Age = Age(value: Int) where value >= 0\nprint(Age(3))", "Age(3)");
    // Several, on their own lines, with comments and empty lines.
    ok("fn f(a b)\n  # first\n  requires a > 0\n\n  requires b > a  # second\n  ensures result > 0\n  b - a\nend\nprint(f(1 3))", "2");
}

#[test]
fn requires_blames_the_call() {
    let r = fails(&format!("{HALF}x = 3\nprint(half(x))"), "E029");
    assert!(r.stderr.contains("`half` requires `n % 2 == 0`"), "{}", r.stderr);
    assert!(r.stderr.contains("7 | print(half(x))"), "{}", r.stderr);
    assert!(r.stderr.contains("called here, with n = 3"), "{}", r.stderr);
    assert!(r.stderr.contains("this promise is broken"), "{}", r.stderr);
    // From inside the language: `map` calls it.
    let r = fails(&format!("{HALF}print([2 3] |> map(half))"), "E029");
    assert!(r.stderr.contains("with n = 3"), "{}", r.stderr);
    // The second promise, when the first one is kept.
    let r = fails("fn f(a b)\n  requires a > 0\n  requires b > a\n  b\nend\nprint(f(2 1))", "E029");
    assert!(r.stderr.contains("`b > a`") && r.stderr.contains("b = 1, a = 2"), "{}", r.stderr);
}

#[test]
fn ensures_looks_at_every_way_out() {
    let broken = |body: &str| format!("fn f(n)\n  ensures result > n\n{body}\nend\nprint(f(3))");
    let r = fails(&broken("  n - 1"), "E029");
    assert!(r.stderr.contains("`f` ensures `result > n`"), "{}", r.stderr);
    assert!(r.stderr.contains("result = 2, n = 3"), "{}", r.stderr);
    fails(&broken("  if n > 0 then return 0\n  n + 1"), "E029");
    fails(&broken("  for i in 1..5 do\n    if i == 2 then return i\n  end\n  9"), "E029");
    ok(&broken("  if n > 0 then return n + 1\n  0"), "4");
    // `?` leaves the function too.
    let first = "fn first(xs)\n  ensures result != None\n  x = get(xs 0)?\n  Some(x)\nend\n";
    ok(&format!("{first}print(first([1]))"), "Some(1)");
    fails(&format!("{first}print(first([]))"), "E029");
    // The last call is not the last thing done: the result is looked at.
    let r = fails("fn low(n) = n - 1\nfn g(n)\n  ensures result == n\n  low(n)\nend\nprint(g(5))", "E029");
    assert!(r.stderr.contains("result = 4, n = 5"), "{}", r.stderr);
}

#[test]
fn ensures_sees_the_parameters_as_the_call_gave_them() {
    ok("fn f(n)\n  ensures result == n + 1\n  n += 1\n  n\nend\nprint(f(1))", "2");
    let r = fails("fn f(n)\n  ensures result == n\n  n += 1\n  n\nend\nprint(f(1))", "E029");
    assert!(r.stderr.contains("result = 2, n = 1"), "{}", r.stderr);
    ok("fn f([a b] {c: c})\n  requires a < b\n  ensures result == a + b + c\n  a = a + b\n  a + c\nend\nprint(f([1 2] {c: 3}))", "6");
}

#[test]
fn an_invariant_is_true_at_each_turn_and_at_the_end() {
    let r = fails("total = 0\nfor x in [1 -2] do\n  invariant total >= 0\n  total += x\nend", "E029");
    assert!(r.stderr.contains("this loop does not keep `total >= 0`") && r.stderr.contains("total = -1"), "{}", r.stderr);
    let twice = |more: &str| format!("n = 3\nwhile n > 0 do\n  invariant n > 1\n{more}  n -= 1\nend\nprint(\"end\")");
    fails(&twice(""), "E029");
    // `break` leaves in the middle of a turn: nothing is said then.
    ok("n = 3\nwhile n > 0 do\n  invariant n > 1\n  n -= 1\n  if n == 1 then break\nend\nprint(n)", "1");
    ok("n = 3\nwhile n > 0 do\n  invariant n >= 0\n  n -= 1\n  if n == 1 then continue\nend\nprint(n)", "0");
    // A loop that never turns still ends.
    fails("n = -1\nfor _ in [] do\n  invariant n > 0\n  n += 1\nend", "E029");
    // In a function that is defined in another one, with a name of its own.
    ok(
        "fn f(k)\n  g = fn(n)\n    while n > k do\n      invariant n >= k\n      n -= 1\n    end\n    n\n  end\n  g(9)\nend\nprint(f(4))",
        "4",
    );
}

#[test]
fn a_type_with_a_condition_has_no_other_value() {
    let age = "type Age = Age(value: Int) where value >= 0\n";
    let r = fails(&format!("{age}fn older(n) = Age(n - 5)\nprint(older(1))"), "E029");
    assert!(r.stderr.contains("`Age` requires `value >= 0`"), "{}", r.stderr);
    assert!(r.stderr.contains("made here, with value = -4"), "{}", r.stderr);
    fails(&format!("{age}print([1 -1] |> map(Age))"), "E029");
    ok(&format!("{age}print([1 2] |> map(Age))"), "[Age(1) Age(2)]");
    let range = "type Range = Range(low high) where low <= high and high < 100\n";
    ok(&format!("{range}match Range(1 2)\n  Range(a b) -> print(a + b)\nend"), "3");
    fails(&format!("{range}Range(2 1)"), "E029");
}

#[test]
fn functions_without_a_name_and_other_files() {
    ok("half = fn(n)\n  requires n % 2 == 0\n  n // 2\nend\nprint(half(4))", "2");
    fails("half = fn(n)\n  requires n % 2 == 0\n  n // 2\nend\nprint(half(3))", "E029");
    let dir = std::env::temp_dir().join(format!("rythme-promises-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, text: &str| {
        std::fs::write(dir.join(name), text).unwrap();
        dir.join(name).display().to_string()
    };
    write("halves.ry", &format!("{HALF}type Age = Age(value: Int) where value >= 0\n"));
    let main = write("main.ry", "use halves\nprint(halves.half(4) halves.Age(1))\nhalves.half(1)\n");
    let r = rythme(&["run", &main]);
    assert_eq!((r.code, r.stdout.trim()), (1, "2 Age(1)"), "{}", r.stderr);
    assert!(r.stderr.contains("error[E029]") && r.stderr.contains("main.ry:3:1") && r.stderr.contains("halves.ry"), "{}", r.stderr);
    // A name of another file wins over the promise, as before.
    write("words.ry", "fn requires(x) = x\n");
    let main = write("main.ry", "use \"words.ry\"\nfn f(n)\n  requires (n) + 1\nend\nprint(f(1))\n");
    let r = rythme(&["run", &main]);
    assert_eq!((r.code, r.stdout.trim()), (0, "2"), "{}", r.stderr);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_function_with_requires_keeps_its_last_calls_without_limit() {
    ok("fn down(n)\n  requires n >= 0\n  if n == 0 then 0 else down(n - 1)\nend\nprint(down(300000))", "0");
}

#[test]
fn misplaced_or_impossible_promises_are_refused() {
    for (code, says) in [
        ("fn f(n) = requires n > 0", "goes at the top of a function"),
        ("fn f(n)\n  print(n)\n  requires n > 0\n  n\nend", "move this line up"),
        ("requires 3 > 0", "goes at the top of a function"),
        ("fn f(n)\n  invariant n > 0\n  n\nend", "goes at the top of a loop"),
        ("for x in [1] do\n  requires x > 0\n  print(x)\nend", "goes at the top of a function"),
        ("fn f(0) = 1\nfn f(n)\n  requires n > 0\n  n\nend", "several definitions"),
        ("fn f(result)\n  ensures result > 0\n  result\nend", "a parameter cannot have this name"),
        ("for x in [1] do\n  invariant x > 0\n  print(x)\nend", "also checked when the loop ends"),
        ("type T = A(x) | B(y) where y > 0", "only one constructor"),
        ("fn ok(n) = n > 0\nfn f(n)\n  requires ok(n)\n  n\nend", "only calls functions of the language"),
        ("fn f(n)\n  requires print(n) == ()\n  n\nend", "only computes a value"),
        ("fn f(n)\n  requires n? > 1\n  n\nend", "only computes a value"),
        ("type T = A(x) where random() > x", "only computes a value"),
    ] {
        let r = fails(code, "E001");
        assert!(r.stderr.contains(says), "{code}\n{}", r.stderr);
    }
    // A condition that is not one, or that fails by itself.
    fails("fn f(n)\n  requires n + 1\n  n\nend\nf(1)", "E005");
    fails("fn f(n)\n  requires 10 // n > 1\n  n\nend\nf(0)", "E008");
    fails("type T = A(x) where y > 0", "E003");
}

/// The words are names like any other: every line of the table of
/// `docs/language/CONTRACTS.md` that ran before promises gives the same.
#[test]
fn the_words_stay_free() {
    for word in ["requires", "ensures", "invariant", "where", "result"] {
        ok(&format!("{word} = 3\nprint({word} + 1)\n{word} += 1\nprint({word})"), "4\n4");
        ok(&format!("fn {word}(x) = x\nfn f(n)\n  {word}(n > 0)\nend\nprint(f(1) {{{word}: 2}}.{word})"), "true 2");
        ok(&format!("fn f({word}) = {word} * 2\nprint(f(2))"), "4");
    }
    ok("fn requires(x) = x\nfn f(n)\n  requires (n > 0)\nend\nprint(f(1))", "true");
    ok("fn f(requires n)\n  requires -n\nend\nprint(f(3 1))", "2");
    ok("fn f(ensures)\n  ensures [0]\nend\nprint(f([7]))", "7");
    ok("fn f(invariant n)\n  invariant == n\nend\nprint(f(1 1))", "true");
    // Without such a name, a condition starts as it likes.
    ok("fn f(a b)\n  requires (a + b) % 2 == 0\n  requires -a < 0\n  requires [a b] != []\n  requires not (a == b)\n  a\nend\nprint(f(1 3))", "1");
}

#[test]
fn the_tools_show_promises() {
    let r = rythme(&["-e", &format!("{HALF}type Age = Age(value: Int) where value >= 0\nhelp(half)\nhelp(Age)")]);
    assert!(r.stdout.contains("half(n: Int) -> Int\n  requires n % 2 == 0\n  ensures result * 2 == n\n"), "{}", r.stdout);
    assert!(r.stdout.contains("Age(value: Int) where value >= 0"), "{}", r.stdout);
    assert!(rythme(&["explain", "E029"]).stdout.contains("A broken promise"));
    assert!(rythme(&["help", "requires"]).stdout.contains("At the top of a function"));
    assert!(rythme_lang("fr", &["help", "promesses"]).stdout.contains("LES PROMESSES"));
    let r = rythme_lang("fr", &["-e", &format!("{HALF}half(3)")]);
    assert!(r.stderr.contains("`half` demande `n % 2 == 0`"), "{}", r.stderr);
}

#[test]
fn promises_have_an_official_layout() {
    let code = "fn f( a,b )\n      requires (a+b)%2==0\n  ensures  result>[1,-2][1]   # why\n\n\n  a\nend\ntype Age=Age( v:Int )where v>=0   and v<200\nfor _ in [] do\n    invariant  1<2\n  print(1)\nend\n";
    let written = "fn f(a b)\n  requires (a + b) % 2 == 0\n  ensures result > [1 -2][1]  # why\n\n  a\nend\n\ntype Age = Age(v: Int) where v >= 0 and v < 200\n\nfor _ in [] do\n  invariant 1 < 2\n  print(1)\nend\n";
    assert_eq!(rythme::format::format(code).unwrap(), written);
    assert_eq!(rythme::format::format(written).unwrap(), written);
}

const TASKS: &str = "base = 10
async fn half(n: Int d = base // 5) -> Int
  requires n % d == 0
  requires d > 0
  ensures result * d == n
  n // d
end
async fn sum([a b])
  requires a < b
  ensures result > 0
  a + b
end
";

/// What a task needs is checked by the call, before it starts; what it
/// ensures, when it ends: the `await` says it.
#[test]
fn an_async_function_makes_promises() {
    let code = |rest: &str| format!("{TASKS}{rest}");
    ok(&code("print(await half(4) await half(9 3) await_all([2 4] |> map(fn(k) = half(k))) await sum([1 2]))"), "2 3 [1 2] 3");
    for (call, shown) in [
        ("t = half(3)\nprint(1)", "called here, with n = 3, d = 2"),
        ("t = sum([3 1])\nprint(1)", "called here, with a = 3, b = 1"),
        ("ts = [2 3] |> map(half)\nprint(1)", "called here, with n = 3, d = 2"),
    ] {
        let r = fails(&code(call), "E029");
        assert_eq!(r.stdout, "", "the task has not started: {call}");
        assert!(r.stderr.contains(shown) && !r.stderr.contains("awaited"), "{}", r.stderr);
    }
    let r = fails(&code("t = sum([-3 -1])\nprint(1)\nprint(await t)"), "E029");
    assert_eq!(r.stdout, "1\n");
    assert!(r.stderr.contains("in the task awaited here") && r.stderr.contains("false here, with result = -4"), "{}", r.stderr);
    // A task that runs in place (it gets a function) says the same.
    let given = "async fn apply(f n)\n  requires n > 0\n  ensures result > 0\n  f(n)\nend\n";
    ok(&format!("{given}print(await apply(fn(x) = (x + 1) 2))"), "3");
    assert!(fails(&format!("{given}t = apply(abs 0)"), "E029").stderr.contains("requires `n > 0`"));
    let r = fails(&format!("{given}t = apply(fn(x) = (0 - x) 2)\nprint(1)\nawait t"), "E029");
    assert!(r.stdout == "1\n" && r.stderr.contains("ensures `result > 0`"), "{}", r.stderr);
}
