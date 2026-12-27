//! What can be said of whole numbers without knowing them: a small calculation,
//! which finds that some conditions can never be true together.
//!
//! A number is a polynomial of unknown whole numbers (`2 * n + 1`). The
//! integers of Rythme have no limit, so that the rules of mathematics hold.
//! The answer is only ever "impossible" or "I do not know": when a coefficient
//! gets too large, or when there are too many conditions, it is the second one.

use std::collections::{BTreeMap, BTreeSet};

/// An unknown whole number.
pub type Atom = u32;

/// A product of unknown numbers, in order: `[1, 1, 2]`.
type Product = Vec<Atom>;

/// A sum of products, each with its coefficient (never 0); the empty product
/// is the constant.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Poly {
    terms: BTreeMap<Product, i128>,
}

/// The largest degree and number of terms kept.
const DEGREE: usize = 4;
const TERMS: usize = 40;
/// The most conditions in one calculation.
const CONDITIONS: usize = 300;

impl Poly {
    pub fn constant(n: i128) -> Poly {
        Poly { terms: (n != 0).then_some((Vec::new(), n)).into_iter().collect() }
    }

    pub fn atom(a: Atom) -> Poly {
        Poly { terms: BTreeMap::from([(vec![a], 1)]) }
    }

    /// Its value, when nothing in it is unknown.
    pub fn value(&self) -> Option<i128> {
        match self.terms.len() {
            0 => Some(0),
            1 => self.terms.get(&Vec::new()).copied(),
            _ => None,
        }
    }

    /// `self + k * other`.
    pub fn plus(&self, k: i128, other: &Poly) -> Option<Poly> {
        let mut terms = self.terms.clone();
        for (p, c) in &other.terms {
            let sum = terms.get(p).copied().unwrap_or(0).checked_add(c.checked_mul(k)?)?;
            if sum == 0 {
                terms.remove(p);
            } else {
                terms.insert(p.clone(), sum);
            }
        }
        (terms.len() <= TERMS).then_some(Poly { terms })
    }

    pub fn times(&self, other: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (p, c) in &self.terms {
            for (q, d) in &other.terms {
                let mut product = [p.as_slice(), q].concat();
                product.sort_unstable();
                if product.len() > DEGREE {
                    return None;
                }
                out = out.plus(c.checked_mul(*d)?, &Poly { terms: BTreeMap::from([(product, 1)]) })?;
            }
        }
        Some(out)
    }

    fn constant_part(&self) -> i128 {
        self.terms.get(&Vec::new()).copied().unwrap_or(0)
    }

    fn coefficients(&self) -> impl Iterator<Item = (&Product, i128)> {
        self.terms.iter().filter(|(p, _)| !p.is_empty()).map(|(p, c)| (p, *c))
    }

    /// The largest number that divides every coefficient, without the constant.
    fn divisor(&self) -> i128 {
        self.coefficients().fold(0, |g, (_, c)| gcd(g, c))
    }

    /// `self`, with `value` instead of `a`.
    fn with(&self, a: Atom, value: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (p, c) in &self.terms {
            let rest: Product = p.iter().copied().filter(|b| *b != a).collect();
            let times = p.len() - rest.len();
            let mut term = Poly { terms: BTreeMap::from([(rest, *c)]) };
            for _ in 0..times {
                term = term.times(value)?;
            }
            out = out.plus(1, &term)?;
        }
        Some(out)
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    // (Only `i128::MIN` alone does not fit: then nothing is divided.)
    i128::try_from(a).unwrap_or(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Is {
    /// `>= 0`
    Positive,
    /// `== 0`
    Zero,
    /// `!= 0`
    NotZero,
}

/// `poly >= 0`, `poly == 0` or `poly != 0`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fact {
    pub poly: Poly,
    pub is: Is,
}

impl Fact {
    /// `a >= b + more`
    pub fn at_least(a: &Poly, b: &Poly, more: i128) -> Option<Fact> {
        Some(Fact { poly: a.plus(-1, b)?.plus(-more, &Poly::constant(1))?, is: Is::Positive })
    }

    /// `a == b`, or `a != b`.
    pub fn equal(a: &Poly, b: &Poly, equal: bool) -> Option<Fact> {
        Some(Fact { poly: a.plus(-1, b)?, is: if equal { Is::Zero } else { Is::NotZero } })
    }

    /// Is it true? (Known only when nothing in it is unknown.)
    pub fn value(&self) -> Option<bool> {
        self.poly.value().map(|n| match self.is {
            Is::Positive => n >= 0,
            Is::Zero => n == 0,
            Is::NotZero => n != 0,
        })
    }

    pub fn not(&self) -> Option<Fact> {
        Some(match self.is {
            Is::Positive => Fact { poly: Poly::constant(-1).plus(-1, &self.poly)?, is: Is::Positive },
            Is::Zero => Fact { poly: self.poly.clone(), is: Is::NotZero },
            Is::NotZero => Fact { poly: self.poly.clone(), is: Is::Zero },
        })
    }
}

/// Can these conditions never be all true? `false` when it is not known, or
/// when `work` (how many terms may still be calculated) is spent.
pub fn impossible(facts: &[Fact], work: &mut u64) -> bool {
    refuted(facts.to_vec(), 4, work)
}

/// Takes `n` out of what is left; `false` when there is not enough.
fn spend(work: &mut u64, n: usize) -> bool {
    let n = n as u64;
    let enough = *work >= n;
    *work = work.saturating_sub(n);
    enough
}

fn refuted(facts: Vec<Fact>, splits: u32, work: &mut u64) -> bool {
    let Some(facts) = replaced(facts, work) else { return true };
    if no_solution(&facts, work) {
        return true;
    }
    // `p != 0`: more than 0, or less than 0.
    if splits == 0 {
        return false;
    }
    facts.iter().enumerate().filter(|(_, f)| f.is == Is::NotZero).take(6).any(|(i, f)| {
        let mut side = |sign: i128| {
            let poly = Poly::default().plus(sign, &f.poly)?.plus(-1, &Poly::constant(1))?;
            let mut with = facts.clone();
            with[i] = Fact { poly, is: Is::Positive };
            Some(refuted(with, splits - 1, work))
        };
        side(1) == Some(true) && side(-1) == Some(true)
    })
}

/// Uses each `a == ...` to replace the unknown number `a` everywhere. `None`
/// when a condition is false; those that are true are gone.
fn replaced(mut facts: Vec<Fact>, work: &mut u64) -> Option<Vec<Fact>> {
    loop {
        if !spend(work, facts.iter().map(|f| 1 + f.poly.terms.len()).sum()) {
            // (No condition: nothing is impossible.)
            return Some(Vec::new());
        }
        if facts.iter().any(|f| f.value() == Some(false)) {
            return None;
        }
        facts.retain(|f| f.value().is_none());
        facts.sort_unstable();
        facts.dedup();
        // p >= 0 and -p >= 0: p == 0.
        let opposite = |f: &Fact| Some(Fact { poly: Poly::default().plus(-1, &f.poly)?, is: Is::Positive });
        let twice = facts.iter().position(|f| f.is == Is::Positive && opposite(f).is_some_and(|o| facts.binary_search(&o).is_ok()));
        if let Some(i) = twice {
            let zero = Fact { poly: facts[i].poly.clone(), is: Is::Zero };
            let other = opposite(&facts[i]);
            facts.retain(|f| f.poly != zero.poly && Some(f) != other.as_ref() || f.is != Is::Positive);
            facts.push(zero);
            continue;
        }
        let alone = |f: &Fact| {
            let one = f.poly.coefficients().filter(|(p, c)| p.len() == 1 && c.abs() == 1);
            let mut one = one.filter(|(p, _)| f.poly.coefficients().filter(|(q, _)| q.contains(&p[0])).count() == 1);
            one.next().map(|(p, c)| (p[0], c))
        };
        let found = facts.iter().enumerate().filter(|(_, f)| f.is == Is::Zero).find_map(|(i, f)| {
            let (a, c) = alone(f)?;
            // c * a + rest == 0: a == -c * rest, as c is 1 or -1.
            let rest = f.poly.plus(-c, &Poly::atom(a))?;
            let value = Poly::default().plus(-c, &rest)?;
            let others = facts.iter().enumerate().filter(|(j, _)| *j != i);
            others.map(|(_, g)| Some(Fact { poly: g.poly.with(a, &value)?, is: g.is })).collect::<Option<Vec<_>>>()
        });
        match found {
            Some(new) => facts = new,
            None => return Some(facts),
        }
    }
}

/// The conditions `>= 0` and `== 0` have no solution in whole numbers: each
/// product counts as one more unknown number, with what is true of any product.
fn no_solution(facts: &[Fact], work: &mut u64) -> bool {
    let mut positive: Vec<Poly> = Vec::new();
    for f in facts {
        match f.is {
            Is::Positive => positive.push(f.poly.clone()),
            Is::Zero => {
                // 2 * a + 4 * b == 1 has no solution.
                if f.poly.constant_part() % f.poly.divisor() != 0 {
                    return true;
                }
                positive.push(f.poly.clone());
                positive.extend(Poly::default().plus(-1, &f.poly));
            }
            Is::NotZero => {}
        }
    }
    let known: BTreeSet<Product> = facts.iter().flat_map(|f| f.poly.coefficients().map(|(p, _)| p.clone())).collect();
    let products = products(&positive, &known, work);
    positive.extend(products);
    without_solution(positive, work)
}

/// What is true of the products in `known`.
fn products(positive: &[Poly], known: &BTreeSet<Product>, work: &mut u64) -> Vec<Poly> {
    let mut out = Vec::new();
    let term = |p: &Product| Poly { terms: BTreeMap::from([(p.clone(), 1)]) };
    for p in known.iter().filter(|p| p.len() > 1) {
        // A square is never negative, and never less than its number.
        if p.chunks(2).all(|two| two.len() == 2 && two[0] == two[1]) {
            out.push(term(p));
            if let [a, _] = p[..] {
                out.extend([1, -1].into_iter().filter_map(|k| term(p).plus(k, &Poly::atom(a))));
            }
        }
    }
    // The product of two positive numbers is positive.
    if known.iter().any(|p| p.len() > 1) {
        let few = &positive[..positive.len().min(12)];
        for (i, p) in few.iter().enumerate() {
            for q in &few[i..] {
                if !spend(work, p.terms.len() * q.terms.len()) {
                    return out;
                }
                let Some(product) = p.times(q) else { continue };
                if product.coefficients().all(|(m, _)| m.len() < 2 || known.contains(m)) {
                    out.push(product);
                }
            }
        }
    }
    out
}

/// Are these sums never all `>= 0`? Removes the unknown numbers one by one
/// (the method of Fourier and Motzkin), rounding each condition to whole numbers.
fn without_solution(positive: Vec<Poly>, work: &mut u64) -> bool {
    let round = |p: Poly| {
        let g = p.divisor();
        if g < 2 {
            return p;
        }
        let terms = p.terms.iter().map(|(m, c)| (m.clone(), c.div_euclid(g))).filter(|(_, c)| *c != 0);
        Poly { terms: terms.collect() }
    };
    let mut all: BTreeSet<Poly> = positive.into_iter().map(round).collect();
    loop {
        if all.iter().any(|p| p.value().is_some_and(|n| n < 0)) {
            return true;
        }
        all.retain(|p| p.value().is_none());
        let mut signs: BTreeMap<&Product, (usize, usize)> = BTreeMap::new();
        for p in &all {
            for (m, c) in p.coefficients() {
                let (up, down) = signs.entry(m).or_default();
                *if c > 0 { up } else { down } += 1;
            }
        }
        let Some((next, _)) = signs.into_iter().min_by_key(|(_, (up, down))| up * down) else { return false };
        let next = next.clone();
        let (with, without): (Vec<Poly>, BTreeSet<Poly>) = {
            let (a, b): (Vec<Poly>, Vec<Poly>) = all.into_iter().partition(|p| p.terms.contains_key(&next));
            (a, b.into_iter().collect())
        };
        all = without;
        for p in with.iter().filter(|p| p.terms[&next] > 0) {
            for q in with.iter().filter(|q| q.terms[&next] < 0) {
                let (c, d) = (p.terms[&next], q.terms[&next]);
                if !spend(work, p.terms.len() + q.terms.len()) {
                    return false;
                }
                let g = gcd(c, d);
                let sum = Poly::default().plus(-d / g, p).and_then(|s| s.plus(c / g, q));
                // A condition left out only makes the answer weaker.
                all.extend(sum.map(round));
            }
        }
        if all.len() > CONDITIONS {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn impossible(facts: &[Fact]) -> bool {
        super::impossible(facts, &mut 1_000_000)
    }

    /// A small generator of numbers, the same ones each time.
    struct Chance(u64);

    impl Chance {
        fn below(&mut self, n: u64) -> i128 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            i128::from((self.0 >> 33) % n)
        }
    }

    fn value(p: &Poly, at: &[i128]) -> i128 {
        p.terms.iter().map(|(m, c)| c * m.iter().map(|a| at[*a as usize]).product::<i128>()).sum()
    }

    fn holds(f: &Fact, at: &[i128]) -> bool {
        let n = value(&f.poly, at);
        match f.is {
            Is::Positive => n >= 0,
            Is::Zero => n == 0,
            Is::NotZero => n != 0,
        }
    }

    /// What is called impossible has no solution among small numbers.
    #[test]
    fn impossible_is_never_said_of_what_has_a_solution() {
        let mut chance = Chance(7);
        let mut found = 0;
        for _ in 0..6000 {
            let facts: Vec<Fact> = (0..2 + chance.below(4))
                .map(|_| {
                    let mut poly = Poly::constant(chance.below(13) - 6);
                    for _ in 0..1 + chance.below(3) {
                        let mut term = Poly::constant(chance.below(9) - 4);
                        for _ in 0..1 + chance.below(5) / 3 {
                            term = term.times(&Poly::atom(chance.below(3) as u32)).unwrap();
                        }
                        poly = poly.plus(1, &term).unwrap();
                    }
                    Fact { poly, is: [Is::Positive, Is::Zero, Is::NotZero][chance.below(3) as usize] }
                })
                .collect();
            if impossible(&facts) {
                found += 1;
                for n in 0..15 * 15 * 15 {
                    let at = [n % 15 - 7, n / 15 % 15 - 7, n / 225 - 7];
                    assert!(!facts.iter().all(|f| holds(f, &at)), "{facts:?} at {at:?}");
                }
            }
        }
        assert!(found > 1000, "only {found} impossible groups");
    }

    #[test]
    fn what_it_finds() {
        let n = |k: i128| Poly::constant(k);
        let (a, b, c) = (Poly::atom(0), Poly::atom(1), Poly::atom(2));
        let ge = |p: &Poly, q: &Poly| Fact::at_least(p, q, 0).unwrap();
        let eq = |p: &Poly, q: &Poly| Fact::equal(p, q, true).unwrap();
        // 2a == 2b + 1
        assert!(impossible(&[eq(&n(0).plus(2, &a).unwrap(), &n(1).plus(2, &b).unwrap())]));
        // a >= b, b >= c, c >= a + 1
        assert!(impossible(&[ge(&a, &b), ge(&b, &c), Fact::at_least(&c, &a, 1).unwrap()]));
        // a * a < 0, and a * a < a
        let square = a.times(&a).unwrap();
        assert!(impossible(&[Fact::at_least(&n(0), &square, 1).unwrap()]));
        assert!(impossible(&[Fact::at_least(&a, &square, 1).unwrap()]));
        // a >= 1, b >= 1, a * b < 1
        assert!(impossible(&[ge(&a, &n(1)), ge(&b, &n(1)), Fact::at_least(&n(1), &a.times(&b).unwrap(), 1).unwrap()]));
        // 0 <= a <= 1, a != 0, a != 1
        let not = |k| Fact::equal(&a, &n(k), false).unwrap();
        assert!(impossible(&[ge(&a, &n(0)), ge(&n(1), &a), not(0), not(1)]));
        // Nothing wrong here.
        assert!(!impossible(&[ge(&a, &b), ge(&b, &a)]));
        assert!(!impossible(&[]));
    }

    #[test]
    fn numbers_too_large_are_left_out() {
        let big = Poly::constant(i128::MAX).times(&Poly::atom(0)).unwrap();
        assert_eq!(big.times(&Poly::constant(2)), None);
        assert!(!impossible(&[Fact { poly: big.clone(), is: Is::Positive }, Fact { poly: big, is: Is::NotZero }]));
    }
}
