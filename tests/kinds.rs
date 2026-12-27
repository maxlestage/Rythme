//! The helps of the errors about the kind of a value: what they tell a
//! newcomer to write, before running (the checker) and while running, and
//! the near cases that keep their own help.

mod common;

use common::{fails, ok, rythme, rythme_lang};

/// The values whose kinds the checker does not know: the error comes while running.
const VALUES: &str = "v = [Some(3) Err(\"no\") \"4\" [1] {year: 2026 month: 1 day: 2} 2.5 7]\n";

/// The program fails with this error, and one of its helps is exactly `help`.
#[track_caller]
fn helps(code: &str, error: &str, help: &str) -> String {
    let r = fails(code, error);
    let line = format!("= help: {help}\n");
    assert!(r.stderr.contains(&line), "expected `{line}` for:\n{code}\n{}", r.stderr);
    r.stderr
}

/// The same, and it is the only help.
#[track_caller]
fn only_help(code: &str, error: &str, help: &str) {
    let shown = helps(code, error, help);
    assert_eq!(shown.matches("= help: ").count(), 1, "for:\n{code}\n{shown}");
}

const OPTION: &str =
    "an Option is `Some(value)` or `None`: `unwrap_or(x 0)` takes the value, or `0` if there is none (`match` handles both cases)";

#[test]
fn an_option_in_a_calculation() {
    only_help("x = first([1 2])\nprint(x + 1)", "E005", OPTION);
    only_help("x = first([1 2])\nprint(2 * x)", "E005", OPTION);
    only_help("x = first([1 2])\nprint(x > 2)", "E005", OPTION);
    only_help("x = first([1 2])\nprint(-x)", "E005", OPTION);
    only_help("x = first([1 2])\nprint([1 2][x])", "E005", OPTION);
    only_help("x = first([1 2])\nprint(1..x)", "E005", OPTION);
    only_help("x = first([1 2])\nprint(\"a\" + x)", "E005", OPTION);
    helps("x = first([1 2])\nprint(x[0])", "E005", OPTION);
    helps("x = first([1 2])\nprint(len(x))", "E005", OPTION);
    // The names of the code, and a value of the kind inside.
    helps(
        "print(parse_int(\"3\") * 2)",
        "E005",
        "a Result is `Ok(value)` or `Err(why)`: `unwrap_or(parse_int(\"3\") 0)` takes the value, or `0` after a failure (`match` handles both cases)",
    );
    helps(
        "print(len(read_file(\"x\")))",
        "E005",
        "a Result is `Ok(value)` or `Err(why)`: `unwrap_or(read_file(\"x\") \"\")` takes the value, or `\"\"` after a failure (`match` handles both cases)",
    );
    // A parenthesis in a text is not one of the code.
    helps(
        "print(len(read_file(\"(\")))",
        "E005",
        "a Result is `Ok(value)` or `Err(why)`: `unwrap_or(read_file(\"(\") \"\")` takes the value, or `\"\"` after a failure (`match` handles both cases)",
    );
    // A field of what is inside.
    helps(
        "people = [{name: \"Ada\"}]\np = find(people fn(p) = p.name == \"Ada\")\nprint(p.name)",
        "E010",
        "an Option is `Some(value)` or `None`: `unwrap_or(p default)` takes the value, or `default` if there is none (`match` handles both cases)",
    );
    // What the help says works.
    ok("x = first([1 2])\nprint(unwrap_or(x 0) + 1)", "2");
}

#[test]
fn an_option_while_running() {
    only_help(&format!("{VALUES}x = v[0]\nprint(x + 1)"), "E005", OPTION);
    only_help(&format!("{VALUES}x = v[0]\nprint(1 - x)"), "E005", OPTION);
    only_help(&format!("{VALUES}x = v[0]\nprint(x > 1)"), "E005", OPTION);
    only_help(&format!("{VALUES}x = v[3]\nprint(x > 1)"), "E005", "only values of the same kind can be compared");
    only_help(&format!("{VALUES}x = v[0]\nprint(-x)"), "E005", OPTION);
    only_help(&format!("{VALUES}x = v[0]\nprint([1][x])"), "E005", OPTION);
    only_help(&format!("{VALUES}x = v[0]\nprint(0..x)"), "E005", OPTION);
    helps(&format!("{VALUES}x = v[0]\nprint(x[0])"), "E005", OPTION);
    helps(&format!("{VALUES}x = v[0]\nprint(len(x))"), "E005", OPTION);
    only_help(
        &format!("{VALUES}x = v[1]\nprint(x + 1)"),
        "E005",
        "a Result is `Ok(value)` or `Err(why)`: `unwrap_or(x 0)` takes the value, or `0` after a failure (`match` handles both cases)",
    );
}

#[test]
fn the_first_element_itself() {
    helps("q = [1 2]\nprint(first(q) + 1)", "E005", "`q[0]` gives the element itself (an error if there is none)");
    helps("q = [1 2]\nprint(1 + q.last())", "E005", "`q[-1]` gives the element itself (an error if there is none)");
    ok("q = [1 2]\nprint(q[0] + 1)", "2");
}

#[test]
fn a_loop_over_a_result() {
    let shown = fails("for line in read_file(\"input.txt\") do print(line)", "E005").stderr;
    assert!(shown.contains("\n        for line in lines(unwrap_or(read_file(\"input.txt\") \"\")) do ... end\n"), "{shown}");
    assert!(!shown.contains("a loop is written"), "{shown}");
    // Another value keeps the form of a loop.
    helps("for x in 5 do print(x)", "E005", "a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5");
}

#[test]
fn a_typed_number_is_converted_before_it_is_repeated() {
    let convert = "convert the text to a number first, with `int(t)` or `float(t)`";
    let repeat = "to repeat a text or a list, use `repeat(x n)`";
    for code in ["t = input(\"\")\nprint(t * 2)".to_string(), format!("{VALUES}t = v[2]\nprint(t * 2)")] {
        let shown = helps(&code, "E005", convert);
        assert!(shown.find(convert) < shown.find(repeat), "{shown}");
    }
    only_help("print(\"*\" * 3)", "E005", repeat);
    only_help(&format!("{VALUES}print(\"*\" * v[6])"), "E005", repeat);
    only_help(&format!("{VALUES}t = v[2]\nfn f(x) = \"a\" * x\nprint(f(t))"), "E005", repeat);
    only_help("print([1] * 3)", "E005", repeat);
    only_help(&format!("{VALUES}t = v[3]\nprint(t * 2)"), "E005", repeat);
}

#[test]
fn adding_an_element_to_a_list() {
    only_help("xs = []\nxs += \"pain\"", "E005", "to add an element to a list: `xs = push(xs \"pain\")`");
    only_help("xs = [1]\nxs += 2", "E005", "to add an element to a list: `xs = push(xs 2)`");
    only_help(&format!("{VALUES}xs = v[3]\nxs += \"a\""), "E005", "to add an element to a list: `xs = push(xs \"a\")`");
    ok("xs = []\nxs = push(xs \"pain\")\nprint(xs)", "[\"pain\"]");
    only_help("print([1] + 2)", "E005", "to add one element to a list, use `push(list x)` or `[..list x]`");
    // Building a text: the braces.
    only_help(
        "xs = [1]\nprint(\"All: \" + xs)",
        "E005",
        "to build a text with a value inside, use braces: \"total: {x}\"\n      or convert the value first: text(x)",
    );
}

#[test]
fn a_comparison_is_repeated_after_or() {
    only_help(
        "r = \"a\"\nif r == \"Paris\" or \"paris\" then print(1)",
        "E005",
        "write the whole comparison again: `r == \"Paris\" or r == \"paris\"`",
    );
    only_help("n = 1\nif n != 1 or 2 then print(1)", "E005", "write the whole comparison again: `n != 1 and n != 2`");
    // Nothing to repeat: the help of any condition.
    let compare = "compare it explicitly, for example `x != 0` or `x > 0`";
    only_help("r = \"a\"\nif r == \"b\" or len(r) then print(1)", "E005", compare);
    only_help("r = \"a\"\nif r == \"b\" or 12 then print(1)", "E005", compare);
    only_help("n = 1\nif n == 1 and 2 then print(1)", "E005", compare);
    only_help("r = \"a\"\nif r then print(1)", "E005", "to test if it is empty, use `is_empty(x)` or `not is_empty(x)`");
}

#[test]
fn two_dates() {
    let d = "d = {year: 2026 month: 12 day: 1}\n";
    only_help(&format!("{d}print(today() > d)"), "E005", "to compare two dates: `days_between(d today()) > 0`");
    only_help(&format!("{d}print(now() < d)"), "E005", "to compare two dates: `seconds_between(d now()) < 0`");
    only_help(&format!("{d}print(today() - d)"), "E005", "between two dates, use `days_between`: `days_between(d today())`");
    only_help(&format!("{VALUES}a = v[4]\nb = a\nprint(a >= b)"), "E005", "to compare two dates: `days_between(b a) >= 0`");
    helps(&format!("{d}print(sort([d d]))"), "E005", "for dates: `sort_by(list format_date)`");
    ok(&format!("{d}e = {{year: 2025 month: 1 day: 1}}\nprint(days_between(e d) > 0 sort_by([d e] format_date)[0].year)"), "true 2025");
    // Other records have no order, and no help about dates.
    let shown = fails("print({a: 1} > {a: 2})", "E005").stderr;
    assert!(!shown.contains("days_between"), "{shown}");
}

#[test]
fn a_default_for_get() {
    helps("d = dict()\nprint(d.get(\"a\", 0))", "E004", "with a default value: `unwrap_or(get(d \"a\") 0)`");
    ok("d = dict()\nprint(unwrap_or(get(d \"a\") 0))", "0");
    only_help("print(get([1]))", "E004", "usage: `get(x key)`");
}

#[test]
fn sorting_records() {
    let users = "users = [{name: \"A\" age: 3} {name: \"B\" age: 2}]\n";
    let one = "to choose what to sort by, give a function of one element: ";
    helps(&format!("{users}print(users.sort(fn(a b) = a.age - b.age))"), "E004", &format!("{one}`sort_by(users fn(a) = a.age)`"));
    helps(&format!("{users}print(users.sort(fn(a b) = b.age - a.age))"), "E004", &format!("{one}`sort_by_desc(users fn(a) = a.age)`"));
    helps(&format!("{users}print(sort(users fn(u) = u.age))"), "E004", &format!("{one}`sort_by(users fn(u) = u.age)`"));
    only_help(&format!("{users}print(sort(users \"age\"))"), "E004", "usage: `sort(list)`");
    only_help(&format!("{users}print(sort(users))"), "E005", "records have no order: choose a field, like `sort_by(list fn(x) = x.name)`");
    only_help("print(max([{a: 1} {a: 2}]))", "E005", "records have no order: choose a field, like `max_by(list fn(x) = x.a)`");
    only_help("print(sort([1 \"a\"]))", "E005", "all the elements must be of the same kind: all numbers, or all texts...");
}

#[test]
fn a_whole_number_for_an_index() {
    let xs = "xs = [1 3 5 7]\nlo = 0\nhi = 3\n";
    only_help(&format!("{xs}print(xs[(lo + hi) / 2])"), "E005", "`/` always gives a Float: `(lo + hi) // 2` divides in whole numbers");
    only_help(&format!("{xs}print(1..len(xs) / 2)"), "E005", "`/` always gives a Float: `len(xs) // 2` divides in whole numbers");
    let cut = "`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int(mid)`";
    only_help(&format!("{xs}mid = (lo + hi) / 2\nprint(xs[mid])"), "E005", cut);
    only_help(&format!("{VALUES}mid = v[5]\nprint([1 2][mid])"), "E005", cut);
    only_help(&format!("{VALUES}mid = v[5]\nprint(0..mid)"), "E005", cut);
    // A number written there was not divided.
    only_help("print(1.5..3)", "E005", "example: `1..10` is the list of the numbers from 1 to 10");
    assert!(!fails("print([1 2][1.5])", "E005").stderr.contains("help: `/`"));
    assert!(!fails("v = [1.5 [1 2]]\nprint(v[1][-1.5])", "E005").stderr.contains("help: `/`"));
    only_help("print(1..\"a\")", "E005", "example: `1..10` is the list of the numbers from 1 to 10");
}

#[test]
fn a_range_includes_its_end() {
    let help = "if `i` comes from a range: it includes its end, so write `0..len(xs) - 1`";
    helps("xs = [3 1 2]\nfor i in 0..len(xs) do print(xs[i])", "E007", help);
    helps("xs = [3 1 2]\nfor i in 0..len(xs) do xs = set_at(xs i 0)", "E007", help);
    for code in ["xs = [1]\nprint(xs[1])", "xs = [1]\nprint(xs[len(xs)])", "xs = [1]\ni = 5\nprint(xs[i])", "xs = []\ni = 0\nprint(xs[i])"]
    {
        let shown = fails(code, "E007").stderr;
        assert!(!shown.contains("range: it"), "{code}\n{shown}");
    }
    // Every way to write the call names the list and the position.
    helps("xs = [1 2 3]\nbest = 9\nfor i in 0..len(xs) do xs = xs |> set_at(i best)", "E007", help);
    helps("xs = [1 2 3]\nfor i in 0..len(xs) do xs = xs.set_at(i 0)", "E007", help);
    helps("xs = [1 2 3]\nfor i in 0..len(xs) do xs = xs |> update_at(i fn(x) = x + 1)", "E007", help);
    helps("xs = [1 2 3]\nfor i in 0..len(xs) do xs = set_at(xs i -1)", "E007", help);
    helps("xs = [1 2 3]\nfor i in 0..len(xs) do xs = set_at(xs, i, (i + 1) * 2)", "E007", help);
    // Not when the position is computed, nor when it cannot be told.
    for call in [
        "set_at(xs i + 1 0)",
        "xs |> set_at(i + 1 0)",
        "xs.set_at(i + 1 0)",
        "set_at(xs i+1 0)",
        "xs |> push(i) |> set_at(j 0)",
        "set_at(push(xs i) j 0)",
    ] {
        let code = format!("xs = [1 2 3]\nfor i in 0..len(xs) - 1 do\n  j = i + 4\n  xs = {call}\nend");
        let shown = fails(&code, "E007").stderr;
        assert!(!shown.contains("range: it"), "{code}\n{shown}");
    }
    let includes = "`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`";
    helps("for i in 0..<3 do print(i)", "E001", includes);
    helps("for i in 0..=3 do print(i)", "E001", includes);
}

#[test]
fn a_value_of_my_type_is_built_again() {
    let item = "type Item = Item(name qty)\ni = Item(\"a\" 1)\n";
    let again = "a value of type `Item` is not a record: build it again, with its constructor: ";
    only_help(&format!("{item}print({{..i qty: 2}})"), "E005", &format!("{again}`Item(i.name 2)`"));
    helps(&format!("{item}print(put(i \"qty\" i.qty + 1))"), "E005", &format!("{again}`Item(i.name i.qty + 1)`"));
    helps(&format!("{item}w = [i 3]\nprint({{..w[0] qty: 2}})"), "E005", &format!("{again}`Item(name qty)`"));
    ok(&format!("{item}print(Item(i.name i.qty + 1))"), "Item(\"a\" 2)");
    let r = fails(&format!("{item}i.qty = 2"), "E005").stderr;
    assert!(
        r.contains("a part of a value of type `Item` cannot get a new value") && r.contains(&format!("{again}`Item(i.name 2)`")),
        "{r}"
    );
    // With the types of the fields, and another variant.
    let r = fails("type S = A | R(w: Int, h: List(Int))\ns = R(1 [2])\ns.h = []", "E005").stderr;
    assert!(r.contains("`R(s.w [])`"), "{r}");
    let r = fails(&format!("{item}i.qty += 2"), "E005").stderr;
    assert!(r.contains(&format!("{again}`Item(name qty)`")), "{r}");
    // A record that has this field.
    ok(&format!("{item}r = {{qty: 1}}\nr.qty = 2\nprint(r)"), "{qty: 2}");
    // A field that the constructor does not have.
    let r = fails(&format!("{item}print({{..i price: 2}})"), "E005").stderr;
    assert!(!r.contains("build it again"), "{r}");
}

#[test]
fn an_empty_record_is_not_a_dict() {
    let shown = helps(
        "counts = {}\nfor w in [\"a\"] do counts = put(counts w 1)\nfor w n in counts do print(w n)",
        "E005",
        "for keys that are data, use a dict: start with `dict()`, not `{}` (an empty record), or write `for key value in dict(record) do`",
    );
    assert!(shown.contains("`entries(record)`") && !shown.contains("a loop is written"), "{shown}");
    ok("for k v in dict({a: 1}) do print(k v)", "a 1");
    only_help("a = {1: \"a\"}", "E001", "the fields of a record are names; for any other key, use a dict: `dict([[1 \"a\"]])`");
    only_help("a = {-1: \"a\"}", "E001", "the fields of a record are names; for any other key, use a dict: `dict([[1 \"a\"]])`");
}

#[test]
fn a_decimal_comma_in_a_text() {
    helps(
        "print(float(\"45,50\"))",
        "E022",
        "decimal numbers are written with a point: `45.50`; to accept a comma too: `float(replace(t \",\" \".\"))`",
    );
    helps(
        "print(int(\"4,5\"))",
        "E022",
        "decimal numbers are written with a point: `4.5`; to accept a comma too: `int(replace(t \",\" \".\"))`",
    );
    ok("t = \"45,50\"\nprint(float(replace(t \",\" \".\")) int(replace(\"4,5\" \",\" \".\")))", "45.5 4");
    for text in ["a,b", "1,2,3", "12 euros", ""] {
        let shown = fails(&format!("print(float(\"{text}\"))"), "E022").stderr;
        assert!(!shown.contains("a point"), "{shown}");
    }
}

#[test]
fn the_end_of_the_input() {
    only_help("print(input(\"\"))", "E017", "to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`");
}

#[test]
fn collect_and_all_ok() {
    let shown = fails("print(collect([Ok(1)]))", "E003").stderr;
    assert!(shown.contains("use `map`\n      for a list of Results, `all_ok(list)` gives one Result\n"), "{shown}");
}

#[test]
fn the_pages_say_it_too() {
    for (page, text) in [
        ("types", "i = Item(i.name 2)"),
        ("dicts", "counts = dict()                 # {} is an empty record, not a dict"),
        ("dates", "sort_by(dates format_date)"),
        ("lists", "sort_by(people fn(p) = p.age)"),
        ("essentials", "7 // 2   7 % 2"),
        ("javascript", "sort_by(a fn(x) = x.age)"),
        ("//", "//"),
        ("division", "//"),
        ("operators", "//"),
        ("get", "unwrap_or(get({a: 1} \"b\") 0)   # 0"),
    ] {
        let r = rythme(&["help", page]);
        assert!(r.code == 0 && r.stdout.contains(text), "{page}\n{}", r.stdout);
    }
    for (code, text) in [
        ("E005", "unwrap_or(parse_int(\"3\") 0) * 2"),
        ("E007", "0..len(xs) - 1"),
        ("E017", "input_lines()"),
        ("e022", "float(replace(t \",\" \".\"))"),
    ] {
        let r = rythme(&["explain", code]);
        assert!(r.code == 0 && r.stdout.contains(text), "{code}\n{}", r.stdout);
    }
}

#[test]
fn in_french() {
    let help = |code: &str| {
        let r = rythme_lang("fr", &["-e", code]);
        assert_eq!(r.code, 1, "{}", r.stderr);
        r.stderr
    };
    let shown = help("p = index_of(\"abc\" \"b\")\nprint(p + 1)");
    let line = "= aide: une Option est `Some(valeur)` ou `None` : `unwrap_or(p 0)` prend la valeur, ou `0` s'il n'y en a pas (`match` traite les deux cas)\n";
    assert!(shown.contains(line), "{shown}");
    let shown = help("courses = []\ncourses += \"pain\"");
    assert!(shown.contains("= aide: pour ajouter un élément à une liste : `courses = push(courses \"pain\")`\n"), "{shown}");
}
