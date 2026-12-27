//! Names, methods and kinds that do not exist in Rythme: the help says the
//! right one, for the code in front of it, and gives a program that works.

mod common;
use common::{fails, ok, rythme_lang, warns};

/// The code fails with `error`, and its first help is `help`.
#[track_caller]
fn helps(code: &str, error: &str, help: &str) {
    let r = fails(code, error);
    let first = r.stderr.split("= help: ").nth(1).unwrap_or("");
    assert!(first.starts_with(help), "code:\n{code}\nexpected help: {help}\nstderr:\n{}", r.stderr);
}

/// The code still fails without this text, which would be false there.
#[track_caller]
fn never(code: &str, error: &str, text: &str) {
    let r = fails(code, error);
    assert!(!r.stderr.contains(text), "code:\n{code}\nnot expected: {text}\nstderr:\n{}", r.stderr);
}

/// One message, and no more.
#[track_caller]
fn once(code: &str, error: &str) {
    let r = fails(code, error);
    let messages = r.stderr.matches("error[").count() + r.stderr.matches("warning[").count();
    assert_eq!(messages, 1, "code:\n{code}\nstderr:\n{}", r.stderr);
}

#[test]
fn a_name_of_another_language_that_is_not_called() {
    helps("print([1 2].map(String))", "E003", "in Rythme, this is called `text`");
    helps("print(str 5)", "E003", "in Rythme, write `text(5)`");
    helps("print(typeof 5)", "E003", "in Rythme, write `type_of(5)`");
    helps("xs = [1 2]\nprint(taille xs)", "E003", "in Rythme, write `len(xs)`");
    ok("xs = [1 2]\nprint(text(5) type_of(5) len(xs) map(xs text))", "5 Int 2 [\"1\" \"2\"]");
    // Maybe a text, or another value.
    for name in ["taille", "somme"] {
        helps(&format!("print({name})"), "E003", &format!("if it is a text, write it between quotes: `\"{name}\"`"));
    }
    never("x = 3\nprint(x > maximum)", "E003", "`max`");
    never("print(str \"a\" 3)", "E003", "text(");
}

#[test]
fn a_function_of_another_language_without_parentheses() {
    for (code, name) in [
        ("xs = [1 2 3]\nprint(xs.lenght)", "len"),
        ("xs = [1 2 3]\nprint(xs.sorted)", "sort"),
        ("xs = [1 2 3]\nprint(xs.append)", "push"),
        ("xs = [1 2 3]\nprint(xs.somme)", "sum"),
        ("print(\"abc\".toUpperCase)", "upper"),
        // Found by the program only.
        ("fn f(xs) = xs.lenght\nprint(map([[1]] f))", "len"),
    ] {
        helps(code, "E010", &format!("in Rythme, this is called `{name}`"));
    }
    helps("notes = [1 2]\nprint(notes.moyenne)", "E010", "compute the average with `sum(list) / len(list)`");
    // The field of a record is another thing.
    never("p = {a: 1}\nprint(p.lenght)", "E010", "`len`");
    ok("p = {lenght: 1}\nprint(p.lenght)", "1");
}

#[test]
fn a_name_after_several_dots() {
    helps("System.out.println(\"Hello\")", "E003", "in Rythme, this is called `print`");
    helps("Console.WriteLine(\"Hello\")", "E003", "in Rythme, this is called `print`");
    helps("x = Arrays.sort([3 1])", "E003", "in Rythme, this is called `sort`");
    never("x = Shop.sell(3)", "E003", "type Name");
    helps("x = Planet(3)", "E003", "to create your own kind of value, define a type: `type Name = Planet(field) | Other`");
}

#[test]
fn the_kinds_a_parameter_takes_are_said_in_words() {
    let r = fails("fn fact(n) = n * fact(n - 1)\nprint(fact(\"5\"))", "E005");
    assert!(r.stderr.contains("from how `fact` uses `n`, it must be of type `Int` or `Float`"), "{}", r.stderr);
    assert!(!r.stderr.contains("Int|Float"), "{}", r.stderr);
    // This one is a valid line.
    let r = fails("fn shout(t) = upper(t) + \"!\"\nprint(shout(5))", "E005");
    assert!(r.stderr.contains("it needs: `fn shout(t: Text) -> Text`"), "{}", r.stderr);
    ok("fn shout(t: Text) -> Text = upper(t) + \"!\"\nprint(shout(\"a\"))", "A!");
}

#[test]
fn a_line_that_is_not_finished_before_its_name_is_used() {
    for (code, sign, at) in [
        ("x =\nprint(x)", "=", "1:3"),
        ("x =   # nothing\n\nprint(x)", "=", "1:3"),
        ("x = 5 +\nprint(x)", "+", "1:7"),
        ("price = 10 + 20%\nprint(price)", "%", "1:16"),
        ("fn f()\n  y =\n  print(y)\nend\nf()", "=", "2:5"),
    ] {
        once(code, "E001");
        let r = fails(code, "E001");
        let said = format!("a value is missing after `{sign}`\n --> <code>:{at}\n");
        assert!(r.stderr.contains(&said), "{code}\n{}", r.stderr);
    }
    helps("price = 10 + 20%\nprint(price)", "E001", "`20%` is written `20 / 100`");
    // The line goes on, further to the right.
    helps("x =\n  x + 1", "E003", "give it a first value before this line");
    helps("x = [\n x\n]", "E003", "give it a first value before this line");
    helps("x = x + 1", "E003", "give it a first value before this line");
    helps("total += 1", "E003", "give it a first value before this line");
    ok("x = 3\nx =\nprint(x)", "3");
}

#[test]
fn the_type_number_has_two_names() {
    let help = "a number is an `Int` (whole) or a `Float` (with decimals); for both, write no type";
    helps("fn add(a: number, b: number) = a + b\nprint(add(1, 2))", "E027", help);
    helps("x: Number = 3", "E027", help);
    helps("fn f(xs: List(number)) = xs", "E027", help);
    helps("x: double = 3.5", "E027", "in Rythme, write `Float`");
    helps("x: integer = 3", "E027", "in Rythme, write `Int`");
    ok("fn add(a b) = a + b\nprint(add(1 2) add(1.5 2))", "3 3.5");
}

#[test]
fn a_text_where_a_list_is_expected() {
    for f in ["sum", "max"] {
        let r = fails(&format!("print({f}(\"12 8 15\"))"), "E005");
        let help = format!("for a text of numbers like \"12 8 15\", make a list of them first: `{f}(map(split(text) int))`");
        assert!(r.stderr.contains(&help) && !r.stderr.contains("chars"), "{}", r.stderr);
    }
    ok("t = \"12 8 15\"\nprint(sum(map(split(t) int)) max(map(split(t) int)))", "35 15");
    let r = fails("print(join(\" \" [\"a\" \"b\"]))", "E005");
    assert!(r.stderr.contains("the list comes first, then the separator: `join([\"a\" \"b\"] \" \")`"), "{}", r.stderr);
    let r = fails("print(\"a b\".find(\"b\"))", "E005");
    assert!(r.stderr.contains("use `index_of(text part)`"), "{}", r.stderr);
    ok("print(\"a b\".index_of(\"b\"))", "Some(2)");
    for code in ["print(sort(\"cab\"))", "print(map(\"abc\" upper))"] {
        let r = fails(code, "E005");
        assert!(r.stderr.contains("a text is not a list: `chars(text)`"), "{}", r.stderr);
    }
}

#[test]
fn a_calculation_in_a_text_goes_between_parentheses() {
    let start = "the `+` comes first here and gives a text: put the calculation between parentheses, ";
    helps("print(\"Age: \" + 2026 - 2010 + \" years\")", "E005", &format!("{start}`\"Age: \" + (2026 - 2010)`"));
    helps("n = 3\nprint(\"a\" + n - 1)", "E005", &format!("{start}`\"a\" + (n - 1)`"));
    ok("print(\"Age: \" + (2026 - 2010) + \" years\")", "Age: 16 years");
    // The calculation would fail too.
    helps("age = \"3\"\nprint(\"a\" + age - 1)", "E005", "convert the text to a number first");
    helps("a = \"x\"\nprint(a - 1)", "E005", "convert the text to a number first");
}

#[test]
fn quotes_inside_a_text() {
    let help = "inside a text, a quote is written `\\\"`: ";
    helps("print(\"He said \"hi\" to all\")", "E003", &format!("{help}`\"He said \\\"hi\\\" to all\"`"));
    helps("print(\"\"hello\"\")", "E003", &format!("{help}`\"\\\"hello\\\"\"`"));
    helps("x = \"He said \"hi\" to all\"", "E001", &format!("{help}`\"He said \\\"hi\\\" to all\"`"));
    once("print(\"a \"b c\" d\")", "E003");
    ok("print(\"He said \\\"hi\\\" to all\" \"\\\"hello\\\"\")", "He said \"hi\" to all \"hello\"");
    // Three values, with spaces between them.
    never("print(\"a\" b \"c\")", "E003", "inside a text");
    never("print(\"a\"b)", "E003", "inside a text");
}

#[test]
fn no_close_name_that_means_something_else() {
    helps("x = random.randint(1, 10)", "E003", "in Rythme, write `random(1, 10)`");
    helps("x = random.choice([1 2])", "E003", "in Rythme, write `random([1 2])`");
    helps("xs = [1 2]\nprint(xs.maximum())", "E003", "in Rythme, this is called `max`");
    helps("xs = [1]\nxs.extend([2])", "E003", "to join two lists or two texts, use `+`");
    let r = fails("print(\"abc\".title())", "E003");
    assert!(!r.stderr.contains("did you mean"), "{}", r.stderr);
    helps("print([1 2].revers())", "E003", "did you mean `reverse`?");
    // This `random` is not the function.
    never("random = {a: 1}\nprint(random.randint(1))", "E003", "write `random(1)`");
}

#[test]
fn an_unknown_function_after_a_dot_is_said_once() {
    once("xs = [1 2 3]\nx = xs.pop()\nprint(x)", "E003");
    once("xs = [1 2]\nxs.append(3)\nprint(xs)", "E003");
    // A warning alone is still shown, before what the program writes.
    let r = warns("fn f(xs) = xs.lenght()\nprint(1)", "W005");
    assert_eq!(r.stdout, "1\n");
    warns("fn f(xs) = xs.lenght()\nx = 3", "W005");
    warns("fn f(xs) = xs.lenght()\nexit(0)", "W005");
    // Something was written: the warning was already there.
    let r = fails("print(1)\nxs = [1]\nxs.append(2)", "E003");
    assert!(r.stderr.contains("warning[W005]"), "{}", r.stderr);
}

#[test]
fn a_function_is_written_for_map_and_filter() {
    helps("print([1 2 3].map(x * 2))", "E003", "`map` wants a function: `fn(x) = x * 2`");
    helps("print(map([1 2 3] x * 2))", "E003", "`map` wants a function: `fn(x) = x * 2`");
    helps("people = [{age: 4}]\nprint(people.filter(p.age > 3))", "E003", "`filter` wants a function: `fn(p) = p.age > 3`");
    helps("people = [{age: 4}]\nprint(people.sort_by(age))", "E003", "`sort_by` wants a function: `fn(x) = x.age`");
    helps("print([\"a\"].map(w.upper()))", "E003", "`map` wants a function: `fn(w) = w.upper()`");
    once("print([3 4].filter(x > 3 and x < 5))", "E003");
    ok("people = [{age: 4}]\nprint([1 2].map(fn(x) = x * 2) people.sort_by(fn(x) = x.age))", "[2 4] [{age: 4}]");
    // The name of a function that does not exist.
    never("print([1 2].map(dbl))", "E003", "wants a function");
    never("print([1 2].fold(0 a + b))", "E003", "wants a function");
    helps("fn double(x) = x * 2\nprint([1 2].map(duoble))", "E003", "did you mean `double`?");
}

#[test]
fn a_lost_value_that_was_meant_to_change_a_name() {
    helps("total = 0\nfor x in [12 8] do\n  total + x\nend\nprint(total)", "E024", "to change `total`, write `total += x`");
    helps("name = \"a\"\nname == \"Marie\"\nprint(name)", "E024", "to change `name`, write `name = \"Marie\"`");
    helps("xs = [1]\nxs + [2]\nprint(xs)", "E024", "to change `xs`, write `xs += [2]`");
    ok("total = 0\nfor x in [12 8] do\n  total += x\nend\nxs = [1]\nxs += [2]\nprint(total xs)", "20 [1 2]");
    // It would not work, or change another name.
    never("xs = [1]\nxs + 4\nprint(xs)", "E024", "to change `xs`");
    never("total = 0\nfn add(x)\n  total + x\n  x\nend\nprint(add(2))", "E024", "to change `total`");
}

#[test]
fn a_comparison_with_several_values() {
    let start = "write the whole comparison again: ";
    helps("r = \"yes\"\nif r == (\"yes\" or \"y\") then print(1)", "E005", &format!("{start}`r == \"yes\" or r == \"y\"`"));
    helps("r = 1\nif r != (1 or 2) then print(1)", "E005", &format!("{start}`r != 1 and r != 2`"));
    once("r = \"yes\"\nif r == (\"yes\" or \"y\") then print(1)", "E005");
    ok("r = \"yes\"\nif r == \"yes\" or r == \"y\" then print(1)", "1");
    ok("r = true\nif r == (true or false) then print(1)", "1");
}

#[test]
fn a_power_written_above_the_line() {
    helps("x = 5\nprint(x²)", "E003", "a power is written with `**`: `x ** 2`");
    helps("x = 5\nprint(x³)", "E003", "a power is written with `**`: `x ** 3`");
    helps("print(5²)", "E018", "a power is written with `**`: `5 ** 2`");
    // A name may have this sign.
    ok("x² = 5\nprint(x²)", "5");
}

#[test]
fn the_f_of_python_texts_has_one_help() {
    for code in ["name = \"Ada\"\nprint(f\"Hello {name}\")", "print(f\"Hello\")"] {
        let r = fails(code, "E003");
        assert_eq!(r.stderr.matches("= help:").count(), 1, "{}", r.stderr);
        helps(code, "E003", "Rythme texts put values in by themselves");
    }
    helps("print(f \"a\")", "E003", "define it before using it");
}

#[test]
fn words_that_rythme_does_not_have() {
    helps("x = 3\npass", "E003", "Rythme has no `pass`: take it away");
    once("if true then\n  pass\nend", "E003");
    helps("fn f(x)\n  pass\nend\nprint(f(1))", "E003", "Rythme has no `pass`: take it away");
    ok("fn f(x)\nend\nfn g() = ()\nprint(f(1) g())", "() ()");
    helps("x = 3\ndel x", "E001", "Rythme has no `del`: take this line away");
    helps("xs = [1]\ndel xs[0]", "E001", "Rythme has no `del`: take this line away");
    helps("x = 3\nglobal x\nprint(x)", "E001", "Rythme has no `global`: take this line away");
    // A name alone on its line is no text.
    helps("hello", "E003", "define it before using it");
    // These are names like others.
    ok("pass = 3\nfn del(x) = x\nglobal = 2\nprint(pass del(1) global)", "3 1 2");
}

#[test]
fn french_words() {
    for (code, name) in [
        ("imprimer(\"a\")", "print"),
        ("montrer(\"a\")", "print"),
        ("alert(\"a\")", "print"),
        ("prompt(\"a\")", "input"),
        ("print(nombre(\"4\"))", "int"),
        ("print(majuscule(\"a\"))", "upper"),
    ] {
        helps(code, "E003", &format!("in Rythme, this is called `{name}`"));
    }
    helps("print(true et false)", "E003", "`et` is written `and`");
    helps("x = true et false", "E001", "`et` is written `and`");
    helps("print(true ou false)", "E003", "`ou` is written `or`");
    helps("if non true then print(1)", "E001", "`non` is written `not`");
    helps("x = non true", "E001", "`non` is written `not`");
    // The answer, not the operator.
    never("print(non)", "E003", "`not`");
    ok("non = 3\net = 4\nprint(non et)", "3 4");
}

#[test]
fn a_dot_does_not_join_texts() {
    let start = "to put two texts together, write `+`: ";
    helps("name = \"Ada\"\nprint(\"Hello \" . name)", "E010", &format!("{start}`\"Hello \" + name`"));
    helps("name = \"Ada\"\nprint(\"Hello \".name)", "E010", &format!("{start}`\"Hello \" + name`"));
    helps("name = \"Ada\"\nprint(name . \" !\")", "E001", &format!("{start}`name + \" !\"`"));
    ok("name = \"Ada\"\nprint(\"Hello \" + name + \" !\" name . upper)", "Hello Ada ! ADA");
    never("print(\"abc\".size2)", "E010", "put two texts together");
}

#[test]
fn the_same_helps_in_french() {
    for (code, help) in [
        ("print([1 2].map(x * 2))", "`map` attend une fonction : `fn(x) = x * 2`"),
        ("x = 5\nprint(x²)", "une puissance s'écrit avec `**` : `x ** 2`"),
        ("print(\"Il a dit \"salut\" à tous\")", "dans un texte, un guillemet s'écrit `\\\"` : `\"Il a dit \\\"salut\\\" à tous\"`"),
        ("fn f(n) = n * 2 - 1\nprint(f({}))", "il doit être de type `Int` ou `Float`"),
        ("pass", "Rythme n'a pas de `pass` : enlevez-le"),
    ] {
        let r = rythme_lang("fr", &["-e", code]);
        assert!(r.stderr.contains(help), "{code}\n{}", r.stderr);
    }
}

/// The list that the parser and the helps read (`crates/rythme-syntax/src/names.rs`).
#[test]
fn the_names_are_those_of_the_functions() {
    use rythme::builtins::BUILTINS;
    use rythme::names::{is_builtin, NAMES};
    let mut names: Vec<&str> = BUILTINS.iter().map(|b| b.name).collect();
    names.sort_unstable();
    names.dedup();
    let missing: Vec<_> = names.iter().filter(|n| !NAMES.contains(n)).collect();
    let extra: Vec<_> = NAMES.iter().filter(|n| !names.contains(n)).collect();
    assert!(missing.is_empty() && extra.is_empty(), "crates/rythme-syntax/src/names.rs: to add {missing:?}, to remove {extra:?}");
    assert!(NAMES.windows(2).all(|w| w[0] < w[1]), "crates/rythme-syntax/src/names.rs: the names must be in the order of their bytes");
    assert!(names.iter().all(|n| is_builtin(n)) && !is_builtin("puts") && !is_builtin(""));
}

/// The parts of Rythme always have the version of `rythme`.
#[test]
fn every_part_has_the_same_version() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let version = format!("version = \"{}\"", env!("CARGO_PKG_VERSION"));
    for part in ["macros", "crates/rythme-base", "crates/rythme-syntax", "crates/rythme-vm"] {
        let text = std::fs::read_to_string(root.join(part).join("Cargo.toml")).unwrap();
        for line in text.lines().filter(|l| l.starts_with("version = ") || l.contains("path = \"../")) {
            assert!(line.contains(&version), "{part}/Cargo.toml: {line}\nexpected {version}");
        }
    }
}
