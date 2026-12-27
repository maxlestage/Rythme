//! Whole numbers as values: an `Int` when it fits in 64 bits, a `Big` otherwise,
//! and the operators between them when 64 bits are not enough. The numbers
//! themselves are in [`crate::bigint`], which knows nothing of values.

use std::borrow::Cow;
use std::rc::Rc;

use crate::ast::BinOp;
use crate::bigint::{too_large, BigInt, LIMIT_BITS};
use crate::diagnostic::Fallible;
use crate::interp::{div_zero, zero_to_negative_power};
use crate::source::Span;
use crate::value::Value;

/// The value of a whole number: an `Int` when it fits in 64 bits.
pub fn value(n: BigInt) -> Value {
    match n.to_i64() {
        Some(i) => Value::Int(i),
        None => Value::Big(Rc::new(n)),
    }
}

/// `value`, unless the number is too large (E023).
pub fn checked(n: BigInt, span: Span) -> Fallible<Value> {
    if n.too_large() {
        return Err(too_large(span));
    }
    Ok(value(n))
}

/// A whole number (`Int` or `Big`) as a `BigInt`.
pub fn big(v: &Value) -> Option<Cow<'_, BigInt>> {
    match v {
        Value::Int(n) => Some(Cow::Owned(BigInt::from_i64(*n))),
        Value::Big(b) => Some(Cow::Borrowed(b)),
        _ => None,
    }
}

/// The value of a whole decimal number, exact (`floor(1e20)`).
pub fn from_whole_f64(f: f64) -> Value {
    if (-9.223_372_036_854_776e18..9.223_372_036_854_776e18).contains(&f) {
        Value::Int(f as i64)
    } else {
        value(BigInt::from_whole_f64(f))
    }
}

/// An arithmetic operator on two whole numbers, one of them large or the
/// result too large for 64 bits.
#[inline(never)]
pub fn binop(op: BinOp, l: &Value, r: &Value, span: Span) -> Fallible<Value> {
    let (a, b) = (big(l).unwrap(), big(r).unwrap());
    match op {
        BinOp::Add => checked(a.add(&b), span),
        BinOp::Sub => checked(a.sub(&b), span),
        BinOp::Mul => {
            if !a.is_zero() && !b.is_zero() && a.bits() + b.bits() - 1 > LIMIT_BITS {
                return Err(too_large(span));
            }
            checked(a.mul(&b), span)
        }
        BinOp::Div => {
            if b.is_zero() {
                return Err(div_zero(span));
            }
            Ok(Value::Float(a.div_f64(&b)))
        }
        BinOp::IntDiv | BinOp::Mod => {
            if b.is_zero() {
                return Err(div_zero(span));
            }
            let (q, m) = a.div_mod_floor(&b);
            Ok(value(if op == BinOp::IntDiv { q } else { m }))
        }
        BinOp::Pow => {
            if b.is_negative() {
                if a.is_zero() {
                    return Err(zero_to_negative_power(span));
                }
                return Ok(Value::Float(a.to_f64().powf(b.to_f64())));
            }
            // 0, 1 and -1 never grow, whatever the exponent.
            match a.to_i64() {
                Some(0) => return Ok(Value::Int(b.is_zero() as i64)),
                Some(1) => return Ok(Value::Int(1)),
                Some(-1) => return Ok(Value::Int(if b.is_even() { 1 } else { -1 })),
                _ => {}
            }
            // The result has at least (bits - 1) * exp + 1 bits.
            match b.to_i64() {
                Some(e) if (a.bits() - 1).saturating_mul(e as u64) < LIMIT_BITS => checked(a.pow(e as u64), span),
                _ => Err(too_large(span)),
            }
        }
        _ => unreachable!("not an arithmetic operator: {op:?}"),
    }
}
