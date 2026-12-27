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
    no("n2.ry", &format!("{HALF}print([2 4] |> map(half))\n"), "6 requires CHECKED");
    no("n3.ry", HALF, "2 requires CHECKED");
    // `n.half` may be the field of a record.
    no("n4.ry", &format!("{HALF}print(4.half)\n"), "6 requires CHECKED");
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
        "x = 1.0\nwhile x > 0 do x = x / 2\nprint(x)\n",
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

    // ----- functions that may never end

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
    let (mut proved, mut stopped) = (0, 0);
    for p in promises {
        let at = (p.get("at").get("line").as_i64().unwrap(), p.get("at").get("column").as_i64().unwrap());
        words.entry(at).or_default().push(p.get("status").as_str().unwrap());
        proved += usize::from(p.get("status").as_str() == Some("PROVED"));
    }
    let ends = json.get("files").as_array()[0].get("termination").as_str() == Some("PROVED");
    let mut driver = rythme::driver::Driver::new();
    driver.quiet = true;
    let module = driver.load_file(&path).unwrap_or_else(|| panic!("{code}"));
    driver.definitions(&module);
    let f = driver.interp.globals.get(&rythme::symbol::Sym::new("f")).cloned().unwrap();
    for args in all {
        driver.interp.set_step_limit(20_000);
        let shown: Vec<String> = args.iter().map(|v| v.repr()).collect();
        let Err(d) = driver.interp.call(f.clone(), args.clone(), rythme::source::Span::default()) else { continue };
        let endless = driver.interp.out_of_steps() || d.code == "E014";
        // (A `for` always ends, but may be too long to wait for.)
        assert!(!(ends && endless) || code.contains("  for "), "f({}) goes on\n{code}", shown.join(" "));
        if endless {
            stopped += 1;
        }
        let Some(span) = d.span.filter(|s| matches!(d.code, "E029" | "E008" | "E007") && s.end > 0) else { continue };
        stopped += 1;
        let source = rythme::source::get(span.file).unwrap();
        let (line, column) = source.line_col(span.start as usize);
        // (E008 shows the operator or the whole division: the line is enough.)
        let found: Vec<&str> = match d.code {
            "E029" => words.get(&(line as i64, column as i64)).cloned().unwrap_or_default(),
            _ => words.iter().filter(|((l, _), _)| *l == line as i64).flat_map(|(_, w)| w.clone()).collect(),
        };
        let what = format!("f({}) stops: {} at {line}:{column}\n{code}\n{text}", shown.join(" "), d.message);
        assert!(found.iter().any(|w| *w != "PROVED"), "{what}");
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
