//! `rythme steps`: the evaluation shown step by step. Its evaluator is a
//! second one, next to the interpreter: on every example, every solution of
//! the exercises and every sample of the manual, it must give exactly the
//! results of the interpreter.

mod common;

use std::path::{Path, PathBuf};

use common::{rythme, rythme_lang};
use rythme::driver::Driver;
use rythme::interp::Mode;
use rythme::io;
use rythme::steps::{self, Options};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Runs `f` on a thread with a big stack, like the `rythme` command.
fn big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(move || {
            rythme::interp::set_stack_budget(256 << 20);
            f()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// `max_steps`: what comes after them is run in another way (loops, functions
/// that change names), which must give the same results.
fn silent(max_steps: usize) -> Options {
    Options { show: false, limit: 50_000_000, max_steps, ..Options::default() }
}

/// What a program prints when it runs (`stepped`: with the stepper, and this
/// `max_steps`), with the first line of each error message.
fn outcome(path: &Path, stepped: Option<usize>) -> String {
    io::capture();
    let mut driver = Driver::new();
    driver.color = false;
    if let Some(m) = driver.load_file(path) {
        if let Some(max) = stepped {
            let _ = steps::run_module(&mut driver, &m, silent(max), None);
        } else {
            let _ = driver.execute(&m, Mode::Run);
        }
    }
    shown(&io::take_captured())
}

/// The standard output, and the first line of each error (the call traces
/// of the two evaluators may differ: a substitution has no call stack).
fn shown(captured: &str) -> String {
    let mut out = String::new();
    let mut rest = captured;
    while let Some(start) = rest.find(io::ERR_START) {
        out.push_str(&rest[..start]);
        let end = rest[start..].find(io::ERR_END).map(|e| start + e).unwrap_or(rest.len());
        let err = &rest[start + 1..end];
        if let Some(first) = err.lines().next().filter(|l| l.starts_with("error")) {
            // Both stop a calculation too deep for the stack, at different depths.
            let first = if first.contains("[E014]") || first.contains("too deep to be shown") { "error: too deep" } else { first };
            out.push_str(&format!("<{first}>\n"));
        }
        rest = &rest[(end + 1).min(rest.len())..];
    }
    out.push_str(rest);
    out
}

fn ry_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            ry_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "ry") {
            found.push(path);
        }
    }
}

#[test]
fn the_stepper_gives_the_results_of_the_interpreter_on_every_example() {
    big_stack(|| {
        let mut files = Vec::new();
        ry_files(&root().join("examples"), &mut files);
        files.sort();
        assert!(files.len() >= 15);
        for path in files {
            let real = outcome(&path, None);
            for max in [200, 3] {
                assert_eq!(outcome(&path, Some(max)), real, "{}, {max} steps", path.display());
            }
            let expected = path.with_extension("out");
            if expected.is_file() && common::can_run(&path) {
                assert_eq!(real, std::fs::read_to_string(expected).unwrap().replace("\r\n", "\n"), "{}", path.display());
            }
        }
    });
}

#[test]
fn the_stepper_gives_the_results_of_the_interpreter_on_the_exercise_solutions() {
    big_stack(|| {
        let mut files = Vec::new();
        ry_files(&root().join("docs/exercises/.solutions"), &mut files);
        files.sort();
        assert!(files.len() >= 60);
        for path in files {
            // The program itself.
            assert_eq!(outcome(&path, Some(200)), outcome(&path, None), "{}", path.display());
            // Its tests, one by one.
            let mut results = Vec::new();
            for stepped in [None, Some(200), Some(3)] {
                io::capture();
                let mut driver = Driver::new();
                driver.color = false;
                let m = driver.load_file(&path).expect("a solution loads");
                driver.execute(&m, Mode::Test).expect("a solution runs");
                let tests = std::mem::take(&mut driver.interp.tests);
                assert!(!tests.is_empty(), "{}", path.display());
                let mut got = Vec::new();
                for test in &tests {
                    let r = match stepped {
                        Some(max) => steps::eval_test(&mut driver.interp, test, silent(max)),
                        None => driver.interp.eval_test(test),
                    };
                    got.push(match r {
                        Ok(v) => format!("{}: {}", test.name, v.repr()),
                        Err(d) => format!("{}: error {}", test.name, d.message),
                    });
                }
                got.push(shown(&io::take_captured()));
                results.push(got);
            }
            assert_eq!(results[1], results[0], "{}", path.display());
            assert_eq!(results[2], results[0], "{}, 3 steps", path.display());
        }
    });
}

/// The ```rythme samples of the manual that do not depend on the outside
/// world (files, time, randomness, the input, the end of the program).
fn manual_samples(manual: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let lines: Vec<&str> = manual.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] == "```rythme" {
            let start = i + 1;
            let mut j = start;
            while lines[j] != "```" {
                j += 1;
            }
            let code = lines[start..j].join("\n");
            let outside = ["file", "random", "shuffle", "now(", "today(", "time(", "input(", "args(", "env(", "exit(", "use ", "http_"];
            if !outside.iter().any(|w| code.contains(w)) {
                out.push((start, code));
            }
            i = j;
        }
        i += 1;
    }
    out
}

#[test]
fn the_stepper_gives_the_results_of_the_interpreter_on_the_samples_of_the_manual() {
    big_stack(|| {
        let dir = std::env::temp_dir().join(format!("rythme-steps-manual-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut count = 0;
        for manual in ["docs/reference.md", "docs/reference.fr.md"] {
            let text = std::fs::read_to_string(root().join(manual)).unwrap();
            for (line, code) in manual_samples(&text) {
                let path = dir.join(format!("sample-{line}.ry"));
                std::fs::write(&path, &code).unwrap();
                let real = outcome(&path, None);
                for max in [200, 3] {
                    assert_eq!(outcome(&path, Some(max)), real, "{manual}, line {line}, {max} steps:\n{code}");
                }
                count += 1;
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(count > 100, "only {count} samples");
    });
}

fn program(name: &str, code: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rythme-steps-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{name}.ry"));
    std::fs::write(&path, code).unwrap();
    path
}

#[test]
fn fib_is_shown_in_the_substitution_model() {
    let path = program("fib", "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nfib(3)\n");
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "fib(3)\n  → fib(2) + fib(1)\n  → fib(1) + fib(0) + fib(1)\n  → 1 + fib(0) + fib(1)\n  → 1 + 0 + fib(1)\n  → 1 + fib(1)\n  → 1 + 1\n  → 2\n"
    );
    // In French, with the French name of the command.
    let r = rythme_lang("fr", &["etapes", path.to_str().unwrap(), "fib(2)"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "fib(2)\n  → fib(1) + fib(0)\n  → 1 + fib(0)\n  → 1 + 0\n  → 1\n");
}

#[test]
fn large_whole_numbers_symbols_and_blocks() {
    let code = "fn fact(0) = 1\nfn fact(n) = n * fact(n - 1)\nfn status(n) = if n > 0 then :ok else :error\nxs = [10 ** 19, 2]\n";
    let path = program("ruby", code);
    let r = rythme(&["steps", path.to_str().unwrap(), "fact(21) // fact(20)"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.ends_with("  → 51090942171709440000 // 2432902008176640000\n  → 21\n"), "{}", r.stdout);
    let r = rythme(&["steps", path.to_str().unwrap(), "status(-1)"]);
    assert_eq!(r.stdout, "status(-1)\n  → :error\n", "{}", r.stderr);
    // `|>` gives the value to the function: `xs |> sum` is `sum(xs)`.
    let r = rythme(&["steps", path.to_str().unwrap(), "xs |> map(fn(x) = x * 2) |> sum"]);
    assert_eq!(
        r.stdout,
        "sum(map(xs fn(x) = x * 2))\n  → sum(map([10000000000000000000 2] fn(x) = x * 2))\n  → sum([20000000000000000000 4])\n  → 20000000000000000004\n",
        "{}",
        r.stderr
    );
}

#[test]
fn recursion_on_lists_and_definitions() {
    let code = "fn total([]) = 0\nfn total([x ..rest]) = x + total(rest)\nsum3 = total([1 2 3])\nprint(sum3 * 2)\n";
    let path = program("lists", code);
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "sum3 = total([1 2 3])\n  → 1 + total([2 3])\n  → 1 + (2 + total([3]))\n  → 1 + (2 + (3 + total([])))\n  → 1 + (2 + (3 + 0))\n  → 1 + (2 + 3)\n  → 1 + 5\n  → 6\n\nprint(sum3 * 2)\n  → print(6 * 2)\n  → print(12)\n12\n  → ()\n"
    );
}

#[test]
fn tail_calls_closures_and_question_marks() {
    let code = r#"fn count(n acc) = if n == 0 then acc else count(n - 1 acc + n)
fn adder(n) = fn(x) = x + n
fn half(n) = if n % 2 == 0 then Ok(n // 2) else Err("odd")
fn quarter(n)
  h = half(n)?
  half(h)
end
count(3 0)
adder(10)(5)
quarter(6)
"#;
    let path = program("closures", code);
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let expected = "count(3 0)\n  → count(2 3)\n  → count(1 5)\n  → count(0 6)\n  → 6\n\n\
adder(10)(5)\n  → (fn(x) = x + 10)(5)\n  → 15\n\n\
quarter(6)\n  → do\n      h = half(6)?\n      half(h)\n    end\n  → do\n      h = Ok(3)?\n      half(h)\n    end\n  → do\n      h = 3\n      half(h)\n    end\n  → half(3)\n  → Err(\"odd\")\n";
    assert_eq!(r.stdout, expected);
}

#[test]
fn steps_are_bounded() {
    let code = "fn count(n) = if n == 0 then 0 else count(n - 1)\ncount(50)\nprint(\"after\")\n";
    let path = program("bounded", code);
    let r = rythme(&["steps", path.to_str().unwrap(), "--max", "3"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.starts_with("count(50)\n  → count(49)\n  → count(48)\n  → count(47)\n  ... (more steps"), "{}", r.stdout);
    assert!(r.stdout.contains("\n  → 0\n\nprint(\"after\")\n"), "{}", r.stdout);
    // Long lines are cut.
    let path = program("wide", "xs = 1..100\nlen(xs)\n");
    let r = rythme(&["steps", path.to_str().unwrap(), "--width", "30"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.lines().all(|l| l.chars().count() <= 30), "{}", r.stdout);
    assert!(r.stdout.contains("\n  → [1 2 3 4 5 6 7 8 9 10 11 …\n"), "{}", r.stdout);
    // In columns of the terminal: Chinese characters take two.
    let path = program("wide-chars", "fn twice(t) = t + t\ntwice(\"日本語のテキスト\")\n");
    let r = rythme(&["steps", path.to_str().unwrap(), "--width", "20"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.lines().all(|l| rythme::diagnostic::display_width(l) <= 20), "{}", r.stdout);
    assert!(r.stdout.starts_with("twice(\"日本語のテキ…\n"), "{}", r.stdout);
    // A program that never ends is stopped.
    let path = program("forever", "fn forever(n) = forever(n + 1)\nforever(0)\n");
    let r = rythme(&["steps", path.to_str().unwrap(), "--max", "2"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("stopped after"), "{}", r.stderr);
}

#[test]
fn errors_are_the_errors_of_the_interpreter() {
    let path = program("errors", "fn inverse(x) = 1 / x\nprint(inverse(0))\n");
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("print(inverse(0))\n  → print(1 / 0)\n"), "{}", r.stdout);
    assert!(r.stderr.contains("error[E008]: division by zero"), "{}", r.stderr);
    assert!(r.stderr.contains("in `inverse` called at"), "{}", r.stderr);
}

/// A `for` that cannot go through its value, or whose names do not match an
/// element, says so as when the program runs: the same message, at the same
/// place.
#[test]
fn the_errors_of_a_loop_are_those_of_the_interpreter() {
    for (name, code, error, place) in [
        (
            "text",
            "fn show(n) = for x in n do print(x) end\nshow(\"abc\")\n",
            "error[E005]: `for` goes through a list, a dict or a set, but got Text \"abc\"\n",
            "text.ry:1:23\n",
        ),
        (
            "shape",
            "for [i x] in [[1 2] \"a\"] do print(i x)\n",
            "error[E006]: the value Text \"a\" does not match this pattern\n",
            "shape.ry:1:1\n",
        ),
        (
            "names",
            "ages = dict([[\"a\" 1]])\nfor k in ages do print(k)\n",
            "error[E004]: this `for` goes through a dict: it gives a key and its value, but the loop has 1 name(s)\n",
            "names.ry:2:1\n",
        ),
    ] {
        let path = program(name, code);
        let ran = rythme(&[path.to_str().unwrap()]);
        let stepped = rythme(&["steps", path.to_str().unwrap()]);
        for r in [&ran, &stepped] {
            assert!(r.stderr.contains(error) && r.stderr.contains(place), "{name}: {}", r.stderr);
        }
        assert_eq!((ran.code, stepped.code), (1, 1), "{name}");
    }
    // What the loop printed before the error is printed in both.
    let path = program("shape", "for [i x] in [[1 2] \"a\"] do print(i x)\n");
    assert!(rythme(&["steps", path.to_str().unwrap()]).stdout.contains("1 2\n"));
}

#[test]
fn the_command_explains_its_usage() {
    let r = rythme(&["steps"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("usage: rythme steps file.ry"), "{}", r.stderr);
    let r = rythme_lang("fr", &["etapes"]);
    assert!(r.stderr.contains("utilisation : rythme etapes"), "{}", r.stderr);
    let r = rythme(&["steps", "x.ry", "--max", "zero"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("`--max` needs a number"), "{}", r.stderr);
    let r = rythme(&["steps", "missing_file.ry"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("not found"), "{}", r.stderr);
    let path = program("defs", "fn double(x) = x * 2\n");
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("Nothing to show"), "{}", r.stdout);
    let r = rythme(&["help", "steps"]);
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("rythme steps"), "{}", r.stdout);
    let r = rythme_lang("fr", &["help", "etapes"]);
    assert!(r.stdout.contains("rythme etapes"), "{}", r.stdout);
}

/// An unknown option is an error naming it, not an expression, and the
/// expression is shown as itself in messages, not as a line of the file.
#[test]
fn unknown_options_and_mistakes_in_the_expression() {
    let path = program("fib_options", "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\n");
    let file = path.to_str().unwrap();
    for args in [vec!["steps", file, "--bogus"], vec!["steps", file, "fib(3)", "--bogus"], vec!["steps", "--bogus=2", file]] {
        let r = rythme(&args);
        assert_eq!(r.code, 2, "{args:?}");
        assert!(r.stderr.contains("unknown option `--bogus` for `rythme steps`"), "{}", r.stderr);
        assert!(!r.stderr.contains("E003") && r.stdout.is_empty(), "{}", r.stderr);
    }
    let r = rythme(&["steps", file, "--widht", "40"]);
    assert!(r.stderr.contains("did you mean `--width`?"), "{}", r.stderr);
    let r = rythme_lang("fr", &["etapes", file, "--bogus"]);
    assert!(r.stderr.contains("option inconnue `--bogus` pour `rythme etapes`"), "{}", r.stderr);
    // `--3` is an expression.
    let r = rythme(&["steps", file, "--3"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout.trim(), "3");
    // Mistakes in the expression are in `<expression>`, at its line 1.
    let r = rythme(&["steps", file, "fob(2)"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("--> <expression>:1:1\n  |\n1 | fob(2)"), "{}", r.stderr);
    let r = rythme(&["steps", file, "fib("]);
    assert!(r.stderr.contains("--> <expression>:1:4"), "{}", r.stderr);
    let r = rythme(&["steps", file, "fib(2) + 1 / 0"]);
    assert!(r.stderr.contains("--> <expression>:1:12"), "{}", r.stderr);
    // Mistakes in the file stay in the file.
    let path = program("fib_mistake", "fn f(n) = n / 0\n");
    let r = rythme(&["steps", path.to_str().unwrap(), "f(1)"]);
    assert!(r.stderr.contains("fib_mistake.ry:1:13") && r.stderr.contains("called at <expression>:1:1"), "{}", r.stderr);
}

/// The steps are written like `rythme fmt` writes code.
#[test]
fn steps_are_written_in_the_style_of_the_formatter() {
    let code = r#"type Shape = Circle(radius) | Rect(width height)
fn area(s) = match s
  Circle(r) -> 3 * r * r
  Rect(w h) -> w * h
end
fn describe(n)
  kind = if n % 2 == 0 then "even" else "odd"
  "{n} is {kind}"
end
fn check(n) = n > 0 and n < 10 or n == -1
fn power(x) = -x ** 2 + (x - 1) * 3 // 2
shapes = [Circle(1) Rect(2 3)]
print(shapes |> map(area) |> sum describe(area(Rect(1 3))))
{name: "Ada", "full name": [1, ..[2 3]], ok: check(-1), p: power(-2)}
do
  a = power(2)
  b = [a, a + 1]
  b[1]
end
"#;
    let path = program("style", code);
    let r = rythme(&["steps", path.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    // Each step is code: the formatter leaves it as it is.
    let mut steps: Vec<String> = Vec::new();
    let mut in_step = false;
    for line in r.stdout.lines() {
        if let Some(step) = line.strip_prefix("  → ") {
            steps.push(step.to_string());
            in_step = true;
        } else if let (true, Some(more)) = (in_step, line.strip_prefix("    ")) {
            let last = steps.last_mut().unwrap();
            last.push('\n');
            last.push_str(more);
        } else {
            in_step = false;
        }
    }
    assert!(steps.len() > 10, "{}", r.stdout);
    for step in steps {
        let code = format!("{step}\n");
        assert_eq!(rythme::format::format(&code).ok().as_deref(), Some(code.as_str()), "{}", r.stdout);
    }
}

#[test]
fn an_expression_sees_the_names_as_the_program_makes_them() {
    let file = program("names", "total = 0\nfor x in [1 2 3] do\n  print(\"adding {x}\")\n  total += x\nend\nfn double(n) = n * 2\n");
    let r = rythme(&["steps", file.to_str().unwrap(), "double(total)"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("double(6)") && r.stdout.trim_end().ends_with("12"), "{}", r.stdout);
    assert!(!r.stdout.contains("adding"), "{}", r.stdout);
}

/// What `rythme steps` shows of a program.
fn steps_of(name: &str, code: &str, options: &[&str]) -> String {
    let path = program(name, code);
    let r = rythme(&[&["steps", path.to_str().unwrap()], options].concat());
    assert_eq!(r.code, 0, "{}", r.stderr);
    r.stdout
}

#[test]
fn the_turns_of_a_loop_are_shown() {
    let code =
        "total = 0\nfor x in [1 2 3] do\n  if x > 1 then\n    total += x\n  end\nend\nprint(total)\ntotal = total * 2\nprint(total)\n";
    assert_eq!(
        steps_of("turns", code, &[]),
        "total = 0\n\n\
for x in [1 2 3] do\n  if x > 1 then\n    total += x\n  end\nend\n  • x = 1\n  • x = 2\n    → total = 2\n  • x = 3\n    → total = 5\n  → ()\n\n\
print(total)\n  → print(5)\n5\n  → ()\n\n\
total = total * 2\n  → 5 * 2\n  → 10\n\n\
print(total)\n  → print(10)\n10\n  → ()\n"
    );
    // `while`: its condition at each turn. The steps of the calls, too.
    let code = "fn half(n) = n // 2\nn = 5\nwhile n > 1 do n = half(n)\n";
    assert_eq!(
        steps_of("while", code, &[]),
        "n = 5\n\nwhile n > 1 do n = half(n)\n  • 5 > 1 → true\n    → n = half(5)\n    → n = 2\n  • 2 > 1 → true\n    → n = half(2)\n    → n = 1\n  • 1 > 1 → false\n  → ()\n"
    );
    // Loops in loops, patterns, what the program prints.
    let code = "for [i row] in enumerate([[1 2] []]) do\n  for x in row do print(i x)\nend\n";
    assert_eq!(
        steps_of("nested", code, &[]),
        "for [i row] in enumerate([[1 2] []]) do\n  for x in row do print(i x)\nend\n  → for [i row] in enumerate([[1 2] []])\n  → for [i row] in [[0 [1 2]] [1 []]]\n  • i = 0  row = [1 2]\n    • x = 1\n      → print(0 1)\n0 1\n    • x = 2\n      → print(0 2)\n0 2\n  • i = 1  row = []\n  → ()\n"
    );
}

#[test]
fn functions_that_loop_or_return_are_followed_line_by_line() {
    let code = r#"fn first_big(xs limit)
  for [i x] in [[0 xs[0]] [1 xs[1]]] do
    if x > limit then return i
  end
  -1
end
fn sum_to(n)
  t = 0
  for i in 1..n do t += i
  t
end
first_big([1 5] 4)
print(sum_to(2) + 1)
"#;
    assert_eq!(
        steps_of("functions", code, &[]),
        "first_big([1 5] 4)\n  • i = 0  x = 1\n  • i = 1  x = 5\n    → return 1\n  → 1\n\n\
print(sum_to(2) + 1)\n  • sum_to(2)\n    → t = 0\n    • i = 1\n      → t = 1\n    • i = 2\n      → t = 3\n  → print(3 + 1)\n  → print(4)\n4\n  → ()\n"
    );
}

#[test]
fn the_turns_that_are_not_shown_are_counted() {
    let code = "n = 0\nfor i in 1..100 do n += i\nwhile n > 5000 do\n  for k in 1..3 do n -= 1\nend\nprint(n)\n";
    let out = steps_of("counted", code, &["--max", "4"]);
    assert!(
        out.contains("  • i = 2\n    → n = 3\n  ... (98 more turns, not shown: 4 steps are shown at most, change it with --max)\n  → ()\n"),
        "{out}"
    );
    assert!(out.contains("    • k = 2\n    ... (1 more turn, not shown:") && out.contains("  ... (16 more turns, not shown:"), "{out}");
    assert!(out.ends_with("print(n)\n  → print(4999)\n4999\n  → ()\n"), "{out}");
    let out = steps_of("list", "for x in map([1 2] fn(x) = x) do print(x)\n", &["--max", "1"]);
    assert_eq!(out.matches("...").count(), 1, "{out}");
    let path = program("endless", "n = 0\nwhile n >= 0 do n += 1\n");
    let r = rythme(&["steps", path.to_str().unwrap(), "--max", "2"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("stopped after") && r.stderr.contains("its body must change what the condition reads"), "{}", r.stderr);
}

/// Loops, `if` and `+=` inside a function shown as code are written as in the file.
#[test]
fn code_is_written_as_in_the_file() {
    let code = "fn apply(f) = f(2)\nn = 0\napply(fn(k)\n  t = 0\n  for i in 1..k do\n    if i > 1 then t += i\n    if t > 9 then\n      return 0\n    else if t > 8 then\n      t -= 1\n    else\n      t *= 1\n    end\n  end\n  while t > 5 do t -= 1\n  t\nend)\n";
    let out = steps_of("written", code, &[]);
    let shown = out.split("\n\n").nth(1).unwrap().split("\n  →").next().unwrap();
    assert_eq!(shown, code.split_once("n = 0\n").unwrap().1.trim_end(), "{out}");
    assert!(out.ends_with("  → 2\n"), "{out}");
    for code in [
        "map([1 2] fn(x) = do\n  s = x\n  s + 1\nend)",
        "map([1 2] fn(double)\n  s = double\n  double + s\nend)",
        "map([1 2] fn(x)\n  while x > 1 do\n    x -= 1\n  end\nend)",
    ] {
        let out = steps_of("written", code, &[]);
        assert_eq!(out.split("\n  →").next(), Some(code), "{out}");
    }
}

#[test]
fn breaks_parts_and_default_values() {
    let code = "p = {a: [1 2]}\np.a[0] += 5\nfor x in [1 2 3] do\n  if x == 1 then continue\n  if x == 3 then break\n  p.a[1] = x\nend\nfn f(x n = x + 1)\n  y = x * n\n  y + 1\nend\nprint(f(2))\n";
    let out = steps_of("jumps", code, &[]);
    assert!(out.contains("p.a[0] += 5\n  → p.a[0] += 5\n  → p = {a: [6 2]}\n\n"), "{out}");
    assert!(
        out.contains("  • x = 1\n    continue\n  • x = 2\n    → p.a[1] = 2\n    → p = {a: [6 2]}\n  • x = 3\n    break\n  → ()\n"),
        "{out}"
    );
    assert!(out.ends_with("print(f(2))\n  → print(7)\n7\n  → ()\n"), "{out}");
}
