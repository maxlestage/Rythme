//! Programs made at random, about records, values of a `type`, options,
//! results, dicts and sets: made, read, changed in place or not (the same
//! value often has several names), taken apart, compared, put in each other;
//! and about promises. In one program out of three, values of another kind
//! come where these ones are wanted.

use super::deep::Random;

/// What an expression is meant to give.
#[derive(Clone, Copy, PartialEq)]
enum Is {
    Int,
    Bool,
    Text,
    /// `{x: Int, tags: List, ...}`.
    Rec,
    Shape,
    /// An option of a whole number.
    Opt,
    /// A result: a whole number or a text.
    Res,
    /// From whole numbers to whole numbers.
    Dict,
    /// Of whole numbers.
    Set,
    /// Of whole numbers.
    List,
    /// Of records.
    Rows,
    Any,
}

const KINDS: [Is; 15] = [
    Is::Int,
    Is::Int,
    Is::Bool,
    Is::Text,
    Is::Rec,
    Is::Rec,
    Is::Shape,
    Is::Shape,
    Is::Opt,
    Is::Res,
    Is::Dict,
    Is::Dict,
    Is::Set,
    Is::List,
    Is::Rows,
];
const NAMES: [&str; 11] = ["a", "b", "r", "r2", "s", "o", "d", "d2", "rows", "t", "u"];

const START: &str = "type Shape = Dot | Circle(r) | Box(w h name)
type Even = Even(half) where half % 2 == 0 or half > 50
fn say(k v)
  print(\"~{k}\" v)
  v
end
fn odd(0) = 0.5
fn odd(1) = \"odd\"
fn odd(2) = [1 [2 \"b\"] 0.0]
fn odd(3) = ()
fn odd(4) = 2 ** 63
fn odd(5) = {y: 1}
fn odd(6) = Err({x: 1})
fn odd(7) = dict([[1 \"one\"]])
fn odd(8) = Some(None)
fn odd(k) = Circle([k])
fn area(Dot) = 0
fn area(Circle(r)) = r * r
fn area(Box(w h _)) = w * h
fn kind(v)
  match v
    {x: 1 tags: []} -> \"x is 1\"
    {x tags: [t .._]} -> \"{x} and {t}\"
    {x} -> \"only {x}\"
    Dot -> \"dot\"
    Circle(1) -> \"one\"
    Circle({x}) -> \"in {x}\"
    Box(w w2 \"b\") if w == w2 -> \"square\"
    Box(_ _ _) | Circle(_) -> \"shape\"
    Some(Some(_)) -> \"twice\"
    Some(n) -> \"some {n}\"
    None -> \"none\"
    Err(e) -> \"error {e}\"
    Ok(_) -> \"fine\"
    Even(h) -> \"even {h}\"
    _ -> \"other\"
  end
end
fn half(n) = if n % 2 == 0 then Ok(n // 2) else Err(\"{n} is odd\")
fn quarter(n)
  h = half(n)?
  q = half(h)?
  Ok(q)
end
fn next(o)
  v = o?
  Some(v + 1)
end
fn moved(r by = 1)
  old = r
  r.x += by
  r.tags = r.tags + [by]
  [old r]
end
fn counted(xs)
  d = dict([])
  for x in xs do d[x] = unwrap_or(get(d x) 0) + 1
  d
end
fn low(n top)
  requires top > 0
  ensures result < top
  ensures result == n or n >= top
  while n >= top do
    invariant n > 0
    n -= top
  end
  if n < top then return n
  0
end
";

struct Writer {
    r: Random,
    out: String,
    names: Vec<(String, Is)>,
    fresh: usize,
    said: usize,
    /// One in this many is of another kind.
    wrong: usize,
    inside: bool,
}

impl Writer {
    fn kind(&mut self) -> Is {
        KINDS[self.r.under(KINDS.len())]
    }

    fn name(&mut self, is: Is) -> Option<String> {
        let of: Vec<&String> = self.names.iter().filter(|n| is == Is::Any || n.1 == is).map(|n| &n.0).collect();
        (!of.is_empty()).then(|| of[self.r.under(of.len())].clone())
    }

    fn unused(&mut self) -> String {
        self.fresh += 1;
        format!("n{}", self.fresh)
    }

    fn expr(&mut self, is: Is, depth: usize) -> String {
        let e = match self.r.once_in(self.wrong) {
            true => format!("odd({})", self.r.under(11)),
            false => self.plain(is, depth),
        };
        if self.r.once_in(14) {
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
        let of: &[&str] = match is {
            Is::Int => &["0", "1", "2", "3", "8", "(-1)", "100", "9223372036854775807"],
            Is::Bool => &["true", "false"],
            Is::Text => &["\"\"", "\"a\"", "\"b\"", "\"é\""],
            Is::Rec => &["{x: 1 tags: []}", "{x: 2 tags: [1 2]}", "{tags: [3] x: 0}", "{x: 5 tags: [] name: \"n\"}"],
            Is::Shape => &["Dot", "Circle(1)", "Box(2 2 \"b\")", "Box(2 3 \"c\")"],
            Is::Opt => &["None", "Some(1)", "Some(4)"],
            Is::Res => &["Ok(1)", "Err(\"e\")", "Ok(8)"],
            Is::Dict => &["dict([])", "dict([[1 2]])", "dict([[1 1] [2 2] [3 3]])"],
            Is::Set => &["set([])", "set([1])", "set([3 1 2])"],
            Is::List => &["[]", "[1]", "[3 1 2 1]", "(0..4)"],
            Is::Rows => &["[]", "[{x: 1 tags: []}]", "[{x: 1 tags: [1]} {x: 2 tags: []}]"],
            Is::Any => &["()", "2.5", ":ok", "[1 \"a\"]", "{}", "{x: 1.0}"],
        };
        self.r.pick(of).to_string()
    }

    /// A function of a value of this kind.
    fn function(&mut self, from: Is, is: Is, depth: usize) -> String {
        let x = self.unused();
        self.names.push((x.clone(), from));
        let body = self.expr(is, depth);
        self.names.pop();
        format!("fn({x}) = {body}")
    }

    fn plain(&mut self, is: Is, depth: usize) -> String {
        if depth == 0 || self.r.once_in(6) {
            return self.leaf(is);
        }
        let d = depth - 1;
        if self.r.once_in(12) {
            let (c, a, b) = (self.expr(Is::Bool, d), self.expr(is, d), self.expr(is, d));
            return format!("(if {c} then {a} else {b})");
        }
        let int = |w: &mut Self| w.expr(Is::Int, d);
        match is {
            Is::Int => match self.r.under(13) {
                0 | 1 => format!("{}.x", self.atom(Is::Rec, d)),
                2 => format!("area({})", self.expr(Is::Shape, d)),
                3 => {
                    let k = [Is::Dict, Is::Set, Is::List, Is::Rec, Is::Rows][self.r.under(5)];
                    format!("len({})", self.expr(k, d))
                }
                4 => {
                    let k = [Is::Opt, Is::Res][self.r.under(2)];
                    format!("unwrap_or({} {})", self.expr(k, d), int(self))
                }
                5 => format!("unwrap_or(get({} {}) {})", self.expr(Is::Dict, d), int(self), int(self)),
                6 => format!("sum(map({} {}))", self.expr(Is::Rows, d), self.function(Is::Rec, Is::Int, d)),
                7 => format!("low({} % 1000 {})", int(self), self.r.pick(&["7", "10", "1", "100"])),
                8 => {
                    let (n, k) = (self.name(Is::Dict).unwrap_or_else(|| "dict([[2 9]])".into()), int(self));
                    format!("(if contains({n} {k}) then {n}[{k}] else 0)")
                }
                9 => format!("Even({}{}).half", self.r.pick(&["", "2 * ", "2 * "]), int(self)),
                _ => {
                    let op = self.r.pick(&["+", "-", "*", "+"]);
                    format!("({} {op} {})", int(self), int(self))
                }
            },
            Is::Bool => match self.r.under(8) {
                0 | 1 => {
                    let k = self.kind();
                    let op = self.r.pick(&["==", "!=", "=="]);
                    format!("({} {op} {})", self.expr(k, d), self.expr(k, d))
                }
                2 => {
                    let k = [Is::Dict, Is::Set, Is::List][self.r.under(3)];
                    format!("contains({} {})", self.expr(k, d), int(self))
                }
                3 => format!("contains({} {})", self.expr(Is::Rec, d), self.r.pick(&["\"x\"", "\"name\"", "\"more\""])),
                4 => format!("is_some({})", self.expr(Is::Opt, d)),
                5 => format!("is_ok({})", self.expr(Is::Res, d)),
                6 => format!("any({} {})", self.expr(Is::Rows, d), self.function(Is::Rec, Is::Bool, d)),
                _ => format!("({} {} {})", int(self), self.r.pick(&["<", ">=", "=="]), int(self)),
            },
            Is::Text => match self.r.under(4) {
                0 | 1 => {
                    let k = self.kind();
                    format!("kind({})", self.expr(k, d))
                }
                2 => format!("({} + {})", self.expr(Is::Text, d), self.expr(Is::Text, d)),
                _ => format!("\"<{{{}}}>\"", self.name(Is::Any).unwrap_or_else(|| "1".into())),
            },
            Is::Rec => match self.r.under(9) {
                0 | 1 => format!("{{x: {} tags: {}}}", int(self), self.expr(Is::List, d)),
                2 | 3 => {
                    let k = self.kind();
                    let (r, v) = (self.expr(Is::Rec, d), self.expr(k, d));
                    match self.r.under(4) {
                        0 => format!("{{..{r} more: {v}}}"),
                        1 => format!("{{..{r} x: {}}}", int(self)),
                        2 => format!("{{more: {v} ..{r}}}"),
                        _ => format!("{{..{r} ..{}}}", self.expr(Is::Rec, d)),
                    }
                }
                4 => format!("moved({} {})[1]", self.expr(Is::Rec, d), int(self)),
                5 => format!("moved({})[0]", self.expr(Is::Rec, d)),
                6 => format!("put({} \"{}\" {})", self.expr(Is::Rec, d), self.r.pick(&["x", "more"]), int(self)),
                7 => format!("remove({} \"{}\")", self.expr(Is::Rec, d), self.r.pick(&["name", "more"])),
                _ => {
                    let n = self.name(Is::Rows).unwrap_or_else(|| "[{x: 9 tags: [9]}]".into());
                    format!("(if len({n}) > 1 then {n}[1] else {})", self.expr(Is::Rec, d))
                }
            },
            Is::Shape => match self.r.under(4) {
                0 | 1 => format!("Circle({})", int(self)),
                2 => format!("Box({} {} {})", int(self), int(self), self.expr(Is::Text, d)),
                _ => "Dot".into(),
            },
            Is::Opt => match self.r.under(9) {
                0 | 1 => format!("Some({})", int(self)),
                2 => format!("next({})", self.expr(Is::Opt, d)),
                3 => format!("get({} {})", self.expr(Is::Dict, d), int(self)),
                4 => format!("get({} \"{}\")", self.expr(Is::Rec, d), self.r.pick(&["x", "x", "none"])),
                5 => format!("map({} {})", self.expr(Is::Opt, d), self.function(Is::Int, Is::Int, d)),
                6 => format!("{}({})", self.r.pick(&["first", "last", "max", "min"]), self.expr(Is::List, d)),
                7 => format!("get({} {})", self.expr(Is::List, d), int(self)),
                _ => format!("index_of({} {})", self.expr(Is::List, d), int(self)),
            },
            Is::Res => match self.r.under(5) {
                0 => format!("half({})", int(self)),
                1 => format!("quarter({})", int(self)),
                2 => format!("ok_or({} {})", self.expr(Is::Opt, d), self.expr(Is::Text, d)),
                3 => format!("map({} {})", self.expr(Is::Res, d), self.function(Is::Int, Is::Int, d)),
                _ => format!("Ok({})", int(self)),
            },
            Is::Dict => match self.r.under(7) {
                0 | 1 => format!("counted({})", self.expr(Is::List, d)),
                2 | 3 => format!("put({} {} {})", self.expr(Is::Dict, d), int(self), int(self)),
                4 => format!("remove({} {})", self.expr(Is::Dict, d), int(self)),
                5 => {
                    let (k, v) = (self.unused(), self.unused());
                    self.names.extend([(k.clone(), Is::Int), (v.clone(), Is::Int)]);
                    let body = self.expr(Is::Bool, d);
                    self.names.truncate(self.names.len() - 2);
                    format!("filter({} fn({k} {v}) = {body})", self.expr(Is::Dict, d))
                }
                _ => format!("dict(map({} {}))", self.expr(Is::List, d), "fn(z) = [z z * z]"),
            },
            Is::Set => match self.r.under(6) {
                0 | 1 => format!("set({})", self.expr(Is::List, d)),
                2 => {
                    let f = self.r.pick(&["union", "intersection", "difference"]);
                    format!("{f}({} {})", self.expr(Is::Set, d), self.expr(Is::Set, d))
                }
                3 => format!("union({} set([{}]))", self.expr(Is::Set, d), int(self)),
                4 => format!("remove({} {})", self.expr(Is::Set, d), int(self)),
                _ => format!("map({} {})", self.expr(Is::Set, d), self.function(Is::Int, Is::Int, d)),
            },
            Is::List => match self.r.under(7) {
                0 => format!("[{} {}]", int(self), int(self)),
                1 => format!("{}({})", self.r.pick(&["keys", "values"]), self.expr(Is::Dict, d)),
                2 => format!("{}.tags", self.atom(Is::Rec, d)),
                3 => format!("map({} {})", self.expr(Is::Rows, d), self.function(Is::Rec, Is::Int, d)),
                4 => format!("values({})", self.expr(Is::Set, d)),
                5 => format!("push({} {})", self.expr(Is::List, d), int(self)),
                _ => format!("({} + {})", self.expr(Is::List, d), self.expr(Is::List, d)),
            },
            Is::Rows => match self.r.under(4) {
                0 => format!("moved({} {})", self.expr(Is::Rec, d), int(self)),
                1 => format!("map({} {})", self.expr(Is::List, d), self.function(Is::Int, Is::Rec, d)),
                2 => format!("filter({} {})", self.expr(Is::Rows, d), self.function(Is::Rec, Is::Bool, d)),
                _ => format!("[{} {}]", self.expr(Is::Rec, d), self.expr(Is::Rec, d)),
            },
            Is::Any => {
                let k = self.kind();
                self.plain(k, depth)
            }
        }
    }

    /// Something that a field is read from.
    fn atom(&mut self, is: Is, d: usize) -> String {
        self.name(is).unwrap_or_else(|| format!("({})", self.expr(is, d)))
    }

    fn line(&mut self, level: usize, s: impl AsRef<str>) {
        self.out += &"  ".repeat(level);
        self.out += s.as_ref();
        self.out.push('\n');
    }

    fn body(&mut self, level: usize, count: usize) {
        let known = self.names.len();
        (0..count).for_each(|_| self.statement(level));
        self.names.truncate(known);
    }

    fn statement(&mut self, level: usize) {
        let op = self.r.pick(&["=", "+=", "-=", "=", "*="]);
        match self.r.under(if level > 3 { 14 } else { 20 }) {
            0 | 1 => {
                let (a, b) = (self.kind(), self.kind());
                let (a, b) = (self.expr(a, 2), self.expr(b, 2));
                self.line(level, format!("print({a} {b})"));
            }
            2..=5 => {
                let is = self.kind();
                let v = self.expr(is, 3);
                let n = self.r.pick(&NAMES).to_string();
                self.line(level, format!("{n} = {v}"));
                match self.names.iter_mut().find(|k| k.0 == n) {
                    Some(k) => k.1 = is,
                    None => self.names.push((n, is)),
                }
            }
            6 | 7 => {
                if let Some(n) = self.name(Is::Rec) {
                    let v = self.expr(Is::Int, 2);
                    let s = match self.r.under(4) {
                        0 => format!("{n}.tags = {}", self.expr(Is::List, 2)),
                        1 => format!("if len({n}.tags) > 1 then {n}.tags[1] {op} {v}"),
                        2 => format!("{n}.new = {v}"),
                        _ => format!("{n}.x {op} {v}"),
                    };
                    self.line(level, s);
                }
            }
            8 | 9 => {
                if let Some(n) = self.name(Is::Dict) {
                    let (k, v) = (self.expr(Is::Int, 1), self.expr(Is::Int, 2));
                    let sure = if op == "=" || self.r.once_in(6) { String::new() } else { format!("if contains({n} {k}) then ") };
                    self.line(level, format!("{sure}{n}[{k}] {op} {v}"));
                }
            }
            10 => {
                if let Some(n) = self.name(Is::Rows) {
                    let v = self.expr(Is::Int, 2);
                    let (i, part) = (self.r.pick(&["0", "1", "-1"]), self.r.pick(&["x", "tags", "x", "deep"]));
                    let v = if part == "tags" { format!("[{v}]") } else { v };
                    let op = if part == "deep" { "=" } else { op };
                    self.line(level, format!("if len({n}) > 1 then {n}[{i}].{part} {op} {v}"));
                }
            }
            11 | 12 => {
                // The same value with two names.
                let is = [Is::Rec, Is::Dict, Is::Rows, Is::Set][self.r.under(4)];
                if let Some(n) = self.name(is) {
                    self.fresh += 1;
                    let m = format!("k{}", self.fresh);
                    self.line(level, format!("{m} = {n}"));
                    self.names.push((m, is));
                }
            }
            13 if self.inside => {
                let (c, v) = (self.expr(Is::Bool, 1), self.expr(Is::Rec, 1));
                self.line(level, format!("if {c} then return {v}"));
            }
            14 | 15 => {
                let x = self.unused();
                let known = self.names.len();
                if self.r.once_in(3) {
                    let (v, d) = (self.unused(), self.expr(Is::Dict, 2));
                    self.line(level, format!("for {x} {v} in {d} do"));
                    self.names.extend([(x, Is::Int), (v, Is::Int)]);
                } else {
                    let (of, one) = [(Is::Rows, Is::Rec), (Is::Set, Is::Int), (Is::List, Is::Int)][self.r.under(3)];
                    let l = self.expr(of, 2);
                    self.line(level, format!("for {x} in {l} do"));
                    self.names.push((x, one));
                }
                if self.r.once_in(4) {
                    if let Some(n) = self.names[..known].iter().find(|n| n.1 == Is::Int).map(|n| n.0.clone()) {
                        let c = self.r.pick(&["< 200", "!= 3", "> -50", "== 1 or 1 < 2"]);
                        self.line(level + 1, format!("invariant {n} {c}"));
                    }
                }
                self.body(level + 1, 1);
                if self.r.once_in(2) {
                    let (c, w) = (self.expr(Is::Bool, 1), self.r.pick(&["break", "continue"]));
                    self.line(level + 1, format!("if {c} then {w}"));
                }
                self.body(level + 1, 1);
                self.names.truncate(known);
                self.line(level, "end");
            }
            16 => {
                let c = self.expr(Is::Bool, 2);
                self.line(level, format!("if {c} then"));
                self.body(level + 1, 2);
                if self.r.once_in(2) {
                    self.line(level, "else");
                    self.body(level + 1, 1);
                }
                self.line(level, "end");
            }
            17 | 18 => {
                let k = [Is::Rec, Is::Shape, Is::Opt, Is::Res][self.r.under(4)];
                let v = self.expr(k, 2);
                self.line(level, format!("match {v}"));
                let arms: &[(&str, &str)] = match k {
                    Is::Rec => &[("{x: 1}", ""), ("{x tags: [_ ..q]}", "x q"), ("{new more}", "new more"), ("{tags}", "tags")],
                    Is::Shape => &[("Dot", ""), ("Circle(p)", "p"), ("Box(p _ q)", "p q"), ("Circle(1) | Box(_ _ _)", "")],
                    Is::Opt => &[("None", ""), ("Some(1)", ""), ("Some(p)", "p"), ("Some({x})", "x")],
                    _ => &[("Ok(1)", ""), ("Ok(p)", "p"), ("Err(p)", "p"), ("Err({x: p})", "p")],
                };
                for _ in 0..1 + self.r.under(3) {
                    let (p, names) = arms[self.r.under(arms.len())];
                    self.line(level + 1, format!("{p} -> print(\"{}\" {names})", p.replace(['{', '}'], "'")));
                }
                self.line(level + 1, "v9 -> print(\"other\" v9)");
                self.line(level, "end");
            }
            _ => {
                let (l, x) = (self.expr(Is::Rows, 1), self.unused());
                self.names.push((x.clone(), Is::Rec));
                let v = self.expr(Is::Text, 1);
                self.names.pop();
                self.line(level, format!("each({l} fn({x}) = print({x} {v}))"));
            }
        }
    }

    fn program(seed: u64) -> String {
        let mut w = Writer {
            r: Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0x3EC0),
            out: START.into(),
            names: Vec::new(),
            fresh: 0,
            said: 0,
            wrong: 0,
            inside: true,
        };
        w.wrong = [50, 5000, 5000][w.r.under(3)];
        let count = w.r.under(3);
        for f in 0..count {
            w.names = vec![("r".into(), Is::Rec), ("d".into(), Is::Dict), ("a".into(), Is::Int)];
            w.line(0, format!("fn f{f}(r d = counted(r.tags) a = r.x)"));
            if w.r.once_in(3) {
                w.line(1, "requires len(r.tags) < 5 or a == 1");
            }
            if w.r.once_in(3) {
                let c = w.r.pick(&["result != r or a < 100", "contains(result \"x\")", "len(d) >= 0"]);
                w.line(1, format!("ensures {c}"));
            }
            let n = 2 + w.r.under(5);
            w.body(1, n);
            w.names = vec![("r".into(), Is::Rec), ("a".into(), Is::Int)];
            let last = w.expr(Is::Rec, 1);
            w.line(1, format!("print(r d a)\n  {last}"));
            w.line(0, "end");
        }
        (w.inside, w.names) = (false, Vec::new());
        for (n, is) in [("r", Is::Rec), ("d", Is::Dict), ("rows", Is::Rows)] {
            let v = w.expr(is, 2);
            w.line(0, format!("{n} = {v}"));
            w.names.push((n.into(), is));
        }
        for _ in 0..8 {
            w.statement(0);
            if count > 0 && w.r.once_in(3) {
                let (f, r) = (w.r.under(count), w.expr(Is::Rec, 1));
                let more = match w.r.under(3) {
                    0 => String::new(),
                    1 => format!(" {}", w.expr(Is::Dict, 1)),
                    _ => format!(" {} {}", w.expr(Is::Dict, 1), w.expr(Is::Int, 1)),
                };
                w.line(0, format!("print(f{f}({r}{more}))"));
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
