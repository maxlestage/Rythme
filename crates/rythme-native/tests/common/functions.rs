//! Programs made at random, about functions used as values: kept in names,
//! lists, records and dicts, given to other functions and to those of the
//! language, given back with what they take from around them, called with more
//! or fewer arguments, compared, shown. In one program out of three, values of
//! another kind come where functions (or numbers) are wanted.

use super::deep::Random;

/// What an expression is meant to give.
#[derive(Clone, Copy, PartialEq)]
enum Is {
    Int,
    Bool,
    Text,
    /// Of whole numbers.
    List,
    /// From a whole number to a whole number.
    Fn,
    /// From two whole numbers to one.
    Two,
    /// From a whole number to true or false.
    Asks,
    /// From a function `Fn` to another one.
    Makes,
    /// A list of `Fn`.
    Fns,
    /// `{go: Fn, n: Int}`.
    Rec,
    Any,
}

const KINDS: [Is; 14] =
    [Is::Int, Is::Int, Is::Bool, Is::Text, Is::List, Is::List, Is::Fn, Is::Fn, Is::Fn, Is::Two, Is::Asks, Is::Makes, Is::Fns, Is::Rec];
const NAMES: [&str; 11] = ["a", "b", "f", "f2", "g", "h", "l", "fs", "r", "t", "u"];

const START: &str = "type Shape = Dot | Circle(r) | Box(w h)
fn say(k v)
  print(\"~{k}\" v)
  v
end
fn odd(0) = 0.5
fn odd(1) = \"odd\"
fn odd(2) = fn() = 1
fn odd(3) = ()
fn odd(4) = len
fn odd(5) = Circle
fn odd(6) = fn(x y z) = x
fn odd(7) = [fn(x) = x]
fn odd(k) = Circle(fn(x) = x + k)
fn plus(x y = 2) = x + y
fn less(0) = 0
fn less(n) if n > 5 = n - 5
fn less(n) = n - 1
fn even(n) = n % 2 == 0
fn add(n) = fn(x) = x + n
fn both(f g) = fn(x) = g(f(x))
fn twice(f) = both(f f)
fn flip(f) = fn(a b) = f(b a)
fn use_it(f x) = f(x)
fn times(0 f x) = x
fn times(n f x) = times(n - 1 f f(x))
fn deep(n f)
  if n <= 0 then return f(0)
  1 + deep(n - 1 f)
end
fn down(f n) = if n <= 0 then 0 else 1 + max_by([n] fn(k) = f(f k - 1))
fn kept(f)
  fn inner(x) = if x > 100 then x else f(x) + again(x)
  fn again(x) = if x % 3 == 0 then inner(x + 50) else x
  [inner again]
end
fn tag(f) = if type_of(f) == \"Function\" then \"f\" else \"v\"
";

struct Writer {
    r: Random,
    out: String,
    names: Vec<(String, Is)>,
    fresh: usize,
    said: usize,
    /// One in this many is of another kind.
    wrong: usize,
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
            true => format!("odd({})", self.r.under(10)),
            false => self.plain(is, depth),
        };
        if self.r.once_in(14) {
            self.said += 1;
            return format!("say({} {e})", self.said);
        }
        e
    }

    fn leaf(&mut self, is: Is) -> String {
        if !self.r.once_in(3) {
            if let Some(n) = self.name(is) {
                return n;
            }
        }
        let of: &[&str] = match is {
            Is::Int => &["0", "1", "2", "3", "8", "(-1)", "100"],
            Is::Bool => &["true", "false"],
            Is::Text => &["\"\"", "\"a\"", "\"é\""],
            Is::List => &["[]", "[1]", "[3 1 2 1]", "(0..4)"],
            Is::Fn => &["less", "abs", "plus", "add(1)", "(fn(z) = z * 2)", "(fn(z) = 7 - z)"],
            Is::Two => &["plus", "max", "min", "(fn(y z) = y - z)", "flip(plus)"],
            Is::Asks => &["even", "(fn(z) = z > 2)", "(fn(_) = true)"],
            Is::Makes => &["twice", "(fn(k) = k)", "(fn(k) = both(k less))"],
            Is::Fns => &["[]", "[less]", "[less abs add(3)]", "map([1 2] add)", "kept(less)"],
            Is::Rec => &["{go: less n: 1}", "{n: 2 go: add(5)}"],
            Is::Any => &["()", "2.5", "len", "Circle", "Dot", "[text]", "print"],
        };
        self.r.pick(of).to_string()
    }

    /// A function of values of these kinds, sometimes with a body of several lines.
    fn function(&mut self, from: &[Is], is: Is, depth: usize) -> String {
        let names: Vec<String> = from.iter().map(|_| self.unused()).collect();
        self.names.extend(names.iter().cloned().zip(from.iter().copied()));
        let body = self.expr(is, depth);
        self.names.truncate(self.names.len() - from.len());
        format!("(fn({}) = {body})", names.join(" "))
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
        let one = [Is::Int];
        match is {
            Is::Int => match self.r.under(18) {
                0..=2 => format!("{}({})", self.expr(Is::Fn, d), int(self)),
                3 => format!("{}({} {})", self.expr(Is::Two, d), int(self), int(self)),
                4 => format!("{}({})({})", self.expr(Is::Makes, d), self.expr(Is::Fn, d), int(self)),
                5 => format!("use_it({} {})", self.expr(Is::Fn, d), int(self)),
                6 => format!("times(3 {} {})", self.expr(Is::Fn, d), int(self)),
                7 => format!("deep(4 {})", self.expr(Is::Fn, d)),
                8 => format!("fold({} {} {})", self.expr(Is::List, d), int(self), self.expr(Is::Two, d)),
                9 => format!("sum({} {})", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                10 => format!("{}.go({})", self.atom(Is::Rec, d), int(self)),
                11 => {
                    let f = self.r.pick(&["find", "find_last", "find_index", "find_last_index"]);
                    format!("unwrap_or({f}({} {}) {})", self.expr(Is::List, d), self.expr(Is::Asks, d), int(self))
                }
                12 => format!("fold({} {} fn(z k) = k(z))", self.expr(Is::Fns, d), int(self)),
                13 => format!("len(filter({} {}))", self.expr(Is::List, d), self.expr(Is::Asks, d)),
                14 => format!("{}({})", self.r.pick(&["max", "min"]), self.expr(Is::List, d)),
                15 => {
                    let (f, k) = (self.r.pick(&["index_of", "last_index_of"]), [Is::List, Is::Text][self.r.under(2)]);
                    let part = if k == Is::List { Is::Int } else { k };
                    format!("unwrap_or({f}({} {}) 9)", self.expr(k, d), self.expr(part, d))
                }
                16 => format!("occurrences({} {})", self.expr(Is::Fns, d), self.expr(Is::Fn, d)),
                _ => format!("({} {} {})", int(self), self.r.pick(&["+", "-", "*"]), int(self)),
            },
            Is::Bool => match self.r.under(6) {
                0 | 1 => format!("{}({})", self.expr(Is::Asks, d), int(self)),
                2 => format!("any({} {})", self.expr(Is::List, d), self.expr(Is::Asks, d)),
                3 => {
                    let k = [Is::Fn, Is::Fns, Is::Rec, Is::Int][self.r.under(4)];
                    format!("({} {} {})", self.expr(k, d), self.r.pick(&["==", "!="]), self.expr(k, d))
                }
                _ => format!("({} {} {})", int(self), self.r.pick(&["<", ">=", "=="]), int(self)),
            },
            Is::Text => match self.r.under(4) {
                0 => format!("tag({})", self.expr(Is::Any, d)),
                1 => format!("text({})", self.expr(Is::Fn, d)),
                2 => format!("join({} {})", self.expr(Is::List, d), self.expr(Is::Text, d)),
                _ => format!("({} + text({}))", self.expr(Is::Text, d), int(self)),
            },
            Is::List => match self.r.under(24) {
                0..=2 => format!("map({} {})", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                3 => format!("filter({} {})", self.expr(Is::List, d), self.expr(Is::Asks, d)),
                4 | 5 => format!("sort_by({} {})", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                6 => format!("take_while({} {})", self.expr(Is::List, d), self.expr(Is::Asks, d)),
                7 => format!("flat_map({} {})", self.expr(Is::List, d), self.function(&one, Is::List, d)),
                8 => format!("map({} fn(k) = k({}))", self.expr(Is::Fns, d), int(self)),
                9 => format!("zip_with({} {} {})", self.expr(Is::List, d), self.expr(Is::List, d), self.expr(Is::Two, d)),
                10 => format!("scan({} {} {})", self.expr(Is::List, d), int(self), self.expr(Is::Two, d)),
                11 => format!("iterate({} 4 {})", int(self), self.expr(Is::Fn, d)),
                12 => format!("sort_by_desc({} {})", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                13 => format!("sort_by({} {})", self.expr(Is::List, d), self.function(&one, Is::List, d)),
                14 => format!("unique_by({} {})", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                15 => {
                    let f = self.r.pick(&["partition", "chunk_by", "drop_while"]);
                    format!("flatten({f}({} {}))", self.expr(Is::List, d), self.expr(Is::Asks, d))
                }
                16 => format!("values(group_by({} {}))[0]", self.expr(Is::List, d), self.expr(Is::Fn, d)),
                17 => {
                    let (l, c) = (self.expr(Is::List, d), self.expr(Is::Asks, d));
                    format!("filter_map({l} fn(z) = if {c}(z) then Some(z) else None)")
                }
                18 => format!("update_at({} {} {})", self.expr(Is::List, d), self.r.pick(&["0", "-1", "1"]), self.expr(Is::Fn, d)),
                19 => format!("{}({})", self.r.pick(&["sort", "rotate_by", "reverse"]), self.expr(Is::List, d)),
                20 => {
                    let (l, m) = (self.expr(Is::List, d), self.expr(Is::List, d));
                    if self.r.once_in(2) {
                        format!("interleave({l} {m})")
                    } else {
                        format!("flatten(sort([{l} {m}]))")
                    }
                }
                21 => format!("{}({} {})", self.r.pick(&["intersperse", "rotate_by", "repeat"]), self.expr(Is::List, d), self.r.under(4)),
                22 => format!("flatten(unzip([{} {}]))", self.expr(Is::List, d), self.expr(Is::List, d)),
                _ => format!("[{} {}]", int(self), int(self)),
            },
            Is::Fn => match self.r.under(12) {
                0..=3 => self.function(&one, Is::Int, d),
                4 => format!("add({})", int(self)),
                5 => format!("both({} {})", self.expr(Is::Fn, d), self.expr(Is::Fn, d)),
                6 => format!("{}({})", self.expr(Is::Makes, d), self.expr(Is::Fn, d)),
                7 => format!("{}.go", self.atom(Is::Rec, d)),
                8 => format!("{}({})", self.function(&one, Is::Fn, d), int(self)),
                9 => format!("(fn(z) = {}(z {}))", self.expr(Is::Two, d), int(self)),
                10 => format!("unwrap_or(first({}) less)", self.expr(Is::Fns, d)),
                _ => format!(
                    "{}({} fn(k) = k(3))",
                    self.r.pick(&["max_by", "min_by"]),
                    self.name(Is::Fns).map_or("[less abs]".into(), |n| format!("({n} + [abs])"))
                ),
            },
            Is::Two => match self.r.under(3) {
                0 => format!("flip({})", self.expr(Is::Two, d)),
                _ => self.function(&[Is::Int, Is::Int], Is::Int, d),
            },
            Is::Asks => self.function(&one, Is::Bool, d),
            Is::Makes => match self.r.under(3) {
                0 => format!("(fn(k) = both(k {}))", self.expr(Is::Fn, d)),
                _ => self.function(&[Is::Fn], Is::Fn, d),
            },
            Is::Fns => match self.r.under(6) {
                0 => format!("map({} add)", self.expr(Is::List, d)),
                1 => format!("map({} {})", self.expr(Is::List, d), self.function(&one, Is::Fn, d)),
                2 => format!("map({} {})", self.expr(Is::Fns, d), self.expr(Is::Makes, d)),
                3 => format!("sort_by({} fn(k) = k({}))", self.expr(Is::Fns, d), int(self)),
                4 => format!("kept({})", self.expr(Is::Fn, d)),
                _ => format!("[{} {}]", self.expr(Is::Fn, d), self.expr(Is::Fn, d)),
            },
            Is::Rec => match self.r.under(4) {
                0 => format!("{{..{} go: {}}}", self.expr(Is::Rec, d), self.expr(Is::Fn, d)),
                1 => format!("update({} \"n\" 0 {})", self.expr(Is::Rec, d), self.expr(Is::Fn, d)),
                _ => format!("{{go: {} n: {}}}", self.expr(Is::Fn, d), int(self)),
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
        match self.r.under(if level > 3 { 14 } else { 20 }) {
            0..=3 => {
                let (a, b) = (self.kind(), [Is::Int, Is::List, Is::Text][self.r.under(3)]);
                let (a, b) = (self.expr(a, 2), self.expr(b, 3));
                self.line(level, format!("print({a} {b})"));
            }
            4..=8 => {
                let is = self.kind();
                let v = self.expr(is, 3);
                let n = self.r.pick(&NAMES).to_string();
                self.line(level, format!("{n} = {v}"));
                match self.names.iter_mut().find(|k| k.0 == n) {
                    Some(k) => k.1 = is,
                    None => self.names.push((n, is)),
                }
            }
            9 => {
                if let Some(n) = self.name(Is::Rec) {
                    let v = self.expr(Is::Fn, 2);
                    self.line(level, format!("{n}.go = {v}"));
                }
            }
            10 => {
                if let Some(n) = self.name(Is::Fns) {
                    let v = self.expr(Is::Fn, 2);
                    self.line(level, format!("if len({n}) > 1 then {n}[1] = {v}"));
                }
            }
            11 => {
                let n = self.r.under(6);
                self.line(level, format!("print(down(down {n}) times(30 less 40))"));
            }
            // The function may look at the name that changes.
            12 => {
                if let Some(n) = self.name(Is::List) {
                    let (i, f) = (self.r.pick(&["0", "-1", "1"]), self.expr(Is::Fn, 2));
                    let f = if self.r.once_in(2) { f } else { format!("(fn(z) = {f}(z) + len({n}))") };
                    self.line(level, format!("if len({n}) > 0 then {n} = update_at({n} {i} {f})"));
                }
            }
            13 => {
                if let Some(n) = self.name(Is::Rec) {
                    let (k, f) = (self.r.pick(&["n", "m"]), self.expr(Is::Fn, 2));
                    let f = if self.r.once_in(2) { f } else { format!("(fn(z) = {f}(z) + {n}.n)") };
                    self.line(level, format!("{n} = update({n} \"{k}\" 5 {f})"));
                }
            }
            14 | 15 => {
                let x = self.unused();
                let known = self.names.len();
                let (of, one) = [(Is::Fns, Is::Fn), (Is::List, Is::Int)][self.r.under(2)];
                let l = self.expr(of, 2);
                self.line(level, format!("for {x} in {l} do"));
                self.names.push((x, one));
                self.body(level + 1, 2);
                self.names.truncate(known);
                self.line(level, "end");
            }
            16 => {
                let c = self.expr(Is::Bool, 2);
                self.line(level, format!("if {c} then"));
                self.body(level + 1, 2);
                self.line(level, "else");
                self.body(level + 1, 1);
                self.line(level, "end");
            }
            17 => {
                let k = [Is::Any, Is::Fn, Is::Rec][self.r.under(3)];
                let v = self.expr(k, 2);
                self.line(level, format!("match {v}"));
                self.line(level + 1, "{go n} -> print(\"rec\" go(n))");
                self.line(level + 1, "[k .._] -> print(\"list\" tag(k))");
                self.line(level + 1, "k -> print(\"other\" tag(k) k == k)");
                self.line(level, "end");
            }
            _ => {
                let (l, x) = (self.expr(Is::Fns, 1), self.unused());
                self.names.push((x.clone(), Is::Fn));
                let v = self.expr(Is::Int, 2);
                self.names.pop();
                self.line(level, format!("each({l} fn({x}) = print({x}(2) {v}))"));
            }
        }
    }

    fn program(seed: u64) -> String {
        let mut w = Writer {
            r: Random(seed.wrapping_mul(0xD129_42F0_1AB9_4D5B) ^ 0xF17C),
            out: START.into(),
            names: Vec::new(),
            fresh: 0,
            said: 0,
            wrong: 0,
        };
        w.wrong = [40, 5000, 5000][w.r.under(3)];
        let count = w.r.under(3);
        for f in 0..count {
            w.names = vec![("f".into(), Is::Fn), ("a".into(), Is::Int), ("g".into(), Is::Makes)];
            w.line(0, format!("fn f{f}(f a = 3 g = twice)"));
            let n = 1 + w.r.under(5);
            w.body(1, n);
            w.names = vec![("f".into(), Is::Fn), ("a".into(), Is::Int), ("g".into(), Is::Makes)];
            // (The names may have changed: the last line may be an error.)
            let last = w.expr(Is::Fn, 3);
            w.line(1, last);
            w.line(0, "end");
        }
        w.names = Vec::new();
        for (n, is) in [("fs", Is::Fns), ("r", Is::Rec), ("h", Is::Fn)] {
            let v = w.expr(is, 2);
            w.line(0, format!("{n} = {v}"));
            w.names.push((n.into(), is));
        }
        for _ in 0..8 {
            w.statement(0);
            if count > 0 && w.r.once_in(2) {
                let (f, g, x) = (w.r.under(count), w.expr(Is::Fn, 1), w.expr(Is::Int, 1));
                let more = match w.r.under(3) {
                    0 => String::new(),
                    1 => format!(" {}", w.expr(Is::Int, 1)),
                    _ => format!(" {} {}", w.expr(Is::Int, 1), w.expr(Is::Makes, 1)),
                };
                let call = if w.r.once_in(3) { format!("map([1 2] f{f}({g}{more}))") } else { format!("f{f}({g}{more})({x})") };
                w.line(0, format!("print({call})"));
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
