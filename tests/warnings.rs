//! Warnings about what a program loses without a word: a result, an error,
//! a task, the new value of a name; and the programs that look alike and
//! must stay silent. (See `crates/rythme-vm/src/check/lost.rs` and `crates/rythme-vm/src/check/kept.rs`.)

mod common;

use common::{rythme, rythme_lang};

/// A folder with these files: each test has its own.
fn folder(files: &[(&str, &str)]) -> std::path::PathBuf {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("rythme-warnings-{}-{n}", std::process::id())).join("app");
    for (name, content) in files {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, content).unwrap();
    }
    dir
}

fn check(code: &str, lang: &str) -> String {
    let file = folder(&[("prog.ry", code)]).join("prog.ry");
    let r = rythme_lang(lang, &["check", file.to_str().unwrap()]);
    r.stderr
}

/// `rythme check` gives this warning, once, at this line and column, with
/// this line somewhere in it; nothing else, and no error.
#[track_caller]
fn warns(code: &str, warning: &str, at: &str, line: &str) {
    let e = check(code, "en");
    assert_eq!(e.matches("warning[").count(), 1, "one warning for:\n{code}\n{e}");
    assert!(!e.contains("error["), "{code}\n{e}");
    assert!(e.contains(&format!("warning[{warning}]")) && e.contains(&format!("prog.ry:{at}\n")), "{warning} at {at} for:\n{code}\n{e}");
    assert!(e.lines().any(|l| l.trim_start().trim_start_matches("= help: ") == line), "`{line}` for:\n{code}\n{e}");
}

#[track_caller]
fn quiet(code: &str) {
    let e = check(code, "en");
    assert!(e.is_empty(), "nothing to say about:\n{code}\n{e}");
}

#[test]
fn a_sorted_list_that_is_lost() {
    warns("xs = [3 1 2]\nxs.sort()\nprint(xs)", "W008", "2:1", "xs = xs.sort()");
    warns("notes = [12 8 15]\nsort(notes)\nprint(notes)", "W008", "2:1", "notes = sort(notes)");
    warns("xs = [2 1]\nxs.sort\nprint(xs)", "W008", "2:1", "xs = xs.sort");
    warns("xs = [2 1]\nxs.remove_at(0)\nprint(xs)", "W008", "2:1", "xs = xs.remove_at(0)");
    warns("xs = [2 1]\nxs.map(fn(x) = x * 2)\nprint(xs)", "W008", "2:1", "xs = xs.map(fn(x) = x * 2)");
    warns("xs = [\"a\"]\nxs.map(upper)\nprint(xs)", "W008", "2:1", "xs = xs.map(upper)");
    // Not the name itself, when the result is something else.
    warns("xs = [2 1]\nxs.len()\nprint(xs)", "W008", "2:1", "To keep it, give it a name: `new = len(x)`");
    // A function that may do something, a value checked on purpose, a field.
    quiet("xs = [2 1]\nxs.map(fn(x) = print(x))\nfn show(x) = print(x)\nxs.map(show)\nsort([1 2])\nprint(sum(xs))");
    quiet("s = {sort: fn() = print(\"sorting\")}\ns.sort()\nprint(1)");
    quiet("fn sort_all(xs) = print(xs)\nsort_all([1])\nprint(1)");
}

#[test]
fn names_that_get_new_values_keep_their_kind() {
    warns("c = [\"a\"]\nc = c.push(\"b\")\nc.push(\"c\")\nprint(c)", "W008", "3:1", "c = c.push(\"c\")");
    warns("fn f()\n  c = []\n  c = c.push(1)\n  c.push(2)\n  c\nend\nprint(f())", "W008", "4:3", "c = c.push(2)");
    let convert = "Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`";
    warns("r = input(\"A? \")\nprint(r)\nr = input(\"B? \")\nif r == 4 then print(1)", "W006", "4:6", convert);
    warns("n = 0\nfor i in 1..3 do n += 2\nn = n + 1\nprint(n)\nn = 5\nprint(n == \"5\")", "W006", "6:9", convert);
    // A counter given a text by the loop: it never ends.
    warns("tries = 0\nwhile tries != 4 do\n  tries = input(\"? \")\nend", "W006", "2:13", convert);
    // Values of two kinds, one of which may be equal.
    quiet("x = 0\nx = input(\"? \")\nif x == \"a\" then print(1)\nif x == 0 then print(2)");
    quiet("x = 0\nwhile x != 4 do\n  x = int(input(\"? \"))\nend");
    quiet("fn g(a) = a\nx = 0\nx = g(\"4\")\nif x == \"4\" then print(1)");
    quiet("fn f(x)\n  x = \"a\"\n  x = \"b\"\n  x == 1\nend\nprint(f(1))");
    quiet("c = {push: fn(x) = print(x)}\nc = {..c, n: 1}\nc.push(2)\nprint(c.n)");

    // Only a warning: a program that runs is never refused for it.
    let file = folder(&[("a.ry", "n = 0\nn = 5\nif n == 0 then print(n.upper())\nprint(\"ran\")")]).join("a.ry");
    let r = rythme(&[file.to_str().unwrap()]);
    assert_eq!((r.code, r.stdout.trim()), (0, "ran"), "{}", r.stderr);
}

#[test]
fn an_error_that_is_lost() {
    warns("write_file(\"x.txt\" \"hi\")\nprint(\"saved\")", "W008", "1:1", "unwrap(write_file(\"x.txt\" \"hi\"))");
    warns("write_file(\"x.txt\" \"hi\")", "W008", "1:1", "unwrap(write_file(\"x.txt\" \"hi\"))");
    warns("fn save(t) = write_file(\"x.txt\" t)\nsave(\"a\")\nprint(1)", "W008", "2:1", "unwrap(save(\"a\"))");
    warns("fn main()\n  x = parse_int(\"a\")?\n  print(x)\nend\nmain()", "W008", "5:1", "unwrap(main())");
    warns("fn main()\n  if len(args()) == 0 then return Err(\"no file\")\n  print(1)\nend\nmain()", "W008", "5:1", "unwrap(main())");
    warns(
        "fn main()\n  x = parse_int(\"1\")?\n  print(x)\n  Ok(())\nend\nif len(args()) == 0 then main()",
        "W008",
        "6:26",
        "unwrap(main())",
    );
    // What the help says to write is silent.
    quiet("unwrap(write_file(\"x.txt\" \"hi\"))\n_ = write_file(\"x.txt\" \"hi\")\nmatch write_file(\"x.txt\" \"a\")\n  Ok(_) -> print(1)\n  Err(e) -> print(e)\nend");
    quiet("fn main()\n  x = parse_int(\"1\")?\n  print(x)\n  Ok(())\nend\nunwrap(main())");
    quiet("fn save(t)\n  write_file(\"x.txt\" t)?\n  write_file(\"y.txt\" t)\nend\nprint(save(\"a\"))");
    // Nothing to delete is no error; a missing value is not one either; nor is what is shown.
    quiet("delete_file(\"old.txt\")\nfn clean() = delete_file(\"old.txt\")\nclean()\nprint(1)");
    quiet("fn show(xs)\n  x = first(xs)?\n  print(x)\nend\nshow([1])\nprint(2)");
    let r = rythme(&["-e", "fn f() = parse_int(\"a\")\nf()"]);
    assert!(r.stderr.is_empty() && r.stdout.starts_with("Err("), "{}{}", r.stdout, r.stderr);
}

#[test]
fn a_task_that_is_never_awaited() {
    warns("async fn main()\n  sleep(1)\n  print(\"main\")\nend\nmain()\nprint(\"end\")", "W008", "5:1", "await main()");
    warns("async fn f(x)\n  fail(\"boom {x}\")\nend\nf(1)\nsleep(0.2)\nprint(\"end\")", "W008", "4:1", "await f(1)");
    warns("async fn main() = print(\"main\")\nmain()", "W008", "2:1", "await main()");
    quiet("async fn main() = print(\"main\")\nawait main()\n_ = main()\nt = main()\nprint(await t)");
    // Work that goes on beside the program.
    quiet("async fn tick()\n  while true do\n    sleep(1)\n    print(\"tick\")\n  end\nend\ntick()\nprint(input(\"? \"))");
    quiet("async fn note(x) = print(x)\nnote(1)\nserve(8080 fn(r) = \"hi\")");
}

#[test]
fn the_new_value_of_a_name_lost_at_the_end_of_a_function() {
    warns(
        "fn zero(list)\n  for i in 0..len(list) - 1 do\n    list = set_at(list i 0)\n  end\nend\nprint(zero([1 2]))",
        "W001",
        "3:5",
        "list",
    );
    warns("fn inc(n)\n  n += 1\nend\nprint(inc(1))", "W001", "2:3", "n");
    warns("fn clamp(n)\n  if n > 10 then\n    n = 10\n  end\nend\nprint(clamp(11))", "W001", "3:5", "n");
    warns("fn total(xs)\n  t = 0\n  for x in xs do t += x\nend\nprint(total([1]))", "W001", "3:18", "t");
    // Given back, or read by the next round, or by a condition.
    quiet("fn inc(n)\n  n += 1\n  n\nend\nprint(inc(1))");
    quiet("fn show(xs)\n  i = 0\n  for x in xs do\n    i += 1\n    print(\"{i} {x}\")\n  end\nend\nshow([1])");
    quiet("fn show(xs)\n  i = 0\n  for x in xs do\n    print(\"{i} {x}\")\n    i += 1\n  end\nend\nshow([1])");
    quiet("fn down(n)\n  while n > 0 do\n    print(n)\n    n -= 1\n  end\nend\ndown(2)");
    // The value matters less than what is done to compute it.
    quiet("fn step(s)\n  print(s)\n  s + 1\nend\nfn play(s)\n  for _ in 1..3 do\n    s = step(s)\n  end\nend\nplay(0)");
    // Nothing comes after an endless loop.
    quiet("fn go(n)\n  while true do\n    n += 1\n  end\nend\ngo(1)");
    // Said once: a name that nothing reads.
    warns("fn f()\n  x = 1\n  x = 2\nend\nf()\nprint(1)", "W001", "2:3", "remove it, or name it `_x` if this is on purpose");
}

#[test]
fn a_name_of_outside_that_a_function_does_not_change() {
    warns("done = false\nfn finish()\n  done = true\nend\nfinish()\nprint(done)", "W001", "3:3", "done = finish()");
    let e = check("found = false\neach([1 2] fn(x)\n  found = true\nend)\nprint(found)", "en");
    assert!(e.contains("this `found` is a new name of the function") && e.contains("A loop (`for`, `while`) does change"), "{e}");
    let e = check("done = false\nfn finish(x)\n  if x > 1 then\n    done = true\n  end\n  print(x)\nend\nfinish(1)\nprint(done)", "en");
    assert!(e.contains("error[E024]") && e.contains("done = finish(...)") && !e.contains("before the block"), "{e}");
    quiet("done = false\nfn finish()\n  done = true\n  print(done)\nend\nfinish()\nprint(done)");
    // A name of a pattern is not a try to change the one of outside.
    let e = check("rest = 1\nprint(rest)\nfn f(p)\n  [a rest] = p\n  a\nend\nprint(f([1 2]))", "en");
    assert!(e.contains("`rest` is never used") && !e.contains("new name of the function"), "{e}");
    // The same words as before for a name that is nowhere else, and in a test.
    warns("fn f()\n  a = 1\n  print(2)\nend\nf()", "W001", "2:3", "remove it, or name it `_a` if this is on purpose");
    warns(
        "a = 1\nprint(a)\ntest \"t\"\n  a = 2\n  assert(true \"\")\nend",
        "W001",
        "4:3",
        "remove it, or name it `_a` if this is on purpose",
    );
}

#[test]
fn the_result_of_a_function_of_the_program_that_is_lost() {
    warns("fn add(l, x)\n  push(l, x)\nend\nlist = [1]\nadd(list, 2)\nprint(list)", "W008", "5:1", "list = add(list, 2)");
    warns("fn add(x, l) = l.push(x)\nlist = [1]\nadd(2, list)\nprint(list)", "W008", "3:1", "list = add(2, list)");
    warns("fn twice(n) = n * 2\ntwice(4)\nprint(1)", "W008", "2:1", "To keep it, give it a name: `new = twice(n)`");
    // An effect, a check, a function that is not known, or nothing to lose.
    quiet("fn add(l x)\n  print(x)\n  push(l x)\nend\nadd([1] 2)\nprint(1)");
    quiet("fn check(n) = if n < 0 then fail(\"negative\") else n\ncheck(4)\nfn at(xs i) = xs[i]\nat([1] 0)\nprint(1)");
    quiet("fn use_it(f x) = f(x)\nuse_it(print 1)\nfn nothing() = ()\nnothing()\nprint(1)");
}

#[test]
fn a_return_in_each() {
    let loops = "in a loop, `return` leaves the whole function: `for x in list do ... end`";
    warns(
        "fn big(list)\n  each(list fn(x)\n    if x > 2 then return true end\n  end)\n  return false\nend\nprint(big([1 4]))",
        "W008",
        "3:26",
        loops,
    );
    warns(
        "each([1 2] fn(x)\n  if x > 1 then return x end\n  print(x)\nend)",
        "W008",
        "2:24",
        "to go on to the next element, write `return` alone",
    );
    quiet("each([1 2] fn(x)\n  if x > 1 then return\n  if x < 0 then return print(\"no\")\n  print(x)\nend)");
    quiet("fn f(xs) = xs |> map(fn(x)\n  if x > 1 then return 1 end\n  x\nend)\nprint(f([1 2]))");
}

#[test]
fn main_that_is_never_called() {
    warns("fn main()\n  print(\"hi\")\nend", "W001", "1:4", "main()");
    warns("limit = 3\nasync fn main() = print(limit)", "W001", "2:1", "await main()");
    quiet("fn main() = print(\"hi\")\nmain()");
    quiet("fn main() = print(\"hi\")\nprint(\"start\")");
    quiet("fn main() = print(\"hi\")\ntest \"t\" = assert(true \"\")");
    quiet("fn main(name) = print(name)");
    quiet("fn area(r) = r * r");
    for (lang, line) in
        [("en", "If you write a function `main`, call it on the last line: `main()`"), ("fr", "appelez-la à la dernière ligne : `main()`")]
    {
        let r = rythme_lang(lang, &["help", "main"]);
        assert!(format!("{}{}", r.stdout, r.stderr).contains(line), "{}{}", r.stdout, r.stderr);
    }
    // Errors first.
    let e = check("fn main()\n  print(nam)\nend", "en");
    assert!(e.contains("error[E003]") && !e.contains("never called"), "{e}");
    // Called from another file.
    let dir = folder(&[("app.ry", "fn main() = print(\"hi\")"), ("start.ry", "use app\napp.main()")]);
    for file in ["app.ry", "start.ry"] {
        let r = rythme(&["check", dir.join(file).to_str().unwrap()]);
        assert!(r.stderr.is_empty(), "{file}: {}", r.stderr);
    }
}

#[test]
fn a_function_named_but_not_called() {
    let call = "`play_it` is a function: to call it, write `play_it()`";
    warns("fn play_it() = print(1)\nplay_it", "W008", "2:1", call);
    let e = check("fn play_it() = print(1)\nplay_it\nprint(2)", "en");
    assert!(e.contains("error[E024]") && e.contains(call) && !e.contains("to keep the value"), "{e}");
    warns("fn greet(name) = print(name)\ngreet", "W008", "2:1", "`greet` is a function: to call it, write `greet(...)`");
    // The last value is shown there.
    let r = rythme(&["-e", "fn play_it() = print(1)\nplay_it"]);
    assert!(r.stderr.is_empty(), "{}", r.stderr);
    quiet("x = 1\nx");
}

#[test]
fn a_loop_over_an_empty_range() {
    warns("for i in 5..1 do\n  print(i)\nend", "W004", "1:10", "to count down, write `for i in reverse(1..5) do`");
    quiet("n = 0\nfor i in 1..n do print(i)\nfor i in 5..5 do print(i)\nfor i in reverse(1..3) do print(i)\nprint(5..1)");
    let r = rythme_lang("en", &["help", "range"]);
    assert!(format!("{}{}", r.stdout, r.stderr).contains("to count down: `reverse(1..10)`"), "{}{}", r.stdout, r.stderr);
}

#[test]
fn braces_in_a_regex() {
    warns("print(\"2024\".matches(\"[0-9]{4}\"))", "E026", "1:28", "to repeat 4 times in a regex, write `\\{4\\}`");
    quiet("n = \"b\"\nprint(\"2024\".matches(\"[0-9]\\{4\\}\") \"ab\".matches(\"a{n}\") \"a4\".matches(\"^{4}\") \"{4}\")");
    let file = folder(&[("a.ry", "print(\"2024\".matches(\"[0-9]{4}\"))\n")]).join("a.ry");
    rythme(&["fix", file.to_str().unwrap()]);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "print(\"2024\".matches(\"[0-9]\\{4\\}\"))\n");
    assert_eq!(rythme(&[file.to_str().unwrap()]).stdout.trim(), "true");
}

#[test]
fn a_path_with_question_marks() {
    let e = check("x = {a: {b: 1}}\nprint(x.a?.b)", "en");
    assert!(e.matches("error[").count() == 1 && e.contains("write `dig(x [\"a\" \"b\"])`"), "{e}");
    let e = check("fn f()\n  x = {a: {b: {c: 1}}}\n  x?.a?.b.c\nend\nprint(f())", "en");
    assert!(e.contains("write `dig(x [\"a\" \"b\" \"c\"])`"), "{e}");
    // An Option or a Result: `dig` is not the answer.
    let e = check("print(read_file(\"x\")?.len)", "en");
    assert!(e.contains("handle the value with `match` or `unwrap_or`") && !e.contains("dig("), "{e}");
}

#[test]
fn a_function_with_a_question_mark_that_gives_its_value_alone() {
    let f = "users = [{id: 1 name: \"Ada\"}]\nfn name_of(id)\n  user = users.find(fn(u) = u.id == id)?\n  user.name\nend\n";
    warns(&format!("{f}print(name_of(1).unwrap_or(\"?\"))\nprint(is_some(name_of(1)))"), "W004", "4:3", "Some(user.name)");
    warns(&format!("{f}print(match name_of(1)\n  Some(n) -> n\n  _ -> \"?\"\nend)"), "W004", "4:3", "Some(user.name)");
    warns("fn double(t)\n  n = parse_int(t)?\n  n * 2\nend\nprint(unwrap(double(\"2\")))", "W004", "3:3", "Ok(n * 2)");
    // Used as it is: nothing is wrong.
    quiet(&format!("{f}print(name_of(1))\nif name_of(2) == None then print(\"nobody\")"));
    let good = f.replace("  user.name\n", "  Some(user.name)\n");
    quiet(&format!("{good}print(name_of(1).unwrap_or(\"?\"))"));
}

#[test]
fn the_same_warnings_in_french() {
    let e =
        check("notes = [2 1]\nnotes = notes.push(3)\nnotes.sort()\nfor i in 3..1 do print(i)\nwrite_file(\"a\" \"b\")\nprint(notes)", "fr");
    assert!(e.contains("le résultat de `sort` est perdu") && e.contains("`3..1` est vide"), "{e}");
    assert!(e.contains("si `write_file` échoue, rien ne le dit"), "{e}");
}

// ----- programs that must stay silent, and those beside them that must not ------

const DIVIDE: &str = "fn divide(a b)\n  if b == 0 then\n    print(\"cannot divide by zero\")\n    return Err(\"zero\")\n  end\n  print(a / b)\n  Ok(a / b)\nend\n";

#[test]
fn an_error_that_the_function_prints_itself() {
    quiet(&format!("{DIVIDE}divide(4 2)\ndivide(4 0)\nprint(\"end\")"));
    // Through another function, too.
    quiet(&format!("{DIVIDE}fn main()\n  x = divide(4 0)?\n  Ok(x)\nend\nmain()"));
    quiet("fn show(p)\n  match read_file(p)\n    Ok(t) -> Ok(len(t))\n    Err(e) -> do\n      print(\"cannot read {p}: {e}\")\n      Err(e)\n    end\n  end\nend\nshow(\"a\")\nprint(1)");
    quiet("fn load(p)\n  t = read_file(p)\n  if is_err(t) then\n    print(\"no\")\n    return t\n  end\n  t\nend\nload(\"a\")\nprint(1)");
    quiet("fn load(p) = read_file(p) |> map_err(fn(e) = print(\"cannot: {e}\"))\nload(\"a\")\nprint(1)");
    quiet("fn say(m) = print_error(m)\nfn f(p)\n  if p == \"\" then\n    say(\"empty\")\n    return Err(\"empty\")\n  end\n  print(p)\nend\nf(\"\")\nprint(1)");
    quiet("fn load(p) = read_file(p) |> debug\nload(\"a\")\nprint(1)");
    // What is printed when all goes well says nothing of the error.
    warns("fn f(p)\n  t = read_file(p)?\n  print(t)\n  for l in lines(t) do\n    if len(l) > 2 then print(l)\n  end\n  Ok(())\nend\nf(\"a\")\nprint(1)", "W008", "9:1", "unwrap(f(\"a\"))");
    warns("fn f(p)\n  match read_file(p)\n    Ok(t) -> do\n      print(t)\n      Ok(t)\n    end\n    Err(e) -> Err(e)\n  end\nend\nf(\"a\")\nprint(1)", "W008", "10:1", "unwrap(f(\"a\"))");
}

#[test]
fn an_error_that_is_seen_below() {
    quiet("test \"t\"\n  write_file(\"t.txt\" \"x\")\n  assert_eq(read_file(\"t.txt\") Ok(\"x\"))\nend");
    quiet("write_file(\"t.txt\" \"hello\")\nmatch read_file(\"t.txt\")\n  Ok(t) -> print(t)\n  Err(e) -> print(\"problem: {e}\")\nend");
    quiet("create_folder(\"out\")\nfor i in 1..2 do unwrap(write_file(\"out/{i}.txt\" \"x\"))");
    quiet("fn f(p)\n  write_file(p \"x\")\n  read_file(p)\nend\nprint(f(\"t.txt\"))");
    quiet("for i in 1..2 do write_file(\"out/{i}.txt\" \"x\")\nprint(list_folder(\"out\"))");
    // Another file, a name only printed, or the code of another function.
    warns("write_file(\"a.txt\" \"x\")\nprint(read_file(\"b.txt\"))", "W008", "1:1", "unwrap(write_file(\"a.txt\" \"x\"))");
    warns("p = \"a.txt\"\nwrite_file(p \"x\")\nprint(\"saved in {p}\")", "W008", "2:1", "unwrap(write_file(p \"x\"))");
    warns(
        "fn save(t)\n  write_file(\"x.txt\" t)\n  print(\"saved\")\nend\nfn load() = read_file(\"x.txt\")\nsave(\"a\")\nprint(load())",
        "W008",
        "2:3",
        "unwrap(write_file(\"x.txt\" t))",
    );
}

#[test]
fn a_test_that_only_calls_a_function() {
    quiet("fn add(xs x) = push(xs x)\ntest \"t\"\n  xs = [1]\n  add(xs 2)\n  sort(xs)\n  map(xs fn(x) = x + 1)\n  assert_eq(xs [1])\nend");
    quiet("fn area(w h) = w * h\ntest \"t\"\n  area(0 0)\n  assert_eq(area(1 2) 2)\nend");
    // As before, for the functions that change nothing.
    warns("test \"t\"\n  xs = [1]\n  push(xs 2)\n  assert_eq(xs [1])\nend", "W008", "3:3", "xs = push(xs 2)");
}

#[test]
fn a_task_beside_a_program_that_goes_on() {
    let save = "async fn save(score) = append_file(\"scores.txt\" \"{score}\")\n";
    quiet(&format!("{save}fn main()\n  while true do\n    sleep(1)\n  end\nend\nsave(12)\nmain()"));
    quiet(&format!("{save}fn turn(n)\n  if n > 3 then exit(0)\n  print(n)\n  turn(n + 1)\nend\nfn main() = turn(1)\nsave(12)\nmain()"));
    let server = "fn start(n)\n  for i in 1..n do print(i)\nend";
    let dir = folder(&[
        ("server.ry", server),
        ("a.ry", &format!("use server\n{save}save(1)\nserver.start(3)")),
        ("a2.ry", &format!("use server\n{save}fn main() = server.start(3)\nsave(1)\nmain()")),
        ("b.ry", &format!("use server\n{save}server.start(3)\nsave(1)")),
    ]);
    for file in ["a.ry", "a2.ry"] {
        let a = rythme(&["check", dir.join(file).to_str().unwrap()]);
        assert!(a.stderr.is_empty(), "{}", a.stderr);
    }
    let b = rythme(&["check", dir.join("b.ry").to_str().unwrap()]);
    assert!(b.stderr.contains("the task of `save` is never awaited"), "{}", b.stderr);
    // A function that surely ends, or that nothing calls.
    warns(
        &format!("{save}fn main() = print(1)\nfn unused()\n  while true do sleep(1)\nend\nsave(12)\nmain()"),
        "W008",
        "6:1",
        "await save(12)",
    );
}

/// Each function is read once: with 40 levels of 4 calls, reading them again
/// at each call would never end.
#[test]
fn functions_that_call_others_many_times_are_checked_at_once() {
    let mut code = String::new();
    for i in (1..40).rev() {
        let next = format!("f{}(x)", i + 1);
        code += &format!("fn f{i}(x) = {}\n", if i == 39 { "x".to_string() } else { [next.as_str(); 4].join(" + ") });
    }
    code += "async fn job(x) = print(f1(x))\n";
    let e = check(&format!("{code}job(1)"), "en");
    assert!(e.contains("await job(1)"), "{e}");
}

#[test]
fn a_line_after_an_if_that_starts_inside_its_line() {
    quiet("fn sign(n) = do if n > 0 then\n    print(\"pos\")\n  else\n    print(\"neg\")\n  n\nend\nprint(sign(3))");
    quiet("y = do if 1 > 2 then\n    print(1)\n  else\n    print(2)\n  3\nend\nprint(y)");
    let e = check("fn sign(n) = do if n > 0 then\n    print(\"pos\")\n  else\n    print(\"neg\")\n    n\nend\nprint(sign(3))", "en");
    assert!(e.contains("warning[W013]") && e.contains("prog.ry:5:5"), "{e}");
}

#[test]
fn the_help_of_a_lost_result_changes_only_what_it_can() {
    warns("fn area(w h) = w * h\nw = 3\nh = 4\narea(w h)\nprint(1)", "W008", "4:1", "To keep it, give it a name: `new = area(w h)`");
    warns("fn shout(t) = upper(t)\nt = \"a\"\nshout(t)\nprint(1)", "W008", "3:1", "To keep it, give it a name: `new = shout(t)`");
    warns(
        "fn names(users) = map(users fn(u) = u.name)\nus = [{name: \"Ada\"}]\nnames(us)\nprint(1)",
        "W008",
        "3:1",
        "To keep it, give it a name: `new = names(users)`",
    );
    let size = "fn size(r) = {area: r.w * r.h}\nr = {w: 1 h: 2}\nsize(r)\nprint(1)";
    warns(size, "W008", "3:1", "To keep it, give it a name: `new = size(r)`");
    warns("fn older(p) = {..p, age: 3}\np = {age: 1}\nolder(p)\nprint(1)", "W008", "3:1", "p = older(p)");
    warns(
        "type Account = Account(money)\nfn deposit(a n) = Account(a.money + n)\na = Account(1)\ndeposit(a 5)\nprint(1)",
        "W008",
        "4:1",
        "a = deposit(a 5)",
    );
}

#[test]
fn a_function_that_does_nothing_on_purpose() {
    quiet("fn noop() = None\nfn log_it(msg) = false\nfn on_click(x)\n  :ok\nend\nfn done() = Ok(())\nnoop()\nlog_it(\"a\")\non_click(1)\ndone()\nprint(1)");
    warns("fn half(x) = x / 2\nhalf(4)\nprint(1)", "W008", "2:1", "To keep it, give it a name: `new = half(x)`");
}

#[test]
fn a_main_used_from_far_above() {
    let home = "fn main()\n  print(\"home\")\nend\n";
    let files = [("src/main.ry", "use ui/pages/home\nhome.main()"), ("src/ui/pages/home.ry", home)];
    let project = [&files[..], &[("rythme.toml", "name = \"site\"\nversion = \"0.1.0\"\nentry = \"src/main.ry\"\n")]].concat();
    for files in [&files[..], &project[..]] {
        let r = rythme(&["check", folder(files).join("src/ui/pages/home.ry").to_str().unwrap()]);
        assert!(r.stderr.is_empty(), "{}", r.stderr);
    }
    // The program of a project, and a file that no other one uses.
    let toml = "name = \"site\"\nversion = \"0.1.0\"\nentry = \"src/main.ry\"\n";
    for (files, file) in [
        (vec![("rythme.toml", toml), ("src/main.ry", home)], "src/main.ry"),
        (vec![("src/main.ry", "use ui/other/home\nprint(1)"), ("src/ui/pages/home.ry", home)], "src/ui/pages/home.ry"),
    ] {
        let r = rythme(&["check", folder(&files).join(file).to_str().unwrap()]);
        assert!(r.stderr.contains("`main` is never called"), "{file}: {}", r.stderr);
    }
}

#[test]
fn the_examples_of_the_help_have_no_warning() {
    for name in ["write_file", "append_file", "create_folder"] {
        let r = rythme_lang("en", &["help", name]);
        let text = format!("{}{}", r.stdout, r.stderr);
        assert!(text.contains(&format!("unwrap({name}(")), "{text}");
    }
    for (lang, topic) in [("en", "system"), ("fr", "system"), ("de", "csv"), ("ja", "system")] {
        let r = rythme_lang(lang, &["help", topic]);
        let text = format!("{}{}", r.stdout, r.stderr);
        assert!(text.contains("  unwrap(write_file(") && !text.contains("\n  write_file("), "{text}");
    }
}
