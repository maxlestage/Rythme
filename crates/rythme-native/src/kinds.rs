//! What the values of some code surely are: their kinds, the bounds of the
//! whole numbers, what the lists hold. `facts` finds them.

use rythme::interp::{MAX_LIST, MAX_TEXT};
use rythme_ir::syntax::BinOp;

/// How a value travels in the machine code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// No value comes here.
    Never,
    Unit,
    Bool,
    /// A whole number of 64 bits, for sure. (An `Int` of the MIR may be larger.)
    Small(Bounds),
    Float,
    List(Of),
    /// One of these, a large number, a text, a symbol, a record, a value of a
    /// `type`, a dict or a set: known when it runs.
    Any,
    /// `a..b` for a `for`, never made as a list. Its numbers, when they surely
    /// are `Small`.
    Range(Option<Bounds>),
    /// The arguments that no definition accepts, for the message.
    Arguments,
    /// A constructor, to call.
    Ctor,
}

/// Bounds of a whole number of 64 bits, both possible.
///
/// `slow`: these numbers may go far beyond [`FAR`], but only by adding
/// [`STEP`] at most each time. To go over 64 bits in this way takes more than
/// fifty days of additions, a billion each second, and nothing else: the code
/// looks all the same, and the program would say it and stop.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bounds {
    pub lo: i64,
    pub hi: i64,
    pub slow: bool,
}

const FAR: i64 = 1 << 62;
const STEP: i64 = 1 << 10;

/// What a list holds: lists of lists... `deep` times, of this.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Of {
    deep: u8,
    base: Base,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Base {
    Never,
    Bool,
    Small(Bounds),
    Float,
    Any,
}

/// Deeper lists hold any value.
const DEEP: u8 = 3;

impl Bounds {
    pub const ALL: Bounds = Bounds { lo: i64::MIN, hi: i64::MAX, slow: false };

    pub fn new(lo: i64, hi: i64) -> Bounds {
        Bounds { lo, hi, slow: false }
    }

    pub fn one(n: i64) -> Bounds {
        Bounds::new(n, n)
    }

    /// Between `-FAR` and `FAR`.
    fn near(self) -> bool {
        -FAR <= self.lo && self.hi <= FAR
    }

    /// Reached by adding a little, or not far.
    fn calm(self) -> bool {
        self.slow || self.near()
    }

    fn step(self) -> bool {
        -STEP <= self.lo && self.hi <= STEP
    }

    /// Can the operation that gives these go over 64 bits, so that it must look?
    pub fn unsure(self) -> bool {
        !self.near()
    }

    pub fn join(self, other: Bounds) -> Bounds {
        let all = Bounds::new(self.lo.min(other.lo), self.hi.max(other.hi));
        Bounds { slow: !all.near() && self.calm() && other.calm(), ..all }
    }

    /// The numbers of both; `None`: there are none.
    pub fn both(self, other: Bounds) -> Option<Bounds> {
        let both = Bounds::new(self.lo.max(other.lo), self.hi.min(other.hi));
        (both.lo <= both.hi).then_some(Bounds { slow: !both.near() && (self.calm() || other.calm()), ..both })
    }

    /// The bounds that a value reached since `old` may keep growing to: the
    /// next one of `stops`, so that the search ends.
    fn wider(self, old: Bounds, stops: &[i64]) -> Bounds {
        let mut new = self;
        if new.lo < old.lo {
            new.lo = stops.iter().rev().copied().find(|s| *s <= new.lo).unwrap_or(i64::MIN);
        }
        if new.hi > old.hi {
            new.hi = stops.iter().copied().find(|s| *s >= new.hi).unwrap_or(i64::MAX);
        }
        Bounds { slow: !new.near() && self.calm(), ..new }
    }

    /// `op`: `+`, `-` or `*`; `None`: maybe a larger number.
    fn arithmetic(op: BinOp, a: Bounds, b: Bounds) -> Option<Bounds> {
        let whole = |x: i64, y: i64| match op {
            BinOp::Add => i128::from(x) + i128::from(y),
            BinOp::Sub => i128::from(x) - i128::from(y),
            _ => i128::from(x) * i128::from(y),
        };
        let ends = [whole(a.lo, b.lo), whole(a.lo, b.hi), whole(a.hi, b.lo), whole(a.hi, b.hi)];
        let (lo, hi) = ends.iter().fold((i128::MAX, i128::MIN), |(lo, hi), n| (lo.min(*n), hi.max(*n)));
        // (Two numbers that are not far apart from those of 64 bits stay exact.)
        let slow = op != BinOp::Mul && (a.calm() && b.step() || a.step() && b.calm());
        if !slow && (lo < i64::MIN.into() || hi > i64::MAX.into()) {
            return None;
        }
        let clamp = |n: i128| n.clamp(i64::MIN.into(), i64::MAX.into()) as i64;
        let new = Bounds::new(clamp(lo), clamp(hi));
        Some(Bounds { slow: slow && !new.near(), ..new })
    }

    fn divided(a: Bounds, b: Bounds) -> Bounds {
        let down = |x: i64, y: i64| x.div_euclid(y);
        let ends = [down(a.lo, b.lo), down(a.lo, b.hi), down(a.hi, b.lo), down(a.hi, b.hi)];
        let new = Bounds::new(*ends.iter().min().expect("four"), *ends.iter().max().expect("four"));
        Bounds { slow: !new.near() && a.calm(), ..new }
    }

    fn remainder(a: Bounds, b: Bounds) -> Bounds {
        let far = |n: i64| n.saturating_sub(n.signum());
        if b.lo > 0 {
            // (A number that is less than the divisor is its own remainder.)
            let hi = if a.lo >= 0 { a.hi.min(far(b.hi)) } else { far(b.hi) };
            return Bounds::new(0, hi);
        }
        Bounds::new(far(b.lo).min(0), far(b.hi).max(0))
    }
}

impl Of {
    pub const ANY: Of = Of { deep: 0, base: Base::Any };

    pub fn none() -> Of {
        Of { deep: 0, base: Base::Never }
    }

    /// Lists of these.
    pub fn only(k: Kind) -> Of {
        let base = match k {
            Kind::Never => Base::Never,
            Kind::Bool => Base::Bool,
            Kind::Small(s) => Base::Small(s),
            Kind::Float => Base::Float,
            Kind::List(of) if of.deep < DEEP => return Of { deep: of.deep + 1, ..of },
            _ => Base::Any,
        };
        Of { deep: 0, base }
    }

    /// What one of the elements is.
    pub fn element(self) -> Kind {
        if self.deep > 0 {
            return Kind::List(Of { deep: self.deep - 1, ..self });
        }
        match self.base {
            Base::Never => Kind::Never,
            Base::Bool => Kind::Bool,
            Base::Small(s) => Kind::Small(s),
            Base::Float => Kind::Float,
            Base::Any => Kind::Any,
        }
    }

    pub fn join(self, other: Of) -> Of {
        let (a, b) = if self.deep <= other.deep { (self, other) } else { (other, self) };
        if a.base == Base::Never {
            return b;
        }
        let base = match (a.base, b.base) {
            _ if a.deep != b.deep => Base::Any,
            (x, Base::Never) => x,
            (Base::Small(x), Base::Small(y)) => Base::Small(x.join(y)),
            (x, y) if x == y => x,
            _ => Base::Any,
        };
        Of { deep: a.deep, base }
    }

    /// With an element of this kind too.
    pub fn with(self, k: Kind) -> Of {
        self.join(Of::only(k))
    }
}

impl Kind {
    pub const LIST: Kind = Kind::List(Of::ANY);
    pub const SMALL: Kind = Kind::Small(Bounds::ALL);

    pub fn list(of: Kind) -> Kind {
        Kind::List(Of::only(of))
    }

    pub fn is_list(self) -> bool {
        matches!(self, Kind::List(_))
    }

    pub fn join(self, other: Kind) -> Kind {
        match (self, other) {
            (Kind::Never, k) | (k, Kind::Never) => k,
            (Kind::Small(a), Kind::Small(b)) => Kind::Small(a.join(b)),
            (Kind::List(a), Kind::List(b)) => Kind::List(a.join(b)),
            (Kind::Range(a), Kind::Range(b)) => Kind::Range(a.zip(b).map(|(a, b)| a.join(b))),
            (a, b) if a == b => a,
            _ => Kind::Any,
        }
    }

    /// `self` was `old` before: its bounds go on to the next ones of `stops`.
    pub fn wider(self, old: Kind, stops: &[i64]) -> Kind {
        match (self, old) {
            (Kind::Small(new), Kind::Small(old)) => Kind::Small(new.wider(old, stops)),
            (Kind::Range(Some(new)), Kind::Range(Some(old))) => Kind::Range(Some(new.wider(old, stops))),
            (Kind::List(Of { deep, base: Base::Small(new) }), Kind::List(Of { base: Base::Small(old), .. })) => {
                Kind::List(Of { deep, base: Base::Small(new.wider(old, stops)) })
            }
            (new, _) => new,
        }
    }

    /// May it be a value that is counted, or hold one (the start of a range)?
    pub fn counted(self) -> bool {
        matches!(self, Kind::Any | Kind::List(_) | Kind::Never | Kind::Range(None))
    }
}

/// The bounds where the search of those of a number that grows stops for a
/// while: some usual ones, and the numbers written in the program.
pub fn stops(written: impl Iterator<Item = i64>) -> Vec<i64> {
    const MOST: usize = 64;
    let mut out: Vec<i64> = [0, 1, 255, STEP, 1 << 20, 1 << 32, 1 << 53, FAR].iter().flat_map(|n| [*n, -*n]).collect();
    for n in written.filter(|n| (-FAR..=FAR).contains(n)).take(MOST) {
        out.extend([n - 1, n, n + 1]);
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// What `a op b` gives when it gives a value.
pub fn binary(op: BinOp, a: Kind, b: Kind) -> Kind {
    let number = |k| matches!(k, Kind::Small(_) | Kind::Float);
    let float = a == Kind::Float || b == Kind::Float;
    match (op, a, b) {
        (_, Kind::Never, _) | (_, _, Kind::Never) => Kind::Never,
        (BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or, ..) => Kind::Bool,
        (BinOp::Add | BinOp::Sub | BinOp::Mul, Kind::Small(a), Kind::Small(b)) => {
            Bounds::arithmetic(op, a, b).map_or(Kind::Any, Kind::Small)
        }
        // (A number and a text give a text.)
        (BinOp::Add, a, b) if number(a) && number(b) => Kind::Float,
        (BinOp::Add, Kind::List(a), Kind::List(b)) => Kind::List(a.join(b)),
        (BinOp::Add, ..) => Kind::Any,
        _ if float => Kind::Float,
        (BinOp::Div, ..) => Kind::Float,
        // (`-9223372036854775808 // -1` is a large number.)
        (BinOp::IntDiv, Kind::Small(a), Kind::Small(b)) if b.lo > 0 => Kind::Small(Bounds::divided(a, b)),
        (BinOp::Mod, Kind::Small(a), Kind::Small(b)) => Kind::Small(Bounds::remainder(a, b)),
        _ => Kind::Any,
    }
}

/// `-x`.
pub fn minus(x: Kind) -> Kind {
    match x {
        Kind::Float | Kind::Never => x,
        Kind::Small(_) => binary(BinOp::Sub, Kind::Small(Bounds::one(0)), x),
        _ => Kind::Any,
    }
}

/// `path` after `x[...]`, `new` at the end of it: what `x` is then.
pub fn changed(x: Kind, path: &[Option<()>], new: &dyn Fn(Kind) -> Kind) -> Kind {
    match (x, path) {
        (x, []) => new(x),
        (Kind::List(of), [Some(()), rest @ ..]) => Kind::List(of.with(changed(of.element(), rest, new))),
        // (A record, a dict; or an error.)
        (x, _) => x,
    }
}

/// What is `deep` elements inside `x`: `x[...][...]`.
pub fn inside(x: Kind, deep: usize) -> Kind {
    (0..deep).fold(x, |x, _| if let Kind::List(of) = x { of.element() } else { Kind::Any })
}

/// What these functions of the language surely give; the others: any value.
const GIVES: [(&str, Kind); 60] = [
    ("print", Kind::Unit),
    ("args", Kind::LIST),
    ("float", Kind::Float),
    ("len", Kind::Small(LENGTH)),
    ("count", Kind::Small(LENGTH)),
    ("is_empty", Kind::Bool),
    ("contains", Kind::Bool),
    ("set_at", Kind::LIST),
    ("insert_at", Kind::LIST),
    ("remove_at", Kind::LIST),
    ("sort", Kind::LIST),
    ("unique", Kind::LIST),
    ("zip", Kind::LIST),
    ("enumerate", Kind::LIST),
    ("flatten", Kind::LIST),
    ("shuffle", Kind::LIST),
    ("chunks", Kind::LIST),
    ("windows", Kind::LIST),
    ("split_at", Kind::LIST),
    ("keys", Kind::LIST),
    ("values", Kind::LIST),
    ("entries", Kind::LIST),
    ("split", Kind::LIST),
    ("chars", Kind::LIST),
    ("lines", Kind::LIST),
    ("words", Kind::LIST),
    ("starts_with", Kind::Bool),
    ("ends_with", Kind::Bool),
    ("is_digit", Kind::Bool),
    ("is_letter", Kind::Bool),
    ("is_space", Kind::Bool),
    ("is_even", Kind::Bool),
    ("is_odd", Kind::Bool),
    ("is_subset", Kind::Bool),
    ("is_disjoint", Kind::Bool),
    ("is_some", Kind::Bool),
    ("is_none", Kind::Bool),
    ("is_ok", Kind::Bool),
    ("is_err", Kind::Bool),
    ("is_nan", Kind::Bool),
    ("is_finite", Kind::Bool),
    ("sqrt", Kind::Float),
    ("sin", Kind::Float),
    ("cos", Kind::Float),
    ("tan", Kind::Float),
    ("asin", Kind::Float),
    ("acos", Kind::Float),
    ("atan", Kind::Float),
    ("log", Kind::Float),
    ("exp", Kind::Float),
    ("cbrt", Kind::Float),
    ("hypot", Kind::Float),
    ("time", Kind::Float),
    ("char_code", Kind::Small(Bounds { lo: 0, hi: char::MAX as i64, slow: false })),
    ("assert", Kind::Unit),
    ("assert_eq", Kind::Unit),
    ("random_seed", Kind::Unit),
    ("cancel", Kind::Unit),
    ("send", Kind::Unit),
    ("close", Kind::Unit),
];

/// The length of a list, of a text, of a dict...
const LENGTH: Bounds = Bounds { lo: 0, hi: if MAX_LIST > MAX_TEXT { MAX_LIST } else { MAX_TEXT } as i64 * 4, slow: false };

/// The positions of a `for`: from 0, and one after the last.
pub const TURNS: Bounds = Bounds { lo: 0, hi: MAX_LIST as i64 * 2, slow: false };

/// What the function of the language of this name gives for arguments of these
/// kinds. `f`: what the last one gives, when it is a known function.
pub fn native(name: &str, args: &[Kind], f: Kind) -> Kind {
    // (`log` of a large number... are Floats too.)
    let known = || GIVES.iter().find(|n| n.0 == name).map_or(Kind::Any, |n| n.1);
    let Some(Kind::List(of)) = args.first() else {
        return if name == "await_all" { Kind::LIST } else { known() };
    };
    match (name, args) {
        ("push", [_, x]) | ("set_at" | "insert_at", [_, _, x]) => Kind::List(of.with(*x)),
        ("remove_at" | "sort" | "unique" | "shuffle" | "reverse" | "take" | "drop" | "slice" | "step_by" | "rotate_by" | "repeat", _)
        | ("filter" | "reject" | "sort_by" | "sort_by_desc" | "take_while" | "drop_while" | "unique_by", _) => Kind::List(*of),
        ("chunks" | "windows" | "split_at" | "chunk_by" | "partition", _) => Kind::list(Kind::List(*of)),
        ("map", [_, _]) => Kind::list(f),
        ("flatten", _) => match of.element() {
            Kind::List(of) => Kind::List(of),
            _ => Kind::LIST,
        },
        ("await_all", _) => Kind::LIST,
        _ => known(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOW: Bounds = Bounds { lo: 0, hi: i64::MAX, slow: true };

    fn add(a: Bounds, b: Bounds) -> Option<Bounds> {
        Bounds::arithmetic(BinOp::Add, a, b)
    }

    #[test]
    fn a_counter_is_small() {
        let stops = stops(std::iter::empty());
        // `i = 0`, then `i += 1` again and again.
        let mut i = Bounds::one(0);
        for _ in 0..40 {
            let next = add(i, Bounds::one(1)).expect("a small number");
            i = i.join(next).wider(i, &stops);
        }
        assert_eq!(i, SLOW);
        assert!(i.unsure());
        // `total += i` may be a large number, soon.
        assert_eq!(add(i, i), None);
        assert_eq!(add(i, Bounds::one(STEP + 1)), None);
        assert_eq!(add(i, Bounds::one(-STEP)), Some(Bounds { lo: -STEP, hi: i64::MAX - STEP, slow: true }));
    }

    #[test]
    fn what_doubles_is_not_small() {
        let stops = stops(std::iter::empty());
        let mut x = Kind::Small(Bounds::one(1));
        for _ in 0..200 {
            x = x.join(binary(BinOp::Add, x, x)).wider(x, &stops);
        }
        assert_eq!(x, Kind::Any);
    }

    #[test]
    fn bounds_are_exact() {
        let few = Bounds::new(-3, 4);
        let all = |op, a: Bounds, b: Bounds| match binary(op, Kind::Small(a), Kind::Small(b)) {
            Kind::Small(s) => (s.lo, s.hi),
            k => panic!("{k:?}"),
        };
        let small = [Bounds::new(-7, -2), Bounds::new(-3, 4), Bounds::one(0), Bounds::one(3), Bounds::new(1, 5), Bounds::new(-1, 1)];
        for a in small {
            for b in small {
                for op in [BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::IntDiv, BinOp::Mod] {
                    if op == BinOp::IntDiv && b.lo <= 0 {
                        continue;
                    }
                    let (lo, hi) = all(op, a, b);
                    for x in a.lo..=a.hi {
                        for y in b.lo..=b.hi {
                            let r = match op {
                                BinOp::Add => x + y,
                                BinOp::Sub => x - y,
                                BinOp::Mul => x * y,
                                _ if y == 0 => continue,
                                BinOp::IntDiv => (x as f64 / y as f64).floor() as i64,
                                _ => x - y * (x as f64 / y as f64).floor() as i64,
                            };
                            assert!(lo <= r && r <= hi, "{x} {op:?} {y} = {r}, not in {lo}..{hi}");
                        }
                    }
                }
            }
        }
        assert_eq!(all(BinOp::Add, few, Bounds::one(1)), (-2, 5));
        assert_eq!(binary(BinOp::Mul, Kind::Small(Bounds::new(0, 1 << 32)), Kind::Small(Bounds::new(0, 1 << 32))), Kind::Any);
        assert_eq!(minus(Kind::Small(Bounds::one(i64::MIN))), Kind::Any);
    }

    #[test]
    fn what_lists_hold() {
        let ints = Kind::list(Kind::Small(Bounds::new(1, 3)));
        let empty = Kind::List(Of::none());
        assert_eq!(ints.join(empty), ints);
        assert_eq!(Kind::list(empty).join(Kind::list(ints)), Kind::list(ints));
        assert_eq!(Kind::list(ints).join(ints), Kind::LIST);
        let Kind::List(of) = Kind::list(ints).join(Kind::list(Kind::list(Kind::Float))) else { panic!("a list") };
        assert_eq!(of.element(), Kind::LIST);
        assert_eq!(native("push", &[ints, Kind::Float], Kind::Any), Kind::LIST);
    }
}
