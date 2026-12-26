//! Programs made at random (always the same ones): numbers at the limits,
//! values of all kinds that meet, functions, loops, names that change. As
//! with `rythme`, or refused. `RYTHME_RANDOM` gives another number of programs,
//! `RYTHME_SEED` another first one.

mod common;

use common::{deep::Random, random_programs};

const NUMBERS: [&str; 24] = [
    "0",
    "1",
    "2",
    "3",
    "7",
    "10",
    "(-1)",
    "(-2)",
    "(-7)",
    "100",
    "9223372036854775807",
    "(-9223372036854775807 - 1)",
    "4611686018427387904",
    "3037000500",
    "9223372036854775808",
    "100000000000000000000000",
    "(-100000000000000000000000)",
    "9007199254740993",
    "0.0",
    "(-0.0)",
    "1.5",
    "2.0",
    "(-2.5)",
    "9223372036854775808.0",
];
const OTHERS: [&str; 8] = ["true", "false", "()", "\"\"", "\"abc\"", "\"é\"", ":sym", "1e308 * 10 - 1e308 * 10"];

struct Writer {
    r: Random,
    /// The names that may be read.
    names: Vec<String>,
    /// How many functions there are, `f0`, `f1`..., and those written.
    functions: usize,
    inside: bool,
    /// Do values of all kinds go everywhere? (Then most programs stop early.)
    wild: bool,
}

impl Writer {
    fn number(&mut self, depth: usize) -> String {
        match self.r.under(if depth == 0 { 4 } else { 12 }) {
            0 | 1 => self.r.pick(&NUMBERS).into(),
            2 | 3 => self.name(),
            4 => {
                let (a, b) = (self.r.under(4), self.number(0));
                format!("({b} ** {a})")
            }
            5 => format!("(-{})", self.number(depth - 1)),
            6 if self.functions > 0 => self.call(depth - 1),
            _ => {
                let op = self.r.pick(&["+", "-", "*", "/", "//", "%", "+", "-", "*"]);
                let (a, b) = (self.number(depth - 1), self.number(depth - 1));
                format!("({a} {op} {b})")
            }
        }
    }

    fn name(&mut self) -> String {
        match self.names.is_empty() {
            true => "4".into(),
            false => self.names[self.r.under(self.names.len())].clone(),
        }
    }

    fn call(&mut self, depth: usize) -> String {
        let f = self.r.under(self.functions);
        let n = if self.inside { "n - 1".into() } else { self.r.under(7).to_string() };
        let (a, b) = (self.any(depth), self.number(depth));
        format!("f{f}({n}, {a}, {b})")
    }

    fn condition(&mut self, depth: usize) -> String {
        match self.r.under(if depth == 0 { 6 } else { 10 }) {
            0..=4 => {
                let op = self.r.pick(&["<", "<=", ">", ">=", "==", "!="]);
                format!("({} {op} {})", self.number(depth / 2), self.number(depth / 2))
            }
            5 => {
                let op = self.r.pick(&["==", "!="]);
                format!("({} {op} {})", self.any(0), self.any(0))
            }
            6 => format!("(not {})", self.condition(depth - 1)),
            7 if self.functions > 0 && self.wild => self.call(0),
            _ => {
                let op = self.r.pick(&["and", "or"]);
                format!("({} {op} {})", self.condition(depth - 1), self.condition(depth - 1))
            }
        }
    }

    fn any(&mut self, depth: usize) -> String {
        if !self.wild && !self.r.once_in(40) {
            return self.number(depth);
        }
        self.shown(depth)
    }

    fn shown(&mut self, depth: usize) -> String {
        match self.r.under(12) {
            0 => self.r.pick(&OTHERS).into(),
            1 => self.condition(depth),
            2 => format!("\"<{{{}}} {{{}}}>\"", self.quiet(), self.quiet()),
            3 if depth > 0 => {
                let (c, a, b) = (self.condition(depth - 1), self.any(depth - 1), self.any(depth - 1));
                format!("(if {c} then {a} else {b})")
            }
            4 if depth > 0 => format!("({} + {})", self.any(depth - 1), self.any(depth - 1)),
            _ => self.number(depth),
        }
    }

    /// An expression without quotes, for the inside of a text.
    fn quiet(&mut self) -> String {
        match self.r.once_in(2) {
            true => self.name(),
            false => format!("{} + {}", self.name(), self.r.pick(&NUMBERS)),
        }
    }

    fn lines(&mut self, out: &mut String, level: usize, count: usize, own: &[&str]) {
        let tab = "  ".repeat(level);
        for _ in 0..count {
            let known = self.names.len();
            match self.r.under(if level > 3 { 6 } else { 11 }) {
                0 | 1 => out.push_str(&format!("{tab}print({}, {})\n", self.shown(2), self.shown(1))),
                2 | 3 => {
                    let (name, value) = (self.r.pick(own).to_string(), self.any(3));
                    out.push_str(&format!("{tab}{name} = {value}\n"));
                    if !self.names.contains(&name) && level <= usize::from(self.inside) {
                        self.names.push(name);
                    }
                    continue;
                }
                4 | 5 => {
                    let (name, op) = (self.r.pick(own), self.r.pick(&["+", "-", "*"]));
                    if self.names.iter().any(|n| n == name) {
                        out.push_str(&format!("{tab}{name} {op}= {}\n", self.number(2)));
                    }
                }
                6 | 7 => {
                    out.push_str(&format!("{tab}if {} then\n", self.condition(2)));
                    self.lines(out, level + 1, 2, own);
                    if self.r.once_in(2) {
                        out.push_str(&format!("{tab}else\n"));
                        self.names.truncate(known);
                        self.lines(out, level + 1, 1, own);
                    }
                    out.push_str(&format!("{tab}end\n"));
                }
                8 => {
                    let (i, start) = (format!("i{level}"), self.r.pick(&["0", "-2", "9223372036854775805", "g0"]).to_string());
                    let start = if start == "g0" { self.name() } else { start };
                    let end = if start.len() > 9 { "9223372036854775808" } else { "4" };
                    out.push_str(&format!("{tab}for {i} in {start}..{end} do\n"));
                    self.names.push(i);
                    self.lines(out, level + 1, 2, own);
                    out.push_str(&format!("{tab}end\n"));
                }
                9 => {
                    let w = format!("w{level}{}", self.r.under(1000));
                    out.push_str(&format!("{tab}{w} = 0\n{tab}while {w} < 5 do\n{tab}  {w} += 1\n"));
                    self.names.push(w);
                    self.lines(out, level + 1, 2, own);
                    out.push_str(&format!("{tab}end\n"));
                }
                _ if self.inside => out.push_str(&format!("{tab}if {} then return {} end\n", self.condition(1), self.any(1))),
                _ => out.push_str(&format!("{tab}print({})\n", self.condition(2))),
            }
            self.names.truncate(known);
        }
    }

    fn function(&mut self, f: usize) -> String {
        let mut out = String::new();
        let base = self.r.pick(if self.wild { &["a", "b", "0", "true", "\"end\"", "a + b"] } else { &["a", "b", "0", "a + b"] });
        out.push_str(&format!("fn f{f}(n, a, b) if n <= 0 = {base}\n"));
        if self.r.once_in(2) {
            let p = self.r.pick(&["0", "true", "\"abc\"", "1..9", "-2.5", ":sym", "()", "9223372036854775808"]);
            out.push_str(&format!("fn f{f}(n, {p}, b) = b\n"));
        }
        self.names = ["n", "a", "b"].map(String::from).to_vec();
        if self.wild && self.r.once_in(3) {
            out.push_str(&format!("fn f{f}(n, a, b) = {} {} {}\n", self.condition(1), self.r.pick(&["and", "or"]), self.call(1)));
            return out;
        }
        out.push_str(&format!("fn f{f}(n, a, b)\n"));
        let count = self.r.under(4);
        self.lines(&mut out, 1, count, &["a", "b", "c", "d"]);
        match self.r.under(4) {
            0 => out.push_str(&format!("  {}\n", self.call(1))),
            1 => {
                out.push_str(&format!("  match {}\n", self.any(1)));
                for _ in 0..self.r.under(4) {
                    let p = self.r.pick(&[
                        "0",
                        "1..9",
                        "true",
                        "\"abc\"",
                        ":sym",
                        "()",
                        "-2.5",
                        "100000000000000000000000",
                        "0.0..3",
                        "-1 | 2",
                    ]);
                    out.push_str(&format!("    {p} -> {}\n", self.any(1)));
                }
                out.push_str(&format!("    {} -> {}\n  end\n", if self.r.once_in(8) { "12345" } else { "_" }, self.any(1)));
            }
            2 => out.push_str(&format!("  if {} then {} else {}\n", self.condition(1), self.call(1), self.any(1))),
            _ => out.push_str(&format!("  {}\n", self.any(3))),
        }
        out.push_str("end\n");
        out
    }

    fn program(seed: u64) -> String {
        let mut w =
            Writer { r: Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B)), names: Vec::new(), functions: 0, inside: true, wild: false };
        w.wild = w.r.once_in(4);
        w.functions = w.r.under(4);
        let functions: String = (0..w.functions).map(|f| w.function(f)).collect();
        w.inside = false;
        w.names.clear();
        let mut out = String::new();
        for g in ["g0", "g1"] {
            out.push_str(&format!("{g} = {}\n", w.any(1)));
            w.names.push(g.into());
        }
        out.push_str(&functions);
        w.lines(&mut out, 0, 10, &["g0", "g1", "g2", "g3"]);
        out.push_str(&format!("print({})\n", w.names.join(", ")));
        out
    }
}

#[test]
fn usual_random_programs() {
    random_programs(400, Writer::program);
}
