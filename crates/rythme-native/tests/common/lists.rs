//! Programs made at random, about lists: made, joined, read, changed in place
//! or not (the same list often has several names), taken apart, given to the
//! functions of the language with functions written there; functions written
//! in others. In one program out of three, values of another kind come where
//! a list or a number is wanted.

use super::deep::Random;

/// What an expression is meant to give.
#[derive(Clone, Copy, PartialEq)]
enum Is {
    Int,
    Bool,
    Text,
    /// Of whole numbers.
    List,
    /// Of lists of whole numbers.
    Lists,
    /// A list of anything.
    Mixed,
}

const KINDS: [Is; 9] = [Is::Int, Is::Int, Is::Bool, Is::Text, Is::List, Is::List, Is::List, Is::Lists, Is::Mixed];
const NAMES: [&str; 10] = ["a", "b", "c", "xs", "ys", "zs", "grid", "m", "t", "u"];

const START: &str = "fn say(k v)
  print(\"~{k}\" v)
  v
end
fn odd(0) = 0.5
fn odd(1) = \"odd\"
fn odd(2) = [1 [2 \"b\"] 0.0]
fn odd(3) = ()
fn odd(4) = 2 ** 63
fn odd(5) = [[]]
fn odd(k) = k > 6
fn total([]) = 0
fn total([x ..rest]) = x + total(rest)
fn swap([a b ..rest]) = [b a ..rest]
fn swap(xs) = xs
fn shape([]) = \"empty\"
fn shape([[] .._]) = \"starts with []\"
fn shape([[x] y ..r]) = \"{x} {y} {r}\"
fn shape([1 _ 3]) = \"1 _ 3\"
fn shape([_ .._]) = \"other\"
fn shape(v) = \"no list: {v}\"
fn made(n x = n + 1 xs = [n x])
  xs[0] += x
  xs + [n]
end
fn keep(xs i v)
  old = xs
  if i < len(xs) then xs[i] = v
  [old xs]
end
";

struct Writer {
    r: Random,
    out: String,
    names: Vec<(String, Is)>,
    /// Functions of one number written where the program is.
    given: Vec<String>,
    fresh: usize,
    said: usize,
    /// One in this many is of another kind.
    wrong: usize,
    inside: bool,
    in_loop: bool,
}

impl Writer {
    fn kind(&mut self) -> Is {
        KINDS[self.r.under(KINDS.len())]
    }

    fn name(&mut self, is: Is) -> Option<String> {
        let of: Vec<&String> = self.names.iter().filter(|n| n.1 == is).map(|n| &n.0).collect();
        (!of.is_empty()).then(|| of[self.r.under(of.len())].clone())
    }

    fn unused(&mut self) -> String {
        self.fresh += 1;
        format!("n{}", self.fresh)
    }

    fn expr(&mut self, is: Is, depth: usize) -> String {
        let e = match self.r.once_in(self.wrong) {
            true => format!("odd({})", self.r.under(9)),
            false => self.plain(is, depth),
        };
        if self.r.once_in(12) {
            self.said += 1;
            return format!("say({} {e})", self.said);
        }
        e
    }

    fn leaf(&mut self, is: Is) -> String {
        if !self.r.once_in(4) {
            if let Some(n) = self.name(is) {
                return n;
            }
        }
        match is {
            Is::Int => self.r.pick(&["0", "1", "2", "3", "7", "(-1)", "(-4)", "100", "9223372036854775807"]).into(),
            Is::Bool => self.r.pick(&["true", "false"]).into(),
            Is::Text => self.r.pick(&["\"\"", "\"a\"", "\"é\"", "\"some text\""]).into(),
            Is::List => self.r.pick(&["[]", "[1]", "[3 1 2]", "[0 0 5 5 1]", "(1..4)", "(0..9)", "(3..1)"]).into(),
            Is::Lists => self.r.pick(&["[]", "[[]]", "[[1 2] [3]]", "[[1] [2] [3]]", "[[0 0] [0 0] [0 0]]"]).into(),
            Is::Mixed => {
                self.r.pick(&["[]", "[1 \"a\" [2.5 ()] :ok]", "[\"b\" \"a\" \"c\"]", "[1.5 2 0.5]", "[[1 \"x\"] [2 \"y\"]]"]).into()
            }
        }
    }

    /// A function of one number, which gives this kind.
    fn function(&mut self, is: Is, depth: usize) -> String {
        if is == Is::Int && !self.given.is_empty() && self.r.once_in(3) {
            return self.given[self.r.under(self.given.len())].clone();
        }
        let x = self.unused();
        self.names.push((x.clone(), Is::Int));
        let body = self.expr(is, depth);
        self.names.pop();
        format!("fn({x}) = {body}")
    }

    fn position(&mut self) -> String {
        match self.r.under(8) {
            0 => self.expr(Is::Int, 0),
            1 => "1".into(),
            2 => "(-1)".into(),
            3 => "2".into(),
            _ => "0".into(),
        }
    }

    fn plain(&mut self, is: Is, depth: usize) -> String {
        if depth == 0 || self.r.once_in(6) {
            return self.leaf(is);
        }
        let d = depth - 1;
        if self.r.once_in(10) {
            let (c, a, b) = (self.expr(Is::Bool, d), self.expr(is, d), self.expr(is, d));
            return format!("(if {c} then {a} else {b})");
        }
        match is {
            Is::Int => match self.r.under(14) {
                0 => format!("len({})", self.any_list(d)),
                1 | 2 => format!("sum({})", self.expr(Is::List, d)),
                3 => format!("total({})", self.expr(Is::List, d)),
                4 => {
                    let (l, s) = (self.expr(Is::List, d), self.expr(Is::Int, d));
                    format!("fold({l} {s} {})", self.two())
                }
                5 => format!("count({} {})", self.expr(Is::List, d), self.function(Is::Bool, d)),
                6 => format!("sum({} {})", self.expr(Is::List, d), self.function(Is::Int, d)),
                7 => format!("product(take({} 5))", self.expr(Is::List, d)),
                8 => match self.given.is_empty() {
                    true => self.leaf(is),
                    false => format!("{}({})", self.given[self.r.under(self.given.len())].clone(), self.expr(Is::Int, d)),
                },
                9 | 10 => {
                    let l = self.name(Is::List).unwrap_or_else(|| "[4 5]".into());
                    let i = self.position();
                    match self.r.once_in(4) {
                        true => format!("{l}[{i}]"),
                        false => format!("(if len({l}) > 2 then {l}[{i}] else 0)"),
                    }
                }
                _ => {
                    let op = self.r.pick(&["+", "-", "*", "+", "-"]);
                    format!("({} {op} {})", self.expr(Is::Int, d), self.expr(Is::Int, d))
                }
            },
            Is::Bool => match self.r.under(11) {
                0 => format!("contains({} {})", self.expr(Is::List, d), self.expr(Is::Int, d)),
                1 => format!("any({} {})", self.expr(Is::List, d), self.function(Is::Bool, d)),
                2 => format!("all({} {})", self.expr(Is::List, d), self.function(Is::Bool, d)),
                3 => format!("is_empty({})", self.any_list(d)),
                4 | 5 => {
                    let k = [Is::List, Is::Lists, Is::Mixed][self.r.under(3)];
                    let op = self.r.pick(&["==", "!="]);
                    format!("({} {op} {})", self.expr(k, d), self.expr(k, d))
                }
                6 => {
                    let k = [Is::List, Is::Lists][self.r.under(2)];
                    let op = self.r.pick(&["<", "<=", ">", ">="]);
                    format!("({} {op} {})", self.expr(k, d), self.expr(k, d))
                }
                7 => format!("(not {})", self.expr(Is::Bool, d)),
                8 => {
                    let op = self.r.pick(&["and", "or"]);
                    format!("({} {op} {})", self.expr(Is::Bool, d), self.expr(Is::Bool, d))
                }
                _ => {
                    let op = self.r.pick(&["<", ">", "==", "<="]);
                    format!("({} {op} {})", self.expr(Is::Int, d), self.expr(Is::Int, d))
                }
            },
            Is::Text => match self.r.under(4) {
                0 => format!("shape({})", self.any_list(d)),
                1 => format!("join({} \"-\")", self.expr(Is::List, d)),
                2 => format!("({} + {})", self.expr(Is::Text, d), self.expr(Is::Text, d)),
                _ => {
                    let k = self.kind();
                    let n = self.name(k).unwrap_or_else(|| "1".into());
                    format!("\"<{{{n}}}>\"")
                }
            },
            Is::List => self.list(d),
            Is::Lists => match self.r.under(9) {
                0 | 1 => self.items(Is::List, Is::Lists, d),
                2 => format!("map({} {})", self.expr(Is::List, d), self.function(Is::List, d)),
                3 => format!("({} + {})", self.expr(Is::Lists, d), self.expr(Is::Lists, d)),
                4 => format!("push({} {})", self.expr(Is::Lists, d), self.expr(Is::List, d)),
                5 => format!("zip({} {})", self.expr(Is::List, d), self.expr(Is::List, d)),
                6 => format!("enumerate({})", self.expr(Is::List, d)),
                7 => format!("{}({})", self.r.pick(&["reverse", "sort", "unique"]), self.expr(Is::Lists, d)),
                _ => format!("keep({} {} {})", self.expr(Is::List, d), self.position(), self.expr(Is::Int, d)),
            },
            Is::Mixed => match self.r.under(6) {
                0 => format!("map({} {})", self.expr(Is::List, d), self.function(Is::Text, d)),
                1 => format!("reverse({})", self.expr(Is::Mixed, d)),
                2 => format!("map({} {})", self.any_list(d), self.r.pick(&["shape", "say2", "fn(v) = [v v]", "fn(_) = ()"])),
                _ => {
                    let k = self.kind();
                    self.items(k, Is::Mixed, d)
                }
            },
        }
    }

    fn two(&mut self) -> String {
        let (a, x) = (self.unused(), self.unused());
        self.names.extend([(a.clone(), Is::Int), (x.clone(), Is::Int)]);
        let body = self.expr(Is::Int, 1);
        self.names.truncate(self.names.len() - 2);
        format!("fn({a} {x}) = {body}")
    }

    fn any_list(&mut self, d: usize) -> String {
        let k = [Is::List, Is::Lists, Is::Mixed][self.r.under(3)];
        self.expr(k, d)
    }

    /// `[a ..xs b]`.
    fn items(&mut self, one: Is, all: Is, d: usize) -> String {
        let n = self.r.under(4);
        let items: Vec<String> = (0..n)
            .map(|_| match self.r.once_in(3) {
                true => format!("..{}", self.expr(all, d)),
                false => self.expr(one, d),
            })
            .collect();
        format!("[{}]", items.join(" "))
    }

    fn list(&mut self, d: usize) -> String {
        let l = |w: &mut Self| w.expr(Is::List, d);
        match self.r.under(20) {
            0..=2 => self.items(Is::Int, Is::List, d),
            3 => format!("({} + {})", l(self), l(self)),
            4 | 5 => format!("map({} {})", l(self), self.function(Is::Int, d)),
            6 => format!("{}({} {})", self.r.pick(&["filter", "reject"]), l(self), self.function(Is::Bool, d)),
            7 => format!("push({} {})", l(self), self.expr(Is::Int, d)),
            8 => format!("{}({} {})", self.r.pick(&["take", "drop"]), l(self), self.r.pick(&["0", "1", "2", "9"])),
            9 => format!("{}({})", self.r.pick(&["reverse", "sort", "unique", "swap"]), l(self)),
            10 => format!("slice({} {})", l(self), self.r.pick(&["1", "0 2", "-2", "1 -1", "3 1"])),
            11 => {
                let (l, s) = (l(self), self.expr(Is::Int, d));
                format!("scan({l} {s} {})", self.two())
            }
            12 => format!("flatten({})", self.expr(Is::Lists, d)),
            13 => format!("insert_at({} {} {})", l(self), self.r.pick(&["0", "0", "1"]), self.expr(Is::Int, d)),
            14 => format!("made({})", self.expr(Is::Int, d)),
            15 => format!("made({} {})", self.expr(Is::Int, d), self.expr(Is::Int, d)),
            16 => {
                let l = self.name(Is::Lists).unwrap_or_else(|| "[[6 7]]".into());
                let i = self.position();
                format!("(if len({l}) > 2 then {l}[{i}] else [])")
            }
            17 => format!("step_by({} 2)", l(self)),
            18 => {
                let l = self.name(Is::List).unwrap_or_else(|| "[4 5 6]".into());
                format!("(if len({l}) > 2 then set_at({l} {} {}) else {l})", self.position(), self.expr(Is::Int, d))
            }
            _ => self.leaf(Is::List),
        }
    }

    fn line(&mut self, level: usize, s: impl AsRef<str>) {
        self.out += &"  ".repeat(level);
        self.out += s.as_ref();
        self.out.push('\n');
    }

    fn body(&mut self, level: usize, count: usize) {
        let known = (self.names.len(), self.given.len());
        (0..count).for_each(|_| self.statement(level));
        self.names.truncate(known.0);
        self.given.truncate(known.1);
    }

    fn statement(&mut self, level: usize) {
        match self.r.under(if level > 3 { 12 } else { 18 }) {
            0 => {
                let k = self.kind();
                let e = self.expr(k, 2);
                self.line(level, format!("print({e})"));
            }
            1..=3 => {
                let is = self.kind();
                let v = self.expr(is, 3);
                let n = self.r.pick(&NAMES).to_string();
                self.line(level, format!("{n} = {v}"));
                match self.names.iter_mut().find(|k| k.0 == n) {
                    Some(k) => k.1 = is,
                    None => self.names.push((n, is)),
                }
            }
            4 | 5 => {
                if let Some(n) = self.name(Is::List) {
                    let (i, op, v) = (self.position(), self.r.pick(&["=", "+=", "-=", "=", "*="]), self.expr(Is::Int, 2));
                    let sure = if self.r.once_in(5) { String::new() } else { format!("if len({n}) > 2 then ") };
                    self.line(level, format!("{sure}{n}[{i}] {op} {v}"));
                }
            }
            6 => {
                if let Some(n) = self.name(Is::Lists) {
                    let (i, v) = (self.position(), self.expr(Is::List, 2));
                    let op = self.r.pick(&["=", "+="]);
                    self.line(level, format!("if len({n}) > 2 then {n}[{i}] {op} {v}"));
                }
            }
            7 => {
                if let Some(n) = self.name(Is::Lists) {
                    let (op, v) = (self.r.pick(&["=", "+=", "-="]), self.expr(Is::Int, 2));
                    let j = self.position();
                    self.line(level, format!("if len({n}) > 0 and len({n}[0]) > 1 then {n}[0][{j}] {op} {v}"));
                }
            }
            8 | 9 => {
                if let Some(n) = self.name(Is::List) {
                    let v = match self.r.once_in(2) {
                        true => format!("[{}]", self.expr(Is::Int, 2)),
                        false => self.expr(Is::List, 1),
                    };
                    self.line(level, format!("{n} += {v}"));
                }
            }
            10 => {
                // The same list with two names.
                let is = [Is::List, Is::Lists][self.r.under(2)];
                if let Some(n) = self.name(is) {
                    self.fresh += 1;
                    let m = format!("k{}", self.fresh);
                    self.line(level, format!("{m} = {n}"));
                    self.names.push((m, is));
                }
            }
            11 if self.inside => {
                let (c, v) = (self.expr(Is::Bool, 1), self.expr(Is::List, 1));
                self.line(level, format!("if {c} then return {v}"));
            }
            12 | 13 => {
                let (x, l) = (self.unused(), self.expr(Is::List, 2));
                match self.r.under(4) {
                    0 => {
                        let l = self.expr(Is::Lists, 1);
                        self.line(level, format!("for {x} in {l} do"));
                        self.names.push((x, Is::List));
                    }
                    1 => {
                        self.fresh += 1;
                        let i = format!("i{}", self.fresh);
                        self.line(level, format!("for [{i} {x}] in enumerate({l}) do"));
                        self.names.extend([(i, Is::Int), (x, Is::Int)]);
                    }
                    _ => {
                        self.line(level, format!("for {x} in {l} do"));
                        self.names.push((x, Is::Int));
                    }
                }
                let known = self.names.len();
                let was = std::mem::replace(&mut self.in_loop, true);
                self.body(level + 1, 1);
                if self.r.once_in(2) {
                    let (c, w) = (self.expr(Is::Bool, 1), self.r.pick(&["break", "continue"]));
                    self.line(level + 1, format!("if {c} then {w}"));
                }
                self.body(level + 1, 1);
                self.in_loop = was;
                self.names.truncate(known - 1);
                if self.names.last().is_some_and(|n| n.0.starts_with('i')) {
                    self.names.pop();
                }
                self.line(level, "end");
            }
            14 => {
                let c = self.expr(Is::Bool, 2);
                self.line(level, format!("if {c} then"));
                self.body(level + 1, 2);
                if self.r.once_in(2) {
                    self.line(level, "else");
                    self.body(level + 1, 1);
                }
                self.line(level, "end");
            }
            15 => {
                let l = self.any_list(2);
                self.line(level, format!("match {l}"));
                for _ in 0..1 + self.r.under(3) {
                    let p = self.r.pick(&[
                        "[]",
                        "[p]",
                        "[p q ..r]",
                        "[..r]",
                        "[_ [p ..r] .._]",
                        "[1 _ ..r]",
                        "[p p2 p3]",
                        "[\"a\" ..r]",
                        "[[] .._] | [_ _]",
                    ]);
                    let shown: Vec<&str> =
                        ["p", "q", "r"].into_iter().filter(|n| p.split(|c: char| !c.is_alphanumeric()).any(|w| w == *n)).collect();
                    self.line(level + 1, format!("{p} -> print(\"{p2}\" {})", shown.join(" "), p2 = p.replace('"', "'")));
                }
                self.line(level + 1, "_ -> print(\"none\")");
                self.line(level, "end");
            }
            16 if level > 0 => {
                // A function that sees the names around it.
                self.fresh += 1;
                let f = format!("g{}", self.fresh);
                let body = self.function(Is::Int, 2);
                if body.starts_with("fn(") {
                    self.line(level, format!("{f} = {body}"));
                    self.given.push(f);
                }
            }
            _ => {
                let (l, f) = (self.expr(Is::List, 1), self.unused());
                self.names.push((f.clone(), Is::Int));
                let v = self.expr(Is::Text, 1);
                self.names.pop();
                self.line(level, format!("each({l} fn({f}) = print({f} {v}))"));
            }
        }
    }

    fn program(seed: u64) -> String {
        let mut w = Writer {
            r: Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0x1157),
            out: START.into(),
            names: Vec::new(),
            given: Vec::new(),
            fresh: 0,
            said: 0,
            wrong: 0,
            inside: true,
            in_loop: false,
        };
        w.wrong = [50, 5000, 5000][w.r.under(3)];
        w.out += "fn say2(v) = say(\"in\" v)\n";
        let count = w.r.under(3);
        for f in 0..count {
            w.names = vec![("xs".into(), Is::List), ("a".into(), Is::Int), ("grid".into(), Is::Lists)];
            let given = match w.r.once_in(2) {
                true => format!("a = {} grid = [xs [a]]", w.r.pick(&["1", "len(xs)", "sum(xs)"])),
                false => "a = 2 grid = [[1 2] xs xs]".into(),
            };
            w.line(0, format!("fn f{f}(xs {given})"));
            let n = 2 + w.r.under(5);
            w.body(1, n);
            w.names = vec![("xs".into(), Is::List), ("a".into(), Is::Int)];
            let last = w.expr(Is::List, 1);
            w.line(1, format!("print(xs a grid)\n  {last}"));
            w.line(0, "end");
        }
        (w.inside, w.names) = (false, Vec::new());
        for n in ["xs", "grid"] {
            let is = if n == "xs" { Is::List } else { Is::Lists };
            let v = w.expr(is, 2);
            w.line(0, format!("{n} = {v}"));
            w.names.push((n.into(), is));
        }
        for _ in 0..8 {
            w.statement(0);
            if count > 0 && w.r.once_in(3) {
                let (f, l) = (w.r.under(count), w.expr(Is::List, 1));
                let more = match w.r.under(3) {
                    0 => String::new(),
                    1 => format!(" {}", w.expr(Is::Int, 1)),
                    _ => format!(" {} {}", w.expr(Is::Int, 1), w.expr(Is::Lists, 1)),
                };
                w.line(0, format!("print(f{f}({l}{more}))"));
            }
        }
        let shown: Vec<String> = w.names.iter().map(|n| n.0.clone()).collect();
        w.line(0, format!("print({})", shown.join(" ")));
        w.out
    }
}

/// The program number `seed`.
pub fn program(seed: u64) -> String {
    Writer::program(seed)
}
