//! The functions of the language on vectors and matrices of numbers, in their
//! usual cases: the same operations in the same order as in `rythme`, whose
//! code runs the other cases.

use crate::{abi, list, Raw};

/// Larger products are for `rythme`, which has a limit: the copy of the
/// numbers is little beside them.
const WORK: usize = 1 << 20;

fn number(r: Raw) -> Option<f64> {
    match r.kind {
        abi::FLOAT => Some(f64::from_bits(r.bits as u64)),
        abi::INT => Some(r.bits as f64),
        _ => None,
    }
}

fn raw(x: f64) -> Raw {
    Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 }
}

fn vector(xs: &[f64]) -> Raw {
    list::make(xs.iter().map(|x| raw(*x)))
}

/// Rows of the same length, without an empty one.
struct Matrix {
    cells: Vec<f64>,
    cols: usize,
}

impl Matrix {
    fn of(r: Raw) -> Option<Matrix> {
        let rows = list::is_list(r).then(|| list::elements(r))?;
        let first = rows.first().filter(|row| list::is_list(**row))?;
        let cols = Some(list::len(*first)).filter(|n| *n > 0)?;
        let mut cells = Vec::with_capacity(rows.len() * cols);
        for row in rows {
            let row = list::is_list(*row).then(|| list::elements(*row)).filter(|row| row.len() == cols)?;
            for x in row {
                cells.push(number(*x)?);
            }
        }
        Some(Matrix { cells, cols })
    }

    fn rows(&self) -> std::slice::ChunksExact<'_, f64> {
        self.cells.chunks_exact(self.cols)
    }

    fn raw(&self) -> Raw {
        list::make(self.rows().map(vector))
    }
}

fn product(a: Raw, b: Raw) -> Option<Raw> {
    let m = Matrix::of(a)?;
    let numbers: Option<Vec<f64>> = list::elements(b).iter().map(|x| number(*x)).collect();
    let by_vector = numbers.is_some();
    let n = match numbers {
        Some(cells) => Matrix { cells, cols: 1 },
        None => Matrix::of(b)?,
    };
    if n.rows().len() != m.cols || m.cells.len() * n.cols > WORK {
        return None;
    }
    let mut cells = vec![0.0; m.rows().len() * n.cols];
    for (row, out) in m.rows().zip(cells.chunks_exact_mut(n.cols)) {
        for (x, others) in row.iter().zip(n.rows()) {
            out.iter_mut().zip(others).for_each(|(cell, y)| *cell += x * y);
        }
    }
    Some(if by_vector { vector(&cells) } else { Matrix { cells, cols: n.cols }.raw() })
}

fn transpose(m: Raw) -> Option<Raw> {
    let m = Matrix::of(m)?;
    let column = |c: usize| list::make(m.rows().map(|row| raw(row[c])));
    Some(list::make((0..m.cols).map(column)))
}

/// Two vectors, or two matrices, number by number.
fn both(a: Raw, b: Raw, op: fn(f64, f64) -> f64) -> Option<Raw> {
    if list::len(a) != list::len(b) || list::len(a) == 0 {
        return None;
    }
    if list::is_list(list::elements(a)[0]) {
        let (x, y) = (Matrix::of(a)?, Matrix::of(b)?);
        let cells: Vec<f64> = x.cells.iter().zip(&y.cells).map(|(p, q)| op(*p, *q)).collect();
        return (x.cols == y.cols).then(|| Matrix { cells, cols: x.cols }.raw());
    }
    let pairs = list::elements(a).iter().zip(list::elements(b));
    let all: Option<Vec<f64>> = pairs.map(|(p, q)| Some(op(number(*p)?, number(*q)?))).collect();
    Some(vector(&all?))
}

fn scale(a: Raw, k: f64) -> Option<Raw> {
    if list::is_list(*list::elements(a).first()?) {
        let mut m = Matrix::of(a)?;
        m.cells.iter_mut().for_each(|x| *x *= k);
        return Some(m.raw());
    }
    let all: Option<Vec<f64>> = list::elements(a).iter().map(|x| Some(number(*x)? * k)).collect();
    Some(vector(&all?))
}

fn dot(a: Raw, b: Raw) -> Option<Raw> {
    let (xs, ys) = (list::elements(a), list::elements(b));
    if xs.len() != ys.len() {
        return None;
    }
    let mut total = 0.0;
    for (x, y) in xs.iter().zip(ys) {
        total += number(*x)? * number(*y)?;
    }
    Some(raw(total))
}

/// What the function gives for this list; `None`: `rythme` runs it.
pub fn run(name: &str, l: Raw, rest: &[Raw]) -> Option<Raw> {
    match (name, rest) {
        ("transpose", []) => transpose(l),
        ("vector_scale", [k]) => scale(l, number(*k)?),
        (_, [other]) if !list::is_list(*other) => None,
        ("matmul", [other]) => product(l, *other),
        ("dot", [other]) => dot(l, *other),
        ("vector_add", [other]) => both(l, *other, |p, q| p + q),
        ("vector_sub", [other]) => both(l, *other, |p, q| p - q),
        ("vector_mul", [other]) => both(l, *other, |p, q| p * q),
        _ => None,
    }
}
