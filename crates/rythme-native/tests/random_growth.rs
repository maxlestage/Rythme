//! Programs made at random whose numbers grow in loops, turn after turn, from
//! 64 bits to more, with texts, lists and records around them: the code made
//! twice (`Copies` in `src/cranelift.rs`) leaves its first copy anywhere.
//! `RYTHME_RANDOM`, `RYTHME_SEED` and `RYTHME_KEEP` as in `random.rs`.

mod common;

use common::deep::Random;

const NUMBERS: [&str; 5] = ["a", "b", "c", "d", "p"];
const OTHERS: [&str; 4] = ["t", "xs", "r", "o"];

struct Writer {
    r: Random,
    out: String,
    /// The counters of the loops around.
    counters: Vec<String>,
    fresh: usize,
}

impl Writer {
    fn line(&mut self, depth: usize, s: &str) {
        self.out.push_str(&"  ".repeat(depth));
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn name(&mut self) -> String {
        if !self.counters.is_empty() && self.r.once_in(4) {
            return self.counters[self.r.under(self.counters.len())].clone();
        }
        self.r.pick(&NUMBERS).into()
    }

    fn number(&mut self, depth: usize) -> String {
        if depth == 0 {
            return match self.r.under(4) {
                0 => self.r.pick(&["1", "2", "3", "7", "(-1)", "(-5)", "1000003", "4611686018427387904", "9223372036854775807"]).into(),
                _ => self.name(),
            };
        }
        let (a, b) = (self.number(depth - 1), self.number(0));
        match self.r.under(17) {
            0..=2 => format!("({a} + {b})"),
            3 | 4 => format!("({a} - {b})"),
            5..=7 => format!("({a} * {b})"),
            8 => format!("({a} // {})", self.r.pick(&["2", "3", "(-1)", "10", "(1 + b % 5)", "a"])),
            9 => format!("({a} % {})", self.r.pick(&["2", "1000", "(-7)", "9223372036854775807"])),
            10 => format!("(-{a})"),
            11 => format!("(if {b} > {} then {a} else {b})", self.number(0)),
            12 => format!("g({a} {b})"),
            13 => format!("h({a} {b})"),
            14 => format!("k({a} {b} {})", self.number(0)),
            15 => format!("(if q({a} {b}) then {a} else {b} - 1)"),
            _ => a,
        }
    }

    /// Any value, that something counts most of the time.
    fn value(&mut self) -> String {
        let n = self.number(1);
        match self.r.under(9) {
            0 => format!("\"t{{{n}}}\""),
            1 => format!("[{n} t]"),
            2 => format!("{{x: {n} y: t}}"),
            3 => format!("Some({n})"),
            4 => "xs".into(),
            5 => "r".into(),
            6 => format!("fn(x) = [x {}]", self.name()),
            _ => n,
        }
    }

    fn some(&mut self, depth: usize) {
        let deep = depth < 4;
        match self.r.under(17) {
            0..=4 => {
                let to = self.r.pick(&NUMBERS[..4]);
                let (op, x) = (self.r.pick(&["=", "+=", "*=", "-=", "+="]), self.number(1));
                self.line(depth, &format!("{to} {op} {x}"));
            }
            5 | 6 => {
                let x = self.value();
                self.line(depth, &format!("o = {x}"));
            }
            7 => {
                let x = self.value();
                self.line(depth, &format!("if len(xs) < 12 then xs = push(xs {x}) else xs = [{x}]"));
            }
            8 => {
                let n = self.number(2);
                self.line(depth, &format!("t = text([{n}]) + \"{{o}}\""));
            }
            9 => {
                let (n, x) = (self.number(1), self.value());
                self.line(depth, &format!("r = {{..r x: {n} y: {x}}}"));
            }
            10 => {
                let n = self.number(1);
                self.line(depth, &format!("print({n} o t)"));
            }
            11 | 12 if deep => {
                let (a, b, more) = (self.name(), self.number(0), self.r.once_in(2));
                let op = self.r.pick(&["<", ">=", "==", "!=", ">"]);
                self.line(depth, &format!("if {a} {op} {b} then"));
                self.lines(depth + 1, 2);
                if more {
                    self.line(depth, "else");
                    self.lines(depth + 1, 2);
                }
                self.line(depth, "end");
            }
            13..=15 if deep => {
                self.fresh += 1;
                let (i, turns) = (format!("i{}", self.fresh), self.r.pick(&["3", "9", "25"]));
                let all = match self.r.under(4) {
                    0 => "xs".into(),
                    1 => format!("d % 1000..d % 1000 + {turns}"),
                    _ => format!("1..{turns}"),
                };
                let all = if depth > 2 { "1..3".into() } else { all };
                self.line(depth, &format!("for {i} in {all} do"));
                if all != "xs" {
                    self.counters.push(i);
                }
                self.lines(depth + 1, 3);
                if all != "xs" {
                    self.counters.pop();
                }
                self.line(depth, "end");
            }
            _ => {
                let (a, b) = (self.name(), self.r.pick(&OTHERS));
                self.line(depth, &format!("if {a} % 11 == 3 then return [{a} {b}]"));
            }
        }
    }

    fn lines(&mut self, depth: usize, count: usize) {
        for _ in 0..count {
            self.some(depth);
        }
    }
}

const START: &str = "fn text(xs) = \"{len(xs)}{xs[0]}\"
fn g(a b) = if a > b then a - b else a * 2 + 1
fn h(a b)
  c = if b == 0 then 1 else b
  if a < 0 then -a // c else a % c + g(a c)
end
fn k(a b c) = h(a * b c) - (a - c) * 2
fn q(a b) = not (a > b) and (a != 7 or b >= a - 1)

fn go(p)
  a = 1
  b = p
  c = 0
  d = 3
  t = \"t\"
  xs = [1 \"x\" 2.5]
  r = {x: 0 y: \"y\"}
  o = Some(t)
";

fn program(seed: u64) -> String {
    let r = Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0x5B);
    let mut w = Writer { r, out: START.into(), counters: Vec::new(), fresh: 0 };
    let turns = w.r.pick(&["5", "20", "40"]);
    w.line(1, &format!("for i in 1..{turns} do"));
    w.counters.push("i".into());
    w.lines(2, 5);
    // (Numbers of a few hundred digits are enough.)
    w.line(2, "if a > 10 ** 200 or a < -(10 ** 200) then a = a % 1000");
    w.line(2, "if b > 10 ** 200 or b < -(10 ** 200) then b = b % 1000");
    w.line(2, "if c > 10 ** 200 or c < -(10 ** 200) then c = c % 1000");
    w.line(2, "if d > 10 ** 200 or d < -(10 ** 200) then d = d % 1000");
    w.line(1, "end");
    w.counters.pop();
    w.lines(1, 2);
    w.line(1, "[a b c d t xs r o]");
    w.line(0, "end");
    for x in ["2", "9223372036854775807"] {
        w.line(0, &format!("print(go({x}))"));
    }
    w.out
}

#[test]
fn random_growth() {
    common::random_programs(300, program);
}
