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
//! - each thread has its own copy of the program and of its values: nothing of
//!   it goes from one to another (`tasks.rs`).

mod abi;
mod alloc;
mod bridge;
mod calls;
mod failure;
mod given;
mod landing;
mod list;
mod load;
mod map;
mod numbers;
mod order;
mod quick;
mod tasks;
mod written;

use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use abi::{Assembled, Constant, Info, Number, Pack, Place, Question, NONE};
use bridge::Bridge;
use load::image;
use rythme::ast::{
    BinOp, Change, Clause, Expr, ExprKind, FnDef, Item, ListItem, Num, PatKind, Pattern, PromiseKind, RecordItem, Step, Stmt, UnOp,
};
use rythme::bigint::BigInt;
use rythme::buffer::Text;
use rythme::builtins::{self, Builtin, Category};
use rythme::diagnostic::{Diagnostic, Fallible};
use rythme::dict::Map;
use rythme::interp::{self, binop, match_pattern, truth, Interp, MAX_LIST, MAX_TEXT};
use rythme::source::{self, Span};
use rythme::symbol::{Sym, SymMap};
use rythme::value::{int_digits, CtorInfo, Shape, Value};
use rythme::{io, lang, t, window};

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
    /// For each function used as a value (`Info::callables`, from 1) and each
    /// number of arguments, the code to call and the one to go to in tail
    /// position, or 0.
    entries: *const usize,
    /// For each number of arguments, the code that calls one of `entries`
    /// for the runtime.
    backs: *const usize,
    /// Where the machine code keeps the places of fields (`Info::cells`).
    cells: *mut i64,
    /// The address of what says that the task of this thread must stop.
    stop: *mut *const AtomicBool,
}

#[global_allocator]
static MEMORY: alloc::Memory = alloc::Memory;

/// How many calls may nest: what the `rythme` command allows.
const CALLS: i64 = ((1 << 30) - (64 << 20)) / 1024;
/// The stack for the runtime itself, above the calls of the program.
const MARGIN: usize = 64 << 20;

type Places = Option<(Rc<Shape>, Vec<usize>)>;

struct State {
    info: Arc<Info>,
    questions: Vec<Pattern>,
    natives: Vec<&'static Builtin>,
    /// The constructors, by their numbers, and their numbers (when one is needed:
    /// they start the machine of `rythme`).
    ctors: OnceCell<(Vec<Rc<CtorInfo>>, SymMap<i64>)>,
    /// The fields of `Info::shapes`.
    shapes: Vec<Rc<Shape>>,
    /// For each of them, the last record that received these fields, which it
    /// had already: its own fields, and the places of these ones there.
    ways: Vec<RefCell<Places>>,
    /// The words after the name of the program on the command line.
    args: Vec<String>,
    /// Where each piece of code starts, from the lowest address, and its number.
    starts: Vec<(usize, usize)>,
}

thread_local! {
    static STATE: Cell<Option<&'static State>> = const { Cell::new(None) };
}

impl State {
    fn ctors(&self) -> &(Vec<Rc<CtorInfo>>, SymMap<i64>) {
        self.ctors.get_or_init(|| {
            let ctors: Vec<Rc<CtorInfo>> = self.info.ctors.iter().map(constructor).collect();
            let numbers = ctors.iter().map(|c| c.id).zip(0..).collect();
            (ctors, numbers)
        })
    }

    fn ctor(&self, number: i64) -> &Rc<CtorInfo> {
        &self.ctors().0[number as usize]
    }

    fn number(&self, ctor: Sym) -> i64 {
        *self.ctors().1.get(&ctor).expect("a constructor of the program or of the language")
    }
}

/// The fields of these records. (The same name is at the same address: enough
/// to compare them, most of the time.)
fn shapes(all: &[Vec<String>]) -> Vec<Rc<Shape>> {
    let mut known: HashMap<&str, Rc<str>> = HashMap::new();
    let mut out = Vec::new();
    for names in all {
        let names = names.iter().map(|n| known.entry(n).or_insert_with(|| n.as_str().into()).clone());
        out.push(Rc::new(Shape::new(names.collect())));
    }
    out
}

fn state() -> &'static State {
    STATE.get().expect("the program started")
}

// ----- the start ----------------------------------------------------------

fn main() {
    let read = load::load().and_then(|code| {
        let loaded = load::put(&code).map_err(|e| format!("no memory for the machine code of the program: {e}"))?;
        Ok((code, loaded))
    });
    let (code, loaded) = read.unwrap_or_else(|why| {
        eprintln!("{why}");
        std::process::exit(2)
    });
    let table = std::ptr::from_ref(image()) as usize;
    // SAFETY: `info` and `len` are those of the table in the program.
    let mut bytes = unsafe { std::slice::from_raw_parts(image().info, image().len) };
    let info = Info::take(&mut bytes);
    // (Until the end of the process.)
    std::mem::forget(loaded);
    let args: Vec<String> = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
    let (frame, once) = (info.frame as usize, info.once as usize + MARGIN);
    // (The functions that `rythme` calls also need its own calls on the stack.)
    let through = if info.callables.is_empty() { 0 } else { 2 << 30 };
    let code = Arc::new(std::sync::Mutex::new((!info.tasks.is_empty()).then_some(code)));
    let whole = (CALLS as usize * frame).max(through) + once;
    let thread = |stack: usize| std::thread::Builder::new().name("rythme".into()).stack_size(stack);
    // (Only what is used of this stack takes memory.)
    let (info, small) = (Arc::new(info), once + (1 << 30));
    let (first, same) = ((table, code.clone(), info.clone()), args.clone());
    let host = window::claim_main_thread();
    let ends = host.finished();
    let run = thread(whole).spawn(move || start(first, same, CALLS, whole, ends));
    // Less room than asked: fewer calls may nest, and E014 comes earlier.
    let run = run.or_else(|_| {
        let ends = host.finished();
        thread(small).spawn(move || start((table, code, info), args, CALLS.min(((small - once) / frame.max(1)) as i64), small, ends))
    });
    let code = match run {
        // (The windows of `play` and `app` are shown here.)
        Ok(run) => host.serve(run),
        Err(e) => {
            eprintln!("no memory for the stack of the program: {e}");
            1
        }
    };
    // (It also writes what is left of the output.)
    io::quit(code)
}

/// The address of the table of the program in memory, its code when it has
/// tasks, what the compiler says of it.
type Whole = (usize, Arc<std::sync::Mutex<Option<Assembled>>>, Arc<Info>);

fn start((table, code, info): Whole, args: Vec<String>, calls: i64, stack: usize, ends: window::host::Finished) -> i32 {
    let _ends = ends;
    lang::set(lang::detect());
    load::is_here(table);
    prepare(&info, args);
    let kept = info.once as usize + MARGIN;
    calls::limit(stack, kept);
    // (With half of what is kept for the runtime: a program without calls that
    // may nest has nothing else.)
    interp::set_stack_budget(stack - kept + MARGIN / 2);
    constants();
    tasks::never_stops();
    let code = code.lock().expect("one start").take();
    if let Some(code) = code {
        tasks::begin(code, &info);
    }
    (image().entry)(calls);
    if counts() {
        forget_all();
        show_count();
    }
    0
}

/// What the runtime knows of the program, for this thread: see [`close`].
fn prepare(info: &Arc<Info>, args: Vec<String>) -> *mut State {
    for (name, text) in &info.sources {
        source::add(name, text);
    }
    // SAFETY: as many addresses as `Info::codes`.
    let codes = unsafe { std::slice::from_raw_parts(image().codes, info.codes.len()) };
    let mut starts: Vec<(usize, usize)> = codes.iter().copied().zip(0..).collect();
    starts.sort_unstable();
    let state = State {
        questions: info.questions.iter().map(|q| Pattern::new(question(q, info), Span::default())).collect(),
        natives: info.natives.iter().map(|n| native(n)).collect(),
        ctors: OnceCell::new(),
        shapes: shapes(&info.shapes),
        ways: info.shapes.iter().map(|_| RefCell::new(None)).collect(),
        starts,
        args,
        info: info.clone(),
    };
    let state = Box::into_raw(Box::new(state));
    // SAFETY: it lives until `close`, after everything that uses it.
    STATE.set(Some(unsafe { &*state }));
    state
}

/// # Safety
/// `state` was given by `prepare` on this thread, where nothing of the program
/// runs any more.
unsafe fn close(state: *mut State) {
    STATE.set(None);
    drop(Box::from_raw(state));
}

/// Makes the values that are made once.
fn constants() {
    let info = &state().info;
    let constants = info.constants.iter().map(|c| match c {
        Constant::Text(s) => object(Value::text(s)),
        Constant::Symbol(s) => object(Value::Symbol(Sym::new(s))),
        Constant::Big(s) => object(Value::Big(Rc::new(BigInt::parse(s, 10).and_then(Result::ok).expect("a number")))),
        Constant::Variant(n) => list::variant((*n).into(), std::iter::empty()),
        Constant::Function(n) => list::function((*n).into(), std::iter::empty()),
        Constant::Native(name) => raw(Value::Builtin(builtins::lookup(name).expect("a function of the language"))),
        Constant::Ctor(n) => raw(Value::Ctor(self::state().ctor((*n).into()).clone())),
    });
    for (i, r) in constants.enumerate() {
        // SAFETY: the table has as many places as `Info::constants`, and
        // nothing else runs yet.
        unsafe { image().constants.add(i).write(r) };
    }
}

/// Forgets the values of the program, which is over on this thread.
fn forget_all() {
    tasks::forget();
    CHECKS.with(|c| c.take()).into_iter().for_each(list::forget);
    let info = &state().info;
    // SAFETY: the tables have these lengths, and nothing reads them any more.
    unsafe {
        (0..info.constants.len()).for_each(|i| list::forget(*image().constants.add(i)));
        (0..info.globals.len()).for_each(|i| list::forget(*image().globals.add(i)));
        for i in 0..info.cells as usize {
            let shape = *image().cells.add(i * abi::CELL / 8 + 2);
            if shape != 0 {
                drop(Rc::from_raw(shape as *const Shape));
            }
        }
    }
}

fn native(name: &str) -> &'static Builtin {
    // (No program can write this one.)
    let spawn = (name == rythme::tasks::SPAWN_NAME).then_some(&rythme::tasks::SPAWN);
    spawn.or_else(|| builtins::lookup(name)).expect("a function of the language")
}

thread_local! {
    /// The functions of the conditions, for `rythme`.
    static CHECKS: RefCell<Vec<Raw>> = const { RefCell::new(Vec::new()) };
}

/// Those of the language are the ones that its functions know.
fn constructor(c: &abi::Ctor) -> Rc<CtorInfo> {
    if abi::CTORS.contains(&c.stored.as_str()) {
        let known = with_interp(|it| it.globals.get(&Sym::new(&c.stored)).cloned());
        return match known {
            Some(Value::Ctor(c)) => c,
            Some(Value::Variant(v)) => v.ctor.clone(),
            _ => unreachable!("a constructor of the language"),
        };
    }
    Rc::new(CtorInfo {
        type_name: Sym::new(&c.type_name),
        name: Sym::new(&c.name),
        id: Sym::new(&c.stored),
        type_id: Sym::new(&c.type_stored),
        fields: c.fields.iter().map(|f| Sym::new(f)).collect(),
        quick: if c.check.is_some() { usize::MAX } else { c.fields.len() },
        rule: c.check.map(|n| {
            let f = list::function(n.into(), std::iter::empty());
            CHECKS.with(|c| c.borrow_mut().push(f));
            calls::rule(f, span(c.rule.expect("a condition")))
        }),
        index: c.index as usize,
        doc: None,
    })
}

// ----- what is counted ----------------------------------------------------

use live::count;

/// How many `OBJECT`s, rows, dicts and sets exist: the tests look at it.
mod live {
    use std::cell::Cell;
    use std::sync::atomic::{AtomicI64, Ordering::SeqCst};

    thread_local! {
        static LIVE: Cell<i64> = const { Cell::new(0) };
    }
    /// What tasks left on their threads.
    static OTHERS: AtomicI64 = AtomicI64::new(0);

    #[inline(always)]
    pub fn count(n: i64) {
        LIVE.set(LIVE.get() + n);
    }

    pub fn now() -> i64 {
        LIVE.get()
    }

    /// (For what the thread of a task keeps for the next ones.)
    pub fn set(n: i64) {
        LIVE.set(n);
    }

    /// After a task: its thread has nothing left.
    pub fn tell() {
        OTHERS.fetch_add(LIVE.take(), SeqCst);
    }

    pub fn all() -> i64 {
        LIVE.get() + OTHERS.load(SeqCst)
    }
}

/// Does a test ask how many are left at the end?
fn counts() -> bool {
    std::env::var_os("RYTHME_NATIVE_COUNT").is_some_and(|v| !v.is_empty())
}

fn show_count() {
    io::show_held();
    eprintln!("values left: {}", live::all());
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
            _ => unreachable!("a `Test::Ctor`, or a value that no pattern has"),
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
        // (A task or a channel: `rythme` alone looks inside.)
        v if rythme::tasks::is_hidden(&v) => object(v),
        Value::List(_) | Value::Record(_) | Value::Variant(_) | Value::Dict(_) | Value::Set(_) => Bridge::default().raw(v),
        Value::Func(_) | Value::Builtin(_) | Value::Ctor(_) => calls::raw(v),
        v => object(v),
    }
}

/// A value that `rythme` only looks at: made for it, or the one that the
/// machine code keeps.
enum Seen<'a> {
    Made(Value),
    Kept(&'a Value),
}

impl std::ops::Deref for Seen<'_> {
    type Target = Value;

    fn deref(&self) -> &Value {
        match self {
            Seen::Made(v) => v,
            Seen::Kept(v) => v,
        }
    }
}

fn seen<'a>(r: Raw) -> Seen<'a> {
    match r.kind {
        // SAFETY: an `OBJECT` is an address given by `object`, still counted
        // while the runtime looks at it.
        abi::OBJECT => Seen::Kept(unsafe { &*(r.bits as *const Value) }),
        _ => Seen::Made(value(r.kind, r.bits)),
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
        kind if list::is_made(Raw { kind, bits }) => Bridge::default().value(Raw { kind, bits }),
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
pub fn rythme_dup(kind: i64, bits: i64) {
    list::dup(Raw { kind, bits });
}

/// One owner less: freed after the last one.
pub fn rythme_drop(kind: i64, bits: i64) {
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

#[allow(clippy::too_many_arguments)]
pub fn rythme_binary(out: *mut Raw, op: i64, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) {
    let here = here(site, fp, kept);
    let (a, b) = (Raw { kind: ak, bits: ab }, Raw { kind: bk, bits: bb });
    let op = BINARY[op as usize];
    let bool = |b: bool| Raw { kind: abi::BOOL, bits: b.into() };
    // (The others are few instructions, or the business of `rythme`.)
    if list::is_made(a) || list::is_made(b) {
        match op {
            BinOp::Eq => return put(out, bool(order::same(&[a], &[b]))),
            BinOp::Ne => return put(out, bool(!order::same(&[a], &[b]))),
            BinOp::Add if list::is_list(a) && list::is_list(b) => {
                if list::len(a) + list::len(b) > MAX_LIST {
                    stop(interp::too_big(true, here.span()), here);
                }
                return put(out, list::concat(a, list::Tail::List(b)));
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if let Some(o) = order::compare(a, b) {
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
    }
    give(out, here.or_stop(binop(op, &seen(a), &seen(b), here.span())));
}

/// `-x` and `not x`.
pub fn rythme_unary(out: *mut Raw, not: i64, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    let op = if not != 0 { UnOp::Not } else { UnOp::Neg };
    let r = eval(&[value(kind, bits)], |v| Expr::new(ExprKind::Unary(op, Box::new(v(0, here.extra()))), here.span()));
    give(out, here.or_stop(r));
}

/// Does the value answer the question of a pattern?
pub fn rythme_matches(question: i64, kind: i64, bits: i64) -> i64 {
    // (No question here is about the values made of others.)
    if list::is_made(Raw { kind, bits }) {
        return 0;
    }
    match_pattern(&state().questions[question as usize], &value(kind, bits), &SymMap::default(), &mut Vec::new()).into()
}

/// `a..b`: gives how many numbers, and puts the first one in `out`.
#[allow(clippy::too_many_arguments)]
pub fn rythme_range(out: *mut Raw, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) -> i64 {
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
pub fn rythme_text(out: *mut Raw, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    thread_local! {
        /// Where a text is written before its size is known.
        static ROOM: Cell<String> = const { Cell::new(String::new()) };
    }
    let (mut long, mut rest) = (None, ROOM.take());
    for (i, part) in given(from, n).iter().enumerate() {
        if part.kind == abi::INT {
            rest.push_str(int_digits(part.bits, &mut [0; 20]));
            continue;
        }
        match text(*part) {
            // `"{long}..."` in a loop: the rest goes in the room after it.
            Some(t) if i == 0 && t.len() >= 32 => long = Some(value(part.kind, part.bits)),
            Some(t) => rest.push_str(t),
            None => seen(*part).write_display(&mut rest),
        }
    }
    let text = match long {
        Some(Value::Text(mut text)) => {
            text.push_str(&rest);
            text
        }
        _ => Text::from(rest.as_str()),
    };
    if rest.capacity() <= 4096 {
        rest.clear();
        ROOM.set(rest);
    }
    if text.len() > MAX_TEXT {
        let here = here(site, fp, kept);
        stop(interp::too_big(false, here.span()), here);
    }
    give(out, Value::Text(text));
}

/// A function of the language.
pub fn rythme_native(out: *mut Raw, native: i64, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    put(out, native_call(state().natives[native as usize], given(from, n), here(site, fp, kept)));
}

/// (Those of `quick::takes` take over their arguments.)
fn native_call(f: &'static Builtin, args: &[Raw], here: Here) -> Raw {
    if let Some(r) = simple_call(f, args, here) {
        return r;
    }
    if let Some(r) = quick::run(f.name, args).or_else(|| given::run(f, args, here)) {
        return r;
    }
    let mut lists = Bridge::now();
    let mut values: Vec<Value> = args.iter().map(|r| lists.value(*r)).collect();
    if f.name == "help" {
        values = values.into_iter().map(written::known).collect();
    }
    let goes_on = matches!(f.name, "check_all" | "serve" | "play" | "app");
    let run = || with_interp(|it| (f.func)(it, &values, here.span()));
    let (r, kept) = if goes_on { calls::during_all(here, &lists, run) } else { calls::during(here, &lists, run) };
    let r = match r {
        Ok(r) => lists.raw(r),
        Err(d) => {
            kept.into_iter().for_each(list::forget);
            if goes_on && !d.trace.is_empty() {
                // (The one of a function of the program: it has its calls.)
                failure::stop_with(d, here)
            }
            stop(d, here)
        }
    };
    kept.into_iter().for_each(list::forget);
    if let "send" | "receive" = f.name {
        alloc::sent();
    }
    if quick::takes(f.name) {
        args.iter().for_each(|a| list::forget(*a));
    }
    r
}

/// A function on texts and numbers, which calls nothing of the program.
fn simple_call(f: &'static Builtin, args: &[Raw], here: Here) -> Option<Raw> {
    let plain = |r: &Raw| match r.kind {
        abi::OBJECT => text(*r).is_some(),
        k => matches!(k, abi::INT | abi::FLOAT | abi::BOOL),
    };
    if !matches!(f.cat, Category::Text | Category::Numbers) || !args.iter().all(plain) {
        return None;
    }
    let v = |i: usize| value(args[i].kind, args[i].bits);
    let run = |args: &[Value]| with_interp(|it| (f.func)(it, args, here.span()));
    let r = match args.len() {
        1 => run(&[v(0)]),
        2 => run(&[v(0), v(1)]),
        3 => run(&[v(0), v(1), v(2)]),
        _ => return None,
    };
    Some(raw(here.or_stop(r)))
}

/// What `map`, `filter`..., whose loop is machine code, do without calling
/// their function, which takes from `min` to `max` arguments: an error, or the
/// result when they go through nothing. `what`: see `abi::ANSWER`.
#[allow(clippy::too_many_arguments)]
pub fn rythme_wrong(out: *mut Raw, native: i64, what: i64, min: i64, max: i64, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    if what == abi::KEY && map::is_key(given(from, n)[0]) {
        return;
    }
    let here = here(site, fp, kept);
    let f = state().natives[native as usize];
    let args = values(from, n).collect::<Vec<_>>();
    let r = if what == abi::VALUE {
        with_interp(|it| {
            let given = takes(it, min as usize, max as usize);
            (f.func)(it, &[args, vec![given]].concat(), here.span())
        })
    } else {
        // (A function that answers this.)
        let list = [Value::Unit];
        let through =
            if what == abi::KEY { Value::Set(Map::from_sorted(vec![(Value::Unit, Value::Unit)])) } else { Value::list(list.to_vec()) };
        let name = Sym::new("#answer");
        with_interp(|it| {
            it.globals.insert(name, args[0].clone());
            let given = function(None, 1, Expr::new(ExprKind::Var(name), Span::default()), Span::default());
            let given = it.eval_top(&given).expect("a function");
            (f.func)(it, &[through, given], here.span())
        })
    };
    give(out, here.or_stop(r));
}

/// A function that takes from `min` to `max` arguments, never called.
fn takes(it: &mut Interp, min: usize, max: usize) -> Value {
    // (The compiler counts in 32 bits: any number of arguments is the most.)
    if let Some(b) = builtins::BUILTINS.iter().find(|b| (b.min, b.max.min(u32::MAX as usize)) == (min, max)) {
        return Value::Builtin(b);
    }
    let nothing = || Expr::new(ExprKind::Unit, Span::default());
    let mut f = clause(max, nothing(), Span::default());
    f.defaults = (min..max).map(|_| nothing()).collect();
    it.eval_top(&lambda(None, vec![Rc::new(f)])).expect("a function")
}

/// `fn(_ _) = body`, whose definition is at this place.
fn function(name: Option<Sym>, params: usize, body: Expr, at: Span) -> Expr {
    lambda(name, vec![Rc::new(clause(params, body, at))])
}

fn clause(params: usize, body: Expr, at: Span) -> Clause {
    let params = (0..params).map(|_| Pattern::new(PatKind::Wildcard, at)).collect();
    Clause { params, defaults: Vec::new(), guard: None, body, span: at, ret: None }
}

fn lambda(name: Option<Sym>, clauses: Vec<Rc<Clause>>) -> Expr {
    let arity = clauses[0].params.len();
    let def = FnDef { name, clauses, arity, doc: None, span: Span::default(), is_async: false };
    Expr::new(ExprKind::Lambda(Rc::new(def)), Span::default())
}

// ----- lists --------------------------------------------------------------

/// `[a b c]`: takes over the values.
pub fn rythme_list(out: *mut Raw, from: *const Raw, n: i64) {
    put(out, list::make(given(from, n).iter().copied()));
}

/// `[..l x]`: takes over both.
pub fn rythme_append(out: *mut Raw, lk: i64, lb: i64, xk: i64, xb: i64) {
    put(out, list::append(Raw { kind: lk, bits: lb }, Raw { kind: xk, bits: xb }));
}

/// `a + [x y]`: takes over the values of the second list, and `a` with `last`.
#[allow(clippy::too_many_arguments)]
pub fn rythme_extend(out: *mut Raw, last: i64, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, from: *const Raw, n: i64) {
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
    let new = list::concat(a, list::Tail::These(items));
    items.iter().for_each(|x| list::forget(*x));
    put(out, new);
}

/// `[..l ..x]`: takes over the first one.
#[allow(clippy::too_many_arguments)]
pub fn rythme_spread(out: *mut Raw, site: i64, fp: usize, kept: i64, lk: i64, lb: i64, xk: i64, xb: i64) {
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
    let new = if list::len(l) == 0 { list::dup(x) } else { list::concat(l, list::Tail::List(x)) };
    list::forget(l);
    put(out, new);
}

/// This list is too long.
pub fn rythme_sized(site: i64, fp: usize, kept: i64, _: i64) {
    let here = here(site, fp, kept);
    stop(interp::too_big(true, here.span()), here);
}

/// What a list has at this position, a record in this field, a dict for this key.
fn part(x: Raw, i: Raw) -> Option<Raw> {
    match x.kind & 0xFF {
        abi::LIST => list::position(x, i).map(|at| list::at(x, at)),
        abi::RECORD => list::shape(x).position(text(i)?).map(|at| list::elements(x)[at]),
        abi::DICT if map::is_key(i) => map::get(x, i),
        _ => None,
    }
}

/// The text of a value that is one.
fn text<'a>(r: Raw) -> Option<&'a str> {
    if r.kind != abi::OBJECT {
        return None;
    }
    // SAFETY: an `OBJECT` is an address given by `object`, still counted.
    match unsafe { &*(r.bits as *const Value) } {
        Value::Text(t) => Some(t),
        _ => None,
    }
}

/// `x[i]`, when it is not an element of a list: the value of a key, a
/// character, or an error.
#[allow(clippy::too_many_arguments)]
pub fn rythme_index(out: *mut Raw, site: i64, fp: usize, kept: i64, kind: i64, bits: i64, ik: i64, ib: i64) {
    let (x, i) = (Raw { kind, bits }, Raw { kind: ik, bits: ib });
    if let Some(part) = part(x, i) {
        return put(out, list::dup(part));
    }
    let here = here(site, fp, kept);
    let r = eval(&[value(kind, bits), value(ik, ib)], |v| {
        Expr::new(ExprKind::Index(Box::new(v(0, here.span())), Box::new(v(1, here.extra()))), here.span())
    });
    give(out, here.or_stop(r));
}

/// What a `for` with `names` names goes through, when it is not a list: the
/// elements of a set, the pairs of a dict; or an error. Takes over the value.
pub fn rythme_items(out: *mut Raw, names: i64, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let x = Raw { kind, bits };
    let items = match (kind, names) {
        (abi::SET, 1) => list::make_of(map::tree(x).len(), map::tree(x).keys().map(|k| list::dup(k.raw()))),
        (abi::DICT, 2) => list::make(map::tree(x).iter().map(|(k, v)| made(2, [k.raw(), v.raw()].into_iter()))),
        (abi::OBJECT, 1) if rythme::tasks::is_channel(&seen(x)) => return put(out, x),
        _ => {
            let here = here(site, fp, kept);
            let r = eval(&[value(kind, bits)], |v| {
                let body = function(None, names as usize, Expr::new(ExprKind::Unit, here.extra()), here.extra());
                Expr::new(ExprKind::For(Box::new(v(0, here.span())), Box::new(body)), here.span())
            });
            stop(r.err().expect("an error"), here);
        }
    };
    list::forget(x);
    put(out, items);
}

/// The next turn of a `for` through a channel, which waits for a value: is
/// there one?
pub fn rythme_next(out: *mut Raw, site: i64, fp: usize, kept: i64, kind: i64, bits: i64) -> i64 {
    let here = here(site, fp, kept);
    let r = with_interp(|it| rythme::tasks::next_turn(it, &seen(Raw { kind, bits }), here.span()));
    alloc::sent();
    let Some(x) = here.or_stop(r) else { return 0 };
    give(out, x);
    1
}

/// A new list with these values, which others hold too.
fn made(n: usize, values: impl Iterator<Item = Raw>) -> Raw {
    list::make_of(n, values.map(list::dup))
}

// ----- records, types ----------------------------------------------------

/// `{x: 1 y: 2}`: takes over the values.
pub fn rythme_record(out: *mut Raw, shape: i64, from: *const Raw) {
    let shape = &state().shapes[shape as usize];
    put(out, list::record(shape.clone(), given(from, shape.len() as i64).iter().copied()));
}

/// `{..r x: 1}`: takes over the record and the values.
pub fn rythme_with(out: *mut Raw, shape: i64, kind: i64, bits: i64, from: *const Raw) {
    let r = Raw { kind, bits };
    let names = state().shapes[shape as usize].names();
    let values = given(from, names.len() as i64);
    // The same line often changes records with the same fields.
    let mut ways = state().ways[shape as usize].borrow_mut();
    if !ways.as_ref().is_some_and(|w| std::ptr::eq(&*w.0, list::shape(r))) {
        let shape = list::shape_too(r);
        let places: Option<Vec<usize>> = names.iter().map(|name| shape.position(name)).collect();
        *ways = places.map(|places| (shape, places));
    }
    if let Some((_, places)) = &*ways {
        return put(out, list::with_at(r, places, values));
    }
    drop(ways);
    put(out, names.iter().zip(values).fold(r, |r, (name, x)| list::with(r, name, *x)));
}

/// `{..r ..x}`: takes over the first one.
#[allow(clippy::too_many_arguments)]
pub fn rythme_merge(out: *mut Raw, site: i64, fp: usize, kept: i64, rk: i64, rb: i64, xk: i64, xb: i64) {
    let (r, x) = (Raw { kind: rk, bits: rb }, Raw { kind: xk, bits: xb });
    if xk & 0xFF != abi::RECORD {
        let here = here(site, fp, kept);
        let e = eval(&[value(xk, xb)], |v| Expr::new(ExprKind::Record(vec![RecordItem::Spread(v(0, here.span()))]), here.span()));
        stop(e.err().expect("not a record"), here);
    }
    if list::len(r) == 0 {
        list::forget(r);
        return put(out, list::dup(x));
    }
    let fields = list::shape(x).names().iter().zip(list::elements(x));
    put(out, fields.fold(r, |r, (name, v)| list::with(r, name, list::dup(*v))));
}

/// `Circle(2)`: takes over the values.
pub fn rythme_variant(out: *mut Raw, ctor: i64, from: *const Raw, n: i64) {
    put(out, list::variant(ctor, given(from, n).iter().copied()));
}

/// Where the field of this name is in a record or a value of a `type`, or -1;
/// the machine code finds it in `cell` the next times (see `abi::CELL`).
pub fn rythme_find(cell: usize, name: i64, kind: i64, bits: i64) -> i64 {
    let x = Raw { kind, bits };
    let name = &state().info.names[name as usize];
    let record = kind & 0xFF == abi::RECORD;
    let at = match record {
        true => list::shape(x).position(name),
        false => state().info.ctors[list::of(x) as usize].fields.iter().position(|f| f == name),
    };
    let at = at.map_or(-1, |i| i as i64);
    // SAFETY: the address of three words that the program keeps for this, and
    // that only this function writes. The third one: the `Shape` that the cell
    // owns, so that no other one is ever at its address.
    unsafe {
        let cell = cell as *mut i64;
        let old = cell.add(2).read();
        cell.write(list::of(x));
        cell.add(1).write(at);
        cell.add(2).write(if record { Rc::into_raw(list::shape_too(x)) as i64 } else { 0 });
        if old != 0 {
            drop(Rc::from_raw(old as *const Shape));
        }
    }
    at
}

/// A function of the program with what it takes from around it: takes over
/// the values.
pub fn rythme_function(out: *mut Raw, number: i64, from: *const Raw, n: i64) {
    put(out, list::function(number, given(from, n).iter().copied()));
}

/// `f(a b)` where `f` is a value, but not a function of the program that takes
/// this many arguments: one of the language, a constructor, or an error.
/// Takes over `f` and the arguments.
#[allow(clippy::too_many_arguments)]
pub fn rythme_call(out: *mut Raw, site: i64, fp: usize, kept: i64, kind: i64, bits: i64, from: *const Raw, n: i64) {
    let here = here(site, fp, kept);
    let (f, args) = (Raw { kind, bits }, given(from, n));
    let (r, held) = match value(kind, bits) {
        Value::Builtin(b) if (b.min..=b.max).contains(&args.len()) => (native_call(b, args, here), !quick::takes(b.name)),
        Value::Ctor(c) if c.fields.len() == args.len() && c.rule.is_none() => {
            (list::variant(state().number(c.id), args.iter().copied()), false)
        }
        Value::Ctor(c) if c.fields.len() == args.len() => {
            let mut bridge = Bridge::now();
            let args: Vec<Value> = args.iter().map(|r| bridge.value(*r)).collect();
            let (r, kept) = calls::during(here, &bridge, || with_interp(|it| it.call(Value::Ctor(c), args, here.span())));
            let r = r.map(|v| bridge.raw(v));
            kept.into_iter().for_each(list::forget);
            (here.or_stop(r), true)
        }
        f => {
            // (Before: making functions needs the machine of `rythme` too.)
            let args = values(from, n).collect();
            let r = with_interp(|it| it.call(f, args, here.span()));
            stop(r.err().expect("not a function that takes these arguments"), here)
        }
    };
    if held {
        args.iter().for_each(|a| list::forget(*a));
    }
    list::forget(f);
    put(out, r);
}

// ----- the parts of values ------------------------------------------------

/// What is left of a list after `n` elements, of a text after `n` bytes; a
/// question said that they exist.
pub fn rythme_rest(out: *mut Raw, kind: i64, bits: i64, n: i64) {
    let x = Raw { kind, bits };
    if list::is_list(x) {
        return put(out, list::slice(x, n as usize, list::len(x)));
    }
    let Value::Text(t) = value(kind, bits) else { unreachable!("a list or a text") };
    give(out, Value::Text(Text::from(&t[n as usize..])));
}

/// `a..b` as a list.
#[allow(clippy::too_many_arguments)]
pub fn rythme_numbers(out: *mut Raw, site: i64, fp: usize, kept: i64, ak: i64, ab: i64, bk: i64, bb: i64) {
    let many = bb.saturating_sub(ab).saturating_add(1).max(0) as usize;
    if ak == abi::INT && bk == abi::INT && many <= MAX_LIST {
        return put(out, list::make((0..many).map(|i| Raw { kind: abi::INT, bits: ab + i as i64 })));
    }
    let here = here(site, fp, kept);
    let s = here.span();
    let r = eval(&[value(ak, ab), value(bk, bb)], |v| Expr::new(ExprKind::Range(Box::new(v(0, s)), Box::new(v(1, s))), s));
    give(out, here.or_stop(r));
}

/// `x[i] = v`, `x.a[j] += v`: takes over `x` and `v`. Everything is checked
/// before anything changes.
#[allow(clippy::too_many_arguments)]
pub fn rythme_change(out: *mut Raw, change: i64, site: i64, fp: usize, kept: i64, fk: i64, fb: i64, vk: i64, vb: i64, indices: *const Raw) {
    let here = here(site, fp, kept);
    let change = &state().info.changes[change as usize];
    let (whole, new) = (Raw { kind: fk, bits: fb }, Raw { kind: vk, bits: vb });
    let mut indices = given(indices, change.steps.iter().filter(|s| matches!(s, abi::Step::Index(..))).count() as i64).iter();
    let steps = change.steps.iter().map(|s| match s {
        abi::Step::Index(..) => Way::Index(*indices.next().expect("an index")),
        abi::Step::Field(name, _) => Way::Field(&state().info.names[*name as usize]),
    });
    let steps: Vec<Way> = steps.collect();
    let mut old = Some(whole);
    for (n, way) in steps.iter().enumerate() {
        let x = old.expect("a part");
        old = way.part(x);
        // `d[k] = v` and `r.x = v` may add this last part.
        let added = n + 1 == steps.len() && change.op == NONE && way.may_add(x);
        if old.is_none() && !added {
            wrong_change(here, change, whole, &steps, new);
        }
    }
    let new = match (change.op, old) {
        (op, Some(old)) if op != NONE => {
            let add = BINARY[op as usize] == BinOp::Add && list::is_list(old) && list::is_list(new);
            if add && list::len(old) + list::len(new) > MAX_LIST {
                stop(interp::too_big(true, span(change.at)), here);
            }
            let other = || binop(BINARY[op as usize], &value(old.kind, old.bits), &value(vk, vb), span(change.at));
            let r = added(op, old, new).or_else(|| other().ok().map(raw));
            let Some(r) = r else { wrong_change(here, change, whole, &steps, new) };
            list::forget(new);
            if change.small && r.kind != abi::INT {
                stop(too_far(span(change.at)), here);
            }
            r
        }
        _ => new,
    };
    put(out, changed(whole, &steps, new));
}

/// A step of a change: the part of a value that changes.
enum Way<'a> {
    Index(Raw),
    Field(&'a str),
}

impl Way<'_> {
    fn part(&self, x: Raw) -> Option<Raw> {
        match self {
            Way::Index(i) => part(x, *i),
            Way::Field(name) if x.kind & 0xFF == abi::RECORD => list::shape(x).position(name).map(|at| list::elements(x)[at]),
            Way::Field(_) => None,
        }
    }

    /// Can a part that is not there yet be added?
    fn may_add(&self, x: Raw) -> bool {
        match (self, x.kind & 0xFF) {
            (Way::Index(k), abi::DICT) => map::is_key(*k),
            (Way::Index(k), abi::RECORD) => text(*k).is_some(),
            (Way::Field(_), abi::RECORD) => true,
            _ => false,
        }
    }
}

/// `whole` with `new` at the end of the way: takes over both. (Each value of
/// the way leaves its place while it changes, so that nothing else holds it.)
fn changed(whole: Raw, steps: &[Way], new: Raw) -> Raw {
    let leave = Raw { kind: abi::UNIT, bits: 0 };
    // The values of the way, without the part that changes, the outer one first.
    let mut way = Vec::with_capacity(steps.len());
    let mut x = whole;
    for (n, step) in steps.iter().enumerate() {
        let at = match (step, x.kind & 0xFF) {
            (Way::Index(i), abi::LIST) => list::position(x, *i),
            (Way::Index(i), abi::RECORD) => list::shape(x).position(text(*i).expect("a name")),
            (Way::Field(name), abi::RECORD) => list::shape(x).position(name),
            _ => None,
        };
        let last = n + 1 == steps.len();
        let next = match at {
            Some(at) => list::leave(&mut x, at),
            None if last => leave,
            None => {
                let Way::Index(key) = step else { unreachable!("a part checked before") };
                // SAFETY: the place is used at once.
                unsafe { map::only(&mut x, *key).expect("a key of the dict").replace(leave) }
            }
        };
        way.push((x, at));
        x = next;
    }
    // (The last part is the one that `new` replaces.)
    list::forget(x);
    let mut new = new;
    for ((mut x, at), step) in way.into_iter().zip(steps).rev() {
        new = match (at, step) {
            (Some(at), _) => {
                // (What was there left it, or is not counted.)
                list::replace(&mut x, at, new);
                x
            }
            (None, Way::Index(key)) if x.kind == abi::DICT => map::set(x, list::dup(*key), new),
            (None, Way::Index(key)) => list::with(x, text(*key).expect("a name"), new),
            (None, Way::Field(name)) => list::with(x, name, new),
        };
    }
    new
}

/// `a op b` when both are small whole numbers, Floats or, for `+`, lists that
/// are not too long together.
fn added(op: u32, a: Raw, b: Raw) -> Option<Raw> {
    let op = BINARY[op as usize];
    if list::is_list(a) && list::is_list(b) && op == BinOp::Add {
        return Some(list::concat(a, list::Tail::List(b)));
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
fn wrong_change(here: Here, change: &abi::Change, whole: Raw, steps: &[Way], new: Raw) -> ! {
    let mut there = Bridge::default();
    let indices = steps.iter().filter_map(|s| if let Way::Index(i) = s { Some(*i) } else { None });
    let all: Vec<Value> = [whole, new].into_iter().chain(indices).map(|r| there.value(r)).collect();
    let r = eval_known(&all, |v| {
        let mut n = 1;
        let steps = change.steps.iter().map(|s| match s {
            abi::Step::Index(at, whole) => {
                n += 1;
                Step::Index(v(n, span(*at)), span(*whole))
            }
            abi::Step::Field(name, at) => Step::Field(state().info.names[*name as usize].as_str().into(), span(*at)),
        });
        let op = (change.op != NONE).then(|| (BINARY[change.op as usize], span(change.at)));
        let change = Change { from: v(0, here.extra()), path: steps.collect(), op, value: v(1, here.span()) };
        Expr::new(ExprKind::Change(Box::new(change)), here.span())
    });
    stop(r.err().expect("an error"), here)
}

/// `if x`: when `x` is not a Bool.
pub fn rythme_condition(site: i64, fp: usize, kept: i64, kind: i64, bits: i64) {
    let here = here(site, fp, kept);
    here.or_stop(truth(&value(kind, bits), here.span()));
}

/// One nested call too many.
pub fn rythme_too_deep(site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    let trace = trace(here);
    // (`nested`: a tail call replaced one of the calls in progress.)
    failure::stop(interp::too_deep(trace.nested, here.span()), here, || trace)
}

/// The task is asked to stop.
pub fn rythme_stopped(site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    stop(rythme::tasks::stopped_here(here.span()), here)
}

/// A whole number grew by small steps until it needs more than 64 bits, which
/// takes months: the machine code keeps no room for more (`kinds::Bounds`).
pub fn rythme_too_far(site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    stop(too_far(here.span()), here)
}

fn too_far(span: Span) -> Box<Diagnostic> {
    let msg = t!("a whole number counted too far for the machine code", "un nombre entier a compté trop loin pour le code machine");
    let help = t!(
        "run this program with `rythme run`: its numbers have no limit",
        "lancez ce programme avec `rythme run` : ses nombres n'ont pas de limite"
    );
    Diagnostic::error("E023", msg).at(span).help(help).boxed()
}

/// A name of the program without a value yet.
pub fn rythme_unknown(global: i64, site: i64, fp: usize, kept: i64) {
    let here = here(site, fp, kept);
    let trace = trace(here);
    let info = &state().info;
    let mut it = Interp::new();
    names(&mut it);
    // The names that the file which runs gives later.
    let given = info.given[trace.file as usize].iter().map(|(name, at)| {
        let unit = Expr::new(ExprKind::Unit, Span::default());
        Item::Stmt(Stmt::Let(Pattern::new(PatKind::Bind(Sym::new(name)), span(*at)), unit))
    });
    it.define_items(&given.collect::<Vec<_>>());
    let d = it.unknown_name(Sym::new(&info.globals[global as usize]), &Default::default(), here.span());
    failure::stop(d, here, || trace)
}

/// Gives the names of the program to `it`, which looks for one like them.
fn names(it: &mut Interp) {
    let info = &state().info;
    for (i, name) in info.globals.iter().enumerate() {
        // SAFETY: the table has as many values as `Info::globals`.
        let r = unsafe { *image().globals.add(i) };
        if r.kind != abi::NOTHING {
            it.globals.insert(Sym::new(name), value(r.kind, r.bits));
        }
    }
    // (Something that can be called, and not by the language.)
    let called = it.globals.get(&Sym::new("Some")).cloned().expect("a constructor");
    for name in info.known.iter().chain(info.ctors.iter().map(|c| &c.stored)) {
        let name = Sym::new(name);
        if it.globals.get(&name).is_none() {
            it.globals.insert(name, called.clone());
        }
    }
}

/// `eval` for an error about a name.
fn eval_known(values: &[Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Fallible<Value> {
    let mut it = Interp::new();
    names(&mut it);
    eval_in(&mut it, values, build)
}

/// Nothing matches (`abi::NO_CASE`...) these values, or they have no such field.
pub fn rythme_fail(why: i64, name: i64, site: i64, fp: usize, kept: i64, from: *const Raw, n: i64) {
    let here = here(site, fp, kept);
    let at = here.span();
    let args: Vec<Value> = values(from, n).collect();
    let r = match why {
        abi::NO_CASE => eval(&args, |v| Expr::new(ExprKind::Match(Box::new(v(0, at)), Vec::new()), at)),
        abi::NO_MATCH => Interp::new().bind_global(&Pattern::new(PatKind::Or(Vec::new()), at), args[0].clone()).map(|()| Value::Unit),
        abi::NO_CLAUSE => return no_clause(here, args),
        abi::REQUIRES => return broken(PromiseKind::Requires, here, &args[0]),
        abi::ENSURES => return broken(PromiseKind::Ensures, here, &args[0]),
        abi::INVARIANT => return broken(PromiseKind::Invariant, here, &args[0]),
        abi::RULE => {
            let ctor = state().ctor(name);
            let rule = state().info.ctors[name as usize].rule.expect("a condition");
            let names = ctor.fields.iter().zip(&args).map(|(f, v)| (*f, v.repr()));
            Err(interp::broken_rule(ctor.name, span(rule), names.collect(), at))
        }
        abi::NOT_WRAPPED => Err(interp::try_error(&args[0], at)),
        abi::OUTSIDE => Err(interp::question_outside(at)),
        why => {
            let name = &state().info.names[name as usize];
            eval_known(&args, |v| {
                let x = Box::new(v(0, at));
                match why {
                    abi::NO_FIELD => Expr::new(ExprKind::Field(x, name.as_str().into(), at), at),
                    _ => Expr::new(ExprKind::Method(x, Sym::new(name), Vec::new(), at), at),
                }
            })
        }
    };
    here.or_stop(r);
}

/// A promise is not kept; `names`: those it reads, with their values.
fn broken(kind: PromiseKind, here: Here, names: &Value) {
    let info = &state().info;
    let at = here.span();
    let trace = trace(here);
    let name = info.functions.get(info.sites[here.site as usize].function as usize).map(|f| &f.name);
    let name = name.filter(|n| !n.is_empty()).map(|n| Sym::new(n));
    let list = |v: &Value| if let Value::List(l) = v { l.as_slice().to_vec() } else { unreachable!("a list") };
    let pair = |p: &Value| match &list(p)[..] {
        [Value::Text(name), v] => (Sym::new(name.as_str()), v.repr()),
        _ => unreachable!("a name and its value"),
    };
    let names = list(names).iter().map(pair).collect();
    let called = trace.called;
    // (Only the name of the function is read.)
    let f = name.map(|n| function(Some(n), 0, Expr::new(ExprKind::Unit, at), at));
    let def = f.as_ref().and_then(|f| if let ExprKind::Lambda(def) = &f.kind { Some(&**def) } else { None });
    failure::stop(interp::broken_promise(kind, at, def, names, called), here, || trace)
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
    let d = it.call(f, args, called).err().expect("no definition");
    failure::stop(d, here, || trace)
}

/// Runs a small expression on these values in the machine of `rythme`:
/// `build` gives it from the names of the values and their places.
fn eval(values: &[Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Fallible<Value> {
    with_interp(|it| eval_in(it, values, build))
}

fn eval_in(it: &mut Interp, values: &[Value], build: impl FnOnce(&dyn Fn(usize, Span) -> Expr) -> Expr) -> Fallible<Value> {
    let name = |i: usize| Sym::new(&format!("#v{i}"));
    for (i, v) in values.iter().enumerate() {
        it.globals.insert(name(i), v.clone());
    }
    it.eval_top(&build(&|i, at| Expr::new(ExprKind::Var(name(i)), at)))
}

fn with_interp<T>(f: impl FnOnce(&mut Interp) -> T) -> T {
    fn new() -> Interp {
        let mut it = Interp::new();
        it.script_args = state().args.clone();
        it.stack_base = calls::highest();
        it
    }
    thread_local! {
        static INTERP: std::cell::RefCell<Interp> = std::cell::RefCell::new(new());
    }
    // (Under a function that `rythme` calls, this machine is the one that calls it.)
    calls::with_machine(|now| match now {
        Some(it) => f(it),
        None => INTERP.with(|it| f(&mut it.borrow_mut())),
    })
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
    let (mut above, mut task) = (calls::places().into_iter(), false);
    loop {
        let s = &info.sites[site as usize];
        if !task {
            t.file = s.file;
        }
        if s.function == NONE {
            return t;
        }
        // SAFETY: `fp` is the frame pointer of a function of the program,
        // which another one called: its frame starts with these two words.
        let (up, address) = unsafe { (*(fp as *const usize), *(fp as *const usize).add(1)) };
        let Some((code, from)) = caller(state, address) else {
            // `rythme` called it, for the machine code that called `rythme`.
            let Some(under) = above.next() else { return t };
            // (The condition of a type is called where it is written.)
            let own = info.functions[s.function as usize].clauses.first();
            let condition = info.ctors.iter().find_map(|c| c.rule.filter(|r| Some(r) == own));
            let called = under.map_or_else(|span| span, |under| condition.map_or_else(|| at(under.site), span));
            if t.nested == 0 {
                t.called = called;
            }
            t.nested += 1;
            if !s.hidden && !task {
                t.calls.push((info.functions[s.function as usize].name.clone(), if kept == NONE { called } else { at(kept) }));
            }
            // Of a task, only its own calls are shown; those that led to it count.
            task |= under.is_err();
            let Some(Here { site: s, fp: f, kept: k }) = under.ok().or_else(|| above.find_map(Result::ok)) else { return t };
            (site, fp, kept) = (s, f, k);
            continue;
        };
        let called = at(if kept == NONE { from } else { kept });
        if t.nested == 0 {
            t.called = called;
        }
        t.nested += 1;
        if !s.hidden && !task {
            t.calls.push((info.functions[s.function as usize].name.clone(), called));
        }
        (site, fp) = (from, up);
        // SAFETY: the compiler says that this function keeps a site there.
        kept = info.codes[code].kept.map_or(NONE, |under| unsafe { *((fp - under as usize) as *const u32) });
    }
}

/// Stops the task, or shows the error and stops the program.
fn stop(d: Box<Diagnostic>, here: Here) -> ! {
    failure::stop(d, here, || trace(here))
}
