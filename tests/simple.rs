//! What Rythme 3.0.1 made simpler: an `if` without `else`, an `if` on several
//! lines closed by `end`, a text and a number joined by `+`, and the course of
//! `rythme learn`.

mod common;

use common::{fails, ok, rythme, rythme_lang};

fn fmt(code: &str) -> String {
    rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)))
}

#[test]
fn an_if_that_does_something_needs_no_else() {
    ok("x = 5\nif x > 2 then print(\"big\")\nif x > 9 then print(\"huge\")\nprint(\"end\")", "big\nend");
    ok("fn show(x) = if x > 2 then print(x)\nshow(1)\nshow(3)", "3");
    ok("for i in 1..4 do if i > 2 then print(i) end", "3\n4");
    ok("for x in 1..5 do\n  if x > 4 then print(\"a\")\n  else if x > 3 then print(\"b\")\nend", "b\na");
    ok("match 3\n  3 -> if true then print(\"three\")\n  _ -> ()\nend", "three");
    // It gives `()` when there is nothing to do.
    ok("fn f(x) = if x > 0 then print(x)\nprint(f(0))", "()");
    // The last call of a branch is still a tail call.
    ok("fn down(n)\n  if n > 0 then down(n - 1)\nend\ndown(200000)\nprint(\"done\")", "done");
}

#[test]
fn an_if_whose_value_is_used_needs_its_else() {
    for code in
        ["x = if true then 5\nprint(x)", "print(if true then 5)", "xs = [(if true then 5)]\nprint(xs)", "print(\"{if true then 5}\")"]
    {
        let r = fails(code, "E019");
        assert!(r.stderr.contains("its value is used: it needs both cases"), "{code}\n{}", r.stderr);
    }
    // The last line of a function, or a line that only computes.
    for code in ["fn f(x)\n  if x > 0 then \"yes\"\nend\nprint(f(1))", "print([1].map(fn(x) = if x > 0 then x * 2))"] {
        let r = fails(code, "E019");
        assert!(r.stderr.contains("this value is only given in one case"), "{code}\n{}", r.stderr);
    }
    let r = fails("x = 1\nif x > 2 then\n  print(1)\nelif x > 1 then\n  print(2)\nend", "E019");
    assert!(r.stderr.contains("write `else if`"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "x = if true then 5"]);
    assert!(r.stderr.contains("sa valeur est utilisée : il lui faut les deux cas"), "{}", r.stderr);
}

#[test]
fn an_if_on_several_lines_is_closed_by_end() {
    ok("if 1 < 2 then\n  a = 1\n  print(a)\n  print(\"b\")\nend\nprint(\"c\")", "1\nb\nc");
    let sign = "fn sign(x)\n  if x > 0 then\n    print(\"p\")\n    1\n  else if x == 0 then\n    0\n  else\n    print(\"n\")\n    -1\n  end\nend\nprint(sign(3) sign(0) sign(-3))";
    ok(sign, "p\nn\n1 0 -1");
    ok("x = if true then\n  a = 1\n  a + 1\nelse\n  0\nend\nprint(x)", "2");
    ok("print([1 2 3].map(fn(x)\n  if x > 1 then\n    y = x * 2\n    y\n  else\n    0\n  end\nend))", "[0 4 6]");
    // On one line too, whatever is around it.
    ok("if true then print(1) end\nfor i in 1..2 do if i > 1 then print(i) end end", "1\n2");
    // An `else` belongs to the `if` it is aligned with.
    ok("fn f(a b)\n  if a then\n    if b then print(\"ab\")\n  else\n    print(\"no a\")\n  end\nend\nf(true true)\nf(true false)\nf(false true)", "ab\nno a");
    // Without indentation, every `if` on several lines has its `end`.
    ok("if 1 > 0 then\nprint(\"a\")\nif 1 > 2 then\nprint(\"b\")\nelse\nprint(\"c\")\nend\nend\nprint(\"d\")", "a\nc\nd");
    let r = fails("if true then\n  print(1)", "E020");
    assert!(r.stderr.contains("missing `end` to close this `if`"), "{}", r.stderr);
    // The error is the one of the code as it is meant.
    let r = fails("if true then\n  print(1)\n  prnt(2)\nend", "E003");
    assert!(r.stderr.contains("<code>:3:3"), "{}", r.stderr);
}

/// What Rythme 3.0 accepted keeps its meaning: an `if` on several lines
/// without `end`, alone or next to the new form.
#[test]
fn an_if_on_several_lines_without_end_still_works() {
    let old = "fn f(x)\n  if x > 0 then\n    \"p\"\n  else\n    \"n\"\nend\nprint(f(1) f(-1))";
    ok(old, "p n");
    ok("fn f(x) = do\nif x > 0 then\n\"p\"\nelse\n\"n\"\nend\nprint(f(1) f(-1))", "p n");
    ok(&format!("{old}\nif true then\n  print(1)\n  print(2)\nend"), "p n\n1\n2");
    // `else do ... end`: this `end` closes the `do`.
    let old = "fn g(x)\n  if x then\n    1\n  else do\n    y = 2\n    y\n  end\nend\nprint(g(true) g(false))";
    ok(old, "1 2");
    ok(&format!("{old}\nif true then\n  print(1)\nend"), "1 2\n1");
}

#[test]
fn the_formatter_writes_the_new_ifs() {
    assert_eq!(fmt("if a then\nprint(1)\nprint(2)\nend\n"), "if a then\n  print(1)\n  print(2)\nend\n");
    assert_eq!(
        fmt("fn f(a)\n if a then\n  g()\n else if b then\n h()\n else\n  # why\n  i()\n end\nend\n"),
        "fn f(a)\n  if a then\n    g()\n  else if b then\n    h()\n  else\n    # why\n    i()\n  end\nend\n"
    );
    assert_eq!(fmt("if  a then print(1)\n"), "if a then print(1)\n");
    assert_eq!(fmt("if a then print(1)  end\n"), "if a then print(1) end\n");
    assert_eq!(fmt("x = if a then\n1\nelse\ny = 2\ny\nend\n"), "x = if a then\n  1\nelse\n  y = 2\n  y\nend\n");
    // Formatted twice, and the old form, unchanged.
    for code in ["if a then\n  print(1)  # one\n\n  # two\n  print(2)\nend\n", "fn f(x)\n  if x then\n    1\n  else\n    2\nend\n"] {
        assert_eq!(fmt(code), code);
    }
}

#[test]
fn plus_joins_a_text_and_a_number() {
    ok("age = 36\nprint(\"age: \" + age)\nprint(1 + \"a\" + 2.5)\nprint(\"big \" + 10 ** 20)", "age: 36\n1a2.5\nbig 100000000000000000000");
    ok("fn label(n) = \"n\" + n\nprint(label(1) label(\"a\") (\"a\" + 1).len)", "n1 na 2");
    ok("fn next(x) = x + 1\nprint(next(1) next(\"a\"))", "2 a1");
    // Only `+`, and only numbers.
    for code in ["print(\"3\" * 2)", "print(\"a\" - 1)", "print(\"a\" + true)", "print(\"a\" + [1])", "print(\"a\" + None)"] {
        fails(code, "E005");
    }
    fails("print(sum([\"a\" 1]))", "E023");
}

/// Every lesson can be done: its example prints what it says, and its answer
/// is right.
#[test]
fn every_lesson_of_the_course_is_right() {
    let lessons = rythme::learn::lessons();
    assert!(lessons.len() >= 10);
    for l in &lessons {
        rythme::io::capture();
        let example = rythme::learn::run("", l.example);
        rythme::io::take_captured();
        let example = example.unwrap_or_else(|| panic!("{}: the example fails", l.title));
        for line in example.lines() {
            let line = line.trim();
            assert!(l.example.contains(&format!("# {line}")) || l.example.contains(&format!("then {line}")), "{}: prints {line}", l.title);
        }
        rythme::io::capture();
        let answer = rythme::learn::run(l.given, l.answer);
        rythme::io::take_captured();
        assert!(rythme::learn::is_right(l, &answer.unwrap_or_default()), "{}: {}", l.title, l.answer);
    }
}

#[test]
fn the_course_corrects_what_is_typed() {
    let play = |typed: &str, first| {
        rythme::io::capture();
        rythme::learn::play(&mut typed.as_bytes(), first);
        rythme::io::take_captured()
    };
    let out = play("print(\"Bob\")\n12 * 11\nprint(12 * 11)\nprint(144)\nq\n", 1);
    for part in ["Bob\n✓", "Try again.", "Not yet: it should show `144`.", "144\n✓", "── 3/14"] {
        assert!(out.contains(part), "{part}:\n{out}");
    }
    assert!(!out.contains("── 4/14"), "{out}");
    // A block, up to its `end`; [Enter] alone shows the answer.
    let out = play("if n > 5 then\nprint(\"big\")\nend\n\nq\n", 6);
    assert!(out.contains("big\n✓") && out.contains("One answer:") && out.contains("print(marks.sum)"), "{out}");
    // A new value, or a loop, then what shows it: the answer is the lines together.
    let out = play("lives -= 1\nprint(lives)\nq\n", 4);
    assert!(out.contains("2\n✓") && out.contains("── 5/14"), "{out}");
    let out = play("while n < 100 do n *= 2\nprint(n)\nwhile n < 100 do\nn = n * 2\nend\nprint(n)\nq\n", 9);
    assert!(out.contains("128\n✓") && out.contains("── 10/14"), "{out}");
    // An answer goes on until it can show something.
    let out = play("r = \"\"\nif n > 5 then r = \"big\" else r = \"small\"\nprint(r)\nq\n", 6);
    assert!(out.contains("big\n✓") && !out.contains("Nothing is shown"), "{out}");
    let out = play("n = 1\nif lives > 0 then lives -= n\nprint(lives)\nq\n", 4);
    assert!(out.contains("2\n✓"), "{out}");
    let out = play("12 + 1\nq\n", 6);
    assert!(out.contains("Nothing is shown"), "{out}");
    // The first line typed is line 1, and what is given comes before.
    let out = play("Zoe\nq\n", 1);
    assert!(out.contains("--> <learn>:1:1\n") && out.contains("\n1 | Zoe\n"), "{out}");
    let out = play("print(prize * 3)\nq\n", 3);
    assert!(out.contains("--> <learn>:2:7\n"), "{out}");
    // `...` is explained, once.
    let note = "(this is not finished: go on, or type [Enter] alone to try it as it is)\n... ";
    let out = play("if n > 5 then\nprint(\"big\")\nend\nfor x in xs do\n\nq\n", 6);
    assert_eq!(out.matches(note).count(), 1, "{out}");
    assert!(!play("print(\"Bob\")\nq\n", 1).contains(note));
    // A quote is missing: said at once, instead of waiting for the end of the text.
    let out = play("print(\"Zoe)\nprint(\"Zoe\")\nq\n", 1);
    assert!(out.contains("this text is never closed") && !out.contains(note) && out.contains("Zoe\n✓"), "{out}");
    // A loop that never ends is stopped, and the lesson goes on.
    let out = play("while n < 100 do print(n)\nwhile n < 100 do n *= 2\nprint(n)\nq\n", 9);
    assert!(out.contains("or repeat a `while`, forever?") && out.len() < 5000 && out.contains("128\n✓"), "{out}");
}

#[test]
fn rythme_learn_prints_the_course_without_a_terminal() {
    let r = rythme(&["learn"]);
    assert!(r.code == 0 && r.stdout.contains("── 1/14 · Show something ──") && r.stdout.contains("print(12 * 12)"), "{}", r.stdout);
    assert!(r.stdout.contains("name = input(\"Your name? \")") && r.stdout.contains("age = int(input(\"Your age? \"))"), "{}", r.stdout);
    let r = common::rythme_lang("fr", &["learn"]);
    assert!(
        r.stdout.contains("# 10, puis 20") && r.stdout.contains("prix = 5") && r.stdout.contains("affichez 3 fois `prix`"),
        "{}",
        r.stdout
    );
    for word in ["price", "marks", "lives", "Hello", "then 20", "small", "people"] {
        assert!(!r.stdout.contains(word), "{word}: {}", r.stdout);
    }
    let r = rythme(&["learn", "14"]);
    assert!(!r.stdout.contains("── 1/14") && r.stdout.contains("── 14/14"), "{}", r.stdout);
    let r = rythme(&["learn", "99"]);
    assert_eq!(r.code, 2);
}
