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

/// What is `PROVED` of random functions is true for every value tried.
fn proved_is_never_false(seed: u64) {
    let count = std::env::var("RYTHME_VERIFY_PROGRAMS").ok().and_then(|n| n.parse().ok()).unwrap_or(40);
    let mut chance = Chance(std::env::var("RYTHME_VERIFY_SEED").ok().and_then(|n| n.parse().ok()).unwrap_or(0) + seed);
    let (mut proved, mut stopped) = (0, 0);
    for _ in 0..count {
        let code = chance.program();
        let path = file(&format!("random{seed}.ry"), &code);
        let text = rythme::verify::json_of(&path);
        let json = Json::parse(&text).unwrap_or_else(|_| panic!("{code}\n{text}"));
        let Json::Arr(promises) = json.get("promises") else { panic!("{text}") };
        // The words of each place: a line and a column.
        let mut words: HashMap<(i64, i64), Vec<&str>> = HashMap::new();
        for p in promises {
            let at = (p.get("at").get("line").as_i64().unwrap(), p.get("at").get("column").as_i64().unwrap());
            words.entry(at).or_default().push(p.get("status").as_str().unwrap());
            proved += usize::from(p.get("status").as_str() == Some("PROVED"));
        }
        let mut driver = rythme::driver::Driver::new();
        driver.quiet = true;
        let module = driver.load_file(&path).unwrap_or_else(|| panic!("{code}"));
        driver.definitions(&module);
        let f = driver.interp.globals.get(&rythme::symbol::Sym::new("f")).cloned().unwrap();
        for (a, b) in (-6..7).flat_map(|a| (-6..7).map(move |b| (a, b))) {
            driver.interp.set_step_limit(20_000);
            let args = vec![rythme::value::Value::Int(a), rythme::value::Value::Int(b)];
            let Err(d) = driver.interp.call(f.clone(), args, rythme::source::Span::default()) else { continue };
            let Some(span) = d.span.filter(|s| matches!(d.code, "E029" | "E008" | "E007") && s.end > 0) else { continue };
            stopped += 1;
            let source = rythme::source::get(span.file).unwrap();
            let (line, column) = source.line_col(span.start as usize);
            // (E008 shows the operator or the whole division: the line is enough.)
            let found: Vec<&str> = match d.code {
                "E029" => words.get(&(line as i64, column as i64)).cloned().unwrap_or_default(),
                _ => words.iter().filter(|((l, _), _)| *l == line as i64).flat_map(|(_, w)| w.clone()).collect(),
            };
            assert!(found.iter().any(|w| *w != "PROVED"), "f({a} {b}) stops: {} at {line}:{column}\n{code}\n{text}", d.message);
        }
    }
    println!("{proved} proved, {stopped} stopped");
    assert!(proved > count / 2 && stopped > count, "{proved} proved, {stopped} stopped");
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
