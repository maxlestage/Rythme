//! The language itself: values, functions, patterns, errors.

mod common;

use common::{fails, ok, warns};

#[test]
fn numbers() {
    ok("print(1 + 2 * 3, (1 + 2) * 3)", "7 9");
    ok("print(7 / 2 7 // 2 -7 // 2 7 % 3 -7 % 3)", "3.5 3 -4 1 2");
    ok("print(2 ** 10 2 ** -1 -2 ** 2)", "1024 0.5 -4");
    ok("print(1_000_000 0xff 0b101 1.5e3)", "1000000 255 5 1500.0");
    ok("print(0.1 + 0.2 3.0 1 + 0.5)", "0.30000000000000004 3.0 1.5");
    ok("print(1 == 1.0 2 < 3 \"a\" < \"b\" [1 2] < [1 3])", "true true true true");
    ok("print(abs(-3) min(3 1 2) max([4 8]) floor(2.7) ceil(2.1) round(2.5) sqrt(16))", "3 1 8 2 3 3 4.0");
    ok("print(int(\"42\") int(3.9) float(\"2.5\") text(42) + \"!\")", "42 3 2.5 42!");
}

#[test]
fn texts() {
    ok("name = \"Ada\"\nprint(\"Hello, {name}! {1 + 1}\")", "Hello, Ada! 2");
    ok("print(\"a\\tb\\n\\{c\\}\")", "a\tb\n{c}");
    ok("print(len(\"été\") upper(\"abc\") trim(\"  x \") reverse(\"abc\"))", "3 ABC x cba");
    ok("print(split(\"a,b\" \",\") join([\"a\" \"b\"] \"-\") \"hello\"[1] \"hello\"[-1])", "[\"a\" \"b\"] a-b e o");
    ok("print(\"{[1 \"x\"]}\")", "[1 \"x\"]");
}

#[test]
fn lists() {
    ok("print(1..5 5..1 [0 ..[1 2] 3])", "[1 2 3 4 5] [] [0 1 2 3]");
    ok("xs = [3 1 2]\nprint(xs[0] xs[-1] len(xs) sort(xs) xs)", "3 2 3 [1 2 3] [3 1 2]");
    ok("print([1 2 3] |> map(fn(x) = x * 2) |> filter(fn(x) = x > 2) |> sum)", "10");
    ok("print(fold(1..4 1 fn(acc x) = acc * x) first([]) last([1 2]) get([1] 3))", "24 None Some(2) None");
    ok("print(unique([1 2 1]) take([1 2 3] 2) drop([1 2 3] 2) push([1] 2))", "[1 2] [1 2] [3] [1 2]");
    ok("print(any([1 2] is_even) all([1 2] is_even) count([1 2 4] is_even) find([1 4] is_even))", "true false 2 Some(4)");
    ok("[1 2] |> each(fn(x) = print(x))", "1\n2");
}

#[test]
fn records() {
    ok("p = {name: \"Ada\" age: 36}\nprint(p.name p[\"age\"] {..p age: 37})", "Ada 36 {name: \"Ada\" age: 37}");
    ok("{name, age} = {name: \"Ada\" age: 36}\nprint(name age)", "Ada 36");
    ok("r = {a: 1}\nprint(keys(put(r \"b\" 2)) contains(r \"b\") remove({a: 1 b: 2} \"a\"))", "[\"a\" \"b\"] false {b: 2}");
    ok("print({type: 1 \"full name\": 2})", "{type: 1 \"full name\": 2}");
    ok("r = {double: fn(x) = x * 2}\nprint(r.double(21))", "42");
}

#[test]
fn functions() {
    ok("fn add(a b) = a + b\nprint(add(2 3))", "5");
    ok("fn f(x)\n  y = x + 1\n  y * 2\nend\nprint(f(4))", "10");
    ok("fn fib(0) = 0\nfn fib(1) = 1\nfn fib(n) = fib(n - 1) + fib(n - 2)\nprint(fib(15))", "610");
    ok("fn sign(n) if n < 0 = \"neg\"\nfn sign(0) = \"zero\"\nfn sign(_) = \"pos\"\nprint(sign(-1) sign(0) sign(1))", "neg zero pos");
    ok("fn adder(n) = fn(x) = x + n\nadd2 = adder(2)\nprint(add2(40))", "42");
    ok("fn outer(n)\n  fn helper(0) = 0\n  fn helper(k) = k + helper(k - 1)\n  helper(n)\nend\nprint(outer(4))", "10");
    ok("print((\"  hi \" |> trim |> upper) (\"abc\" |> upper) ([3 1] |> sort))", "HI ABC [1 3]");
    ok("print(10 |> fn(x) = x + 1)", "11");
}

#[test]
fn tail_calls_do_not_grow_the_stack() {
    ok("fn count(0 acc) = acc\nfn count(n acc) = count(n - 1 acc + 1)\nprint(count(1000000 0))", "1000000");
    ok("fn even(0) = true\nfn even(n) = odd(n - 1)\nfn odd(0) = false\nfn odd(n) = even(n - 1)\nprint(even(100001))", "false");
    ok("fn go(n) = if n == 0 then \"done\" else match n\n  _ -> go(n - 1)\nend\nprint(go(500000))", "done");
}

#[test]
fn deep_recursion_is_an_error_not_a_crash() {
    let r = fails("fn f(n) = f(n - 1) + 1\nprint(f(1))", "E014");
    assert!(r.stderr.contains("for x in xs do total += x"), "{}", r.stderr);
    ok("fn depth(0) = 0\nfn depth(n) = 1 + depth(n - 1)\nprint(depth(20000))", "20000");
}

#[test]
fn patterns() {
    ok(
        "fn d(x) = match x\n  0 -> \"zero\"\n  1 | 2 -> \"small\"\n  n if n < 0 -> \"neg\"\n  _ -> \"big\"\nend\nprint(map([0 2 -1 9] d))",
        "[\"zero\" \"small\" \"neg\" \"big\"]",
    );
    ok("fn s([]) = 0\nfn s([x ..rest]) = x + s(rest)\nprint(s([1 2 3]))", "6");
    ok("[a, b, ..rest] = [1 2 3 4]\nprint(a b rest)", "1 2 [3 4]");
    ok("fn name({name}) = name\nprint(name({name: \"Ada\" age: 1}))", "Ada");
    ok("print(match Some([1 2])\n  Some([x y]) -> x + y\n  _ -> 0\nend)", "3");
}

#[test]
fn patterns_on_ranges_and_texts() {
    let grade = "fn grade(n) = match n\n  90..100 -> \"A\"\n  -10..-1 | 0.0..0.5 -> \"low\"\n  _ -> \"other\"\nend\n";
    // Both ends are included; an Int range matches a Float between its ends, and the other way round.
    ok(
        &format!("{grade}print([90 100 95.5 100.5 -10 -1 0 0.5 0.6 -0.0 \"90\" [90]] |> map(grade))"),
        "[\"A\" \"A\" \"A\" \"other\" \"low\" \"low\" \"low\" \"low\" \"other\" \"low\" \"other\" \"other\"]",
    );
    ok("fn digit(0..9) = true\nfn digit(_) = false\nprint(digit(0) digit(9) digit(10) digit(-1) digit(4.5))", "true true false false true");
    ok("print(match 9223372036854775807\n  -9223372036854775808..9223372036854775807 -> \"all\"\n  _ -> \"none\"\nend)", "all");
    ok("print(match 1.0e300\n  0..9223372036854775807 -> \"in\"\n  _ -> \"out\"\nend)", "out");
    ok("print(match [3 50]\n  [1..9, 10..99] -> \"digit, then two digits\"\n  _ -> \"?\"\nend)", "digit, then two digits");
    // The start of a text; the rest is given a name.
    let polite = "fn polite(\"Mr \" + name) = \"Mister {name}\"\nfn polite(\"Mr\" + _) = \"Mr?\"\nfn polite(other) = other\n";
    ok(
        &format!("{polite}print(polite(\"Mr Smith\") polite(\"Mr \") polite(\"Mrs\") polite(\"Ms Lee\") polite(\"\"))"),
        "Mister Smith Mister  Mr? Ms Lee",
    );
    ok("print(match \"éte\"\n  \"é\" + rest -> rest\n  _ -> \"?\"\nend)", "te");
    ok("print(match \"x\"\n  \"\" + all -> all\nend)", "x");
    ok("print(match 5\n  \"5\" + _ -> \"text\"\n  _ -> \"number\"\nend)", "number");
    // In definitions.
    ok("\"Dr \" + who = \"Dr Who\"\nprint(who)", "Who");
    ok("1..9 = 5\nprint(\"ok\")", "ok");
    let r = fails("\"Dr \" + who = \"Mr X\"\nprint(who)", "E006");
    assert!(r.stderr.contains("Text \"Mr X\""), "{}", r.stderr);
    fails("fn f(1..9) = 1\nprint(f(10))", "E006");
}

#[test]
fn patterns_on_ranges_with_large_numbers_and_blocks() {
    // A large whole number is beyond every Int end, and compared exactly with a Float end.
    let size = "fn size(n) = match n\n  1..9 -> \"digit\"\n  0.0..1.0e40 -> \"in\"\n  _ -> \"out\"\nend\n";
    ok(&format!("{size}print(size(10 ** 30) size(10 ** 50) size(-(10 ** 30)) size(5))"), "in out out digit");
    ok("print(match 10 ** 30\n  -9223372036854775808..9223372036854775807 -> \"small\"\n  _ -> \"large\"\nend)", "large");
    let r = fails("print(match 1\n  0..100000000000000000000 -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("64 bits"), "{}", r.stderr);
    // The parameters of blocks are patterns too.
    ok("[[1 \"Mr A\"] [2 \"Mr B\"]] |> each(fn([1..9, \"Mr \" + who]) = print(who))", "A\nB");
    fails("[[20 \"Mr B\"]] |> each(fn([1..9, \"Mr \" + who]) = print(who))", "E006");
    ok("print([3 30] |> map(fn(n) = match n\n  1..9 -> \"one\"\n  _ -> \"more\"\nend))", "[\"one\" \"more\"]");
}

#[test]
fn patterns_on_ranges_and_texts_badly_written() {
    let r = fails("print(match 1\n  x..5 -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("a range in a pattern goes from a number to a number"), "{}", r.stderr);
    assert!(r.stderr.contains("use a guard"), "{}", r.stderr);
    let r = fails("print(match 1\n  1.. -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("expected a number after `..`"), "{}", r.stderr);
    let r = fails("print(match \"a\"\n  1..\"z\" -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("expected a number after `..`"), "{}", r.stderr);
    let r = fails("print(match \"a\"\n  n + \"!\" -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("only a text can come before `+` in a pattern"), "{}", r.stderr);
    assert!(r.stderr.contains("ends_with"), "{}", r.stderr);
    let r = fails("print(match \"a\"\n  \"a\" + Some(x) -> 1\n  _ -> 2\nend)", "E001");
    assert!(r.stderr.contains("after `+`, a pattern takes a name or `_`"), "{}", r.stderr);
    fails("print(match \"a\"\n  \"{1}\" + x -> 1\n  _ -> 2\nend)", "E001");
    fails("fn f(\"a\" + x + y) = 1", "E001");
    // Alternatives cannot give names.
    fails("print(match \"a\"\n  \"a\" + x | \"b\" + x -> x\n  _ -> \"\"\nend)", "E001");
}

#[test]
fn types() {
    ok(
        "type Shape = Circle(r) | Square(side) | Empty\nfn area(Circle(r)) = 3 * r * r\nfn area(Square(s)) = s * s\nfn area(Empty) = 0\nprint(map([Circle(1) Square(2) Empty] area))",
        "[3 4 0]",
    );
    ok("type P = P(x y)\np = P(1 2)\nprint(p.x p.y p type_of(p))", "1 2 P(1 2) P");
    ok("type T = Leaf | Node(l v r)\nprint(Node(Leaf 1 Leaf) == Node(Leaf 1 Leaf))", "true");
}

#[test]
fn option_result_and_question_mark() {
    ok("fn f(a b)\n  x = parse_int(a)?\n  y = parse_int(b)?\n  Ok(x + y)\nend\nprint(f(\"1\" \"2\") is_err(f(\"1\" \"z\")))", "Ok(3) true");
    ok("print(unwrap_or(None 0) unwrap(Ok(3)) map(Some(2) fn(x) = x * 10) is_some(Some(1)))", "0 3 Some(20) true");
    fails("unwrap(None)", "E013");
    fails("x = Some(1)?", "E016");
}

#[test]
fn names_change() {
    ok("x = 1\nx = x + 1\nprint(x)", "2");
    ok("x = 1\nx += 1\nx -= 5\nx *= 4\nx /= 2\nprint(x)", "-6.0");
    ok("name = \"a\"\nname += \"b\"\nname += 1\nprint(name)", "ab1");
    ok("fn f(x)\n  x = x * 2\n  x\nend\nprint(f(2))", "4");
    // A block changes the names of the code around it; a new name stays in it.
    ok("x = 1\nif true then\n  x = 2\n  y = 3\nend\nprint(x)", "2");
    ok("fn f(n)\n  r = \"small\"\n  if n > 10 then\n    r = \"big\"\n  end\n  r\nend\nprint(f(1) f(100))", "small big");
    // On the line of `then`, `else` or `->`, a branch may give a value to a name.
    ok("best = 0\nfor x in [3 9 4] do\n  if x > best then best = x\nend\nprint(best)", "9");
    ok("t = 0\nfor x in 1..4 do if x % 2 == 0 then t += x else t -= 1\nprint(t)", "4");
    ok("n = 0\nfor v in [Some(2) None Some(5)] do\n  match v\n    Some(x) -> n += x\n    None -> n = n - 1\n  end\nend\nprint(n)", "6");
    ok("fn sign(n)\n  s = \"zero\"\n  if n > 0 then s = \"plus\" else if n < 0 then s = \"minus\"\n  s\nend\nprint(sign(4) sign(-2) sign(0))", "plus minus zero");
    ok("a = 1\nb = 2\nif a < b then [a b] = [b a]\nprint(a b)", "2 1");
    // Where the value of the `if` is used, a branch is a value.
    fails("x = 1\ny = if x > 0 then z = 2 else 3", "E019");
    // Several names at once: the values are computed first.
    ok("a = 1\nb = 2\n[a b] = [b a]\nprint(a b)", "2 1");
    // The value read before a change is the old one.
    ok("x = 1\ny = x + (do\n  x = 10\n  1\nend)\nprint(y x)", "2 10");
    ok("fn f(a)\n  b = a + (do\n    a = 100\n    1\n  end)\n  [a b]\nend\nprint(f(1))", "[100 2]");
    // A function keeps the values it saw when it was made.
    ok("fn f()\n  n = 1\n  g = fn() = n\n  n = 2\n  [g() n]\nend\nprint(f())", "[1 2]");
    ok("fs = []\nfor i in 1..3 do fs = push(fs fn() = i * 10)\nprint(map(fs fn(f) = f()))", "[10 20 30]");
    // A value itself never changes: another name for it keeps it.
    ok("xs = [1 2]\nys = xs\nxs = push(xs 3)\nprint(xs ys)", "[1 2 3] [1 2]");
    // Tests are like functions: they have their own names.
    let r = fails("p = {a: 1}\np.a = 2", "E001");
    assert!(r.stderr.contains("p = {..p a: 2}"), "{}", r.stderr);
    let r = fails("xs = [1 2]\nxs[0] = 5", "E001");
    assert!(r.stderr.contains("xs = set_at(xs 0 5)"), "{}", r.stderr);
    let r = fails("xs = [1 2]\nxs[0] += 5", "E001");
    assert!(r.stderr.contains("`+=` changes a name"), "{}", r.stderr);
}

#[test]
fn a_function_does_not_change_the_names_outside_of_it() {
    let r = fails("count = 0\nfn hit()\n  count = count + 1\nend\nhit()", "E011");
    assert!(r.stderr.contains("`count` is defined outside of this function, which cannot change it"), "{}", r.stderr);
    assert!(r.stderr.contains("the last line of `hit`") && r.stderr.contains("\n        count = hit()\n"), "{}", r.stderr);
    let r = fails("fn f(xs)\n  n = 0\n  each(xs fn(x)\n    n += x\n  end)\n  n\nend\nprint(f([1]))", "E011");
    assert!(r.stderr.contains("A loop (`for`, `while`) does change the names"), "{}", r.stderr);
    // Without reading it, it is a new name of the function.
    ok("count = 0\nfn f()\n  count = 5\n  count\nend\nprint(f() count)", "5 0");
    // The loop written with `for` is not a function.
    ok("fn f(xs)\n  n = 0\n  for x in xs do n += x\n  n\nend\nprint(f([1 2 3]))", "6");
    // A function keeps its value.
    let r = fails("fn f() = 1\nf = 2", "E011");
    assert!(r.stderr.contains("already defined"), "{}", r.stderr);
    let r = fails("fn f()\n  fn g() = 2\n  g = 3\n  g\nend", "E011");
    assert!(r.stderr.contains("`g` is a function: it keeps its value"), "{}", r.stderr);
}

#[test]
fn a_name_changes_with_a_value_that_reads_it() {
    // The value is taken apart before its name changes.
    let take = "  sum = 0\n  while len(xs) > 0 do\n    [x ..xs] = xs\n    sum += x\n  end\n";
    ok(&format!("fn total(xs)\n{take}  [sum xs]\nend\nprint(total([1 2 3]))"), "[6 []]");
    ok("fn f()\n  a = [1 2]\n  b = 0\n  [a b] = a\n  [a b]\nend\nprint(f())", "[1 2]");
    ok("fn f(p)\n  {inner: p} = p\n  p\nend\nprint(f({inner: 3}))", "3");
    // A function given to a name that has a value reads the old one.
    ok("fn twice(f)\n  f = fn(x) = f(f(x))\n  f\nend\ng = twice(fn(x) = x + 1)\nprint(g(0))", "2");
    ok("fn all(fs)\n  acc = fn(x) = x\n  for f in fs do acc = fn(x) = f(acc(x))\n  acc\nend\nh = all([fn(x) = x + 1 fn(x) = x * 2])\nprint(h(5))", "12");
    // A new name is the function itself.
    ok("fn f()\n  down = fn(n) = if n == 0 then \"end\" else down(n - 1)\n  down(3)\nend\nprint(f())", "end");
    // What is on the left is read first.
    ok("fn f()\n  x = [10 20 30]\n  x[do\n    x = [1 2 3]\n    1\n  end]\nend\nprint(f())", "20");
    ok("fn f()\n  c = 3\n  if c <= (do\n    c = -1\n    0\n  end) then \"then\" else \"else\"\nend\nprint(f())", "else");
}

#[test]
fn a_block_of_the_top_level_changes_only_its_values() {
    // A built-in, a function or a type keeps its meaning after the block.
    ok("for xs in [[1 2] [3 4]] do\n  sum = xs[0] + xs[1]\n  print(sum)\nend\nprint(sum([1 2 3]))", "3\n7\n6");
    ok("fn area(w h) = w * h\nfor [w h] in [[1 2] [3 4]] do\n  area = w * h\n  print(area)\nend\nprint(area(2 3))", "2\n12\n6");
    ok("fn biggest(xs) = max(xs)\nif true then\n  max = 5\n  print(max)\nend\nprint(biggest([1 7]))", "5\n7");
    ok("do\n  pi = 3\n  print(pi)\nend\nprint(pi > 3.1)", "3\ntrue");
    // Names of its own, new at each turn: each function keeps its own.
    ok(
        "fs = []\nfor x in [1 2] do\n  label = \"item {x}\"\n  fs = push(fs fn() = label)\nend\nprint(map(fs fn(f) = f()))",
        "[\"item 1\" \"item 2\"]",
    );
    // The value may be given further down: this one is the block's.
    ok("if true then\n  later = 1\n  print(later)\nend\nlater = 2\nprint(later)", "1\n2");
}

#[test]
fn the_list_of_a_loop_is_computed_apart_from_its_names() {
    let pick =
        |list: &str| format!("base = [1 2]\nopt = Some(9)\nfor y in (match opt\n  Some(n) -> {list}\n  None -> base\nend) do print(y)");
    ok(&pick("[..base n]"), "1\n2\n9");
    ok(&pick("[n ..base]"), "9\n1\n2");
    ok(
        "fn f(xs)\n  out = []\n  for y in (do\n    n = 9\n    [n ..xs]\n  end) do out = push(out y)\n  out\nend\nprint(f([1 2]))",
        "[9 1 2]",
    );
}

#[test]
fn a_name_without_a_value_needs_a_first_one() {
    for code in ["total += 1", "total = total + 1", "for x in [1 2] do total += x", "fn f(x)\n  total += x\n  total\nend\nprint(f(1))"] {
        let r = fails(code, "E003");
        assert!(r.stderr.contains("`total` has no value yet") && r.stderr.contains("total = 0"), "{}", r.stderr);
        assert!(!r.stderr.contains("defined later") && !r.stderr.contains("W001"), "{}", r.stderr);
    }
    let r = fails("print(total)\ntotal = 1", "E003");
    assert!(r.stderr.contains("defined later, here"), "{}", r.stderr);
    let r = fails("x = 1\nbest = 0\nr = if x > best then best = x else best = 0\nprint(r)", "E019");
    assert!(r.stderr.contains("a branch of this `if` gives a value to a name"), "{}", r.stderr);
    let r = fails("grid = [[1 2] [3 4]]\ngrid[0][1] = 9", "E001");
    assert!(r.stderr.contains("grid = set_at(grid 0 set_at(grid[0] 1 9))"), "{}", r.stderr);
    ok("grid = [[1 2] [3 4]]\ngrid = set_at(grid 0 set_at(grid[0] 1 9))\nprint(grid)", "[[1 9] [3 4]]");
    let r = fails("p = {home: {city: \"Rome\"}}\np.home.city = \"Paris\"", "E001");
    assert!(r.stderr.contains("p = {..p home: {..p.home city: \"Paris\"}}"), "{}", r.stderr);
    ok("p = {home: {city: \"Rome\"}}\np = {..p home: {..p.home city: \"Paris\"}}\nprint(p.home.city)", "Paris");
}

#[test]
fn while_loops() {
    ok("i = 0\nwhile i < 3 do\n  print(i)\n  i += 1\nend", "0\n1\n2");
    ok("i = 0\nwhile i < 3 do i += 1\nprint(i)", "3");
    ok("i = 0\nr = while i < 3 do i += 1 end\nprint(r i)", "() 3");
    ok("while false do print(1)\nprint(2)", "2");
    ok(
        "fn sum_to(n)\n  total = 0\n  i = 1\n  while i <= n do\n    total += i\n    i += 1\n  end\n  total\nend\nprint(sum_to(100))",
        "5050",
    );
    // Many turns do not grow the stack.
    ok("i = 0\nwhile i < 300000 do i += 1\nprint(i)", "300000");
    let r = fails("i = 0\nwhile i do i += 1", "E005");
    assert!(r.stderr.contains("a condition must be `true` or `false`"), "{}", r.stderr);
    let r = fails("while true print(1) end", "E001");
    assert!(r.stderr.contains("expected `do`") && r.stderr.contains("while i < 10 do"), "{}", r.stderr);
    let r = fails("i = 0\nwhile i < 3 do\n  i += 1", "E020");
    assert!(r.stderr.contains("missing `end` to close this `while`"), "{}", r.stderr);
    ok("r = {while: 1 return: 2}\nprint(r.while r.return)", "1 2");
}

#[test]
fn return_leaves_the_function() {
    ok(
        "fn first_big(xs)\n  for x in xs do\n    if x > 10 then return x\n  end\n  -1\nend\nprint(first_big([1 20 30]) first_big([1]))",
        "20 -1",
    );
    ok("fn f(xs)\n  i = 0\n  while i < len(xs) do\n    if xs[i] == 3 then return i\n    i += 1\n  end\n  None\nend\nprint(f([1 2 3]) f([]))", "2 None");
    ok("fn g()\n  return\nend\nprint(g())", "()");
    ok("fn h(x)\n  if x then\n    return 1\n  end\n  2\nend\nprint(h(true) h(false))", "1 2");
    ok(
        "fn sign(n)\n  if n < 0 then return \"minus\"\n  if n == 0 then return \"zero\"\n  \"plus\"\nend\nprint(sign(-1) sign(0) sign(5))",
        "minus zero plus",
    );
    // Of the function it is written in, not of the one that calls it.
    ok("fn f(xs) = map(xs fn(x)\n  if x > 1 then return 0\n  x\nend)\nprint(f([1 2 3]))", "[1 0 0]");
    // `?` leaves the function from inside a loop too.
    ok("fn all(xs)\n  out = []\n  for x in xs do\n    n = parse_int(x)?\n    out = push(out n)\n  end\n  Ok(out)\nend\nprint(all([\"1\" \"2\"]) is_err(all([\"1\" \"b\"])))", "Ok([1 2]) true");
    let r = fails("return 1", "E016");
    assert!(r.stderr.contains("`return` can only be used inside a function"), "{}", r.stderr);
    let r = fails("for x in [1] do return x", "E016");
    assert!(r.stderr.contains("inside a function"), "{}", r.stderr);
}

#[test]
fn helpful_errors() {
    let r = fails("print(lenght([1]))", "E003");
    assert!(r.stderr.contains("`len`"), "{}", r.stderr);
    let r = fails("fn square(x) = x * x\nprint(sqaure(2))", "E003");
    assert!(r.stderr.contains("did you mean `square`?"), "{}", r.stderr);
    let r = fails("let x = 1", "E001");
    assert!(r.stderr.contains("`name = other` changes it later"), "{}", r.stderr);
    // `print "hi"` is a call without parentheses; a record after the name is not.
    ok("print(\"hi\")", "hi");
    let r = fails("print {a: 1}", "E001");
    assert!(r.stderr.contains("print(...)"), "{}", r.stderr);
    fails("fn add(a b) = a + b\nadd(1)", "E004");
    fails("len(1 2)", "E004");
    let r = fails("print(\"adult: \" + true)", "E005");
    assert!(r.stderr.contains("{x}"), "{}", r.stderr);
    fails("if 1 then 2 else 3", "E005");
    fails("fn f(0) = 0\nf(1)", "E006");
    fails("[1 2][5]", "E007");
    fails("1 / 0", "E008");
    fails("None()", "E009");
    fails("{a: 1}.b", "E010");
    fails("10 ** 100000", "E023");
    fails("assert_eq(1 2)", "E015");
    fails("print(\"oops)", "E002");
    fails("x = if true then 1", "E019");
    fails("fn f(x)\n  x", "E020");
    fails("fail(\"stop\")", "E021");
    fails("int(\"abc\")", "E022");
    fails("y = x + 1\nx = 2", "E003");
    let r = fails("x = f()\nfn f() = y + 1\ny = 2", "E003");
    assert!(r.stderr.contains("not defined yet") && r.stderr.contains("defined later"), "{}", r.stderr);
    fails("True", "E003");
    fails("x = 1 < 2 < 3", "E001");
}

#[test]
fn errors_point_at_the_right_place() {
    let r = fails("x = 1\ny = [1 2]\nz = y[7]", "E007");
    assert!(r.stderr.contains("<code>:3:7"), "{}", r.stderr);
    let r = fails("fn f(x) = x / 0\nfn g(x) = f(x) + 1\ng(1)", "E008");
    assert!(r.stderr.contains("in `f`") && r.stderr.contains("in `g`"), "{}", r.stderr);
}

#[test]
fn warnings_do_not_stop_the_program() {
    let r = warns("type Light = Red | Green\nfn next(Red) = Green\nprint(next(Red))", "W002");
    assert_eq!(r.stdout.trim(), "Green");
    warns("fn f(x)\n  unused = 1\n  x\nend\nprint(f(1))", "W001");
    warns("fn sum(x) = x\nprint(sum(1))", "W003");
    warns("print(match 1\n  _ -> 0\n  1 -> 1\nend)", "W004");
    warns("print(match Some(1)\n  Some(x) -> x\nend)", "W002");
    warns("print(match [1]\n  [x, ..rest] -> x + len(rest)\nend)", "W002");
}

#[test]
fn french_messages() {
    let r = common::rythme_lang("fr", &["-e", "print(lenght([1]))"]);
    assert!(r.stderr.contains("erreur[E003]: nom inconnu `lenght`"), "{}", r.stderr);
    assert!(r.stderr.contains("aide"), "{}", r.stderr);
    let r = common::rythme(&["--lang", "fr", "-e", "fn f() = 1\nf = 2"]);
    assert!(r.stderr.contains("déjà défini"), "{}", r.stderr);
}

#[test]
fn for_loops() {
    ok("for x in [1 2 3] do print(x * 10) end", "10\n20\n30");
    ok("for i in 1..3 do\n  print(i * i)\nend", "1\n4\n9");
    // On one line, `end` is not needed; the next line is not in the loop.
    ok("for x in [1 2 3] do print(x * 10)\nprint(\"after\")", "10\n20\n30\nafter");
    ok("fn show(xs)\n  for x in xs do print(x)\n  \"done\"\nend\nprint(show([1]))", "1\ndone");
    ok("print([for x in [1] do print(x)])", "1\n[()]");
    // The loop gives `()`, and changes the names of the code around it.
    ok("total = 0\nr = for x in [1 2] do print(total + x) end\nprint(r total)", "1\n2\n() 0");
    ok("total = 0\nfor x in [1 2 3] do\n  total = total + x\nend\nprint(total)", "6");
    ok("total = 0\nfor x in [1 2 3] do total += x\nprint(total)", "6");
    ok("old = 0\nfor name age in dict([[\"Ada\" 36] [\"Alan\" 41]]) do\n  if age > old then\n    old = age\n  end\nend\nprint(old)", "41");
    // The names of the loop are new at each turn, and gone after it.
    ok("x = 5\nfor x in [1 2] do print(x)\nprint(x)", "1\n2\n5");
    // The list is read once, before the first turn.
    ok("xs = [1 2]\nfor x in xs do xs = push(xs x)\nprint(xs)", "[1 2 1 2]");
    // The variable can be taken apart, with the patterns of parameters.
    ok("for [i x] in enumerate([\"a\" \"b\"]) do print(\"{i}: {x}\") end", "0: a\n1: b");
    ok("people = [{name: \"Ada\" age: 36} {name: \"Alan\" age: 41}]\nfor {name age} in people do print(name age) end", "Ada 36\nAlan 41");
    ok("for Some(x) in [Some(1) Some(2)] do print(x) end", "1\n2");
    ok("for x: Int in [1 2] do print(x) end", "1\n2");
    // A dict gives its keys and values, a set its elements.
    ok("for name age in dict([[\"Ada\" 36] [\"Alan\" 41]]) do print(name age) end", "Ada 36\nAlan 41");
    ok("for x in set([3 1 3]) do print(x) end", "1\n3");
    // Loops in functions, inside each other, and closures over the variable.
    ok("fn show(xs) = for x in xs do print(x) end\nshow([1 2])", "1\n2");
    ok("for x in [1 2] do for y in [3 4] do print(x * y) end end", "3\n4\n6\n8");
    ok("for x in [1 2] do print(fn() = x) end", "<fn>\n<fn>");
    // `each` given another meaning does not change the loop.
    ok("fn each(xs f) = print(\"mine\")\nfor x in [1] do print(x) end", "1");
    // `in` stays a name; `for` is a field name like the other keywords.
    ok("in = 2\nprint(in)", "2");
    ok("r = {for: 1}\nprint(r.for)", "1");
}

#[test]
fn for_loops_explain_their_errors() {
    let r = fails("for x in 5 do print(x) end", "E005");
    assert!(r.stderr.contains("`for` goes through a list, a dict or a set, but got Int 5"), "{}", r.stderr);
    let r = fails("fn f(n) = for x in n do print(x) end\nf(\"abc\")", "E005");
    assert!(r.stderr.contains("`for` goes through a list, a dict or a set, but got Text"), "{}", r.stderr);
    let r = fails("for k v in [1 2] do print(k) end", "E004");
    assert!(r.stderr.contains("one element at a time") && r.stderr.contains("for [i x] in enumerate(xs) do"), "{}", r.stderr);
    let r = fails("for k in dict([[\"a\" 1]]) do print(k) end", "E004");
    assert!(r.stderr.contains("for key value in ages do"), "{}", r.stderr);
    let r = fails("for x in [1 2] print(x) end", "E001");
    assert!(r.stderr.contains("expected `do`") && r.stderr.contains("for x in list do"), "{}", r.stderr);
    let r = fails("for x [1 2] do print(x) end", "E001");
    assert!(r.stderr.contains("expected `in`"), "{}", r.stderr);
    let r = fails("for x in [1 2] do\n  print(x)", "E020");
    assert!(r.stderr.contains("missing `end` to close this `for`"), "{}", r.stderr);
    let r = fails("for x, y in [1] do print(x) end", "E001");
    assert!(r.stderr.contains("write the names without commas"), "{}", r.stderr);
    let r = fails("for x in [1]:\n  print(x)", "E001");
    assert!(r.stderr.contains("not with `:` or braces"), "{}", r.stderr);
    let r = fails("for (x in [1]) { print(x) }", "E001");
    assert!(r.stderr.contains("needs no parentheses"), "{}", r.stderr);
    let r = fails("for = 3", "E001");
    assert!(r.stderr.contains("`for` is a word of the language, not a name"), "{}", r.stderr);
    let r = fails("for 3 in [1] do print(1) end", "E001");
    assert!(r.stderr.contains("a name after `for`"), "{}", r.stderr);
    let r = fails("for x in [1] do break end", "E001");
    assert!(r.stderr.contains("leave it with `return`"), "{}", r.stderr);
    let r = fails("for x in [1] do\n  continue\nend", "E001");
    assert!(r.stderr.contains("put the rest of the loop in an `if`"), "{}", r.stderr);
}

#[test]
fn a_call_reads_its_function_first() {
    let body = "f = fn(x) = x\nh = fn(x) = x * 100\n";
    ok(&format!("{body}do\n  print(f(do\n    f = h\n    2\n  end))\nend\nprint(f(2))"), "2\n200");
}

#[test]
fn a_name_that_its_line_gives_or_a_block_gave() {
    // The help is the one of the name that is called.
    let r = fails("fn f(xs)\n  length = length(xs)\n  length\nend\nprint(f([1]))", "E003");
    assert!(r.stderr.contains("use `len`") && !r.stderr.contains("length = 0"), "{}", r.stderr);
    let r = fails("xs = [1 2]\nsum = sum(xs)\nprint(sum)", "E003");
    assert!(r.stderr.contains("`sum` is already the new name") && r.stderr.contains("my_sum = ..."), "{}", r.stderr);
    ok("fn f(xs)\n  sum = sum(xs)\n  sum\nend\nprint(f([1 2]))", "3");
    // Two lines that need the first value; a name badly written.
    let r = fails("fn f(a b)\n  total += a\n  total += b\n  total\nend\nprint(f(1 2))", "E003");
    assert!(r.stderr.contains("`total` has no value yet") && !r.stderr.contains("further down"), "{}", r.stderr);
    let r = fails("total = 0\nfor x in [1 2] do totl += x\nprint(total)", "E003");
    assert!(r.stderr.contains("if you meant `total`") && r.stderr.contains("totl = 0"), "{}", r.stderr);
    let r = fails("min_x = 100\nfor x in [3 5] do\n  max_x = if x > max_x then x else max_x\nend\nprint(min_x)", "E003");
    assert!(r.stderr.contains("max_x = 0") && r.stderr.matches("error[").count() == 1, "{}", r.stderr);
    let r = fails("count += 1\nprint(count)", "E003");
    assert!(r.stderr.contains("count = 0") && !r.stderr.contains("my_count"), "{}", r.stderr);
    // A function given to another one, and a name that a block hides.
    let r = fails("ws = [\"a\"]\nupper = map(ws upper)\nprint(upper)", "E003");
    assert!(r.stderr.contains("my_upper = ..."), "{}", r.stderr);
    let r = fails("for w in [\"a\"] do\n  length = len(w)\n  print(length)\nend\nprint(length(\"abc\"))", "E003");
    assert!(r.stderr.contains("use `len`") && !r.stderr.contains("this block only"), "{}", r.stderr);
    let r = fails("x = do\n  print(big)\n  big = 3\n  big + 1\nend\nprint(x)", "E003");
    assert!(r.stderr.contains("further down") && !r.stderr.contains("this block only"), "{}", r.stderr);
    let r = fails("fn f(0)\n  big = 1\n  print(big)\nend\nfn f(n)\n  print(big + n)\nend\nf(2)", "E003");
    assert!(!r.stderr.contains("this block only"), "{}", r.stderr);
    let r = fails("score = 0\nfn hit(n)\n  if n > 0 then score = score + 1\n  print(score)\nend\nhit(2)", "E011");
    assert!(!r.stderr.contains("E024"), "{}", r.stderr);
    // The block uses its new name: what is lost is the last line.
    let r = fails("n = 3\nif n > 1 then\n  y = 2\n  y * 2\nelse\n  n\nend\nprint(n)", "E024");
    assert!(r.stderr.contains("this line computes a value") && !r.stderr.contains("new name"), "{}", r.stderr);
    // Given in a branch, used after it: one message, and what to do.
    let r = fails("n = 5\nif n > 1 then\n  msg = \"big\"\nelse\n  msg = \"small\"\nend\nprint(msg)", "E024");
    assert!(r.stderr.contains("`msg` is a new name of this block") && r.stderr.contains("  msg = ..."), "{}", r.stderr);
    assert!(!r.stderr.contains("E003") && !r.stderr.contains("W001"), "{}", r.stderr);
    ok("n = 5\nmsg = \"\"\nif n > 1 then\n  msg = \"big\"\nelse\n  msg = \"small\"\nend\nprint(msg)", "big");
    let r = fails("for x in [1 5] do\n  big = x\n  print(x)\nend\nprint(big)", "E003");
    assert!(r.stderr.contains("a name of this block only") && !r.stderr.contains("W001"), "{}", r.stderr);
    // A name of a function says nothing of the lines after it.
    let r = fails("fn f()\n  if true then\n    big = 1\n    print(big)\n  end\nend\nf()\nprint(big)", "E003");
    assert!(!r.stderr.contains("a name of this block only"), "{}", r.stderr);
    // A key of a dict is given with `put`.
    let r = fails("d = dict([[\"a\" dict([[\"n\" 1]])]])\nd[\"a\"][\"n\"] = 5", "E001");
    assert!(r.stderr.contains("d = put(d \"a\" put(d[\"a\"] \"n\" 5))") && !r.stderr.contains("set_at"), "{}", r.stderr);
}
