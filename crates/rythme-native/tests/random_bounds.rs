//! Programs made at random about the bounds of whole numbers: loops that
//! count, conditions one inside another, lists of numbers read and changed,
//! close to the limits of 64 bits or not (`src/kinds.rs`, `src/ways.rs`).
//! `RYTHME_RANDOM`, `RYTHME_SEED` and `RYTHME_KEEP` as in `random.rs`.

mod common;

use common::deep::Random;

const NEAR: [&str; 12] = ["0", "1", "2", "3", "5", "10", "(-1)", "(-2)", "(-7)", "100", "1024", "1025"];
const FAR: [&str; 12] = [
    "4611686018427387904",
    "4611686018427387905",
    "(-4611686018427387904)",
    "9223372036854775807",
    "9223372036854775806",
    "9223372036854774783",
    "(-9223372036854775807)",
    "(-9223372036854775807 - 1)",
    "3037000500",
    "4294967296",
    "9223372036854775808",
    "9007199254740993",
];

struct Writer {
    r: Random,
    out: String,
    names: Vec<String>,
    lists: Vec<String>,
    fresh: usize,
    /// Those that only the loop changes.
    counters: usize,
    /// One number in this many is far from 0.
    far: usize,
}

impl Writer {
    fn unused(&mut self) -> String {
        self.fresh += 1;
        format!("n{}", self.fresh)
    }

    fn name(&mut self) -> String {
        self.names[self.r.under(self.names.len())].clone()
    }

    fn list(&mut self) -> String {
        self.lists[self.r.under(self.lists.len())].clone()
    }

    fn written(&mut self) -> String {
        match self.r.once_in(self.far) {
            true => self.r.pick(&FAR).into(),
            false => self.r.pick(&NEAR).into(),
        }
    }

    fn number(&mut self, depth: usize) -> String {
        if depth == 0 {
            return if self.r.once_in(3) { self.written() } else { self.name() };
        }
        let a = self.number(depth - 1);
        match self.r.under(18) {
            0..=2 => format!("({a} + {})", self.number(depth - 1)),
            3 | 4 => format!("({a} - {})", self.number(depth - 1)),
            5 => format!("({a} * {})", self.number(depth - 1)),
            6 => format!("({a} // {})", self.divisor(depth)),
            7 | 8 => format!("({a} % {})", self.divisor(depth)),
            9 => format!("(-{a})"),
            10 => format!("len({})", self.list()),
            11 => format!("at({} {a})", self.list()),
            12 => format!("(if {} then {a} else {})", self.question(), self.number(depth - 1)),
            13 => format!("total({a} % 40)"),
            14 => format!("product({a} % {})", self.r.pick(&["9", "21", "22", "30"])),
            15 => format!("floor(half({a}))"),
            16 => format!("turns({a} {})[{}]", self.number(0), self.r.under(2)),
            _ => format!("f({a} {})", self.number(0)),
        }
    }

    /// Rarely 0.
    fn divisor(&mut self, depth: usize) -> String {
        match self.r.under(3) {
            0 => self.r.pick(&["1", "2", "7", "(-1)", "(-3)", "1024", "4611686018427387904", "9223372036854775807"]).into(),
            1 => format!("(1 + {} % 9)", self.name()),
            _ => self.number(depth - 1),
        }
    }

    fn question(&mut self) -> String {
        let op = self.r.pick(&["<", "<=", ">", ">=", "==", "!="]);
        let q = format!("{} {op} {}", self.name(), self.number(0));
        match self.r.under(6) {
            0 => format!("{q} and {} < {}", self.name(), self.written()),
            1 => format!("not ({q})"),
            _ => q,
        }
    }

    fn line(&mut self, depth: usize, s: &str) {
        self.out.push_str(&"  ".repeat(depth));
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn lines(&mut self, depth: usize, count: usize) {
        for _ in 0..count {
            let (names, lists) = (self.names.len(), self.lists.len());
            self.some(depth);
            // (What is made inside may not be there after.)
            if depth > 1 {
                self.names.truncate(names);
                self.lists.truncate(lists);
            }
        }
    }

    fn some(&mut self, depth: usize) {
        let deep = depth < 4;
        match self.r.under(16) {
            0..=2 => {
                let n = self.r.under(self.names.len() - self.counters);
                let n = self.names[self.counters + n].clone();
                let (op, x) = (self.r.pick(&["=", "+=", "-=", "+=", "*="]), self.number(1));
                self.line(depth, &format!("{n} {op} {x}"));
            }
            3 | 4 => {
                let (l, i, op) = (self.list(), self.number(0), self.r.pick(&["=", "+=", "-=", "*="]));
                let x = self.number(1);
                self.line(depth, &format!("if 0 <= {i} and {i} < len({l}) then {l}[{i}] {op} {x}"));
            }
            5 => {
                let (l, x) = (self.list(), self.number(1));
                self.line(depth, &format!("if len({l}) < 30 then {l} += [{x}]"));
            }
            6 => {
                let (n, x) = (self.unused(), self.number(2));
                self.line(depth, &format!("{n} = {x}"));
                self.names.push(n);
            }
            7 => {
                let (n, l) = (self.unused(), self.list());
                let x = match self.r.under(6) {
                    0 => format!("[{} {}]", self.number(0), self.number(0)),
                    1 => format!("(({l})..({l}))").replace(&l, "2").replacen('2', "0", 1),
                    2 => format!("{l} |> map(fn(x) = x % 10 + {})", self.name()),
                    3 => format!("sort({l})"),
                    4 => format!("{l} |> filter(fn(x) = x > {})", self.name()),
                    _ => format!("push({l} {})", self.name()),
                };
                self.line(depth, &format!("{n} = {x}"));
                self.lists.push(n);
            }
            8 => {
                // At the limits of what the question says.
                let (a, b, far) = (self.name(), self.number(0), self.r.pick(&FAR));
                let (op, sign) = (self.r.pick(&["<", "<=", ">", ">=", "==", "!="]), self.r.pick(&["+", "-", "*"]));
                let list = self.list();
                self.line(depth, &format!("if {a} {op} {b} then print({a} {sign} {far} {a} % 7 {a} // 7 at({list} {a}))"));
            }
            9 | 10 if deep => {
                let (q, more) = (self.question(), self.r.once_in(2));
                self.line(depth, &format!("if {q} then"));
                self.lines(depth + 1, 2);
                if more {
                    self.line(depth, "else");
                    self.lines(depth + 1, 2);
                }
                self.line(depth, "end");
            }
            11 | 12 if deep => {
                let (i, from, to, step) = (self.unused(), self.written(), self.r.under(12), self.r.pick(&["1", "2", "1024", "1025"]));
                let down = self.r.once_in(3);
                let (turns, sign) = (self.unused(), if down { "-=" } else { "+=" });
                self.line(depth, &format!("{i} = {from}"));
                self.line(depth, &format!("{turns} = 0"));
                let more = if self.r.once_in(2) { format!(" and {i} != {}", self.written()) } else { String::new() };
                self.line(depth, &format!("while {turns} < {to}{more} do"));
                let at = self.counters;
                self.names.insert(at, i.clone());
                self.names.insert(at, turns.clone());
                self.counters += 2;
                self.lines(depth + 1, 2);
                self.names.drain(at..at + 2);
                self.counters -= 2;
                self.line(depth + 1, &format!("{i} {sign} {step}"));
                self.line(depth + 1, &format!("{turns} += 1"));
                self.line(depth, "end");
                self.line(depth, &format!("print({i})"));
            }
            13 if deep => {
                let (i, a, l) = (self.unused(), self.number(0), self.list());
                let all = if self.r.once_in(2) { l } else { format!("{a}..{a} + {}", self.r.under(6)) };
                self.line(depth, &format!("for {i} in {all} do"));
                self.names.insert(self.counters, i);
                self.counters += 1;
                self.lines(depth + 1, 2);
                self.counters -= 1;
                self.names.remove(self.counters);
                self.line(depth, "end");
            }
            _ => {
                let (a, l) = (self.number(1), self.list());
                self.line(depth, &format!("print({a} {l})"));
            }
        }
    }
}

const START: &str = "fn at(xs i) = if i >= 0 and i < len(xs) then xs[i] else if i < 0 and -i <= len(xs) then xs[i] else 0
fn f(a b) = if a > b then a - b else if a == b then 0 else b % 1000 + a
fn any(n) = if n == 77 then \"a\" else n
fn total(n sum = 0) = if n <= 0 then sum else total(n - 1 sum + n)
fn product(n) = if n < 2 then n else n * product(n - 1)
fn half(n by = 2) = if n > 5 then half(n / by) else n
fn turns(n m)
  k = 0
  while n > 0 and k < 40 do
    n = if n % 2 == 0 then n // 2 else n - m
    k += 1
  end
  [n k]
end
";

fn program(seed: u64) -> String {
    let mut r = Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0x59);
    let far = [2, 6, 1000][r.under(3)];
    let mut w = Writer { r, out: START.into(), names: Vec::new(), lists: Vec::new(), fresh: 0, counters: 0, far };
    w.line(0, "fn go(p)");
    w.names.push("p".into());
    for _ in 0..3 {
        // (Between two numbers, for the machine code.)
        let (n, x, y, q) = (w.unused(), w.written(), w.written(), w.question());
        w.line(1, &format!("{n} = if {q} then {x} else {y}"));
        w.names.push(n);
    }
    let first = format!("[{} {} {}]", w.written(), w.written(), w.written());
    for x in [first, "[]".into(), "[0 0 0 0]".into()] {
        let n = w.unused();
        w.line(1, &format!("{n} = {x}"));
        w.lists.push(n);
    }
    let count = 4 + w.r.under(8);
    w.lines(1, count);
    let said = format!("print({} {})", w.names.join(" "), w.lists.join(" "));
    w.line(1, &said);
    w.line(0, "end");
    let (a, b) = (w.written(), w.written());
    let a = if w.r.once_in(2) { format!("any({a})") } else { a };
    w.line(0, &format!("go({a})"));
    if w.r.once_in(2) {
        w.line(0, &format!("go({b})"));
    }
    w.out
}

#[test]
fn random_bounds() {
    common::random_programs(400, program);
}
