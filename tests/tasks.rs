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

// ----- a limit of time, the first answer, stopping (5.1) --------------------

/// A task that sleeps, and one that never ends by itself.
const TASKS: &str = "async fn after(s x) = do\n  sleep(s)\n  x\nend\nasync fn forever() = do\n  n = 0\n  while true do n += 1\n  n\nend\nfn round(n) = round(n + 1)\nasync fn around() = round(0)\n";

/// Runs `code` after `TASKS`: this output, in less than ten seconds.
fn quick(code: &str, wanted: &str) {
    let t = std::time::Instant::now();
    ok(&format!("{TASKS}{code}"), wanted);
    assert!(t.elapsed().as_secs() < 10, "{:?} for {code}", t.elapsed());
}

#[test]
fn a_task_is_awaited_for_a_time() {
    quick("print(after(0 :a) |> await_for(60))", "Ok(:a)");
    let late = |s: &str| format!("Err(\"the task was not finished after {s} seconds\")");
    quick("print(await_for(after(60 1) 0.1))", &late("0.1"));
    // What computes stops too, in a loop as in calls.
    quick("print(await_for(forever() 0.1))\nprint(await_for(around() 0.1))", &format!("{}\n{}", late("0.1"), late("0.1")));
    quick("t = after(60 1)\nprint(await_for(t 0))\nprint(await_for(t 5))", &format!("{}\n{}", late("0"), late("0")));
    // Its result stays; its error stops the program, as with `await`.
    quick("t = after(0 2)\nprint(await_for(t 60) await t await_for(t 0))", "Ok(2) 2 Ok(2)");
    let r = fails("async fn boom() = 1 // 0\nprint(await_for(boom() 60))", "E008");
    assert!(r.stderr.contains("in the task awaited here"), "{}", r.stderr);
    fails(&format!("{TASKS}print(await_for(after(0 1) -1))"), "E023");
    fails("print(await_for(3 1))", "E006");
}

#[test]
fn a_cancelled_task_stops() {
    quick("t = forever()\ncancel(t)\ncancel(t)\nprint(await_for(t 60))", "Err(\"this task was cancelled\")");
    // One that is over keeps its result.
    quick("t = after(0 :a)\nsleep(0.2)\ncancel(t)\nprint(await t)\ncancel(t)\nprint(await t)", ":a\n:a");
    let r = fails(&format!("{TASKS}t = after(60 1)\ncancel(t)\nprint(await t)"), "E023");
    assert!(r.stderr.contains("this task was cancelled"), "{}", r.stderr);
    // A task that has not begun never does.
    let code = "ts = map(1..200 fn(i) = forever())\nfor t in ts do cancel(t)\nprint(await after(0 :a))";
    quick(code, ":a");
}

#[test]
fn the_first_task_that_is_over() {
    quick("print(await_first([after(60 1) after(0.05 2) after(60 3) forever()]))", "2");
    quick("t = after(60 1)\ncancel(t)\nprint(await_first([t after(0 2)]))", "2");
    // The first of the list, when several are over; the others are cancelled.
    quick(
        "a = after(0 1)\nb = after(0 2)\nc = after(60 3)\nsleep(0.2)\nprint(await_first([c a b]))\nprint(await b)\nprint(await_for(c 0))",
        "1\n2\nErr(\"this task was cancelled\")",
    );
    fails("print(await_first([]))", "E023");
    fails("print(await_first(3))", "E006");
    fails(&format!("{TASKS}t = after(60 1)\ncancel(t)\nprint(await_first([t]))"), "E023");
    fails("async fn boom() = 1 // 0\nprint(await_first([boom()]))", "E008");
}

#[test]
fn tasks_of_a_task_stop_with_it() {
    let dir = std::env::temp_dir().join(format!("rythme-tasks-inner-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("alive.txt").to_string_lossy().replace('\\', "/");
    let code = format!(
        "async fn child() = do\n  sleep(0.5)\n  write_file(\"{file}\" \"alive\")\nend\n\
         async fn parent() = do\n  t = child()\n  _ = await_for(child() 60)\n  await t\nend\n\
         print(is_err(await_for(parent() 0.1)))\nsleep(1)\nprint(file_exists(\"{file}\"))\n"
    );
    ok(&code, "true\nfalse");
    // A task waits for those it started and did not await.
    let code = format!(
        "async fn child() = do\n  sleep(0.2)\n  write_file(\"{file}\" \"alive\")\nend\n\
         async fn parent() = do\n  _ = child()\n  cancel(child())\n  :over\nend\n\
         print(await parent() file_exists(\"{file}\"))\n"
    );
    ok(&code, ":over true");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_limit_holds_in_a_task_too() {
    let page = "async fn page(s) = match await_for(after(s s) 0.3)\n  Ok(x) -> x\n  Err(_) -> :late\nend\n";
    quick(&format!("{page}print(await_all(map([0 60 0.1] page)))"), "[0 :late 0.1]");
    // Many levels at once: no task waits for a thread for ever.
    let code = "async fn leaf(i) = do\n  sleep(0.001)\n  i\nend\nasync fn mid(i) = sum(await_all(map(1..5 leaf)))\n\
                async fn top(i) = unwrap(await_for(mid(i) 60))\nasync fn both(i) = await_first([leaf(i) leaf(i)])\n\
                print(sum(await_all(map(1..200 top))))\nprint(sum(await_all(map(1..200 both))))";
    quick(code, "3000\n20100");
}

#[test]
fn a_task_without_a_limit_starts_its_tasks_in_place() {
    // As before 5.1: what they print comes in the order of the code.
    let code = "async fn child(i) = do\n  sleep(0.01)\n  print(\"child {i}\")\nend\n\
                async fn parent() = do\n  a = child(1)\n  print(\"parent\")\n  b = child(2)\n  await b\n  await a\nend\nawait parent()";
    for _ in 0..5 {
        ok(code, "child 1\nparent\nchild 2");
    }
}

#[test]
fn tasks_that_wait_leave_the_cores_to_the_others() {
    // 32 at once, where 4 cores took 8 turns.
    let code = "t = time()\nxs = await_all(map(1..32 fn(i) = after(0.5 i)))\nprint(sum(xs) time() - t < 1.9)";
    quick(code, "528 true");
}

#[cfg(unix)]
#[test]
fn a_program_stops_with_the_task_that_waits_for_it() {
    let dir = std::env::temp_dir().join(format!("rythme-tasks-run-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("alive.txt").display().to_string();
    let code = format!(
        "async fn long() = run([\"sh\" \"-c\" \"sleep 1; echo alive > {file}\"])\nprint(is_err(await_for(long() 0.3)))\nsleep(1.5)\nprint(file_exists(\"{file}\"))"
    );
    ok(&code, "true\nfalse");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_checker_knows_the_new_functions() {
    let check = |line: &str, code: &str| {
        let r = fails(&format!("async fn f() = 1\n{line}"), code);
        assert!(r.stdout.is_empty(), "before the program runs: {}", r.stdout);
    };
    check("print(1)\nprint(await_for(f() 1) + 1)", "E005");
    check("print(1)\nprint(await_for(f() \"a\"))", "E005");
    check("print(1)\nprint(upper(await_first([f()])))", "E005");
    // Names like any other.
    ok("cancel = 3\nfn await_for(x) = x + 1\nprint(await_for(cancel))", "4");
}

// ----- channels (5.2) -------------------------------------------------------

const NUMBERS: &str =
    "async fn numbers(out n)\n  for i in 1..n do send(out i)\n  close(out)\nend\nasync fn wait_on(c) = receive(c)\nc = channel()\n";

fn channels(code: &str, wanted: &str) {
    let t = std::time::Instant::now();
    ok(&format!("{NUMBERS}{code}"), wanted);
    assert!(t.elapsed().as_secs() < 10, "{:?} for {code}", t.elapsed());
}

/// The error of `code` after `NUMBERS`: what stdout has, and parts of the message.
fn stuck(code: &str, stdout: &str, parts: &[&str]) {
    let r = fails(&format!("{NUMBERS}{code}"), "E023");
    assert_eq!(r.stdout, stdout, "{code}");
    parts.iter().for_each(|p| assert!(r.stderr.contains(p), "no `{p}` in {}", r.stderr));
}

#[test]
fn values_go_through_a_channel() {
    channels("numbers(c 3)\nfor x in c do print(x)\nprint(receive(c))", "1\n2\n3\nNone");
    channels(
        "send(c {a: [1 \"b\"]})\nsend(c Some(:x))\nclose(c)\nclose(c)\nprint(receive(c) receive(c) receive(c))",
        "Some({a: [1 \"b\"]}) Some(Some(:x)) None",
    );
    // A limit: the one that sends waits for the one that receives.
    channels("d = channel(1)\nnumbers(d 200)\ntotal = 0\nfor x in d do total += x\nprint(total)", "20100");
    // The names of a loop, `break`, `continue`; what is left stays there.
    channels("for i in 1..4 do send(c [i i * i])\nfor [i s] in c do\n  if i == 1 then continue\n  print(i s)\n  if i == 3 then break\nend\nprint(receive(c))", "2 4\n3 9\nSome([4 16])");
    // Each value goes to one task.
    channels(
        "async fn work(jobs out) = for j in jobs do send(out j * 10)\nresults = channel()\nws = 1..4 |> map(fn(_) = work(c results))\nfor i in 1..20 do send(c i)\nclose(c)\nawait_all(ws)\nclose(results)\nxs = []\nfor r in results do xs = push(xs r)\nprint(sum(xs) len(unique(xs)))",
        "2100 20",
    );
    // A channel goes in a channel, in a task and back: it is the same one.
    channels("async fn same(x) = [x x]\nsend(c c)\nmatch receive(c)\n  Some(d) -> print(d == c)\n  None -> print(0)\nend\nprint(await same(c) == [c c] c == channel())", "true\ntrue false");
    // An error stops the program before the first line when it can be seen.
    fails("c = channel()\nfor a b in c do print(a)", "E004");
    fails("print(len(channel()))", "E005");
    fails("send(3 1)", "E006");
    fails("channel(0)", "E006");
}

#[test]
fn a_wait_without_an_end_is_an_error() {
    stuck("print(1)\nreceive(c)", "1\n", &["the channel is empty", "nothing can send in it any more", "close(channel)"]);
    stuck("d = channel(2)\nsend(d 1)\nsend(d 2)\nsend(d 3)", "", &["the channel is full", "nothing can receive from it any more"]);
    // The task that sends has ended without `close`.
    stuck("async fn two(out) = for i in 1..2 do send(out i)\ntwo(c)\nfor x in c do print(x)", "1\n2\n", &["nothing can send"]);
    // It stopped with an error: that one is the reason.
    stuck(
        "async fn bad(out) = send(out 10 // len([]))\nbad(c)\nfor x in c do print(x)",
        "",
        &["a task stopped with an error", "division by zero"],
    );
    // Two tasks wait for each other, and the program for both.
    stuck(
        "async fn go(a b) = do\n  x = receive(a)\n  send(b x)\nend\nd = channel()\nprint(await_all([go(c d) go(d c)]))",
        "",
        &["in the task awaited here", "the channel is empty"],
    );
    // More tasks than threads.
    stuck("print(1..100 |> map(fn(_) = wait_on(c)) |> await_all)", "", &["the channel is empty"]);
    stuck("send(c abs)\nsend(c fn(x) = x)", "", &["a function cannot go in a channel"]);
    stuck("close(c)\nsend(c 1)", "", &["this channel is closed"]);
}

/// A task that sleeps, computes or has a limit of time may still send:
/// nothing is said too soon.
#[test]
fn a_wait_that_ends_is_not_an_error() {
    channels("async fn late(out) = do\n  sleep(0.2)\n  send(out \"late\")\nend\nlate(c)\nprint(receive(c))", "Some(\"late\")");
    channels(
        "t = wait_on(c)\nprint(await_for(t 0.1))\nsend(c 1)\nprint(receive(c))",
        "Err(\"the task was not finished after 0.1 seconds\")\nSome(1)",
    );
    channels("t = wait_on(c)\ncancel(t)\nsend(c 2)\nprint(receive(c))", "Some(2)");
    channels("async fn relay(from out) = do\n  for x in from do send(out x + 1)\n  close(out)\nend\na = channel(1)\nb = channel(1)\nnumbers(a 100)\nrelay(a b)\nrelay(b c)\ntotal = 0\nfor x in c do total += x\nprint(total)", "5250");
    // A task has its own tasks: a channel makes them run apart.
    channels("async fn all(n) = do\n  mine = channel(1)\n  numbers(mine n)\n  total = 0\n  for x in mine do total += x\n  total\nend\nprint(await_all([all(10) all(20) all(30)]))", "[55 210 465]");
}

#[test]
fn tasks_and_channels_have_types() {
    let code = "async fn numbers(out: Channel(Int) n: Int) -> Int\n  for i in 1..n do send(out i)\n  close(out)\n  n\nend\nfn total(from: Channel(Int)) -> Int\n  sum = 0\n  for x in from do sum += x\n  sum\nend\nfn wait_for(t: Task(Int)) -> Int = await t\nfn both(t: Task c: Channel) = [t c]\na = channel()\nt = numbers(a 5)\n";
    ok(&format!("{code}print(total(a) wait_for(t))"), "15 5");
    for wrong in ["total([1])", "total(t)", "wait_for(3)", "wait_for(a)", "both(a t)"] {
        let r = fails(&format!("{code}print({wrong})"), "E027");
        assert_eq!(r.stdout, "", "{wrong}");
    }
    // The call of a function with a written result gives a task too.
    assert_eq!(fails(&format!("{code}print(1)\nprint(t + 1)"), "E005").stdout, "");
    // A type of the program with this name is the one of the program.
    ok("type Task = Task(title: Text)\nfn title(t: Task) -> Text = t.title\nprint(title(Task(\"a\")))", "a");
}

/// A program that starts many tasks forgets those that nothing names.
#[test]
fn finished_tasks_give_their_memory_back() {
    // (No limit of time: these 4,000 tasks take seconds on a busy machine.)
    ok(&format!("{TASKS}total = 0\nfor i in 1..3000 do\n  t = after(0 1..100)\n  total += len(await t)\nend\nprint(total)\nt = after(0 5)\nfor i in 1..1000 do await after(0 i)\nprint(await t)"), "300000\n5");
}
