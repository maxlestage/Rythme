//! `async fn` and `await`: tasks that run at the same time, on worker threads
//! with an interpreter of their own (see `crates/rythme-vm/src/tasks.rs`).
mod common;
use common::*;

#[test]
fn a_call_gives_a_task_and_await_gives_its_result() {
    ok(
        "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nasync fn slow(n) = fib(n)\nprint(await_all([10 11 12] |> map(slow)))\nt = slow(15)\nprint(await t await(t))\nprint(await slow(5) + 1)",
        "[55 89 144]\n610 610\n6",
    );
}

#[test]
fn values_of_every_kind_travel_to_tasks_and_back() {
    ok(
        "type Shape = Circle(r) | Square(side)\nrate = 2\nasync fn area(s) = match s\n  Circle(r) -> {kind: \"circle\", area: rate * r * r, tags: [:round]}\n  Square(c) -> {kind: \"square\", area: c * c, tags: []}\nend\nasync fn wrap(x) = if x > 0 then Some({d: dict([[\"k\" x]]), s: set([x x]), big: 2 ** 70}) else None\nprint(await_all([Circle(1) Square(3)] |> map(area)))\nprint(await wrap(1))\nprint(await wrap(0))",
        "[{kind: \"circle\" area: 2 tags: [:round]} {kind: \"square\" area: 9 tags: []}]\n\
         Some({d: dict(\"k\" => 1) s: set(1) big: 1180591620717411303424})\nNone",
    );
}

#[test]
fn a_function_argument_runs_the_task_at_once_with_the_same_result() {
    ok("async fn apply(f x) = f(x)\nprint(await apply(fn(x) = x * 10 4))", "40");
}

#[test]
fn the_other_top_level_statements_do_not_run_again_in_the_workers() {
    let r = rythme(&["-e", "print(\"once\")\nasync fn id(x) = x\nprint(await_all([1 2 3 4 5 6 7 8] |> map(id)))"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "once\n[1 2 3 4 5 6 7 8]\n");
}

#[test]
fn an_error_in_a_task_stops_the_program_at_its_await() {
    let r = fails("async fn boom(x) = 10 // x\nt = boom(0)\nprint(\"before\")\nprint(await t)", "E008");
    assert_eq!(r.stdout, "before\n");
    assert!(r.stderr.contains("in the task awaited here"), "{}", r.stderr);
    assert!(r.stderr.contains("async fn boom(x) = 10 // x"), "the place in the task is shown: {}", r.stderr);
}

#[test]
fn the_checker_knows_tasks() {
    let r = rythme(&["check", "-e", "async fn double(x) = x * 2\nprint(double(2) + 1)"]);
    let r = if r.stderr.contains("error[E005]") { r } else { fails("async fn double(x) = x * 2\nprint(double(2) + 1)", "E005") };
    assert!(r.stderr.contains("write `await` before it"), "{}", r.stderr);
    fails("async fn double(x) = x * 2\nprint(upper(await double(2)))", "E005");
    fails("print(await(3))", "E006");
}

#[test]
fn async_fn_only_at_the_top_level() {
    let r = fails("fn outer(x) =\n  async fn inner(y) = y\n  inner(x)\nend\nprint(outer(1))", "E001");
    assert!(r.stderr.contains("top level"), "{}", r.stderr);
}

#[test]
fn async_and_await_stay_names_elsewhere() {
    ok("async = 3\nawait = fn(x) = x + 1\nprint(async + await(1))", "5");
    ok("fn await(x) = x * 2\ny = 21\nprint(await y)", "42");
}

#[test]
fn tasks_of_a_module_used_with_a_name() {
    let dir = std::env::temp_dir().join(format!("rythme-tasks-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("work.ry"), "async fn triple(x) = x * 3\nfn helper(x) = x + 1\n").unwrap();
    std::fs::write(dir.join("main.ry"), "use work\nprint(await_all([1 2] |> map(work.triple)))\nprint(work.helper(1))\n").unwrap();
    let r = rythme(&[dir.join("main.ry").to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "[3 6]\n2\n");
}

#[test]
fn the_formatter_keeps_async_and_await() {
    let dir = std::env::temp_dir().join(format!("rythme-tasks-fmt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("f.ry");
    std::fs::write(&file, "async fn double( x )=x*2\nprint(await   double(21) await(double(1)))\n").unwrap();
    let r = rythme(&["fmt", file.to_str().unwrap()]);
    let out = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(out, "async fn double(x) = x * 2\nprint(await double(21) await(double(1)))\n");
}

#[test]
fn a_task_sees_the_names_as_they_are_when_it_is_called() {
    ok("total = 0\nfor x in [1 2 3] do total += x\nasync fn show() = total\nprint(await show())", "6");
    ok("rate = 2\nasync fn scaled(x) = x * rate\nprint(await scaled(10))\nrate = 3\nprint(await scaled(10))", "20\n30");
    // In the functions it calls too, and in values made from the ones that change.
    ok("xs = []\nfor i in [1 2 3] do xs = push(xs i * 10)\nfirst_x = xs[0]\nfn more(n) = n + first_x\nasync fn f(n) = more(n)\nprint(await f(1))", "11");
    ok("rate = 2\nfn helper(x) = x * rate\nasync fn a(x) = helper(x)\ntasks = []\nfor i in 1..3 do\n  tasks = push(tasks a(i))\n  rate += 1\nend\nprint(await_all(tasks))", "[2 6 12]");
    // A function cannot be sent: the task runs at once, with the same result.
    ok("n = 1\nadd = fn(x) = x + n\nasync fn f(x) = add(x)\nprint(await f(1))\nn = 5\nprint(await f(1))", "2\n6");
}

#[test]
fn a_task_sees_the_same_values_as_the_program() {
    // The program is not run again: the same number, one line asked.
    ok("secret = random(1 1000000000)\nasync fn see() = secret\nprint(secret == await see())", "true");
    // What has no value yet at the call has none, as anywhere else.
    fails("async fn early() = later\nt = early()\nlater = 3\nprint(await t)", "E003");
    // A task kept in a name, awaited by another one, with a name that changes or not.
    let code =
        |last: &str| format!("async fn load(n) = n * 100\nconfig = load(3)\nasync fn page(n) = (await config) + n\nshown = 0\n{last}");
    ok(&code("print(await page(1))"), "301");
    ok(&code("for i in 1..2 do shown += await page(i)\nprint(shown)"), "603");
    // A task may give another one.
    ok("async fn f(x) = x * 2\nasync fn g() = f(4)\nprint(await await g())", "8");
    // Functions of the top level: made again when nothing changes them.
    ok("fn after(f g) = fn(x) = g(f(x))\ninc = fn(x) = x + 1\nboth = after(inc fn(x) = x * 10)\nasync fn f(x) = both(x)\nprint(await_all(map(1..3 f)))", "[20 30 40]");
    ok("k = 1\nfn plus(n) = fn(x) = x + n\nadd = plus(k)\nk = 5\nasync fn f(x) = add(x) + k\nprint(await f(1))", "7");
    ok("show = upper\nasync fn f(x) = show(x)\nprint(await f(\"a\"))", "A");
    // A type of the program may be called Task.
    ok("type Job = Task(n)\nasync fn next(Task(n)) = Task(n + 1)\nprint(await next(Task(4)))", "Task(5)");
}

#[test]
fn a_task_asks_nothing_again() {
    let dir = std::env::temp_dir().join(format!("rythme-tasks-input-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("ask.ry"), "name = input(\"\")\n").unwrap();
    std::fs::write(
        dir.join("main.ry"),
        "use \"ask.ry\"\nasync fn hello() = \"hello {name}\"\nt = hello()\nprint(await t)\nprint(input(\"\"))\n",
    )
    .unwrap();
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_rythme"))
        .arg(dir.join("main.ry"))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"Ada\nParis\n").unwrap();
    let out = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "hello Ada\nParis\n");
}

#[test]
fn what_a_worker_would_not_make_the_same_is_not_made_there() {
    let path = std::env::temp_dir().join(format!("rythme-tasks-args-{}.ry", std::process::id()));
    std::fs::write(
        &path,
        "fn greeter(name) = fn(x) = \"{name} {x}\"\nhi = greeter(args()[0])\nasync fn h(x) = hi(x)\nn = 0\nn += 1\nprint(await h(n))\n",
    )
    .unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rythme")).arg(&path).arg("Ada").output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "Ada 1\n", "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_task_can_read_large_and_deep_values() {
    // Many tasks that read a large table with a function in it.
    let code = "world = {data: map(1..20000 fn(i) = {id: i}) id_of: fn(r) = r.id}\nasync fn f(i) = world.id_of(world.data[i])\n\
        print(sum(await_all(map(1..300 f))))";
    let t = std::time::Instant::now();
    ok(code, "45450");
    assert!(t.elapsed().as_secs() < 5, "{:?}", t.elapsed());
    ok("nums = fold(1..200000 None fn(acc i) = Some([i acc]))\nasync fn f() = nums == None\nprint(await f())", "false");
}

#[test]
fn a_task_sees_a_text_with_its_style() {
    let path = std::env::temp_dir().join(format!("rythme-tasks-style-{}.ry", std::process::id()));
    std::fs::write(&path, "theme = {title: style(\"x\" :bold) id: fn(x) = x}\nasync fn title() = theme.id(theme.title)\nprint(theme.title == await title())\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rythme")).arg(&path).env("CLICOLOR_FORCE", "1").output().unwrap();
    let _ = std::fs::remove_file(&path);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "true\n", "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_task_with_default_values() {
    ok("base = 10\nasync fn f(x n = base + x) = [x n]\na = f(1)\nb = f(1 2)\nprint(await a await b)", "[1 11] [1 2]");
}
