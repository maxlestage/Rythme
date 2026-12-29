//! Programs made at random, for what other tests rarely meet: the order in
//! which things run (nearly everything may say that it runs), functions of
//! many arguments that call each other, deep calls that end with an error,
//! names that hide others, ranges with a name, `return` in the middle of an
//! operation, functions that never give anything. No list, no record: what
//! `crates/rythme-native` supports, which shares this file.

/// Numbers that look drawn at random, always the same from the same start.
pub struct Random(pub u64);

impl Random {
    /// A number under `n`.
    pub fn under(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((x ^ (x >> 31)) % n as u64) as usize
    }

    pub fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.under(of.len())]
    }

    pub fn once_in(&mut self, n: usize) -> bool {
        self.under(n) == 0
    }
}

/// What an expression is meant to give (one in a while, it gives another).
#[derive(Clone, Copy, PartialEq)]
enum Is {
    Int,
    Float,
    Bool,
    Text,
    Any,
}

const INTS: [&str; 22] = [
    "0",
    "1",
    "2",
    "3",
    "5",
    "-1",
    "-2",
    "-7",
    "10",
    "64",
    "0xFF",
    "4611686018427387904",
    "9223372036854775807",
    "-9223372036854775807",
    "(-9223372036854775807 - 1)",
    "3037000500",
    "9007199254740993",
    "9223372036854775808",
    "18446744073709551616",
    "-123456789012345678901234567890",
    "(2 ** 64)",
    "(7 // 2)",
];
const FLOATS: [&str; 20] = [
    "0.0",
    "-0.0",
    "0.5",
    "1.0",
    "2.0",
    "-2.5",
    "3.7",
    "1e16",
    "1e15",
    "0.00001",
    "0.000001",
    "5e-324",
    "1.7976931348623157e308",
    "9007199254740992.0",
    "9223372036854775808.0",
    "-9223372036854775808.0",
    "(1e308 * 10)",
    "(-1e308 * 10)",
    "(1e308 * 10 - 1e308 * 10)",
    "(0.1 + 0.2)",
];
const TEXTS: [&str; 6] = ["\"\"", "\"a\"", "\"b\"", "\"é\"", "\"1\"", "\"a text of more than thirty-two bytes\""];
const PATTERNS: [&str; 20] = [
    "0",
    "1",
    "-1",
    "2",
    "1..9",
    "-5..-1",
    "0.0..2.5",
    "2.0",
    "-0.0",
    "0.5",
    "true",
    "false",
    "\"a\"",
    "\"\"",
    "()",
    ":ok",
    "9223372036854775807",
    "9223372036854775808",
    "1 | 2 | \"b\"",
    "9007199254740992.0",
];
const KINDS: [Is; 7] = [Is::Int, Is::Int, Is::Int, Is::Float, Is::Bool, Is::Text, Is::Any];

/// A value of another kind than the one wanted.
const ODD: &str = "fn odd(0) = 0
fn odd(1) = 1.0
fn odd(2) = \"\"
fn odd(3) = true
fn odd(4) = ()
fn odd(5) = :odd
fn odd(6) = 1e308 * 10 - 1e308 * 10
fn odd(7) = 2 ** 63
fn odd(k) = -k
";

struct Function {
    name: String,
    params: Vec<Is>,
    /// The first parameter with a default value.
    given: usize,
    gives: Is,
}

struct Writer {
    r: Random,
    out: String,
    names: Vec<(String, Is)>,
    functions: Vec<Function>,
    /// In a function: its number, and the words for "one call less".
    inside: Option<Is>,
    said: usize,
    fresh: usize,
    /// One in this many has not the kind wanted.
    wrong: usize,
}

impl Writer {
    fn kind(&mut self) -> Is {
        KINDS[self.r.under(KINDS.len())]
    }

    fn literal(&mut self, is: Is) -> String {
        match is {
            Is::Int => self.r.pick(&INTS).into(),
            Is::Float => self.r.pick(&FLOATS).into(),
            Is::Bool => self.r.pick(&["true", "false"]).into(),
            Is::Text => self.r.pick(&TEXTS).into(),
            Is::Any => match self.r.under(7) {
                0 => "()".into(),
                1 => ":ok".into(),
                2 => "pi".into(),
                3 => self.literal(Is::Text),
                4 => self.literal(Is::Bool),
                5 => self.literal(Is::Float),
                _ => self.literal(Is::Int),
            },
        }
    }

    fn name(&mut self, is: Is) -> Option<String> {
        let of: Vec<&String> = self.names.iter().filter(|n| is == Is::Any || n.1 == is).map(|n| &n.0).collect();
        (!of.is_empty()).then(|| of[self.r.under(of.len())].clone())
    }

    /// An expression in parentheses when it needs them.
    fn expr(&mut self, is: Is, depth: usize) -> String {
        // (Through a function: `rythme` does not see it before the program runs.)
        let e = match self.r.once_in(self.wrong) {
            true => format!("odd({})", self.r.under(9)),
            false => self.plain(is, depth),
        };
        if self.r.once_in(7) {
            self.said += 1;
            return format!("say({}, {e})", self.said);
        }
        e
    }

    fn plain(&mut self, is: Is, depth: usize) -> String {
        if depth == 0 || self.r.once_in(5) {
            return match self.name(is) {
                Some(n) if !self.r.once_in(3) => n,
                _ => self.literal(is),
            };
        }
        let d = depth - 1;
        match self.r.under(12) {
            0 => {
                let (c, a, b) = (self.expr(Is::Bool, d), self.expr(is, d), self.expr(is, d));
                return format!("(if {c} then {a} else {b})");
            }
            1 | 2 => {
                if let Some(c) = self.call(is, d) {
                    return c;
                }
            }
            3 => {
                // A block of its own, with names of its own.
                let known = self.names.len();
                let is_in = self.kind();
                let (v, n) = (self.expr(is_in, d), self.new_name());
                self.names.push((n.clone(), is_in));
                let last = self.expr(is, d);
                self.names.truncate(known);
                return format!("do {n} = {v}; {last} end");
            }
            4 if self.r.once_in(2) => return self.choice(is, d),
            _ => {}
        }
        match is {
            Is::Int => match self.r.under(10) {
                0 => format!("(-{})", self.expr(Is::Int, d)),
                1 => format!("({} ** {})", self.expr(Is::Int, d), self.r.pick(&["0", "1", "2", "3", "7"])),
                _ => {
                    let op = self.r.pick(&["+", "-", "*", "+", "-", "*", "//", "%"]);
                    format!("({} {op} {})", self.expr(Is::Int, d), self.expr(Is::Int, d))
                }
            },
            Is::Float => match self.r.under(10) {
                0 => format!("(-{})", self.expr(Is::Float, d)),
                1 => format!("({} / {})", self.expr(Is::Int, d), self.expr(Is::Int, d)),
                2 => format!("({} ** {})", self.expr(Is::Float, d), self.r.pick(&["0", "2", "-1", "0.5", "-0.0"])),
                n => {
                    let op = self.r.pick(&["+", "-", "*", "/", "//", "%"]);
                    let (a, b) = [(Is::Float, Is::Float), (Is::Float, Is::Int), (Is::Int, Is::Float)][n % 3];
                    format!("({} {op} {})", self.expr(a, d), self.expr(b, d))
                }
            },
            Is::Bool => match self.r.under(8) {
                0 => format!("(not {})", self.expr(Is::Bool, d)),
                1 | 2 => {
                    let op = self.r.pick(&["and", "or"]);
                    format!("({} {op} {})", self.expr(Is::Bool, d), self.expr(Is::Bool, d))
                }
                3 => {
                    let op = self.r.pick(&["==", "!="]);
                    format!("({} {op} {})", self.expr(Is::Any, d), self.expr(Is::Any, d))
                }
                4 => {
                    let op = self.r.pick(&["<", "<=", ">", ">="]);
                    format!("({} {op} {})", self.expr(Is::Text, d), self.expr(Is::Text, d))
                }
                n => {
                    let op = self.r.pick(&["<", "<=", ">", ">=", "==", "!="]);
                    let (a, b) = [(Is::Int, Is::Int), (Is::Float, Is::Int), (Is::Int, Is::Float)][n % 3];
                    format!("({} {op} {})", self.expr(a, d), self.expr(b, d))
                }
            },
            Is::Text => match self.r.under(3) {
                0 => format!("({} + {})", self.expr(Is::Text, d), self.expr(Is::Text, d)),
                1 => format!("({} + {})", self.expr(Is::Text, d), self.expr(Is::Int, d)),
                _ => format!("\"{{{}}}|{{{}}}\"", self.expr(Is::Any, d), self.expr(Is::Any, d)),
            },
            Is::Any => {
                let is = self.kind();
                match is {
                    Is::Any => self.literal(is),
                    is => self.plain(is, depth),
                }
            }
        }
    }

    /// A `match` on one line in `do ... end`.
    fn choice(&mut self, is: Is, depth: usize) -> String {
        let mut s = format!("do\nmatch {}\n", self.expr(Is::Any, depth));
        for _ in 0..1 + self.r.under(3) {
            let guard = if self.r.once_in(3) { format!(" if {}", self.expr(Is::Bool, 1)) } else { String::new() };
            s += &format!("{}{guard} -> {}\n", self.r.pick(&PATTERNS), self.expr(is, depth));
        }
        let n = self.new_name();
        self.names.push((n.clone(), Is::Any));
        s += &format!("{n} -> {}\nend\nend", self.expr(is, depth));
        self.names.pop();
        format!("({s})")
    }

    fn call(&mut self, is: Is, depth: usize) -> Option<String> {
        let of: Vec<usize> = (0..self.functions.len()).filter(|f| is == Is::Any || self.functions[*f].gives == is).collect();
        if of.is_empty() {
            return None;
        }
        let f = of[self.r.under(of.len())];
        let (name, params) = (self.functions[f].name.clone(), self.functions[f].params.clone());
        let less = if self.inside.is_some() { "fuel - 1".to_string() } else { self.r.under(5).to_string() };
        // The last ones may have a default value.
        let (given, all) = (self.functions[f].given, params.len());
        let count = if self.r.once_in(3) { all } else { given + self.r.under(all - given + 1) };
        let args: Vec<String> = params[..count].iter().map(|p| self.expr(*p, depth.min(1))).collect();
        Some(format!("{name}({})", [vec![less], args].concat().join(", ")))
    }

    fn new_name(&mut self) -> String {
        // (Few names: many of them hide another one.)
        self.fresh += 1;
        match self.r.under(3) {
            0 => format!("v{}", self.fresh),
            _ => self.r.pick(&["x", "y", "z", "t", "g0", "g1"]).into(),
        }
    }

    fn line(&mut self, level: usize, s: String) {
        self.out += &"  ".repeat(level);
        self.out += &s;
        self.out.push('\n');
    }

    fn body(&mut self, level: usize, count: usize) {
        let known = self.names.len();
        for _ in 0..count {
            self.statement(level);
        }
        self.names.truncate(known);
    }

    /// What a loop keeps true, written before its names exist.
    fn kept(&mut self) -> Option<String> {
        self.r.once_in(6).then(|| self.promised())
    }

    /// The condition of a promise, often true: names and functions of the
    /// language, as the checker asks.
    fn promised(&mut self) -> String {
        let one = |w: &mut Self| match w.r.under(4) {
            0 => w.r.pick(&["0", "2", "\"a\"", "1.5"]).to_string(),
            _ => w.name(Is::Any).unwrap_or_else(|| "1".into()),
        };
        let (a, b) = (one(self), one(self));
        match self.r.under(6) {
            0 => format!("{a} == {b}"),
            1 => format!("{a} != {b} and type_of({b}) != \"Float\""),
            2 => format!("{a} < {b} or {b} != 0"),
            3 => format!("len(\"{{{a}}}\") < 9"),
            _ => format!("{a} == {a} or {b} != {b}"),
        }
    }

    /// The body of a loop.
    fn turns(&mut self, level: usize, kept: Option<String>) {
        kept.into_iter().for_each(|c| self.line(level, format!("invariant {c}")));
        self.body(level, 1);
        if self.r.once_in(2) {
            let (c, word) = (self.expr(Is::Bool, 2), self.r.pick(&["break", "continue"]));
            let v = self.expr(Is::Any, 1);
            let s = match self.r.under(4) {
                // In the middle of an operation, in a `match`.
                0 => vec![format!("print(1, if {c} then {word} else {v})")],
                1 => vec![format!("match {v}"), format!("  {} -> {word}", self.r.pick(&PATTERNS)), "  _ -> ()".into(), "end".into()],
                _ => vec![format!("if {c} then {word}")],
            };
            s.into_iter().for_each(|s| self.line(level, s));
        }
        self.body(level, 1);
    }

    fn statement(&mut self, level: usize) {
        match self.r.under(if level > 4 { 6 } else { 14 }) {
            0 | 1 => {
                let (a, b) = (self.kind(), self.kind());
                let (a, b) = (self.expr(a, 3), self.expr(b, 1));
                self.line(level, format!("print({a}, {b})"));
            }
            2 | 3 => {
                let is = self.kind();
                let (v, n) = (self.expr(is, 3), self.new_name());
                self.line(level, format!("{n} = {v}"));
                match self.names.iter_mut().rev().find(|k| k.0 == n) {
                    Some(k) if k.1 == is => {}
                    Some(k) => k.1 = Is::Any,
                    None => self.names.push((n, is)),
                }
            }
            4 | 5 => {
                let is = if self.r.once_in(3) { Is::Float } else { Is::Int };
                if let Some(n) = self.name(is).filter(|n| n != "fuel") {
                    let op = self.r.pick(&["+", "-", "*"]);
                    let v = self.expr(is, 2);
                    self.line(level, format!("{n} {op}= {v}"));
                }
            }
            6 | 7 => {
                let c = self.expr(Is::Bool, 2);
                self.line(level, format!("if {c} then"));
                self.body(level + 1, 2);
                if self.r.once_in(2) {
                    let c = self.expr(Is::Bool, 1);
                    self.line(level, format!("else if {c} then"));
                    self.body(level + 1, 1);
                }
                if self.r.once_in(2) {
                    self.line(level, "else".into());
                    self.body(level + 1, 1);
                }
                self.line(level, "end".into());
            }
            8 | 9 => {
                // Sometimes no turn, sometimes over the limit of 64 bits.
                let (from, to) = match self.r.under(6) {
                    0 => ("1".into(), "0".into()),
                    1 => ("9223372036854775806".to_string(), "9223372036854775808".to_string()),
                    2 => ("-1".into(), self.expr(Is::Int, 0) + " % 4"),
                    3 => match self.name(Is::Int) {
                        Some(n) => (n.clone(), format!("{n} + 2")),
                        None => ("0".into(), "2".into()),
                    },
                    _ => ("0".into(), self.r.pick(&["0", "1", "3", "-9223372036854775807"]).into()),
                };
                let i = self.new_name();
                let named = self.r.once_in(3) && self.inside.is_some();
                if named {
                    self.fresh += 1;
                    let r = format!("r{}", self.fresh);
                    self.line(level, format!("{r} = {from}..{to}"));
                    self.line(level, format!("for {i} in {r} do print(\"{{{i}}}\")"));
                    self.line(level, format!("for {i} in {r} do"));
                } else {
                    self.line(level, format!("for {i} in {from}..{to} do"));
                }
                let kept = self.kept();
                self.names.push((i, Is::Int));
                self.turns(level + 1, kept);
                self.names.pop();
                self.line(level, "end".into());
            }
            10 | 11 => {
                self.fresh += 1;
                let (w, turns) = (format!("w{}", self.fresh), self.r.under(5));
                let more = if self.r.once_in(3) { format!(" and {}", self.expr(Is::Bool, 1)) } else { String::new() };
                self.line(level, format!("{w} = 0"));
                self.line(level, format!("while {w} < {turns}{more} do"));
                let kept = self.kept();
                if self.r.once_in(4) {
                    self.line(level + 1, format!("invariant {w} >= 0"));
                }
                kept.into_iter().for_each(|c| self.line(level + 1, format!("invariant {c}")));
                self.line(level + 1, format!("{w} += 1"));
                self.turns(level + 1, None);
                self.line(level, "end".into());
            }
            _ => match self.inside {
                Some(is) => {
                    let (c, v) = (self.expr(Is::Bool, 2), self.expr(is, 2));
                    let s = match self.r.under(3) {
                        0 => format!("{c} or return {v}"),
                        _ => format!("if {c} then return {v}"),
                    };
                    self.line(level, s);
                }
                None => {
                    let c = self.expr(Is::Bool, 3);
                    self.line(level, format!("print({c})"));
                }
            },
        }
    }

    fn function(&mut self, f: usize) {
        let Function { name, params, given, gives } = &self.functions[f];
        let (name, params, given, gives) = (name.clone(), params.clone(), *given, *gives);
        self.inside = Some(gives);
        let names: Vec<String> = (0..params.len()).map(|i| format!("a{i}")).collect();
        self.names = names.iter().cloned().zip(params.iter().copied()).collect();
        if given < params.len() {
            // Default values, that see the parameters before: one definition.
            let mut own = vec!["fuel".to_string()];
            for (i, n) in names.iter().enumerate() {
                self.names = names[..i].iter().cloned().zip(params.iter().copied()).collect();
                own.push(if i < given { n.clone() } else { format!("{n} = {}", self.expr(params[i], 2)) });
            }
            self.names = names.iter().cloned().zip(params.iter().copied()).collect();
            self.line(0, format!("fn {name}({})", own.join(", ")));
            while self.r.once_in(3) {
                let c = self.promised();
                self.line(1, format!("requires {c}"));
            }
            while self.r.once_in(3) {
                self.names.push(("result".into(), gives));
                let c = self.promised();
                self.names.pop();
                self.line(1, format!("ensures {c}"));
            }
            let base = self.expr(gives, 0);
            self.line(1, format!("if fuel <= 0 then return {base}"));
            return self.code(gives);
        }
        let base = self.expr(gives, 0);
        self.line(0, format!("fn {name}({}) if fuel <= 0 = {base}", [vec!["fuel".into()], names.clone()].concat().join(", ")));
        for _ in 0..self.r.under(3) {
            if params.is_empty() {
                break;
            }
            // Another definition, for some arguments only.
            let mut own = names.clone();
            let i = self.r.under(own.len());
            own[i] = self.r.pick(&PATTERNS).into();
            self.names = names.iter().cloned().zip(params.iter().copied()).filter(|n| own.contains(&n.0)).collect();
            let guard = if self.r.once_in(2) { format!(" if {}", self.expr(Is::Bool, 2)) } else { String::new() };
            let v = self.expr(gives, 2);
            self.line(0, format!("fn {name}({}){guard} = {v}", [vec!["fuel".into()], own].concat().join(", ")));
        }
        self.names = names.iter().cloned().zip(params.iter().copied()).collect();
        self.line(0, format!("fn {name}({})", [vec!["fuel".into()], names].concat().join(", ")));
        self.code(gives);
    }

    /// The lines of a function, and its value.
    fn code(&mut self, gives: Is) {
        let count = self.r.under(5);
        let known = self.names.len();
        for _ in 0..count {
            self.statement(1);
        }
        let last = match self.r.under(3) {
            0 => self.call(gives, 1).unwrap_or_else(|| "0".into()),
            _ => self.expr(gives, 3),
        };
        self.names.truncate(known);
        self.line(1, last);
        self.line(0, "end".into());
    }

    /// Two functions that call each other, deep or in tail position, and end
    /// with a value or an error.
    fn deep(&mut self) {
        let (more, less) = (self.r.pick(&["1", "0.5", "\"a\"", "2 ** 62"]), self.r.pick(&["", "", " + 0", " - 1", " * 2"]));
        let bottom = self.r.pick(&["s", "1 // (s - s)", "s + 1", "n", "()", "odd(9 - n) - 1", "pi"]);
        let wide: String = (0..self.r.under(12)).map(|i| format!(", {}", ["n", "s", "\"b\"", "2.5"][i % 4])).collect();
        let params: String = (0..wide.matches(',').count()).map(|i| format!(", c{i}")).collect();
        let last = self.r.pick(&["", " + 1", " + \"\""]);
        let deep = self.r.pick(&["3", "40", "41", "1000", "30000"]);
        self.line(0, format!("fn down(n, s) if n == 0 = {bottom}"));
        self.line(0, format!("fn down(n, s) = up(n - 1, s{wide}){less}"));
        self.line(0, format!("fn up(n, s{params}) if n <= 0 = down(0, s)"));
        self.line(0, format!("fn up(n, s{params}) = down(n - 1, s{last})"));
        self.line(0, format!("print(down({deep}, {more}))"));
    }

    fn program(seed: u64) -> String {
        let mut w = Writer {
            r: Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0xDEE9),
            out: String::new(),
            names: Vec::new(),
            functions: Vec::new(),
            inside: None,
            said: 0,
            fresh: 0,
            wrong: 0,
        };
        w.wrong = [60, 400, 5000][w.r.under(3)];
        w.out += "fn say(k, v)\n  print(\"~{k}\", v)\n  v\nend\n";
        w.out += ODD;
        if w.r.once_in(10) {
            w.out += "fn never(n) = never(n // 0)\n";
        }
        let never = w.out.contains("never");
        for f in 0..w.r.under(4) {
            let count = if w.r.once_in(5) { 5 + w.r.under(8) } else { w.r.under(4) };
            let params = (0..count).map(|_| w.kind()).collect();
            let (gives, given) = (w.kind(), if w.r.once_in(3) { w.r.under(count + 1) } else { count });
            w.functions.push(Function { name: format!("f{f}"), params, given, gives });
        }
        for f in 0..w.functions.len() {
            w.function(f);
        }
        (w.inside, w.names) = (None, Vec::new());
        for _ in 0..8 {
            w.statement(0);
        }
        if w.r.once_in(3) {
            w.deep();
        }
        if never {
            let last = w.r.pick(&[
                "print(never(1))",
                "if never(1) < 2 then print(1)",
                "z9 = never(1) + 1; print(z9)",
                "for i in never(1) do print(i)",
                "print(1 < 2 and never(2))",
                "print(-never(1), \"{never(2)}\", not never(3))",
                "for i in 1..never(1) do print(i)",
                "while never(1) do print(1)",
            ]);
            w.line(0, last.into());
        }
        let shown: Vec<String> = w.names.iter().map(|n| n.0.clone()).collect();
        w.line(0, format!("print({})", shown.join(", ")));
        w.out
    }
}

/// The program number `seed`.
pub fn program(seed: u64) -> String {
    Writer::program(seed)
}
