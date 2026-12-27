//! What the machine code of a Rythme program calls. Everything that is not a
//! few instructions of the processor (large numbers, texts, the output, the
//! messages of the errors) is the code of `rythme` itself: the same answers.
//!
//! The machine code gives numbers and addresses, so this file is where the
//! `unsafe` is. The rules it relies on:
//! - a value is a pair of words, as `abi.rs` says; the machine code gives
//!   back each `OBJECT` it received, once ([`rythme_drop`]);
//! - a site is a number of `Info::sites`;
//! - `fp` is the frame pointer of the function that calls: at this address,
//!   the one of its caller; just after it, the address where it returns;
//! - everything runs on one thread.

mod abi;

use std::cell::OnceCell;
use std::rc::Rc;

use abi::{Constant, Info, Number, Pack, Place, Question, NONE};
use rythme::ast::{BinOp, Clause, Expr, ExprKind, FnDef, Item, Num, PatKind, Pattern, Stmt, UnOp};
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
#[no_mangle]
pub extern "C" fn main(_: i32, _: *const *const u8) -> i32 {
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
    let first = info.clone();
    let run = thread(whole).spawn(move || start(&first, CALLS));
    // Less room than asked: fewer calls may nest, and E014 comes earlier.
    let run = run.or_else(|_| thread(small).spawn(move || start(&info, CALLS.min(((small - once) / frame.max(1)) as i64))));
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

fn start(info: &Info, calls: i64) {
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
        info: info.clone(),
    };
    STATE.with(|s| s.set(Box::leak(Box::new(state))).ok().expect("one start"));
    (image().entry)(calls);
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
        Question::Constant(i) => match &info.constants[*i as usize] {
            Constant::Text(s) => PatKind::Text(s.as_str().into()),
            Constant::Symbol(s) => PatKind::Symbol(Sym::new(s)),
            Constant::Big(s) => PatKind::Big(Rc::new(BigInt::parse(s, 10).and_then(Result::ok).expect("a number"))),
        },
    }
}

// ----- values -------------------------------------------------------------

fn object(v: Value) -> Raw {
    Raw { kind: abi::OBJECT, bits: Rc::into_raw(Rc::new(v)) as i64 }
}

fn raw(v: Value) -> Raw {
    match v {
        Value::Unit => Raw { kind: abi::UNIT, bits: 0 },
        Value::Bool(b) => Raw { kind: abi::BOOL, bits: b.into() },
        Value::Int(n) => Raw { kind: abi::INT, bits: n },
        Value::Float(x) => Raw { kind: abi::FLOAT, bits: x.to_bits() as i64 },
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
        kind => unreachable!("no value of the kind {kind}"),
    }
}

/// The `n` values from the address `from`, one after the other.
fn values(from: *const Raw, n: i64) -> impl Iterator<Item = Value> {
    // SAFETY: the machine code gives the address of `n` values, in its frame,
    // which stays until the runtime returns.
    let raws = unsafe { std::slice::from_raw_parts(from, n as usize) };
    raws.iter().map(|r| value(r.kind, r.bits))
}

/// Puts a value where the machine code waits for it.
fn give(out: *mut Raw, v: Value) {
    // SAFETY: `out` is a place for one value in the frame of the caller.
    unsafe { out.write(raw(v)) };
}

/// One more owner of an `OBJECT`.
#[no_mangle]
pub extern "C" fn rythme_dup(bits: i64) {
    // SAFETY: an address given by `object`, still counted.
    unsafe { Rc::increment_strong_count(bits as *const Value) };
}

/// One owner less: freed after the last one.
#[no_mangle]
pub extern "C" fn rythme_drop(bits: i64) {
    // SAFETY: an address given by `object`; the caller forgets it now.
    unsafe { Rc::decrement_strong_count(bits as *const Value) };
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
    let here = here(site, fp, kept);
    let f = state().natives[native as usize].func;
    let r = with_interp(|it| f(it, &values(from, n).collect::<Vec<_>>(), here.span()));
    give(out, here.or_stop(r));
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
        Rc::new(Clause { params, guard, body: Expr::new(ExprKind::Unit, at), span: at, ret: None, defaults: Vec::new() })
    };
    let def = FnDef {
        name: Some(Sym::new(&f.name)),
        clauses: f.clauses.iter().map(clause).collect(),
        arity: args.len(),
        doc: None,
        span: Span::default(),
        is_async: false,
    };
    let mut it = Interp::new();
    let f = it.eval_top(&Expr::new(ExprKind::Lambda(Rc::new(def)), Span::default())).expect("a function");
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
    thread_local! {
        static INTERP: std::cell::RefCell<Interp> = std::cell::RefCell::new(Interp::new());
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
    std::process::exit(1)
}
