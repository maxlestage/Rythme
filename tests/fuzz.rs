//! Fuzzing: thousands of random programs go through the lexer, the parser, the
//! checker and the interpreter. None may make Rythme panic or hang, and every
//! message must point at a real place of the code and render without panicking.
//!
//! The programs are random tokens, programs built from the grammar, and
//! mutations of the examples and of the code in the tests. Everything is
//! deterministic (fixed seed). A longer run, in release mode:
//!
//! ```sh
//! RYTHME_FUZZ_CASES=1000000 RYTHME_FUZZ_SEED=7 cargo test --release --test fuzz -- --ignored
//! ```

use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::rc::Rc;
use std::sync::OnceLock;

use rythme::ast::Item;
use rythme::builtins::{self, Builtin};
use rythme::check::{self, Knowledge};
use rythme::diagnostic::{Diagnostic, Fallible};
use rythme::interp::{Interp, Mode};
use rythme::lang::{self, Lang};
use rythme::source::{self, Span};
use rythme::symbol::Sym;
use rythme::value::{Record, Value};
use rythme::{help, io, lexer, parser, steps};

/// Calls allowed to each program: enough to do real work, few enough to
/// stop programs that never end in a fraction of a second.
const STEPS: u64 = 3000;

// ----- random numbers ----------------------------------------------------

#[derive(Clone)]
struct Rng(u64);

impl Rng {
    /// splitmix64.
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.below(items.len())]
    }
}

// ----- random tokens -----------------------------------------------------

const KEYWORDS: &[&str] = &["fn", "if", "then", "else", "match", "end", "do", "type", "test", "use", "and", "or", "not", "true", "false"];

const WORDS: &[&str] = &[
    "x",
    "y",
    "n",
    "xs",
    "acc",
    "rest",
    "f",
    "g",
    "_",
    "a",
    "b",
    "print",
    "len",
    "map",
    "filter",
    "fold",
    "sum",
    "sort",
    "text",
    "help",
    "debug",
    "split",
    "join",
    "get",
    "first",
    "range",
    "int",
    "float",
    "round",
    "pow",
    "abs",
    "repeat",
    "unwrap",
    "Some",
    "None",
    "Ok",
    "Err",
    "Circle",
    "Leaf",
    "Node",
    "T",
    "for",
    "while",
    "return",
    "let",
    "null",
    "class",
    "def",
    "élément",
    "日本",
    "x_1",
    "_unused",
    "lenght",
    // The Ruby style.
    ":ok",
    "even?",
    "empty?",
    "unless",
    "puts",
    "select",
    "{ |v|",
    "do |a, b|",
    "||",
    "\"#{x}\"",
];

const NUMBERS: &[&str] = &[
    "0",
    "1",
    "2",
    "3",
    "10",
    "-1",
    "0.5",
    "3.14",
    "1e3",
    "1e400",
    "0.0",
    "-0.0",
    "9223372036854775807",
    "9223372036854775808",
    "-9223372036854775808",
    "0x1f",
    "0xFFFFFFFFFFFFFFFF",
    "0b101",
    "0b2",
    "0x",
    "1_000",
    "1e",
    "1.",
    "007",
    "2.5e-3",
];

const TEXTS: &[&str] = &[
    "\"a\"",
    "\"\"",
    "\"{x}\"",
    "\"é\"",
    "\"\\n\"",
    "\"{\"",
    "\"}\"",
    "\"\\{\"",
    "\"{1 + 2}\"",
    "\"{\"in\"}\"",
    "\"unclosed",
    "\"{x",
    "\"\\q\"",
    "\"\\u{e9}\"",
    "\"\\u{110000}\"",
    "\"👍🏽\"",
    "\"a{}b\"",
    "\"{ # c }\"",
    "\"{\"{\"{1}\"}\"}\"",
    "\"line\nbreak\"",
];

const SYMBOLS: &[&str] = &[
    "+",
    "-",
    "*",
    "/",
    "//",
    "%",
    "**",
    "==",
    "!=",
    "<",
    "<=",
    ">",
    ">=",
    "|>",
    "->",
    "=>",
    "=",
    "..",
    "...",
    ".",
    ",",
    ":",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "|",
    "?",
    "!",
    "&&",
    "||",
    "+=",
    "++",
    ";",
    "# comment",
    "## doc",
    "&",
    "@",
    "$",
    "^",
    "`",
    "'",
    "“",
];

const SPACES: &[&str] = &[" ", "", "\n", "  ", "\t", "\r\n", "\n\n", "\u{feff}", "\u{301}", "\0", "\r", "é", "👍"];

fn token(rng: &mut Rng) -> &'static str {
    match rng.below(10) {
        0..=1 => rng.pick(KEYWORDS),
        2..=4 => rng.pick(WORDS),
        5 => rng.pick(NUMBERS),
        6 => rng.pick(TEXTS),
        _ => rng.pick(SYMBOLS),
    }
}

fn token_soup(rng: &mut Rng) -> String {
    let mut s = String::new();
    for _ in 0..1 + rng.below(60) {
        s.push_str(token(rng));
        s.push_str(if rng.chance(70) { " " } else { rng.pick(SPACES) });
    }
    s
}

// ----- programs built from the grammar --------------------------------------

/// Builds random programs that mostly follow the grammar, so that many of
/// them pass the checker and run.
struct Gen<'a> {
    rng: &'a mut Rng,
    fns: Vec<(String, usize)>,
    fresh: usize,
}

const VALUES: &[&str] = &["x", "y", "n", "xs", "s", "r", "o"];
const PREAMBLE: &str = "x = 3\ny = -2.5\nn = 0\nxs = [1, 2, 3]\ns = \"héllo 👍\"\nr = {name: \"Ada\", age: 36}\no = Some(1)\n";

impl Gen<'_> {
    fn name(&mut self) -> String {
        self.fresh += 1;
        format!("v{}", self.fresh)
    }

    fn atom(&mut self) -> String {
        let r = &mut *self.rng;
        match r.below(14) {
            0 => format!("{}", r.below(12) as i64 - 3),
            1 => r.pick(&["0.5", "-1.5", "1e300", "2.0", "0.0", "float(\"nan\")", "1e-320"]).into(),
            2 => r
                .pick(&[
                    "9223372036854775807",
                    "-9223372036854775808",
                    "4611686018427387904",
                    "18446744073709551616",
                    "-(10 ** 30)",
                    "2 ** 200",
                ])
                .into(),
            3 => r.pick(&["\"\"", "\"a\"", "\"héllo\"", "\"👍🏽\"", "\"a,b,,c\"", "\"e\\u{301}\"", "\" x \"", "\"ß\""]).into(),
            4 => r.pick(&["true", "false", "()", "None", "[]", "{}"]).into(),
            5..=8 => r.pick(VALUES).into(),
            9 => r.pick(&["len", "print", "abs", "is_even", "upper", "sum", "fn(v) = v", "Some", "Ok"]).into(),
            10 => r.pick(&["A", "B(1)", "C(2, \"z\")", "Leaf", "Node(Leaf, 1, Leaf)"]).into(),
            _ => r.pick(&["1", "2", "\"b\"", "[1, \"a\"]", "-1"]).into(),
        }
    }

    fn args(&mut self, n: usize, depth: usize) -> String {
        (0..n).map(|_| self.expr(depth)).collect::<Vec<_>>().join(", ")
    }

    fn expr(&mut self, depth: usize) -> String {
        if depth == 0 || self.rng.chance(25) {
            return self.atom();
        }
        let d = depth - 1;
        match self.rng.below(24) {
            0..=2 => {
                let op = self.rng.pick(&["+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", "<=", ">", ">=", "and", "or", "+"]);
                format!("{} {op} {}", self.expr(d), self.expr(d))
            }
            3 => format!("({})", self.expr(d)),
            4 => format!("{}{}", self.rng.pick(&["-", "not ", "- "]), self.expr(d)),
            5 | 6 => {
                let b = &builtins::BUILTINS[self.rng.below(builtins::BUILTINS.len())];
                let n = if self.rng.chance(85) { b.min + self.rng.below((b.max.min(b.min + 3) - b.min) + 1) } else { self.rng.below(4) };
                format!("{}({})", b.name, self.args(n, d))
            }
            7 => match self.fns.len() {
                0 => self.atom(),
                k => {
                    let (name, arity) = self.fns[self.rng.below(k)].clone();
                    let n = if self.rng.chance(90) { arity } else { self.rng.below(4) };
                    format!("{name}({})", self.args(n, d))
                }
            },
            8 => format!(
                "fn({}) = {}",
                self.rng.pick(&["v", "a, b", "", "[h, ..t]", "_", "v: Int", "v: List(a)", "a: Text, b"]),
                self.expr(d)
            ),
            9 => match self.rng.below(5) {
                0 => format!("if {} then\n  {}\nelse\n  v = {}\n  v\nend", self.expr(d), self.expr(d), self.expr(d)),
                1 => format!("do\n  if {} then print({})\n  {}\nend", self.expr(d), self.expr(d), self.expr(d)),
                _ => format!("if {} then {} else {}", self.expr(d), self.expr(d), self.expr(d)),
            },
            10 => {
                let mut s = format!("match {}\n", self.expr(d));
                for _ in 0..1 + self.rng.below(4) {
                    let guard = if self.rng.chance(20) { format!(" if {}", self.expr(d)) } else { String::new() };
                    s.push_str(&format!("  {}{guard} -> {}\n", self.pattern(2), self.expr(d)));
                }
                if self.rng.chance(60) {
                    s.push_str(&format!("  _ -> {}\n", self.expr(d)));
                }
                s.push_str("end");
                s
            }
            11 => {
                let n = self.rng.below(4);
                let spread = if self.rng.chance(20) { format!(", ..{}", self.expr(d)) } else { String::new() };
                format!("[{}{spread}]", self.args(n, d))
            }
            12 => {
                let k = self.rng.pick(&["name", "age", "a", "type", "\"my key\""]);
                let spread = if self.rng.chance(25) { format!(", ..{}", self.rng.pick(&["r", "{}", "xs"])) } else { String::new() };
                format!("{{{k}: {}{spread}}}", self.expr(d))
            }
            13 => format!("{}.{}", self.expr(d), self.rng.pick(&["name", "age", "x", "len()", "upper()", "map(fn(v) = v)", "value"])),
            14 => format!("{}[{}]", self.expr(d), self.expr(d)),
            15 => {
                let f = self.rng.pick(&["len", "sort", "reverse", "map(fn(v) = v)", "filter(is_even)", "text", "fn(v) = [v]", "first"]);
                format!("{} |> {f}", self.expr(d))
            }
            16 => format!("\"{}{{{}}}{}\"", self.rng.pick(&["", "a ", "é"]), self.expr(d), self.rng.pick(&["", " b", "\\{"])),
            17 => format!("{}..{}", self.expr(d), self.expr(d)),
            18 => format!("{}?", self.expr(d)),
            19 => {
                let v = self.name();
                format!("do\n  {v} = {}\n  {}\nend", self.expr(d), self.rng.pick(&[v.as_str(), "print(1)", "x"]))
            }
            // The Ruby style: blocks, method chains, `unless`, symbols, names ending with `?`.
            20 => match self.rng.below(4) {
                0 => format!("{}.map do |v{}| {} end", self.expr(d), self.typed(), self.expr(d)),
                1 => format!("{}.select {{ |v| {} }}", self.expr(d), self.expr(d)),
                2 => format!("each({}) do |v|\n  {}\nend", self.expr(d), self.expr(d)),
                _ => format!("{}.reduce(0) do |a, b| {} end", self.expr(d), self.expr(d)),
            },
            21 => match self.rng.below(4) {
                0 => format!("unless {} then {} else {}", self.expr(d), self.expr(d), self.expr(d)),
                1 => format!("{}.{}", self.expr(d), self.rng.pick(&["sum", "size", "upcase", "first", "even?", "empty?", "uniq", "to_s"])),
                2 => format!("\"#{{{}}}\"", self.expr(d)),
                _ => self.rng.pick(&[":ok", ":error", "even?(2)", "[:a, :b]"]).into(),
            },
            _ => self.atom(),
        }
    }

    /// A written type (`total: Float = 0.0`): right, wrong, or that does not exist.
    fn ty(&mut self, depth: usize) -> String {
        let leaf = [
            "Int", "Float", "Text", "Bool", "Unit", "Symbol", "List", "Record", "Function", "T", "Tree", "U", "W", "a", "b", "int", "Strng",
        ];
        if depth == 0 || self.rng.chance(40) {
            return self.rng.pick(&leaf).into();
        }
        let d = depth - 1;
        match self.rng.below(9) {
            // A type with parameters: `W(Int)`, or a wrong number of types.
            8 => format!("W({})", if self.rng.chance(80) { self.ty(d) } else { format!("{}, {}", self.ty(d), self.ty(d)) }),
            0 => format!("List({})", self.ty(d)),
            1 => format!("[{}]", self.ty(d)),
            2 => format!("Option({})", self.ty(d)),
            3 => format!("Result({}, {})", self.ty(d), self.ty(d)),
            4 => format!("Dict({}, {})", self.ty(d), self.ty(d)),
            5 => format!("{{name: {}, age: {}}}", self.ty(d), self.ty(d)),
            6 => format!("fn({}) -> {}", self.ty(d), self.ty(d)),
            _ => format!("{}({})", self.rng.pick(&["Set", "Int", "List", "T"]), self.ty(d)),
        }
    }

    /// `: Type` after a name, sometimes.
    fn typed(&mut self) -> String {
        if self.rng.chance(30) {
            format!(": {}", self.ty(2))
        } else {
            String::new()
        }
    }

    fn pattern(&mut self, depth: usize) -> String {
        let leaf = ["_", "p", "0", "-1", "1.5", "\"a\"", "true", "()", "None", "A", "-9223372036854775808", "1..9", "-2.5..0", "\"a\" + _"];
        if depth == 0 {
            return self.rng.pick(&leaf).into();
        }
        let d = depth - 1;
        match self.rng.below(10) {
            0..=2 => self.rng.pick(&leaf).into(),
            3 => format!("Some({})", self.pattern(d)),
            4 => format!("{}({})", self.rng.pick(&["Ok", "Err", "B"]), self.pattern(d)),
            5 => "[]".into(),
            6 => format!("[{}, ..{}]", self.pattern(d), self.rng.pick(&["t", "_", ""])),
            7 => format!("[{}, {}]", self.pattern(d), self.pattern(d)),
            8 => format!("{{{}}}", self.rng.pick(&["name", "age: q", "name, ..", "\"my key\": k"])),
            _ => format!("{} | {}", self.rng.pick(&leaf), self.rng.pick(&leaf)),
        }
    }

    fn item(&mut self) -> String {
        match self.rng.below(13) {
            // Names that change, loops that change them, `return`.
            10 => {
                let v = self.rng.pick(VALUES);
                match self.rng.below(12) {
                    0 => format!("{v} = {}", self.expr(2)),
                    // A part of its value, `break` and `continue`.
                    7 | 8 => {
                        let path = match self.rng.below(5) {
                            0 => format!(".{}", self.rng.pick(&["name", "age", "k", "a"])),
                            1 => format!("[{}]", self.expr(1)),
                            2 => format!("[{}][{}]", self.atom(), self.atom()),
                            3 => format!(".{}[{}]", self.rng.pick(&["name", "k", "a"]), self.atom()),
                            _ => format!("[{}].{}", self.atom(), self.rng.pick(&["name", "age", "a"])),
                        };
                        let op = self.rng.pick(&["=", "=", "=", "+=", "-=", "*=", "/="]);
                        format!("w = {v}\n{v}{path} {op} {}\nprint({v} w)", self.expr(2))
                    }
                    9 => format!(
                        "for v in {} do\n  if {} then continue\n  {v} = {}\n  if {} then break else print(v)\nend",
                        self.expr(2),
                        self.expr(1),
                        self.expr(2),
                        self.expr(1)
                    ),
                    10 => format!(
                        "k = 0\nwhile true do\n  k += 1\n  match {}\n    0 -> continue\n    [a, ..] -> break\n    _ -> {v} = {}\n  end\n  if k > {} then break\nend\nprint(k {v})",
                        self.atom(),
                        self.expr(2),
                        self.rng.below(4)
                    ),
                    11 => format!("for v in [1, 2, 3] do for w in {} do if v == {} then break else {v} = w", self.expr(1), self.atom()),
                    1 => format!("{v} {} {}", self.rng.pick(&["+=", "-=", "*=", "/="]), self.atom()),
                    2 => format!("for v in {} do {v} = {}", self.expr(2), self.expr(2)),
                    3 => format!("for [i v] in enumerate(xs) do\n  if {} then {v} += v else n -= i\n  print(i)\nend", self.expr(1)),
                    4 => format!("k = 0\nwhile k < {} do\n  k += 1\n  {v} = {}\nend\nprint(k)", self.rng.below(5), self.expr(2)),
                    5 => format!("[x y] = [y x]\nmatch {}\n  Some(q) -> {v} = q\n  _ -> {v} += 1\nend", self.expr(2)),
                    _ => format!("while {} do {v} = {}", self.expr(1), self.expr(2)),
                }
            }
            11 => {
                let name = format!("f{}", self.fns.len());
                self.fns.push((name.clone(), 1));
                let (a, b, c, d, e) = (self.expr(2), self.expr(2), self.expr(1), self.expr(2), self.expr(2));
                let stop = self.atom();
                format!(
                    "fn {name}(p)\n  acc = {a}\n  for v in {b} do\n    if {c} then return {d}\n    acc = {e}\n  end\n  while acc == {stop} do acc += 1\n  match p\n    0 -> acc = p\n    _ -> p += 1\n  end\n  [acc p]\nend\nprint({name}({}))",
                    self.expr(2)
                )
            }
            12 => {
                let (g, v) = (self.name(), self.rng.pick(VALUES));
                let (a, b, c) = (self.atom(), self.expr(2), self.expr(2));
                // A function made in a function keeps what it saw; one that
                // changes a name of outside is refused.
                let outside = if self.rng.chance(20) { format!("\nfn h{g}()\n  {v} = {v} + 1\nend") } else { String::new() };
                format!(
                    "fn g{g}(q)\n  c = q\n  keep = fn() = c\n  c += {v}\n  if q == {a} then return keep()\n  [c keep()]\nend\n{v} = {b}\nprint(g{g}({c})){outside}"
                )
            }
            0..=2 => {
                let name = format!("f{}", self.fns.len());
                let arity = self.rng.below(3);
                let mut params: Vec<String> = (0..arity).map(|i| format!("{}{}", ["p", "q", "w"][i], self.typed())).collect();
                self.fns.push((name.clone(), arity));
                // Its last parameters have a default value.
                if self.rng.chance(25) {
                    let first = self.rng.below(arity + 1);
                    params.push(format!("z{}", self.typed()));
                    for p in &mut params[first..] {
                        *p = format!("{p} = {}", self.expr(1));
                    }
                }
                let ret = if self.rng.chance(25) { format!(" -> {}", self.ty(2)) } else { String::new() };
                let body = self.expr(3);
                if arity == 1 && self.rng.chance(40) {
                    // One definition per case, then a recursive general case.
                    let base = self.pattern(1);
                    format!("fn {name}({base}) = {}\nfn {name}(p) = {name}(p - 1)", self.expr(2))
                } else if self.rng.chance(30) {
                    let (v, t) = (self.name(), self.typed());
                    format!("fn {name}({}){ret}\n  {v}{t} = {}\n  {}\nend", params.join(", "), self.expr(2), body)
                } else {
                    format!("fn {name}({}){ret} = {body}", params.join(", "))
                }
            }
            3 | 4 => format!("print({})", self.expr(3)),
            // Calls without parentheses, and what looks like them: `x -1`
            // and `xs [0]` use values, `puts -1` and `puts [1]` call.
            5 => match self.rng.below(8) {
                0 => {
                    let n = self.rng.below(3);
                    format!("print {}, {}", self.rng.pick(VALUES), self.args(n + 1, 2))
                }
                1 if !self.fns.is_empty() => {
                    let (name, arity) = self.fns[self.rng.below(self.fns.len())].clone();
                    match arity {
                        0 => format!("{name}()"),
                        _ => format!("{name} {}", self.args(arity, 2)),
                    }
                }
                2 => format!("puts -{}\nputs [{}]", self.atom(), self.expr(2)),
                3 => "x -1\nxs [0]\nputs x -1, xs [1]".to_string(),
                // In results: branches, cases, the body after `=`.
                5 => format!("print(if {} then puts {} else print {}, x)", self.expr(2), self.expr(2), self.expr(2)),
                6 => format!(
                    "{} = fn(v) = puts v, {}\nmatch {}\n  [a, ..] -> puts a -1\n  v -> print v, xs [0]\nend",
                    self.name(),
                    self.expr(2),
                    self.expr(2)
                ),
                7 => {
                    let h = self.name();
                    format!("fn {h}(p) = if p == x then puts p -1 else print p, {}\n{h} {}", self.expr(2), self.expr(2))
                }
                _ => format!("xs.each do |v| puts v, {} end", self.expr(2)),
            },
            6 => {
                let (v, t) = (self.name(), self.typed());
                format!("{v}{t} = {}", self.expr(3))
            }
            7 => {
                let name = self.name();
                format!("test \"{name}\" = {}", self.expr(2))
            }
            8 => format!("[{}, {}] = {}", self.name(), self.name(), self.expr(2)),
            // A type with parameters, right or wrong, and a value of it.
            9 if self.rng.chance(40) => {
                self.fresh += 1;
                let n = self.fresh;
                let params = self.rng.pick(&["a", "a, b", "a", "x", "item", "a, a", ""]);
                let p = self.rng.pick(&["a", "b", "x"]);
                let t = self.ty(1);
                format!(
                    "type G{n}({params}) = G{n}a | G{n}b(x: {p}, y: {t}, z: G{n}({p}))\nprint(G{n}b({}, {}, G{n}a))",
                    self.expr(1),
                    self.expr(1)
                )
            }
            _ => self.expr(3),
        }
    }

    fn program(&mut self) -> String {
        let mut s = String::from(PREAMBLE);
        s.push_str("type T = A | B(v) | C(v w)\ntype Tree = Leaf | Node(l v r)\ntype U = D(d: Int) | E(e: List(a), f: T)\n");
        s.push_str("type W(a) = W0 | W1(w: a, ws: W(a))\n");
        for _ in 0..1 + self.rng.below(6) {
            s.push_str(&self.item());
            s.push('\n');
        }
        s
    }
}

// ----- built-in functions on edge cases -------------------------------------

/// Values at the limits: the smallest and largest whole numbers, numbers
/// that decimals cannot hold exactly, `nan`, empty and accented texts...
const EDGES: &[&str] = &[
    "0",
    "1",
    "-1",
    "2",
    "7",
    "-7",
    "9223372036854775807",
    "-9223372036854775808",
    "4611686018427387904",
    "9007199254740993",
    "2147483648",
    "0.0",
    "-0.0",
    "0.5",
    "-2.5",
    "1e300",
    "1e-320",
    "1e16",
    "9007199254740992.0",
    "float(\"nan\")",
    "1e400",
    "-1e400",
    "123.456",
    "\"\"",
    "\"a\"",
    "\"ß\"",
    "\"e\\u{301}\"",
    "\"👍🏽\"",
    "\"日本\"",
    "\" a b \"",
    "\"a,b\"",
    "\"42\"",
    "\"-1.5e3\"",
    "\"nan\"",
    "\"9223372036854775808\"",
    "\"\\n\"",
    "\"\\{\"",
    "[]",
    "[1, 2, 3]",
    "[3, 1, 2]",
    "[1, \"a\"]",
    "[[1], [2, 3]]",
    "[1.5, 1]",
    "[float(\"nan\"), 1.0]",
    "[\"b\", \"a\"]",
    "[None, Some(1)]",
    "1..5",
    "[[]]",
    "{}",
    "{a: 1}",
    "{\"my key\": [1]}",
    "{year: 2024, month: 2, day: 29}",
    "{year: 9999, month: 12, day: 31, hour: 23, minute: 59, second: 59, offset: -60}",
    "\"2024-02-29T12:00:00+01:00\"",
    "r",
    "None",
    "Some(0)",
    "Ok(\"x\")",
    "Err(1)",
    "()",
    "true",
    "false",
    "len",
    "fn(v) = v",
    "fn(a b) = a",
    "is_even",
    "xs",
    "s",
];

/// An expression on edge cases. The checker knows the kinds of the values
/// written in the code, and stops most wrong calls with them before running.
/// When `hidden`, every value goes through `hide`, whose result the checker
/// does not know: these mistakes are found while running.
fn edge_expr(rng: &mut Rng, depth: usize, hidden: bool) -> String {
    edge_expr_wrapped(rng, depth, &|v| if hidden { format!("hide({v})") } else { v.to_string() })
}

/// [`edge_expr`], with every value (leaf or call) given to `wrap`. The random
/// draws do not depend on `wrap`: two wraps give the same expression.
fn edge_expr_wrapped(rng: &mut Rng, depth: usize, wrap: &dyn Fn(&str) -> String) -> String {
    if depth == 0 || rng.chance(35) {
        return wrap(rng.pick(EDGES));
    }
    let d = depth - 1;
    let value = match rng.below(10) {
        0..=5 => {
            let b = &builtins::BUILTINS[rng.below(builtins::BUILTINS.len())];
            // Functions that take any number of arguments (`zip`, `max`...) get more of them now and then.
            let extra = if b.max == usize::MAX && rng.chance(30) { 2 + rng.below(4) } else { 2 };
            let n = if rng.chance(90) { b.min + rng.below(b.max.min(b.min + extra) - b.min + 1) } else { rng.below(4) };
            let args: Vec<String> = (0..n).map(|_| edge_expr_wrapped(rng, d, wrap)).collect();
            format!("{}({})", b.name, args.join(", "))
        }
        6 | 7 => {
            let op = rng.pick(&["+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", "<=", ">", ">=", ".."]);
            format!("({} {op} {})", edge_expr_wrapped(rng, d, wrap), edge_expr_wrapped(rng, d, wrap))
        }
        8 => format!("-({})", edge_expr_wrapped(rng, d, wrap)),
        _ => format!("{}[{}]", edge_expr_wrapped(rng, d, wrap), edge_expr_wrapped(rng, d, wrap)),
    };
    wrap(&value)
}

/// Half of these programs are checked with their values in plain sight, the
/// other half run with their values hidden from the checker.
fn edge_program(rng: &mut Rng) -> String {
    let hidden = rng.chance(50);
    format!("{PREAMBLE}fn hide(v) = v\nprint({})\n", edge_expr(rng, 3, hidden))
}

// ----- mutations of existing code -------------------------------------------

fn seeds() -> &'static Vec<String> {
    static SEEDS: OnceLock<Vec<String>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut out = Vec::new();
        for dir in ["examples", "examples/modules"] {
            let mut files: Vec<_> = std::fs::read_dir(root.join(dir)).unwrap().flatten().map(|e| e.path()).collect();
            files.sort();
            for f in files.into_iter().filter(|f| f.extension().is_some_and(|e| e == "ry")) {
                out.push(std::fs::read_to_string(f).unwrap());
            }
        }
        let mut tests: Vec<_> = std::fs::read_dir(root.join("tests")).unwrap().flatten().map(|e| e.path()).collect();
        tests.sort();
        for f in tests.into_iter().filter(|f| f.extension().is_some_and(|e| e == "rs")) {
            out.extend(code_in_tests(&std::fs::read_to_string(f).unwrap()));
        }
        assert!(out.len() > 50, "too few seeds: {}", out.len());
        out
    })
}

/// The Rythme code given to `ok(...)`, `fails(...)`, `warns(...)` and `-e` in the tests.
fn code_in_tests(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for marker in ["ok(\"", "fails(\"", "warns(\"", "\"-e\", \""] {
        let mut rest = src;
        while let Some(i) = rest.find(marker) {
            rest = &rest[i + marker.len()..];
            let mut code = String::new();
            let mut chars = rest.chars();
            while let Some(c) = chars.next() {
                match c {
                    '"' => break,
                    '\\' => match chars.next() {
                        Some('n') => code.push('\n'),
                        Some('t') => code.push('\t'),
                        Some('r') => code.push('\r'),
                        Some('0') => code.push('\0'),
                        Some('u') => {
                            let hex: String = chars.by_ref().skip(1).take_while(|&c| c != '}').collect();
                            code.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
                        }
                        Some(other) => code.push(other),
                        None => break,
                    },
                    c => code.push(c),
                }
            }
            if !code.is_empty() {
                out.push(code);
            }
        }
    }
    out
}

/// The start of the character at byte `i` of `s`.
fn floor(s: &str, mut i: usize) -> usize {
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// A random position in `s` where a character starts.
fn boundary(rng: &mut Rng, s: &str) -> usize {
    floor(s, rng.below(s.len() + 1))
}

fn mutate(rng: &mut Rng, src: &str) -> String {
    let mut s = src.to_string();
    for _ in 0..1 + rng.below(4) {
        let a = boundary(rng, &s);
        let b = boundary(rng, &s);
        let (lo, hi) = (a.min(b), a.max(b));
        // Short ranges: mutations stay local.
        let hi = floor(&s, hi.min(lo + 1 + rng.below(40)));
        match rng.below(9) {
            0 => s.replace_range(lo..hi, ""),
            1 => {
                let part = s[lo..hi].to_string();
                s.insert_str(hi, &part);
            }
            2 | 3 => s.insert_str(a, token(rng)),
            4 => s.replace_range(lo..hi, token(rng)),
            5 => s.insert_str(a, rng.pick(SPACES)),
            6 => s.truncate(a),
            7 => {
                let other = &seeds()[rng.below(seeds().len())];
                let x = boundary(rng, other);
                let y = boundary(rng, other);
                s.insert_str(a, &other[x.min(y)..x.max(y)]);
            }
            _ => {
                // Swap two lines.
                let mut lines: Vec<&str> = s.split('\n').collect();
                if lines.len() > 1 {
                    let i = rng.below(lines.len());
                    let j = rng.below(lines.len());
                    lines.swap(i, j);
                }
                s = lines.join("\n");
            }
        }
    }
    s
}

/// Mutations may create huge numbers: a range or a `repeat` of billions of
/// elements is refused with an error, but tens of millions are allowed and
/// would make the fuzzing slow. Whole numbers between 10 000 and 10^15 are
/// cut down.
fn tame(src: String) -> String {
    let mut out = String::with_capacity(src.len());
    let mut digits = String::new();
    let flush = |digits: &mut String, out: &mut String| {
        if digits.len() > 4 && digits.len() < 16 {
            out.push_str(&digits[..2]);
        } else {
            out.push_str(digits);
        }
        digits.clear();
    };
    for c in src.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
        } else {
            flush(&mut digits, &mut out);
            out.push(c);
        }
    }
    flush(&mut digits, &mut out);
    out
}

// ----- running a case --------------------------------------------------------

thread_local! {
    static CHANNELS: std::cell::Cell<u32> = const { std::cell::Cell::new(1) };
}

/// Another run begins: its channels are numbered from 1.
fn first_channel() {
    CHANNELS.set(1);
}

/// Built-in functions that touch the world outside of the program are
/// replaced: no files or folders, no keyboard, no `exit`, no output, no
/// clock (`time`, `now` and `today` give fixed values), no environment
/// variables, no command line (`args` and `options` see no words), no network,
/// no terminal (`style` gives its text, the keys and the size an `Err`), and
/// above all no other program (`run`, `ask`).
fn sandbox() -> &'static Vec<&'static Builtin> {
    static SANDBOX: OnceLock<Vec<&'static Builtin>> = OnceLock::new();
    fn quiet(_: &mut Interp, a: &[Value], _: Span) -> Fallible<Value> {
        for v in a {
            let _ = v.display();
        }
        Ok(Value::Unit)
    }
    fn same(_: &mut Interp, a: &[Value], _: Span) -> Fallible<Value> {
        let _ = a[0].repr();
        Ok(a[0].clone())
    }
    /// `shuffle` without chance: the interpreter and the stepper must agree.
    fn unshuffled(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        match &a[0] {
            Value::List(_) => Ok(a[0].clone()),
            _ => (builtins::lookup("shuffle").unwrap().func)(it, a, span),
        }
    }
    fn empty_text(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(Value::text(""))
    }
    fn no_file(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(it.err(Value::text("no files while fuzzing")))
    }
    fn number(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(Value::Int(4))
    }
    fn no_lines(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(it.ok(Value::list(Vec::new())))
    }
    fn no_variable(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(it.none())
    }
    /// The clock always says 29 February 2024, 12:34:56, one hour ahead of UTC.
    fn moment(fields: &[(&str, i64)]) -> Value {
        let mut r = Record::new();
        for &(k, v) in fields {
            r.set(Rc::from(k), Value::Int(v));
        }
        Value::Record(Rc::new(r))
    }
    fn fixed_now(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(moment(&[("year", 2024), ("month", 2), ("day", 29), ("hour", 12), ("minute", 34), ("second", 56), ("offset", 60)]))
    }
    fn fixed_today(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
        Ok(moment(&[("year", 2024), ("month", 2), ("day", 29)]))
    }
    /// The draws of chance from a fixed seed: the interpreter and the stepper agree.
    fn seeded(name: &str, it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        it.seed_random(7);
        (builtins::lookup(name).unwrap().func)(it, a, span)
    }
    fn normal(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        seeded("random_normal", it, a, span)
    }
    fn weighted(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        seeded("random_choice_weighted", it, a, span)
    }
    fn split(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        seeded("train_test_split", it, a, span)
    }
    fn identifier(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        seeded("uuid", it, a, span)
    }
    /// `sleep` checks its argument like the real one, but never waits: the edge
    /// values hold numbers of seconds that would outlast the test.
    fn no_wait(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        let real = builtins::lookup("sleep").unwrap().func;
        match a.first() {
            Some(Value::Int(n)) if *n > 0 => real(it, &[Value::Int(0)], span),
            Some(Value::Big(n)) if !n.is_negative() => real(it, &[Value::Int(0)], span),
            Some(Value::Float(x)) if *x > 0.0 => real(it, &[Value::Int(0)], span),
            _ => real(it, a, span),
        }
    }
    /// The first channel of a program is `Channel(1)`, whatever ran before
    /// ([`first_channel`]).
    fn numbered_channel(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
        rythme::tasks::numbered(it, a, span, || CHANNELS.replace(CHANNELS.get() + 1))
    }
    let fakes: [(&str, builtins::BuiltinFn); 48] = [
        ("channel", numbered_channel),
        ("print", quiet),
        ("debug", same),
        ("input", empty_text),
        ("input_lines", no_lines),
        ("exit", quiet),
        ("time", number),
        ("random", number),
        ("shuffle", unshuffled),
        ("env", no_variable),
        ("read_file", no_file),
        ("write_file", no_file),
        ("append_file", no_file),
        ("file_exists", number),
        ("file_info", no_file),
        ("list_folder", no_file),
        ("create_folder", no_file),
        ("delete_file", no_file),
        ("copy_file", no_file),
        ("move_file", no_file),
        ("find_files", no_file),
        ("read_bytes", no_file),
        ("write_bytes", no_file),
        ("current_folder", no_file),
        ("temp_folder", no_file),
        ("run", no_file),
        ("ask", no_file),
        ("now", fixed_now),
        ("today", fixed_today),
        ("random_normal", normal),
        ("random_choice_weighted", weighted),
        ("train_test_split", split),
        ("http_get", no_file),
        ("http_post", no_file),
        ("http_request", no_file),
        ("sleep", no_wait),
        ("uuid", identifier),
        ("serve", no_file),
        ("read_key", no_file),
        ("read_key_timeout", no_file),
        ("terminal_size", no_file),
        ("clear_screen", quiet),
        ("move_cursor", quiet),
        ("hide_cursor", quiet),
        ("show_cursor", quiet),
        ("draw_screen", quiet),
        ("style", same),
        ("save_png", no_file),
    ];
    SANDBOX.get_or_init(|| {
        fakes
            .iter()
            .map(|&(name, func)| {
                let real = builtins::lookup(name).unwrap_or_else(|| panic!("no built-in `{name}`"));
                &*Box::leak(Box::new(Builtin { func, ..*real }))
            })
            .collect()
    })
}

/// A new built-in function that starts a program, writes a file... must have
/// its stand-in above before the fuzzing calls it.
#[test]
fn everything_outside_of_the_program_is_replaced() {
    use rythme::builtins::{outside, Outside};
    let missing: Vec<&str> = builtins::BUILTINS
        .iter()
        .filter(|b| outside(b) == Outside::Talks && !sandbox().iter().any(|s| s.name == b.name))
        .map(|b| b.name)
        .collect();
    // (A window opens only when the program shows one, and never in the sandbox.)
    // `read` is one of the functions replaced (`read_file`, `http_get`).
    assert_eq!(missing, ["read", "play", "app"]);
}

fn sandboxed_interp() -> Interp {
    first_channel();
    let mut it = Interp::new();
    // (Whatever a stand-in forgets touches no file and starts no program.)
    it.sandboxed = true;
    for b in sandbox() {
        it.globals.insert(Sym::new(b.name), Value::Builtin(b));
    }
    it.set_step_limit(STEPS);
    it
}

fn check_span(span: Span, file: u32, src: &str, what: &str) -> Result<(), String> {
    let (start, end) = (span.start as usize, span.end as usize);
    if span.file != file || start > end || end > src.len() || !src.is_char_boundary(start) || !src.is_char_boundary(end) {
        return Err(format!("{what} span {start}..{end} (file {}) is not inside the code ({} bytes)", span.file, src.len()));
    }
    Ok(())
}

fn check_diag(d: &Diagnostic, file: u32, src: &str) -> Result<(), String> {
    let context = || format!("[{}] {}", d.code, d.message);
    if d.message.trim().is_empty() {
        return Err(format!("empty message {}", context()));
    }
    if !d.code.is_empty() && !help::CODES.contains(&d.code) {
        return Err(format!("unknown code {}", context()));
    }
    if let Some(span) = d.span {
        check_span(span, file, src, "main").map_err(|e| format!("{e}: {}", context()))?;
    }
    for (span, _) in &d.secondary {
        check_span(*span, file, src, "secondary").map_err(|e| format!("{e}: {}", context()))?;
    }
    for (_, span) in &d.trace {
        check_span(*span, file, src, "trace").map_err(|e| format!("{e}: {}", context()))?;
    }
    let plain = d.render(false);
    let _ = d.render(true);
    if !plain.contains(d.message.lines().next().unwrap_or("")) {
        return Err(format!("the rendered message lost its text: {}", context()));
    }
    Ok(())
}

/// How far a program went.
#[derive(Clone, Copy)]
enum Stage {
    Lexer,
    Parser,
    Checker,
    RunError,
    Ran,
}

/// Lexes, parses, checks and runs `src` the way `rythme` does.
fn pipeline(src: &str) -> Result<Stage, String> {
    let file = source::add("fuzz.ry", src);
    let lexed = match lexer::lex(src, file) {
        Ok(l) => l,
        Err(d) => return check_diag(&d, file, src).map(|_| Stage::Lexer),
    };
    let items = match parser::parse(lexed) {
        Ok(items) => items,
        Err(d) => return check_diag(&d, file, src).map(|_| Stage::Parser),
    };
    let mut interp = sandboxed_interp();
    // One program in four is checked and run as in the REPL (names can be defined again).
    let repl = src.len().is_multiple_of(4);
    let diags = check::check(&items, &Knowledge::from_interp(&interp), repl);
    for d in &diags {
        check_diag(d, file, src)?;
    }
    if diags.iter().any(|d| d.is_error()) {
        return Ok(Stage::Checker);
    }
    let mut stage = Stage::Ran;
    let _ = io::take_captured();
    io::capture();
    let ran = interp.exec_items(&items, if repl { Mode::Repl } else { Mode::Run });
    let printed = io::take_captured();
    io::capture();
    match &ran {
        Ok(Some(v)) => {
            let _ = (v.repr(), v.describe());
        }
        Ok(None) => {}
        Err(d) => {
            check_diag(d, file, src)?;
            stage = Stage::RunError;
        }
    }
    if !repl {
        same_as_the_stepper(&items, &printed, ran.as_ref().err().map(|d| &**d), file, src)?;
    }
    if items.iter().any(|it| matches!(it, Item::Test(..))) {
        let mut interp = sandboxed_interp();
        match interp.exec_items(&items, Mode::Test) {
            Err(d) => check_diag(&d, file, src)?,
            Ok(_) => {
                for test in std::mem::take(&mut interp.tests) {
                    if let Err(d) = interp.eval_test(&test) {
                        check_diag(&d, file, src)?;
                    }
                }
            }
        }
    }
    Ok(stage)
}

/// Whether a message says that a run reached its limits (number of calls or
/// steps, depth), in any language.
fn stopped_by_a_limit(message: &str) -> bool {
    const LIMITS: [(&str, &str); 4] = [
        ("the program was stopped: this loop goes on for longer than allowed for this run", "le programme a été arrêté"),
        ("the program was stopped: it made more calls than allowed for this run", "le programme a été arrêté"),
        (
            "this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)",
            "ce calcul est devenu trop profond",
        ),
        ("the evaluation was stopped after {limit} steps: does it ever end?", "l'évaluation a été arrêtée après"),
    ];
    let start = |text: &'static str| text.split('{').next().unwrap_or(text);
    let translated =
        lang::LANGUAGES.iter().flat_map(|l| l.texts.iter()).filter(|(en, _)| LIMITS.iter().any(|(e, _)| e == en)).map(|(_, tr)| start(tr));
    LIMITS.iter().flat_map(|(en, fr)| [start(en), *fr]).chain(translated).any(|w| !w.is_empty() && message.starts_with(w))
}

/// `rythme steps` has an evaluator of its own: it must print the same and stop
/// with the same error as the interpreter, unless one of them reached its
/// limits (number of calls or steps, depth).
fn same_as_the_stepper(items: &[Item], printed: &str, error: Option<&Diagnostic>, file: u32, src: &str) -> Result<(), String> {
    let limited = |d: &Diagnostic| d.code == "E014" || stopped_by_a_limit(&d.message);
    // What `help` prints is in the language of the messages, which the threads
    // of a long session change while others run.
    if error.is_some_and(limited) || src.contains("help") {
        return Ok(());
    }
    // Code that is no longer shown runs in one step: it must give the same too.
    for max_steps in [200, 4] {
        let mut interp = sandboxed_interp();
        let opts = steps::Options { show: false, limit: 100_000, max_steps, ..steps::Options::default() };
        let stepped = steps::run_items(&mut interp, items, opts, 0, false);
        let stepped_printed = io::take_captured();
        io::capture();
        if let Err(d) = &stepped {
            check_diag(d, file, src)?;
            if limited(d) {
                return Ok(());
            }
        }
        // The code and the place: the language of the messages may change while the threads of a long session run.
        let message = |e: Option<&Diagnostic>| e.map(|d| format!("[{}] {:?}", d.code, d.span));
        if stepped_printed != printed || message(stepped.as_ref().err().map(|d| &**d)) != message(error) {
            return Err(format!(
                "the stepper differs from the interpreter: it printed {stepped_printed:?} and ended with {:?}, instead of {printed:?} and {:?}",
                message(stepped.as_ref().err().map(|d| &**d)),
                message(error)
            ));
        }
    }
    Ok(())
}

/// Runs one program; `Err` describes what went wrong.
fn run_case(src: &str) -> Result<Stage, String> {
    io::capture();
    let r = std::panic::catch_unwind(AssertUnwindSafe(|| pipeline(src)));
    let _ = io::take_captured();
    match r {
        Ok(r) => r,
        Err(payload) => {
            let msg = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            Err(format!("panic: {msg}"))
        }
    }
}

/// The program of case number `i` for `seed`.
fn case(seed: u64, i: u64) -> String {
    let mut rng = Rng(seed ^ i.wrapping_mul(0x2545_F491_4F6C_DD1D));
    match rng.below(12) {
        0..=1 => token_soup(&mut rng),
        2..=4 => Gen { rng: &mut rng, fns: Vec::new(), fresh: 0 }.program(),
        5..=7 => edge_program(&mut rng),
        8 => {
            let program = Gen { rng: &mut rng, fns: Vec::new(), fresh: 0 }.program();
            tame(mutate(&mut rng, &program))
        }
        _ => {
            let seed = seeds()[rng.below(seeds().len())].clone();
            tame(mutate(&mut rng, &seed))
        }
    }
}

type Failure = (u64, String, String);

/// Runs `cases` programs from `first` on a thread with a large stack (deep
/// recursion is part of the game). Returns the failures, and how many
/// programs stopped at each stage.
fn fuzz(seed: u64, first: u64, cases: u64, fixed: Option<Lang>) -> (Vec<Failure>, [u64; 5]) {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            rythme::interp::set_stack_budget(768 << 20);
            let mut failures = Vec::new();
            let mut stages = [0; 5];
            // Every language in turn: each one's messages must point inside the code.
            let langs: Vec<Lang> = Lang::all().collect();
            for i in first..first + cases {
                let src = case(seed, i);
                lang::set(fixed.unwrap_or(langs[(i % langs.len() as u64) as usize]));
                match run_case(&src) {
                    Ok(stage) => stages[stage as usize] += 1,
                    Err(e) => failures.push((i, src, e)),
                }
            }
            (failures, stages)
        })
        .unwrap()
        .join()
        .unwrap()
}

fn report(seed: u64, failures: &[Failure]) {
    if failures.is_empty() {
        return;
    }
    let mut msg = format!("{} failing case(s) (seed {seed}); the shortest of each kind:\n", failures.len());
    let mut kinds: Vec<&Failure> = Vec::new();
    for f in failures {
        match kinds.iter_mut().find(|k| k.2 == f.2) {
            Some(k) if k.1.len() > f.1.len() => *k = f,
            Some(_) => {}
            None => kinds.push(f),
        }
    }
    for (i, src, e) in kinds.into_iter().take(20) {
        msg.push_str(&format!("\n--- case {i}: {e}\n{src:?}\n"));
    }
    panic!("{msg}");
}

#[test]
fn random_programs_never_crash_or_hang() {
    let seed = 0x0052_5954_4D45;
    let (failures, stages) = fuzz(seed, 0, 4000, None);
    report(seed, &failures);
    // The generators must keep reaching every stage.
    assert!(stages.iter().all(|&n| n > 100), "programs stopped by the lexer, parser, checker, at run time, or ran: {stages:?}");
}

/// A long session; the seed and the number of cases come from the environment.
#[test]
#[ignore]
fn long_fuzzing_session() {
    let seed = std::env::var("RYTHME_FUZZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let cases: u64 = std::env::var("RYTHME_FUZZ_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(200_000);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()) as u64;
    // Fresh threads every 20 000 cases: each keeps the files and names it saw.
    let batch = 20_000.min(cases);
    let mut failures = Vec::new();
    let mut stages = [0; 5];
    let mut next = 0;
    let langs: Vec<Lang> = Lang::all().collect();
    while next < cases {
        // The language is shared by the threads: one per round, so that the
        // interpreter and the stepper of a program use the same one.
        let round_lang = langs[(next / (threads * batch)) as usize % langs.len()];
        let handles: Vec<_> = (0..threads)
            .map(|t| next + t * batch)
            .filter(|&start| start < cases)
            .map(|start| std::thread::spawn(move || fuzz(seed, start, batch.min(cases - start), Some(round_lang))))
            .collect();
        next += threads * batch;
        for h in handles {
            let (f, s) = h.join().unwrap();
            failures.extend(f);
            stages.iter_mut().zip(s).for_each(|(a, b)| *a += b);
        }
        eprintln!("{} cases, {} failures; lexer/parser/checker/run error/ran: {stages:?}", next.min(cases), failures.len());
    }
    report(seed, &failures);
}

// ----- inputs that made Rythme fail, found by fuzzing -------------------------

#[track_caller]
fn survives(src: &str) {
    let failures = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn({
            let src = src.to_string();
            move || {
                rythme::interp::set_stack_budget(768 << 20);
                Lang::all()
                    .filter_map(|l| {
                        lang::set(l);
                        run_case(&src).err()
                    })
                    .collect::<Vec<_>>()
            }
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(failures.is_empty(), "{src:?}: {failures:?}");
}

#[test]
fn inputs_found_by_fuzzing() {
    for src in [
        // A name before `=>` (or a field before `=`) after a character of several bytes.
        "sum👍filter => 1",
        "{a👍b = 1}",
        // Long chains of operators and calls (the tree was too deep for the stack).
        &format!("x = {}", ["1"; 5000].join(" + ")),
        &format!("x = 1{}", "?".repeat(5000)),
        &format!("x = abs{}", "(1)".repeat(5000)),
        &format!("x = 1{}", ".abs()".repeat(5000)),
        &format!("x = {}", ["2"; 5000].join(" ** ")),
        &format!("x = {}1{}", "abs(".repeat(5000), ")".repeat(5000)),
        &format!("x = {}", "fn f()\n".repeat(3000)),
        // `fail` with an empty message gave an error without any text.
        "fail(\"\")",
        "fail(\"\\n\")",
        // The fixes of `x => ...` and `xs[a:b]` cut a name after a character of several bytes.
        "test \"\\n\" &&é/ ! \"a{}b\" x_1 \"a\" unwrap / ( \"unclosed (👍pow => g 日本 ? type x  1\t",
        "x = 3\ny = -2.5\nn = 0\nxs = [1, 2, 3]\ns = \"héllo 👍[1, 2, 3\"\nr = {name: \"Ada\", age: 36}\no = Soname: \"Ada\", age: 36}\no = Some(1)\ntype T = A | B(v) | C(v w)\ntype Tree = Leaf | Node(l v r)\ntype U = D(d: Int) | E(e: List(a), f: T)\ntype W(a) = W0 | W1(w: a, ws: W(a))\n[v1, v2] = [-()]\nprint([1 \"a\"])\ntest \"v3\" = unless xs % \"a,b,,c\" then not 2 else o |> text\nv4 = \"b\"[s]\nputs -\"a,b,,c\"\nputs [index_of(\"b\" C(2 \"z\")) |> reverse]\nv5 = match n |> map(fn(v) = v) >= s\n  Err({\"my key\": k}) -> 8\n  {name} -> -1\n  [B(_), ..] -> (if 2.0 then B(1) else xs)\n  B(A | ()) -> \"a {- \"b\"} b\"\nend\n",
    ] {
        survives(src);
    }
}

// ----- the checker never rejects a program that runs ---------------------------

/// The same expression twice: once with its values in plain sight, once with
/// every value hidden from the checker by `hide`. When the hidden one runs
/// without an error, the plain one is a correct program: the checker must not
/// stop it (it has zero false positives). `Err` gives the program and the
/// message of the checker.
fn checker_agrees(seed: u64, i: u64) -> Result<(), String> {
    let mut rng = Rng(seed ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let depth = 1 + rng.below(3);
    let (mut plain_rng, mut hidden_rng) = (rng.clone(), rng);
    let program = |e: String| format!("{PREAMBLE}fn hide(v) = v\nprint({e})\n");
    let plain = edge_expr_wrapped(&mut plain_rng, depth, &|v| format!("({v})"));
    let hidden = program(edge_expr_wrapped(&mut hidden_rng, depth, &|v| format!("hide({v})")));
    // The sandbox's stand-ins for files, clock, network... accept anything.
    if sandbox().iter().any(|b| b.name != "channel" && plain.contains(&format!("{}(", b.name))) {
        return Ok(());
    }
    let plain = program(plain);
    let errors = |src: &str| -> Option<(Vec<Item>, Vec<Diagnostic>)> {
        let file = source::add("agree.ry", src);
        let items = parser::parse(lexer::lex(src, file).ok()?).ok()?;
        let diags = check::check(&items, &Knowledge::from_interp(&sandboxed_interp()), false);
        Some((items, diags.into_iter().filter(|d| d.is_error()).collect()))
    };
    let Some((_, mut wrong)) = errors(&plain) else { return Ok(()) };
    // A function given to a built-in function that it can never accept is
    // reported, even when the list it would be called on may be empty (or
    // the Option `None`, or the regex find nothing): it is a mistake waiting
    // for data. Only a list known to be empty (`[]`) keeps the checker quiet.
    wrong.retain(|d| !d.message.starts_with("the function given to") && !d.message.contains("argument(s) to this function"));
    if wrong.is_empty() {
        return Ok(());
    }
    let Some((items, hidden_wrong)) = errors(&hidden) else { return Ok(()) };
    if !hidden_wrong.is_empty() {
        return Ok(());
    }
    io::capture();
    let ran = sandboxed_interp().exec_items(&items, Mode::Run);
    let _ = io::take_captured();
    match ran {
        Ok(_) => Err(format!("{plain}\nruns, but the checker says: [{}] {}", wrong[0].code, wrong[0].message)),
        Err(_) => Ok(()),
    }
}

fn agreement(seed: u64, first: u64, cases: u64) -> Vec<String> {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            rythme::interp::set_stack_budget(768 << 20);
            lang::set(Lang::En);
            let mut failures = Vec::new();
            for i in first..first + cases {
                match std::panic::catch_unwind(AssertUnwindSafe(|| checker_agrees(seed, i))) {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => failures.push(e),
                    Err(_) => failures.push(format!("case {i}: panic")),
                }
            }
            failures
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn the_checker_never_rejects_what_runs() {
    let cases: u64 = std::env::var("RYTHME_AGREE_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(4000);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) as u64;
    let per = cases.div_ceil(threads);
    let handles: Vec<_> = (0..threads).map(|t| std::thread::spawn(move || agreement(11, t * per, per))).collect();
    let mut failures: Vec<String> = handles.into_iter().flat_map(|h| h.join().unwrap()).collect();
    failures.sort_by_key(|f| f.len());
    failures.dedup_by(|a, b| a.lines().last() == b.lines().last());
    assert!(
        failures.is_empty(),
        "{} false positive(s), the shortest of each kind:\n\n{}",
        failures.len(),
        failures.iter().take(30).cloned().collect::<Vec<_>>().join("\n\n")
    );
}

// ----- names that change ------------------------------------------------------

/// Kinds of values: one way to write a value of each, and lines that work
/// on a name `a` holding one (each prints something, and never fails).
const KINDS: &[(&str, &[&str])] = &[
    ("7", &["print(@ + 1)", "print(@ % 2 == 0)", "print(abs(@) * 2)", "print(@ - 1 < 3)", "@ += 2", "@ *= 3", "@ -= 1"]),
    ("\"abc\"", &["print(upper(@))", "print(len(@))", "print(@ + \"!\")", "print(@[0])", "@ += \"d\"", "@ += 1"]),
    (
        "[4 5 6]",
        &[
            "print(len(@))",
            "print(first(@))",
            "print(map(@ fn(v) = v + 1))",
            "print(@[0] + 1)",
            "print(sum(@))",
            "@ = push(@ 7)",
            "@[0] = 9",
            "@[-1] += 1",
        ],
    ),
    (
        "{name: \"Ada\" age: 36}",
        &[
            "print(@.name)",
            "print(@.age + 1)",
            "print(upper(@.name))",
            "@ = {..@ age: 37}",
            "@.age += 1",
            "@.town = 3",
            "@[\"name\"] = \"Bob\"",
        ],
    ),
    ("fn(v) = v * 2", &["print(@(2))", "print(map([1 2] @))", "print(@(1) + 1)"]),
    ("true", &["print(not @)", "print(@ and true)", "if @ then print(\"yes\")", "@ = not @ or true"]),
    ("Some(3)", &["print(unwrap_or(@ 0) + 1)", "print(is_some(@))", "match @\n  Some(v) -> print(v + 1)\n  None -> print(0)\nend"]),
    ("2.5", &["print(@ * 2)", "print(round(@))", "print(@ < 3)", "@ /= 2", "@ += 0.5"]),
];

/// A program whose every line runs, and where the names `a` and `b` get
/// values of other kinds in every way the language has: at the top level
/// and in a function, directly, in a branch, in a loop, in a case, through
/// a pattern. After each change come lines that only work on the new kind.
fn changing_program(rng: &mut Rng) -> String {
    fn uses(rng: &mut Rng, name: &str, kind: usize, indent: &str, out: &mut String) {
        for _ in 0..1 + rng.below(3) {
            let line = rng.pick(KINDS[kind].1).replace('@', name);
            for l in line.lines() {
                out.push_str(indent);
                out.push_str(l);
                out.push('\n');
            }
        }
    }
    fn body(rng: &mut Rng, indent: &str, mut kinds: [usize; 2], out: &mut String) {
        let top = indent.is_empty();
        let names = ["a", "b"];
        for step in 0..2 + rng.below(5) {
            let n = rng.below(2);
            let name = names[n];
            let kind = rng.below(KINDS.len());
            let value = KINDS[kind].0;
            let i = indent;
            match rng.below(15) {
                10 => out.push_str(&format!(
                    "{i}p{step} = {{x: 0 ys: [1 [2 3]]}}\n{i}q{step} = p{step}\n{i}p{step}.x = {value}\n{i}p{step}.ys[hide(1)][-1] = p{step}.x\n\
                     {i}print(q{step} p{step})\n{i}{name} = p{step}.ys[1][1]\n"
                )),
                11 => out.push_str(&format!(
                    "{i}d{step} = dict([[1 0]])\n{i}for i{step} in 1..3 do\n{i}  if i{step} == 2 then continue\n{i}  d{step}[i{step}] = {value}\n{i}end\n\
                     {i}{name} = d{step}[3]\n"
                )),
                12 => out.push_str(&format!(
                    "{i}while true do\n{i}  {name} = {value}\n{i}  if hide(true) then break\n{i}  {name} = 0\n{i}end\n"
                )),
                13 => out.push_str(&format!("{i}fn give{step}(n v = {value}) = if n == 0 then v else 0\n{i}{name} = give{step}(0)\n")),
                0 | 1 => out.push_str(&format!("{i}{name} = {value}\n")),
                2 => out.push_str(&format!("{i}if hide(true) then {name} = {value}\n")),
                3 => out.push_str(&format!("{i}if hide(1) > 0 then\n{i}  {name} = {value}\n{i}end\n")),
                4 => out.push_str(&format!("{i}for i{step} in 1..2 do {name} = {value}\n")),
                5 => out
                    .push_str(&format!("{i}for i{step} in [1 2] do\n{i}  if i{step} == 2 then {name} = {value} else {name} = 0\n{i}end\n")),
                6 => out.push_str(&format!("{i}k{step} = 0\n{i}while k{step} < 2 do\n{i}  {name} = {value}\n{i}  k{step} += 1\n{i}end\n")),
                7 => out.push_str(&format!("{i}match hide(Some(1))\n{i}  Some(_) -> {name} = {value}\n{i}  None -> print(0)\n{i}end\n")),
                8 => {
                    let other = rng.below(KINDS.len());
                    out.push_str(&format!(
                        "{i}[a b] = [{} {}]\n",
                        if n == 0 { value } else { KINDS[other].0 },
                        if n == 1 { value } else { KINDS[other].0 }
                    ));
                    kinds[1 - n] = other;
                }
                9 => {
                    // A function reads the names of the top level when it runs;
                    // made in a function, it keeps what the names of that function were.
                    let old = if top { kind } else { kinds[n] };
                    out.push_str(&format!("{i}keep{step} = fn() = {name}\n{i}{name} = {value}\n{i}old{step} = keep{step}()\n"));
                    uses(rng, &format!("old{step}"), old, indent, out);
                }
                _ => {
                    // The two names exchange their values.
                    out.push_str(&format!("{i}[a b] = [b a]\n"));
                    kinds.swap(0, 1);
                    uses(rng, names[1 - n], kinds[1 - n], indent, out);
                    continue;
                }
            }
            kinds[n] = kind;
            uses(rng, name, kind, indent, out);
            if rng.chance(30) {
                uses(rng, names[1 - n], kinds[1 - n], indent, out);
            }
        }
    }
    let mut out = String::from("fn hide(v) = v\n");
    let kinds = [rng.below(KINDS.len()), rng.below(KINDS.len())];
    if rng.chance(50) {
        out.push_str(&format!("a = {}\nb = {}\n", KINDS[kinds[0]].0, KINDS[kinds[1]].0));
        body(rng, "", kinds, &mut out);
    } else {
        // The same in a function: its parameters are names like the others.
        out.push_str("fn work(a b)\n");
        body(rng, "  ", kinds, &mut out);
        out.push_str(&format!(
            "  if hide(false) then return 0\n  print(\"done\")\nend\nwork({} {})\n",
            KINDS[kinds[0]].0, KINDS[kinds[1]].0
        ));
    }
    out
}

/// The checker follows no name that changes: on such programs, which run
/// to their end, it reports no error, and the stepper prints the same.
#[test]
fn names_that_change_never_fool_the_checker() {
    let cases: u64 = std::env::var("RYTHME_CHANGE_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
    let failures: Vec<String> = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            rythme::interp::set_stack_budget(768 << 20);
            lang::set(Lang::En);
            let mut failures = Vec::new();
            for i in 0..cases {
                let mut rng = Rng(0x4348_4e47 ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let src = changing_program(&mut rng);
                let file = source::add("change.ry", &src);
                let items = match lexer::lex(&src, file).and_then(parser::parse) {
                    Ok(items) => items,
                    Err(d) => {
                        failures.push(format!("{src}\nis not read: {}", d.message));
                        continue;
                    }
                };
                let diags = check::check(&items, &Knowledge::from_interp(&sandboxed_interp()), false);
                if let Some(d) = diags.iter().find(|d| d.is_error()) {
                    failures.push(format!("{src}\nthe checker says: [{}] {}", d.code, d.message));
                    continue;
                }
                io::capture();
                let ran = sandboxed_interp().exec_items(&items, Mode::Run);
                let printed = io::take_captured();
                io::capture();
                match ran {
                    Ok(_) => {
                        if let Err(e) = same_as_the_stepper(&items, &printed, None, file, &src) {
                            failures.push(format!("{src}\n{e}"));
                        }
                    }
                    Err(d) => failures.push(format!("{src}\ndoes not run: [{}] {}", d.code, d.message)),
                }
                let _ = io::take_captured();
            }
            failures
        })
        .unwrap()
        .join()
        .unwrap();
    let mut failures = failures;
    failures.sort_by_key(|f| f.len());
    failures.dedup_by(|a, b| a.lines().last() == b.lines().last());
    assert!(
        failures.is_empty(),
        "{} failure(s), the shortest of each kind:\n\n{}",
        failures.len(),
        failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n\n")
    );
}

// ----- every built-in function on edge values ------------------------------------

/// More values at the limits, for the built-in functions called one by one:
/// huge and negative sizes and counts, dates at the ends of the calendar,
/// patterns of `format` and of dates.
const MORE_EDGES: &[&str] = &[
    "10 ** 18",
    "-(10 ** 18)",
    "100000000",
    "-100000000",
    "2 ** 70",
    "\"\\u{FFFD}\"",
    "\"a\\u{0}b\"",
    "[\"é\", \"👍🏽\", \"日本\"]",
    "[[1, 2], [3]]",
    "[[1.0, 2.0], [3.0, 4.0]]",
    "[\"a\", 1]",
    "{year: 0, month: 1, day: 1}",
    "{year: -1, month: 13, day: 0}",
    "{year: 2024, month: 12, day: 31, hour: 24, minute: 60, second: 60}",
    "\"0000-01-01\"",
    "\"9999-12-31T23:59:59Z\"",
    "\"2024-13-45\"",
    "\"%b %a %Y-%m-%d %H:%M:%S %z %j %p %%\"",
    "\"%\"",
    "\".2f\"",
    "\"é^9\"",
    "\"👍>12,.3f\"",
    "\"#x\"",
    "\"08.1%\"",
    "\".400e\"",
    "\">99999999999999999999\"",
    "\"<1000000000\"",
    "\"\\{}\"",
    "\"HéllöWörld_日本 👍🏽\"",
    "\"ǅungla İstanbul ß ﬁ\"",
    "\"  \\t\\n \"",
    "\"a\\r\\nb\"",
    "dict([[\"a\" 1] [\"b\" 2]])",
    "dict()",
    "set([1, 2])",
    "set()",
    "fn(a b c) = a",
    "fn() = 1",
    "fn(v) = [v]",
    "fn(v) = Some(v)",
    "fn(v) = None",
    "fn(v) = \"t\"",
    "fn(v) = Ok(v)",
    "upper",
    "B(1)",
    "Leaf",
];

/// Each edge value, computed once.
fn edge_values() -> Vec<(String, Value)> {
    let mut it = sandboxed_interp();
    let prelude = format!("{PREAMBLE}type T = A | B(v) | C(v w)\ntype Tree = Leaf | Node(l v r)\n");
    let file = source::add("edges.ry", &prelude);
    let items = parser::parse(lexer::lex(&prelude, file).unwrap()).unwrap();
    it.exec_items(&items, Mode::Repl).unwrap();
    let mut out = Vec::new();
    for e in EDGES.iter().chain(MORE_EDGES) {
        let file = source::add("edge.ry", e);
        let items = parser::parse(lexer::lex(e, file).unwrap()).unwrap();
        match it.exec_items(&items, Mode::Repl) {
            Ok(Some(v)) => out.push((e.to_string(), v)),
            other => panic!("edge value {e}: {:?}", other.err().map(|d| d.message)),
        }
    }
    out
}

/// Calls the built-in function `b` with `args`; `Err` when it panics, or
/// stops with an error without a known code.
fn call_one(it: &mut Interp, b: &Builtin, args: &[&(String, Value)]) -> Result<(), String> {
    let values: Vec<Value> = args.iter().map(|(_, v)| v.clone()).collect();
    let shown = || format!("{}({})", b.name, args.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>().join(", "));
    it.set_step_limit(STEPS);
    let r = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let r = (b.func)(it, &values, Span::default());
        if let Ok(v) = &r {
            let _ = (v.repr(), v.display());
        }
        r
    }));
    match r {
        Err(payload) => {
            let msg = payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()));
            Err(format!("{}: panic: {}", shown(), msg.unwrap_or_default()))
        }
        Ok(Err(d)) if d.code.is_empty() || !help::CODES.contains(&d.code) || d.message.trim().is_empty() => {
            Err(format!("{}: an error without a known code: [{}] {}", shown(), d.code, d.message))
        }
        Ok(_) => Ok(()),
    }
}

/// Every built-in function with every edge value (one argument), every pair
/// of them (two), and random ones (three or more). `pairs`: the share of the
/// pairs tried, in thousandths.
fn builtins_on_edges(pairs: u64) -> Vec<String> {
    std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            rythme::interp::set_stack_budget(768 << 20);
            lang::set(Lang::En);
            io::capture();
            let edges = edge_values();
            let mut it = sandboxed_interp();
            let fakes = sandbox();
            let mut rng = Rng(5);
            let mut failures = Vec::new();
            for real in builtins::BUILTINS {
                let b = fakes.iter().find(|f| f.name == real.name).copied().unwrap_or(real);
                // `exit` is a stand-in; `input` waits for nothing; `help` prints only.
                for n in b.min..=b.max.min(4) {
                    let mut calls: Vec<Vec<&(String, Value)>> = Vec::new();
                    match n {
                        0 => calls.push(Vec::new()),
                        1 => calls.extend(edges.iter().map(|e| vec![e])),
                        2 => {
                            for x in &edges {
                                for y in &edges {
                                    if rng.next() % 1000 < pairs {
                                        calls.push(vec![x, y]);
                                    }
                                }
                            }
                        }
                        _ => {
                            for _ in 0..pairs * 4 {
                                calls.push((0..n).map(|_| &edges[rng.below(edges.len())]).collect());
                            }
                        }
                    }
                    for args in calls {
                        if let Err(e) = call_one(&mut it, b, &args) {
                            failures.push(e);
                        }
                        let _ = io::take_captured();
                        io::capture();
                    }
                }
            }
            failures
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn every_builtin_survives_edge_values() {
    let failures = builtins_on_edges(30);
    assert!(failures.is_empty(), "{} failure(s):\n{}", failures.len(), failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
}

/// Every pair of edge values, for every built-in function (a few minutes in release mode).
#[test]
#[ignore]
fn every_builtin_on_every_pair_of_edge_values() {
    let failures = builtins_on_edges(1000);
    assert!(failures.is_empty(), "{} failure(s):\n{}", failures.len(), failures.iter().take(80).cloned().collect::<Vec<_>>().join("\n"));
}

// ----- the formatter on the fuzzer's programs -------------------------------------

/// The syntax tree of a program without positions, or `None` if it does not parse.
fn tree_without_places(src: &str) -> Option<String> {
    let items = lexer::lex(src, 7).and_then(parser::parse).ok()?;
    let debug = format!("{items:?}");
    let mut out = String::new();
    let mut rest = debug.as_str();
    while let Some(i) = rest.find("Span {") {
        out.push_str(&rest[..i]);
        let end = rest[i..].find('}').unwrap() + i + 1;
        rest = &rest[end..];
    }
    out.push_str(rest);
    Some(out)
}

/// `rythme fmt` on a program that parses: it keeps its syntax tree, and
/// formatting the result again changes nothing.
fn formats_well(src: &str) -> Result<(), String> {
    let Some(before) = tree_without_places(src) else { return Ok(()) };
    let out = rythme::format::format(src).map_err(|d| format!("could not format: {}", d[0].message))?;
    if tree_without_places(&out).as_ref() != Some(&before) {
        return Err(format!("the meaning changed; it became:\n{out}"));
    }
    match rythme::format::format(&out) {
        Ok(again) if again == out => Ok(()),
        Ok(again) => Err(format!("formatting twice gives something else:\n{out}\n--- then ---\n{again}")),
        Err(d) => Err(format!("the result does not format: {}\n{out}", d[0].message)),
    }
}

/// The programs of the fuzzer (every built-in function, types with
/// parameters, written types, the Ruby style, mutations of the examples).
#[test]
fn the_formatter_keeps_the_meaning_of_generated_programs() {
    let cases: u64 = std::env::var("RYTHME_FMT_FUZZ_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let failures: Vec<String> = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let mut failures = Vec::new();
            for i in 0..cases {
                let src = case(0x464D_5400, i);
                match std::panic::catch_unwind(AssertUnwindSafe(|| formats_well(&src))) {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => failures.push(format!("case {i}:\n{src}\n--- {e}")),
                    Err(_) => failures.push(format!("case {i}: panic\n{src}")),
                }
            }
            failures
        })
        .unwrap()
        .join()
        .unwrap();
    let shortest = failures.iter().min_by_key(|f| f.len());
    assert!(failures.is_empty(), "{} failure(s); the shortest:\n{}", failures.len(), shortest.unwrap());
}

// ----- fixes -----------------------------------------------------------------------

/// The diagnostics of a text as `rythme fix` sees them, and the id of the text.
fn diagnose_for_fixes(src: &str) -> (Vec<Diagnostic>, u32) {
    rythme::diagnostic::keep_shown();
    let _ = rythme::diagnostic::take_kept();
    let mut driver = rythme::driver::Driver::new();
    driver.color = false;
    driver.load_source("fix.ry", src, None, Path::new("/rythme-fuzz-nowhere"));
    let diags = rythme::diagnostic::take_kept();
    let id = (0..u32::MAX).take_while(|i| source::get(*i).is_some()).filter(|i| source::get(*i).is_some_and(|f| f.name == "fix.ry")).last();
    (diags, id.unwrap_or(u32::MAX))
}

/// Each fix of each diagnostic of `src`, applied alone: the diagnostic goes
/// away (there is one fewer with its code and message), a fix of a syntax
/// error gives code that goes past that error, and the fix is not offered
/// again right after (applied twice, it would write its change twice).
fn fixes_work(src: &str) -> Result<(), String> {
    let (diags, id) = diagnose_for_fixes(src);
    let same = |a: &Diagnostic, b: &Diagnostic| a.code == b.code && a.message == b.message;
    for d in &diags {
        for fix in &d.fixes {
            if fix.edits.is_empty() || fix.edits.iter().any(|(sp, _)| sp.file != id) {
                continue;
            }
            let edits: Vec<(usize, usize, String)> =
                fix.edits.iter().map(|(sp, new)| (sp.start as usize, sp.end as usize, new.clone())).collect();
            let fixed = rythme::fix::apply(src, &edits);
            if fixed == src {
                continue;
            }
            let (after, _) = diagnose_for_fixes(&fixed);
            let what = || format!("[{}] {} — fix `{}` (safe: {}) gives:\n{fixed}", d.code, d.message, fix.title, fix.safe);
            // Where the diagnostic would be now: moved by the edits before it.
            let start = d.span.map_or(0, |sp| sp.start as usize);
            let moved =
                edits.iter().filter(|(_, e, _)| *e <= start).fold(start as i64, |at, (s, e, new)| at + new.len() as i64 - (e - s) as i64);
            if after.iter().any(|x| same(x, d) && x.span.map(|sp| sp.start as i64) == Some(moved)) {
                return Err(format!("the diagnostic is still there: {}", what()));
            }
            // (Elsewhere, it is another one: the `)` missing on two lines.)
            let mut added = 0;
            let mut placed = Vec::new();
            for (s, e, new) in &edits {
                placed.push(s + added..=s + added + new.len());
                added = (added + new.len()).saturating_sub(e - s);
            }
            let again = |f: &rythme::diagnostic::Fix| {
                f.title == fix.title
                    && f.edits.len() == placed.len()
                    && f.edits.iter().zip(&fix.edits).zip(&placed).all(|((a, b), at)| a.1 == b.1 && at.contains(&(a.0.start as usize)))
            };
            if after.iter().any(|x| x.fixes.iter().any(again)) && fix.edits.iter().all(|(sp, _)| sp.start == sp.end) {
                return Err(format!("the same insertion is offered again: {}", what()));
            }
        }
    }
    Ok(())
}

#[test]
fn every_fix_removes_its_diagnostic() {
    let cases: u64 = std::env::var("RYTHME_FIX_FUZZ_CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let failures: Vec<String> = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            rythme::interp::set_stack_budget(768 << 20);
            lang::set(Lang::En);
            let mut failures = Vec::new();
            let mut rng = Rng(0x4649_5845);
            for i in 0..cases {
                // Code written as in other languages, then mutated: most fixes are there.
                let src = match rng.below(3) {
                    0 => case(0x4649_5800, i),
                    1 => {
                        let other = rng.pick(OTHER_LANGUAGES);
                        let seed = seeds()[rng.below(seeds().len())].clone();
                        let at = boundary(&mut rng, &seed);
                        let at = seed[..at].rfind('\n').map_or(0, |n| n + 1);
                        format!("{}{other}\n{}", &seed[..at], &seed[at..])
                    }
                    _ => rng.pick(OTHER_LANGUAGES).to_string(),
                };
                match std::panic::catch_unwind(AssertUnwindSafe(|| fixes_work(&src))) {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => failures.push(format!("case {i}:\n{src}\n--- {e}")),
                    Err(_) => failures.push(format!("case {i}: panic\n{src}")),
                }
            }
            failures
        })
        .unwrap()
        .join()
        .unwrap();
    let mut kinds: Vec<&String> = Vec::new();
    for f in &failures {
        let kind = f.split("--- ").nth(1).and_then(|k| k.lines().next()).unwrap_or("");
        if !kinds.iter().any(|k| k.split("--- ").nth(1).and_then(|k| k.lines().next()).unwrap_or("") == kind) {
            kinds.push(f);
        }
    }
    assert!(
        failures.is_empty(),
        "{} failure(s), one of each kind:\n\n{}",
        failures.len(),
        kinds.iter().take(25).map(|s| s.as_str()).collect::<Vec<_>>().join("\n\n")
    );
}

/// Lines written as in Python, JavaScript, Ruby, C...: what the fixes are for.
const OTHER_LANGUAGES: &[&str] = &[
    "if x > 1 && y < 2 then print(x) else print(y)",
    "z = !true",
    "z = x || y",
    "def f(x) = x + 1",
    "function f(x) = x",
    "let z = 3",
    "const z = 3",
    "var z = 3",
    "z = f\"a {x}\"",
    "z = x > 1 ? 1 : 2",
    "z = null",
    "z = nil",
    "z = None",
    "z = True",
    "z = False",
    "z = x === 1",
    "z = x !== 1",
    "print(\"a\" + 1)",
    "print(\"a\" + x)",
    "z = 10 % 3",
    "z = xs[1:2]",
    "z = x => x + 1",
    "z = lenght([1])",
    "z = pritn(1)",
    "z = xs.length",
    "z = xs.push(1)",
    "z = x.toUpperCase()",
    "z = s.strip()",
    "for x in xs: print(x)",
    "while true do print(1) end",
    "return x",
    "z = x++",
    "z += 1",
    "z = [1, 2, 3].size()",
    "z = 'a'",
    "z = \"é\" + 1",
    "z = x->y",
    "fn f(x) { x }",
    "z = Math.max(1, 2)",
    "z = elif",
    "z = x == none",
    "z = {\"a\": 1}[\"a\"]",
    "z = 1_000_",
    "z = sorted(xs)",
    "z = str(1)",
    "z = int(\"1\")",
    "print(f\"{x}\")",
    "z = x.nil?",
    "z = puts(\"日本\" + 1)",
];

// ----- properties ------------------------------------------------------------

/// Whole numbers worth trying: the limits and their neighbours, powers of
/// two (where decimal numbers stop being exact), and random ones.
fn some_int(rng: &mut Rng) -> i64 {
    match rng.below(6) {
        0 => [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX, 2, -2, 3, -3][rng.below(11)],
        1 => {
            let p = 1i64 << rng.below(63);
            [p, p - 1, p + 1, -p, -p + 1][rng.below(5)]
        }
        2 => (rng.next() % 2000) as i64 - 1000,
        _ => rng.next() as i64,
    }
}

fn some_float(rng: &mut Rng) -> f64 {
    match rng.below(5) {
        0 => [0.0, -0.0, 0.5, -0.5, 1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 9.223372036854776e18, -9.223372036854776e18]
            [rng.below(10)],
        1 => some_int(rng) as f64,
        2 => some_int(rng) as f64 + 0.5,
        3 => f64::from_bits(rng.next()),
        _ => (rng.next() % 20000) as f64 / 8.0 - 1000.0,
    }
}

/// A whole number of any size written in decimal, the lowest group of 9
/// digits first: a simple, independent way to check large results.
#[derive(Clone, Debug, PartialEq)]
struct Decimal {
    neg: bool,
    groups: Vec<u64>,
}

impl Decimal {
    fn new(n: i128) -> Decimal {
        let mut u = n.unsigned_abs();
        let mut groups = Vec::new();
        while u > 0 {
            groups.push((u % 1_000_000_000) as u64);
            u /= 1_000_000_000;
        }
        Decimal { neg: n < 0, groups }
    }

    fn mul(&self, other: &Decimal) -> Decimal {
        let mut out = vec![0u64; self.groups.len() + other.groups.len() + 1];
        for (i, &x) in self.groups.iter().enumerate() {
            let mut carry = 0;
            for (j, &y) in other.groups.iter().enumerate() {
                let t = out[i + j] + x * y + carry;
                out[i + j] = t % 1_000_000_000;
                carry = t / 1_000_000_000;
            }
            let mut k = i + other.groups.len();
            while carry > 0 {
                let t = out[k] + carry;
                out[k] = t % 1_000_000_000;
                carry = t / 1_000_000_000;
                k += 1;
            }
        }
        while out.last() == Some(&0) {
            out.pop();
        }
        Decimal { neg: !out.is_empty() && self.neg != other.neg, groups: out }
    }

    fn pow(&self, n: u32) -> Decimal {
        (0..n).fold(Decimal::new(1), |acc, _| acc.mul(self))
    }

    fn text(&self) -> String {
        let Some(top) = self.groups.last() else { return "0".into() };
        let mut s = if self.neg { format!("-{top}") } else { top.to_string() };
        for g in self.groups.iter().rev().skip(1) {
            s.push_str(&format!("{g:09}"));
        }
        s
    }
}

/// The value of a whole number given by its digits.
fn whole(digits: &str) -> Value {
    rythme::whole::value(rythme::bigint::BigInt::parse(digits, 10).unwrap().unwrap())
}

#[test]
fn whole_number_arithmetic_is_exact() {
    use rythme::ast::BinOp;
    let mut rng = Rng(11);
    let span = Span::default();
    let show = |r: Fallible<Value>| r.map(|v| v.repr()).map_err(|d| d.message);
    for _ in 0..200_000 {
        let (a, b) = (some_int(&mut rng), some_int(&mut rng));
        let (wa, wb) = (a as i128, b as i128);
        // Division rounded down, and the remainder that goes with it (same sign as b).
        let quotient = (wb != 0).then(|| if wa % wb != 0 && ((wa < 0) != (wb < 0)) { wa / wb - 1 } else { wa / wb });
        for (op, expected) in [
            (BinOp::Add, Some(wa + wb)),
            (BinOp::Sub, Some(wa - wb)),
            (BinOp::Mul, Some(wa * wb)),
            (BinOp::IntDiv, quotient),
            (BinOp::Mod, quotient.map(|q| wa - wb * q)),
        ] {
            let got = rythme::interp::binop(op, &Value::Int(a), &Value::Int(b), span);
            let sym = op.symbol();
            match (expected, got) {
                (None, Err(d)) => assert_eq!(d.code, "E008", "{a} {sym} {b}"),
                // Small results stay small numbers; others are exact too.
                (Some(e), Ok(v)) => {
                    assert_eq!(v.repr(), e.to_string(), "{a} {sym} {b}");
                    assert_eq!(matches!(v, Value::Int(_)), i64::try_from(e).is_ok(), "{a} {sym} {b}");
                }
                (e, got) => panic!("{a} {sym} {b}: expected {e:?}, got {:?}", show(got)),
            }
        }
        // Powers: exact, however large.
        let n = (rng.next() % 70) as u32;
        let got = rythme::interp::binop(BinOp::Pow, &Value::Int(a), &Value::Int(n as i64), span);
        assert_eq!(show(got), Ok(Decimal::new(a as i128).pow(n).text()), "{a} ** {n}");
        let lt = rythme::interp::binop(BinOp::Lt, &Value::Int(a), &Value::Int(b), span);
        assert_eq!(show(lt), Ok((a < b).to_string()), "{a} < {b}");
    }
}

/// Whole numbers beyond 64 bits that fit in an i128, to check against it.
fn some_wide(rng: &mut Rng) -> i128 {
    match rng.below(4) {
        0 => [i64::MIN as i128 - 1, i64::MAX as i128 + 1, 1 << 64, -(1 << 64), (1 << 64) - 1, i128::MAX >> 1, i128::MIN >> 1][rng.below(7)],
        1 => (1i128 << rng.below(126)) + rng.below(3) as i128 - 1,
        _ => some_int(rng) as i128 * (some_int(rng) as i128 >> rng.below(64)) + some_int(rng) as i128,
    }
}

#[test]
fn large_whole_number_arithmetic_is_exact() {
    use rythme::ast::BinOp;
    use std::cmp::Ordering;
    let mut rng = Rng(14);
    let span = Span::default();
    for _ in 0..100_000 {
        let (a, b) = (some_wide(&mut rng), if rng.below(3) == 0 { some_int(&mut rng) as i128 } else { some_wide(&mut rng) });
        let (va, vb) = (whole(&a.to_string()), whole(&b.to_string()));
        assert_eq!(va.repr(), a.to_string());
        assert_eq!(matches!(va, Value::Int(_)), i64::try_from(a).is_ok(), "{a} is an Int only when it fits");
        let quotient = (b != 0).then(|| a.checked_div(b).map(|q| if a % b != 0 && ((a < 0) != (b < 0)) { q - 1 } else { q })).flatten();
        for (op, expected) in [
            (BinOp::Add, a.checked_add(b)),
            (BinOp::Sub, a.checked_sub(b)),
            (BinOp::IntDiv, quotient),
            (BinOp::Mod, quotient.and_then(|q| b.checked_mul(q)).and_then(|bq| a.checked_sub(bq))),
        ] {
            let Some(e) = expected else { continue };
            let got = rythme::interp::binop(op, &va, &vb, span).map(|v| v.repr()).map_err(|d| d.message);
            assert_eq!(got, Ok(e.to_string()), "{a} {} {b}", op.symbol());
        }
        let product = Decimal::new(a).mul(&Decimal::new(b)).text();
        assert_eq!(rythme::interp::binop(BinOp::Mul, &va, &vb, span).map(|v| v.repr()).ok(), Some(product.clone()), "{a} * {b}");
        // Back: the product divided by one of the numbers.
        if b != 0 {
            let back = rythme::interp::binop(BinOp::IntDiv, &whole(&product), &vb, span).unwrap();
            assert_eq!(back.repr(), a.to_string(), "{product} // {b}");
        }
        assert_eq!(va.compare(&vb), Some(a.cmp(&b)), "{a} vs {b}");
        assert_eq!(va.total_cmp(&vb), a.cmp(&b), "{a} vs {b}");
        assert_eq!(va.equals(&vb), a == b, "{a} == {b}");
        // Against decimal numbers: exactly, though `a as f64` is rounded.
        let f = a as f64;
        let exact = if f.abs() >= 2f64.powi(127) {
            if f > 0.0 {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        } else {
            a.cmp(&(f as i128))
        };
        assert_eq!(va.compare(&Value::Float(f)), Some(exact), "{a} vs {f:?}");
        assert_eq!(va.equals(&Value::Float(f)), exact == Ordering::Equal, "{a} == {f:?}");
        let to_float = builtins::lookup("float").unwrap();
        let got = (to_float.func)(&mut Interp::new(), std::slice::from_ref(&va), span).map(|v| v.repr()).ok();
        assert_eq!(got, Some(Value::Float(f).repr()), "float({a})");
    }
}

#[test]
fn whole_and_decimal_numbers_compare_exactly() {
    use std::cmp::Ordering;
    let mut rng = Rng(12);
    for _ in 0..200_000 {
        let (i, f) = (some_int(&mut rng), some_float(&mut rng));
        // The exact answer, with the whole part of the decimal number in an i128.
        let expected = if f.is_nan() {
            None
        } else if f >= 2f64.powi(64) {
            Some(Ordering::Less)
        } else if f <= -(2f64.powi(64)) {
            Some(Ordering::Greater)
        } else {
            let whole = f.floor() as i128;
            Some((i as i128).cmp(&whole).then(if f.fract() == 0.0 { Ordering::Equal } else { Ordering::Less }))
        };
        let (vi, vf) = (Value::Int(i), Value::Float(f));
        assert_eq!(vi.compare(&vf), expected, "{i} vs {f:?}");
        assert_eq!(vf.compare(&vi), expected.map(Ordering::reverse), "{f:?} vs {i}");
        assert_eq!(vi.equals(&vf), expected == Some(Ordering::Equal), "{i} == {f:?}");
    }
}

#[test]
fn sorting_uses_a_consistent_order() {
    use std::cmp::Ordering;
    let mut rng = Rng(13);
    let it = Interp::new();
    let mut pool: Vec<Value> = Vec::new();
    for _ in 0..60 {
        pool.push(Value::Int(some_int(&mut rng)));
        pool.push(Value::Float(some_float(&mut rng)));
        pool.push(whole(&some_wide(&mut rng).to_string()));
    }
    pool.push(Value::Float(2f64.powi(64)));
    pool.push(Value::Float(-(2f64.powi(100))));
    pool.extend([Value::text(""), Value::text("a"), Value::text("é"), Value::Unit, Value::Bool(true), it.none(), it.some(Value::Int(1))]);
    pool.push(Value::list(vec![Value::Int(1), Value::Float(f64::NAN)]));
    pool.push(Value::list(vec![Value::Float(1.0)]));
    for _ in 0..300_000 {
        let a = &pool[rng.below(pool.len())];
        let b = &pool[rng.below(pool.len())];
        let c = &pool[rng.below(pool.len())];
        let (ab, bc, ac) = (a.total_cmp(b), b.total_cmp(c), a.total_cmp(c));
        assert_eq!(ab, b.total_cmp(a).reverse(), "{} vs {}", a.repr(), b.repr());
        if ab != Ordering::Greater && bc != Ordering::Greater {
            assert_ne!(ac, Ordering::Greater, "{} <= {} <= {}", a.repr(), b.repr(), c.repr());
        }
        if let Some(o) = a.compare(b) {
            if o != Ordering::Equal {
                assert_eq!(o, ab, "{} vs {}", a.repr(), b.repr());
            }
        }
    }
    // Rust's sort stops with a panic when the order is not consistent.
    let sort = builtins::lookup("sort").unwrap();
    let mut it = Interp::new();
    for _ in 0..2000 {
        let n = rng.below(40);
        let list = Value::list((0..n).map(|_| pool[rng.below(pool.len())].clone()).collect());
        let _ = (sort.func)(&mut it, &[list], Span::default());
    }
}

/// A random value whose text (`repr`) is Rythme code.
fn some_value(rng: &mut Rng, it: &Interp, depth: usize) -> Value {
    const CHARS: &[char] = &['a', 'Z', ' ', '"', '\\', '{', '}', '\n', '\t', '\r', '\0', '\u{1}', 'é', '\u{301}', '👍', '#', '\u{feff}'];
    let text = |rng: &mut Rng| -> String { (0..rng.below(6)).map(|_| CHARS[rng.below(CHARS.len())]).collect() };
    match rng.below(if depth == 0 { 6 } else { 12 }) {
        0 => Value::Int(some_int(rng)),
        1 => Value::Float(Some(some_float(rng)).filter(|f| f.is_finite()).unwrap_or(0.25)),
        2 => Value::Text(text(rng).into()),
        3 => Value::Bool(rng.chance(50)),
        4 => Value::Unit,
        5 => it.none(),
        6 => Value::list((0..rng.below(4)).map(|_| some_value(rng, it, depth - 1)).collect()),
        7 => {
            let mut r = rythme::value::Record::new();
            for _ in 0..rng.below(4) {
                let key = match rng.below(3) {
                    0 => rng.pick(&["name", "type", "for", "_", "Ab", "1a", "é", "true", "x y", ""]).to_string(),
                    _ => text(rng),
                };
                r.set(key.into(), some_value(rng, it, depth - 1));
            }
            Value::Record(std::rc::Rc::new(r))
        }
        8 => it.some(some_value(rng, it, depth - 1)),
        9 => {
            let inner = some_value(rng, it, depth - 1);
            if rng.chance(50) {
                it.ok(inner)
            } else {
                it.err(inner)
            }
        }
        // Elements that start with `-` or `[`: a space separates them.
        _ => Value::list(
            (0..rng.below(5))
                .map(|_| match rng.below(4) {
                    0 => Value::Int(-1 - (rng.next() % 1000) as i64),
                    1 => Value::Float(-0.5 - (rng.next() % 100) as f64),
                    2 => Value::list(Vec::new()),
                    _ => some_value(rng, it, depth - 1),
                })
                .collect(),
        ),
    }
}

#[test]
fn values_read_back_from_their_text_are_the_same() {
    let mut rng = Rng(14);
    for _ in 0..20_000 {
        let v = some_value(&mut rng, &Interp::new(), 3);
        let code = format!("value = {}\n", v.repr());
        let file = source::add("repr.ry", &code);
        let items = lexer::lex(&code, file).and_then(parser::parse).unwrap_or_else(|d| panic!("{code:?}: {}", d.render(false)));
        let mut it = Interp::new();
        it.exec_items(&items, Mode::Run).unwrap_or_else(|d| panic!("{code:?}: {}", d.render(false)));
        let back = it.globals.get(&Sym::new("value")).unwrap();
        assert_eq!(back.repr(), v.repr(), "{code:?}");
        assert!(back.equals(&v), "{code:?}");
        // No comma, outside of texts: a space separates the elements.
        if !v.repr().contains('"') {
            assert!(!v.repr().contains(','), "{code:?}");
        }
    }
}

/// Two values written one after the other, as `print` shows them, are read
/// back as two elements of a list and two arguments of a call.
#[test]
fn values_written_side_by_side_are_read_back_apart() {
    let mut rng = Rng(22);
    for _ in 0..10_000 {
        let (a, b) = (some_value(&mut rng, &Interp::new(), 3), some_value(&mut rng, &Interp::new(), 3));
        let both = Value::list(vec![a.clone(), b.clone()]);
        let code = format!("value = [{} {}]\ncall = list_of({} {})\nfn list_of(a b) = [a b]\n", a.repr(), b.repr(), a.repr(), b.repr());
        let file = source::add("side.ry", &code);
        let items = lexer::lex(&code, file).and_then(parser::parse).unwrap_or_else(|d| panic!("{code:?}: {}", d.render(false)));
        let mut it = Interp::new();
        it.exec_items(&items, Mode::Run).unwrap_or_else(|d| panic!("{code:?}: {}", d.render(false)));
        for name in ["value", "call"] {
            let back = it.globals.get(&Sym::new(name)).unwrap();
            assert_eq!(back.repr(), both.repr(), "{code:?}");
            assert!(back.equals(&both), "{code:?}");
        }
    }
}

/// `:even?` is one symbol since 1.1; before, it was read as the symbol
/// `:even` followed by the operator `?`. No program that ran changes meaning:
/// that old reading, written `:even ?` now, is refused before running
/// wherever it is put. Checked on the examples and the code of the tests,
/// with it in place of names and numbers, as the checker of `rythme` and of
/// the REPL see it.
#[test]
fn the_old_reading_of_a_symbol_with_a_question_mark_never_ran() {
    let mut rng = Rng(0x0005_e1b0);
    let (mut checked, mut e016) = (0, 0);
    for seed in seeds() {
        let Ok(lexed) = lexer::lex(seed, u32::MAX) else { continue };
        let spots: Vec<(usize, usize)> = lexed
            .tokens
            .iter()
            .filter(|t| matches!(t.tok, lexer::Tok::Ident(_) | lexer::Tok::Int(_)))
            .map(|t| (t.span.start as usize, t.span.end as usize))
            .collect();
        for _ in 0..spots.len().min(6) {
            let (a, b) = spots[rng.below(spots.len())];
            let old = if rng.chance(50) { "(:even ?)" } else { ":even ?" };
            let src = format!("{}{old}{}", &seed[..a], &seed[b..]);
            let file = source::add("old.ry", &src);
            let Ok(items) = lexer::lex(&src, file).and_then(parser::parse) else { continue };
            checked += 1;
            for repl in [false, true] {
                let diags = check::check(&items, &Knowledge::from_interp(&sandboxed_interp()), repl);
                assert!(diags.iter().any(Diagnostic::is_error), "the checker accepts {src:?}");
                e016 += usize::from(diags.iter().any(|d| d.code == "E016"));
            }
        }
    }
    // Enough programs reach the checker, and it refuses them for the `?`.
    assert!(checked >= 300 && e016 >= checked, "{checked} checked, {e016} with E016");
}
