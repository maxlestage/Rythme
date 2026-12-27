//! Mistakes found by `rythme check` before running, thanks to the types of
//! values: each one is reported before the program runs, with the same code
//! as when it runs; and correct programs that look alike are not reported.

mod common;

use common::{rythme, rythme_lang};

/// A new file for each call: the tests run at the same time.
fn temp_file(name: &str, content: &str) -> std::path::PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("rythme-checker-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

/// `rythme check` finds this error (with this text in the message), without running.
#[track_caller]
fn finds(code: &str, error: &str, text: &str) -> String {
    let file = temp_file("found.ry", &format!("print(\"ran\")\n{code}\n"));
    let r = rythme(&["check", file.to_str().unwrap()]);
    assert_eq!(r.code, 1, "expected {error} for:\n{code}\n{}", r.stderr);
    assert!(!r.stdout.contains("ran"), "check must not run the program");
    assert!(r.stderr.contains(&format!("error[{error}]")), "expected {error} for:\n{code}\n{}", r.stderr);
    assert!(r.stderr.contains(text), "expected `{text}` for:\n{code}\n{}", r.stderr);
    r.stderr
}

/// `rythme check` warns (with this text), and the program still runs.
#[track_caller]
fn warns(code: &str, warning: &str, text: &str) {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 0, "code:\n{code}\n{}", r.stderr);
    assert!(r.stderr.contains(&format!("warning[{warning}]")), "expected {warning} for:\n{code}\n{}", r.stderr);
    assert!(r.stderr.contains(text), "expected `{text}` for:\n{code}\n{}", r.stderr);
}

/// The program is checked without a single error or warning, and runs.
#[track_caller]
fn quiet(code: &str) {
    let file = temp_file("quiet.ry", code);
    let r = rythme(&[file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "code:\n{code}\n{}", r.stderr);
    assert!(r.stderr.is_empty(), "code:\n{code}\n{}", r.stderr);
}

#[test]
fn operators_used_with_the_wrong_kinds_of_values() {
    let e = finds("adult = true\nprint(\"adult: \" + adult)", "E005", "cannot use `+` with Text and Bool");
    assert!(e.contains("use braces"), "{e}");
    finds("print(1 + [2])", "E005", "cannot use `+` with Int and List");
    finds("print(-\"a\")", "E005", "cannot use `-` on Text \"a\"");
    finds("print(not 3)", "E005", "a condition must be `true` or `false`, but this is Int 3");
    finds("print(\"ab\" * 2)", "E005", "repeat(x n)");
    finds("print({a: 1} < {a: 2})", "E005", "cannot use `<` with Record and Record");
    finds("print(true + 1)", "E005", "cannot use `+` with Bool and Int");
    finds("print(len([1]) and true)", "E005", "a condition must be");
    finds("print(1.5..3)", "E005", "a range needs whole numbers, but got Float 1.5 and Int 3");
    let e = finds("type Light = Red | Green\ntype Size = Small | Large\nprint(Red < Small)", "E005", "cannot use `<` with Light and Size");
    assert!(e.contains("only values of the same kind can be compared"), "{e}");
    finds("print(None < Ok(1))", "E005", "cannot use `<` with Option and Result");
    // The exact message the program would stop with.
    let ran = rythme(&["-e", "print(\"age: \" - 36)"]);
    let checked = finds("print(\"age: \" - 36)", "E005", "Text \"age: \" - Int 36");
    let message = |s: &str| s.lines().find(|l| l.starts_with("error")).unwrap_or_default().to_string();
    assert_eq!(message(&ran.stderr), message(&checked));
}

#[test]
fn conditions_that_are_not_true_or_false() {
    let e = finds("xs = [1 2]\nprint(if len(xs) then \"some\" else \"none\")", "E005", "a condition must be");
    assert!(e.contains("x != 0"), "{e}");
    let e = finds("fn f(x) if [x] = 1\nfn f(_) = 2\nprint(f(1))", "E005", "a condition must be");
    assert!(e.contains("is_empty"), "{e}");
}

#[test]
fn built_in_functions_given_the_wrong_kind_of_value() {
    finds("print(len(5))", "E005", "`len` expects a text, a list, a record, a dict or a set as argument 1, but got Int 5");
    finds("print(upper(3))", "E005", "`upper` expects a text as argument 1");
    finds("print(map(5 fn(x) = x))", "E005", "`map` expects a list, a set, an Option or a Result as argument 1");
    finds("print(map([1] 5))", "E005", "`map` expects a function as argument 2");
    finds("print(\"a,b\" |> split(1))", "E005", "`split` expects a text as argument 2");
    finds("n = 3\nprint(n |> upper)", "E005", "`upper` expects a text as argument 1, but got a value of type Int");
    finds("print(unwrap(3))", "E005", "an Option or a Result");
    finds("print([1 2] |> filter(fn(x) = x * 2))", "E005", "the function given to `filter` must return true or false");
    finds("print(fold([1 2] 0 fn(x) = x))", "E004", "`fold` gives 2 argument(s) to this function, but it takes 1");
    finds("print(pow(\"2\" 3))", "E005", "cannot use `**` with Text and Int");
}

#[test]
fn values_that_are_not_functions() {
    finds("x = 5\nprint(x(1))", "E009", "`x` is not a function");
    finds("r = {a: 1}\nprint(r.a(2))", "E009", "the field `a` is not a function");
    finds("double = fn(x) = x * 2\nprint(double(1 2))", "E004", "`double` takes 1 argument, but 2 were given");
    finds("print((fn(a b) = a + b)(1))", "E004", "takes 2 arguments, but 1 was given");
}

#[test]
fn fields_that_records_and_constructors_do_not_have() {
    let e = finds("ada = {name: \"Ada\" born: 1815}\nprint(ada.nmae)", "E010", "this record has no field `nmae`");
    assert!(e.contains("did you mean `name`?") && e.contains("its fields are: `name`, `born`"), "{e}");
    finds("older = {..{name: \"Ada\"}, age: 36}\nprint(older.agee)", "E010", "did you mean `age`?");
    finds("print([{a: 1} {a: 2}] |> map(fn(r) = r.b))", "E010", "this record has no field `b`");
    finds("print({a: 1}[\"b\"])", "E010", "this record has no field `b`");
    let e = finds("type Shape = Circle(radius) | Rect(width height)\nprint(Circle(1.0).raduis)", "E010", "`Circle` has no field `raduis`");
    assert!(e.contains("did you mean `radius`?"), "{e}");
    finds(
        "type Shape = Circle(radius) | Rect(width height)\nfn make(n) = if n > 0 then Circle(n) else Rect(n n)\nprint(make(1).depth)",
        "E010",
        "no variant of `Shape` has a field `depth`",
    );
    finds("print(\"abc\".uper)", "E010", "did you mean `.upper`?");
}

#[test]
fn patterns_that_never_match_the_value() {
    finds("print(match \"abc\"\n  [x, ..rest] -> x\nend)", "E006", "no case of this `match` handles Text \"abc\"");
    finds("[a, b] = 5\nprint(a b)", "E006", "the value Int 5 does not match this pattern");
    finds("print([1 2] |> map(fn([a b]) = a + b))", "E006", "this function receives a value of type Int");
    let e = finds(
        "type Shape = Circle(r) | Rect(w h)\nfn area(Circle(r)) = r * r\nfn area(Rect(w h)) = w * h\nprint(area(5))",
        "E006",
        "no definition of `area` accepts these arguments: area(5)",
    );
    assert!(e.contains("does not match"), "{e}");
    warns("print(match \"abc\"\n  [x, ..rest] -> x\n  _ -> \"text\"\nend)", "W004", "a value of type Text never matches this pattern");
    warns("x = Some(1)\nprint(match len(\"a\")\n  Some(n) -> n\n  n -> n\nend, x)", "W004", "this case can never be reached");
}

#[test]
fn question_mark_on_a_value_that_is_neither_an_option_nor_a_result() {
    finds("fn f(r)\n  v = {a: r}?\n  v\nend\nprint(f(1))", "E016", "`?` needs an Option or a Result, but got a value of type Record");
}

#[test]
fn errors_in_code_that_does_not_run_every_time_are_found_too() {
    finds("fn f(x) = if x > 0 then x else \"neg: \" - 0\nprint(f(1))", "E005", "cannot use `-` with Text and Int");
    finds("fn never_called() = len(5)", "E005", "`len` expects");
}

#[test]
fn several_mistakes_are_reported_at_once() {
    let e = finds("print(len(5))\nprint(\"a\" - 1)\nprint({a: 1}.b)", "E005", "`len` expects");
    assert_eq!(e.matches("error[").count(), 3, "{e}");
}

#[test]
fn comparisons_that_are_always_false() {
    warns("x = 1\nprint(x == \"1\")", "W006", "this comparison is always false: Int and Text are never equal");
    warns("x = len(\"ab\")\nprint(x != \"2\")", "W006", "this comparison is always true");
    warns("scores = {ada: 19}\nprint(get(scores \"ada\") == 19)", "W006", "to look inside an Option");
    warns("n = 0\nprint(n == None)", "W006", "Int and Option are never equal");
}

#[test]
fn cases_handled_twice() {
    warns(
        "x = len(\"a\")\nprint(match x\n  1 -> \"one\"\n  1 -> \"again\"\n  _ -> \"other\"\nend)",
        "W004",
        "this case already handles these values",
    );
    warns("fn f(0) = 1\nfn f(0) = 2\nfn f(_) = 3\nprint(f(0))", "W004", "this definition already accepts these arguments");
    warns("fn f([x ..]) = x\nfn f([a b]) = a + b\nfn f(_) = 0\nprint(f([1]))", "W004", "can never be used");
}

#[test]
fn ranges_in_patterns() {
    let m = |cases: &str| format!("x = len(\"abc\")\nprint(match x\n{cases}\n  _ -> \"other\"\nend)");
    // Overlapping, even only at one end.
    warns(&m("  0..10 -> \"a\"\n  10..20 -> \"b\""), "W010", "10 is also here");
    warns(&m("  0..10 -> \"a\"\n  5..20 -> \"b\""), "W010", "5..10 goes here, the first that fits");
    warns(&m("  0.0..1.5 -> \"a\"\n  1..3 -> \"b\""), "W010", "1..1.5 is also here");
    warns(&m("  0..9 -> \"a\"\n  -5..-1 | 9..12 -> \"b\""), "W010", "9 is also here");
    warns("fn f(1..5) = 1\nfn f(5..9) = 2\nfn f(_) = 3\nprint(f(5))", "W010", "5 goes here");
    // Handled by a range before, or by several together.
    warns(&m("  0..10 -> \"a\"\n  3..4 -> \"b\""), "W004", "this case already handles these values");
    warns(&m("  0..10 -> \"a\"\n  3 -> \"b\""), "W004", "this case already handles these values");
    warns(&m("  0..10 -> \"a\"\n  2.5 -> \"b\""), "W004", "this case already handles these values");
    warns(&m("  0..10 -> \"a\"\n  10..20 -> \"b\"\n  5..15 -> \"c\""), "W004", "the cases before it already handle all its numbers");
    warns(&m("  0..4 | 4.0..5 -> \"a\"\n  6 | 5.0..9 -> \"b\"\n  3..7 -> \"c\""), "W004", "handles some of these numbers");
    // 4.5 goes to no range before.
    warns(&m("  0..4 | 5 -> \"a\"\n  5.0..9 -> \"b\"\n  3..7 -> \"c\""), "W010", "3..4 is also here");
    warns("fn f(0..4) = 1\nfn f(4..9) = 2\nfn f(1..8) = 3\nfn f(_) = 4\nprint(f(1))", "W004", "this definition of `f` can never be used");
    warns("fn f(0..9) = 1\nfn f(3) = 2\nfn f(_) = 3\nprint(f(1))", "W004", "this definition already accepts these arguments");
    // Empty.
    warns(&m("  9..1 -> \"a\""), "W004", "no number goes from 9 up to 1");
    warns(&m("  0.5..-0.5 -> \"a\""), "W004", "`-0.5..0.5`");
    // A range never matches what is not a number; a match on numbers still needs `_`.
    warns("print(match \"abc\"\n  1..3 -> 1\n  _ -> 2\nend)", "W004", "a value of type Text never matches this pattern");
    warns("fn f(n) = match n\n  1..5 -> 1\nend\nprint(f(1))", "W002", "not handled: `_`");
    finds("print(match \"abc\"\n  1..3 -> 1\nend)", "E006", "no case of this `match` handles Text \"abc\"");
    // Correct programs say nothing: ranges that follow each other, with a gap, a
    // special case first, guards, a range of one number, the same numbers in
    // another position.
    quiet(&m("  0..9 -> \"a\"\n  10..19 -> \"b\"\n  -1.5..-0.5 -> \"c\"\n  -0.4..-0.1 -> \"d\""));
    quiet(&m("  5 -> \"five\"\n  1..9 -> \"digit\""));
    quiet(&m("  1..9 if x > 3 -> \"big digit\"\n  1..9 -> \"digit\""));
    quiet(&m("  3..3 -> \"three\"\n  0..2 | 4..9 -> \"digit\""));
    quiet(&m("  0..4 -> \"a\"\n  5..9 -> \"b\"\n  4.5 -> \"between\"\n  4.1..4.9 -> \"between\""));
    quiet("fn f(1..5 1) = 1\nfn f(1..5 2) = 2\nfn f(_ _) = 3\nprint(f(1 2))");
    quiet("fn f(1..5) = 1\nfn f(n) if n < 0 = 2\nfn f(_) = 3\nprint(f(1))");
    quiet("print(match [1 2]\n  [0..1, _] -> 1\n  [_, 0..5] -> 2\n  _ -> 3\nend)");
}

#[test]
fn texts_that_start_with_a_text() {
    let m = |cases: &str| format!("x = upper(\"mr x\")\nprint(match x\n{cases}\n  _ -> \"other\"\nend)");
    warns(&m("  \"MR \" + n -> n\n  \"MR X\" -> \"b\""), "W004", "this case already handles these values");
    warns(&m("  \"MR\" + _ -> \"a\"\n  \"MR \" + n -> n"), "W004", "this case already handles these values");
    warns("print(match 5\n  \"5\" + _ -> 1\n  _ -> 2\nend)", "W004", "a value of type Int never matches this pattern");
    // The rest is a Text.
    finds("fn f(\"a\" + rest) = rest - 1\nprint(f(\"ab\"))", "E005", "cannot use `-` with Text and Int");
    quiet(&m("  \"MR X\" -> \"exact\"\n  \"MR \" + n -> n\n  \"MRS \" + n -> n"));
    quiet("fn f(\"a\" + rest) = rest\nfn f(other) = other\nprint(f(\"ab\"))");
}

#[test]
fn tests_that_check_nothing() {
    let file = temp_file(
        "empty_tests.ry",
        "test \"length\" = len([1 2])\ntest \"shown\"\n  print(upper(\"total\"))\nend\ntest \"good\" = assert_eq(sum([1 2]) 3)\n",
    );
    let r = rythme(&["check", file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stderr.matches("warning[W007]").count(), 2, "{}", r.stderr);
    // These fail when something in them stops with an error.
    quiet("test \"parse\" = unwrap(parse_int(\"4\"))\ntest \"index\" = [1 2][1]\ntest \"sum\" = sum([1 2])\ntest \"read\" = len(unwrap(read_file(\"x.ry\")))\nfn double(x) = x * 2\ntest \"user\" = double(2)");
}

#[test]
fn results_of_functions_without_effect_that_are_lost() {
    warns("numbers = [1 2]\npush(numbers 4)\nprint(numbers)", "W008", "the result of `push` is lost");
    warns("numbers = [3 1]\nnumbers |> reverse\nprint(numbers)", "W008", "`reverse(x)` gives a new value");
    warns("fn f(name)\n  name |> upper\n  name\nend\nprint(f(\"a\"))", "W008", "the result of `upper` is lost");
    // The last line gives the value; effects, and conversions that may stop the program, are not lost.
    quiet("fn add(xs) = push(xs 4)\nfn f(xs)\n  print(len(xs))\n  push(xs 1)\nend\nprint(add([1]) f([2]))");
    quiet("xs = [1 2]\nxs |> map(fn(x) = print(x))\nunwrap(first(xs))\nint(\"42\")\neach(xs fn(x) = push([x] x))\nprint(sort(xs))");
    // These stop the program on a bad value: a line may call them only for that.
    quiet("x = 4\nsqrt(x)\nsum([x])\nsort([x])\nmin([x])\nprint(x)");
}

// ----- found by reviewing the checker -------------------------------------

#[test]
fn a_type_name_defined_again_keeps_the_constructors_of_both() {
    // `Option` and `Result` are part of Rythme: they cannot be defined again.
    finds("type Result = Win | Lose\nprint(Win)", "E011", "the type `Result` is part of Rythme");
    // A type of a used file defined again: its values keep their constructors.
    let lib = temp_file("lib.ry", "type Shape = Circle(r) | Square(s)\nc = Circle(2)\n");
    let main = lib.with_file_name("main.ry");
    std::fs::write(&main, "use \"lib\"\ntype Shape = Tri(a)\nprint(match c\n  Circle(r) -> r\n  _ -> 0\nend, Tri(1))\n").unwrap();
    let r = rythme(&[main.to_str().unwrap()]);
    assert_eq!(r.stdout.trim(), "2 Tri(1)", "{}", r.stderr);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
}

#[test]
fn a_call_on_the_right_of_and_or_must_give_a_bool() {
    // Even in tail position, what `f()` gives in `a and f()` must be true or false.
    finds("print(true and len(\"ab\"))", "E005", "a condition must be `true` or `false`, but this is a value of type Int");
    finds("fn describe(x) = \"small\"\nfn check(x) = x > 0 or describe(x)\nprint(check(0))", "E005", "a condition must be");
    // When what it gives is not known, it is checked while running.
    quiet("fn both(a f) = a and f()\nprint(both(true fn() = true) both(false fn() = 5))");
}

#[test]
fn values_of_one_type_are_ordered_by_constructor() {
    quiet("print(None < Some(0) sort([Some(2) None]) max([None Some(3)]) sort([Err(1) Ok(2)]) Ok(5) < Err(1))");
    quiet("type Size = Small | Medium | Large\nfn biggest(xs) = max(xs)\nprint(Small < Large sort([Large Small]) biggest([Medium Small]))");
    quiet("print(1 < 1.5 9007199254740993 > 9007199254740992.0 [1.0] < [1 2] min(2 1.5))");
}

#[test]
fn functions_that_are_never_called_are_not_checked_against_their_caller() {
    quiet("print(map(None fn(a b) = a) filter([] fn(x) = 1) fold([] 0 fn(x) = x))");
    finds("print(map(Some(1) fn(a b) = a))", "E004", "`map` gives 1 argument(s) to this function, but it takes 2");
}

#[test]
fn a_value_hiding_a_built_in_is_the_built_in_until_its_line_runs() {
    let r = rythme(&[
        "-e",
        "fn label(x) = text(x)\na = label(1)\ntext = \"hello\"\nfn c() = [1 2] |> len\nb = c()\nlen = 3\nprint(a b text len)",
    ]);
    assert_eq!(r.stdout.trim(), "1 2 hello 3", "{}", r.stderr);
    assert!(!r.stderr.contains("error"), "{}", r.stderr);
}

#[test]
fn a_record_that_may_have_more_fields_may_hold_the_function_called() {
    quiet("fn f(x) = x\nr = put({a: 1} \"f\" fn(x) = x + 1)\nprint(r.f(1) f(2))");
}

/// Runs lines in the interactive mode; returns everything it printed.
fn repl(input: &str) -> String {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(format!("{input}:quit\n").as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn the_interactive_mode_keeps_what_old_definitions_made() {
    // The old `Circle` still works after its type is defined again.
    let out = repl("type Shape = Circle(r)\ntype Shape = Square(s)\nmatch Circle(2)\n  Circle(r) -> r\nend\n");
    assert!(out.contains("\n2\n") && !out.contains("error") && !out.contains("warning"), "{out}");
    // `pi` defined again is what it now holds.
    let out = repl("pi = \"x\"\npi + \"a\"\n");
    assert!(out.contains("\"xa\"") && !out.contains("error"), "{out}");
}

#[test]
fn constructors_defined_again_in_the_interactive_mode_belong_to_their_last_type() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    for _ in 0..5 {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .env("HOME", std::env::temp_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"type A = X(v)\ntype B = X(v) | Y\nX(1) == Y\n:quit\n").unwrap();
        let out = child.wait_with_output().unwrap();
        let all = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
        assert!(all.contains("false") && !all.contains("W006"), "{all}");
    }
}

#[test]
fn assertions_that_can_never_pass() {
    let e = finds("test \"parse\" = assert_eq(parse_int(\"3\") 3)", "E015", "this assertion always fails: Result and Int are never equal");
    assert!(e.contains("Ok(3)"), "{e}");
    finds("test \"t\" = assert_eq(len(\"ab\") \"2\")", "E015", "Int and Text are never equal");
    quiet("test \"numbers\" = assert_eq(1 1.0)\ntest \"same\" = assert_eq(parse_int(\"3\") Ok(3))\nfn f(x) = x\ntest \"any\" = assert_eq(f(1) 1)");
}

#[test]
fn functions_shown_instead_of_their_value() {
    warns("fn greeting() = \"hello\"\nprint(\"{greeting}!\")", "W009", "call it: `greeting()`");
    warns("print(len)", "W009", "this shows a function, not a value");
    quiet("fn greeting() = \"hello\"\nprint(\"{greeting()}!\" greeting())\nhelp(greeting)");
}

#[test]
fn every_new_code_is_explained_in_both_languages() {
    for code in ["W006", "W007", "W008", "W009"] {
        let r = rythme(&["explain", code]);
        assert!(r.stdout.starts_with(code), "{code}");
        let r = common::rythme_lang("fr", &["explain", code]);
        assert!(r.stdout.starts_with(code), "{code} (fr)");
    }
    let r = common::rythme_lang("fr", &["-e", "print(\"âge : \" - len(\"ab\"))"]);
    assert!(r.stderr.contains("impossible d'utiliser `-` avec Text et Int"), "{}", r.stderr);
    let r = common::rythme_lang("fr", &["-e", "x = 1\nprint(x == \"1\")"]);
    assert!(r.stderr.contains("cette comparaison est toujours fausse"), "{}", r.stderr);
}

// ----- correct programs that look like mistakes ----------------------------

#[test]
fn names_that_hide_others_have_their_own_type() {
    quiet("x = 5\nfn shout(x) = upper(x) + \"!\"\nprint(shout(\"hey\") x + 1)");
    quiet("x = 5\ny = do\n  inner = \"inner\"\n  inner + \"!\"\nend\nprint(y x * 2)");
    // A name that changes may hold values of several types, one after the other.
    quiet("x = 5\nprint(x * 2)\nx = \"text\"\nprint(upper(x))");
    quiet("x = 5\ny = do\n  x = \"inner\"\n  x + \"!\"\nend\nprint(y upper(x))");
    quiet("fn f(n)\n  n = text(n)\n  n + \"!\"\nend\nprint(f(5))");
    quiet("fn f(xs)\n  r = None\n  for x in xs do r = Some(x)\n  r\nend\nprint(unwrap_or(f([1 2]) 0) + 1)");
    quiet("x = 1\nif true then\n  x = 2\nend\nwhile x < 5 do x += 1\nprint(x)");
    quiet("fn f(n)\n  if n > 3 then return \"big\"\n  n\nend\nprint(f(1) + 1 f(5) + \"!\")");
    quiet("fn f()\n  len = fn(t) = 0\n  len(5)\nend\nprint(f())");
    quiet("fn f(len) = len(3)\nprint(f(fn(n) = n + 1))");
    // A function of the program that hides a built-in one is not checked like it.
    let r = rythme(&["-e", "fn upper(n) = n * 2\nprint(upper(21) (3 |> upper))"]);
    assert_eq!(r.stdout.trim(), "42 6", "{}", r.stderr);
    assert!(r.stderr.contains("W003") && !r.stderr.contains("error"), "{}", r.stderr);
}

#[test]
fn parameters_and_closures_stay_unknown() {
    quiet("fn id(x) = x\nprint(id(1) + 1 id(\"a\") + \"b\" id([1]) + [2])");
    quiet("fn adder(n) = fn(v) = v + n\nadd = adder(2)\nprint(add(40) adder(\"a\")(\"b\"))");
    quiet("fn describe(v) = if type_of(v) == \"Int\" then v + 1 else v\nprint(describe(1) describe(\"a\"))");
    quiet("fn first_or(xs d) = unwrap_or(first(xs) d)\nprint(first_or([1] 0) + 1 first_or([] \"x\") + \"y\")");
}

#[test]
fn recursive_functions_get_their_types() {
    quiet("fn fact(0) = 1\nfn fact(n) = n * fact(n - 1)\nprint(fact(5) + 0.5)");
    quiet("fn even(0) = true\nfn even(n) = odd(n - 1)\nfn odd(0) = false\nfn odd(n) = even(n - 1)\nprint(even(10) and odd(3))");
    quiet("fn countdown(0 acc) = acc\nfn countdown(n acc) = countdown(n - 1 acc + 1)\nprint(countdown(10 0) + 1)");
    quiet("fn wrap(0) = []\nfn wrap(n) = [wrap(n - 1)]\nprint(wrap(3) len(wrap(2)))");
    finds("fn fact(0) = 1\nfn fact(n) = n * fact(n - 1)\nprint(fact(3) - \"!\")", "E005", "cannot use `-` with Int/Float and Text");
}

#[test]
fn calls_that_always_fail_from_what_functions_do_with_their_parameters() {
    let e = finds("fn area(side) = side * side\nprint(area(\"big\"))", "E005", "cannot use `*` with Text and Text");
    assert!(e.contains("`area` stops with this error, every time") && e.contains("it must be of type `Int` or `Float`"), "{e}");
    finds("fn shout(t) = upper(t) + \"!\"\nprint(shout(5))", "E005", "`upper` expects a text as argument 1, but got Int 5");
    finds("fn shout(t) = t |> upper\nprint(shout(5))", "E005", "`upper` expects a text as argument 1, but got Int 5");
    finds("fn double(x) = x * 2\nfn quad(x) = double(double(x))\nprint(quad(\"a\"))", "E005", "cannot use `*` with Text and Int");
    finds("fn name_of(p) = p.name\nprint(name_of(3))", "E010", "Int 3 has no fields");
    // Method style: `t.upper` calls `upper(t)` when `t` has no such field.
    quiet("fn shout(t) = t.upper + \"!\"\nprint(shout(\"hi\") shout({upper: \"HO\"}))");
    finds("fn shout(t) = t |> upper\nprint(shout(3))", "E005", "`upper` expects a text as argument 1, but got Int 3");
    finds("fn total(xs) = xs |> sum(fn(x) = x * 2)\nprint(total(\"abc\"))", "E005", "`sum` expects a list as argument 1");
    // Symbols in patterns: the parameter must be one.
    finds("fn name(:ok) = \"fine\"\nfn name(:error) = \"bad\"\nprint(name(1))", "E006", "name(1)");
    quiet("fn name(:ok) = \"fine\"\nfn name(_) = \"bad\"\nprint(name(:ok) name(1) ([10 ** 20] |> sum(fn(x) = x * 2)))");
    finds("fn twice(f x) = f(f(x))\nprint(twice(3 4))", "E009", "`f` is not a function");
    finds("fn count([]) = 0\nfn count([_ ..rest]) = 1 + count(rest)\nfn size(xs) = count(xs)\nprint(size(\"ab\"))", "E006", "count");
    finds("fn sign(n) if n < 0 = -1\nfn sign(_) = 1\nprint(sign(\"a\"))", "E005", "cannot use `<` with Text and Int");
    finds("fn main()\n  fn half(n) = n / 2\n  print(half(\"x\"))\nend\nmain()", "E005", "cannot use `/` with Text and Int");
    finds(
        "fn label(c) = if c then \"yes\" else \"no\"\nprint(label(0))",
        "E005",
        "a condition must be `true` or `false`, but this is Int 0",
    );
    finds("fn total(xs) = fold(xs 0 fn(a b) = a + b)\nprint(total(\"abc\"))", "E005", "`fold` expects a list");
}

#[test]
fn calls_that_may_work_are_not_reported() {
    // Polymorphic functions, and functions never called.
    quiet("fn twice(x) = x + x\nfn area(side) = side * side\nprint(twice(1) twice(\"a\") twice([1]))");
    quiet("fn apply(f x) = f(x)\nprint(apply(len \"ab\") apply(fn(v) = v * 2 3) apply(Some 1))");
    // Recursion, and definitions by pattern.
    quiet(
        "fn size([]) = 0\nfn size([_ ..r]) = 1 + size(r)\nfn sum_to(0) = 0\nfn sum_to(n) = n + sum_to(n - 1)\nprint(size([1 2]) sum_to(3))",
    );
    quiet("fn describe(0) = \"zero\"\nfn describe(\"\") = \"empty\"\nfn describe(x) = \"other\"\nprint(describe(true) describe([1]))");
    quiet("fn first_or([x ..] _) = x * 2\nfn first_or(_ d) = d\nprint(first_or(\"ab\" 0) first_or([1] 0))");
    // Guards: a definition after a guard runs when the guard is false.
    quiet("fn sign(n) if n < 0 = \"neg\"\nfn sign(n) if n > 0 = \"pos\"\nfn sign(_) = \"zero\"\nprint(sign(1) sign(0))");
    quiet("fn f([x ..]) if x > 0 = x\nfn f(_) = 0\nprint(f(\"text\") f([2]))");
    // A way that leaves early: `?`, `and`, `or`, `if`, `match`.
    quiet("fn f(o x)\n  v = o?\n  Some(v + x)\nend\nprint(f(None \"a\"))");
    quiet("fn f(ok x) = ok and x > 0\nfn g(ok x) = ok or len(x) > 0\nprint(f(false \"a\") g(true 5))");
    quiet("fn f(c x) = if c then x * 2 else 0\nprint(f(false \"a\"))");
    quiet("fn f(v) = match v\n  [a, ..] -> a + 1\n  _ -> 0\nend\nprint(f(\"text\") f([1]))");
    // The program may end without an error before the operation.
    quiet("fn finish(code rest)\n  exit(code)\n  rest * 2\nend\nfinish(0 \"a\")");
    quiet("fn bye() = exit(0)\nfn f(x)\n  bye()\n  x * 2\nend\nf(\"a\")");
    quiet("fn f(x)\n  each([1] fn(v) = exit(0))\n  x * 2\nend\nf(\"a\")");
    quiet("fn f(g x)\n  g()\n  x * 2\nend\nf(fn() = exit(0) \"a\")");
    // Fields: records, and values built with a constructor that has them.
    quiet("type Circle = Circle(radius)\nfn r(c) = c.radius\nfn v(o) = o.value\nprint(r(Circle(2)) r({radius: 3}) v(Some(1)))");
    quiet("fn call_it(r) = r.go(1)\nprint(call_it({go: fn(v) = v + 1}))");
    // `[...]` on a dict, with a key of any kind.
    quiet("fn by_name(d) = d[\"k\"]\nfn by_number(d) = d[1]\nfn by_symbol(d) = d[:a]\nprint(by_name({k: 1}) by_name(dict([[\"k\" 2]])) by_number(dict([[1 3]])) by_symbol(dict([[:a 4]])))");
}

/// The programs of the repository (examples, benchmarks, exercises and
/// their solutions) all work: no call of theirs is said to always fail.
#[test]
fn no_call_of_the_programs_of_the_repository_is_said_to_always_fail() {
    fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files(&path, out);
            } else if path.extension().is_some_and(|e| e == "ry") {
                out.push(path);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for dir in ["examples", "bench", "docs/exercises"] {
        files(&root.join(dir), &mut found);
    }
    assert!(found.len() > 100, "only {} files", found.len());
    for path in found {
        let r = rythme(&["check", path.to_str().unwrap()]);
        assert!(!r.stderr.contains("every time"), "{}:\n{}", path.display(), r.stderr);
    }
}

#[test]
fn records_and_their_updates() {
    quiet("ada = {name: \"Ada\"}\nolder = {..ada, born: 1815}\nprint(older.born + 1 older.name)");
    quiet("fn with_age(r) = {..r, age: 36}\nprint(with_age({}).age with_age({name: 1}).name)");
    quiet("p = put({name: \"Ada\"} \"city\" \"London\")\nprint(p.city p.name)");
    quiet("r = {double: fn(x) = x * 2, sum: fn(a b) = a + b}\nprint(r.double(21) r.sum(1 2) 21 |> r.double)");
    quiet("g = group_by([1 2 3] fn(x) = if is_even(x) then \"even\" else \"odd\")\nprint(g.even g.odd)");
    quiet("rs = [{a: 1} {a: 2 b: 3}]\nprint(map(rs fn(r) = r.a) get(rs[1] \"b\"))");
}

#[test]
fn values_whose_kind_varies_are_not_reported() {
    quiet("x = if len(\"ab\") > 1 then 1 else \"one\"\nprint(if type_of(x) == \"Int\" then x + 1 else x + \"!\")");
    quiet("mixed = [1 \"a\" true]\nprint(map(mixed fn(m) = type_of(m)))");
    quiet("fn show(v) = match v\n  [a, ..] -> \"list {a}\"\n  \"\" -> \"empty\"\n  n -> \"{n}\"\nend\nprint(show([1]) show(\"\") show(3))");
    quiet("print(1 == 1.0 2 < 2.5 \"a\" < \"b\" [1 2] < [1 3] Some(1) == None 1 == \"1\")");
}

#[test]
fn options_results_and_question_marks() {
    quiet("fn add(a b)\n  x = parse_int(a)?\n  y = parse_int(b)?\n  Ok(x + y)\nend\nprint(add(\"1\" \"2\") unwrap_or(add(\"x\" \"2\") 0) + 1)");
    quiet("o = get({a: 1} \"a\")\nprint(o == Some(1) o != None is_some(o) map(o fn(v) = v + 1))");
    quiet("print(match first([1 2])\n  Some(v) -> v + 1\n  None -> 0\nend)");
    quiet("fn g(x) if parse_int(x)? > 0 = Ok(\"pos\")\nfn g(_) = Ok(\"other\")\nprint(g(\"5\"))");
}

#[test]
fn single_constructor_types_and_unit() {
    quiet("type P = P(a b)\nfn first_of(P(a _)) = a\nfn first_of(_) = 0\nprint(first_of(P(1 2)) first_of(7))");
    quiet("type P = P(a b)\nprint(match P(1 2)\n  P(a b) -> a + b\nend)");
    warns("print(match ()\n  () -> 0\n  _ -> 1\nend)", "W004", "this case already handles everything");
}

#[test]
fn values_of_used_files_are_known_but_not_what_their_functions_give() {
    let dir = temp_file("lib.ry", "fn triple(x) = x * 3\norigin = {x: 0 y: 0}\nfn upper(t) = t\nloud = fn(t) = text(t)\n");
    let dir = dir.parent().unwrap();
    // `text` is defined again by the program: `loud` then gives what it gives.
    let main = "use \"lib.ry\"\nfn text(n) = n\nprint(triple(2) upper(3) loud(5) + 1 origin.x + origin.y)\n";
    std::fs::write(dir.join("main.ry"), main).unwrap();
    let r = rythme(&[dir.join("main.ry").to_str().unwrap()]);
    assert_eq!(r.stdout.trim(), "6 3 6 0", "{}", r.stderr);
    assert!(!r.stderr.contains("error"), "{}", r.stderr);
    std::fs::write(dir.join("main.ry"), "use \"lib.ry\"\nprint(origin.z)\n").unwrap();
    let r = rythme(&["check", dir.join("main.ry").to_str().unwrap()]);
    assert!(r.stderr.contains("error[E010]: this record has no field `z`"), "{}", r.stderr);
}

#[test]
fn the_interactive_mode_knows_values_can_be_defined_again() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // In the loaded file, `x` is still 5 on the first line: the new definition comes after.
    let file = temp_file("redefine.ry", "print(x + 1)\nx = \"a\"\nprint(x + \"b\")\n");
    let input = format!("x = 5\n:load {}\nx - 1\n:quit\n", file.display());
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("6\nab\n"), "{stdout}{stderr}");
    assert_eq!((stdout.matches("error[").count(), stderr.matches("error[").count()), (0, 1), "{stdout}{stderr}");
}

/// In one input of the REPL (or a file given to `:load`), a function defined
/// again replaces the first definition: what the first one needs says nothing.
#[test]
fn the_interactive_mode_checks_the_last_definition_of_a_function() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("HOME", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let file = temp_file("again.ry", "fn k(\"a\") = 1\nx = 2\nfn k(_) = 0\nprint(k(5) k(\"a\"))\n");
    let input = format!(":load {}\nfn m(\"a\") = 1; y = 2; fn m(_) = 0; m(7)\n:quit\n", file.display());
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stdout.contains("0 0\n") && stdout.contains("loaded\n0\n"), "{stdout}{stderr}");
    assert!(!stdout.contains("error[") && !stderr.contains("error["), "{stdout}{stderr}");
}

#[test]
fn a_name_of_its_own_is_not_the_one_of_outside() {
    // Only the value that reads the outer `x` looks like a change of it.
    quiet("x = 10\nfn double_all(xs)\n  x = map(xs fn(x) = x * 2)\n  x\nend\nprint(double_all([1 2]) x)");
    quiet("x = 10\nfn first_or(xs)\n  x = match xs\n    [x ..] -> x\n    [] -> 0\n  end\n  x\nend\nprint(first_or([1 2]) x)");
    quiet("n = 5\nfn size(xs)\n  n = do\n    n = len(xs)\n    n * 2\n  end\n  n\nend\nprint(size([1 2]) n)");
    quiet("down = 5\nfn f()\n  down = fn(n) = if n == 0 then \"end\" else down(n - 1)\n  down(3)\nend\nprint(f() down)");
    quiet("total = 10\nfn f(cart)\n  total = cart.total()\n  total + 1\nend\nprint(f({total: fn() = 5}) total)");
    finds("x = 10\nfn f(xs)\n  x = map(xs fn(y) = y + x)\n  x\nend\nprint(f([1]))", "E011", "outside of this function");
    finds(
        "x = 10\nfn f(xs)\n  x = match xs\n    [y ..] -> x + y\n    [] -> 0\n  end\n  x\nend\nprint(f([1]))",
        "E011",
        "outside of this function",
    );
}

#[test]
fn what_return_gives_counts() {
    quiet("test \"t\"\n  if 2 > 1 then return false\n  ()\nend");
    quiet("test \"t\"\n  n = 3\n  if n > 2 then return Err(\"too big\")\n  ()\nend");
    warns("test \"t\"\n  if 2 > 1 then return\n  ()\nend", "W007", "never fail");
    let shown =
        finds("fn bad(n: Int) -> Int\n  if n < 0 then return \"neg\"\n  n\nend\nprint(bad(-1))", "E027", "but gives a value of type Text");
    assert!(shown.contains(":3:24") && !shown.contains("`?`"), "{shown}");
    finds("fn bad(n: Int) -> Int\n  parse_int(\"{n}\")? + 1\nend\nprint(bad(1))", "E027", "its `?` may give back");
}

#[test]
fn the_last_line_of_a_loop_does_something() {
    warns("out = []\nfor x in [1 2] do push(out x)\nprint(out)", "W008", "out = push(out x)");
    warns("out = []\nn = 0\nwhile n < 2 do\n  n += 1\n  push(out n)\nend\nprint(out)", "W008", "out = push(out n)");
    warns("evens = []\nfor x in 1..4 do\n  if x % 2 == 0 then push(evens x)\nend\nprint(evens)", "W008", "evens = push(evens x)");
    warns(
        "xs = []\nfor x in [1 2] do\n  match x\n    1 -> push(xs x)\n    _ -> print(x)\n  end\nend\nprint(xs)",
        "W008",
        "xs = push(xs x)",
    );
    quiet("fn keep(xs x) = if x > 1 then push(xs x) else xs\nprint(keep([] 2))");
    finds("total = 0\nfor x in [1 2] do total + x\nprint(total)", "E024", "does nothing with it");
    quiet("total = 0\nfor x in [Some(1) None] do\n  match x\n    Some(n) -> total += n\n    None -> ()\n  end\nend\nprint(total)");
    quiet("for _ in [1 2] do ()");
    // The help does not propose what a function cannot do.
    warns("items = []\nfn add(x)\n  push(items x)\n  x\nend\nprint(add(1))", "W008", "`new = push(list x)`");
}

/// The errors of a program (no line runs), in a language.
#[track_caller]
fn errors(lang: &str, code: &str) -> String {
    let file = temp_file("names.ry", code);
    let r = rythme_lang(lang, &["check", file.to_str().unwrap()]);
    assert_eq!(r.code, 1, "code:\n{code}\n{}", r.stderr);
    r.stderr
}

#[test]
fn a_text_without_its_quotes() {
    for (code, word) in [
        ("print(Zoe)", "Zoe"),
        ("print(zoé)", "zoé"),
        ("print(bonjour)", "bonjour"),
        ("mot = kayak\nprint(mot)", "kayak"),
        ("r = input()\nif r == oui then print(1)", "oui"),
        ("r = input()\nif r == o then print(1)", "o"),
        ("print(\"Bonjour \" + Zoe)", "Zoe"),
        // Not `char`, `trim`, `Some` or `sum`, which nothing calls.
        ("print(chat)", "chat"),
        ("print(prix)", "prix"),
        ("print(Rome)", "Rome"),
        ("print(somme)", "somme"),
        ("print(MAX)", "MAX"),
    ] {
        let e = errors("en", code);
        assert!(e.contains(&format!("= help: if it is a text, write it between quotes: `\"{word}\"`\n")), "{code}\n{e}");
        assert!(!e.contains("define a type") && !e.contains("did you mean"), "{code}\n{e}");
    }
    let e = errors("fr", "print(Zoé)");
    assert!(e.contains("= aide: si c'est un texte, écrivez-le entre guillemets : `\"Zoé\"`\n"), "{e}");
    // Close to a function by more than chance: both.
    let e = errors("en", "print(pritn)");
    assert!(e.contains("did you mean `print`?") && e.contains("between quotes: `\"pritn\"`"), "{e}");
    assert!(errors("en", "fn twice(f) = f(1)\nprint(twice(revrese))").contains("did you mean `reverse`?"));
    // Where no text can be, or for a name that is no word: only the definition.
    for code in [
        "print(x)",
        "print(3 * tax)",
        "for n in numbers do print(n) end",
        "if ready then print(1)",
        "print(total_price)",
        "print(\"Hello {friend}\")",
        "print(1 + tax)",
        "print(friend(1))",
        "print(friend.age)",
    ] {
        let e = errors("en", code);
        assert!(!e.contains("between quotes") && e.contains("define it before using it"), "{code}\n{e}");
    }
    let e = errors("en", "print(Zoe(1))");
    assert!(e.contains("`type Name = Zoe(field) | Other`") && !e.contains("between quotes"), "{e}");
}

#[test]
fn names_with_other_capitals() {
    for (code, name) in [
        ("Print(\"end\")", "print"),
        ("PRINT(\"end\")", "print"),
        ("prénom = \"Zoé\"\nprint(Prénom)", "prénom"),
        ("fn somme(a b) = a + b\nprint(Somme(1 2))", "somme"),
        ("type Shape = Triangle(r)\nprint(triangle(2))", "Triangle"),
        ("print(TRUE)", "true"),
        ("fn f(x) = match x\n  SOME(n) -> n\n  _ -> 0\nend\nprint(f(None))", "Some"),
    ] {
        let e = errors("en", code);
        assert!(e.contains(&format!("= help: did you mean `{name}`? (capital and small letters are different)\n")), "{code}\n{e}");
    }
    let e = errors("fr", "Print(\"fin\")");
    assert!(e.contains("= aide: vouliez-vous dire `print` ? (majuscules et minuscules sont différentes)\n"), "{e}");
    // In JavaScript, `Map()` is a dict.
    assert!(errors("en", "print(Map())").contains("in Rythme, this is called `dict`"));
    assert!(errors("en", "print(String(3))").contains("in Rythme, this is called `text`"));
}

#[test]
fn a_value_named_in_capitals() {
    let e = errors("en", "MAX_SIZE = 3\nfn f() = MAX_SIZE\nprint(MAX_SIZE f())");
    assert!(e.contains("error[E003]: `MAX_SIZE` cannot name a value: it starts with a capital letter"), "{e}");
    assert!(e.contains("= help: a name for a value starts with a small letter: `max_size = 3` (capitals"), "{e}");
    assert_eq!(e.matches("error[").count(), 1, "said once: {e}");
    let e = errors("fr", "fn f()\n  Total = 5\n  Total * 2\nend\nprint(f())");
    assert!(e.contains("un nom de valeur commence par une minuscule : `total = 5`") && e.matches("erreur[").count() == 1, "{e}");
    // `max` is a function of Rythme, `end` one of its words.
    assert!(errors("en", "MAX = 5\nprint(MAX)").contains("`max_value = 5`"));
    assert!(errors("en", "END = 5").contains("`end_value = 5`"));
    // A pattern with fields is one.
    assert!(errors("en", "Foo(x) = 3\nprint(x)").contains("constructors are defined with `type`"));
    quiet("type Box = Box(n)\nBox(x) = Box(3)\nprint(x)\n");
}

#[test]
fn names_of_other_languages_and_everyday_words() {
    for (code, help) in [
        ("x = demander(\"?\")", "in Rythme, this is called `input`"),
        ("x = saisir(\"?\")", "in Rythme, this is called `input`"),
        ("affiche(1)", "in Rythme, this is called `print`"),
        ("x = entier(\"3\")", "in Rythme, this is called `int`"),
        ("x = arrondir(3.2)", "in Rythme, this is called `round`"),
        ("x = vrai", "in Rythme, write `true`"),
        ("x = Faux", "in Rythme, write `false`"),
        ("x = flase", "did you mean `false`?"),
        ("d = date(2026, 12, 25)", "a date is a record: `{year: 2026 month: 12 day: 25}`"),
        ("print(datetime.now())", "a date is a record:"),
        ("print(JSON.parse(\"[1]\"))", "write `parse_json(text)` to read JSON"),
        ("print(Object.keys({a: 1}))", "write `keys(x)`"),
        ("print(Promise.all([1]))", "`await_all(tasks)`"),
        ("print([1 2].map(async fn(x) = x))", "`async fn` needs a name"),
        ("x = fetch(\"https://a.b\")", "write `http_get(url)`"),
        ("print(os.path.join(\"a\" \"b\"))", "define it before using it"),
    ] {
        let e = errors("en", code);
        assert!(e.contains(help), "{code}\n{e}");
        // Only the unknown name: not what follows from it.
        assert_eq!(e.matches("error[").count() + e.matches("warning[").count(), 1, "{code}\n{e}");
    }
    // `total` has no value yet: not `total` itself.
    assert!(!errors("en", "total = total(3)").contains("did you mean"));
    // Far from every name.
    for code in ["triple(3)", "nombre(3)", "fois(3)", "pour(3)", "prenom(1)"] {
        assert!(!errors("en", code).contains("did you mean"), "{code}");
    }
    warns("x = \"a1\"\nif false then print(x.match(\"1\"))", "W005", "use `find_first(text pattern)`");
}

#[test]
fn names_of_a_loop_after_it() {
    let e = errors("en", "for i in 1..3 do\n  print(i)\nend\nprint(i)");
    assert!(e.contains("a name of this loop only") && e.contains("like `last_i = 0`,") && e.contains("`last_i = i` in the loop"), "{e}");
    let e = errors("fr", "for mot in [\"a\"] do\n  print(mot)\nend\nprint(mot)");
    assert!(e.contains("un nom de cette boucle seulement") && e.contains("comme `dernier_mot = \"\"`,"), "{e}");
    quiet("for i in 1..2 do print(i) end\nfor i in 1..2 do print(i) end\ni = 3\nprint(i)\n");
}

#[test]
fn a_built_in_name_given_in_a_loop() {
    let code = "for x in [4 9 6] do\n  max = x\nend\nprint(max)";
    warns(code, "W009", "after the block, `max` is the built-in function again");
    let r = rythme(&["-e", code]);
    assert!(r.stderr.contains("\n        my_max = ...\n") || r.stderr.contains("my_max = ..."), "{}", r.stderr);
    assert!(!r.stderr.contains("W001") && !r.stderr.contains("call it"), "{}", r.stderr);
    let e = finds(
        "for x in [4 9 6] do\n  count += 1\nend",
        "E005",
        "`count` is a built-in function: first give a value to a name of your own, like",
    );
    assert!(e.contains("my_count = 0"), "{e}");
    // Without such a name, the function itself.
    warns("print(max)", "W009", "to show what it gives, call it: `max(...)`");
}

#[test]
fn breaks_in_a_loop() {
    quiet("for x in 1..9 do\n  if x == 2 then continue\n  match x\n    4 -> break\n    _ -> print(x)\n  end\nend\nn = 0\nwhile true do\n  n += 1\n  if n > 3 then break\nend\nprint(n)\n");
    quiet("break = 1\ncontinue = 2\nfor x in [1] do print(x + break + continue)\n");
    finds("each([1 2] fn(x)\n  if x > 1 then break\n  print(x)\nend)", "E016", "cannot stop it: use a loop, which `break` leaves");
    finds("if true then continue", "E016", "`continue` can only be used in a loop");
    finds("fn f(x)\n  if x > 1 then break\n  x\nend\nprint(f(1))", "E016", "to leave the function, use `return`");
}

#[test]
fn parts_that_get_a_new_value() {
    quiet("p = {x: 1 at: [1 2]}\np.x = 2\np.at[-1] *= 3\nd = dict([[\"a\" 1]])\nd[\"b\"] = 2\nd[\"a\"] += 1\nprint(p d)\n");
    quiet("fn first_to(xs v)\n  xs[0] = v\n  xs\nend\nprint(first_to([1 2] \"a\"))\n");
    // (What is known of a name that changes refuses nothing before it runs.)
    quiet("s = \"abc\"\nif false then s[0] = \"b\"\nprint(s)\n");
    finds("p = {x: 1}\np.x = [1] * 2", "E005", "`*`");
    finds("xs = [1]\nfn f()\n  xs[0] = 2\nend\nf()", "E011", "`xs`");
}

#[test]
fn default_values_of_parameters() {
    quiet("fn f(a b = a + 1 c: Int = 2) = a + b + c\nprint(f(1) f(1 2) f(1 2 3) 5 |> f(1))\n");
    finds("fn f(a b = 1) = a + b\nprint(f())", "E004", "`f` takes 1 or 2 arguments, but 0 were given");
    finds("fn f(a b = 1) = a + b\nprint(f(1 2 3))", "E004", "but 3 were given");
    finds("fn f(a b: Int = \"x\") = a + b\nprint(f(1))", "E027", "not `Int`");
}
