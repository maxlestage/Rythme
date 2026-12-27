//! What the machine code of a Rythme program calls. Everything that is not a
//! few instructions of the processor (large numbers, texts, the output, the
//! messages of the errors) is the code of `rythme` itself: the same answers.
//!
//! The machine code gives numbers and addresses, so this file is where the
//! `unsafe` is. The rules it relies on:
//! - a value is a pair of words, as `abi.rs` says; the machine code gives
//!   back each `OBJECT` and each list it received, once ([`rythme_drop`]), or
//!   gives it to a function that says that it takes it over;
//! - a site is a number of `Info::sites`;
//! - `fp` is the frame pointer of the function that calls: at this address,
//!   the one of its caller; just after it, the address where it returns;
//! - everything runs on one thread.

mod abi;
mod list;

use std::cell::OnceCell;
use std::cmp::Ordering;
use std::ffi::CStr;
use std::rc::Rc;
use std::sync::atomic::{AtomicI64, Ordering::Relaxed};

use abi::{Constant, Info, Number, Pack, Place, Question, NONE};
use list::Bridge;
use rythme::ast::{BinOp, Change, Clause, Expr, ExprKind, FnDef, Item, ListItem, Num, PatKind, Pattern, Step, Stmt, UnOp};
use rythme::bigint::BigInt;
use rythme::buffer::Text;
use rythme::builtins::{self, Builtin};
use rythme::diagnostic::{self, Diagnostic, Fallible};
use rythme::interp::{self, binop, match_pattern, truth, Interp, MAX_LIST, MAX_TEXT};
use rythme::source::{self, Span};
use rythme::symbol::{Sym, SymMap};
use rythme::value::Value;
use rythme::{io, lang};

/// A value of the machine code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Raw {
    kind: i64,
    bits: i64,
}

/// What the compiler puts in the program, under the name `rythme_program`.
#[repr(C)]
struct Image {
    info: *const u8,
    len: usize,
    /// Runs the lines of the program; receives how many calls may nest.
    entry: extern "C" fn(i64),
    constants: *mut Raw,
    globals: *const Raw,
    /// The addresses of the pieces of code of `Info::codes`.
    codes: *const usize,
}

extern "C" {
    static rythme_program: Image;
    fn signal(number: i32, handler: usize) -> usize;
}

/// How many calls may nest: what the `rythme` command allows.
const CALLS: i64 = ((1 << 30) - (128 << 20)) / 1024;
/// The stack for the runtime itself, above the calls of the program.
const MARGIN: usize = 64 << 20;

struct State {
    info: Info,
    questions: Vec<Pattern>,
    natives: Vec<&'static Builtin>,
    /// The words after the name of the program on the command line.
    args: Vec<String>,
    /// Where each piece of code starts, from the lowest address, and its number.
    starts: Vec<(usize, usize)>,
}

thread_local! {
    static STATE: OnceCell<&'static State> = const { OnceCell::new() };
}

fn state() -> &'static State {
    STATE.with(|s| *s.get().expect("the program started"))
}

fn image() -> &'static Image {
    // SAFETY: the compiler writes this table, whole, in every program.
    unsafe { &rythme_program }
}

// ----- the start ----------------------------------------------------------

/// The start of the program.
///
/// # Safety
/// `words` has `n` addresses of texts that end with a 0: the C library calls
/// this once, with them.
#[no_mangle]
pub unsafe extern "C" fn main(n: i32, words: *const *const std::ffi::c_char) -> i32 {
    // SAFETY: `i` is less than `n`.
    let word = |i: i32| unsafe { CStr::from_ptr(*words.add(i as usize)) };
    let args: Vec<String> = (1..n).map(|i| word(i).to_string_lossy().into_owned()).collect();
    // SAFETY: a call of the C library, with the numbers of Linux and macOS:
    // SIGPIPE is ignored, as in any Rust program (`program | head`).
    unsafe { signal(13, 1) };
    // SAFETY: `info` and `len` are those of the table in the program.
    let mut bytes = unsafe { std::slice::from_raw_parts(image().info, image().len) };
    let info = Info::take(&mut bytes);
    let (frame, once) = (info.frame as usize, info.once as usize + MARGIN);
    let whole = CALLS as usize * frame + once;
    let thread = |stack: usize| std::thread::Builder::new().name("rythme".into()).stack_size(stack);
    // (Only what is used of this stack takes memory.)
    let (info, small) = (std::sync::Arc::new(info), once + (1 << 30));
    let (first, same) = (info.clone(), args.clone());
    let run = thread(whole).spawn(move || start(&first, same, CALLS));
    // Less room than asked: fewer calls may nest, and E014 comes earlier.
    let run = run.or_else(|_| thread(small).spawn(move || start(&info, args, CALLS.min(((small - once) / frame.max(1)) as i64))));
    let code = match run {
        Ok(run) => run.join().map_or(101, |()| 0),
        Err(e) => {
            eprintln!("no memory for the stack of the program: {e}");
            1
        }
    };
    // (It also writes what is left of the output.)
    std::process::exit(code)
}

fn start(info: &Info, args: Vec<String>, calls: i64) {
    lang::set(lang::detect());
    for (name, text) in &info.sources {
        source::add(name, text);
    }
    let constants = info.constants.iter().map(|c| match c {
        Constant::Text(s) => Value::text(s),
        Constant::Symbol(s) => Value::Symbol(Sym::new(s)),
        Constant::Big(s) => Value::Big(Rc::new(BigInt::parse(s, 10).and_then(Result::ok).expect("a number"))),
    });
    for (i, v) in constants.enumerate() {
        // SAFETY: the table has as many places as `Info::constants`, and
        // nothing else runs yet.
        unsafe { image().constants.add(i).write(object(v)) };
    }
    // SAFETY: as many addresses as `Info::codes`.
    let codes = unsafe { std::slice::from_raw_parts(image().codes, info.codes.len()) };
    let mut starts: Vec<(usize, usize)> = codes.iter().copied().zip(0..).collect();
    starts.sort_unstable();
    let state = State {
        questions: info.questions.iter().map(|q| Pattern::new(question(q, info), Span::default())).collect(),
        natives: info.natives.iter().map(|n| builtins::lookup(n).expect("a function of the language")).collect(),
        starts,
        args,
        info: info.clone(),
    };
    STATE.with(|s| s.set(Box::leak(Box::new(state))).ok().expect("one start"));
    (image().entry)(calls);
    if counts() {
        // SAFETY: the tables have these lengths, and the program is over.
        unsafe {
            (0..info.constants.len()).for_each(|i| list::forget(*image().constants.add(i)));
            (0..info.globals.len()).for_each(|i| list::forget(*image().globals.add(i)));
        }
        show_count();
    }
}

// ----- what is counted ----------------------------------------------------

/// How many `OBJECT`s and rows of lists exist: the tests look at it. (On one
/// thread: a plain addition.)
static LIVE: AtomicI64 = AtomicI64::new(0);

fn count(n: i64) {
    LIVE.store(LIVE.load(Relaxed) + n, Relaxed);
}

/// Does a test ask how many are left at the end?
fn counts() -> bool {
    std::env::var_os("RYTHME_NATIVE_COUNT").is_some_and(|v| !v.is_empty())
}

fn show_count() {
    io::show_held();
    eprintln!("values left: {}", LIVE.load(Relaxed));
}

fn question(q: &Question, info: &Info) -> PatKind {
    let num = |n: &Number| match n {
        Number::Int(n) => Num::Int(*n),
        Number::Float(x) => Num::Float(*x),
    };
    match q {
        Question::Int(n) => PatKind::Int(*n),
        Question::Float(x) => PatKind::Float(*x),
        Question::Between(a, b) => PatKind::Range(num(a), num(b)),
        Question::Starts(s) => PatKind::Prefix(s.as_str().into(), Box::new(Pattern::new(PatKind::Wildcard, Span::default()))),
        Question::Constant(i) => match &info.constants[*i as usize] {
            Constant::Text(s) => PatKind::Text(s.as_str().into()),
            Constant::Symbol(s) => PatKind::Symbol(Sym::new(s)),
            Constant::Big(s) => PatKind::Big(Rc::new(BigInt::parse(s, 10).and_then(Result::ok).expect("a number"))),
        },
    }
}

// ----- values -------------------------------------------------------------

fn object(v: Value) -> Raw {
    count(1);
    Raw { kind: abi::OBJECT, bits: Rc::into_raw(Rc::new(v)) as i64 }
}

fn raw(v: Value) -> Raw {
    match v {
        Value::Unit => Raw { kind: abi::UNIT, bits: 0 },
        Value::Bool(b) => Raw { kind: abi::BOOL, bits: b.into() },
        Value::Int(n) => Raw { kind: abi::INT, bits: n },
        Value::Float(x) => Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 },
        Value::List(_) => Bridge::default().raw(v),
        v => object(v),
    }
}

/// A copy of the value, which the machine code keeps.
fn value(kind: i64, bits: i64) -> Value {
    match kind {
        abi::UNIT => Value::Unit,
        abi::BOOL => Value::Bool(bits != 0),
        abi::INT => Value::Int(bits),
        abi::FLOAT => Value::Float(f64::from_bits(bits as u64)),
        // SAFETY: an `OBJECT` is an address given by `object`, still counted.
        abi::OBJECT => unsafe { (*(bits as *const Value)).clone() },
        kind if list::is_list(Raw { kind, bits }) => Bridge::default().value(Raw { kind, bits }),
        kind => unreachable!("no value of the kind {kind}"),
    }
}

/// The `n` values from the address `from`, one after the other.
fn given<'a>(from: *const Raw, n: i64) -> &'a [Raw] {
    // SAFETY: the machine code gives the address of `n` values, in its frame,
    // which stays until the runtime returns.
    unsafe { std::slice::from_raw_parts(from, n as usize) }
}

fn values(from: *const Raw, n: i64) -> impl Iterator<Item = Value> {
    given(from, n).iter().map(|r| value(r.kind, r.bits))
}

/// Puts a value where the machine code waits for it.
fn put(out: *mut Raw, r: Raw) {
    // SAFETY: `out` is a place for one value in the frame of the caller.
    unsafe { out.write(r) };
}

fn give(out: *mut Raw, v: Value) {
    put(out, raw(v));
}

fn dup_object(bits: i64) {
    // SAFETY: an address given by `object`, still counted.
    unsafe { Rc::increment_strong_count(bits as *const Value) };
}

fn drop_object(bits: i64) {
    // SAFETY: an address given by `object`; the caller forgets it now.
    let v = unsafe { Rc::from_raw(bits as *const Value) };
    if Rc::strong_count(&v) == 1 {
        count(-1);
    }
}

/// One more owner of an `OBJECT` or of a list.
#[no_mangle]
pub extern "C" fn rythme_dup(kind: i64, bits: i64) {
    list::dup(Raw { kind, bits });
}

/// One owner less: freed after the last one.
#[no_mangle]
pub extern "C" fn rythme_drop(kind: i64, bits: i64) {
    list::forget(Raw { kind, bits });
}

// ----- operations ---------------------------------------------------------

/// Where an operation was called: its site, the frame pointer, and the site
/// of the tail call that led to the function (`NONE` for a usual call).
#[derive(Clone, Copy)]
struct Here {
    site: u32,
    fp: usize,
    kept: u32,
}

fn here(site: i64, fp: usize, kept: i64) -> Here {
    Here { site: site as u32, fp, kept: kept as u32 }
}

impl Here {
    fn span(self) -> Span {
        span(state().info.sites[self.site as usize].at)
    }

    fn extra(self) -> Span {
        span(state().info.sites[self.site as usize].extra)
    }

    /// The value, or the end of the program.
    fn or_stop<T>(self, r: Fallible<T>) -> T {
        r.unwrap_or_else(|d| stop(d, self))
    }
}

fn span((file, start, end): Place) -> Span {
    Span { file, start, end }
}

const BINARY: [BinOp; 13] = [
    BinOp::Add,
    BinOp::Sub,
    BinOp::Mul,
    BinOp::Div,
    BinOp::IntDiv,
    BinOp::Mod,
    BinOp::Pow,
    BinOp::Eq,
    BinOp::Ne,
    BinOp::Lt,
    BinOp::Le,
    BinOp::Gt,
    BinOp::Ge,
];

#[no_mangle]
pub extern "C" fn rythme_binary(out: *mut Raw, op: i64, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) {
    let here = here(site, fp, kept);
    let (a, b) = (Raw { kind: ak, bits: ab }, Raw { kind: bk, bits: bb });
    if list::is_list(a) && list::is_list(b) {
        let (x, y) = (list::elements(a), list::elements(b));
        let bool = |b: bool| Raw { kind: abi::BOOL, bits: b.into() };
        match BINARY[op as usize] {
            BinOp::Add if x.len() + y.len() > MAX_LIST => stop(interp::too_big(true, here.span()), here),
            BinOp::Add => return put(out, list::concat(a, y)),
            BinOp::Eq => return put(out, bool(list::same(x, y))),
            BinOp::Ne => return put(out, bool(!list::same(x, y))),
            op @ (BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge) => {
                if let Some(o) = list::compare(x, y) {
                    return put(
                        out,
                        bool(match op {
                            BinOp::Lt => o == Ordering::Less,
                            BinOp::Le => o != Ordering::Greater,
                            BinOp::Gt => o == Ordering::Greater,
                            _ => o != Ordering::Less,
                        }),
                    );
                }
            }
            _ => {}
        }
    } else if list::is_list(a) || list::is_list(b) {
        // (`xs == ()`: whatever the length of the list.)
        match BINARY[op as usize] {
            BinOp::Eq => return put(out, Raw { kind: abi::BOOL, bits: 0 }),
            BinOp::Ne => return put(out, Raw { kind: abi::BOOL, bits: 1 }),
            _ => {}
        }
    }
    give(out, here.or_stop(binop(BINARY[op as usize], &value(ak, ab), &value(bk, bb), here.span())));
}

/// `-x` and `not x`.
#[no_mangle]
pub extern "C" fn rythme_unary(out: *mut Raw, not: i64, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    let op = if not != 0 { UnOp::Not } else { UnOp::Neg };
    let r = eval(&[value(kind, bits)], |v| Expr::new(ExprKind::Unary(op, Box::new(v(0, here.extra()))), here.span()));
    give(out, here.or_stop(r));
}

/// Does the value answer the question of a pattern?
#[no_mangle]
pub extern "C" fn rythme_matches(question: i64, kind: i64, bits: i64) -> i64 {
    // (No question here is about the lists.)
    if list::is_list(Raw { kind, bits }) {
        return 0;
    }
    match_pattern(&state().questions[question as usize], &value(kind, bits), &SymMap::default(), &mut Vec::new()).into()
}

/// `a..b`: gives how many numbers, and puts the first one in `out`.
#[no_mangle]
pub extern "C" fn rythme_range(out: *mut Raw, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) -> i64 {
    // (Beyond, the machine of `rythme` stops: a range is a list for it.)
    if ak == abi::INT && bk == abi::INT && bb.saturating_sub(ab) < MAX_LIST as i64 {
        give(out, Value::Int(ab));
        return (bb.saturating_sub(ab) + 1).max(0);
    }
    let here = here(site, fp, kept);
    let s = here.span();
    let r = eval(&[value(ak, ab), value(bk, bb)], |v| Expr::new(ExprKind::Range(Box::new(v(0, s)), Box::new(v(1, s))), s));
    let Value::List(l) = here.or_stop(r) else { unreachable!("a range is a list") };
    give(out, l.get(0).cloned().unwrap_or(Value::Unit));
    l.len() as i64
}

/// `"{a} and {b}"`.
#[no_mangle]
pub extern "C" fn rythme_text(out: *mut Raw, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    let (mut long, mut rest) = (None, String::with_capacity(32));
    for (i, part) in values(from, n).enumerate() {
        match part {
            // `"{long}..."` in a loop: the rest goes in the room after it.
            Value::Text(t) if i == 0 && t.len() >= 32 => long = Some(t),
            part => part.write_display(&mut rest),
        }
    }
    let text = match long {
        None => Text::from(rest),
        Some(mut text) => {
            text.push_str(&rest);
            text
        }
    };
    if text.len() > MAX_TEXT {
        let here = here(site, fp, kept);
        stop(interp::too_big(false, here.span()), here);
    }
    give(out, Value::Text(text));
}

/// A function of the language.
#[no_mangle]
pub extern "C" fn rythme_native(out: *mut Raw, native: i64, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    let args = given(from, n);
    let f = state().natives[native as usize];
    if let Some(r) = quick(f.name, args) {
        return put(out, r);
    }
    let here = here(site, fp, kept);
    let mut lists = Bridge::default();
    let values: Vec<Value> = args.iter().map(|r| lists.value(*r)).collect();
    let r = here.or_stop(with_interp(|it| (f.func)(it, &values, here.span())));
    let r = lists.raw(r);
    if taken(f.name) {
        args.iter().for_each(|a| list::forget(*a));
    }
    put(out, r);
}

/// The functions that take over their arguments (`counts::takes`).
fn taken(name: &str) -> bool {
    matches!(name, "push" | "set_at")
}

/// The usual cases of the functions on lists, without a copy of the list. The
/// others, the errors too, are for `rythme`.
fn quick(name: &str, args: &[Raw]) -> Option<Raw> {
    let (l, rest) = args.split_first()?;
    if !list::is_list(*l) {
        return None;
    }
    let len = list::len(*l);
    let index = |r: &Raw| (r.kind == abi::INT && r.bits >= 0).then(|| (r.bits as usize).min(len));
    Some(match (name, rest) {
        ("push", [x]) if len < MAX_LIST => list::append(*l, *x),
        ("set_at", [i, x]) => {
            let (mut l, i) = (*l, list::position(*l, *i)?);
            // SAFETY: the place is used at once.
            let old = unsafe { list::only(&mut l, i).replace(*x) };
            list::forget(old);
            l
        }
        ("take", [n]) => list::slice(*l, 0, index(n)?),
        ("drop", [n]) => list::slice(*l, index(n)?, len),
        ("len" | "count", []) => Raw { kind: abi::INT, bits: len as i64 },
        ("is_empty", []) => Raw { kind: abi::BOOL, bits: (len == 0).into() },
        ("contains", [x]) => {
            let x = std::slice::from_ref(x);
            let found = list::elements(*l).iter().any(|y| list::same(std::slice::from_ref(y), x));
            Raw { kind: abi::BOOL, bits: found.into() }
        }
        ("reverse", []) => list::make(list::elements(*l).iter().rev().map(|x| list::dup(*x))),
        ("sum", []) => return sum(list::elements(*l)),
        // `rythme` only moves the elements: a list among them may be long.
        ("slice", [start, ends @ ..]) => {
            let bound = |r: &Raw| (r.kind == abi::INT).then(|| from_end(r.bits, len));
            let start = bound(start)?;
            let end = ends.first().map_or(Some(len), bound)?;
            list::slice(*l, start, end.max(start))
        }
        ("insert_at", [i, x]) => {
            // (One more place than there are elements.)
            let i = usize::try_from(if i.bits < 0 { i.bits + len as i64 + 1 } else { i.bits });
            let i = i.ok().filter(|i| rest[0].kind == abi::INT && *i <= len)?;
            let (before, after) = list::elements(*l).split_at(i);
            made(len + 1, before.iter().chain([x]).chain(after))
        }
        ("remove_at", [i]) => {
            let i = list::position(*l, *i)?;
            let xs = list::elements(*l);
            made(len - 1, xs[..i].iter().chain(&xs[i + 1..]))
        }
        ("step_by", [n]) if n.kind == abi::INT && n.bits > 0 => {
            let n = n.bits as usize;
            made(len.div_ceil(n), list::elements(*l).iter().step_by(n))
        }
        ("enumerate", []) => list::make(list::elements(*l).iter().enumerate().map(|(i, x)| {
            let i = Raw { kind: abi::INT, bits: i as i64 };
            made(2, [&i, x].into_iter())
        })),
        ("zip", others) if others.iter().all(|l| list::is_list(*l)) => {
            let lists: Vec<&[Raw]> = args.iter().map(|l| list::elements(*l)).collect();
            let n = lists.iter().map(|l| l.len()).min().unwrap_or(0);
            list::make((0..n).map(|i| made(lists.len(), lists.iter().map(|l| &l[i]))))
        }
        ("flatten", []) => {
            let lists = list::elements(*l);
            let size = lists.iter().try_fold(0, |n, l| list::is_list(*l).then(|| n + list::len(*l)))?;
            if size > MAX_LIST {
                return None;
            }
            made(size, lists.iter().flat_map(|l| list::elements(*l)))
        }
        _ => return None,
    })
}

/// A new list with these values, which others hold too.
fn made<'a>(n: usize, values: impl Iterator<Item = &'a Raw>) -> Raw {
    list::make_of(n, values.map(|x| list::dup(*x)))
}

/// A bound of `slice` (negative: from the end), brought into the list.
fn from_end(n: i64, len: usize) -> usize {
    let n = if n < 0 { n + len as i64 } else { n };
    n.clamp(0, len as i64) as usize
}

/// The sum of whole numbers and of Floats; nothing when it needs more.
fn sum(xs: &[Raw]) -> Option<Raw> {
    let (mut whole, mut at) = (0i64, 0);
    while let Some(x) = xs.get(at).filter(|x| x.kind == abi::INT) {
        whole = whole.checked_add(x.bits)?;
        at += 1;
    }
    if at == xs.len() {
        return Some(Raw { kind: abi::INT, bits: whole });
    }
    let mut total = whole as f64;
    for x in &xs[at..] {
        total += match x.kind {
            abi::FLOAT => f64::from_bits(x.bits as u64),
            abi::INT => x.bits as f64,
            _ => return None,
        };
    }
    Some(Raw { kind: abi::FLOAT, bits: total.to_bits() as i64 })
}

/// An error of `map`, `filter`..., whose loop is machine code: with `answer`,
/// what the given function answered is not true or false; else, what it goes
/// through is not a list.
#[no_mangle]
pub extern "C" fn rythme_wrong(native: i64, answer: i64, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    let f = state().natives[native as usize];
    let v = value(kind, bits);
    let r = if answer != 0 {
        let name = Sym::new("#answer");
        with_interp(|it| {
            it.globals.insert(name, v);
            let given = function(None, 1, Expr::new(ExprKind::Var(name), Span::default()), Span::default());
            let given = it.eval_top(&given).expect("a function");
            (f.func)(it, &[Value::list(vec![Value::Unit]), given], here.span())
        })
    } else {
        let print = Value::Builtin(builtins::lookup("print").expect("print"));
        let mut args = vec![v];
        // (`fold` and `scan` have one more, before the function.)
        args.resize(f.min.max(2) - 1, Value::Unit);
        args.push(print);
        with_interp(|it| (f.func)(it, &args, here.span()))
    };
    stop(r.err().expect("an error"), here);
}

/// `fn(_ _) = body`, whose definition is at this place.
fn function(name: Option<Sym>, params: usize, body: Expr, at: Span) -> Expr {
    let params = (0..params).map(|_| Pattern::new(PatKind::Wildcard, at)).collect();
    let clause = Clause { params, defaults: Vec::new(), guard: None, body, span: at, ret: None };
    lambda(name, vec![Rc::new(clause)])
}

fn lambda(name: Option<Sym>, clauses: Vec<Rc<Clause>>) -> Expr {
    let arity = clauses[0].params.len();
    let def = FnDef { name, clauses, arity, doc: None, span: Span::default(), is_async: false };
    Expr::new(ExprKind::Lambda(Rc::new(def)), Span::default())
}

// ----- lists --------------------------------------------------------------

/// `[a b c]`: takes over the values.
#[no_mangle]
pub extern "C" fn rythme_list(out: *mut Raw, from: *const Raw, n: i64) {
    put(out, list::make(given(from, n).iter().copied()));
}

/// `[..l x]`: takes over both.
#[no_mangle]
pub extern "C" fn rythme_append(out: *mut Raw, lk: i64, lb: i64, xk: i64, xb: i64) {
    put(out, list::append(Raw { kind: lk, bits: lb }, Raw { kind: xk, bits: xb }));
}

/// `a + [x y]`: takes over the values of the second list, and `a` with `last`.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn rythme_extend(out: *mut Raw, last: i64, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, from: *const Raw, n: i64) {
    let (a, items) = (Raw { kind: ak, bits: ab }, given(from, n));
    let here = here(site, fp, kept);
    if !list::is_list(a) {
        let r = binop(BinOp::Add, &value(ak, ab), &Value::list(values(from, n).collect()), here.span());
        stop(r.err().expect("not a list"), here);
    }
    if list::len(a) + items.len() > MAX_LIST {
        stop(interp::too_big(true, here.span()), here);
    }
    if last != 0 {
        return put(out, items.iter().fold(a, |l, x| list::append(l, *x)));
    }
    let new = list::concat(a, items);
    items.iter().for_each(|x| list::forget(*x));
    put(out, new);
}

/// `[..l ..x]`: takes over the first one.
#[no_mangle]
pub extern "C" fn rythme_spread(out: *mut Raw, site: i64, fp: usize, kept: i64, lk: i64, lb: i64, xk: i64, xb: i64) {
    let here = here(site, fp, kept);
    let (l, x) = (Raw { kind: lk, bits: lb }, Raw { kind: xk, bits: xb });
    if !list::is_list(x) {
        let r = eval(&[value(xk, xb)], |v| Expr::new(ExprKind::List(vec![ListItem::Spread(v(0, here.extra()))]), here.span()));
        stop(r.err().expect("not a list"), here);
    }
    if list::len(l) + list::len(x) > MAX_LIST {
        stop(interp::too_big(true, here.span()), here);
    }
    // (`[..xs x]` in a loop: `xs` grows where it is.)
    let new = if list::len(l) == 0 { list::dup(x) } else { list::concat(l, list::elements(x)) };
    list::forget(l);
    put(out, new);
}

/// This list is too long.
#[no_mangle]
pub extern "C" fn rythme_sized(site: i64, fp: usize, kept: i64, _: i64) {
    let here = here(site, fp, kept);
    stop(interp::too_big(true, here.span()), here);
}

/// `x[i]`, when it is not an element of a list: a character, or an error.
#[no_mangle]
pub extern "C" fn rythme_index(out: *mut Raw, site: i64, fp: usize, kept: i64, kind: i64, bits: i64, ik: i64, ib: i64) {
    let here = here(site, fp, kept);
    let r = eval(&[value(kind, bits), value(ik, ib)], |v| {
        Expr::new(ExprKind::Index(Box::new(v(0, here.span())), Box::new(v(1, here.extra()))), here.span())
    });
    give(out, here.or_stop(r));
}

/// `for` with `names` names on something that is not made for it.
#[no_mangle]
pub extern "C" fn rythme_items(names: i64, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    let r = eval(&[value(kind, bits)], |v| {
        let body = function(None, names as usize, Expr::new(ExprKind::Unit, here.extra()), here.extra());
        Expr::new(ExprKind::For(Box::new(v(0, here.span())), Box::new(body)), here.span())
    });
    stop(r.err().expect("an error"), here);
}

/// What is left of a list after `n` elements, of a text after `n` bytes; a
/// question said that they exist.
#[no_mangle]
pub extern "C" fn rythme_rest(out: *mut Raw, kind: i64, bits: i64, n: i64) {
    let x = Raw { kind, bits };
    if list::is_list(x) {
        return put(out, list::slice(x, n as usize, list::len(x)));
    }
    let Value::Text(t) = value(kind, bits) else { unreachable!("a list or a text") };
    give(out, Value::Text(Text::from(&t[n as usize..])));
}

/// `a..b` as a list.
#[no_mangle]
pub extern "C" fn rythme_numbers(out: *mut Raw, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) {
    let many = bb.saturating_sub(ab).saturating_add(1).max(0) as usize;
    if ak == abi::INT && bk == abi::INT && many <= MAX_LIST {
        return put(out, list::make((0..many).map(|i| Raw { kind: abi::INT, bits: ab + i as i64 })));
    }
    let here = here(site, fp, kept);
    let s = here.span();
    let r = eval(&[value(ak, ab), value(bk, bb)], |v| Expr::new(ExprKind::Range(Box::new(v(0, s)), Box::new(v(1, s))), s));
    give(out, here.or_stop(r));
}

/// `x[i] = v`, `x[i][j] += v`: takes over `x` and `v`. Everything is checked
/// before anything changes.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn rythme_change(
    out: *mut Raw,
    change: i64,
    site: i64,
    fp: usize,
    kept: i64,
    fk: i64,
    fb: i64,
    vk: i64,
    vb: i64,
    indices: *const Raw,
) {
    let here = here(site, fp, kept);
    let change = &state().info.changes[change as usize];
    let (mut whole, given_value) = (Raw { kind: fk, bits: fb }, Raw { kind: vk, bits: vb });
    let indices = given(indices, change.steps.len() as i64);
    let mut old = whole;
    for i in indices {
        match list::is_list(old).then(|| list::position(old, *i)).flatten() {
            Some(at) => old = list::elements(old)[at],
            None => wrong_change(here, change, whole, indices, given_value),
        }
    }
    let new = match change.op {
        NONE => given_value,
        op => {
            let add = BINARY[op as usize] == BinOp::Add && list::is_list(old) && list::is_list(given_value);
            if add && list::len(old) + list::len(given_value) > MAX_LIST {
                stop(interp::too_big(true, span(change.at)), here);
            }
            let other = || binop(BINARY[op as usize], &value(old.kind, old.bits), &value(vk, vb), span(change.at));
            let new = added(op, old, given_value).or_else(|| other().ok().map(raw));
            let Some(new) = new else { wrong_change(here, change, whole, indices, given_value) };
            list::forget(given_value);
            new
        }
    };
    let mut place: *mut Raw = &mut whole;
    for i in indices {
        // SAFETY: `place` is `whole`, or the element that the turn before
        // gave, in a row that a single list holds: nothing else reads it.
        place = unsafe {
            let at = list::position(*place, *i).expect("checked before");
            list::only(&mut *place, at)
        };
    }
    // SAFETY: the same place, which receives another value.
    list::forget(unsafe { place.replace(new) });
    put(out, whole);
}

/// `a op b` when both are small whole numbers, Floats or, for `+`, lists that
/// are not too long together.
fn added(op: u32, a: Raw, b: Raw) -> Option<Raw> {
    let op = BINARY[op as usize];
    if list::is_list(a) && list::is_list(b) && op == BinOp::Add {
        return Some(list::concat(a, list::elements(b)));
    }
    if a.kind == abi::INT && b.kind == abi::INT {
        let n = match op {
            BinOp::Add => a.bits.checked_add(b.bits),
            BinOp::Sub => a.bits.checked_sub(b.bits),
            BinOp::Mul => a.bits.checked_mul(b.bits),
            _ => None,
        };
        return n.map(|bits| Raw { kind: abi::INT, bits });
    }
    if a.kind == abi::FLOAT && b.kind == abi::FLOAT {
        let (x, y) = (f64::from_bits(a.bits as u64), f64::from_bits(b.bits as u64));
        let x = match op {
            BinOp::Add => x + y,
            BinOp::Sub => x - y,
            BinOp::Mul => x * y,
            _ => return None,
        };
        return Some(Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 });
    }
    None
}

/// The part to change does not exist: the machine of `rythme` says why.
fn wrong_change(here: Here, change: &abi::Change, whole: Raw, indices: &[Raw], new: Raw) -> ! {
    let mut lists = Bridge::default();
    let all: Vec<Value> = [&[whole], indices, &[new]].concat().into_iter().map(|r| lists.value(r)).collect();
    let r = eval(&all, |v| {
        let steps = change.steps.iter().enumerate().map(|(i, (at, whole))| Step::Index(v(i + 1, span(*at)), span(*whole)));
        let op = (change.op != NONE).then(|| (BINARY[change.op as usize], span(change.at)));
        let change = Change { from: v(0, here.extra()), path: steps.collect(), op, value: v(indices.len() + 1, here.span()) };
        Expr::new(ExprKind::Change(Box::new(change)), here.span())
    });
    stop(r.err().expect("an error"), here)
}

/// `if x`: when `x` is not a Bool.
#[no_mangle]
pub extern "C" fn rythme_condition(site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    here.or_stop(truth(&value(kind, bits), here.span()));
}

/// One nested call too many.
#[no_mangle]
pub extern "C" fn rythme_too_deep(site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    let trace = trace(here);
    // The machine of `rythme` makes the message, with no call allowed.
    interp::set_max_depth(0);
    let print = Value::Builtin(builtins::lookup("print").expect("print"));
    let mut d = Interp::new().call(print, Vec::new(), here.span()).err().expect("no call is allowed");
    // How many calls are in progress (a tail call replaced one of them).
    let deep = trace.nested;
    d.message = d.message.replacen('0', &deep.to_string(), 1);
    show(d, trace);
}

/// A name of the program without a value yet.
#[no_mangle]
pub extern "C" fn rythme_unknown(global: i64, site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    let trace = trace(here);
    let info = &state().info;
    let mut it = Interp::new();
    for (i, name) in info.globals.iter().enumerate() {
        // SAFETY: the table has as many values as `Info::globals`.
        let r = unsafe { *image().globals.add(i) };
        if r.kind != abi::NOTHING {
            it.globals.insert(Sym::new(name), value(r.kind, r.bits));
        }
    }
    for name in &info.known {
        it.globals.insert(Sym::new(name), Value::Unit);
    }
    // The names that the file which runs gives later.
    let given = info.given[trace.file as usize].iter().map(|(name, at)| {
        let unit = Expr::new(ExprKind::Unit, Span::default());
        Item::Stmt(Stmt::Let(Pattern::new(PatKind::Bind(Sym::new(name)), span(*at)), unit))
    });
    it.define_items(&given.collect::<Vec<_>>());
    show(it.unknown_name(Sym::new(&info.globals[global as usize]), &Default::default(), here.span()), trace);
}

/// Nothing matches (`abi::NO_CASE`...) these values.
#[no_mangle]
pub extern "C" fn rythme_fail(why: i64, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    let here = here(site, fp, kept);
    let at = here.span();
    let args: Vec<Value> = values(from, n).collect();
    let r = match why {
        abi::NO_CASE => eval(&args, |v| Expr::new(ExprKind::Match(Box::new(v(0, at)), Vec::new()), at)),
        abi::NO_MATCH => Interp::new().bind_global(&Pattern::new(PatKind::Or(Vec::new()), at), args[0].clone()).map(|()| Value::Unit),
        _ => return no_clause(here, args),
    };
    here.or_stop(r);
}

/// The function has no definition for these arguments: shown at its call.
fn no_clause(here: Here, args: Vec<Value>) {
    let info = &state().info;
    let trace = trace(here);
    let f = &info.functions[info.sites[here.site as usize].function as usize];
    // The same function, whose definitions refuse everything.
    let clause = |at: &Place| {
        let at = span(*at);
        let params = args.iter().map(|_| Pattern::new(PatKind::Wildcard, at)).collect();
        let guard = Some(Expr::new(ExprKind::Bool(false), at));
        Rc::new(Clause { params, defaults: Vec::new(), guard, body: Expr::new(ExprKind::Unit, at), span: at, ret: None })
    };
    let name = (!f.name.is_empty()).then(|| Sym::new(&f.name));
    let mut it = Interp::new();
    let f = it.eval_top(&lambda(name, f.clauses.iter().map(clause).collect())).expect("a function");
    let called = trace.called;
    show(it.call(f, args, called).err().expect("no definition"), trace);
}

/// Runs a small expression on these values in the machine of `rythme`:
/// `build` gives it from the names of the values and their places.
fn eval(values: &[Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Fallible<Value> {
    let name = |i: usize| Sym::new(&format!("#v{i}"));
    with_interp(|it| {
        for (i, v) in values.iter().enumerate() {
            it.globals.insert(name(i), v.clone());
        }
        it.eval_top(&build(&|i, at| Expr::new(ExprKind::Var(name(i)), at)))
    })
}

fn with_interp<T>(f: impl FnOnce(&mut Interp) -> T) -> T {
    fn new() -> Interp {
        let mut it = Interp::new();
        it.script_args = state().args.clone();
        it
    }
    thread_local! {
        static INTERP: std::cell::RefCell<Interp> = std::cell::RefCell::new(new());
    }
    INTERP.with(|it| f(&mut it.borrow_mut()))
}

// ----- errors -------------------------------------------------------------

/// The calls in progress.
struct Trace {
    /// The name of each function, and where it was called, the last one first.
    calls: Vec<(String, Span)>,
    /// How many there are, those that are not shown too.
    nested: usize,
    /// Where the function that stops was called.
    called: Span,
    /// The file whose lines run.
    file: u32,
}

/// The piece of code and the site of the call that returns to `address`.
fn caller(state: &State, address: usize) -> Option<(usize, u32)> {
    let i = state.starts.partition_point(|s| s.0 <= address).checked_sub(1)?;
    let (start, code) = state.starts[i];
    let calls = &state.info.codes[code].calls;
    let i = calls.binary_search_by_key(&(address - start), |c| c.0 as usize).ok()?;
    Some((code, calls[i].1))
}

/// Reads the frames, from the one of the function that stops to the line of
/// the file: the machine code keeps nothing for the errors while it runs.
fn trace(here: Here) -> Trace {
    let state = state();
    let info = &state.info;
    let at = |site: u32| span(info.sites[site as usize].at);
    let mut t = Trace { calls: Vec::new(), nested: 0, called: Span::default(), file: 0 };
    let Here { mut site, mut fp, mut kept } = here;
    loop {
        let s = &info.sites[site as usize];
        t.file = s.file;
        if s.function == NONE {
            return t;
        }
        // SAFETY: `fp` is the frame pointer of a function of the program,
        // which another one called: its frame starts with these two words.
        let (up, address) = unsafe { (*(fp as *const usize), *(fp as *const usize).add(1)) };
        let Some((code, from)) = caller(state, address) else { return t };
        let called = at(if kept == NONE { from } else { kept });
        if t.nested == 0 {
            t.called = called;
        }
        t.nested += 1;
        if !s.hidden {
            t.calls.push((info.functions[s.function as usize].name.clone(), called));
        }
        (site, fp) = (from, up);
        // SAFETY: the compiler says that this function keeps a site there.
        kept = info.codes[code].kept.map_or(NONE, |under| unsafe { *((fp - under as usize) as *const u32) });
    }
}

/// Shows the error and stops the program.
fn stop(d: Box<Diagnostic>, here: Here) -> ! {
    show(d, trace(here))
}

fn show(mut d: Box<Diagnostic>, trace: Trace) -> ! {
    // (The small expressions of `eval` call nothing: no call of theirs.)
    d.trace.clear();
    trace.calls.into_iter().for_each(|(name, at)| d.push_frame(name, at));
    io::show_held();
    diagnostic::show(&d, diagnostic::use_color());
    if counts() {
        show_count();
    }
    std::process::exit(1)
}
