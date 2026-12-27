//! The helps made from the text around a mistake (`crates/rythme-syntax/src/hints.rs`): what other
//! languages write another way, said with the names of the program.

mod common;
use common::{fails, ok, rythme, rythme_lang, warns};

/// The code fails with `error`, and its first help is `help`: the only one
/// about what the author meant.
#[track_caller]
fn helps(code: &str, error: &str, help: &str) {
    let r = fails(code, error);
    let first = r.stderr.split("= help: ").nth(1).unwrap_or("");
    assert!(first.starts_with(help), "code:\n{code}\nexpected help: {help}\nstderr:\n{}", r.stderr);
}

/// The code still fails without this help, which would be false there.
#[track_caller]
fn never(code: &str, error: &str, help: &str) {
    let r = fails(code, error);
    assert!(!r.stderr.contains(help), "code:\n{code}\nnot expected: {help}\nstderr:\n{}", r.stderr);
}

#[test]
fn a_missing_quote_is_said_on_its_own_line() {
    for code in [
        "print(\"Bonjour)\nprint(\"fin\")",
        "print(\"Bonjour)\nx = 1\nprint(\"Salut {x}\")",
        "print(\"Bonjour)\nprint(\"C'est fini\")",
        "x = 1\ny = \"Bonjour\nprint(\"fin\")",
    ] {
        let at = code.lines().position(|l| l.matches('"').count() % 2 == 1).unwrap() + 1;
        let r = fails(code, "E002");
        assert!(r.stderr.contains(&format!("<code>:{at}:")), "{code}\n{}", r.stderr);
        assert!(r.stderr.contains(&format!("add a `\"` at the end of the text, on line {at}")), "{code}\n{}", r.stderr);
    }
    let r = rythme_lang("fr", &["-e", "print(\"Bonjour)\nprint(\"fin\")"]);
    assert!(r.stderr.contains("ajoutez un `\"` à la fin du texte, ligne 1"), "{}", r.stderr);
    // A text on several lines is right: the mistake is the last text.
    let r = fails("x = \"line 1\nline 2\"\nprint(\"fin)", "E002");
    assert!(r.stderr.contains("<code>:3:7"), "{}", r.stderr);
    ok("x = \"line 1\nline 2\"\nprint(x)", "line 1\nline 2");
}

#[test]
fn comments_of_other_languages() {
    helps("x = 7 // seven\nprint(x)", "E003", "`//` is the whole division; a comment starts with `#`: `# seven`\n");
    helps("print(1) // first one", "E001", "`//` is the whole division; a comment starts with `#`: `# first one`\n");
    helps("x = 7 // it's seven", "E018", "`//` is the whole division; a comment starts with `#`: `# it's seven`\n");
    helps("x = 1\n// print the list\nprint(x)", "E001", "a comment starts with `#`: `# print the list`\n");
    helps("x = 1\n/* hello */\nprint(x)", "E001", "a comment starts with `#`: `# hello`\n");
    helps("x = 1 /* one */", "E001", "a comment starts with `#`: `# one`\n");
    // A real division.
    ok("x = 100\nprint(x // 7)\nprint(x\n  // 7)", "14\n14");
    never("total = 100\ncount = 7\nprint(total // cuont)", "E003", "comment");
    helps("total = 100\nx = total // n", "E003", "define it before using it");
    never("a = 10\nb = a // 3 c", "E001", "comment");
    never("s = \"http://example.com\"\nprint(s sevn)", "E003", "comment");
}

#[test]
fn a_regex_is_a_text() {
    helps("print(\"Hello\".replace(/o/g, \"0\"))", "E001", "a regex is a text: write `\"o\"`");
    helps("email = /^[\\w.]+@\\w+\\.\\w+$/", "E018", "a regex is a text: write `\"^[\\\\w.]+@\\\\w+\\\\.\\\\w+$\"`");
    helps("ok = /it's/i.test(\"x\")", "E018", "a regex is a text: write `\"(?i)it's\"`");
    helps("x = 2 ^ 3", "E018", "use `**` for powers");
    never("path = /home/ada/file.txt", "E001", "regex");
}

#[test]
fn a_default_value_is_not_written_with_two_question_marks() {
    let help = "for a default value, write `unwrap_or(get(x 9) 0)`";
    helps("x = [1 2 3]\ny = x[9] ?? 0", "E018", help);
    helps("x = [1 2 3]\nprint([get(x 9) ?? 0])", "E016", help);
    helps("fn f(user) = user.name ?? \"you\"", "E018", "for a default value, write `unwrap_or(get(user \"name\") \"you\")`");
    ok("x = [1 2 3]\nprint(unwrap_or(get(x 9) 0) unwrap_or(get({name: \"Ada\"} \"name\") \"you\"))", "0 Ada");
    // Such a program keeps running.
    let r = warns("fn age(p) = [get(p \"age\") ?? 0]\nprint(age({name: \"Ada\"}))", "W012");
    assert!(r.stderr.contains("write `unwrap_or(get(p \"age\") 0)`"), "{}", r.stderr);
    assert_eq!(r.stdout, "None\n");
    // `?` twice, on an Option in an Option.
    for (code, shown) in [
        ("fn f(x) = x??\nprint(f(Some(Some(1))))", "1\n"),
        ("fn f(x y) = [x?? y]\nprint(f(Some(Some(1)) 2))", "[1 2]\n"),
        ("fn f(x) = x??[0]\nprint(f(Some(Some([1]))))", "1\n"),
    ] {
        let r = rythme(&["-e", code]);
        assert_eq!((r.stdout.as_str(), r.stderr.as_str()), (shown, ""), "{code}");
    }
}

#[test]
fn print_has_no_end_and_no_sep() {
    for code in ["print(\"*\" end=\"\")", "print(\"*\", end=\"\")"] {
        helps(code, "E001", "`print` always goes to the next line: build the whole line first");
        let r = fails(code, "E001");
        assert!(r.stderr.contains("for i in 1..3 do line += \"*\"\n"), "{}", r.stderr);
        assert!(!r.stderr.contains("closes nothing") && !r.stderr.contains("named arguments"), "{}", r.stderr);
    }
    let r = fails("i = 1\nprint(i, end=\" \")", "E001");
    assert!(r.stderr.contains("do line += \"{i} \"\n"), "{}", r.stderr);
    ok("line = \"\"\nfor i in 1..3 do line += \"{i} \"\nprint(line)", "1 2 3");
    helps("print(\"a\", end=\"\\n\")", "E001", "`print` already goes to the next line: write `print(\"a\")`");
    helps(
        "print(1, 2, sep=\",\")",
        "E001",
        "`print` puts a space between the values; to put something else, join them first: `print(join([1, 2] \",\"))`",
    );
    ok("print(join([1, 2] \",\"))", "1,2");
    helps("x = f(1 end=3)", "E001", "Rythme has no named arguments");
    let r = fails("x = end", "E001");
    assert!(r.stderr.contains("a value is missing after `=`"), "{}", r.stderr);
}

#[test]
fn a_part_that_changes_says_what_is_missing() {
    let count = "to count, `update` also takes the value of a new key, here 1: `counts = update(counts w 1 fn(n) = n + 1)`";
    helps("counts = {}\nfor w in [\"a\" \"b\"] do\n  counts[w] += 1\nend", "E010", count);
    helps("counts = dict()\nfor w in [\"a\" \"b\"] do\n  counts[w] += 1\nend", "E010", count);
    never("p = {}\np.x += 1", "E010", "update");
    ok("counts = {}\nfor w in [\"a\" \"b\" \"a\"] do\n  counts = update(counts w 1 fn(n) = n + 1)\nend\nprint(counts)", "{a: 2 b: 1}");
    helps("s = {user: {name: \"Ada\"}}\ns.user.nam += \"!\"", "E010", "did you mean `name`?\n");
    helps("xs = []\nfor i in 0..2 do xs[i] = 0", "E007", "to add an element at the end of a list, use `xs += [x]`");
    // One expression: a comparison, or a loop.
    helps("xs = [1 2]\nprint(filter(xs fn(x) = x.n = 2))", "E001", "to compare two values, use `==`");
    helps(
        "xs = [1 2]\neach(0..1 fn(i) = xs[i] = 0)",
        "E001",
        "a function cannot change `xs[i]`: use a loop:\n        for i in 0..1 do xs[i] = 0",
    );
    helps(
        "p = {n: 0}\neach([1 2] fn(x) = p.n += x)",
        "E001",
        "a function cannot change `p.n`: use a loop:\n        for x in [1 2] do p.n += x",
    );
    // A dict given to the function of lists, and a key that is not there yet.
    helps("print(set_at({} \"a\" 1))", "E005", "for a dict or a record, use `put(dict key value)`");
    helps("print(remove_at({a: 1} \"a\"))", "E005", "for a dict or a record, use `remove(dict key)`");
    never("print(set_at([1 2] 1.5 1))", "E005", "for a dict");
    let r = fails("c = {}\nw = \"a\"\nc = put(c w c[w] + 1)", "E010");
    assert!(r.stderr.contains("`c = update(c w 1 fn(n) = n + 1)`"), "{}", r.stderr);
    never("c = {}\nw = \"a\"\nprint(c[w])", "E010", "update");
}

#[test]
fn an_element_taken_out_of_a_list() {
    let front =
        "no function changes a list: take the first element, then keep the rest:\n        x = queue[0]\n        queue = drop(queue 1)\n";
    helps("queue = [1 2 3]\nx = queue.pop(0)", "E003", front);
    helps("queue = [1 2 3]\nx = queue.shift()", "E003", front);
    let back =
        "no function changes a list: take the last element, then keep the rest:\n        z = xs[-1]\n        xs = remove_at(xs -1)\n";
    helps("xs = [1 2 3]\nz = xs.pop()", "E003", back);
    ok("xs = [1 2 3]\nx = xs[-1]\nxs = remove_at(xs -1)\ny = xs[0]\nxs = drop(xs 1)\nprint(x y xs)", "3 1 [2]");
    // A function of the program keeps its name.
    ok("fn pop(xs) = xs[-1]\nprint([1 2].pop())", "2");
    let r = rythme(&["help", "pop"]);
    assert!(format!("{}{}", r.stdout, r.stderr).contains("xs = drop(xs 1)"), "{}{}", r.stdout, r.stderr);
}

#[test]
fn a_default_value_is_not_a_named_argument() {
    never("fn f([a] = [1]) = a", "E001", "named arguments");
    never("fn f(a = 1 b) = a", "E001", "named arguments");
    // In a call, it is a named argument.
    helps("x = round(3.14159, digits=2)", "E001", "Rythme has no named arguments");
}

#[test]
fn arguments_have_no_names() {
    let help = "Rythme has no named arguments (`name: value`): give only the values, in order: ";
    let item = "type Item = Item(name qty)\n";
    helps(&format!("{item}i = Item(name: \"a\" qty: 1)"), "E001", &format!("{help}`Item(\"a\" 1)`\n"));
    // In the order of the definition.
    helps(&format!("{item}i = Item(qty: 1, name: \"a\")"), "E001", &format!("{help}`Item(\"a\" 1)`\n"));
    helps("fn f(a b) = a\nprint(f(a: [1 2] b: {c: 3}))", "E001", &format!("{help}`f([1 2] {{c: 3}})`\n"));
    // A function without its `fn`, and a block of Python.
    never("area(w: Int, h: Int) = w * h", "E001", "named arguments");
    helps("if 1 > 0:\n  print(1)", "E001", "Rythme does not use `:` to start a block");
    helps("fn f(x) = x\nfn f(x y) = x + y", "E004", "to keep both, give one of them another name");
}

#[test]
fn a_function_does_not_change_a_name() {
    let help = "a function cannot change `total`: use a loop:\n        ";
    helps("total = 0\neach([1 2 3] fn(x) = total += x)", "E001", &format!("{help}for x in [1 2 3] do total += x\n"));
    helps("total = 0\n[1 2].each(fn(x) = total += x * 2)", "E001", &format!("{help}for x in [1 2] do total += x * 2\n"));
    ok("total = 0\nfor x in [1 2 3] do total += x\nprint(total)", "6");
    helps("print(filter([1 2] fn(x) = x = 2))", "E001", "to compare two values, use `==`");
}

#[test]
fn arrow_functions() {
    for (code, new) in [
        ("print([1, 2].reduce((a, b) => a + b, 0))", "fn(a b) = a + b"),
        ("print([1, 2].filter(u => u > 1))", "fn(u) = u > 1"),
        ("print([1, 2].map((x) -> x + 1))", "fn(x) = x + 1"),
        ("print([1, 2].map(x => { return x + 1 }))", "fn(x) = x + 1"),
        ("f = x => x * 2", "fn(x) = x * 2"),
    ] {
        helps(code, "E001", &format!("write `{new}`\n"));
        let r = fails(code, "E001");
        assert!(r.stderr.contains("a function is not written with `") && !r.stderr.contains("dict"), "{}", r.stderr);
    }
    // The cases of a `match`, and a real tuple.
    helps("match 3\n  1 => print(1)\n  _ => print(2)\nend", "E001", "use `->` in `match` cases");
    never("x = 1 => 2", "E001", "a function is not written");
    helps("print((1, 2))", "E001", "group values in a list `[a b]`");
}

/// `rythme fix` writes a program that gives the right result.
#[test]
fn reduce_becomes_fold_with_its_arguments_in_order() {
    let dir = std::env::temp_dir().join(format!("rythme-hints-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("t.ry");
    for (code, new) in [
        ("print([1, 2].reduce(fn(a, b) = a + b, 0))\n", "print([1, 2].fold(0 fn(a, b) = a + b))\n"),
        ("print([1, 2].reduce((a, b) => a + b, 0))\n", "print([1, 2].fold(0 fn(a b) = a + b))\n"),
        // As Rythme 1 wrote it.
        ("print([1, 2].reduce(0 fn(a b) = a + b))\n", "print([1, 2].fold(0 fn(a b) = a + b))\n"),
    ] {
        std::fs::write(&file, code).unwrap();
        let path = file.to_string_lossy().into_owned();
        let r = rythme(&["fix", &path]);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), new, "{}{}", r.stdout, r.stderr);
        assert_eq!(rythme(&[&path]).stdout, "3\n", "{new}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_part_of_a_list() {
    let help = "a part of a list or a text is taken with a function: `slice(xs 1 3)`";
    helps("queue = [1 2 3]\nqueue = queue[1..]", "E001", help);
    helps("queue = [1 2 3]\nprint(queue[..2])", "E001", help);
    never("print([1..])", "E001", help);
}

#[test]
fn a_format_in_a_text() {
    let help = "to choose how a value is written in a text, use a function: ";
    for (code, new) in [
        ("n = 5\nprint(\"{n:>5}|\")", "{format(n \">5\")}"),
        ("n = 5\nprint(\"{n:05d}\")", "{format(n \"05d\")}"),
        ("n = 5\nprint(\"{n:,}\")", "{format(n \",\")}"),
        ("x = 5.2\nprint(\"{x:.2f}\")", "{text(x 2)}"),
        ("print(\"{:.2f}\")", "{text(x 2)}"),
    ] {
        let r = rythme(&["-e", code]);
        assert_eq!(r.stderr.matches("= help: ").count(), 1, "{code}\n{}", r.stderr);
        assert!(r.stderr.contains(&format!("{help}`{new}`\n")), "{code}\n{}", r.stderr);
    }
    ok("n = 5\nprint(\"{format(n \">5\")}|{format(n \"05d\")}|{text(n 2)}\")", "    5|00005|5.00");
    // Braces meant literally.
    never("print(\"{a: 1}\")", "E001", help);
    never("print(\"{\"a\": 1}\")", "E001", help);
    let r = fails("print(\"{a:1}\")", "E001");
    assert!(r.stderr.contains(help) && r.stderr.contains("to write braces"), "{}", r.stderr);
}

#[test]
fn a_value_compared_twice_is_written_twice() {
    helps("note = 12\nif note >= 10 and < 15 then print(\"ok\")", "E001", "write the value again after `and`: `note >= 10 and note < 15`");
    helps("xs = [1 2]\nprint(len(xs) < 1 or > 3)", "E001", "write the value again after `or`: `len(xs) < 1 or len(xs) > 3`");
    let r = rythme_lang("fr", &["-e", "note = 12\nif note >= 10 and < 15 then print(\"ok\")"]);
    assert!(r.stderr.contains("répétez la valeur après `and` : `note >= 10 and note < 15`"), "{}", r.stderr);
}

#[test]
fn a_type_is_not_the_shape_of_a_record() {
    let r = fails("type Account = {owner: String, balance: Int}", "E001");
    assert!(
        r.stderr.contains("a record needs no type") && r.stderr.contains("`type Account = Account(owner: Text balance: Int)`"),
        "{}",
        r.stderr
    );
    assert!(!r.stderr.contains("blocks"), "{}", r.stderr);
    let r = fails("type T = {a: List(Int), b: [Text]}", "E001");
    assert!(r.stderr.contains("`type T = T(a: List(Int) b: [Text])`"), "{}", r.stderr);
    ok("type Account = Account(owner: Text balance: Int)\nprint(Account(\"Ada\" 3))", "Account(\"Ada\" 3)");
    // `type Name = Text` gives no other name to `Text`.
    helps("type Name = Text\nfn f(n: Name) = n\nprint(f(\"a\"))", "E027", "`type Name = Text` does not give another name to `Text`");
    helps("type Name = Named(x)\nfn f(n: Name) = n\nprint(f(\"a\"))", "E027", "change the value, or the type written for it");
}

#[test]
fn an_if_with_braces_or_do() {
    let help = "on several lines, write `then`, then `end` after the last line:\n        if x > 2 then\n          ...\n        end\n";
    helps("x = 3\nif (x > 2) {\n  print(x)\n}", "E001", help);
    helps("x = 3\nif x > 2 do\n  print(x)\nend", "E001", help);
    helps("x = 3\nif x > 2 print(x)", "E001", "an `if` is written: `if condition then value else other_value`");
}

#[test]
fn a_field_whose_name_is_computed() {
    helps(
        "c = \"k\"\nprint({[c]: 1})",
        "E001",
        "for a field whose name is in `c`, write `put(record c value)`, or `from_entries([[c value]])`",
    );
    ok("c = \"k\"\nprint(put({} c 1) from_entries([[c 1]]))", "{k: 1} {k: 1}");
    helps("print({[1 2]})", "E001", "a record is written");
}

#[test]
fn a_template_of_javascript() {
    helps(
        "name = \"Ada\"\nprint(`Hello ${name}`)",
        "E018",
        "a text is written between double quotes, and a value in it between braces, without `$`: \"Hello {name}\"",
    );
    helps("print(`hello`)", "E018", "texts use double quotes: \"hello\"");
    // A price in dollars.
    let r = rythme(&["-e", "x = 5\nprint(\"price: ${x}\")"]);
    assert_eq!((r.stdout.as_str(), r.stderr.as_str()), ("price: $5\n", ""));
}

#[test]
fn x_does_not_multiply() {
    for (code, error, product) in [
        ("print(12x12)", "E018", "12 * 12"),
        ("print(2x3x4)", "E018", "2 * 3 * 4"),
        ("print(2.5x1.5)", "E018", "2.5 * 1.5"),
        ("print(12 x 12)", "E003", "12 * 12"),
        ("y = 12 x 12", "E001", "12 * 12"),
    ] {
        helps(code, error, &format!("the sign that multiplies is `*`: `{product}`\n"));
    }
    helps("print(2x)", "E018", "to multiply, write it explicitly: `2 * x`");
    helps("print(12xy)", "E018", "to multiply, write it explicitly: `12 * xy`");
    never("print(1 + x)", "E003", "multiplies");
    ok("x = 3\nprint(12 x 12 0x12)", "12 3 12 18");
}

#[test]
fn a_loop_used_as_a_value() {
    let list = "a `for` gives no list; `map` gives the list of the results:\n        ";
    for (code, new) in [
        ("squares = for x in 1..3 do x * x\nprint(squares)", "squares = map(1..3 fn(x) = x * x)"),
        ("squares = for x in 1..3 do\n  x * x\nend\nprint(squares)", "squares = map(1..3 fn(x) = x * x)"),
        ("print(for x in 1..3 do x * x)", "print(map(1..3 fn(x) = x * x))"),
        ("fn doubles(xs) = for x in xs do x * 2\nprint(doubles([1]))", "fn doubles(xs) = map(xs fn(x) = x * 2)"),
        ("r = for [i x] in [[1 2]] do i * x\nprint(r)", "r = map([[1 2]] fn([i x]) = i * x)"),
        ("r = for x in 1..3 do\n  y = x * x\n  y + 1\nend\nprint(r)", "r = map(1..3 fn(x)\n          ...\n        end)"),
    ] {
        helps(code, "E024", &format!("{list}{new}\n"));
    }
    for (code, new) in [
        ("fn f(xs) = do\n  return for x in xs do x * 2\nend\nprint(f([1]))", "return map(xs fn(x) = x * 2)"),
        ("d = dict({a: 1})\nr = for k v in d do \"{k}{v}\"", "r = map(entries(d) fn([k v]) = \"{k}{v}\")"),
        ("fn f(d) = for k v in d do \"{k}{v}\"", "fn f(d) = map(entries(d) fn([k v]) = \"{k}{v}\")"),
        ("r = for x in [1] do match x\n  1 -> 2\n  _ -> 3\nend", "r = map([1] fn(x)\n          ...\n        end)"),
    ] {
        helps(code, "E024", &format!("{list}{new}\n"));
    }
    let list = "a loop gives no value: to keep the value of each turn, add it to a list:\n        ";
    for (code, new) in [
        ("x = 1\nys = while x < 3 do x * 2\nprint(ys)", "ys = []\n        while x < 3 do ys = push(ys x * 2)"),
        (
            "fn f(i) = do\n  r = while i < 3 do\n    i += 1\n    i * i\n  end\n  r\nend",
            "r = []\n        while i < 3 do\n          i += 1\n          r = push(r i * i)\n        end",
        ),
        ("print(while true do 1)", "result = []\n        while true do result = push(result 1)"),
        ("r = for x in [1 2] do if x > 1 then x", "r = []\n        for x in [1 2] do if x > 1 then r = push(r x)"),
        (
            "r = for x in 1..2 do\n  for y in 1..2 do x * y\nend",
            "r = []\n        for x in 1..2 do\n          for y in 1..2 do r = push(r x * y)\n        end",
        ),
    ] {
        helps(code, "E024", &format!("{list}{new}\n"));
    }
    never("r = for x in [1 2] do if x > 1 then x", "E024", "E019");
    // (These were meant to change `x`, and the name of a `for` is new at each turn.)
    helps("x = 1\nr = while x < 3 do x + 1", "E024", "to change `x`, write `x += 1`");
    never("for x in 1..3 do x * 2", "E024", "to change `x`");
    for code in ["total = 0\nr = for x in [1 2] do total + x", "total = 0\nr = for x in [1 2] do\n  y = x\n  total + y\nend"] {
        let r = fails(code, "E024");
        assert!(r.stderr.contains("to change `total`, write `total += ") && r.stderr.contains("`map` gives the list"), "{}", r.stderr);
    }
    never("rate = 2\nr = for x in [1 2] do rate * x", "E024", "to change");
    // Alone on its line, the loop is there for what it does.
    never("for x in 1..3 do x * 2", "E024", "`map`");
    let r = warns("r = for x in 1..3 do text(x)\nprint(r)", "W008");
    assert!(r.stderr.contains("r = map(1..3 fn(x) = text(x))"), "{}", r.stderr);
    let r = warns("ys = []\nr = for x in 1..3 do push(ys x)\nprint(r)", "W008");
    assert!(r.stderr.contains("ys = push(ys x)"), "{}", r.stderr);
}

#[test]
fn a_lost_calculation_says_what_happens() {
    let r = fails("x = 1\nx + 1\nprint(x)", "E024");
    assert!(r.stderr.contains("Alone on its line, `x + 1` computes a result that nothing keeps."), "{}", r.stderr);
    assert!(!r.stderr.contains("Values never change"), "{}", r.stderr);
}

#[test]
fn the_braces_of_a_regex() {
    helps(r#"r = "\\d{2,5}""#, "E001", "in a text, the braces of a regex are written `\\{2,5\\}`: `\"\\\\d\\{2,5\\}\"`\n");
    helps(r#"r = "\\d{2,}""#, "E001", "in a text, the braces of a regex are written `\\{2,\\}`: `\"\\\\d\\{2,\\}\"`\n");
    helps(
        r#"print("a" "[a-z]{2,5}é\\w{2}")"#,
        "E001",
        r#"in a text, the braces of a regex are written `\{2,5\}`: `"[a-z]\{2,5\}é\\w\{2\}"`"#,
    );
    never(r#"print("{1, 2}")"#, "E001", "regex");
}

#[test]
fn adding_to_a_list_with_two_signs() {
    let help = "to add an element to a list, write ";
    helps("xs = [1 2]\nxs << 4", "E001", &format!("{help}`xs = push(xs 4)`\n"));
    helps("xs = [1 2]\nfor i in xs do xs << i", "E001", &format!("{help}`xs = push(xs i)`\n"));
    helps("xs = [1 2]\nys = xs << 4", "E001", &format!("{help}`push(xs 4)`\n"));
    never("x = 1 < < 2", "E001", help);
}

#[test]
fn a_change_of_the_name_of_a_loop() {
    // The list does not change: the loop must go through its indexes.
    let warned = |code: &str, help: &str| {
        let r = warns(code, "W001");
        assert!(r.stderr.contains("the new value of ") && r.stderr.contains(help), "{code}\n{}", r.stderr);
    };
    let xs = "xs = [{hp: 3} {hp: 5}]\n";
    warned(&format!("{xs}for e in xs do e.hp -= 1\nprint(xs)"), "for [i e] in enumerate(xs) do xs[i].hp -= 1");
    warned(&format!("{xs}for e in xs do\n  e.hp -= 1\nend\nprint(xs)"), "xs[i].hp -= 1");
    // The index has a name of its own.
    warned(&format!("i = 2\n{xs}for e in xs do e.hp = i\nprint(xs)"), "for [k e] in enumerate(xs) do xs[k].hp = i");
    // Read after its change, it is of use.
    for code in ["for e in xs do\n  e.hp -= 1\n  print(e)\nend", "for x in xs do\n  while x.hp > 0 do x.hp -= 1\nend"] {
        ok(&format!("{xs}{code}"), if code.contains("print") { "{hp: 2}\n{hp: 4}" } else { "" });
        let r = rythme(&["-e", &format!("{xs}{code}")]);
        assert!(!r.stderr.contains("W001"), "{code}\n{}", r.stderr);
    }
    let each = format!("{xs}each(xs fn(e) = e.hp -= 1)");
    helps(&each, "E001", "a function cannot change `e`, a name of its own: change the list, in a loop:\n  ");
}

#[test]
fn keys_that_are_not_texts_need_a_dict() {
    let dict = "for keys that are not texts, use a dict: start with `dict()`, not `{}` (an empty record)";
    helps("scores = {}\nscores[3] = 1", "E005", dict);
    helps("fn f(s)\n  s[3] = 1\n  s\nend\nprint(f({}))", "E005", dict);
    never("scores = {}\nprint(scores[3])", "E005", dict);
    ok("scores = dict()\nscores[3] = 1\nprint(scores)", "dict(3 => 1)");
}

#[test]
fn a_text_is_not_a_list_of_bytes() {
    for code in ["print(write_bytes(\"b.bin\" \"salut\"))", "fn w(t) = write_bytes(\"b.bin\" t)\nprint(w(\"salut\"))"] {
        let r = fails(code, "E005");
        assert!(r.stderr.contains("to write a text, use `write_file(path text)`") && !r.stderr.contains("chars("), "{}", r.stderr);
    }
}

#[test]
fn next_and_exec() {
    for code in ["for x in [1 2] do\n  if x == 2 then next\nend", "for x in [1 2] do\n  next\nend"] {
        let r = fails(code, "E003");
        assert!(r.stderr.contains("in Rythme, this is called `continue`"), "{}", r.stderr);
        assert_eq!(r.stderr.matches("error[").count(), 1, "{}", r.stderr);
    }
    never("print(next)", "E003", "`continue`");
    ok("next = 3\nfor x in [1] do print(next)", "3");
    helps("exec(\"ls\")", "E003", "in Rythme, this is called `run`");
    let r = fails("re = \"a+\"\nprint(re.exec(\"aa\"))", "E003");
    assert!(r.stderr.contains("in Rythme, this is called `captures`"), "{}", r.stderr);
}
