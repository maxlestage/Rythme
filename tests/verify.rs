//! `rythme verify` (`docs/VERIFICATION.md`): what it says of a program, and
//! above all that `PROVED` is never false.

mod common;

use std::collections::HashMap;
use std::path::PathBuf;

use common::{rythme, rythme_lang, Run};
use rythme::lsp::json::Json;

fn file(name: &str, code: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rythme-verify-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), code).unwrap();
    dir.join(name)
}

fn verify(name: &str, code: &str) -> Run {
    rythme(&["verify", &file(name, code).display().to_string()])
}

/// The report of a program, as `line kind status`, and its conclusion.
fn lines(name: &str, code: &str) -> (Vec<String>, String) {
    let path = file(name, code).display().to_string();
    let r = rythme(&["verify", "--format", "json", &path]);
    let json = Json::parse(&r.stdout).unwrap_or_else(|_| panic!("{}{}", r.stdout, r.stderr));
    let line = |p: &Json| {
        format!("{} {} {}", p.get("at").get("line").as_i64().unwrap(), p.get("kind").as_str().unwrap(), p.get("status").as_str().unwrap())
    };
    let Json::Arr(promises) = json.get("promises") else { panic!("{}", r.stdout) };
    (promises.iter().map(line).collect(), json.get("overall").as_str().unwrap().to_string())
}

#[track_caller]
fn says(name: &str, code: &str, expected: &[&str]) {
    let (found, _) = lines(name, code);
    assert_eq!(found, expected, "{code}");
}

const HALF: &str = "fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
";

#[test]
fn a_report() {
    let r = verify("half.ry", &format!("{HALF}x = int(input())\nprint(half(4))\nprint(half(x))\n"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    for part in [
        "Contracts           PARTIAL      2 PROVED, 1 CHECKED",
        "Index in range      NONE",
        "Termination         NOT PROVED",
        "half.ry:3  ensures result * 2 == n",
        "relying on: n: Int; requires n % 2 == 0",
        "Relies on, not proved:",
        "Overall: NOT FULLY VERIFIED",
    ] {
        assert!(r.stdout.contains(part), "{part}\n{}", r.stdout);
    }
    let r = rythme_lang("fr", &["prouver", &file("half.ry", HALF).display().to_string()]);
    assert!(r.stdout.contains("par les règles des entiers") && r.stdout.contains("PROVED"), "{}", r.stdout);
}

#[test]
fn conclusions() {
    let all = |name, code: &str| lines(name, code).1;
    assert_eq!(all("full.ry", &format!("{HALF}print(half(4))\n")), "FULLY VERIFIED");
    assert_eq!(all("nothing.ry", "print(1)\n"), "NOT FULLY VERIFIED");
    let r = verify("broken.ry", &format!("{HALF}print(half(3))\n"));
    assert_eq!(r.code, 1);
    assert!(r.stdout.contains("BROKEN   false with n = 3") && r.stdout.contains("Overall: BROKEN"), "{}", r.stdout);
    // Found by running the function.
    let r = verify("wrong.ry", "fn wrong(a: Int b: Int) -> Int\n  ensures result >= 0\n  a - b\nend\n");
    assert!(r.code == 1 && r.stdout.contains("false with wrong(0 1)"), "{}", r.stdout);
    // A file with an error has no report.
    let r = verify("error.ry", "print(nothing)\n");
    assert!(r.code == 1 && r.stderr.contains("E003") && r.stdout.is_empty(), "{}", r.stdout);
}

#[test]
fn what_is_proved() {
    let list = "fn sum_of_squares(xs: List(Int)) -> Int
  ensures result >= 0
  sum = 0
  for x in xs do
    invariant sum >= 0
    sum += x * x
  end
  sum
end
";
    says("list.ry", list, &["2 ensures PROVED", "5 invariant PROVED"]);
    let total = "fn total(n: Int) -> Int
  requires n >= 0
  ensures result * 2 == n * (n + 1)
  sum = 0
  i = 0
  while i < n do
    invariant sum * 2 == i * (i + 1)
    invariant i <= n
    i += 1
    sum += i
  end
  sum
end
print(total(10))
";
    says("total.ry", total, &["3 ensures PROVED", "7 invariant PROVED", "8 invariant PROVED", "14 requires PROVED"]);
    let age = "type Age = Age(value: Int) where value >= 0
fn older(a: Age by: Int) -> Age
  requires by >= 0
  match a
    Age(v) -> Age(v + by)
  end
end
print(older(Age(3) 2))
";
    says("age.ry", age, &["5 where PROVED", "8 requires PROVED", "8 where PROVED"]);
    let middle = "fn middle(xs: List(Int)) -> Int
  requires len(xs) > 0
  xs[len(xs) // 2]
end
print(middle([1 2]) [1 2 3][-3] 10 // 2)
";
    says("middle.ry", middle, &["3 index PROVED", "3 division PROVED", "5 requires PROVED", "5 index PROVED", "5 division PROVED"]);
    let cases = "fn safe(a: Int b: Int) -> Int
  match b
    0 -> 0
    _ -> a // b
  end
end
fn other(a: Int b: Int) = if b > 0 and a > 0 then a % b else abs(a) // max(1 b)
";
    says("cases.ry", cases, &["4 division PROVED", "7 division PROVED", "7 division PROVED"]);
}

#[test]
fn what_is_only_checked() {
    let no = |name, code: &str, line: &str| {
        let (found, end) = lines(name, code);
        assert!(found.iter().any(|l| l == line), "{line}: {found:?}\n{code}");
        assert_eq!(end, "NOT FULLY VERIFIED", "{code}");
    };
    // Its type is not written; it is called through a value; nothing calls it.
    no("n1.ry", "fn f(n)\n  requires n > 0\n  10 // n\nend\nprint(f(1))\n", "3 division CHECKED");
    no("n2.ry", &format!("{HALF}print([2 5] |> map(half))\n"), "6 requires CHECKED");
    no("n3.ry", HALF, "2 requires CHECKED");
    // `n.half` may be the field of a record.
    no("n4.ry", &format!("{HALF}fn f(n) = n.half\n"), "6 requires CHECKED");
    // A name of the file that changes, read in a function.
    no("n5.ry", "k = 1\nfn f(n: Int) = n // k\nk = 0\nprint(f(3))\n", "2 division CHECKED");
    // A dictionary asks for its keys.
    no("n6.ry", "fn f(d)\n  requires len(d) > 3\n  d[3]\nend\nprint(f([1 2 3 4]))\n", "3 index CHECKED");
    // A `while` that changes what it relies on.
    no("n7.ry", "fn f(n: Int)\n  k = 1\n  while k < n do\n    k -= 1\n  end\n  n // k\nend\n", "6 division CHECKED");
    // A local function with the name of another one.
    no(
        "n8.ry",
        "fn g(n: Int) -> Int\n  ensures result == 1\n  1\nend\nfn f(n: Int)\n  fn a(n) = g(n)\n  fn g(n) = 0\n  10 // a(n)\nend\n",
        "8 division CHECKED",
    );
}

#[test]
fn the_elements_of_lists() {
    let grow = "fn grow(xs: List(Int)) -> List(Int)
  ensures all(result fn(x) = x > 0)
  ensures len(result) <= 2 * len(xs)
  out = []
  for x in xs do
    invariant all(out fn(x) = x > 0)
    if x > 0 then out = push(out x)
  end
  out + map(out fn(x) = x * x) |> take(2 * len(xs))
end
print(grow([1 2]))
";
    says("grow.ry", grow, &["2 ensures PROVED", "3 ensures PROVED", "6 invariant PROVED"]);
    let mean = "fn mean(xs: List(Int)) -> Int
  requires len(xs) > 0
  requires all(xs fn(x) = x >= 0)
  ensures result >= 0
  sum(xs) // len(xs)
end
print(mean([1 2]) mean(filter([1 2 -3 4] fn(x) = x > 0) + [1]))
print(mean([1 -2]))
";
    let (found, end) = lines("mean.ry", mean);
    let expected =
        ["4 ensures PROVED", "5 division PROVED", "7 requires PROVED", "7 requires PROVED", "7 requires PROVED", "7 requires PROVED"];
    assert!(expected.iter().all(|e| found.iter().any(|l| l == e)), "{found:?}");
    assert!(found.contains(&"8 requires BROKEN".to_string()) && end == "BROKEN", "{found:?} {end}");
    // A function given to `map` only gets the elements of the list.
    let share = "fn share(xs: List(Int)) -> List(Int)
  requires all(xs fn(x) = x != 0)
  map(xs fn(x) = 100 // x)
end
print(share([1 2]) (1..5 |> map(fn(x) = 10 // x)))
xs = [3 1 2]
xs[1] = 5
xs[-1] += 1
print(xs[2])
";
    says(
        "share.ry",
        share,
        &["3 division PROVED", "5 requires PROVED", "5 division PROVED", "7 index PROVED", "8 index PROVED", "9 index PROVED"],
    );
}

#[test]
fn what_is_only_checked_in_lists() {
    let no = |name, code: &str, line: &str| {
        let (found, _) = lines(name, code);
        assert!(found.iter().any(|l| l == line), "{line}: {found:?}\n{code}");
    };
    // An element was changed since the promise.
    no(
        "l1.ry",
        "fn f(xs: List(Int))\n  requires all(xs fn(x) = x > 0)\n  xs[0] = 0\n  map(xs fn(x) = 10 // x)\nend\n",
        "4 division CHECKED",
    );
    // A list may be empty: nothing says what it holds.
    no("l2.ry", "fn f(xs: List(Int)) = xs[0]\n", "1 index CHECKED");
    no("l3.ry", "fn f(xs: List(Int)) -> Int\n  ensures result > 0\n  sum(filter(xs fn(x) = x > 0))\nend\n", "2 ensures BROKEN");
    // The promise of one list says nothing of another one.
    no(
        "l4.ry",
        "fn f(xs: List(Int) ys: List(Int))\n  requires all(xs fn(x) = x > 0)\n  map(ys fn(y) = 10 // y)\nend\n",
        "3 division CHECKED",
    );
    // Another function, on the same list.
    no("l5.ry", "fn f(xs: List(Int))\n  requires all(xs fn(x) = x > 0)\n  ensures all(xs fn(x) = x > 1)\n  xs\nend\n", "3 ensures BROKEN");
}

#[test]
fn records_and_dictionaries() {
    let f = "fn f(p: {x: Int y: Int} d: Dict(Int Int) a: Int b: Int)\n";
    // Each promise or place, proved: what `f` does, and its lines.
    for (i, (code, places)) in [
        ("  requires a > 0\n  ensures result.x > p.x\n  ensures result.y == p.y\n  {..p x: p.x + a}\n", 2),
        ("  ensures result == {x: 1 y: a}\n  q = {x: a y: a}\n  q.x = 1\n  q\n", 1),
        ("  ensures result == p.y\n  match p\n    {x: 0 y} -> y\n    {y: w} -> w\n  end\n", 1),
        ("  requires p.x > 0\n  10 // p[\"x\"]\n", 2),
        ("  n = {x: 0 done: false}\n  for i in 1..3 do\n    invariant n.x >= 0\n    n.x += i\n  end\n  10 // (n.x + 1)\n", 2),
        ("  requires contains(d a)\n  d[a]\n", 1),
        ("  ensures contains(result a)\n  ensures len(result) >= len(d)\n  if contains(d a) then d[a] += 1 else d[a] = 1\n  d\n", 4),
        ("  ensures not contains(result a)\n  remove(d a)\n", 1),
        ("  for k in sort(keys(d)) do print(d[k])\n", 1),
        ("  for k v in d do print(v + d[k])\n", 1),
        ("  t = dict([[\"a\" 1] [\"b\" a]])\n  t[\"c\"] = 2\n  10 // t[\"a\"] + t[\"b\"] // t[\"c\"]\n", 6),
        ("  t = {in: {n: 1}}\n  t.in.n += 1\n  10 // t.in.n\n", 1),
        ("  t = dict()\n  t[a] = [1]\n  t[a][0] = 2\n  t[a][0]\n", 5),
        ("  ensures result == a + b\n  s = {v: a}\n  s.v += b\n  s.v\n", 1),
        ("  e = update(d a 1 fn(n) = 2)\n  e[a]\n", 1),
    ]
    .iter()
    .enumerate()
    {
        let (found, _) = lines(&format!("part{i}.ry"), &format!("{f}{code}end\n"));
        let proved = found.iter().filter(|l| l.ends_with("PROVED")).count();
        let left: Vec<&String> = found.iter().filter(|l| !l.ends_with("PROVED") && !l.contains("requires")).collect();
        assert!(left.is_empty() && proved >= *places, "{found:?}\n{code}");
    }
    // What is false for some values, or not known: the line, after `fn`.
    let mut wrong = Vec::new();
    for (i, (code, line)) in [
        // `..p` may have an `x`, and takes the place of the first one.
        ("  ensures result.x == 1\n  {x: 1 ..p}\n", "2 ensures BROKEN"),
        ("  ensures result[a] == 1\n  d[a] = 1\n  d[b] = 2\n  d\n", "2 ensures BROKEN"),
        ("  requires contains(d a)\n  ensures result == d[a]\n  e = d\n  e[b] = 7\n  e[a]\n", "3 ensures BROKEN"),
        ("  requires contains(d a)\n  remove(d a)[a]\n", "3 index BROKEN"),
        ("  requires contains(d a)\n  remove(d b)[a]\n", "3 index CHECKED"),
        ("  requires contains(d a)\n  d[b]\n", "3 index CHECKED"),
        ("  requires contains(d a)\n  ensures result == d[a]\n  map_values(d fn(n) = n + 1)[a]\n", "3 ensures BROKEN"),
        ("  q = {x: 1}\n  for i in 1..2 do q = remove(q \"x\")\n  q[\"x\"]\n", "4 index CHECKED"),
        ("  q = {x: 1}\n  for i in 1..a do q.x = \"a\"\n  10 // q.x\n", "4 division CHECKED"),
        ("  for k in keys(d) do\n    d = remove(d k)\n    print(d[k])\n  end\n", "4 index CHECKED"),
        ("  ensures len(result) > len(d)\n  d[a] = 1\n  d\n", "2 ensures BROKEN"),
        ("  d = dict()\n  d[a]\n", "3 index BROKEN"),
    ]
    .iter()
    .enumerate()
    {
        let (found, _) = lines(&format!("no_part{i}.ry"), &format!("{f}{code}end\n"));
        if !found.iter().any(|l| l == line) {
            wrong.push(format!("{line}: {found:?}\n{code}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Nothing is written of the fields of `p`: only that they stay the same.
    let code = "fn f(p) -> {x: Int}\n  ensures result.x == 1\n  {x: 1 ..p}\nend\nfn g(p q)\n  requires p.ok\n  ensures result.ok\n  {..p ..q}\nend\nfn h(p)\n  requires p.ok\n  ensures result.ok\n  {..p x: 1}\nend\n";
    let (found, _) = lines("rest.ry", code);
    let ensures: Vec<&String> = found.iter().filter(|l| l.contains("ensures")).collect();
    assert_eq!(ensures, ["2 ensures CHECKED", "7 ensures CHECKED", "12 ensures PROVED"]);
    // `p.size` calls the function when `p` has no such field.
    let (found, _) =
        lines("calls.ry", "fn size(r) = len(r)\nfn f(p)\n  ensures result\n  q = {..p x: 2}\n  p.size == q.size\nend\nprint(f({y: 1}))\n");
    assert!(found.contains(&"3 ensures CHECKED".to_string()), "{found:?}");
}

/// What is known of a text (its length) and of an Option (is there a value?).
#[test]
fn texts_and_options() {
    let left = |name: String, code: &str| -> Vec<String> {
        // (Nothing calls these functions: their `requires` are left out, and the condition of a type.)
        lines(&name, code)
            .0
            .into_iter()
            .filter(|l| !l.ends_with(" PROVED") && !l.contains(" requires ") && !l.contains(" where "))
            .collect()
    };
    for (i, code) in [
        "fn f(t: Text) -> Int\n  match t\n    \"\" -> 0\n    _ -> 10 // len(t)\n  end\nend\n",
        "fn f(t: Text) -> Int\n  if t == \"\" then return 0\n  10 // len(t)\nend\n",
        "fn f(t: Text) -> Text\n  requires t != \"\"\n  t[0]\nend\n",
        "fn f(a: Text b: Text) -> Text\n  ensures len(result) == len(a) + len(b) + 1\n  a + \" \" + b\nend\n",
        "fn f(a: Text n: Int) -> Text\n  ensures len(result) > len(a) + 3\n  \"{a} = {n}\"\nend\n",
        "fn f(t: Text) -> Text\n  ensures len(result) <= 5\n  take(t 5)\nend\n",
        "fn f(t: Text) -> Text\n  ensures len(result) <= 5\n  if len(t) > 5 then take(t 4) + \"…\" else t\nend\n",
        "fn f(t: Text) -> Text\n  ensures len(result) == len(t)\n  out = \"\"\n  i = 0\n  while i < len(t) do\n    invariant len(out) == i\n    invariant i <= len(t)\n    out = t[i] + out\n    i += 1\n  end\n  out\nend\n",
        "fn f(xs: List(Int)) -> Int\n  match first(xs)\n    Some(_) -> xs[0]\n    None -> 0\n  end\nend\n",
        "fn f(xs: List(Int)) -> Option(Int)\n  ensures result != None\n  requires len(xs) > 0\n  first(xs)\nend\n",
        "fn f(xs: List(Int)) -> Int\n  requires len(xs) > 0\n  unwrap(first(xs))\nend\n",
        "fn f(xs: List(Int)) -> Int\n  ensures result >= 0\n  requires all(xs fn(x) = x >= 0)\n  unwrap_or(first(xs) 0)\nend\n",
        "fn f(d: Dict(Text Int) k: Text) -> Int\n  if contains(d k) then unwrap(get(d k)) else 0\nend\n",
        "fn f(o: Option(Int)) -> Int\n  if is_some(o) then unwrap(o) else 0\nend\n",
        "fn f(xs: List(Int)) -> Int\n  requires all(xs fn(x) = x > 2)\n  ensures result > 2 and len(xs) > 0\n  min_by(xs fn(x) = 0 - x)\nend\n",
        "fn f(o: Option(Int)) -> Int\n  if o == None then return 0\n  o.unwrap\nend\n",
        "fn f(o: Option(Int)) -> Int\n  match o\n    None -> 0\n    _ -> o.unwrap()\n  end\nend\n",
        "fn f(t: Text) -> Result(Int Text)\n  ensures is_err(result) or unwrap(result) >= 0\n  n = parse_int(t)?\n  if n < 0 then Err(\"negative\") else Ok(n)\nend\n",
        "fn f(xs: List(Int)) -> Option(Int)\n  ensures result == None or unwrap(result) > 0\n  find(xs fn(x) = x > 0)\nend\n",
        "fn f(xs: List(Int)) -> Option(Int)\n  best = None\n  for x in xs do\n    invariant best == None or unwrap(best) >= 0\n    if x >= 0 then best = Some(x)\n  end\n  best\nend\n",
        "fn f(xs: List(Int) v: Int) -> Int\n  match index_of(xs v)\n    Some(i) -> xs[i]\n    None -> 0\n  end\nend\n",
        "fn f(t: Text) -> Text\n  match index_of(t \",\")\n    Some(i) -> t[i]\n    None -> t\n  end\nend\n",
        "fn f(t: Text) -> Int\n  if starts_with(t \"ab\") then 1 // len(t) else 0\nend\n",
        "fn f(t: Text) -> Int\n  match t\n    \"ab\" + rest -> 1 // (len(rest) + 1)\n    _ -> 0\n  end\nend\n",
        "fn f(o: Option(Int)) -> Option(Int)\n  ensures is_some(result) == is_some(o)\n  map(o fn(x) = x + 1)\nend\n",
        "fn f(xs: List(Int)) -> Int\n  match xs\n    [] -> 0\n    _ -> 10 // len(xs)\n  end\nend\n",
        "fn f(xs: List(Int)) -> Int\n  match xs\n    [x ..] -> x\n    _ -> 10 // (len(xs) + 1)\n  end\nend\n",
        "fn f(t: Text) -> List(Text)\n  ensures len(result) >= 1\n  split(t \",\")\nend\n",
        "fn f(a: Int b: Int) -> Option(Int)\n  ensures b == 0 or is_some(result)\n  if b == 0 then None else Some(a // b)\nend\n",
        "fn f(o: Option(Int)) -> Int\n  requires is_some(o)\n  expect(o \"no\")\nend\n",
        "fn f(o: Option(Int)) -> Result(Int Text)\n  ensures is_ok(result) == is_some(o)\n  ok_or(o \"none\")\nend\n",
        "fn f(p: {name: Text age: Option(Int)}) -> Int\n  match p.age\n    Some(n) if n > 0 -> 10 // n\n    _ -> len(p.name)\n  end\nend\n",
        "fn f(xs: List(Int) i: Int) -> Int\n  match get(xs i)\n    Some(_) -> xs[i]\n    None -> 0\n  end\nend\n",
        "fn f(xs: List(Int) i: Int) -> Int\n  requires 0 <= i and i < len(xs)\n  unwrap(get(xs i))\nend\n",
        "fn f(w: Text n: Int) -> Text\n  requires n >= len(w)\n  ensures len(result) == n\n  w + repeat(\" \" n - len(w))\nend\n",
        "fn f(w: Text n: Int) -> Text\n  requires n >= 0\n  ensures len(result) >= n\n  pad_left(w n)\nend\n",
        "type Age = Age(v: Int) where v > 0\nfn f(a: Option(Age)) -> Int\n  match a\n    Some(Age(v)) -> 10 // v\n    None -> 0\n  end\nend\n",
        "fn g(n: Int) -> Option(Int)\n  ensures n <= 0 or is_some(result)\n  if n > 0 then Some(n) else None\nend\nprint(unwrap(g(3)))\n",
    ]
    .iter()
    .enumerate()
    {
        let found = left(format!("known{i}.ry"), code);
        assert!(found.is_empty(), "{found:?}\n{code}");
    }
    for (i, code) in [
        "type No = No(v: Int) where v != v\nfn f(a: Option(No)) -> Int\n  1 // 0\nend\n",
        "fn f(t) = match t\n  [] -> 0\n  _ -> 10 // len(t)\nend\n",
        "fn f(o: Option(Int)) -> Int = unwrap(o)\n",
        "fn f(o: Result(Int Text)) -> Int\n  if is_err(o) then unwrap(o) else 0\nend\n",
        "fn f(t: Text u: Text) -> Text\n  ensures len(result) == len(t)\n  upper(t)\nend\n",
        "fn f(o)\n  if not is_none(o) then unwrap(o) else 0\nend\n",
        "fn f(xs: List(Int)) -> Int\n  requires all(xs fn(x) = x > 0)\n  ensures result > 0\n  unwrap_or(first(xs) 0)\nend\n",
        "fn f(o: Option(Int)) = map([o] unwrap)\n",
        "print(unwrap(None))\n",
        "fn f(t: Text) -> Text\n  ensures len(result) == len(t)\n  trim_end(t)\nend\n",
        "fn f(n: Int) -> Text\n  ensures len(result) == 1\n  \"{n}\"\nend\n",
        "fn f(t: Text by: Text) -> Text = split(t by)[0]\n",
        "fn f(n: Int) -> Text = text(n)[1]\n",
        "fn f(xs: List(Int)) -> Int\n  ensures result == 1\n  match min_by(xs abs)\n    Some(x) -> 1\n    _ -> 2\n  end\nend\n",
        "fn f(d: Dict(Int Int) k: Int j: Int) -> Bool\n  requires not contains(d j)\n  ensures not result\n  contains(put(d k 1) j)\nend\n",
        "fn f(o: Option(Int)) -> Int\n  ensures result == 0\n  match o\n    Some(0) -> 0\n    _ -> if is_some(o) then 5 else 0\n  end\nend\n",
        "fn f(xs: List(Int)) -> Int\n  ensures result == 0\n  match xs\n    [0 ..rest] -> 0\n    _ -> if len(xs) > 0 then 5 else 0\n  end\nend\n",
        "fn f(a: Int o: Option(Int)) -> Bool\n  requires a <= 0\n  ensures not result\n  a > 0 or is_some(o)\nend\n",
        "fn f(t: Text n: Int) -> Text\n  ensures len(result) <= n\n  pad_left(t n)\nend\n",
        "fn f(o: Option(Int)) -> Option(Int)\n  ensures is_some(result) == is_some(o)\n  and_then(o fn(x) = if x > 0 then Some(x) else None)\nend\n",
        "fn f(o: Option(Int)) -> Option(Int)\n  ensures is_some(result) == is_some(o)\n  and_then(o fn(x) = None)\nend\n",
        "fn f(t: Text by: Text) -> Int = if contains(t by) then 10 // (len(t) - len(by)) else 0\n",
        "fn f(a: Text b: Text) -> Bool\n  ensures result == (a == b)\n  len(a) == len(b)\nend\n",
        "fn f(xs: List(Int) v: Int) -> Option(Int)\n  ensures is_none(result) or unwrap(result) < len(xs) - 1\n  index_of(xs v)\nend\n",
    ]
    .iter()
    .enumerate()
    {
        assert!(!left(format!("not_known{i}.ry"), code).is_empty(), "{code}");
    }
    let r = verify("unwrap.ry", "fn f(o: Option(Int)) = unwrap(o)\nprint(f(Some(1)))\n");
    assert!(r.stdout.contains("Value to unwrap     CHECKED") && r.stdout.contains(":1  there is a value"), "{}", r.stdout);
    let r = verify("texts.ry", "fn f(t: Text) -> Text\n  ensures len(result) > len(t)\n  trim(t + \" \")\nend\n");
    assert!(r.code == 1 && r.stdout.contains("false with f(\"\")"), "{}", r.stdout);
}

/// Which case a value is, and its fields.
#[test]
fn types_with_cases() {
    let types = "type Shape = Dot | Circle(r: Int) | Rect(w: Int h: Int) | Group(inner: Shape n: Int)
type Age = Age(years: Int) where years > 0
type Who = Known(age: Age) | Unknown
type Box(a) = Full(it: a) | Empty
";
    let result = |code: &str| {
        let (found, _) = lines("cases.ry", &format!("{types}{code}"));
        found.into_iter().filter(|l| !l.contains(" where ")).map(|l| l.split_once(' ').unwrap().1.to_string()).collect::<Vec<_>>()
    };
    for (body, proved) in [
        // After all the cases, nothing is left.
        ("match s\n    Dot -> 1\n    Circle(_) -> 2\n    Rect(_ _) -> 3\n    Group(_ _) -> 4\n    _ -> 0\n  end", true),
        ("match s\n    Dot -> 1\n    Circle(_) -> 2\n    Group(_ _) -> 4\n    _ -> 0\n  end", false),
        // The same case, and the same fields, the second time.
        ("match s\n    Circle(r) -> match s\n      Circle(q) -> 1 + r - q\n      _ -> 0\n    end\n    _ -> 1\n  end", true),
        ("match s\n    Circle(r) -> match s\n      Circle(q) -> r - q\n      _ -> 1\n    end\n    _ -> 1\n  end", false),
        ("match s\n    Rect(w _) if w > 0 -> w\n    Rect(w _) -> 1 - w\n    _ -> 1\n  end", true),
        ("match s\n    Rect(w _) if w > 0 -> w\n    Rect(w _) -> 0 - w\n    _ -> 1\n  end", false),
        ("match s\n    Group(Dot n) if n > 0 -> n\n    Group(Dot n) -> 1 - n\n    _ -> 1\n  end", true),
        ("match s\n    Circle(1..3 | 5) -> 1\n    Circle(4) -> 2\n    Circle(r) if r > 0 -> r - 5\n    _ -> 1\n  end", true),
        ("match s\n    Circle(1..3) -> 1\n    Circle(4) -> 2\n    Circle(r) if r > 0 -> r - 5\n    _ -> 1\n  end", false),
        ("match s\n    Circle(1..3) -> 1\n    Circle(0) -> 0\n    _ -> 1\n  end", false),
        ("match s\n    Circle(1..3) -> 1\n    Circle(4) -> 0\n    _ -> 1\n  end", false),
        ("if s == Circle(4) then match s\n    Circle(r) -> r - 3\n    _ -> 0\n  end else 1", true),
        ("if s == Dot then match s\n    Dot -> 1\n    _ -> 0\n  end else 1", true),
        ("if s != Dot then match s\n    Dot -> 0\n    _ -> 1\n  end else 1", true),
        ("if s != Dot then match s\n    Dot -> 1\n    _ -> 0\n  end else 1", false),
        ("if s.w > 0 then s.w else match s\n    Rect(_ _) -> 1\n    _ -> 0\n  end", true),
    ] {
        let code = format!("fn f(s: Shape) -> Int\n  ensures result > 0\n  {body}\nend\n");
        assert_eq!(result(&code), [if proved { "ensures PROVED" } else { "ensures CHECKED" }], "{code}");
    }
    // `s.w` is the field of one case, or a call of the function `w` for the others.
    let field = "fn f(s: Shape) -> Int\n  ensures result > 0\n  x = s.w\n  match s\n    Rect(_ _) -> 1\n    _ -> 0\n  end\nend\n";
    assert_eq!(result(field), ["ensures PROVED"]);
    assert_eq!(result(&format!("fn w(s) = 5\n{field}")), ["ensures CHECKED"]);
    // The condition of a type is true of its values, in this case only.
    let known = "fn f(w: Who) -> Int = match w\n  Known(Age(y)) -> 10 // y\n  Unknown -> 1\nend\n";
    assert_eq!(result(known), ["division PROVED"]);
    let boxed =
        "fn f(b: Box(Int)) -> Int\n  ensures result != 0\n  match b\n    Full(0) -> 1\n    Full(n) -> n\n    Empty -> 1\n  end\nend\n";
    assert_eq!(result(boxed), ["ensures PROVED"]);
    // Without a type, it may be another value.
    for all in ["Dot -> 1\n    Circle(_) -> 2\n    Rect(_ _) -> 3\n    Group(_ _) -> 4", "Age(_) -> 1"] {
        for (of, status) in [("", "CHECKED"), (if all.len() > 20 { ": Shape" } else { ": Age" }, "PROVED")] {
            let code = format!("fn f(s{of}) -> Int\n  ensures result > 0\n  match s\n    {all}\n    _ -> 0\n  end\nend\n");
            assert_eq!(result(&code), [format!("ensures {status}")], "{code}");
        }
    }
    // Each definition comes after the others.
    assert_eq!(result("fn f(0) = 1\nfn f(n: Int) = 10 // n\n"), ["division PROVED"]);
    assert_eq!(result("fn f(1) = 1\nfn f(n: Int) = 10 // n\n"), ["division CHECKED"]);
    assert_eq!(result("fn f(n: Int) if n < 1 = 1\nfn f(n: Int) = 10 // n\n"), ["division PROVED"]);
}

/// A function given to another one only gets the values it is given.
#[test]
fn functions_given() {
    let half = "fn half(n: Int) -> Int
  requires n > 0
  ensures result >= 0
  n // 2
end
fn add(a: Int b: Int) -> Int
  requires a >= 0
  ensures result >= a
  a + abs(b)
end
type Age = Age(years: Int) where years >= 0
fn once(g n: Int) = g(n)
fn again(g n: Int) = once(g n + 1)
fn all_of(xs: List(Int) g) = map(xs g)
fn never(g n: Int) = n
fn keeps(g n: Int) = [g]
";
    let (of_half, _) = lines("given.ry", half);
    for (line, expected) in [
        ("print(map([1 2 3] half))", "requires PROVED"),
        ("print(map([1 0 3] half))", "requires CHECKED"),
        ("print([1 2].map(half))", "requires PROVED"),
        ("print([1 0].map(half))", "requires CHECKED"),
        ("fn f(r) = r.map(half)", "requires CHECKED"),
        ("print(4.half)", "requires PROVED"),
        ("print(0.half)", "requires BROKEN"),
        ("fn f(xs: List(Int)) = map(xs half)", "requires CHECKED"),
        ("fn f(xs: List(Int)) = map(filter(xs fn(x) = x > 0) half)", "requires PROVED"),
        ("fn f(o: Option(Int)) = map(o half)", "requires CHECKED"),
        ("fn f(xs: List(Int)) = map(find(xs fn(x) = x > 0) half)", "requires PROVED"),
        ("print(map([1 2] Age))", "where PROVED"),
        ("print(map([1 (0 - 2)] Age))", "where CHECKED"),
        ("print(fold([1 (0 - 2)] 0 add))", "requires PROVED"),
        ("print(fold([1 (0 - 2)] (0 - 1) add))", "requires CHECKED"),
        ("print(once(half 3))", "requires PROVED"),
        ("print(once(half 0))", "requires CHECKED"),
        ("print(again(half 0))", "requires PROVED"),
        ("print(again(half (0 - 1)))", "requires CHECKED"),
        ("print(all_of([1 2] half))", "requires PROVED"),
        ("print(all_of([1 0] half))", "requires CHECKED"),
        ("print(never(half 3))", "requires CHECKED"),
        ("print(keeps(half 3))", "requires CHECKED"),
        ("print([half])", "requires CHECKED"),
        ("for x in map([4 6] half) do print(10 // (x + 1))", "division PROVED"),
    ] {
        let at = half.lines().count() + 1;
        let (found, _) = lines("given.ry", &format!("{half}{line}\n"));
        let new: Vec<&String> = found.iter().filter(|l| l.starts_with(&format!("{at} "))).collect();
        assert!(new.iter().any(|l| **l == format!("{at} {expected}")), "{line}: {new:?} {of_half:?}");
        assert!(!expected.ends_with("PROVED") || new.iter().all(|l| l.ends_with("PROVED")), "{line}: {new:?}");
    }
    // What a `fold` gives stays of the same kind, or not.
    for (body, status) in [("Some(x)", "PROVED"), ("if x > 0 then p else None", "CHECKED")] {
        let code = format!("fn f(xs: List(Int)) = unwrap(fold(xs Some(1) fn(p x) = {body}))\n");
        says("folds.ry", &code, &[&format!("1 unwrap {status}")]);
    }
    // What a `fold` keeps at each turn.
    for (start, body, promise, proved) in [
        ("0", "if x > p then x else p", "result >= 0", true),
        ("0", "p + x", "result >= 0", false),
        ("1", "p + x * x", "result >= 1", true),
        ("5", "min(p x)", "result <= 5", true),
        ("5", "min(p x)", "result >= 0", false),
        ("5", "p - 1", "result <= 4", false),
    ] {
        let code = format!("fn f(xs: List(Int)) -> Int\n  ensures {promise}\n  fold(xs {start} fn(p x) = {body})\nend\n");
        let (found, _) = lines("folds.ry", &code);
        assert_eq!(found == ["2 ensures PROVED"], proved, "{code}{found:?}");
    }
}

/// The function given is called with 0 somewhere: in a loop where its name
/// changes, in a function written there, by `n.g`...
#[test]
fn functions_given_and_lost() {
    let defs = "fn half(n: Int) -> Int
  requires n > 0
  n // 2
end
fn other(n) = n
fn apply1(g n: Int)
  r = g(n)
  for i in 1..2 do
    r = g(0)
    g = other
  end
  r
end
fn apply2(g xs) = g(5) + sum(map(xs fn(x) = g(x)))
fn apply3(g xs)
  h = fn(x) = g(x)
  g(5) + h(0)
end
fn apply4(g n)
  fn inner(x) = g(x)
  g(5) + inner(n)
end
fn apply5(g n) = g(5) + n.g
fn apply6(g n) = g(5) + (n |> g)
fn apply7(g n)
  k = [1 2]
  k[0] = g(n)
  g(5)
end
fn apply8(g n) = g(5) + (if n == 0 then g else other)(n)
fn apply9(g n)
  while n < 1 do n = g(n) + 1
  g(5)
end
fn apply10(g n) = g(5) + fold([n] 0 fn(a x) = a + g(x))
fn apply11(g n = 0) = g(5) + g(n)
fn apply12(g n) = \"{g(5)} {g(n)}\"
fn apply14(g n) = await_all([1 2] |> map(fn(x) = g(x) + g(n)))
fn apply15(_ n) = half(5)
fn apply16(g n) = g(5) + (match n
  0 -> g(0)
  _ -> 1
end)
";
    for (call, status) in [
        ("apply1(half 3)", "CHECKED"),
        ("apply2(half [0])", "CHECKED"),
        ("apply2(half [3])", "PROVED"),
        ("apply3(half [0])", "CHECKED"),
        ("apply4(half 0)", "CHECKED"),
        ("apply5(half 0)", "CHECKED"),
        ("apply6(half 0)", "CHECKED"),
        ("apply6(half 1)", "PROVED"),
        ("apply7(half 0)", "CHECKED"),
        ("apply8(half 0)", "CHECKED"),
        ("apply9(half 0)", "CHECKED"),
        ("apply10(half 0)", "CHECKED"),
        ("apply11(half)", "CHECKED"),
        ("apply12(half 0)", "CHECKED"),
        ("apply12(half 1)", "PROVED"),
        ("apply14(half 0)", "CHECKED"),
        ("apply15(half 0)", "CHECKED"),
        ("apply16(half 0)", "CHECKED"),
    ] {
        for code in [format!("{defs}print({call})\n"), format!("{defs}fn f() = {call}\n")] {
            let at = defs.lines().count() + 1;
            let (found, _) = lines("lost.ry", &code);
            assert!(found.contains(&format!("{at} requires {status}")), "{call}: {found:?}");
        }
    }
}

#[test]
fn what_ends() {
    let ends = |name: &str, code: &str| {
        let r = verify(name, code);
        let line = r.stdout.lines().find(|l| l.starts_with("Termination")).unwrap_or_default().to_string();
        assert!(!line.is_empty(), "{} {}", r.stdout, r.stderr);
        line.split_whitespace().nth(1) == Some("PROVED")
    };
    for (i, code) in [
        "fn f(n: Int) = if n < 2 then n else f(n - 1) + f(n - 2)\nprint(f(5))\n",
        "fn f(xs: List(Int)) = match xs\n  [] -> 0\n  [x ..rest] -> x + f(rest)\nend\n",
        "fn f(a: Int b: Int) -> Int\n  requires b >= 0\n  if b == 0 then a else f(b a % b)\nend\n",
        "fn f(i: Int n: Int) = if i >= n then 0 else 1 + f(i + 1 n)\n",
        "fn f(n: Int)\n  while n > 0 do n = n // 10\n  n\nend\n",
        "fn f(xs: List(Int))\n  while len(xs) > 0 do xs = drop(xs 1)\n  xs\nend\n",
        "fn f(xs: List(Int) x: Int)\n  low = 0\n  high = len(xs) - 1\n  while low <= high do\n    mid = (low + high) // 2\n    if xs[mid] == x then return Some(mid)\n    if xs[mid] < x then low = mid + 1 else high = mid - 1\n  end\n  None\nend\n",
        "x = 10\nwhile x > 3 do x -= 2\nprint(x)\n",
        "fn even(n: Int) = if n <= 0 then true else odd(n - 1)\nfn odd(n: Int) = if n <= 0 then false else even(n - 1)\n",
        "fn f(n: Int m: Int) = if n <= 0 then 0 else g(m n)\nfn g(a: Int b: Int) = if a > 3 then f(b - 1 a) else h(b - 2)\nfn h(k: Int) = f(k 5)\n",
        "fn f(xs: List(Int)) = match xs\n  [] -> 0\n  [x ..rest] -> g(rest x)\nend\nfn g(ys: List(Int) n: Int) = n + f(ys)\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) -> Int = match t\n  Leaf -> 0\n  Node(l v r) -> f(l) + v + f(r)\n  Many(kids) -> sum(map(kids f))\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) -> Int = match t\n  Many(kids) -> fold(kids 0 fn(a k) = a + f(k))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree)\n  match t\n    Many(kids) ->\n      for k in kids do f(k)\n    Node(l _ _) -> f(l)\n    Leaf -> 0\n  end\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) -> Int = match t\n  Many([]) -> 0\n  Many([k ..rest]) -> f(k) + f(Many(rest))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Node(l v r) -> g(r)\n  _ -> 0\nend\nfn g(t: Tree) = match t\n  Many(kids) -> sum(kids f)\n  Node(l _ _) -> g(l)\n  _ -> f(t)\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(o: Option(Tree)) = match o\n  Some(Node(l _ _)) -> f(Some(l))\n  _ -> 0\nend\n",
        "fn f(low: Int high: Int) = if low < high then f(low + 1 high) + f(low high - 1) else 0\n",
        "fn f([]) = 0\nfn f([_ ..rest]) = 1 + f(rest)\n",
        "fn f([] sum) = sum\nfn f([x ..rest] sum) = f(rest sum + x)\n",
        "fn f(0) = 0\nfn f(n: Int) if n > 0 = 1 + f(n - 1)\nfn f(_) = 0\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree)\nfn f(Leaf) = 0\nfn f(Node(l _ r)) = 1 + max(f(l) f(r))\n",
    ]
    .iter()
    .enumerate()
    {
        assert!(ends(&format!("end{i}.ry"), code), "{code}");
    }
    for (i, code) in [
        "fn f(n: Int) = if n == 0 then 0 else f(n - 1)\n",
        "fn f(n) = if n < 2 then n else f(n - 1)\n",
        "fn f(n: Int) = if n > 0 then f(n + 1) else 0\n",
        "fn f(n: Int m: Int) = if n > m then f(n - 1 m - 1) else 0\n",
        "fn f(xs: List(Int)) = if len(xs) > 3 then f(drop(xs 0)) else 0\n",
        "fn f(n: Int) = if n > 0 then f(n - 1) + g(n) else 0\nfn g(n: Int) = f(n)\n",
        "fn f(n: Int) = if n > 0 then map([n n - 1] f) else [n]\n",
        "fn f(n: Int)\n  while n > 0 do\n    if n == 3 then continue\n    n -= 1\n  end\n  n\nend\n",
        "fn f(n: Int)\n  while n != 0 do n -= 1\n  n\nend\n",
        "fn f(n: Int m: Int)\n  while n > 0 do\n    n -= 1\n    if m > n then n += 1\n  end\n  n\nend\n",
        "fn f(n: Int) = if n <= 0 then 0 else g(n)\nfn g(n: Int) = f(n)\n",
        "fn f(n: Int) = if n <= 0 then 0 else g(n + 1)\nfn g(n: Int) = f(n - 1)\n",
        "fn f(n: Int) = g(n - 1)\nfn g(n: Int) = f(n)\n",
        "fn f(n: Int) = if n <= 0 then 0 else g(n - 1)\nfn g(n: Int) = map([n + 1] f)\n",
        "fn f(a: Int b: Int) = if a <= 0 then 0 else g(a - 1 b + 1)\nfn g(a: Int b: Int) = if b <= 0 then 0 else f(a + 1 b - 1)\n",
        "x = 1.0\nwhile x > 0 do x = x / 2\nprint(x)\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Node(l v r) -> f(Node(l v Leaf)) + f(r)\n  _ -> 0\nend\n",
        "type Tree = Leaf | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Many(kids) -> map([t] f)\n  _ -> []\nend\n",
        "type Tree = Leaf | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Many([..rest]) -> f(Many(rest))\n  _ -> 0\nend\n",
        "fn once(g n: Int) = g(n)\nfn f(n: Int) = if n > 0 then once(f n) else 0\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Node(l v r) -> f(Node(r v l))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Many(kids) -> f(Many(kids))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Node(l v r) -> f(Many([l r]))\n  Many(kids) -> f(Many(drop(kids 0)))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Many(kids) -> sum(map(push(kids t) f))\n  _ -> 0\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t) = match t\n  Many(kids) -> f(Many(kids))\n  other -> f(other)\nend\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Node(l _ _) -> f(l)\n  _ -> g(t)\nend\nfn g(t: Tree) = f(t)\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))\nfn f(t: Tree) = match t\n  Many(kids) -> [f]\n  _ -> [f]\nend\n",
        "fn f([]) = 0\nfn f([x ..rest]) = 1 + f([x ..rest])\n",
        "fn f([]) = 0\nfn f(xs) if len(xs) > 0 and f(xs) > 0 = 1\nfn f([_ ..rest]) = f(rest)\n",
        "fn f([_ ..rest]) = f(rest)\nfn f(xs) = f(xs)\n",
        "type Tree = Leaf | Node(left: Tree value: Int right: Tree)\nfn f(Leaf) = 0\nfn f(Node(l v r)) = f(l) + f(Node(r v l))\n",
    ]
    .iter()
    .enumerate()
    {
        assert!(!ends(&format!("no_end{i}.ry"), code), "{code}");
    }
}

/// What a task ensures is known after its `await`, not before.
#[test]
fn tasks() {
    let code = "async fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
async fn never(n: Int) -> Int
  ensures result != result
  half(n)
  n
end
t = half(4)
print(1 // (await t))
print(1 // (await half(4) - 3))
u = never(2)
print(1 // 0)
await u
print(1 // 0)
v = half(3)
";
    says(
        "tasks.ry",
        code,
        &[
            "2 division PROVED",
            "3 ensures PROVED",
            "4 division PROVED",
            "7 ensures BROKEN",
            "8 requires CHECKED",
            "11 requires PROVED",
            "12 division PROVED",
            "13 division PROVED",
            "13 requires PROVED",
            "15 division BROKEN",
            "17 division PROVED",
            "18 requires PROVED",
        ],
    );
    let (_, overall) = lines("ends.ry", &format!("async {HALF}print(await_all([half(4) half(6)]))\n"));
    assert_eq!(overall, "FULLY VERIFIED");
}

#[test]
fn a_program_with_other_files() {
    file("halves.ry", HALF);
    let code = "use halves\nprint(halves.half(4))\nprint(halves.half(6) // 3)\n";
    says("main.ry", code, &["2 requires PROVED", "3 requires PROVED", "3 division PROVED"]);
    // Each file has its own `limit`.
    file("limits.ry", "limit = 3\nfn low(n: Int) -> Int\n  requires n < limit\n  n\nend\n");
    let r = lines("mine.ry", "use limits\nlimit = 100\nprint(limits.low(50))\n").0;
    assert!(r.contains(&"3 requires BROKEN".to_string()), "{r:?}");
}

// ----- random programs ----------------------------------------------------

struct Chance(u64);

impl Chance {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }

    fn number(&mut self, names: &[&str], depth: usize) -> String {
        match self.below(if depth == 0 { 4 } else { 12 }) {
            0 => (self.below(9) as i64 - 3).to_string().replace('-', "0 - "),
            1..=3 => self.one(names).to_string(),
            4..=6 => format!("({} {} {})", self.number(names, depth - 1), self.one(&["+", "-", "*"]), self.number(names, depth - 1)),
            7 | 8 => format!("({} {} {})", self.number(names, depth - 1), self.one(&["//", "%"]), self.number(names, depth - 1)),
            9 => format!("abs({})", self.number(names, depth - 1)),
            10 => format!("{}({} {})", self.one(&["min", "max"]), self.number(names, depth - 1), self.number(names, depth - 1)),
            _ => format!(
                "(if {} then {} else {})",
                self.condition(names, depth - 1),
                self.number(names, depth - 1),
                self.number(names, depth - 1)
            ),
        }
    }

    fn condition(&mut self, names: &[&str], depth: usize) -> String {
        match self.below(if depth == 0 { 4 } else { 7 }) {
            0..=3 => {
                format!("{} {} {}", self.number(names, depth), self.one(&["<", "<=", ">", ">=", "==", "!="]), self.number(names, depth))
            }
            4 | 5 => format!("({} {} {})", self.condition(names, depth - 1), self.one(&["and", "or"]), self.condition(names, depth - 1)),
            _ => format!("not ({})", self.condition(names, depth - 1)),
        }
    }

    fn lines(&mut self, names: &[&str], margin: &str, depth: usize, out: &mut String) {
        for _ in 0..1 + self.below(3) {
            let name = self.one(&["u", "v"]);
            let deep = format!("{margin}  ");
            match self.below(if depth == 0 { 3 } else { 8 }) {
                0..=2 => {
                    out.push_str(&format!("{margin}{name} {} {}\n", self.one(&["=", "+=", "-="]), self.number(names, 1)));
                }
                3 => {
                    out.push_str(&format!("{margin}if {} then\n", self.condition(names, 1)));
                    self.lines(names, &deep, depth - 1, out);
                    if self.below(2) == 0 {
                        out.push_str(&format!("{margin}else\n"));
                        self.lines(names, &deep, depth - 1, out);
                    }
                    out.push_str(&format!("{margin}end\n"));
                }
                4 | 5 => {
                    out.push_str(&format!("{margin}for i in {}..{} do\n", self.number(names, 0), self.number(names, 0)));
                    if self.below(2) == 0 {
                        // (It cannot speak of `i`.)
                        out.push_str(&format!("{deep}invariant {}\n", self.condition(&["a", "b", "u", "v"], 1)));
                    }
                    let inside: Vec<&str> = names.iter().copied().chain(["i"]).collect();
                    self.lines(&inside, &deep, depth - 1, out);
                    if self.below(3) == 0 {
                        let word = self.one(&["break", "continue", "return u", "return i"]);
                        out.push_str(&format!("{deep}if {} then {word}\n", self.condition(&inside, 0)));
                    }
                    out.push_str(&format!("{margin}end\n"));
                }
                6 => {
                    out.push_str(&format!("{margin}{name} = match {}\n", self.number(names, 0)));
                    out.push_str(&format!("{deep}{} -> {}\n", self.below(3), self.number(names, 1)));
                    out.push_str(&format!("{deep}w if w > {} -> w // {}\n", self.below(3), self.number(names, 0)));
                    out.push_str(&format!("{deep}_ -> {}\n{margin}end\n", self.number(names, 1)));
                }
                _ => {
                    out.push_str(&format!("{margin}{name} = near({})\n", self.number(names, 0)));
                }
            }
        }
    }

    /// What `//`, `%`, `abs`, `min` and `max` give, for numbers of each sign.
    fn division(&mut self) -> String {
        let part = |c: &mut Chance, n: &str| match c.below(5) {
            0 | 1 => format!("{n} {} {}", c.one(&["<", "<=", ">", ">=", "=="]), c.below(9) as i64 - 4).replace("== -", "== 0 - "),
            2 => format!("({n} < {} or {n} > {})", 0 - c.below(3) as i64, c.below(4)),
            _ => format!("{n} != {}", c.below(2)),
        };
        let (a, b) = (part(self, "a"), part(self, "b"));
        let what =
            self.one(&["a // b", "a % b", "abs(a) % b", "a % abs(b)", "min(a b)", "max(a b)", "a // 3", "a % (0 - 4)", "abs(a) - abs(b)"]);
        let limit = self.one(&["0", "1", "0 - 1", "a", "b", "abs(b)", "abs(a)", "0 - abs(b)", "a - b", "b * 2"]);
        let is = self.one(&["<", "<=", ">", ">=", "!="]);
        format!("fn f(a: Int b: Int) -> Int\n  requires {a}\n  requires {b}\n  ensures result {is} {limit}\n  {what}\nend\n")
    }

    fn program(&mut self) -> String {
        let names = ["a", "b", "u", "v"];
        if self.below(4) == 0 {
            return self.division();
        }
        let mut out = "fn near(n: Int) -> Int\n".to_string();
        if self.below(2) == 0 {
            out.push_str(&format!("  requires {}\n", self.condition(&["n"], 0)));
        }
        if self.below(2) == 0 {
            out.push_str(&format!("  ensures {}\n", self.condition(&["n", "result"], 1)));
        }
        out.push_str(&format!("  {}\nend\n\nfn f(a: Int b: Int) -> Int\n", self.number(&["n"], 1)));
        if self.below(2) == 0 {
            out.push_str(&format!("  requires {}\n", self.condition(&["a", "b"], 1)));
        }
        out.push_str(&format!("  ensures {}\n", self.condition(&["a", "b", "result"], 1)));
        out.push_str("  u = a\n  v = 1\n");
        self.lines(&names, "  ", 2, &mut out);
        out.push_str(&format!("  {}\nend\n", self.number(&names, 1)));
        out
    }

    // ----- lists

    fn list_number(&mut self, names: &[&str], lists: &[&str], depth: usize) -> String {
        if depth == 0 {
            return self.number(names, 0);
        }
        match self.below(9) {
            0 | 1 => self.number(names, 1),
            2 | 3 => format!("len({})", self.list(names, lists, depth - 1)),
            4 => format!("sum({})", self.list(names, lists, depth - 1)),
            5 => format!("{}[{}]", self.one(lists), self.list_number(names, lists, depth - 1)),
            6 => format!("count({} {})", self.one(lists), self.about_one(names)),
            _ => format!(
                "({} {} {})",
                self.list_number(names, lists, depth - 1),
                self.one(&["+", "-", "*", "//", "%"]),
                self.list_number(names, lists, depth - 1)
            ),
        }
    }

    /// A function of one element.
    fn about_one(&mut self, names: &[&str]) -> String {
        let inside: Vec<&str> = ["x"].iter().chain(names).copied().collect();
        match self.below(4) {
            0..=2 => format!("fn(x) = x {} {}", self.one(&["<", "<=", ">", ">=", "!="]), self.number(names, 0)),
            _ => format!("fn(x) = {}", self.condition(&inside, 0)),
        }
    }

    fn list(&mut self, names: &[&str], lists: &[&str], depth: usize) -> String {
        if depth == 0 {
            return self.one(lists).to_string();
        }
        let of = self.list(names, lists, depth - 1);
        match self.below(14) {
            0 => of,
            1 => format!("[{} {}]", self.number(names, 0), self.number(names, 0)).replace("0 - ", "-"),
            2 => format!("push({of} ({}))", self.number(names, 1)),
            3 | 4 => {
                let inside: Vec<&str> = ["x"].iter().chain(names).copied().collect();
                format!("map({of} fn(x) = {})", self.number(&inside, 1))
            }
            5 | 6 => format!("filter({of} {})", self.about_one(names)),
            7 => format!("{}({of} abs({}))", self.one(&["take", "drop"]), self.number(names, 0)),
            8 => format!("{}({of})", self.one(&["reverse", "sort", "unique"])),
            9 => format!("({of} + {})", self.one(lists)),
            10 => format!("slice({of} ({}))", self.number(names, 0)),
            11 => format!("({}..({}))", self.one(names), self.number(names, 0)),
            12 => format!("{}({of} {})", self.one(&["take_while", "drop_while"]), self.about_one(names)),
            _ => format!("[({}) ..{of}]", self.number(names, 0)),
        }
    }

    fn list_condition(&mut self, names: &[&str], lists: &[&str]) -> String {
        match self.below(5) {
            0..=2 => format!("all({} {})", self.one(lists), self.about_one(names)),
            3 => format!("len({}) {} {}", self.one(lists), self.one(&["<", "<=", ">", ">=", "=="]), self.list_number(names, lists, 1)),
            _ => format!("{} {} {}", self.list_number(names, lists, 1), self.one(&["<", ">=", "!="]), self.number(names, 0)),
        }
    }

    /// `f(xs a)`, on a list.
    fn list_program(&mut self) -> String {
        let (names, lists) = (["a", "u"], ["xs", "ys"]);
        let mut out = "fn f(xs: List(Int) a: Int) -> List(Int)\n".to_string();
        for _ in 0..self.below(3) {
            out.push_str(&format!("  requires {}\n", self.list_condition(&["a"], &["xs"])));
        }
        for _ in 0..1 + self.below(2) {
            out.push_str(&format!("  ensures {}\n", self.list_condition(&["a"], &["result", "result", "xs"])));
        }
        out.push_str(&format!("  ys = {}\n  u = {}\n", self.list(&["a"], &["xs"], 1), self.list_number(&["a"], &["xs", "ys"], 1)));
        for _ in 0..1 + self.below(3) {
            match self.below(7) {
                0 | 1 => out.push_str(&format!("  ys = {}\n", self.list(&names, &lists, 2))),
                2 => out.push_str(&format!("  u = {}\n", self.list_number(&names, &lists, 2))),
                3 => {
                    let op = self.one(&["=", "+=", "-="]);
                    out.push_str(&format!("  ys[{}] {op} {}\n", self.number(&names, 0), self.list_number(&names, &lists, 1)));
                }
                4 | 5 => {
                    out.push_str(&format!("  for i in {} do\n", self.list(&names, &lists, 1)));
                    for _ in 0..self.below(3) {
                        out.push_str(&format!("    invariant {}\n", self.list_condition(&names, &lists)));
                    }
                    let inside = ["a", "u", "i"];
                    if self.below(3) == 0 {
                        let word = self.one(&["break", "continue", "return ys"]);
                        out.push_str(&format!("    if {} then {word}\n", self.condition(&inside, 0)));
                    }
                    match self.below(4) {
                        0 | 1 => out.push_str(&format!("    ys = push(ys {})\n", self.one(&["i", "u", "i * i", "abs(i)", "a"]))),
                        2 => out.push_str(&format!("    ys = {}\n", self.list(&inside, &lists, 1))),
                        _ => out.push_str(&format!("    u += {}\n", self.list_number(&inside, &lists, 1))),
                    }
                    out.push_str("  end\n");
                }
                _ => {
                    let what = self.one(&["ys", "xs"]);
                    out.push_str(&format!("  ys = match {what}\n    [] -> [{}]\n", self.one(&["1", "a", "u"])));
                    out.push_str(&format!("    [w ..rest] -> {}\n  end\n", self.one(&["rest", "[w]", "push(rest w)", "[u // len(xs)]"])));
                }
            }
        }
        out.push_str(&format!("  {}\nend\n", self.list(&names, &lists, 1)));
        out
    }

    /// A short program, whose promises are close to what is true.
    fn short_list_program(&mut self) -> String {
        let about = |c: &mut Chance| format!("fn(x) = x {} {}", c.one(&[">", ">=", ">", "!=", "<"]), c.below(3) as i64 - 1);
        let mut out = "fn f(xs: List(Int) a: Int)\n".to_string();
        if self.below(4) > 0 {
            out.push_str(&format!("  requires all(xs {})\n", about(self)));
        }
        if self.below(3) == 0 {
            out.push_str(&format!("  requires a {} 0\n", self.one(&[">", ">=", "!="])));
        }
        let sum = self.below(6) == 0;
        if sum {
            out.push_str(&format!("  ensures result {} {}\n", self.one(&[">=", ">", "!="]), self.one(&["0", "a", "len(xs)"])));
        } else {
            match self.below(3) {
                0 | 1 => out.push_str(&format!("  ensures all(result {})\n", about(self))),
                _ => {
                    let (op, more) = (self.one(&["==", "<=", ">=", ">"]), self.one(&["", "", " + 1", " - 1"]));
                    out.push_str(&format!("  ensures len(result) {op} len(xs){more}\n"));
                }
            }
        }
        out.push_str(&format!("  ys = {}\n", self.one(&["xs", "xs", "[]", "[1 2]", "reverse(xs)"])));
        for _ in 0..1 + self.below(2) {
            let about = about(self);
            let v = self.one(&["a", "0", "1", "-1", "len(xs)"]);
            let line = match self.below(11) {
                0 => format!("ys = push(ys {v})"),
                1 => format!("ys = filter(ys {about})"),
                2 => format!("ys = map(ys fn(x) = x {} {v})", self.one(&["+", "*", "//"]))
                    .replace("// 0", "* x")
                    .replace("// len(xs)", "* x"),
                3 => "ys = unique(ys)".into(),
                4 => format!("ys = {}(ys abs({v}))", self.one(&["take", "drop"])),
                5 => format!("ys = ys + {}", self.one(&["xs", "[1]", "[0 a]", "ys"])),
                6 => format!("if len(ys) > 0 then ys[{}] = {v}", self.one(&["0", "-1", "len(ys) - 1"])),
                7 => format!("ys = [{v} ..ys]"),
                8 => format!("ys = insert_at(ys 0 {v})"),
                9 => format!("for x in xs do\n    invariant all(ys {about})\n    if x > 0 then ys = push(ys x)\n  end"),
                _ => format!("ys = {}(ys {about})", self.one(&["take_while", "drop_while"])),
            };
            out.push_str(&format!("  {line}\n"));
        }
        out.push_str(if sum { "  sum(ys)\nend\n" } else { "  ys\nend\n" });
        out
    }

    // ----- records and dictionaries

    /// A field, or a part of a dictionary, or a number.
    fn part(&mut self, names: &[&str], depth: usize) -> String {
        match self.below(if depth == 0 { 6 } else { 9 }) {
            0 | 1 => format!("{}.{}", self.one(&["p", "q", "q"]), self.one(&["x", "y"])),
            2 => self.number(names, 0),
            3 => format!("e[{}]", self.key(names)),
            4 => format!("len({})", self.one(&["e", "d", "q"])),
            5 => self.one(&["q[\"x\"]", "unwrap_or(get(e a) 1)", "p.y", "q.x"]).to_string(),
            6 => format!("({} // {})", self.part(names, depth - 1), self.part(names, depth - 1)),
            _ => format!("({} {} {})", self.part(names, depth - 1), self.one(&["+", "-", "*"]), self.part(names, depth - 1)),
        }
    }

    fn key(&mut self, names: &[&str]) -> String {
        match self.below(5) {
            0 | 1 => self.below(3).to_string(),
            2 => "p.x".into(),
            _ => self.one(names).to_string(),
        }
    }

    fn part_condition(&mut self, names: &[&str]) -> String {
        match self.below(6) {
            0 | 1 => format!("contains({} {})", self.one(&["d", "e", "e"]), self.key(names)),
            2 => format!("not contains(e {})", self.key(names)),
            3 => format!("({} and {})", self.part_condition(names), self.part_condition(names)),
            _ => format!("{} {} {}", self.part(names, 0), self.one(&["<", "<=", ">", ">=", "==", "!="]), self.part(names, 0)),
        }
    }

    /// `p` never changes; `q`, a record, `e`, a dictionary, and `u` do.
    fn part_lines(&mut self, names: &[&str], margin: &str, depth: usize, out: &mut String) {
        for _ in 0..1 + self.below(3) {
            let op = self.one(&["=", "+=", "-="]);
            let deep = format!("{margin}  ");
            let line = match self.below(if depth == 0 { 9 } else { 13 }) {
                0 | 1 => format!("q.{} {op} {}", self.one(&["x", "y", "x", "z"]), self.part(names, 1))
                    .replace("z +=", "z =")
                    .replace("z -=", "z ="),
                2 => format!("q = {{..{} x: {}}}", self.one(&["p", "q", "q"]), self.part(names, 1)),
                3 => format!("q = {{{} ..{}}}", self.one(&["x: a", "y: 0", "w: 3"]), self.one(&["p", "q"])),
                4 | 5 => format!("e[{}] {op} {}", self.key(names), self.part(names, 0)),
                6 => format!("e = remove(e {})", self.key(names)),
                7 => self
                    .one(&[
                        "e = dict()",
                        "e = dict([[a 1] [2 a]])",
                        "e = update(e a 0 fn(n) = n + 1)",
                        "e = put(e a 3)",
                        "e = d",
                        "q = {x: a y: u}",
                        "e = map_values(e fn(n) = n + 1)",
                    ])
                    .into(),
                8 => format!("u {op} {}", self.part(names, 1)),
                9 | 10 => {
                    out.push_str(&format!("{margin}if {} then\n", self.part_condition(names)));
                    self.part_lines(names, &deep, depth - 1, out);
                    if self.below(2) == 0 {
                        out.push_str(&format!("{margin}else\n"));
                        self.part_lines(names, &deep, depth - 1, out);
                    }
                    "end".into()
                }
                _ => {
                    let (head, new): (&str, &[&str]) = [
                        ("i in 1..3", &["i"][..]),
                        ("k v in e", &["k", "v"]),
                        ("k in keys(d)", &["k"]),
                        ("v in values(e)", &["v"]),
                        ("k v in d", &["k", "v"]),
                    ][self.below(5)];
                    out.push_str(&format!("{margin}for {head} do\n"));
                    if self.below(2) == 0 {
                        out.push_str(&format!("{deep}invariant {}\n", self.part_condition(&["a", "u"])));
                    }
                    let inside: Vec<&str> = names.iter().chain(new).copied().collect();
                    self.part_lines(&inside, &deep, depth - 1, out);
                    "end".into()
                }
            };
            out.push_str(&format!("{margin}{line}\n"));
        }
    }

    /// `f(p d a)`: a record, a dictionary and a number.
    fn part_program(&mut self) -> String {
        let mut out = "fn f(p: {x: Int y: Int} d: Dict(Int Int) a: Int)\n".to_string();
        let only = |c: String| c.replace("e[", "d[").replace("(e", "(d").replace('q', "p");
        for _ in 0..self.below(3) {
            out.push_str(&format!("  requires {}\n", only(self.part_condition(&["a"]))));
        }
        let result = ["result.x", "result.y", "p.x", "a", "len(d)", "1", "p.x + 1"];
        for _ in 0..1 + self.below(2) {
            out.push_str(&format!("  ensures {} {} {}\n", result[self.below(2)], self.one(&["==", ">=", ">", "!="]), self.one(&result)));
        }
        out.push_str("  q = p\n  e = d\n  u = 1\n");
        self.part_lines(&["a", "u"], "  ", 2, &mut out);
        out.push_str(self.one(&["  q\nend\n", "  q\nend\n", "  {x: u y: len(e)}\nend\n"]));
        out
    }

    /// A short program, whose promises are close to what is true.
    fn short_part_program(&mut self) -> String {
        let mut out = "fn f(p: {x: Int y: Int} d: Dict(Int Int) a: Int)\n".to_string();
        let given = ["contains(d a)", "p.x > 0", "p.y >= p.x", "a >= 0", "contains(d 1)", "not contains(d a)", "p.x == a"];
        for _ in 0..self.below(3) {
            out.push_str(&format!("  requires {}\n", self.one(&given)));
        }
        let dict = self.below(2) == 0;
        let of_dict = [
            "contains(result a)",
            "result[a] == 1",
            "len(result) >= len(d)",
            "len(result) > len(d)",
            "contains(result 1)",
            "not contains(result a)",
            "len(result) == len(d)",
            "result[a] > 0",
            "contains(result p.x)",
        ];
        let of_record = [
            "result.x == p.x",
            "result.y == p.y",
            "result.x > p.x",
            "result.x > 0",
            "result.y >= result.x",
            "result == {x: p.x y: p.y}",
            "result.x == a",
            "result.y != a",
            "result == {x: a y: 1}",
        ];
        for _ in 0..1 + self.below(2) {
            out.push_str(&format!("  ensures {}\n", self.one(if dict { &of_dict } else { &of_record })));
        }
        out.push_str(&format!(
            "  q = {}\n  e = {}\n",
            self.one(&["p", "p", "{x: a y: 1}", "{y: a ..p}", "{..p x: a}"]),
            self.one(&["d", "d", "dict()", "dict([[a 1]])", "put(d a 1)"])
        ));
        let lines = [
            "q.x += 1",
            "q.y = q.x",
            "q.x = max(q.x 1)",
            "q = {..q y: 1}",
            "q = {x: 1 ..q}",
            "q[\"x\"] = a",
            "if q.x < 1 then q.x = 1",
            "q = match q\n    {x: 0 y} -> {x: y y: 0}\n    {x y: w} -> {x: w y: x}\n  end",
            "for i in 1..2 do q.x += i",
            "for i in 1..3 do\n    invariant q.x >= p.x\n    q.x += 1\n  end",
            "q = {x: p.y y: p.x}",
            "q = remove({..q w: 3} \"w\")",
        ];
        let dicts = [
            "e[a] = 1",
            "e[1] = a",
            "if contains(e a) then e[a] += 1 else e[a] = 1",
            "e = remove(e a)",
            "e = remove(e p.x)",
            "e[p.x] = 1",
            "for k v in d do e[k] = v",
            "for k in keys(e) do e[k] += 1",
            "e = map_values(e fn(n) = 1)",
            "e = update(e a 1 fn(n) = 1)",
            "for i in 1..2 do\n    invariant contains(e a)\n    e[i] = 1\n  end",
            "e = dict([[p.x 1] [a 2] [1 1]])",
            "e[a + 1] = 1",
            "if get(e a) == None then e[a] = 1",
            "for k in keys(d) do e = remove(e k)",
            "if len(e) == 0 then e[a] = 1",
        ];
        for _ in 0..1 + self.below(3) {
            out.push_str(&format!("  {}\n", self.one(if dict { &dicts } else { &lines })));
        }
        out.push_str(if dict { "  e\nend\n" } else { "  q\nend\n" });
        out
    }

    // ----- texts and options

    /// A text made from `t`, `u` (which changes) and `a`.
    fn text(&mut self, depth: usize) -> String {
        if depth == 0 {
            return self.one(&["t", "u", "u", "\"\"", "\"ab\"", "\"é\"", "t"]).into();
        }
        let of = self.text(depth - 1);
        match self.below(16) {
            0..=2 => format!("({of} + {})", self.text(0)),
            3 => format!("take({of} abs(a))"),
            4 => format!("drop({of} {})", self.below(3)),
            5 => format!("trim({of})"),
            6 => format!("reverse({of})"),
            7 => format!("{}({of})", self.one(&["upper", "lower"])),
            8 => format!("\"{{{of}}}-{{a}}\"").replace("\"\"", "t").replace("\"ab\"", "u").replace("\"é\"", "u"),
            9 => format!("repeat({of} {})", self.one(&["2", "abs(a)", "len(u)", "0"])),
            10 => format!("pad_{}({of} {})", self.one(&["left", "right"]), self.one(&["3", "len(t)", "abs(a)"])),
            11 => format!("({of} + a)"),
            12 => format!("replace({of} \"a\" {})", self.one(&["\"\"", "\"bb\"", "u"])),
            13 => format!("slice({of} {} {})", self.one(&["0", "a", "1"]), self.one(&["a", "2", "len(u)"])),
            14 => format!("unwrap_or({} {of})", self.one(&["first(t)", "last(u)", "get(t a)", "first(split(t \",\"))"])),
            _ => format!("(if {} then {of} else {})", self.text_condition(), self.text(0)),
        }
    }

    fn text_number(&mut self) -> String {
        match self.below(10) {
            0..=3 => format!("len({})", self.text(0)),
            4 => format!("len({})", self.text(1)),
            5 => format!("unwrap_or(index_of({} {}) 0)", self.text(0), self.text(0)),
            6 => format!("unwrap_or(parse_int({}) 1)", self.text(0)),
            7 => format!("len({}({}))", self.one(&["chars", "words", "split", "lines"]), self.text(0)),
            8 => self.below(4).to_string(),
            _ => "a".into(),
        }
    }

    fn text_condition(&mut self) -> String {
        match self.below(9) {
            0..=2 => format!("{} {} {}", self.text_number(), self.one(&["<", "<=", ">", ">=", "==", "!="]), self.text_number()),
            3 => format!("{} {} \"\"", self.one(&["t", "u"]), self.one(&["==", "!="])),
            4 => format!("{} {} {}", self.text(0), self.one(&["==", "!="]), self.text(0)),
            5 => format!("{}({} {})", self.one(&["contains", "starts_with", "ends_with"]), self.text(0), self.text(0)),
            6 => format!("is_empty({})", self.text(0)),
            7 => format!("({} {} {})", self.text_condition(), self.one(&["and", "or"]), self.text_condition()),
            _ => format!("not ({})", self.text_condition()),
        }
    }

    /// `f(t a)`: a text and a number.
    fn text_program(&mut self) -> String {
        let mut out = "fn f(t: Text a: Int)\n".to_string();
        for _ in 0..self.below(3) {
            out.push_str(&format!("  requires {}\n", renamed(&self.text_condition(), "u", "t")));
        }
        for _ in 0..1 + self.below(2) {
            let limit = self.one(&["len(t)", "0", "1", "a", "len(t) + 1", "2 * len(t)", "len(t) + 2"]);
            let line = match self.below(5) {
                0..=2 => format!("len(result) {} {limit}", self.one(&[">=", "<=", "==", ">", "!="])),
                3 => format!("result {} {}", self.one(&["==", "!="]), self.one(&["t", "\"\"", "\"ab\""])),
                _ => format!("is_empty(t) or len(result) {} {limit}", self.one(&[">=", ">"])),
            };
            out.push_str(&format!("  ensures {line}\n"));
        }
        out.push_str(&format!("  u = {}\n", self.one(&["t", "t", "\"\"", "\"ab\"", "text(a)"])));
        for _ in 0..1 + self.below(3) {
            let line = match self.below(12) {
                0..=3 => format!("u = {}", self.text(1)),
                4 => format!("u += {}", self.text(0)),
                5 => format!("if {} then u = {}", self.text_condition(), self.text(1)),
                6 => format!("if {} then return {}", self.text_condition(), self.text(1)),
                7 => format!("a = 10 // {}", self.one(&["len(t)", "len(u)", "(len(u) + 1)", "len(t + \"b\")", "len(\"{a}{u}\")"])),
                8 => format!("u = {}[{}]", self.one(&["t", "u"]), self.one(&["0", "-1", "a", "len(u) - 1"])),
                9 => format!(
                    "for c in {}({}) do\n    invariant {}\n    u = {}\n  end",
                    self.one(&["chars", "words", "split"]),
                    self.text(0),
                    self.text_condition(),
                    self.one(&["u + c", "c", "c + u", "take(u 1)", "u + \"{c}!\""])
                ),
                10 => format!(
                    "u = match {}\n    {} -> {}\n    {} -> {}\n    _ -> {}\n  end",
                    self.one(&["t", "u"]),
                    self.one(&["\"\"", "\"a\"", "[]", "\"ab\""]),
                    self.text(1),
                    self.one(&["\"a\" + r", "\"b\"", "w if len(w) > 2", "[_ ..]"]),
                    self.text(1),
                    self.one(&["t", "u[0]", "drop(t 1)", "text(6 // len(t))", "text(6 // len(u))"])
                ),
                _ => format!(
                    "match {}\n    {} -> u = {}\n    _ -> ()\n  end",
                    self.one(&["index_of(t \"a\")", "index_of(t u)", "index_of(u \"b\")"]),
                    self.one(&["Some(i)", "Some(i) if i > 0"]),
                    self.one(&["t[i]", "take(t i)", "drop(t i)", "u[i]"])
                ),
            };
            out.push_str(&format!("  {line}\n"));
        }
        out.push_str(&format!("  {}\nend\n", self.one(&["u", "u", "u", "t", "u + t"])));
        out
    }

    /// An `Option(Int)` made from `o`, `p` (which changes), `xs` and `a`.
    fn option(&mut self, depth: usize) -> String {
        match self.below(if depth == 0 { 4 } else { 16 }) {
            0 | 1 => "p".into(),
            2 => "o".into(),
            3 => self.one(&["None", "Some(a)", "Some(1)"]).into(),
            4 => format!("{}(xs)", self.one(&["first", "last"])),
            5 => format!("get(xs {})", self.one(&["0", "a", "-1", "len(xs)"])),
            6 | 7 => format!("{}(xs {})", self.one(&["find", "find_last"]), self.about_one(&["a"])),
            8 => format!("map({} fn(x) = {})", self.option(0), self.one(&["x + 1", "x * x", "abs(x)", "a", "10 // x"]))
                .replace("Some(1)", "o"),
            9 => format!(
                "and_then({} fn(x) = {})",
                self.one(&["o", "p"]),
                self.one(&["if x > 0 then Some(x) else None", "Some(x + 1)", "first(xs)", "None", "o"])
            ),
            10 => format!("index_of(xs {})", self.one(&["a", "0", "1"])),
            11 => format!("get(dict([[1 a] [a 2]]) {})", self.one(&["a", "1", "2"])),
            12 => format!("Some({}(xs fn(x) = {}))", self.one(&["min_by", "max_by"]), self.one(&["abs(x)", "x", "0 - x", "a"])),
            13 => format!("find_index(xs {})", self.about_one(&["a"])),
            14 => format!("(if {} then {} else {})", self.option_condition(), self.option(0), self.option(0)),
            _ => self.one(&["Some(unwrap_or(p a))", "get([a 1] a)", "Some(len(xs))"]).into(),
        }
    }

    fn option_number(&mut self) -> String {
        match self.below(6) {
            0 | 1 => format!("unwrap_or({} {})", self.option(0), self.one(&["0", "a", "1"])),
            2 => "a".into(),
            3 => "len(xs)".into(),
            4 => format!("unwrap({})", self.option(0)),
            _ => (self.below(4) as i64 - 1).to_string().replace('-', "0 - "),
        }
    }

    fn option_condition(&mut self) -> String {
        match self.below(8) {
            0 | 1 => format!("{}({})", self.one(&["is_some", "is_none", "is_some", "is_ok"]), self.option(0)),
            2 => format!("{} {} None", self.one(&["o", "p"]), self.one(&["==", "!="])),
            3 => format!("{} {} {}", self.option(0), self.one(&["==", "!="]), self.option(0)),
            4 | 5 => format!("{} {} {}", self.option_number(), self.one(&["<", "<=", ">", ">=", "==", "!="]), self.option_number()),
            6 => format!("({} {} {})", self.option_condition(), self.one(&["and", "or"]), self.option_condition()),
            _ => format!("not ({})", self.option_condition()),
        }
    }

    /// `f(o xs a)`: an Option, a list and a number.
    fn option_program(&mut self) -> String {
        let mut out = "fn f(o: Option(Int) xs: List(Int) a: Int)\n".to_string();
        for _ in 0..self.below(3) {
            let given = [
                "is_some(o)",
                "len(xs) > 0",
                "all(xs fn(x) = x > 0)",
                "a > 0",
                "o != None",
                "unwrap_or(o 1) > 0",
                "o == Some(a)",
                "a >= 0",
            ];
            out.push_str(&format!("  requires {}\n", self.one(&given)));
        }
        for _ in 0..1 + self.below(2) {
            let promises = [
                "is_some(result)",
                "result != None",
                "result == o",
                "is_none(result) or unwrap(result) > 0",
                "result == None or unwrap(result) >= 0",
                "unwrap_or(result 1) > 0",
                "unwrap_or(result 0) >= 0",
                "is_some(result) == is_some(o)",
                "is_some(result) or len(xs) == 0",
                "is_none(result) or len(xs) > 0",
                "result == Some(a)",
                "unwrap(result) != 0",
                "is_none(result) or unwrap(result) < len(xs)",
                "is_none(result) or unwrap(result) < len(xs) - 1",
            ];
            out.push_str(&format!("  ensures {}\n", self.one(&promises)));
        }
        out.push_str(&format!("  p = {}\n", renamed(&self.option(1), "p", "o")));
        for _ in 0..1 + self.below(3) {
            let line = match self.below(11) {
                0 | 1 => format!("p = {}", self.option(1)),
                2 | 3 => format!("if {} then p = {}", self.option_condition(), self.option(1)),
                4 => format!("if {} then return {}", self.option_condition(), self.option(1)),
                5 => format!("a = {}", self.one(&["unwrap(p)", "p?", "o?", "unwrap_or(p a)", "first(xs)?", "10 // unwrap_or(p 1)"])),
                6 => format!(
                    "p = match {}\n    {} -> {}\n    _ -> {}\n  end",
                    self.option(1),
                    self.one(&["Some(x)", "None", "Some(x) if x > 0", "Some(0)"]),
                    self.one(&["Some(a)", "None", "Some(1)", "o"]),
                    self.one(&["p", "None", "Some(unwrap(p))", "Some(10 // len(xs))", "Some(a)"])
                ),
                7 => format!("a = 10 // {}", self.one(&["unwrap_or(p 1)", "len(xs)", "unwrap(p)", "unwrap_or(first(xs) 1)"])),
                8 | 9 => format!(
                    "for x in xs do\n    invariant {}\n    if {} then p = {}\n  end",
                    self.option_condition(),
                    self.one(&["x > 0", "x >= 0", "is_none(p)", "p == None or unwrap(p) < x"]),
                    self.one(&["Some(x)", "Some(a)", "None", "map(p fn(y) = y + x)"])
                ),
                _ => format!("if {} then a = {}", self.option_condition(), self.option_number()),
            };
            out.push_str(&format!("  {line}\n"));
        }
        out.push_str(&format!("  {}\nend\n", self.one(&["p", "p", "p", "Some(a)", "map(p fn(x) = x + 1)"])));
        out
    }

    // ----- types with several cases, functions given to others

    fn shape(&mut self) -> String {
        match self.below(12) {
            0..=2 => "s".into(),
            3 => "Dot".into(),
            4 => format!("Circle({})", self.one(&["a", "u", "1", "0", "a * a", "len(xs)"])),
            5 => format!("Rect({} {})", self.one(&["a", "u", "1"]), self.one(&["a", "a + 1", "u"])),
            6 => format!("Group({} {})", self.one(&["s", "Dot", "make(a)"]), self.one(&["a", "u"])),
            7 | 8 => format!("make({})", self.one(&["a", "u", "0", "1"])),
            9 => format!("(if {} then {} else s)", self.case_condition(), self.one(&["Dot", "Circle(a)", "make(a)"])),
            10 => format!("(match s\n    Group(i _) -> i\n    o -> {}\n  end)", self.one(&["o", "Dot", "Circle(1)"])),
            _ => self.one(&["fold(xs s fn(p x) = if x > 0 then Circle(x) else p)", "fold(xs Dot fn(p x) = Group(p x))"]).into(),
        }
    }

    fn case_condition(&mut self) -> String {
        match self.below(8) {
            0 | 1 => format!("s {} {}", self.one(&["==", "!="]), self.one(&["Dot", "Circle(a)", "Circle(1)", "Group(Dot a)", "make(a)"])),
            2 => self.one(&["(match s\n    Dot -> true\n    _ -> false\n  end)", "len(xs) > 0", "all(xs fn(x) = x > 0)"]).into(),
            _ => format!("{} {} {}", self.one(&["a", "u"]), self.one(&["<", "<=", ">", ">=", "==", "!="]), self.one(&["0", "1", "a", "u"])),
        }
    }

    /// A number that depends on which case `s` is.
    fn cases(&mut self, s: &str, margin: &str) -> String {
        let mut out = format!("match {s}\n");
        for _ in 0..1 + self.below(4) {
            let pat = self.one(&[
                "Dot",
                "Circle(p)",
                "Circle(0)",
                "Circle(1..3)",
                "Rect(p q)",
                "Rect(0 p)",
                "Rect(p 0 | 1)",
                "Group(Dot p)",
                "Group(Circle(p) q)",
                "Group(_ p)",
                "Group(Group(_ p) _)",
                "Dot | Circle(_)",
            ]);
            let names: Vec<&str> = ["p", "q"].into_iter().filter(|n| pat.contains(n)).chain(["a", "u"]).collect();
            let guard = if self.below(3) == 0 { format!(" if {}", self.condition(&names, 0)) } else { String::new() };
            out.push_str(&format!("{margin}  {pat}{guard} -> {}\n", self.number(&names, 1)));
        }
        out.push_str(&format!("{margin}  _ -> {}\n{margin}end", self.one(&["1", "u", "a", "10 // u", "0"])));
        out
    }

    fn given_number(&mut self) -> String {
        let given = self.one(&["need", "need", "plain", "fn(x) = x * x", "fn(x) = 10 // x", "fn(x) = need(x)"]);
        let two = self.one(&[
            "fn(p x) = p + x",
            "fn(p x) = max(p x)",
            "fn(p x) = p + need(x)",
            "fn(p x) = need(p)",
            "both",
            "fn(p x) = p - x * x",
        ]);
        match self.below(9) {
            0 | 1 => format!("sum(map(xs {given}))"),
            2 => format!("fold(xs {} {two})", self.one(&["0", "1", "a", "len(xs)"])),
            3 => format!("through({given} {})", self.one(&["a", "u", "1", "0"])),
            4 => format!("fold(map(xs {given}) 0 {two})"),
            5 => format!("sum(filter(xs fn(x) = x > 0) {given})"),
            6 => format!("unwrap_or(map(first(xs) {given}) 1)"),
            7 => "(match map(xs Age)\n    [] -> 0\n    [Age(y) .._] -> 10 // y\n  end)".into(),
            _ => format!("({}).need", self.one(&["a", "u", "1"])),
        }
    }

    /// `f(xs a)`, with a type of several cases in it, and functions given.
    fn case_program(&mut self) -> String {
        let mut out = "type Shape = Dot | Circle(r: Int) | Rect(w: Int h: Int) | Group(inner: Shape n: Int)
type Age = Age(years: Int) where years > 0
fn make(n: Int) -> Shape = if n > 0 then Circle(n) else if n == 0 then Dot else Rect(n n + 1)
fn plain(n: Int) -> Int = n + 1
fn both(p: Int q: Int) -> Int
"
        .to_string();
        if self.below(2) == 0 {
            out.push_str(&format!("  requires {}\n", self.condition(&["p", "q"], 0)));
        }
        let ensures = self.one(&["result >= 0", "result >= p", "result != 0", "result > 0"]);
        let body = self.one(&["p + q", "max(p q)", "abs(p) + 1", "p * q", "p + abs(q)"]);
        out.push_str(&format!("  ensures {ensures}\n  {body}\nend\nfn need(n: Int) -> Int\n  requires {}\n", self.condition(&["n"], 0)));
        out.push_str(&format!("  ensures {}\n  {}\nend\n", self.condition(&["n", "result"], 0), self.number(&["n"], 1)));
        let through = self.one(&[
            "g(n)",
            "g(g(n))",
            "if n > 0 then g(n) else 0",
            "map([n 1] g)[0]",
            "n.g",
            "fold([n] n fn(p x) = g(x))",
            "again(g n)",
            "sum(map([n 1] fn(x) = g(x)))",
            "(match n\n  0 -> g(0)\n  _ -> 1\nend)",
        ]);
        if self.below(3) == 0 {
            // (`s.w` may call it.)
            out.push_str(self.one(&["fn w(s: Shape) = 5\n", "fn r(s) = 1\n", "fn n(s) = 0\n"]));
        }
        out.push_str(&format!("fn again(g n: Int) = g(n) + 1\nfn through(g n: Int) = {through}\n"));
        let which = format!("fn which(s: Shape a: Int u: Int) -> Int\n  ensures {}\n  ", self.condition(&["a", "u", "result"], 0));
        out.push_str(&format!("{which}{}\nend\nfn f(xs: List(Int) a: Int)\n", self.cases("s", "  ")));
        if self.below(2) == 0 {
            out.push_str(&format!("  requires {}\n", self.one(&["a > 0", "len(xs) > 0", "all(xs fn(x) = x > 0)", "a >= 0", "a != 0"])));
        }
        out.push_str(&format!("  ensures {}\n", self.condition(&["a", "result"], 0)));
        out.push_str(&format!("  s = {}\n  u = 1\n", self.one(&["make(a)", "Dot", "Circle(a)", "Group(make(a) 1)"])));
        for _ in 0..1 + self.below(4) {
            let line = match self.below(11) {
                0 | 1 => format!("s = {}", self.shape()),
                2 | 3 => format!("u = {}", self.cases("s", "  ")),
                4 | 5 => format!("u = {}", self.given_number()),
                6 => format!("if {} then u = {}", self.case_condition(), self.given_number()),
                7 => format!("if {} then s = {}", self.case_condition(), self.shape()),
                8 => format!("u = which({} a u)", self.shape()),
                9 => format!("for x in xs do\n    s = {}\n    u = {}\n  end", self.shape(), self.cases("s", "    ")),
                _ => format!(
                    "if {} then u = {}",
                    self.case_condition(),
                    self.one(&["10 // s.r", "s.w", "10 // s.n", "10 // u", "10 // (s.w - 5)", "s.r + s.n"])
                ),
            };
            out.push_str(&format!("  {line}\n"));
        }
        out.push_str(&format!("  {}\nend\n", self.one(&["u", "u", "10 // u", "which(s a u)"])));
        out
    }

    /// Functions that go through a tree.
    fn endless_tree(&mut self) -> String {
        let to = |c: &mut Chance| c.one(&["walk", "walk", "other"]).to_string();
        let number = |c: &mut Chance| c.one(&["a", "a", "a - 1", "a + 1", "0"]).to_string();
        let leaf = |c: &mut Chance| {
            let (f, a) = (to(c), number(c));
            match c.below(8) {
                0 => format!("if a > 0 then {f}(Leaf {a}) else 0"),
                1 => format!("{f}(Leaf {a})"),
                _ => "1".into(),
            }
        };
        let node = |c: &mut Chance| {
            let (f, g, a, b) = (to(c), to(c), number(c), number(c));
            match c.below(10) {
                0..=2 => format!("{f}(l {a}) + {g}(r {b})"),
                3 => format!("{f}(Node(r v Leaf) {a})"),
                4 => format!("{f}(Many([l r]) {a})"),
                5 => format!("{f}(t {a})"),
                6 => format!("sum(map([l r] fn(k) = {f}(k {a})))"),
                7 => format!("if v > a then {f}(l v) else {g}(r a)"),
                8 => format!("{f}(Node(Leaf v r) {a})"),
                _ => format!("{f}({} {a})", c.one(&["l", "r", "t.left", "Node(l v l)", "swap(l)"])),
            }
        };
        let many = |c: &mut Chance| {
            let (f, a) = (to(c), number(c));
            match c.below(8) {
                0 | 1 => format!("sum(map(kids fn(k) = {f}(k {a})))"),
                2 => format!("fold(kids 0 fn(p k) = p + {f}(k {a}))"),
                3 => format!("sum(kids fn(k) = {f}(k {a}))"),
                4 => format!("match kids\n      [] -> 0\n      [k ..rest] -> {f}(k {a}) + {}(Many(rest) a)\n    end", to(c)),
                5 => format!("{f}(Many({}) {a})", c.one(&["kids", "drop(kids 1)", "push(kids Leaf)", "[]"])),
                6 => "sum(map(kids all))".into(),
                _ => format!("if len(kids) > 0 then {f}(kids[0] {a}) else 0"),
            }
        };
        let mut out = "type Tree = Leaf | Node(left: Tree value: Int right: Tree) | Many(kids: List(Tree))
fn build(xs: List(Int)) -> Tree = match xs
  [] -> Leaf
  [x ..rest] if x > 0 -> Node(build(rest) x Leaf)
  [x ..rest] if x == 0 -> Node(Leaf x build(rest))
  [_ ..rest] -> Many([Leaf build(rest)])
end
fn swap(t: Tree) -> Tree = match t
  Leaf -> Leaf
  Node(l v r) -> Node(swap(r) v swap(l))
  Many(kids) -> Many(map(kids swap))
end
"
        .to_string();
        let all = self.one(&["all(l) + all(r)", "all(l) + walk(r 1)", "all(l)"]);
        out.push_str(&format!(
            "fn all(t: Tree) -> Int = match t\n  Leaf -> 1\n  Node(l _ r) -> {all}\n  Many(kids) -> sum(map(kids all))\nend\n"
        ));
        for name in ["walk", "other"] {
            let (l, n, m) = (leaf(self), node(self), many(self));
            if self.below(3) == 0 {
                // One definition for each case, in any order.
                let n = n.replace("t.left", "l").replace("(t ", "(Node(l v r) ");
                let mut all = vec![("Leaf", l), ("Node(l v r)", n), ("Many(kids)", m)];
                let first = self.below(3);
                all.rotate_left(first);
                if self.below(4) == 0 {
                    all[2] = ("t", self.one(&["1", "all(t)", "other(t a)", "walk(t a - 1)"]).into());
                }
                for (case, body) in all {
                    let guard = match self.below(8) {
                        0 => " if a > 0".to_string(),
                        1 => format!(" if {}({case} a - 1) > 0", to(self)),
                        _ => String::new(),
                    };
                    out.push_str(&format!("fn {name}({case} a: Int){guard}\n  {body}\nend\n"));
                }
                out.push_str(self.one(&["", &format!("fn {name}(_ _) = 0\n")]));
                continue;
            }
            out.push_str(&format!(
                "fn {name}(t: Tree a: Int) -> Int\n  match t\n    Leaf -> {l}\n    Node(l v r) -> {n}\n    Many(kids) -> {m}\n  end\nend\n"
            ));
        }
        out.push_str("fn f(xs: List(Int) a: Int) = walk(build(take(xs 4)) a)\n");
        out
    }

    // ----- functions that may never end

    /// Two or three functions that call each other.
    fn endless_calls(&mut self) -> String {
        let names = ["f", "g", "h"];
        let count = 2 + self.below(2);
        let mut out = String::new();
        for (i, name) in names.iter().take(count).enumerate() {
            let call = |c: &mut Chance, other: usize| {
                let mut step = |n: &str, m: &str| {
                    let k = c.below(3);
                    let all = [
                        n.to_string(),
                        n.to_string(),
                        format!("{n} - {k}"),
                        format!("{n} - 1"),
                        format!("{n} - 1"),
                        format!("{n} + {k}"),
                        m.to_string(),
                        "a - b".into(),
                    ];
                    all[c.below(8)].clone()
                };
                let (x, y) = (step("a", "b"), step("b", "a"));
                format!("{}(({x}) ({y}))", names[other])
            };
            let next = (i + 1) % count;
            let one = call(self, next);
            out.push_str(&format!("fn {name}(a: Int b: Int)\n"));
            if self.below(3) > 0 || i == 0 {
                let stop = match self.below(3) {
                    0 => self.condition(&["a", "b"], 0),
                    1 => "a <= 0".into(),
                    _ => "a <= 0 or b <= 0".into(),
                };
                out.push_str(&format!("  if {stop} then return 0\n"));
            }
            if self.below(3) == 0 {
                let other = self.below(count);
                let two = call(self, other);
                out.push_str(&format!("  if {} then return {two}\n", self.condition(&["a", "b"], 0)));
            }
            out.push_str(&format!("  {one}\nend\n"));
        }
        out
    }

    fn endless_program(&mut self) -> String {
        let step = |c: &mut Chance, n: &str| {
            let k = c.below(3);
            let more = [format!("{n} - {k}"), format!("{n} + {k}"), format!("{n} // {}", k + 1), format!("{n} % {}", k + 2), n.to_string()];
            match c.below(8) {
                i @ 0..=4 => more[i].clone(),
                5 => "a % b".into(),
                6 => "b - a".into(),
                _ => format!("{n} - 1"),
            }
        };
        let mut out = "fn f(a: Int b: Int)\n".to_string();
        for _ in 0..self.below(2) {
            out.push_str(&format!("  requires {}\n", self.condition(&["a", "b"], 0)));
        }
        let test = if self.below(3) == 0 { self.condition(&["a", "b"], 1) } else { self.condition(&["a", "b"], 0) };
        if self.below(2) == 0 {
            let (x, y) = (step(self, "a"), step(self, "b"));
            out.push_str(&format!("  if {test} then return 0\n"));
            if self.below(3) == 0 {
                let (x, y) = (step(self, "a"), step(self, "b"));
                out.push_str(&format!("  if {} then return f(({x}) ({y}))\n", self.condition(&["a", "b"], 0)));
            }
            out.push_str(&format!("  {}f(({x}) ({y}))\nend\n", self.one(&["", "1 + "])));
        } else {
            out.push_str(&format!("  while {test} do\n"));
            if self.below(3) == 0 {
                out.push_str(&format!("    if {} then {}\n", self.condition(&["a", "b"], 0), self.one(&["break", "continue", "a -= 1"])));
            }
            for n in ["a", "b"] {
                if self.below(3) > 0 {
                    out.push_str(&format!("    {n} = {}\n", step(self, n)));
                }
            }
            out.push_str("  end\n  a\nend\n");
        }
        out
    }

    /// The same, for a list.
    fn endless_list(&mut self) -> String {
        let next = |c: &mut Chance| {
            let k = c.below(3);
            let all =
                [format!("drop(xs {k})"), format!("take(xs {k})"), "filter(xs fn(x) = x > a)".into(), "push(xs a)".into(), "rest".into()];
            all[c.below(5)].clone()
        };
        let guard = self.condition(&["a", "len(xs)"], 0);
        let (one, two) = (next(self), next(self));
        let step = self.one(&["a", "a - 1", "a + 1", "w", "len(rest)"]).to_string();
        match self.below(2) {
            0 => format!("fn f(xs: List(Int) a: Int)\n  match xs\n    [] -> 0\n    [w ..rest] if {guard} -> 1 + f({one} ({step}))\n    [w ..rest] -> f({two} a)\n  end\nend\n"),
            _ => {
                let one = one.replace("rest", "xs[1..len(xs) - 1]").replace("xs[1..len(xs) - 1]", "drop(xs 1)");
                let step = step.replace("len(rest)", "len(xs)").replace('w', "len(xs) - 1");
                format!("fn f(xs: List(Int) a: Int)\n  while {guard} do\n    xs = {one}\n    a = {step}\n  end\n  a\nend\n")
            }
        }
    }
}

/// The code with another name in the place of this one.
fn renamed(code: &str, from: &str, to: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in code.chars().chain(['\n']) {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
        } else {
            out.push_str(if word == from { to } else { &word });
            word.clear();
            out.push(c);
        }
    }
    out.pop();
    out
}

/// Is this program without errors? (Some mix a text and a number.)
fn is_correct(name: &str, code: &str) -> bool {
    let mut driver = rythme::driver::Driver::new();
    driver.quiet = true;
    driver.load_file(&file(name, code)).is_some()
}

/// `//` and `%` for numbers of every sign: what is proved is true, and the
/// simplest facts are proved.
#[test]
fn divisions_of_every_sign() {
    let holds = |n: i64, is: &str, limit: i64| match is {
        "<=" => n <= limit,
        ">=" => n >= limit,
        "!=" => n != limit,
        _ => unreachable!(),
    };
    let numbers = || (-13..14i64).filter(|n| *n != 0);
    let (mut proved, mut left) = (0, Vec::new());
    for (when_a, a_is, a_limit) in [("a >= 0", ">=", 0), ("a <= 0", "<=", 0), ("a != 0", "!=", 0)] {
        for (when_b, b_is, b_limit) in [("b >= 1", ">=", 1), ("b <= 0 - 1", "<=", -1), ("b <= 0 - 4", "<=", -4), ("b != 0", "!=", 0)] {
            let mut code = String::new();
            let mut claims = Vec::new();
            for op in ["//", "%"] {
                for is in ["<=", ">=", "!="] {
                    for limit in ["0", "b", "a", "b + 1", "b - 1", "0 - b"] {
                        code.push_str(&format!("fn f{}(a: Int b: Int) -> Int\n  requires {when_a}\n  requires {when_b}\n  ensures result {is} {limit}\n  a {op} b\nend\n", claims.len()));
                        claims.push((op, is, limit));
                    }
                }
            }
            let json = Json::parse(&rythme::verify::json_of(&file("signs.ry", &code))).unwrap();
            let words: Vec<&str> = json
                .get("promises")
                .as_array()
                .iter()
                .filter(|p| p.get("kind").as_str() == Some("ensures"))
                .map(|p| p.get("status").as_str().unwrap())
                .collect();
            assert_eq!(words.len(), claims.len());
            for (word, (op, is, limit)) in words.iter().zip(claims) {
                let wrong = numbers().flat_map(|a| numbers().map(move |b| (a, b))).chain(numbers().map(|b| (0, b))).find(|&(a, b)| {
                    let (mut q, mut r) = (a / b, a % b);
                    if r != 0 && (r < 0) != (b < 0) {
                        (q, r) = (q - 1, r + b);
                    }
                    let limit = match limit {
                        "0" => 0,
                        "a" => a,
                        "b" => b,
                        "b + 1" => b + 1,
                        "b - 1" => b - 1,
                        _ => -b,
                    };
                    holds(a, a_is, a_limit) && holds(b, b_is, b_limit) && !holds(if op == "//" { q } else { r }, is, limit)
                });
                let what = format!("{when_a}, {when_b}: a {op} b {is} {limit}");
                match (*word, wrong) {
                    ("PROVED", Some((a, b))) => panic!("{what} is not true for {a} and {b}"),
                    ("PROVED", None) => proved += 1,
                    (_, None) => left.push(what),
                    _ => {}
                }
            }
        }
    }
    println!("{proved} proved; true, and not proved: {left:#?}");
    assert!(proved > 60, "{proved} proved");
}

/// How many programs a test tries, and the first number of their choice.
fn chosen(seed: u64) -> (usize, Chance) {
    let given = |name| std::env::var(name).ok().and_then(|n| n.parse::<u64>().ok());
    (given("RYTHME_VERIFY_PROGRAMS").unwrap_or(40) as usize, Chance(given("RYTHME_VERIFY_SEED").unwrap_or(0) + seed))
}

/// What is `PROVED` of `f` in this program is true for all these arguments:
/// how many places are proved, how many runs stopped at a promise, and
/// whether `f` is said to end each time.
fn tried(name: &str, code: &str, all: &[Vec<rythme::value::Value>]) -> (usize, usize, bool) {
    let path = file(name, code);
    let text = rythme::verify::json_of(&path);
    let json = Json::parse(&text).unwrap_or_else(|_| panic!("{code}\n{text}"));
    let Json::Arr(promises) = json.get("promises") else { panic!("{text}") };
    // The words of each place: a line and a column.
    let mut words: HashMap<(i64, i64), Vec<&str>> = HashMap::new();
    let mut contracts = words.clone();
    let (mut proved, mut stopped) = (0, 0);
    for p in promises {
        let at = (p.get("at").get("line").as_i64().unwrap(), p.get("at").get("column").as_i64().unwrap());
        words.entry(at).or_default().push(p.get("status").as_str().unwrap());
        if !matches!(p.get("kind").as_str(), Some("division" | "index" | "unwrap")) {
            contracts.entry(at).or_default().push(p.get("status").as_str().unwrap());
        }
        proved += usize::from(p.get("status").as_str() == Some("PROVED"));
    }
    let ends = json.get("files").as_array()[0].get("termination").as_str() == Some("PROVED");
    let mut driver = rythme::driver::Driver::new();
    driver.quiet = true;
    let module = driver.load_file(&path).unwrap_or_else(|| panic!("{code}"));
    driver.definitions(&module);
    let f = driver.interp.globals.get(&rythme::symbol::Sym::new("f")).cloned().unwrap();
    let mut goes_on = 0;
    for args in all {
        // (Those that go on take long: a few are enough.)
        if goes_on == 5 {
            break;
        }
        driver.interp.set_step_limit(20_000);
        let shown: Vec<String> = args.iter().map(|v| v.repr()).collect();
        let Err(d) = driver.interp.call(f.clone(), args.clone(), rythme::source::Span::default()) else { continue };
        let endless = driver.interp.out_of_steps() || d.code == "E014";
        // (A `for` always ends, but may be too long to wait for.)
        assert!(!(ends && endless) || code.contains("  for "), "f({}) goes on\n{code}", shown.join(" "));
        if endless {
            stopped += 1;
            goes_on += 1;
        }
        let Some(span) = d.span.filter(|s| matches!(d.code, "E029" | "E008" | "E007" | "E010" | "E013") && s.end > 0) else { continue };
        if d.message.contains("has no field") {
            continue;
        }
        stopped += 1;
        let source = rythme::source::get(span.file).unwrap();
        let (line, column) = source.line_col(span.start as usize);
        // (E008 shows the operator or the whole division: the line is enough.
        // For E029 in `map(xs half)` or `fn twice(g n) = g(g(n))`, the place is
        // where the function is given.)
        let found: Vec<&str> = match d.code {
            "E029" => contracts.get(&(line as i64, column as i64)).cloned().unwrap_or_default(),
            _ => words.iter().filter(|((l, _), _)| *l == line as i64).flat_map(|(_, w)| w.clone()).collect(),
        };
        let given: Vec<&str> = match found.is_empty() && d.code == "E029" {
            true => promises.iter().filter(|p| d.message.contains(&format!("`{}`", p.get("text").as_str().unwrap()))).collect(),
            false => Vec::new(),
        }
        .iter()
        .filter_map(|p| p.get("status").as_str())
        .collect();
        let what = format!("f({}) stops: {} at {line}:{column}\n{code}\n{text}", shown.join(" "), d.message);
        assert!(found.iter().chain(&given).any(|w| *w != "PROVED"), "{what}");
    }
    (proved, stopped, ends)
}

fn int(n: i64) -> rythme::value::Value {
    rythme::value::Value::Int(n)
}

fn pairs() -> Vec<Vec<rythme::value::Value>> {
    (-6..7).flat_map(|a| (-6..7).map(move |b| vec![int(a), int(b)])).collect()
}

/// Some lists, each with some numbers.
fn lists() -> Vec<Vec<rythme::value::Value>> {
    let mut chance = Chance(7);
    let mut all: Vec<Vec<i64>> = vec![vec![], vec![0], vec![1], vec![-1], vec![2, 1], vec![1, 1, 1], vec![-3, 0, 4]];
    all.extend((0..12).map(|i| (0..1 + i % 6).map(|_| chance.below(9) as i64 - 4).collect()));
    let with = |xs: &Vec<i64>, a: i64| vec![rythme::value::Value::list(xs.iter().map(|n| int(*n)).collect()), int(a)];
    all.iter().flat_map(|xs| (-3..5).map(move |a| with(xs, a))).collect()
}

/// What is `PROVED` of random functions is true for every value tried.
fn proved_is_never_false(seed: u64) {
    let (count, mut chance) = chosen(seed);
    let (mut proved, mut stopped) = (0, 0);
    let all = pairs();
    for _ in 0..count {
        let (p, s, _) = tried(&format!("random{seed}.ry"), &chance.program(), &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped");
    assert!(proved > count / 2 && stopped > count, "{proved} proved, {stopped} stopped");
}

#[test]
fn proved_of_lists_is_never_false() {
    let (count, mut chance) = chosen(4);
    let (mut proved, mut stopped) = (0, 0);
    let all = lists();
    for i in 0..5 * count {
        let code = if i % 5 == 0 { chance.list_program() } else { chance.short_list_program() };
        let (p, s, _) = tried("random_lists.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped");
    assert!(proved > count / 2 && stopped > count, "{proved} proved, {stopped} stopped");
}

/// Records, dictionaries and numbers.
fn parts() -> Vec<Vec<rythme::value::Value>> {
    use rythme::value::{Record, Value};
    let record = |x: i64, y: i64| {
        let mut r = Record::default();
        r.set("x".into(), int(x));
        r.set("y".into(), int(y));
        Value::Record(std::rc::Rc::new(r))
    };
    let dicts: [&[(i64, i64)]; 7] =
        [&[], &[(0, 0)], &[(1, 3)], &[(0, 1), (1, -1)], &[(-1, 2), (2, 0), (3, 1)], &[(0, 4), (1, 1), (2, 2)], &[(5, 5)]];
    let dict = |ps: &[(i64, i64)]| Value::dict(ps.iter().map(|(k, v)| (int(*k), int(*v))).collect());
    let mut out = Vec::new();
    for (x, y) in [(0, 0), (1, 0), (0, 1), (-1, 2), (2, 2), (3, -2)] {
        for d in dicts {
            out.extend((-1..4).map(|a| vec![record(x, y), dict(d), int(a)]));
        }
    }
    out
}

#[test]
fn proved_of_parts_is_never_false() {
    let (count, mut chance) = chosen(6);
    let (mut proved, mut stopped) = (0, 0);
    let all = parts();
    for i in 0..6 * count {
        let code = if i % 6 == 0 { chance.part_program() } else { chance.short_part_program() };
        let (p, s, _) = tried("random_parts.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped");
    assert!(proved > count && stopped > count, "{proved} proved, {stopped} stopped");
}

/// Texts whose characters, letters and lines do not count the same.
fn texts() -> Vec<Vec<rythme::value::Value>> {
    let all = ["", "a", "ab", "ba,b", "é", "e\u{301}", "\r\n", " a ", "ß", "İb", "12", "-3", "👩\u{200d}👧", "🇫🇷", "aab b", "ab\nab"];
    all.iter().flat_map(|t| (-2..4).map(move |a| vec![rythme::value::Value::Text((*t).into()), int(a)])).collect()
}

#[test]
fn proved_of_texts_is_never_false() {
    let (count, mut chance) = chosen(9);
    let (mut proved, mut stopped, mut refused) = (0, 0, 0);
    let all = texts();
    for _ in 0..5 * count {
        let code = chance.text_program();
        if !is_correct("random_texts.ry", &code) {
            refused += 1;
            continue;
        }
        let (p, s, _) = tried("random_texts.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped, {refused} refused");
    assert!(proved > count && stopped > count && refused < 2 * count, "{proved} proved, {stopped} stopped");
}

/// An Option, a list and a number.
fn options() -> Vec<Vec<rythme::value::Value>> {
    let it = rythme::driver::Driver::new().interp;
    let lists: [&[i64]; 7] = [&[], &[0], &[1], &[2, 1], &[-1, 3], &[1, 1, 0], &[-2, -1]];
    let mut out = Vec::new();
    for o in [None, Some(0), Some(1), Some(-1), Some(2)] {
        for xs in lists {
            let xs = rythme::value::Value::list(xs.iter().map(|n| int(*n)).collect());
            out.extend((-1..3).map(|a| vec![it.option(o.map(int)), xs.clone(), int(a)]));
        }
    }
    out
}

#[test]
fn proved_of_options_is_never_false() {
    let (count, mut chance) = chosen(10);
    let (mut proved, mut stopped, mut refused) = (0, 0, 0);
    let all = options();
    for _ in 0..5 * count {
        let code = chance.option_program();
        if !is_correct("random_options.ry", &code) {
            refused += 1;
            continue;
        }
        let (p, s, _) = tried("random_options.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped, {refused} refused");
    assert!(proved > count && stopped > count && refused < 2 * count, "{proved} proved, {stopped} stopped");
}

#[test]
fn proved_of_cases_is_never_false() {
    let (count, mut chance) = chosen(11);
    let (mut proved, mut stopped, mut refused) = (0, 0, 0);
    let all = lists();
    for _ in 0..3 * count {
        let code = chance.case_program();
        if !is_correct("random_cases.ry", &code) {
            refused += 1;
            continue;
        }
        let (p, s, _) = tried("random_cases.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped, {refused} refused");
    assert!(proved > count && stopped > count && refused < count, "{proved} proved, {stopped} stopped, {refused} refused");
}

#[test]
fn what_ends_in_trees_is_never_false() {
    std::thread::Builder::new().stack_size(256 << 20).spawn(try_what_ends_in_trees).unwrap().join().unwrap();
}

fn try_what_ends_in_trees() {
    let (count, mut chance) = chosen(12);
    let (mut proved, mut endless, mut refused) = (0, 0, 0);
    let all = lists();
    for _ in 0..4 * count {
        let code = chance.endless_tree();
        if !is_correct("trees.ry", &code) {
            refused += 1;
            continue;
        }
        let (_, stopped, ends) = tried("trees.ry", &code, &all);
        proved += usize::from(ends);
        endless += usize::from(!ends && stopped > 0);
    }
    println!("{proved} end, {endless} do not, {refused} refused");
    assert!(proved > count / 3 && endless > count / 2 && refused < count, "{proved} end, {endless} do not, {refused} refused");
}

#[test]
fn what_ends_together_is_never_false() {
    std::thread::Builder::new().stack_size(256 << 20).spawn(try_what_ends_together).unwrap().join().unwrap();
}

fn try_what_ends_together() {
    let (count, mut chance) = chosen(8);
    let (mut proved, mut endless) = (0, 0);
    let numbers = pairs();
    for _ in 0..5 * count {
        let (_, stopped, ends) = tried("together.ry", &chance.endless_calls(), &numbers);
        proved += usize::from(ends);
        endless += usize::from(!ends && stopped > 0);
    }
    println!("{proved} end, {endless} do not");
    assert!(proved > count / 3 && endless > count, "{proved} end, {endless} do not");
}

#[test]
fn what_ends_is_never_false() {
    // (Calls that never end need more room than the thread of a test has.)
    std::thread::Builder::new().stack_size(256 << 20).spawn(try_what_ends).unwrap().join().unwrap();
}

fn try_what_ends() {
    let (count, mut chance) = chosen(5);
    let (mut proved, mut endless) = (0, 0);
    let (numbers, xs) = (pairs(), lists());
    for i in 0..4 * count {
        let (_, stopped, ends) =
            if i % 3 == 0 { tried("ends.ry", &chance.endless_list(), &xs) } else { tried("ends.ry", &chance.endless_program(), &numbers) };
        proved += usize::from(ends);
        endless += usize::from(!ends && stopped > 0);
    }
    println!("{proved} end, {endless} do not");
    assert!(proved > count / 3 && endless > count, "{proved} end, {endless} do not");
}

#[test]
fn proved_is_never_false_1() {
    proved_is_never_false(1);
}

#[test]
fn proved_is_never_false_2() {
    proved_is_never_false(2);
}

#[test]
fn proved_is_never_false_3() {
    proved_is_never_false(3);
}

/// Each function, and the status of its first place that is not a `requires`.
#[track_caller]
fn each(name: &str, expected: &str, functions: &[&str]) {
    for f in functions {
        let (found, _) = lines(name, f);
        let left: Vec<&String> = found.iter().filter(|l| !l.contains(" requires ") && !l.ends_with(expected)).collect();
        let some = found.iter().any(|l| !l.contains(" requires "));
        assert!(some && if expected == "PROVED" { left.is_empty() } else { !left.is_empty() }, "{found:?}\n{f}");
    }
}

/// No `invariant` is written: the loop keeps something, that is found.
#[test]
fn what_a_loop_keeps() {
    let xs = "fn f(xs: List(Int) n: Int)";
    let all = [
        // Numbers that only grow, or that are counted.
        "  ensures result >= 0 and result <= len(xs)\n  k = 0\n  for x in xs do\n    if x == n then k += 1\n  end\n  k\n",
        "  requires n >= 0\n  ensures result == n\n  i = 0\n  while i < n do i += 1\n  i\n",
        "  ensures result >= 1\n  p = 1\n  for i in 2..n do p *= i\n  p\n",
        "  t = 0\n  for i in 1..n do t += i\n  10 // (t + 1)\n",
        "  ensures result == 2 * len(xs)\n  k = 0\n  for _ in xs do k += 1\n  k + len(xs)\n",
        // What one loses, the other one gets.
        "  requires n >= 0\n  ensures result == n + len(xs)\n  b = len(xs)\n  while n > 0 do\n    n -= 1\n    b += 1\n  end\n  b\n",
        // Two ends that come closer.
        "  low = 0\n  high = len(xs) - 1\n  while low <= high do\n    mid = (low + high) // 2\n    if xs[mid] < n then low = mid + 1 else high = mid - 1\n  end\n  low\n",
        // Lists: how long they are, and what is in them.
        "  ensures len(result) == len(xs)\n  out = []\n  for x in xs do out = push(out x * 2)\n  out\n",
        "  ensures len(result) == len(xs)\n  out = []\n  i = len(xs) - 1\n  while i >= 0 do\n    out = push(out xs[i])\n    i -= 1\n  end\n  out\n",
        "  ensures len(result) <= len(xs) and all(result fn(x) = x > 0)\n  out = []\n  for x in xs do\n    if x > 0 then out = push(out x)\n  end\n  out\n",
        "  ensures all(result fn(x) = x % 2 == 0)\n  out = []\n  for i in 1..n do out = push(out i * 2)\n  out\n",
        // The places of a list, one loop in another.
        "  ensures len(result) == len(xs)\n  for i in 0..len(xs) - 1 do\n    for j in 0..len(xs) - 2 do\n      if xs[j] > xs[j + 1] then\n        t = xs[j]\n        xs[j] = xs[j + 1]\n        xs[j + 1] = t\n      end\n    end\n  end\n  xs\n",
        // A field of a record.
        "  p = {yes: 0 no: 0}\n  for x in xs do\n    if x > 0 then p.yes += 1 else p.no += 1\n  end\n  10 // (p.yes + p.no + 1)\n",
        // A way out of the loop.
        "  ensures result >= -1 and result < len(xs)\n  i = 0\n  for x in xs do\n    if x == n then return i\n    i += 1\n  end\n  -1\n",
        "  ensures result >= 0\n  i = 0\n  while true do\n    if i > n then break\n    i += 2\n  end\n  i\n",
    ];
    let whole: Vec<String> = all.iter().map(|body| format!("{xs}\n{body}end\n")).collect();
    each("keeps.ry", "PROVED", &whole.iter().map(|s| &s[..]).collect::<Vec<_>>());
}

/// The same, where it is not kept.
#[test]
fn what_a_loop_does_not_keep() {
    let xs = "fn f(xs: List(Int) n: Int)";
    let all = [
        // (`3..9` gives them in order, one by one.)
        "  ensures result == 0\n  c = 0\n  bad = 0\n  for i in 1..n do\n    if i == c + 1 and c > 0 then bad = 1\n    c += 1\n  end\n  bad\n",
        "  ensures result < len(xs)\n  k = 0\n  for x in xs do k += 1\n  k\n",
        "  ensures result >= 1\n  p = 1\n  for i in 0..n do p *= i\n  p\n",
        "  ensures result == n\n  i = 0\n  while i < n do i += 1\n  i\n",
        "  requires n >= 0\n  ensures result == n\n  i = 0\n  while i < n do i += 2\n  i\n",
        "  ensures len(result) == len(xs)\n  out = []\n  for x in xs do\n    if x == n then continue\n    out = push(out x)\n  end\n  out\n",
        "  ensures all(result fn(x) = x > 0)\n  out = []\n  for x in xs do\n    if x >= 0 then out = push(out x)\n  end\n  out\n",
        // To compute the condition says something: only when it is computed.
        "  requires n >= 0\n  k = 0\n  while k < 5 and xs[n] > k do k += 1\n  k\n",
        "  k = 0\n  while 10 // (n - 1) > k do k += 1\n  k\n",
        "  ensures result <= len(xs)\n  i = 0\n  while i < 9 and (if i < len(xs) then 1 else xs[i]) > 0 do i += 2\n  i\n",
        "  ensures all(result fn(x) = 10 // (x - 1) > -100)\n  out = []\n  for x in xs do out = push(out x)\n  for y in out do _ = 10 // (y - 1)\n  out\n",
    ];
    for body in all {
        let f = format!("{xs}\n{body}end\n");
        let (found, _) = lines("lost.ry", &f);
        assert!(found.iter().all(|l| !l.ends_with("PROVED")), "{found:?}\n{f}");
    }
    // (Nothing computed the promise before the second `for`.)
    let f = format!(
        "{xs}\n  ensures all(result fn(x) = 10 // (x - 1) % 2 < 2)\n  out = []\n  \
         for x in xs do out = push(out x)\n  for y in out do _ = 10 // (y - 1)\n  out\nend\n"
    );
    let (found, _) = lines("lost.ry", &f);
    assert!(found.contains(&"5 division CHECKED".to_string()), "{found:?}\n{f}");
}

#[test]
fn decimal_numbers() {
    each(
        "decimals.ry",
        "PROVED",
        &[
            "fn f(w: Float h: Float) -> Float\n  requires w >= 0.0 and h >= 0.0\n  ensures result >= 0.0\n  w * h\nend\n",
            "fn f(p: Float r: Float) -> Float\n  requires p >= 0.0 and r >= 0.0 and r <= 1.0\n  ensures result >= 0.0 and result <= p\n  p * (1.0 - r)\nend\n",
            "fn f(a: Float b: Float) = if b > 0.0 then a / b else 0.0\n",
            "fn f(a: Float b: Float) = if b == 0.0 then 0.0 else a / b\n",
            "fn f(x: Float) = 1 / (x * x + 1.0) + 1 / (abs(x) + 0.5) + 1 / (1.0 + exp(-x))\n",
            "fn f(x: Float) = match x\n  0.0 -> 0.0\n  y -> 1 / y\nend\n",
            "fn f(a: Float b: Float) -> Float\n  ensures result >= 0.0\n  sqrt(a * a + b * b)\nend\n",
            "fn f(x: Float low: Float high: Float) -> Float\n  requires low <= high\n  ensures result >= low and result <= high\n  if x < low then return low\n  if x > high then high else x\nend\n",
            "fn f(x: Float) -> Float\n  ensures result >= 0 and result <= 1\n  min(max(x 0.0) 1.0)\nend\n",
            "fn f(x: Float) -> Float\n  ensures result >= 0.0 and result <= 1.0\n  constrain(x 0.0 1.0)\nend\n",
            "fn f(a: Float b: Float) -> Float\n  requires a < b\n  ensures result > 0.0\n  b - a\nend\n",
            "fn f(a: Int b: Int) -> Float\n  requires a >= 0 and b > 0\n  ensures result >= 0.0\n  100.0 * a / b\nend\n",
            "fn f(x: Float) -> Float\n  ensures result >= 0.0 and result <= 2.5\n  x % 2.5\nend\n",
            // To whole numbers.
            "fn f() -> Int\n  ensures result >= 1 and result <= 6\n  floor(random() * 6) + 1\nend\n",
            "fn f(xs: List(Int))\n  requires len(xs) > 0\n  xs[floor(random() * len(xs))]\nend\n",
            "fn f(x: Float) -> Int\n  requires x > 1.0 and x < 5.0\n  ensures result >= 2 and result <= 5\n  ceil(x)\nend\n",
            // In lists and in loops.
            "fn f(xs: List(Float)) = if len(xs) == 0 then 0.0 else sum(xs) / len(xs)\n",
            "fn f(xs: List(Float)) -> Float\n  requires all(xs fn(x) = x >= 0.0)\n  ensures result >= 0.0\n  sum(xs)\nend\n",
            "fn f(xs: List(Float))\n  requires all(xs fn(x) = x >= 0.0)\n  ensures result >= 0\n  t = 0\n  for x in xs do t += x\n  t\nend\n",
            "fn f(xs: List(Float)) -> Float\n  requires len(xs) > 0\n  ensures result >= 0.0\n  low = xs[0]\n  high = xs[0]\n  for x in xs do\n    low = min(low x)\n    high = max(high x)\n  end\n  high - low\nend\n",
            "fn f(x: Float) -> Float\n  requires x >= 1.0\n  ensures result >= x\n  y = x\n  for _ in 1..10 do y *= 1.05\n  y\nend\n",
            "fn f(x: Float) -> Float\n  ensures result < 100.0\n  while x >= 100.0 do x /= 2.0\n  x\nend\n",
            "fn f(p: {x: Float}) -> Float\n  requires p.x > 0.0\n  ensures result > 0.0\n  p.x + 1\nend\n",
        ],
    );
}

/// The numbers of the machine are not those of mathematics.
/// A long list of values that are not all numbers.
#[test]
fn a_long_list_of_all_kinds() {
    let many = "\"a\" 1 () ".repeat(15);
    let (found, _) = lines("many.ry", &format!("xs = [{many}]\nfor x in xs do print(x)\nprint(xs[44])\n"));
    assert!(found.len() == 1 && found[0].ends_with("PROVED"), "{found:?}");
}

#[test]
fn what_decimal_numbers_do_not_keep() {
    let not = |f: &str| {
        let (found, _) = lines("rounded.ry", f);
        let first = found.iter().find(|l| !l.contains(" requires ")).unwrap();
        assert!(!first.ends_with("PROVED"), "{found:?}\n{f}");
    };
    for (when, promise, body) in [
        // Too small, too large, or lost in the rounding.
        ("a > 0.0 and b > 0.0", "result > 0.0", "a * b"),
        ("a > 0.0 and b > 0.0", "result > 0.0", "a / b"),
        ("b > 0.0", "result > a", "a + b"),
        ("b > 0.0", "result < a", "a - b"),
        ("a > 0.0", "result == a", "a / 3.0 * 3.0"),
        ("a > 0.0", "result < 1.0", "(0.0 - a) % 1.0"),
        ("a >= 0.0 and a < 1.0", "result < 1.0", "a + 0.5"),
        // `nan` is not itself.
        ("a >= 0.0", "result == result", "a - a"),
        ("a >= 0.0", "result == a", "a * 1.0"),
        ("a > 0.0", "result == 2.5", "1.5"),
        ("a > 0.0", "result != 2.5", "2.5"),
        // The other sign.
        ("a < 0.0", "result >= 0.0", "a * b"),
        ("a <= 1.0", "result <= a", "a * a"),
        ("a > 0.0", "result >= 0.0", "-a"),
        ("b >= 0.0", "result >= 0.0", "a ** 3.0"),
        ("a >= 0.0", "result >= 0.0", "a - b"),
        ("a <= 5.0", "result >= -5.0", "a"),
    ] {
        not(&format!("fn f(a: Float b: Float) -> Float\n  requires {when}\n  ensures {promise}\n  {body}\nend\n"));
    }
    not("fn f(x: Float) = 1 / x\n");
    not("fn f(x: Float) = if x >= 0.0 then 1 / x else 0.0\n");
    not("fn f(x: Float) = 1 / (x + 1.0)\n");
    not("fn f(xs: List(Float)) = sum(xs) / len(xs)\n");
    not("fn f(x: Float) -> Int\n  requires x < 5.0\n  ensures result <= 4\n  round(x)\nend\n");
    not("fn f(xs: List(Int)) = xs[floor(random() * len(xs))]\n");
    not("fn f(a: Float) -> Float\n  requires a < 0.0\n  ensures result >= 0.0\n  sum([1.0 a])\nend\n");
    // (What is true of the first element is not when it is not there.)
    let f = "fn need(a: Float b: Float)\n  requires b > a\n  a\nend\nfn f(xs: List(Float) a: Float b: Float)\n  \
             ys = [b 1.0 2.0 3.0] + [4.0 5.0 6.0 7.0] + [8.0 9.0]\n  zs = filter(ys fn(x) = x > a)\n  for z in zs do need(a b)\nend\n";
    let (found, _) = lines("first.ry", f);
    assert!(!found.contains(&"8 requires PROVED".to_string()), "{found:?}");
    not("fn f(xs: List(Int))\n  requires len(xs) > 0\n  xs[round(random() * len(xs))]\nend\n");
    // A whole number may be too large for the decimal ones.
    not("fn f(n: Int) -> Float\n  ensures result >= n\n  n + 0.0\nend\n");
    not("fn f(n: Int) -> Int\n  ensures result <= n\n  floor(n + 0.0)\nend\n");
    // (Two whole numbers: nothing is rounded.)
    not("fn f(n: Int m: Int)\n  ensures result <= 9007199254740992.0\n  a = max(n 0.5)\n  b = max(m 0.5)\n  if a <= 9007199254740992.0 and b <= 1.0 then a + b else 0.0\nend\n");
    not("fn f(n: Int) -> Int\n  ensures result >= n\n  floor(n + 0.0)\nend\n");
}

/// Decimal numbers of every kind, large whole ones, and lists.
fn decimals() -> Vec<Vec<rythme::value::Value>> {
    use rythme::value::Value;
    let numbers = [
        0.0,
        -0.0,
        1.0,
        -1.0,
        0.5,
        -2.5,
        3.7,
        0.1,
        5e-324,
        -5e-324,
        1e-200,
        1e200,
        -1e200,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        9007199254740992.0,
    ];
    let whole = [0, 1, -1, 2, 3, 7, -7, 9007199254740993, -9007199254740993, i64::MAX];
    let all: [&[f64]; 8] =
        [&[], &[1.0], &[0.0, -1.0], &[1e308, 1e308], &[0.5, 0.25, 3.0], &[f64::INFINITY, f64::NEG_INFINITY], &[-2.0, -0.5], &[f64::NAN]];
    let mut chance = Chance(3);
    let mut one = || {
        let mut x = || Value::Float(numbers[chance.below(numbers.len())]);
        let (x, y) = (x(), x());
        let xs = all[chance.below(all.len())].iter().map(|x| Value::Float(*x)).collect();
        vec![x, y, int(whole[chance.below(whole.len())]), Value::list(xs)]
    };
    (0..150).map(|_| one()).collect()
}

#[test]
fn proved_of_decimals_is_never_false() {
    let (count, mut chance) = chosen(21);
    let (mut proved, mut stopped, mut refused) = (0, 0, 0);
    let all = decimals();
    for _ in 0..5 * count {
        let code = chance.decimal_program();
        if !is_correct("random_decimals.ry", &code) {
            refused += 1;
            continue;
        }
        let (p, s, _) = tried("random_decimals.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped, {refused} refused");
    assert!(proved > count && stopped > count && refused < 2 * count, "{proved} proved, {stopped} stopped, {refused} refused");
}

/// Loops with no `invariant`.
#[test]
fn proved_of_loops_is_never_false() {
    let (count, mut chance) = chosen(22);
    let (mut proved, mut stopped, mut refused) = (0, 0, 0);
    let all = lists();
    for _ in 0..2 * count {
        let code = chance.loop_program();
        if !is_correct("random_loops.ry", &code) {
            refused += 1;
            continue;
        }
        let (p, s, _) = tried("random_loops.ry", &code, &all);
        (proved, stopped) = (proved + p, stopped + s);
    }
    println!("{proved} proved, {stopped} stopped, {refused} refused");
    assert!(proved > count && stopped > count && refused < count, "{proved} proved, {stopped} stopped, {refused} refused");
}

impl Chance {
    fn decimal(&mut self, names: &[&str], depth: usize) -> String {
        let choice = self.below(if depth == 0 { 5 } else { 21 });
        if choice < 4 {
            return self.one(names).to_string();
        } else if choice == 4 {
            return self.one(&["0.0", "1.0", "0.5", "2.0", "(-1.0)", "0.1", "100.0", "3", "1", "0", "1e200"]).to_string();
        }
        let x = self.decimal(names, depth - 1);
        match choice {
            5..=8 => format!("({x} {} {})", self.one(&["+", "-"]), self.decimal(names, depth - 1)),
            9 | 10 => format!("({x} * {})", self.decimal(names, depth - 1)),
            11 => format!("({x} * {x})"),
            12 => format!("({x} {} {})", self.one(&["/", "%", "//"]), self.one(&["2", "0.5", "-4.0", "2.5"])),
            13 => format!("({x} {} {})", self.one(&["/", "%", "//"]), self.decimal(names, depth - 1)),
            14 => format!("{}({x})", self.one(&["abs", "-", "float", "exp", "floor", "ceil", "round", "int"])),
            15 => format!("{}({x} {})", self.one(&["max", "min"]), self.decimal(names, depth - 1)),
            16 => format!("sqrt(abs({x}))"),
            17 => format!("({x} ** {})", self.one(&["2", "2.0", "3", "4"])),
            18 => format!("constrain({x} {} {})", self.one(&["0.0", "0", "-1.0"]), self.one(&["1.0", "5"])),
            19 => self.one(&["sum(xs)", "len(xs)", "floor(random() * 6)", "random()"]).to_string(),
            _ => format!("(if {} then {x} else {})", self.compared(names, 0), self.decimal(names, depth - 1)),
        }
    }

    fn compared(&mut self, names: &[&str], depth: usize) -> String {
        let op = self.one(&["<", "<=", ">", ">=", "<", "<=", ">", ">=", "==", "!="]);
        let one = format!("{} {op} {}", self.decimal(names, depth), self.decimal(names, 0));
        match self.below(4) {
            0 => format!(
                "{one} {} {} {} {}",
                self.one(&["and", "or"]),
                self.decimal(names, 0),
                self.one(&["<", ">=", "!="]),
                self.one(names)
            ),
            _ => one,
        }
    }

    fn decimal_lines(&mut self, names: &[&str], margin: &str, depth: usize, out: &mut String) {
        for _ in 0..1 + self.below(3) {
            let (name, deep) = (self.one(&["u", "v"]), format!("{margin}  "));
            match self.below(if depth == 0 { 6 } else { 10 }) {
                0..=2 => out.push_str(&format!("{margin}{name} = {}\n", self.decimal(names, 2))),
                3 | 4 => out.push_str(&format!("{margin}{name} {} {}\n", self.one(&["+=", "-=", "*="]), self.decimal(names, 1))),
                5 => out.push_str(&format!("{margin}if {} then return {}\n", self.compared(names, 1), self.decimal(names, 1))),
                6 | 7 => {
                    out.push_str(&format!("{margin}if {} then\n", self.compared(names, 1)));
                    self.decimal_lines(names, &deep, depth - 1, out);
                    out.push_str(&format!("{margin}end\n"));
                }
                _ => {
                    out.push_str(&format!("{margin}for i in {} do\n", self.one(&["xs", "1..3"])));
                    let inside: Vec<&str> = names.iter().copied().chain(["i"]).collect();
                    self.decimal_lines(&inside, &deep, depth - 1, out);
                    out.push_str(&format!("{margin}end\n"));
                }
            }
        }
    }

    fn decimal_program(&mut self) -> String {
        let mut out = "fn f(x: Float y: Float n: Int xs: List(Float))\n".to_string();
        for _ in 0..self.below(3) {
            let known = ["x >= 0.0", "x > 0.0", "y >= 1.0", "y < 0.0", "x <= y", "y >= 0.0 and y <= 1.0", "n > 0"];
            let more = ["all(xs fn(z) = z >= 0.0)", "all(xs fn(z) = z < 0.0)", "abs(x) < 1000.0", "n >= 0"];
            out.push_str(&format!("  requires {}\n", self.one(&[&known[..], &more[..]].concat())));
        }
        for _ in 0..3 {
            let op = self.one(&["<", "<=", ">", ">="]);
            out.push_str(&match self.below(8) {
                0 => "  ensures result >= x or result >= y\n".to_string(),
                1 => format!("  ensures {}\n", self.one(&["result != 0.0", "result == x", "result == result", "abs(result) >= abs(x)"])),
                _ => format!("  ensures result {op} {}\n", self.one(&["0.0", "0.0", "1.0", "x", "y", "0", "1", "n"])),
            });
        }
        let names = ["x", "y", "n", "u", "v"];
        out.push_str(&format!("  u = {}\n  v = {}\n", self.decimal(&names[..3], 1), self.decimal(&names[..3], 1)));
        self.decimal_lines(&names, "  ", 2, &mut out);
        let (last, divisor) = (self.decimal(&names, 1), self.decimal(&names, 1));
        out + &format!("  _ = 1 / {divisor}\n  {last}\nend\n")
    }

    fn loop_number(&mut self, names: &[&str], depth: usize) -> String {
        match self.below(if depth == 0 { 7 } else { 13 }) {
            0..=3 => self.one(names).to_string(),
            4 | 5 => self.one(&["0", "0", "1", "1", "2", "3", "(-1)"]).to_string(),
            6 => self.one(&["len(xs)", "len(out)"]).to_string(),
            7..=9 => format!("({} {} {})", self.loop_number(names, depth - 1), self.one(&["+", "-"]), self.loop_number(names, depth - 1)),
            10 => format!("{} * {}", self.loop_number(names, 0), self.one(&["2", "a", "(-1)"])),
            11 => format!("{} {} {}", self.loop_number(names, 0), self.one(&["//", "%"]), self.one(&["2", "3", "a"])),
            _ => format!("xs[{}]", self.loop_number(names, 0)),
        }
    }

    fn loop_condition(&mut self, names: &[&str]) -> String {
        let op = self.one(&["<", "<=", ">", ">=", "==", "!="]);
        let one = format!("{} {op} {}", self.loop_number(names, 1), self.loop_number(names, 0));
        match self.below(4) {
            0 => format!("{one} {} {} < {}", self.one(&["and", "or"]), self.loop_number(names, 1), self.loop_number(names, 0)),
            _ => one,
        }
    }

    fn a_loop(&mut self, names: &[&str], margin: &str, depth: usize, out: &mut String) {
        let deep = format!("{margin}  ");
        if self.below(5) < 2 {
            let name = self.one(&["i", "j"]);
            let over = match self.below(4) {
                0 => self.one(&["xs", "out"]).to_string(),
                1 => "0..len(xs) - 1".to_string(),
                _ => format!("{}..{}", self.loop_number(names, 0), self.loop_number(names, 0)),
            };
            out.push_str(&format!("{margin}for {name} in {over} do\n"));
            let inside: Vec<&str> = names.iter().copied().chain([name]).collect();
            self.loop_lines(&inside, &deep, depth, true, out);
        } else {
            let name = self.one(&["u", "v", "n"]);
            let (when, step) = match self.below(4) {
                0 => (format!("{name} < {}", self.loop_number(names, 1)), "+= 1"),
                1 => (format!("{name} > {}", self.loop_number(names, 0)), "-= 1"),
                2 => (format!("{name} <= {}", self.loop_number(names, 0)), "+= 2"),
                _ => (self.loop_condition(names), "+= 1"),
            };
            out.push_str(&format!("{margin}while {when} do\n"));
            let first = self.below(2) == 0;
            let step = format!("{deep}{name} {step}\n");
            out.push_str(if first { &step } else { "" });
            self.loop_lines(names, &deep, depth, true, out);
            out.push_str(if first { "" } else { &step });
        }
        out.push_str(&format!("{margin}end\n"));
    }

    fn loop_lines(&mut self, names: &[&str], margin: &str, depth: usize, inside: bool, out: &mut String) {
        for _ in 0..1 + self.below(3) {
            let (name, deep) = (self.one(&["u", "v", "n"]), format!("{margin}  "));
            match self.below(if depth == 0 { 10 } else { 14 }) {
                0..=3 => {
                    let by = if self.below(2) == 0 { "1".to_string() } else { self.loop_number(names, 1) };
                    out.push_str(&format!("{margin}{name} {} {by}\n", self.one(&["+=", "+=", "-=", "="])));
                }
                4..=6 => out.push_str(&format!("{margin}out = push(out {})\n", self.loop_number(names, 1))),
                7 => {
                    let new = self.one(&["push(xs 1)", "drop(xs 1)", "take(xs 2)", "out", "reverse(xs)"]);
                    out.push_str(&format!("{margin}xs = {new}\n"));
                }
                8 => out.push_str(&format!("{margin}p.x {} {}\n", self.one(&["+=", "-="]), self.loop_number(names, 0))),
                9 => {
                    let end = if inside { self.one(&["break", "continue", "return out"]) } else { "return out" };
                    out.push_str(&format!("{margin}if {} then {end}\n", self.loop_condition(names)));
                }
                10..=12 => {
                    out.push_str(&format!("{margin}if {} then\n", self.loop_condition(names)));
                    self.loop_lines(names, &deep, depth - 1, inside, out);
                    out.push_str(&format!("{margin}end\n"));
                }
                _ => self.a_loop(names, margin, depth - 1, out),
            }
        }
    }

    fn loop_program(&mut self) -> String {
        let mut out = "fn f(xs: List(Int) a: Int)\n".to_string();
        out.push_str(self.one(&["", "  requires a >= 0\n", "  requires a > 0\n", "  requires len(xs) > 0\n"]));
        for _ in 0..1 + self.below(3) {
            let op = self.one(&["<", "<=", ">", ">=", "!="]);
            out.push_str(&match self.below(4) {
                0 | 1 => format!("  ensures len(result) {op} {}\n", self.one(&["len(xs)", "a", "0", "1"])),
                2 => format!("  ensures all(result fn(x) = x {op} {})\n", self.one(&["0", "1", "a"])),
                _ => format!("  ensures all(result fn(x) = {})\n", self.one(&["x % 2 == 0", "10 // (x - 1) < 100", "x == x"])),
            });
        }
        let (u, v) = (self.one(&["0", "1", "a", "len(xs)", "len(xs) - 1"]), self.one(&["0", "0", "1", "a"]));
        let list = self.one(&["[]", "[]", "xs", "[1]"]);
        out.push_str(&format!("  n = a\n  u = {u}\n  v = {v}\n  out = {list}\n  p = {{x: 0 y: a}}\n"));
        self.a_loop(&["a", "n", "u", "v"], "  ", 2, &mut out);
        let last = ["100 // (u + 1)", "100 // (p.x + 1)", "xs[u]", "100 // (v - u)", "xs[p.x]", "100 // (len(out) + 1)"];
        out + &format!("  _ = {}\n  out\nend\n", self.one(&last))
    }
}
