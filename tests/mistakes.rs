//! What a beginner writes by mistake, or as in another language: the error is
//! at the right place, and its help is the code to write (`crates/rythme-syntax/src/mistakes.rs`).

mod common;

use common::{fails, ok, rythme, rythme_lang, warns};

/// The code does not run: its first error is `at` (line:column), and says `texts`.
#[track_caller]
fn says(code: &str, at: &str, texts: &[&str]) {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 1, "code:\n{code}\nstdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    let place = r.stderr.lines().find(|l| l.contains("--> ")).unwrap_or("");
    assert!(place.ends_with(&format!(":{at}")), "expected {at} for:\n{code}\nstderr:\n{}", r.stderr);
    for text in texts {
        assert!(r.stderr.contains(text), "expected `{text}` for:\n{code}\nstderr:\n{}", r.stderr);
    }
}

/// The code does not run, and `text` is not said: it would be a false help.
#[track_caller]
fn never_says(code: &str, text: &str) {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 1, "code:\n{code}\nstdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    assert!(!r.stderr.contains(text), "`{text}` is wrong for:\n{code}\nstderr:\n{}", r.stderr);
}

/// `rythme fix` on this code: the code it writes.
fn fixed(name: &str, code: &str) -> String {
    let file = std::env::temp_dir().join(format!("rythme-mistakes-{}-{name}.ry", std::process::id()));
    std::fs::write(&file, code).unwrap();
    for _ in 0..3 {
        rythme(&["fix", &file.to_string_lossy()]);
    }
    let new = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    new
}

// ----- brackets -----------------------------------------------------------------

#[test]
fn a_bracket_never_closed_is_shown_where_it_opens() {
    says("print(\"Zoe\"\nprint(\"a\")\nprint(\"b\")", "1:6", &["missing `)`", "this `(` is never closed", "add `)` at the end of line 1"]);
    // Whatever the code after it looks like.
    says("for i in 1..3 do\n  print(repeat(\"*\" i)\nend", "2:8", &["add `)` at the end of line 2"]);
    says("n = int(input(\"N : \")\nif n > 3 then\n  print(\"big\")\nend", "1:8", &["add `)` at the end of line 1"]);
    says("n = int(input(\"N : \")\nprint(n)\nn = n + 1\nprint(n)", "1:8", &["add `)` at the end of line 1"]);
    never_says("n = int(input(\"N : \")\nprint(n)\nn = n + 1", "named arguments");
    says("print(len(\"abc\"\nprint(1)", "1:10", &["missing `))`", "add `))` at the end of line 1"]);
    says("p = {name: \"Ada\"\nprint(p)", "1:5", &["add `}` at the end of line 1"]);
    // The indentation says which lines are inside.
    says("x = [\n  1\n  2\ny = 3\nprint(x)", "1:5", &["add `]` at the end of line 3"]);
    says("each([1 2] fn(x)\n  print(x)\nend\nprint(3)", "1:5", &["add `)` at the end of line 3"]);
    says("fn f(a, b\n  a + b\nend\nprint(f(1 2))", "1:5", &["add `)` at the end of line 1"]);
    says("fn f(a, b = a + b\nprint(f(1 2))", "1:5", &["add `)` before `=`"]);
    let r = rythme_lang("fr", &["-e", "print(\"Zoe\"\nprint(\"a\")"]);
    assert!(r.stderr.contains("il manque `)`") && r.stderr.contains("ajoutez `)` à la fin de la ligne 1"), "{}", r.stderr);
}

#[test]
fn an_error_inside_a_closed_bracket_keeps_its_place() {
    says("x = [\n  1\n  2 = 3\n  4\n]", "3:5", &["expected `,` or `]`, found `=`"]);
    says("print(1 2 = 3)", "1:11", &["Rythme has no named arguments"]);
    says("print([1 2)", "1:11", &["expected `,` or `]`, found `)`"]);
    says("if len(\"abc\" > 2 then\n  print(1)\nend", "1:18", &["opened here"]);
    // The `end` of a function is missing, not its `)`.
    says("each([1 2]\n  fn(x)\n    print(x)", "2:3", &["missing `end` to close this `fn`"]);
}

// ----- ends ---------------------------------------------------------------------

#[test]
fn a_line_under_an_else_without_end_is_noticed() {
    let code = "age = 20\nif age >= 18 then\n  print(\"adult\")\nelse\n  print(\"minor\")\n  print(\"no entry\")";
    let r = warns(code, "W013");
    assert_eq!(r.stdout, "adult\nno entry\n");
    assert!(r.stderr.contains(":6:3") && r.stderr.contains("add `end` after the last line of the `if`"), "{}", r.stderr);
    warns("fn f(x)\n  if x > 1 then\n    1\n  else if x > 0 then\n    2\n  else\n    print(\"a\")\n    3\nend\nprint(f(2))", "W013");
    warns("for i in 1..2 do\n  if i > 1 then\n    print(1)\n  else\n    print(2)\n    print(3)\nend", "W013");
    for code in [
        "if 1 > 2 then\n  print(1)\nelse\n  print(2)\nprint(3)",
        "if 1 > 2 then\n  print(1)\nelse\n  print(2)\n  print(3)\nend",
        "x = if 1 > 2 then\n  1\nelse\n  2\nprint(x)",
        "x = if 1 > 2 then 1\n    else 2\nprint(x)",
        "for i in 1..2 do\n  if i > 1 then print(1) else print(2)\n  print(3)\nend",
        "fn f(x)\n  if x > 1 then\n    1\n  else\n    2\nend\nprint(f(1))",
    ] {
        let r = rythme(&["-e", code]);
        assert_eq!((r.code, r.stderr.as_str()), (0, ""), "{code}");
    }
    assert!(rythme(&["explain", "W013"]).stdout.contains("W013 — A line outside the `else`"));
}

#[test]
fn an_end_says_what_is_missing() {
    says("fn f(x)\n  x +\nend\nprint(f(1))", "2:5", &["a value is missing after `+`"]);
    says("x = 3\nx =", "2:3", &["a value is missing after `=`"]);
    never_says("fn f(x)\n  x +\nend", "closes nothing");
    never_says("print(\"a\", end=\"\")", "closes nothing");
    // The `end` of an `if` around another is missing.
    let nested = "x = 3\nif x > 1 then\n  print(1)\nelse\n  if x > 0 then\n    print(2)\n  else\n    print(4)\n  end\nprint(5)";
    says(nested, "2:1", &["missing `end` to close this `if`"]);
    // One too many.
    says("if 3 > 2 then print(\"a\")\nend", "2:1", &["this `end` closes nothing"]);
    says("for i in 1..3 do\nend\nend", "3:1", &["this `end` closes nothing"]);
}

// ----- keywords of other languages ------------------------------------------------

#[test]
fn french_keywords_give_one_error() {
    says("si 3 > 2 alors\n  print(1)\nsinon\n  print(2)\nfin", "1:1", &["the keywords of Rythme are in English", "`si` is written `if`"]);
    let r = rythme_lang("fr", &["-e", "pour i in 1..3 do\n  print(i)\nend"]);
    assert!(r.stderr.contains("`pour` s'écrit `for`") && r.stderr.matches("erreur[").count() == 1, "{}", r.stderr);
    says("si (3 > 2) alors\n  print(1)\nfin", "1:1", &["`si` is written `if`"]);
    says("x = 1\ntant que x < 3 faire\n  x += 1\nfin", "2:1", &["`tant que` is written `while`"]);
    says("if 3 > 2 then\n  print(1)\nsinon si 2 > 1 then\n  print(2)\nend", "3:1", &["`sinon si` is written `else if`"]);
    says("for i in 1..3 do\n  print(i)\nfin", "3:1", &["`fin` is written `end`"]);
    says("if 3 > 2 then\n  print(1)\nelse\n  print(2)\nfin", "5:1", &["`fin` is written `end`"]);
    says("for i dans 1..3 do\n  print(i)\nend", "1:12", &["`dans` is written `in`"]);
    says("if 3 > 1 et 3 < 5 then print(1)", "1:10", &["`et` is written `and`"]);
    says("if 3 > 1 alors print(1)", "1:10", &["`alors` is written `then`"]);
    says("fonction f(x) = x\nprint(f(2))", "1:1", &["a function starts with `fn`, not with `fonction`", "write `fn f(x) = x`"]);
    let new = fixed("french", "si 3 > 2 alors\n  print(1)\nsinon\n  print(2)\nfin\n");
    assert_eq!(new, "if 3 > 2 then\n  print(1)\nelse\n  print(2)\nend\n");
}

#[test]
fn these_words_stay_names() {
    ok("fin = 3\npour = 1\nfor si in pour..fin do print(si)\nprint(fin)", "1\n2\n3\n3");
    ok("elseif = 3\nstruct = 4\nfunc = fn(x) = x\nprint(func(elseif + struct))", "7");
    ok("fn pour(x) = x\nfn in(x) = x\nis = 2\nprint(pour(1) in(is))", "1 2");
    // A call without parentheses of a function of the program.
    says("fn pour(x) = x\npour 3", "2:1", &["write `pour(...)`"]);
    // Not a keyword here.
    never_says("i = 0\nwhile i < fin do\n  i += 1\nend", "is written");
}

#[test]
fn elseif_is_two_words() {
    let code = "x = 2\nif x > 2 then\n  print(1)\nelseif x > 1 then\n  print(2)\nend\n";
    says(code, "4:1", &["`elseif` is not used in Rythme", "write `else if`"]);
    says(&code.replace("x > 1", "(x > 1)"), "4:1", &["write `else if`"]);
    says(code.trim_end_matches("end\n"), "4:1", &["write `else if`"]);
    assert_eq!(fixed("elseif", code), code.replace("elseif", "else if"));
}

#[test]
fn functions_and_data_written_as_in_c_or_go() {
    says("func add(a, b)\n  return a + b\nend", "1:1", &["not with `func`", "write `fn add(a b)`, then its lines, then `end`"]);
    says("func add(a int, b int) int {\n  return a + b\n}", "1:1", &["write `fn add(a b)`"]);
    says("int add(int a, int b)\n  return a + b\nend", "1:1", &["not with `int`", "write `fn add(a b)`"]);
    says("String hi(String name) {\n  return name\n}", "1:1", &["write `fn hi(name)`"]);
    says("void foo() {\n  print(1)\n}", "1:1", &["write `fn foo()`"]);
    says("struct Point {\n  x: Int\n}", "1:1", &["`struct` is not used in Rythme", "describe your data with `type`"]);
    says("int x = 3", "1:7", &["write `x = 3`, without `int`"]);
    says("String s = \"a\"", "1:8", &["write `s = \"a\"`, without `String`"]);
    says("fn add(a int, b int)\n  a + b\nend", "1:17", &["the type of a parameter comes after a colon", "`a: Int`"]);
    says("fn same(a a) = a", "1:11", &["use two different names"]);
    // A call without parentheses, as in Rythme 2.
    says("x = \"3\"\nint x", "2:1", &["write `int(...)`"]);
}

// ----- statements -----------------------------------------------------------------

#[test]
fn a_name_is_one_word() {
    says("mon score = 3", "1:11", &["a name is written in one word: `mon_score = 3`"]);
    says("note 1 = 12", "1:8", &["`note_1 = 12`"]);
    says("my best score += 3", "1:15", &["`my_best_score += 3`"]);
    says("ma-note = 12", "1:1", &["`ma_note = 12`"]);
    for code in ["x = 3\ny = 2\nx - y = 1", "x = 3\nx + 1 = 4"] {
        says(code, code.rsplit_once('\n').map_or("", |(a, _)| if a.contains('\n') { "3:1" } else { "2:1" }), &["use `==`"]);
        never_says(code, "one word");
    }
}

#[test]
fn a_comma_between_values() {
    says("price = 45,50", "1:11", &["a decimal number is written with a point: `45.50`"]);
    says("x = 0,125", "1:6", &["`0.125`"]);
    says("x = 1,500", "1:6", &["`1.500`", "without a comma: `1500`"]);
    says("x = 1,234,567", "1:6", &["written without commas: `1234567`"]);
    says("a, b = 1, 2", "1:2", &["`[a b] = [1 2]`"]);
    says("a = 1\nb = 2\na, b = b, a", "3:2", &["`[a b] = [b a]`"]);
    says("a, b = pair()", "1:2", &["`[a b] = pair()`"]);
    says("x = 1, 2", "1:6", &["`x = [1 2]`"]);
    says("fn f(a b)\n  return a, b\nend", "2:11", &["`return [a b]`"]);
    says("xs = [1 2]\nxs[0], xs[1] = xs[1], xs[0]", "2:6", &["`xs = set_at(set_at(xs 0 xs[1]) 1 xs[0])`"]);
    // The same with a pattern.
    let swap = "`xs = set_at(set_at(xs 0 xs[1]) 1 xs[0])`";
    assert!(fails("xs = [1 2]\n[xs[0] xs[1]] = [xs[1] xs[0]]", "E011").stderr.contains(swap));
    let two = fails("xs = [1 2]\nys = [3 4]\n[xs[0] ys[1]] = [ys[1] xs[0]]", "E006").stderr;
    assert!(two.contains("a pattern gives new names, it changes no part of a value"), "{two}");
    let r = fails("[a [b]] = [1 2]", "E006").stderr;
    assert!(!r.contains("a pattern gives new names"), "{r}");
    says("print(1), print(2)", "1:9", &["put each statement on its own line"]);
    // Commas still separate values there.
    ok("print(45,50)\nprint([1,20 0,95])", "45 50\n[1 20 0 95]");
}

#[test]
fn a_condition_after_its_value() {
    says("grade = \"A\" if 95 > 90 else \"B\"", "1:13", &["`grade = if 95 > 90 then \"A\" else \"B\"`"]);
    says("x = 3\nprint(x) if x > 2", "2:10", &["`if x > 2 then print(x)`"]);
    says("fn f(x)\n  return \"A\" if x > 1 else \"B\"\nend", "2:14", &["`return if x > 1 then \"A\" else \"B\"`"]);
    says("fn f(x) = \"A\" if x > 1 else \"B\"", "1:15", &["`fn f(x) = if x > 1 then \"A\" else \"B\"`"]);
    says("print(\"A\" if 95 > 90 else \"B\")", "1:22", &["`if 95 > 90 then \"A\" else \"B\"`"]);
    // Only the form, when the pieces would not mean the same.
    says("x = 3\nx += 1 if x > 2 else 2", "2:8", &["`if condition then value else other_value`"]);
    says("print([1 2 if true else 3])", "1:20", &["`if condition then value else other_value`"]);
}

#[test]
fn three_quotes() {
    says("fn f(x)\n  \"\"\"Adds one.\"\"\"\n  x + 1\nend", "2:5", &["comments start with `#`"]);
    says("x = \"\"\"abc\"\"\"", "1:7", &["a text starts and ends with one `\"`"]);
}

#[test]
fn a_function_on_one_line_does_not_change_a_name() {
    says("total = 0\nfn add(n) = total += n", "2:19", &["`fn add(total n) = total + n`, then `total = add(total ...)`"]);
    says("fn next(x) = x += 1", "1:16", &["`fn next(x) = x + 1`"]);
}

// ----- tests and lists written another way -------------------------------------------

#[test]
fn in_and_is_are_contains_and_equal() {
    says("i = 1\nif i in [1 2] then print(i)", "2:6", &["a list, a text or a dict contains a value", "`contains([1 2] i)`"]);
    says("xs = [1]\nwhile 1 in xs do\n  xs = []\nend", "2:9", &["`contains(xs 1)`"]);
    says("xs = [1]\nif 3 not in xs then print(1)", "2:6", &["`not contains(xs 3)`"]);
    says("xs = [1]\nif true and 1 in xs then print(1)", "2:15", &["`contains(xs 1)`"]);
    says("xs = [1]\nok = 1 in xs", "2:8", &["`contains(xs 1)`"]);
    says("fn f(x xs) = x in xs", "1:16", &["`contains(xs x)`"]);
    says("xs = [1]\nprint(1 in xs)", "2:9", &["`contains(xs x)`"]);
    says("x = None\nif x is None then print(1)", "2:6", &["`x == None`"]);
    says("x = None\nif x is not None then print(1)", "2:6", &["`x != None`"]);
    says("x = 3\nif x plus 3 then print(1)", "2:6", &["an `if` is written"]);
}

#[test]
fn a_list_is_not_built_with_for() {
    says("xs = [1 2]\nprint([x * 2 for x in xs])", "2:14", &["a `for` cannot build a list", "write `map(xs fn(x) = x * 2)`"]);
    says("xs = [1 2]\nprint([x for x in xs if x > 1])", "2:10", &["write `filter(xs fn(x) = x > 1)`"]);
    says("xs = [1 2]\nprint([x * 2 for x in xs if x > 1])", "2:14", &["`filter(xs fn(x) = x > 1) |> map(fn(x) = x * 2)`"]);
    says("d = {x: x*x for x in 1..3}", "1:13", &["`dict(map(1..3 fn(x) = [x x*x]))`"]);
    ok(
        "xs = [1 2 3]\nprint(filter(xs fn(x) = x > 1) |> map(fn(x) = x * 2))\nprint(dict(map(1..2 fn(x) = [x x*x])))",
        "[4 6]\ndict(1 => 1 2 => 4)",
    );
    says("for x in [1 2]\n  print(x)\nend", "1:15", &["a `for` loop is written"]);
}

#[test]
fn the_names_of_a_loop() {
    let count = "for i in 1..10 do` (10 is included)";
    says("for i = 0; i < 9; i += 1 do\n  print(i)\nend", "1:7", &[count]);
    says("for (i = 0; i < 9; i += 1) do\n  print(i)\nend", "1:8", &["write `for i in 0..8 do ... end`"]);
    never_says("for (i = 0; i < 9; i += 1) do\n  print(i)\nend", "named arguments");
    says("for i, x in enumerate([1]) do print(i) end", "1:6", &["`for [i x] in` for a list of pairs", "`for i x in` for a dict"]);
    says("for (i, x) in enumerate([1]) do print(i) end", "1:7", &["`for [i x] in` for a list of pairs"]);
    ok("for [i x] in enumerate([5]) do print(i x)", "0 5");
}

// ----- numbers, money, types --------------------------------------------------------

#[test]
fn percent_and_money() {
    says("print(45 * 15%)", "1:14", &["a value is missing after `%`", "`15%` is written `15 / 100`"]);
    says("print(45 €)", "1:10", &["write the number alone, and put `€` in a text to show it: `\"{price} €\"`"]);
    says("x = $45", "1:5", &["write the number alone"]);
    says("x = $name", "1:5", &["use braces"]);
    let r = rythme_lang("fr", &["-e", "print(45 * )"]);
    assert!(r.stderr.contains("il faut ici une valeur, mais il y a `)`"), "{}", r.stderr);
}

#[test]
fn types_written_with_angle_brackets() {
    says("fn load(p) -> List<Text> = p", "1:19", &["write `List(Text)`"]);
    says("fn load(p: Result<List<Text>, Text>) = p", "1:18", &["write `Result(List(Text) Text)`"]);
    says("fn load(p) -> Int? = p", "1:18", &["write `Option(Int)`"]);
    says("f = fn(x) -> x * 2", "1:11", &["functions use `=`, not `->`"]);
    assert_eq!(fixed("types", "fn f(p) -> List<Text> = p\n"), "fn f(p) -> List(Text) = p\n");
    fails("fn f(x) -> x < 3", "E001");
}

// ----- signs, texts and lines ---------------------------------------------------------

/// The code does not run, and its only help is `help`.
#[track_caller]
fn only_help(code: &str, help: &str) {
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 1, "code:\n{code}\nstdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
    let helps: Vec<&str> = r.stderr.lines().filter_map(|l| l.split_once("= help: ").map(|(_, h)| h)).collect();
    assert_eq!(helps, if help.is_empty() { vec![] } else { vec![help] }, "code:\n{code}\nstderr:\n{}", r.stderr);
}

const OWN_LINE: &str = "put each statement on its own line";
const EQUAL: &str = "to compare two values, use `==`";

#[test]
fn several_statements_on_a_line_are_not_a_list() {
    only_help("x = 5, y = 3", OWN_LINE);
    only_help("name = \"Ada\", age = 12", OWN_LINE);
    only_help("x = 1 y = 2", OWN_LINE);
    only_help("print(1) print(2)", OWN_LINE);
    // One statement: only what is sure.
    only_help("print(\"a\"))", "remove this `)`");
    only_help("print(\"a\"),", "remove this `,`");
    only_help("x = 2 + 3) * 4", "nothing opens this `)`: remove it, or write the missing `(` before it");
    only_help("each([1] fn(x)\n  print(x))", "");
    only_help("name = input \"Name?\"", "to call a function, use parentheses: `input(\"Name?\")`");
    only_help("fn dbl(x) = x * 2\ny = dbl 4", "to call a function, use parentheses: `dbl(4)`");
    only_help("n = len \"abc\" + 1", "to call a function, use parentheses: `len(...)`");
    only_help("price = 10 euros", "");
    only_help("total = 10 plus 5", "");
    only_help("x = new Array(3)", "");
    only_help("Hello, I would like a program", "");
    only_help("if 3 > 2 then print(1) sinon print(2)", "`sinon` is written `else`");
    only_help("If 3 > 2 then print(1)", "`If` is written `if`");
}

#[test]
fn a_change_in_a_function_gives_the_call_to_write() {
    let help = "a function cannot change `total`, it gives the new value back: `fn add(total n) = total + n`, then ";
    only_help("total = 0\nfn add(n) = total += n\nadd(3)", &format!("{help}`total = add(total 3)`"));
    only_help("total = 0\nfn add(n) = total += n", &format!("{help}`total = add(total ...)`"));
    ok("total = 0\nfn add(total n) = total + n\ntotal = add(total 3)\nprint(total)", "3");
}

#[test]
fn a_word_before_a_name() {
    only_help("soit x = 5", "write `x = 5`, without `soit`");
    only_help("set max size = 5", "a name is written in one word: `max_size = 5`");
    only_help("print x = 3", "write `x = 3`, then `print(x)`");
    assert_eq!(fixed("soit", "soit x = 5\nprint(x)\n"), "x = 5\nprint(x)\n");
    // A built-in function may start a name.
    only_help("first name = \"Ada\"", "a name is written in one word: `first_name = \"Ada\"`");
    only_help("max score = 3", "a name is written in one word: `max_score = 3`");
}

#[test]
fn the_block_without_its_end_is_found() {
    let code = "fn average(xs)\n  total = 0\n  for x in xs do\n    total += x\n  return total / len(xs)\nend\nprint(average([1 2 3]))";
    says(code, "3:3", &["missing `end` to close this `for`", "add `end` on its own line, after line 4"]);
    ok(&code.replace("+= x\n", "+= x\n  end\n"), "2.0");
    says("fn f(x)\n  x + 1\nprint(f(1))", "1:1", &["close this `fn`", "after line 2"]);
    says("fn f(x)\n  if x > 1 then\n    print(1)\n  print(2)\nend\nf(3)", "2:3", &["close this `if`", "after line 3"]);
    says("x = [1 2].map(fn(y)\n  y + 1\nprint(x)", "1:15", &["close this `fn`", "after line 2"]);
    says("while true do\n  while false do\n    x = 1\nend\nprint(x)", "2:3", &["close this `while`", "after line 3"]);
    // Nothing more is known without indentation, or at the end of the code.
    let general = "add `end` on its own line after the last line of the block";
    says("for x in [1] do\nprint(x)\nprint(2)", "1:1", &[general]);
    says("fn f(x)\n  for y in x do\n    print(y)", "2:3", &[general]);
    // An `if` without `end` in a function is right.
    ok("fn f(x)\n  if x > 1 then\n    1\n  else\n    2\nend\nprint(f(3))", "1");
}

#[test]
fn several_lines_after_the_equal_of_a_function() {
    let header = |code: &str, at: &str| {
        says(code, at, &["after `=`, a function has only one expression", "write `fn greet(n)`, then its lines, then `end`"]);
        never_says(code, "`==`");
    };
    header("fn greet(n) =\n  msg = \"Hi \" + n\n  print(msg)\nend\ngreet(\"Ada\")", "1:13");
    header("fn greet(n) =\n  print(n)\n  print(n)\nend", "1:13");
    header("fn greet(n) =\n  msg = \"Hi \" + n\n  print(msg)\ngreet(\"Ada\")", "1:13");
    let code = "fn greet(n) =\n  msg = \"Hi \" + n\n  print(msg)\nend\ngreet(\"Ada\")\n";
    assert_eq!(fixed("lines", code), code.replace(" =\n", "\n"));
    ok(&code.replace(" =\n", "\n"), "Hi Ada");
    // One expression: a comparison.
    only_help("fn same(x y) =\n  x = y", EQUAL);
    says("fn f(x) = x\nend", "2:1", &["this `end` closes nothing"]);
    ok("fn f(x) =\n  x + 1\nprint(f(1))", "2");
}

#[test]
fn a_type_of_result_then_a_colon_or_a_brace() {
    says("fn f(x: Int) -> Int:\n  return x", "1:20", &["found `:`", "does not use `:` to start a block"]);
    says("fn f(x: Int) -> Int {\n  return x\n}", "1:21", &["found `{`", "does not use braces for blocks"]);
    never_says("fn f(x: Int) -> Int:\n  return x", "not `->`");
    says("fn f(x) -> x * 2", "1:9", &["functions use `=`, not `->`"]);
    says("fn f(x) => x * 2", "1:9", &["functions use `=`, not `=>`"]);
    ok("fn f(x: Int) -> Int = x\nfn g(x) -> Int\n  return x\nend\nprint(f(1) g(2))", "1 2");
}

#[test]
fn signs_in_the_wrong_order() {
    only_help("x = 3\nif x =< 2 then print(1)", "`=<` is written `<=`");
    only_help("x = 3\nprint(x =< 2)", "`=<` is written `<=`");
    only_help("x = 3\nif x => 2 then print(1)", "`=>` is written `>=`");
    only_help("x = 3\nwhile x => 2 do x -= 1", "`=>` is written `>=`");
    assert_eq!(fixed("signs", "x = 3\nif x =< 3 and x >= 2 then print(1)\n"), "x = 3\nif x <= 3 and x >= 2 then print(1)\n");
    never_says("if any([1] x => x > 2) then print(1)", "`>=`");
    only_help("name := \"Marie\"", "write `name = \"Marie\"`");
    assert_eq!(fixed("walrus", "name := \"Marie\"\nn:= 2\n"), "name = \"Marie\"\nn = 2\n");
    only_help("a = b = 3", "write `b = 3`, then `a = b`");
    only_help("a = b = c = 3", "write `c = 3; b = c; a = b`");
    ok("c = 3; b = c; a = b\nprint(a)", "3");
    // `x` has a value already: maybe a comparison.
    says("x = 5\nsame = x = 5", "2:10", &["write `x = 5`, then `same = x`", EQUAL]);
    says("x = 3\nif x = 3 then print(1)", "2:6", &[EQUAL]);
}

#[test]
fn loops_of_javascript_and_c() {
    only_help("for (const n of [1,2,3]) do print(n)", "write `for n in [1,2,3] do ... end`");
    only_help("for (const [k, v] of xs) {\n}", "write `for [k, v] in xs do ... end`");
    only_help("for (String s : names) {\n}", "write `for s in names do ... end`");
    only_help("for (let i = 0; i < 10; i++) {\n  print(i)\n}", "write `for i in 0..9 do ... end`");
    only_help("for (int i = 1; i <= n; i++) {\n  print(i)\n}", "write `for i in 1..n do ... end`");
    only_help("for (let i = 0; i < n; i += 2) {\n}", "write `for i in 0..n - 1 |> step_by(2) do ... end`");
    ok("n = 4\nfor i in 0..n - 1 |> step_by(2) do print(i)", "0\n2");
    says("for (let i = 9; i > 0; i--) {\n}", "1:6", &["to count, write `for i in 1..10 do`"]);
    // The places in JavaScript, not the elements; and only the parentheses.
    says("for (const i in xs) {\n}", "1:6", &["needs no parentheses or braces"]);
    says("for (x in [1]) {\n  print(x)\n}", "1:8", &["needs no parentheses or braces"]);
    only_help("for n of [1,2,3] do print(n)", "`of` is written `in`");
    assert_eq!(fixed("of", "for n of [1 2] do print(n)\n"), "for n in [1 2] do print(n)\n");
    ok("for of in [1 2] do print(of)", "1\n2");
}

#[test]
fn a_quote_too_many_or_missing() {
    let extra = "remove this `\"`, which opens another text";
    only_help("score = 10\nprint(\"Score: \" score\")", extra);
    only_help("score = 10\nprint(\"Score: \" score\")\nprint(\"b\")", extra);
    only_help("print(\"hello\"\")", extra);
    only_help("print(Hello world\")", "if it is a text, write it between quotes: `\"Hello world\"`");
    for code in ["print(\"hello)", "print(\")", "x = [\"a\" \"b]", "x = \"\"\"abc", "x = \"a\" + \""] {
        only_help(code, "add a `\"` at the end of the text");
    }
}

#[test]
fn a_text_without_its_quotes() {
    let quotes = |text: &str| format!("if it is a text, write it between quotes: `\"{text}\"`");
    only_help("print(Hello world!)", &quotes("Hello world!"));
    only_help("x = Hello !", &quotes("Hello !"));
    only_help("print(5!)", "");
    only_help("ready = true\nif !ready then print(1)", "use `not` to negate a condition: `not done`");
    only_help("print(J'ai 12 ans)", &quotes("J'ai 12 ans"));
    only_help("print(J’ai 12 ans)", &quotes("J’ai 12 ans"));
    only_help("print(f'Hello')", "texts use double quotes: \"hello\"");
    says("x = 'ok", "1:5", &["`:ok` (REBOL writes `'ok`)"]);
    only_help("url = https://www.example.com", &quotes("https://www.example.com"));
    only_help("print(https://www.example.com)", &quotes("https://www.example.com"));
    only_help("https://www.example.com", &quotes("https://www.example.com"));
}

#[test]
fn a_word_of_the_language_is_not_a_name() {
    for word in ["type", "test", "match", "use", "end", "if", "for", "return", "fn"] {
        let code = format!("{word} = 5");
        says(&code, "1:1", &[&format!("`{word}` is a word of the language, not a name")]);
        only_help(&code, &format!("choose another name, like `{word}_`"));
    }
    never_says("print(\"a\",\n  end=\"\")", "word of the language");
    ok("p = {type: 1}\ntype_ = 2\nprint(p.type type_)", "1 2");
}

#[test]
fn a_path_of_windows() {
    only_help("p = \"C:\\Users\\ada\\new.txt\"", "in the path of a file, write `/` instead of `\\`: \"C:/Users/ada/new.txt\"");
    assert_eq!(fixed("path", "p = \"C:\\\\Users\\ada\"\n"), "p = \"C:/Users/ada\"\n");
    // A regex.
    says("p = \"T:\\d+\"", "1:8", &["in a regex, write the backslash twice"]);
    says("p = \"a\\qb\"", "1:7", &["valid escapes"]);
}

#[test]
fn a_colon_in_the_middle_of_a_line() {
    only_help("print(10 : 2)", "the sign that divides is `/`: `10 / 2`");
    only_help("x = 12:30", "");
    says("x = 3\nif x > 2:\n  print(x)", "2:9", &["does not use `:` to start a block"]);
    says("x = 3\nif x > 2: print(x)", "2:9", &["does not use `:` to start a block"]);
    says("xs = [1 2 3]\nprint(xs[1:2])", "2:11", &["`slice(xs 1 3)`"]);
}

#[test]
fn a_word_glued_to_a_number() {
    only_help("x = 5\nif x>3then print(1)", "put a space before `then`: `3 then`");
    assert_eq!(fixed("glued", "x = 5\nif x>3then print(1)\n"), "x = 5\nif x>3 then print(1)\n");
    only_help("1er = \"Marie\"", "write `er1` instead");
    only_help("2x == 4", "to multiply, write it explicitly: `2 * x`");
    only_help("x = 2a", "to multiply, write it explicitly: `2 * a`");
}

#[test]
fn a_percentage_before_a_sign() {
    let help = "`20%` is written `20 / 100`: `%` gives the remainder of a division";
    for code in ["x = 20% * 3", "x = 20% + 3", "print(20%, 3)", "if 20% > 3 then print(1)", "print(20%)"] {
        only_help(code, help);
    }
    ok("print(20% -3 20 % 3)", "-1 2");
}

#[test]
fn types_written_with_square_brackets() {
    let error = "the types inside a type go between parentheses";
    says("fn f(a: List[Int]) = a", "1:13", &[error, "write `List(Int)`"]);
    says("fn f(a: Dict[Text, List[Int]]) = a", "1:13", &["write `Dict(Text List(Int))`"]);
    says("fn f(a) -> List[Int] = a", "1:16", &["write `List(Int)`"]);
    says("x: List[Int] = [1]", "1:8", &["write `List(Int)`"]);
    assert_eq!(fixed("square", "fn f(a: List[Int]) = a\n"), "fn f(a: List(Int)) = a\n");
    // A parameter, then a pattern.
    ok("fn f(a: List[b]) = b\nprint(f([1] [2]))", "2");
}

#[test]
fn keywords_of_five_languages() {
    for (code, word, new) in [
        ("se 3 > 2 entao print(1)", "se", "if"),
        ("se 3 > 2 allora print(1) altrimenti print(2)", "se", "if"),
        ("si 3 > 2 entonces print(1)", "si", "if"),
        ("wenn 3 > 2 dann print(1)", "wenn", "if"),
        ("Si 3 > 2 alors\n  print(1)\nfin", "Si", "if"),
        ("per x in [1 2] do print(x)", "per", "for"),
        ("mentre true do print(1)", "mentre", "while"),
    ] {
        says(code, "1:1", &["the keywords of Rythme are in English", &format!("`{word}` is written `{new}`")]);
    }
    says("for x in [1 2] do\n  print(x)\nfine", "3:1", &["`fine` is written `end`"]);
    says("if 3 > 2 then\n  print(1)\nSinon\n  print(2)\nFin", "3:1", &["`Sinon` is written `else`"]);
    ok("se = 1\nper = 2\nfine = 3\nprint(se per fine)", "1 2 3");
    ok("type T = Si(x) | Fin\nprint(Si(1) Fin)", "Si(1) Fin");
}
