//! What Rythme kept from Ruby (names ending with `?`, symbols), what it
//! removed: the Ruby names of the library in Rythme 2.0, and in Rythme 3.0
//! the other ways of writing (blocks, method chains, `unless`, `#{}`, calls
//! without parentheses), each an error (E028) that `rythme fix` rewrites.

mod common;

use common::{fails, ok, rythme, rythme_lang, warns};

#[test]
fn the_ternary_operator_of_ruby_is_explained() {
    for code in [
        "x = 3\nprint(x > 2 ? \"big\" : \"small\")",
        "ok = true\ny = ok ? 1 : 2",
        "fn f(n) = n > 0 ? -1 : 1",
        "fn even?(n) = n % 2 == 0\nprint(even?(2) ? [1] : [2])",
        "ok = true\nprint(ok ? :yes : :no)",
    ] {
        let r = fails(code, "E001");
        assert!(r.stderr.contains("Rythme has no `condition ? a : b`"), "{code}\n{}", r.stderr);
        assert!(r.stderr.contains("if condition then a else b"), "{code}\n{}", r.stderr);
    }
    let r = fails("y = true ? 1 : 2", "E001");
    assert!(r.stderr.contains("--> <code>:1:10"), "{}", r.stderr);
    // The other meanings of `?` keep theirs, and other errors theirs.
    ok("fn even?(n) = n % 2 == 0\nfn f(x) = Some(x? + 1)\nprint(even?(2) f(Some(1)) {a: even?(3) b: 2})", "true Some(2) {a: false b: 2}");
    let r = fails("fn f(x) = x ? 2", "E001");
    assert!(!r.stderr.contains("condition ? a : b"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "y = true ? 1 : 2"]);
    assert!(r.stderr.contains("Rythme n'a pas de `condition ? a : b`"), "{}", r.stderr);
}

/// `:even?` is a symbol, as in Ruby (it was `:even` then `?`, always refused:
/// see the fuzz test `the_old_reading_of_a_symbol_with_a_question_mark_never_ran`).
#[test]
fn a_symbol_may_end_with_a_question_mark() {
    ok(
        "s = :even?\nfn f(:even?) = 1\nfn f(_) = 2\nprint(s s == :even [:a? :b] {k: :c?} f(:even?) f(:even) text(:x?) to_json(:x?))",
        ":even? false [:a? :b] {k: :c?} 1 2 :x? \"x?\"",
    );
    ok("print(match :ok? \n  :ok -> 1\n  :ok? -> 2\nend, \"{:a?}\", :a < :a?)", "2 :a? true");
    // A record key stays a key; `x?` and `even?` keep their meaning.
    ok("fn even?(n) = n % 2 == 0\nfn f(x) = Some({k:x?})\nprint(f(Some(1)) {a:even?(2)})", "Some({k: 1}) {a: true}");
    // The old reading is still there with a space, and refused.
    let r = fails("fn f(x) = :even ?", "E016");
    assert!(r.stderr.contains("got Symbol :even"), "{}", r.stderr);
    // The formatter keeps that space: without it, the meaning would change.
    let fmt = |code: &str| rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)));
    assert_eq!(fmt("x = :a?\nfn f(x) = :b  ?\n"), "x = :a?\nfn f(x) = :b ?\n");
}

/// Runs `rythme fix` on `code` and gives the fixed code and what it then prints.
fn fixed(name: &str, code: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("rythme-ruby-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("old.ry");
    std::fs::write(&file, code).unwrap();
    let r = rythme(&["fix", file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{code}\n{}{}", r.stdout, r.stderr);
    let fixed = std::fs::read_to_string(&file).unwrap();
    let r = rythme(&[file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{fixed}\n{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
    (fixed, r.stdout)
}

#[test]
fn blocks_were_removed_in_three_point_zero() {
    for code in [
        "print([1 2 3].map do |x| x * 2 end)",
        "print(map([1 2]) do |x| x + 1 end)",
        "[1 2].each do |x|\n  print(x)\nend",
        "print([1 2 3].filter { |x| x > 1 })",
        "fn run(f) = f()\nprint(run { || 7 })",
    ] {
        let r = fails(code, "E028");
        assert!(r.stderr.contains("was removed in Rythme 3.0") && r.stderr.contains("fn(x) = x * 2"), "{code}\n{}", r.stderr);
        assert!(r.stdout.is_empty(), "{code}\n{}", r.stdout);
    }
    let r = rythme_lang("fr", &["-e", "print(map([1]) do |x| x end)"]);
    assert!(r.stderr.contains("un bloc `do |x| ... end` a été retiré dans Rythme 3.0"), "{}", r.stderr);
    // `rythme fix` writes the function inside the parentheses, and a loop for `each`.
    let (code, out) = fixed(
        "blocks",
        "xs = [1 2 3]\nprint(map(xs) do |x| x * 2 end)\nprint(fold(xs 0) do |acc x| acc + x end)\nprint(filter(xs) { |x| x > 1 })\neach(xs) do |x|\n  y = x * 10\n  print(y)\nend\nfn run(f) = f()\nprint(run { || 7 })\n",
    );
    assert_eq!(
        code,
        "xs = [1 2 3]\nprint(map(xs fn(x) = x * 2))\nprint(fold(xs 0 fn(acc x) = acc + x))\nprint(filter(xs fn(x) = x > 1))\nfor x in xs do\n  y = x * 10\n  print(y)\nend\nfn run(f) = f()\nprint(run(fn() = 7))\n"
    );
    assert_eq!(out, "[2 4 6]\n6\n[2 3]\n10\n20\n30\n7\n");
    // A block without parameters is a function without parameters.
    let (code, out) = fixed("no-parameters", "fn run(f) = f()\nx = run do\n  a = 1\n  a + 1\nend\nprint(x run do 5 end)\n");
    assert_eq!(code, "fn run(f) = f()\nx = run(fn()\n  a = 1\n  a + 1\nend)\nprint(x run(fn() = 5))\n");
    assert_eq!(out, "2 5\n");
    // The `do ... end` of several steps keeps its meaning, and a block alone is still refused.
    ok("x = do\n  a = 1\n  a + 1\nend\nprint(x)", "2");
    ok("print(if true then do 1 end else 2)", "1");
    let r = fails("f = { |x| x }", "E001");
    assert!(r.stderr.contains("a block must follow a call"), "{}", r.stderr);
}

#[test]
fn a_dot_reads_a_field_or_calls_a_function() {
    ok("print([1 2 3].sum [3 1].sort \"hi\".upper [1 2].first [].is_empty)", "6 [1 3] HI Some(1) true");
    // A chain, on one line or several, and the same with `|>`.
    ok("xs = [1 2 3 4]\nprint(xs.filter(is_even).map(fn(x) = x * x).sum xs |> filter(is_even) |> len)", "20 2");
    ok("total = [1 2 3 4]\n  .filter(is_even)\n  # the squares\n  .map(fn(x) = x * x)\n\n  .sum\nprint(total)", "20");
    // The field wins over the function.
    ok("r = {sum: \"field\" len: 3 add: fn(a b) = a + b}\nprint(r.sum r.len r.keys r.add(1 2))", "field 3 [\"sum\" \"len\" \"add\"] 3");
    ok("type Shape = Circle(radius)\nfn area(s) = 3 * s.radius * s.radius\nprint(Circle(2).area Circle(2).radius)", "12 2");
    // A function of the file, a local one.
    ok("fn double(x) = x * 2\nprint(21.double)", "42");
    ok("fn f(xs)\n  twice = fn(v) = v + v\n  xs.len.twice\nend\nprint(f([1 2]))", "4");
    // Neither a field nor a function: E010, before running when certain.
    let r = fails("print([1].summ)", "E010");
    assert!(r.stderr.contains("did you mean `.sum`?"), "{}", r.stderr);
    let r = fails("print({a: 1}.b)", "E010");
    assert!(r.stderr.contains("this record has no field `b`"), "{}", r.stderr);
    // A record that may have more fields: no error.
    ok("fn get_total(r) = r.sum\nprint(get_total({sum: 1}) get_total([1 2]))", "1 3");
}

#[test]
fn calls_without_parentheses_were_removed_in_three_point_zero() {
    for code in ["print \"Hello\"", "x = 1\nprint x, 2", "print -1", "fn f(n) = if n > 0 then print \"pos\" else print(\"neg\")"] {
        let r = fails(code, "E028");
        assert!(r.stderr.contains("a call without parentheses was removed in Rythme 3.0"), "{code}\n{}", r.stderr);
        assert!(r.stderr.contains("write `print(...)`"), "{code}\n{}", r.stderr);
    }
    let (code, out) = fixed(
        "commands",
        "x = 3\nprint \"hi\"\nprint x, 2\nprint -1\nfn f(n) = if n > 0 then print \"pos\" else print \"neg\"\nf(2)\ntest \"t\" = assert_eq x 3\n",
    );
    assert_eq!(code, "x = 3\nprint(\"hi\")\nprint(x, 2)\nprint(-1)\nfn f(n) = if n > 0 then print(\"pos\") else print(\"neg\")\nf(2)\ntest \"t\" = assert_eq(x 3)\n");
    assert_eq!(out, "hi\n3 2\n-1\npos\n");
    // `await` is still written without parentheses.
    ok("async fn f() = 21\nprint(await f() * 2)", "42");
    // A call without parentheses and its block: both rewritten, in turn.
    let (code, out) = fixed("command-block", "each [1 2] do |v|\n  print v\nend\n");
    assert_eq!(code, "for v in [1 2] do\n  print(v)\nend\n");
    assert_eq!(out, "1\n2\n");
}

#[test]
fn unless_and_ruby_interpolation_were_removed_in_three_point_zero() {
    let r = fails("print(unless 1 > 2 then \"small\" else \"big\")", "E028");
    assert!(r.stderr.contains("`unless` was removed in Rythme 3.0") && r.stderr.contains("write `if not`"), "{}", r.stderr);
    let r = fails("name = \"Ada\"\nprint(\"Hello #{name}\")", "E028");
    assert!(r.stderr.contains("`#{...}` was removed in Rythme 3.0"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "print(unless true then 1 else 2)"]);
    assert!(r.stderr.contains("`unless` a été retiré dans Rythme 3.0"), "{}", r.stderr);
    let (code, out) = fixed(
        "unless",
        "name = \"Ada\"\nok = true\nprint(\"Hi #{name}, #{\"x#{name}\"}\")\nprint(unless ok then \"no\" else \"yes\")\nprint(unless ok and name == \"Ada\" then 1 else 2)\n",
    );
    assert_eq!(
        code,
        "name = \"Ada\"\nok = true\nprint(\"Hi {name}, {\"x{name}\"}\")\nprint(if not ok then \"no\" else \"yes\")\nprint(if not (ok and name == \"Ada\") then 1 else 2)\n"
    );
    assert_eq!(out, "Hi Ada, xAda\nyes\n2\n");
    // A `#` stays a `#`, and `\#{` writes `#{`; a value named `unless` still works.
    ok("print(\"a \\#{b} c\" \"# not a comment\" \"#\" \"\\#\")", "a #{b} c # not a comment # #");
    ok("unless = 3\nprint(unless + 1, [unless])", "4 [3]");
    let r = rythme(&["explain", "E028"]);
    assert!(r.stdout.contains("E028 — A way of writing removed in Rythme 3.0"), "{}", r.stdout);
}

#[test]
fn unless_without_else_was_removed_too() {
    for code in ["unless true then print(1)", "unless true then\n  print(1)\nend", "x = unless true then 1\nprint(x)"] {
        let r = fails(code, "E028");
        assert!(r.stderr.contains("write `if not`") && !r.stderr.contains("E019"), "{code}\n{}", r.stderr);
    }
    let r = fails("fn f(x) = unless x then 1\nprint(f(true))", "E028");
    assert!(!r.stderr.contains("E019"), "{}", r.stderr);
    let (code, out) = fixed("unless-alone", "unless 1 > 2 then print(1)\nunless false then\n  print(2)\nend\n");
    assert_eq!(code, "if not 1 > 2 then print(1)\nif not false then\n  print(2)\nend\n");
    assert_eq!(out, "1\n2\n");
}

#[test]
fn names_ending_with_a_question_mark() {
    ok("fn adult?(p) = p.age >= 18\nada = {age: 36}\nprint(adult?(ada) is_even(4) is_odd(4))", "true true false");
    ok("fn small?(n) = n < 3\nprint(reject([1 5] small?) [1 5] |> filter(small?))", "[5] [1]");
    // A local function defined with `fn` and a name ending with `?`.
    ok("fn f(xs)\n  fn big?(n) = n > 1\n  filter(xs big?)\nend\nprint(f([1 2 3]))", "[2 3]");
    // Only functions may have such a name.
    let r = fails("ok? = 1", "E001");
    assert!(r.stderr.contains("only a function can have a name that ends with `?`"), "{}", r.stderr);
}

#[test]
fn the_question_mark_operator_keeps_its_meaning() {
    // `value?` and `call(x)?`: not a name, since no such function exists.
    ok("fn f(r)\n  v = r?\n  Some(v + 1)\nend\nprint(f(Some(1)) f(None))", "Some(2) None");
    ok("fn f(t)\n  n = parse_int(t)?\n  Ok(n * 2)\nend\nprint(f(\"21\") f(\"x\") |> is_err)", "Ok(42) true");
    ok("fn f(t)\n  n = t |> parse_int?\n  Ok(n)\nend\nprint(f(\"4\"))", "Ok(4)");
    ok("fn f(r)\n  v = r.port?\n  Some(v)\nend\nprint(f({port: Some(80)}) f({port: None}))", "Some(80) None");
    // A value named like a predicate (`empty` and `empty?`): `(value)?` or a space.
    ok("fn f(empty)\n  a = (empty)?\n  b = empty ?\n  Some(a + b)\nend\nprint(f(Some(1)))", "Some(2)");
    // Double `?`.
    ok("fn f(r)\n  v = r??\n  Some(v)\nend\nprint(f(Some(Some(3))))", "Some(3)");
}

#[test]
fn symbols() {
    ok("print(:ok :ok == :ok :a < :b type_of(:error) [:a :b])", ":ok true true Symbol [:a :b]");
    ok(
        "fn label(s) = match s\n  :ok -> \"fine\"\n  :error -> \"bad\"\n  _ -> \"?\"\nend\nprint(label(:ok) label(:error) label(:x))",
        "fine bad ?",
    );
    ok("print(text(:ok) \"{:ok}\" to_json({s: :ok}) sort([:b :a]))", ":ok :ok {\"s\": \"ok\"} [:a :b]");
    ok("[s, n] = [:k 1]\nprint(s n)", ":k 1");
    // The `:` of a record stays the `:` of a record, with or without spaces.
    ok("v = 2\nprint({a:v}, {a: :v}, {\"b\":v}, {type:v}, {x: 1, y:v})", "{a: 2} {a: :v} {b: 2} {type: 2} {x: 1 y: 2}");
    ok("v = 3\nr = {\n  a:v,\n  b:\n    v,\n}\nprint(r)", "{a: 3 b: 3}");
    ok("v = 4\nprint(match {a: 1}\n  {a:x} -> x + v\nend)", "5");
    ok("v = 1\nprint(\"{ {a:v}.a }\")", "1");
    warns("s = :ok\nprint(s == \"ok\")", "W006");
    fails("print(:a + 1)", "E005");
}

#[test]
fn ruby_names_of_the_library() {
    // Removed in Rythme 2.0: an error names the function, and `rythme fix` writes it.
    let r = fails("puts(\"hi\")", "E003");
    assert!(r.stderr.contains("`puts` was removed in Rythme 2.0: use `print`"), "{}", r.stderr);
    let r = fails("print(uniq([1 2 2]))", "E003");
    assert!(r.stderr.contains("`uniq` was removed in Rythme 2.0: use `unique`"), "{}", r.stderr);
    let r = fails("print(filter([1 2] even?))", "E003");
    assert!(r.stderr.contains("`even?` was removed in Rythme 2.0: use `is_even`"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "print(upcase(\"a\"))"]);
    assert!(r.stderr.contains("`upcase` a été retiré dans Rythme 2.0 : utilisez `upper`"), "{}", r.stderr);
    // The Rythme names do the same.
    ok("print(unique([1 2 2]) len([1 2]) trim(\" x \") upper(\"a\") lower(\"B\"))", "[1 2] 2 x A b");
    ok("print(reject([1 2 3] is_even) first([1 2 3] 2) last([1 2 3] 2) count([1 2]) sum([\"ab\" \"c\"] len))", "[1 3] [1 2] [2 3] 2 3");
    ok("for [i x] in enumerate([\"a\" \"b\"]) do print(i x) end", "0 a\n1 b");
    // A program may use these names for itself, without a warning.
    let r = rythme(&["-e", "fn size(x) = 99\nselect = 1\nform = \"f\"\nprint(size([1]) select form)"]);
    assert_eq!(r.stdout, "99 1 f\n", "{}", r.stderr);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
}

/// `rythme fix` writes the Rythme name of each name removed in 2.0, and the
/// Rythme 3.0 way of the code around it, in turn.
#[test]
fn rythme_fix_writes_the_names_removed_in_two_point_zero() {
    let (code, out) = fixed(
        "names",
        "names = [\"ada\" \"alan\"]\nnames.each do |n|\n  puts n.upcase\nend\nprint(map(names upcase) [1 2 3].select(even?).size)\nprobe(rejoin([\"a\" \"b\"]))\nfn size(x) = 0\nprint(size(names))\n",
    );
    assert_eq!(
        code,
        "names = [\"ada\" \"alan\"]\nfor n in names do\n  print(n.upper)\nend\nprint(map(names upper) [1 2 3].filter(is_even).size)\ndebug(join([\"a\" \"b\"]))\nfn size(x) = 0\nprint(size(names))\n"
    );
    // The program defines its own `size`: it stays.
    assert_eq!(out, "ADA\nALAN\n[\"ADA\" \"ALAN\"] 0\n0\n");
}

#[test]
fn the_formatter_keeps_names_with_a_question_mark_and_symbols() {
    let fmt = |code: &str| rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)));
    assert_eq!(fmt("fn adult?(p)=p.age>18\n"), "fn adult?(p) = p.age > 18\n");
    assert_eq!(fmt("r = {a::ok}\n"), "r = {a: :ok}\n");
    // A `?` that is the operator stays apart from a name it would join.
    assert_eq!(fmt("fn f(empty)\n  v = empty   ?\n  Some(v)\nend\n"), "fn f(empty)\n  v = empty ?\n  Some(v)\nend\n");
    assert_eq!(fmt("fn f(g)\n  v = g ?(1)\n  v\nend\n"), "fn f(g)\n  v = g ?(1)\n  v\nend\n");
    assert_eq!(fmt("fn f(r)\n  v = r  ?\n  v\nend\n"), "fn f(r)\n  v = r?\n  v\nend\n");
}

#[test]
fn help_says_what_ruby_ways_became() {
    let r = rythme(&["help", "syntax"]);
    assert!(r.stdout.contains("fn(x) = x * 2") && r.stdout.contains(":ok   :error") && !r.stdout.contains("do |x|"), "{}", r.stdout);
    let r = rythme(&["help", "unless"]);
    assert!(r.stdout.contains("Removed in Rythme 3.0"), "{}", r.stdout);
    let r = rythme(&["help", "empty?"]);
    assert!(r.stderr.contains("`empty?` was removed in Rythme 2.0: use `is_empty`"), "{}", r.stderr);
    let r = rythme(&["help", "ruby"]);
    assert!(
        r.stdout.contains("upcase → upper") && r.stdout.contains("xs.map do |x| x * 2 end") && r.stdout.contains("How x.name works"),
        "{}",
        r.stdout
    );
    let r = rythme(&["help", "rebol"]);
    assert!(r.stdout.contains("probe → debug") && r.stdout.contains("write_file(\"copy.html\""), "{}", r.stdout);
}

#[test]
fn rythme_doc_knows_names_ending_with_a_question_mark() {
    let dir = std::env::temp_dir().join(format!("rythme-ruby-doc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("people.ry");
    std::fs::write(&file, "## Is the person an adult? Uses `upper` nowhere.\nfn adult?(person) = person.age >= 18\n").unwrap();
    let r = rythme(&["doc", file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("### adult?") && r.stdout.contains("fn adult?(person)"), "{}", r.stdout);
    assert!(r.stdout.contains("[`upper`](#upper)") && !r.stdout.contains("Same as"), "{}", r.stdout);
    std::fs::remove_dir_all(&dir).ok();
}

/// `show [1 2]` is an index when the file gives `show` a value anywhere,
/// even far away: the reading does not change (1.x keeps it), but where
/// `show` is a function, W011 says why and asks for parentheses.
#[test]
fn a_name_given_a_value_elsewhere_is_not_called_without_parentheses() {
    let r = fails("fn show(xs) = print(xs)\nfn twice(show) = show * 2\nshow [1]", "E005");
    assert!(r.stderr.contains("warning[W011]: `show [...]` is read as an index, not as a call"), "{}", r.stderr);
    assert!(r.stderr.contains("2 | fn twice(show) = show * 2\n  |          ---- because `show` is given a value here"), "{}", r.stderr);
    assert!(r.stderr.contains("`show([...])`; for an index, write `show[...]` without a space"), "{}", r.stderr);
    // In a result, with `-`, and for a function kept in a value.
    let r = fails("fn neg(v) = -v\nfn g(neg) = neg * 2\nfn h(b) = if b then neg -5 else 0", "E005");
    assert!(r.stderr.contains("warning[W011]: `neg -...` is read as a subtraction, not as a call"), "{}", r.stderr);
    assert!(r.stderr.contains("`neg(-x)`; for a subtraction, write `neg - x`"), "{}", r.stderr);
    let r = fails("fn show(xs) = print(xs)\nfn twice(show) = show * 2\nfn f() = show [1]", "E005");
    assert!(r.stderr.contains("warning[W011]") && r.stderr.contains("`show` is a function here"), "{}", r.stderr);
    // A value that holds a function is a value: its error says how to call it.
    let r = fails("show = fn(xs) = print(xs)\nshow [1]", "E005");
    assert!(!r.stderr.contains("W011"), "{}", r.stderr);
    // A syntax error there says it too.
    let r = fails("fn show(xs) = print(xs)\nfn twice(show) = show * 2\nshow [1 2]", "E001");
    assert!(r.stderr.contains("`show` is read as a value here, not called, because the code gives it a value (line 2)"), "{}", r.stderr);
    // Where the name is a value, or has none in the file, nothing is said.
    ok("xs = [7 8]\nfn f(x) = x -1\nprint(xs [0], f(3))", "[7 8] [0] 2");
    let r = rythme(&["-e", "xs = [7 8]\nfn first(xs) = xs [0]\nprint(first(xs))"]);
    assert_eq!(r.stdout, "7\n");
    assert!(!r.stderr.contains("W011"), "{}", r.stderr);
    // The parentheses call it.
    ok("fn show(xs) = print(xs)\nfn twice(show) = show * 2\nshow([1 2])", "[1 2]");
    let r = rythme(&["explain", "W011"]);
    assert!(r.stdout.contains("W011 — Index or subtraction instead of a call"), "{}", r.stdout);
    let r = rythme_lang("fr", &["-e", "fn montre(xs) = print(xs)\nfn double(montre) = montre * 2\nmontre [1]"]);
    assert!(r.stderr.contains("`montre [...]` est lu comme un indice, pas comme un appel"), "{}", r.stderr);
}

/// A case of `match` with its result on several indented lines, as in Ruby
/// or Python, is not Rythme: the error says to write `do ... end`.
#[test]
fn a_case_on_several_lines_is_explained() {
    let help = "for a result on several lines, write `do` after `->`, then the lines, then `end`";
    for code in [
        "fn f(r) = match r\n  Ok(x) ->\n    y = x + 1\n    y * 2\n  Err(_) -> 0\nend",
        "fn f(r) = match r\n  Ok(x) ->\n    print(x)\n    x * 2\n  Err(_) -> 0\nend",
        "fn f(r) = match r\n  Ok(x) -> print(x)\n    x * 2\n  Err(_) -> 0\nend",
        "fn f(r)\n  match r\n    Ok(x) ->\n      y = x + 1\n      y\n    _ -> 0\n  end\nend",
    ] {
        let r = fails(code, "E001");
        assert!(r.stderr.contains(help), "{code}\n{}", r.stderr);
        assert!(!r.stderr.contains("use `==`"), "{code}\n{}", r.stderr);
    }
    // The ways that work keep working: `do ... end`, and the result on the next line.
    ok("fn f(r) = match r\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\n  Err(_) -> 0\nend\nprint(f(Ok(1)) f(Err(1)))", "4 0");
    ok("fn f(r) = match r\n  Ok(x) ->\n    x * 2\n  Err(_) ->\n    0\nend\nprint(f(Ok(1)) f(Err(1)))", "2 0");
    // Other mistakes keep their messages.
    let r = fails("x = match 1\n  1 -> 2 3\nend", "E001");
    assert!(r.stderr.contains("put each case on its own line") && !r.stderr.contains(help), "{}", r.stderr);
    let r = fails("x = match 1\n  1 2\nend", "E001");
    assert!(r.stderr.contains("each case is written `pattern -> result`"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "fn f(r) = match r\n  Ok(x) ->\n    y = x + 1\n    y\n  _ -> 0\nend"]);
    assert!(r.stderr.contains("écrivez `do` après `->`"), "{}", r.stderr);
}
