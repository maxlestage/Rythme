//! The Ruby style: blocks, method chains, names ending with `?`, `unless`,
//! symbols, `#{}` in texts; the Ruby names of the library, removed in
//! Rythme 2.0; and the cases where these could be read in two ways.

mod common;

use common::{fails, ok, rythme, rythme_lang, warns};

#[test]
fn the_ternary_operator_of_ruby_is_explained() {
    for code in [
        "x = 3\nprint(x > 2 ? \"big\" : \"small\")",
        "ok = true\ny = ok ? 1 : 2",
        "fn f(n) = n > 0 ? -1 : 1",
        "fn even?(n) = n % 2 == 0\nprint(even?(2) ? [1] : [2])",
        "ok = true\nprint ok ? :yes : :no",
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

#[test]
fn blocks_are_the_last_argument_of_a_call() {
    ok("print([1 2 3].map do |x| x * 2 end)", "[2 4 6]");
    ok("print(map([1 2]) do |x| x + 1 end)", "[2 3]");
    ok("[1 2].each do |x|\n  print(x)\nend", "1\n2");
    ok("print([1 2 3].filter { |x| x > 1 })", "[2 3]");
    ok("print([1 2 3].fold(0) do |acc x| acc + x end)", "6");
    ok("print([[1 2] [3 4]].map do |[a b]| a * b end)", "[2 12]");
    ok("print([{n: 1}].map { |{n}| n })", "[1]");
    ok("fn run(f) = f()\nprint(run do 42 end run { || 7 })", "42 7");
    // On several lines, with statements, and the chain goes on after `end`.
    ok("print([1 2].map do |x|\n  y = x * 10\n  y + 1\nend.sum)", "32");
    ok("xs = [3 1 2]\n  .sort_by { |x| -x }\n  .map do |x| x * x end\n  .sum\nprint(xs)", "14");
    // Inside a text and inside brackets.
    ok("print(\"{[1 2].map { |x| x * 3 }}\")", "[3 6]");
    ok("print(len([1 2].filter do |x| x > 1 end))", "1");
    // A block is a function: a pipe step too.
    ok("print([1 2] |> map do |x| -x end)", "[-1 -2]");
}

#[test]
fn a_block_is_never_a_record_and_needs_a_call() {
    // `{` followed by `|` is a block; anything else a record.
    ok("r = {a: 1}\nprint(r, [{b: 2}])", "{a: 1} [{b: 2}]");
    let r = fails("xs = [1]\nb = do |x| x end", "E001");
    assert!(r.stderr.contains("a block must follow a call"), "{}", r.stderr);
    let r = fails("f = { |x| x }", "E001");
    assert!(r.stderr.contains("a block must follow a call"), "{}", r.stderr);
    // `do` on the next line is not a block of the call above.
    fails("xs = [1].map\ndo |x| x end", "E001");
    // After a value that is not a call, a field or a name: no block.
    let r = fails("print(1 do 2 end)", "E001");
    // Without commas too: a `do` block is never the next element.
    assert!(r.stdout.is_empty());
    let r = fails("x = 1\nx + 1 do print(1) end", "E001");
    assert!(r.stderr.contains("given to a call"), "{}", r.stderr);
    // The plain `do ... end` block keeps its meaning.
    ok("x = do\n  a = 1\n  a + 1\nend\nprint(x)", "2");
    ok("print(if true then do 1 end else 2)", "1");
}

#[test]
fn blocks_are_checked_like_functions() {
    let r = fails("print([1 2].map do |a b| a end)", "E004");
    assert!(r.stderr.contains("gives 1 argument(s) to this function, but it takes 2"), "{}", r.stderr);
    fails("print([1].filter { |x| x + 1 })", "E005");
}

#[test]
fn a_dot_without_parentheses_reads_a_field_or_calls_a_function() {
    ok("print([1 2 3].sum [3 1].sort \"hi\".upper [1 2].first [].is_empty)", "6 [1 3] HI Some(1) true");
    // The field wins over the function.
    ok("r = {sum: \"field\" len: 3}\nprint(r.sum r.len r.keys)", "field 3 [\"sum\" \"len\"]");
    ok("type Shape = Circle(radius)\nfn area(s) = 3 * s.radius * s.radius\nprint(Circle(2).area Circle(2).radius)", "12 2");
    // A function of the file, a local one, a function value.
    ok("fn double(x) = x * 2\nprint(21.double)", "42");
    ok("fn f(xs)\n  twice = fn(v) = v + v\n  xs.len.twice\nend\nprint(f([1 2]))", "4");
    // Neither a field nor a function: E010, before running when certain.
    let r = fails("print([1].summ)", "E010");
    assert!(r.stderr.contains("did you mean `.sum`?"), "{}", r.stderr);
    let r = fails("print({a: 1}.b)", "E010");
    assert!(r.stderr.contains("this record has no field `b`"), "{}", r.stderr);
    // The checker knows the type of the result.
    let r = fails("print([1 2].sum + \"a\")", "E005");
    assert!(r.stderr.contains("cannot use `+` with Int and Text"), "{}", r.stderr);
    // A record that may have more fields: no error.
    ok("fn get_total(r) = r.sum\nprint(get_total({sum: 1}) get_total([1 2]))", "1 3");
}

#[test]
fn chains_go_on_over_several_lines() {
    ok("total = [1 2 3 4]\n  .filter(is_even)\n  # the squares\n  .map { |x| x * x }\n\n  .sum\nprint(total)", "20");
    ok("print(\"  Ada  \"\n  .trim\n  .lower)", "ada");
}

#[test]
fn names_ending_with_a_question_mark() {
    ok("fn adult?(p) = p.age >= 18\nada = {age: 36}\nprint(adult?(ada) ada.adult? is_even(4) is_odd(4))", "true true true false");
    ok("print([1 2 3 4].filter(is_even) [1 2].contains(2) \"abc\".starts_with(\"a\") {a: 1}.contains(\"a\"))", "[2 4] true true true");
    ok("fn small?(n) = n < 3\nprint([1 5].reject(small?) [1 5] |> filter(small?))", "[5] [1]");
    // A local function defined with `fn` and a name ending with `?`.
    ok("fn f(xs)\n  fn big?(n) = n > 1\n  xs.filter(big?)\nend\nprint(f([1 2 3]))", "[2 3]");
    // `is_even` and the other names keep working.
    ok("print(is_even(2) is_empty([]))", "true true");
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
fn unless_is_the_opposite_of_if() {
    ok("print(unless 1 > 2 then \"small\" else \"big\")", "small");
    ok("x = 5\nprint(unless x > 2 then \"small\" else \"big\")", "big");
    ok("print(unless not true then 1 else 2 unless (1 > 2) then :a else :b)", "1 :a");
    let r = fails("print(unless true then 1)", "E019");
    assert!(r.stderr.contains("this `unless` has no `else`"), "{}", r.stderr);
    // A value or a function named `unless` still works.
    ok("unless = 3\nprint(unless + 1, [unless])", "4 [3]");
    ok("fn unless(x) = x * 2\nprint(unless(4) if unless(1) == 2 then \"yes\" else \"no\")", "8 yes");
    ok("unless = [7]\nprint(unless[0])", "7");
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
fn ruby_interpolation_in_texts() {
    ok("name = \"Ada\"\nprint(\"Hello, #{name}! #{1 + 1} {name}\")", "Hello, Ada! 2 Ada");
    ok("print(\"a \\#{b} c\" \"# not a comment\" \"#\" \"\\#\")", "a #{b} c # not a comment # #");
    ok("print(\"#{\"in #{1}\"}\")", "in 1");
    fails("print(\"#{\")", "E002");
}

#[test]
fn ruby_names_of_the_library() {
    // Removed in Rythme 2.0: an error names the function, and `rythme fix` writes it.
    let r = fails("puts(\"hi\")", "E003");
    assert!(r.stderr.contains("`puts` was removed in Rythme 2.0: use `print`"), "{}", r.stderr);
    let r = fails("print([1 2 2].uniq)", "E010");
    assert!(r.stderr.contains("`uniq` was removed in Rythme 2.0: use `unique`"), "{}", r.stderr);
    let r = fails("print([1 2].select(even?))", "E003");
    assert!(r.stderr.contains("`even?` was removed in Rythme 2.0: use `is_even`"), "{}", r.stderr);
    let r = rythme_lang("fr", &["-e", "print(upcase(\"a\"))"]);
    assert!(r.stderr.contains("`upcase` a été retiré dans Rythme 2.0 : utilisez `upper`"), "{}", r.stderr);
    // The Rythme names do the same.
    ok("print([1 2 2].unique [1 2].len \" x \".trim \"a\".upper \"B\".lower)", "[1 2] 2 x A b");
    ok("print(reject([1 2 3] is_even) first([1 2 3] 2) last([1 2 3] 2) count([1 2]) sum([\"ab\" \"c\"] len))", "[1 3] [1 2] [2 3] 2 3");
    ok("enumerate([\"a\" \"b\"]).each do |[i x]| print(i x) end", "0 a\n1 b");
    ok("print(first(\"abc\" 2) last(\"abc\" 5))", "ab abc");
    // A program may use these names for itself, without a warning.
    let r = rythme(&["-e", "fn size(x) = 99\nselect = 1\nform = \"f\"\nprint(size([1]) select [1 2].size form)"]);
    assert_eq!(r.stdout, "99 1 99 f\n", "{}", r.stderr);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
}

/// `rythme fix` writes the Rythme name of each removed name, wherever it is:
/// a call, a method, a value, a name ending with `?`.
#[test]
fn rythme_fix_writes_the_names_removed_in_two_point_zero() {
    let dir = std::env::temp_dir().join(format!("rythme-ruby-fix-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("old.ry");
    let code = "names = [\"ada\" \"alan\"]\nnames.each do |n|\n  puts n.upcase\nend\nprint(map(names upcase) [1 2 3].select(even?).size)\nprobe(rejoin([\"a\" \"b\"]))\nfn size(x) = 0\nprint(size(names))\n";
    std::fs::write(&file, code).unwrap();
    let r = rythme(&["fix", file.to_str().unwrap()]);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let fixed = std::fs::read_to_string(&file).unwrap();
    assert_eq!(
        fixed,
        "names = [\"ada\" \"alan\"]\nnames.each do |n|\n  print n.upper\nend\nprint(map(names upper) [1 2 3].filter(is_even).size)\ndebug(join([\"a\" \"b\"]))\nfn size(x) = 0\nprint(size(names))\n"
    );
    let r = rythme(&[file.to_str().unwrap()]);
    assert_eq!(r.stdout, "ADA\nALAN\n[\"ADA\" \"ALAN\"] 0\n0\n", "{}", r.stderr);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn the_formatter_keeps_the_ruby_style() {
    let fmt = |code: &str| rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)));
    assert_eq!(fmt("xs.map do |x|x*2 end\n"), "xs.map do |x| x * 2 end\n");
    assert_eq!(fmt("xs.map {|x,y|x}\n"), "xs.map { |x y| x }\n");
    assert_eq!(fmt("xs.each do |x|\nprint(x)\nend\n"), "xs.each do |x|\n  print(x)\nend\n");
    assert_eq!(fmt("xs.each do |x| print(x)\nend\n"), "xs.each do |x|\n  print(x)\nend\n");
    assert_eq!(fmt("f() {||1}\n"), "f() { || 1 }\n");
    assert_eq!(fmt("x = unless a then :b else  :c\n"), "x = unless a then :b else :c\n");
    assert_eq!(fmt("fn adult?(p)=p.age>18\n"), "fn adult?(p) = p.age > 18\n");
    assert_eq!(fmt("r = {a::ok}\n"), "r = {a: :ok}\n");
    // A `?` that is the operator stays apart from a name it would join.
    assert_eq!(fmt("fn f(empty)\n  v = empty   ?\n  Some(v)\nend\n"), "fn f(empty)\n  v = empty ?\n  Some(v)\nend\n");
    assert_eq!(fmt("fn f(g)\n  v = g ?(1)\n  v\nend\n"), "fn f(g)\n  v = g ?(1)\n  v\nend\n");
    assert_eq!(fmt("fn f(r)\n  v = r  ?\n  v\nend\n"), "fn f(r)\n  v = r?\n  v\nend\n");
}

#[test]
fn help_knows_the_ruby_style() {
    let r = rythme(&["help", "syntax"]);
    assert!(r.stdout.contains("xs.map do |x| x * 2 end") && r.stdout.contains(":ok   :error"), "{}", r.stdout);
    let r = rythme(&["help", "unless"]);
    assert!(r.stdout.contains("The opposite of `if`"), "{}", r.stdout);
    let r = rythme(&["help", "empty?"]);
    assert!(r.stderr.contains("`empty?` was removed in Rythme 2.0: use `is_empty`"), "{}", r.stderr);
    let r = rythme(&["help", "ruby"]);
    assert!(r.stdout.contains("upcase → upper") && r.stdout.contains("removed in Rythme 2.0"), "{}", r.stdout);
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

#[test]
fn a_call_without_parentheses_may_be_a_statement() {
    // `"Ada".greet` calls `greet`: its value is not lost for nothing (no E024).
    ok(
        "fn greet(n) = print(\"Hello, {n}!\")\n\"Ada\".greet\nfn main()\n  \"Bob\".greet\n  1\nend\nprint(main())",
        "Hello, Ada!\nHello, Bob!\n1",
    );
    // A field read for nothing still is.
    fails("r = {a: 1}\nr.a\nprint(r)", "E024");
}

#[test]
fn calls_without_parentheses() {
    ok("print \"Hello\"\nprint 1, \"a\", :ok", "Hello\n1 a :ok");
    ok("x = 3\ny = 4\nprint x, y\ntotal = x + y\nassert_eq total, 7\nprint total", "3 4\n7");
    ok("[1 2].each do |x| print x end\n[3].each { |x| print x * 2 }", "1\n2\n6");
    // The arguments are whole expressions; a new line may follow a comma.
    ok("xs = [1 2]\nprint xs.map { |x| x * 10 }, xs |> sum, if true then \"y\" else \"n\"\nprint 1,\n  2", "[10 20] 3 y\n1 2");
    ok("print not false\nprint Some(1)\nprint fn(x) = x\nprint match 2\n  2 -> \"two\"\n  _ -> \"?\"\nend", "true\nSome(1)\n<fn>\ntwo");
    ok("fn twice(f x) = f(f(x))\nprint twice(fn(x) = x * 3 2)\nfn show(a b) = print(a b)\nshow \"sum\", 1 + 2", "18\nsum 3");
    // Names ending with `?`.
    ok("fn small?(n) = n < 10\nprint small?(3)\nprint \"x\".upper\nassert is_even(4)\nis_even 4\nprint :done", "true\nX\n:done");
    // A `do` block after the arguments is given to the call itself.
    ok("fn each_twice(xs f) = xs.each do |x|\n  f(x)\n  f(x)\nend\neach_twice [1 2] do |v|\n  print v * 10\nend", "10\n10\n20\n20");
    ok("each [1 2].map { |x| x + 1 } do |v| print v end", "2\n3");
    // Statements only: inside blocks and functions too.
    ok("fn main()\n  print \"in\"\n  1\nend\nprint main()\ntest \"t\"\n  assert_eq 1, 1\nend", "in\n1");
    // The parentheses stay the same call.
    ok("print(\"a\")\nprint (\"b\")", "a\nb");
}

#[test]
fn calls_without_parentheses_and_values_that_look_like_them() {
    // `-` after a space and right before a number or a name, and `[` after a
    // space: a call when the name is not a value of the code...
    ok("print -1\nprint [1 2]\nfn show(v) = print(v)\nshow -5\nshow [0]", "-1\n[1 2]\n-5\n[0]");
    // The arguments are a sequence: a space before `-x` starts a new one.
    let r = warns("fn neg(v) = -v\nprint neg -5", "W009");
    assert_eq!(r.stdout, "<fn neg> -5\n");
    // ...but a subtraction or an index when it is, as before.
    ok("fn dec(n) = do\n  n -1\nend\nfn first(xs) = do\n  xs [0]\nend\nprint dec(5), first([4 5])", "4 4");
    ok("x = 10\nxs = [7]\nprint x -1, xs [0]\nprint x - 1, x-1", "10 -1 [7] [0]\n9 9");
    // Parameters, block parameters, names of patterns and `=` all make values.
    ok("fn f(g) = do\n  g -1\nend\nprint f(5)", "4");
    ok("[5].each do |v| print(do\n  v -1\nend) end", "4");
    ok("print(match 5\n  v -> do\n    v -1\n  end\nend)", "4");
    // A function defined with `=` is a value too: `double -3` subtracts.
    let r = fails("double = fn(x) = x * 2\ndouble -3", "E005");
    assert!(r.stderr.contains("to call `double`, write `double(-x)`"), "{}", r.stderr);
    // Without a space before, or with one after, never a call.
    fails("print-1", "E005");
    fails("print - 1", "E005");
    fails("print[0]", "E005");
    // `(` keeps its meaning: the usual call, then the rest of the expression.
    fails("print (1 + 2) * 3", "E005");
}

#[test]
fn calls_without_parentheses_are_checked_and_explained() {
    let r = fails("fn add(a b) = a + b\nadd 1", "E004");
    assert!(r.stderr.contains("add 1"), "{}", r.stderr);
    fails("upper 5", "E005");
    // Its arguments may leave out their commas, as in REBOL.
    ok("x = 1\nprint x x", "1 1");
    // Only at the start of a statement.
    fails("x = len \"abc\"", "E001");
    // Inside brackets, two elements without a comma: the function, then the text.
    let r = rythme(&["-e", "print(len \"abc\")"]);
    assert!(r.stdout.contains("W009") || r.stderr.contains("W009"), "{}{}", r.stdout, r.stderr);
    // The formatter keeps them as they are written.
    let fmt = |code: &str| rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)));
    assert_eq!(fmt("print  \"a\"\nprint(1)\nprint 1 ,2\n"), "print \"a\"\nprint(1)\nprint 1 2\n");
    // Its arguments are a sequence: `print x -1` gives two.
    assert_eq!(fmt("x = 1\nprint x -1\nxs = [x]\nprint xs [0]\n"), "x = 1\nprint x -1\nxs = [x]\nprint xs [0]\n");
    let r = rythme(&["help", "ruby"]);
    assert!(r.stdout.contains("print \"hi\"   print x y") && r.stdout.contains("Calls without parentheses"), "{}", r.stdout);
    let r = common::rythme_lang("fr", &["help", "ruby"]);
    assert!(r.stdout.contains("Appels sans parenthèses"), "{}", r.stdout);
}

#[test]
fn calls_without_parentheses_in_results() {
    // The branches of `if` and `unless`: the arguments end at `else`.
    ok("if 1 < 2 then print \"yes\" else print \"no\"", "yes");
    ok("unless 1 < 2 then print \"a\", 1 else print \"b\", 2", "b 2");
    ok("x = 3\nif x > 2\nthen print x, x * 2\nelse print 0", "3 6");
    ok("fn f(n) = if n > 0 then print \"pos\" else if n < 0 then print \"neg\" else print \"zero\"\nf(1)\nf(-1)\nf(0)", "pos\nneg\nzero");
    // The cases of `match`: the arguments end at the new line.
    ok(
        "fn title(name) = match name\n  \"Dr \" + rest -> print \"doctor\", rest\n  _ -> print name\nend\ntitle \"Dr Who\"\ntitle \"Ada\"",
        "doctor Who\nAda",
    );
    // After the `=` of a function, a lambda or a test, and in one-line blocks.
    ok("fn greet(n) = print \"Hi #{n}\"\ngreet \"Ada\"", "Hi Ada");
    ok("show = fn(x) = print \"x:\", x\nshow(1)\n[2].each(fn(v) = print v)", "x: 1\n2");
    ok("[1 2].each { |x| print x }\n[3].each do |x| print x * 2 end", "1\n2\n6");
    // A `do` block after the arguments goes to the call of the branch.
    ok("fn f(xs) = if xs == [] then print \"empty\" else each xs do |x| print x end\nf([1 2])\nf([])", "1\n2\nempty");
    // Inside brackets: `)` and `}` end the arguments, a comma does not.
    ok("print(if true then print 1 else 0)", "1\n()");
    ok("print(if true then print 1 2 else 0)", "1 2\n()");
    ok("r = {a: if true then text 1 else \"\"}\nprint(r.a)", "1");
}

#[test]
fn values_in_results_keep_their_meaning() {
    // `-` and `[` after a value: a subtraction and an index, as before,
    // except where a value may end in a sequence (`else xs [0]`: two values).
    ok("x = 10\nxs = [7]\nprint(if x > 5 then x -1 else xs [0])", "9 [0]");
    ok("fn f(n) = n -1\nprint f(5)", "4");
    ok("fn f(xs) = match xs\n  [_, ..] -> xs [0]\n  _ -> 0\nend\nprint f([4])", "4");
    ok("print([5].map { |v| v -1 }, [[6]].map(fn(v) = v[0]))", "[4] [6]");
    let r = fails("print([[6]].map(fn(v) = v [0]))", "E004");
    assert!(r.stderr.contains("`fn(v) = v [0]` gives two arguments"), "{}", r.stderr);
    let r = fails("double = fn(v) = v * 2\nf = fn(v) = double -3", "E005");
    assert!(r.stderr.contains("to call `double`, write `double(-x)`"), "{}", r.stderr);
    // A name that is not a value: a call, as at the start of a statement.
    ok("fn neg(v) = -v\nfn f(b) = if b then neg -5 else neg [1].sum\nprint f(true), f(false)", "5 -1");
    // Elsewhere in an expression, the parentheses stay.
    fails("fn f(x) = 1 + len \"ab\"", "E001");
    fails("x = if true then 1 + len \"ab\" else 0", "E019");
    fails("x = len \"abc\"", "E001");
    // In a result too, the commas may be left out.
    ok("if true then print 1 2 else 0", "1 2");
    ok("match 1\n  _ -> print 1 2\nend", "1 2");
    ok("fn f() = print 1 2\nf()", "1 2");
    // The formatter keeps the choice of the author.
    let fmt = |code: &str| rythme::format::format(code).unwrap_or_else(|d| panic!("{code}: {}", d[0].render(false)));
    let code = "fn check(ok) = if ok then print \"yes\" else print(\"no\")\nf = fn(x) = print x 1\n";
    assert_eq!(fmt(code), code);
    assert_eq!(fmt("fn f(x) = if  x then print\"a\"  else x -1\n"), "fn f(x) = if x then print \"a\" else x - 1\n");
    assert_eq!(fmt("match x\n  1 ->   print 1 ,2\n  _ -> 0\nend\n"), "match x\n  1 -> print 1 2\n  _ -> 0\nend\n");
    let r = rythme(&["help", "ruby"]);
    assert!(r.stdout.contains("if ok then print \"yes\" else print \"no\""), "{}", r.stdout);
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
    ok("xs = [7 8]\nfn f(x) = x -1\nprint(xs [0], f(3))\nprint [1 2]\nprint -1", "[7 8] [0] 2\n[1 2]\n-1");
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
