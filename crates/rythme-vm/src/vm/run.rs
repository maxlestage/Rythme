//! Runs the instructions of the virtual machine (see the module `vm`).
//!
//! `exec` runs the instructions of a function, and of those it calls: the
//! function that waits for a result is noted in `Interp::waiting` (`enter!`),
//! and goes on when the one it called ends (`Return`). A call in tail
//! position runs in the frame of the function that makes it (`tail!`), which
//! does not wait: a function that calls itself (or another one) last loops
//! without growing anything.
//!
//! The function that `exec` was entered for (`Interp::call_member`, a call
//! made by the interpreter or by a built-in function) is the floor: its
//! result, its call in tail position or its error leaves `exec`, for
//! `call_loop`, which runs the function called last in the same frame.
//!
//! The frame of a running function, on the value stack (`Interp::stack`),
//! holds its arguments, its local names and its temporary values: its
//! registers. The arguments of a call are the last registers of the caller,
//! which become the first ones of the callee. A call that ends frees the
//! values its registers hold; what is left there is never read: every
//! register is written before it is read.
//!
//! The hooks of the debugger and the limit of calls (`call_hook`,
//! `return_hook`, `error_hook`, `steps_left`) are met at the same moments as
//! in the tree-walking interpreter of Rythme 1.0, whose structure `call_member` and
//! `call_loop` keep: the same calls are seen, counted and traced.
//!
//! # The unsafe code
//!
//! `exec` reads and writes the registers of its frame through a pointer,
//! without checking bounds nor going through the stack each time, which
//! makes the interpreter much faster:
//!
//! - the registers of a frame are `self.stack[base..base + chunk.regs]`: the
//!   stack is made that long before the frame runs (`call_loop`, `run_top`),
//!   and it only gets shorter above the frames that run;
//! - the pointer is taken again from the stack (`refresh!`) after anything
//!   that may move the stack: a call, a hook, anything that runs code (each
//!   instruction checks it in a debug build);
//! - `Interp::waiting` holds the code of the functions that wait as pointers;
//!   the closure each one runs is kept alive by a count of its own
//!   (`Running`), given back when the function ends;
//! - `Chunk::check` ensures, when a chunk is made, that every register an
//!   instruction names is a register of its frame.
//!
//! `cargo +nightly miri test -p rythme-vm --lib vm` runs programs through it under Miri.

use std::rc::Rc;

use super::{Callee, Chunk, Op, Reg};
use crate::ast::{BinOp, FnDef, PromiseKind, UnOp};
use crate::compile::{FnCode, Shown};
use crate::diagnostic::{Diagnostic, Fallible};
use crate::interp::*;
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::*;

/// What runs in `exec`.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// The body of a function called.
    Call,
    /// The same, called with fewer arguments: it starts at this instruction,
    /// which gives the others their default value (`FnCode::entries`).
    Entry(super::Pc),
    /// A top-level expression: a `?` that returns from it is an error.
    Top,
    /// The body of a test: a `?` gives the value.
    Test,
}

/// How `exec` stops.
enum Exec {
    /// The value it gives; its registers are freed.
    Return(Value),
    /// A call in tail position: the function (and the function of its group
    /// it calls), where its arguments are, how many, where it is written,
    /// and whether its result must be true or false (`a and f(x)`).
    Tail(Value, Option<u32>, usize, usize, Span, bool),
    /// An error; when the body of the definition had started, the place of
    /// the call, for the trace of calls (an error while the function chooses
    /// its definition does not show it, see `Chunk::choosing`). After the
    /// function called itself last, the place of that call. Then the
    /// function of the group that was running (see `Op::TailCallSibling`).
    Error(Box<Diagnostic>, Option<Span>, Option<u32>),
}

/// What a call in tail position gives, made by a function entered in `exec`
/// (`tail_here`).
enum Tail {
    /// This function runs in the same frame, from this instruction.
    Runs(Rc<Closure>, super::Pc),
    Value(Value),
    Error(Box<Diagnostic>),
}

/// The closure of the running function (none at the top level). A pointer,
/// not a reference: the function that runs in `exec` changes with each call.
///
/// What it points to is alive as long as it is the running one: the caller of
/// `exec` holds the function it runs first, and each function entered in
/// `exec` (`enter`) owns one count of its closure, given back when it ends.
#[derive(Clone, Copy)]
struct Running(*const Closure);

impl Running {
    fn of(clo: Option<&Rc<Closure>>) -> Running {
        Running(clo.map_or(std::ptr::null(), Rc::as_ptr))
    }

    #[inline(always)]
    fn get<'a>(self) -> Option<&'a Closure> {
        // SAFETY: null, or the closure of the running function, alive (see `Running`).
        unsafe { self.0.as_ref() }
    }

    /// The closure, counted once more.
    #[inline(always)]
    fn counted(self) -> Rc<Closure> {
        self.count();
        // SAFETY: the count just added.
        unsafe { Rc::from_raw(self.0) }
    }

    /// Counts it once more, for the function entered.
    #[inline(always)]
    fn count(self) {
        debug_assert!(!self.0.is_null(), "a closure");
        // SAFETY: from `Rc::as_ptr` or `Rc::into_raw`, and alive (see `Running`).
        unsafe { Rc::increment_strong_count(self.0) };
    }

    /// The count that a function entered in `exec` owns, given back.
    ///
    /// # Safety
    /// `enter` made it, and it is no longer the running one.
    #[inline(always)]
    unsafe fn over(self) {
        drop(unsafe { Rc::from_raw(self.0) });
    }
}

/// A function that waits, in `exec`, for the result of a call it made: what
/// `exec` knows of it, and what the call needs when it ends. (As large as
/// what the machine reads at once.)
#[repr(align(64))]
pub struct Waiting {
    /// The instruction after the call.
    ip: *const Op,
    code: *const FnCode,
    clo: Running,
    /// Where the function it waits for was called: null for the call itself,
    /// `LAST` for `last`, else a place kept with the code that runs.
    called: *const Span,
    /// The register that takes the result.
    dst: Reg,
    /// The register of the first argument, where the frame of the function
    /// called starts.
    args: Reg,
    /// The function called ended with a call of another function, which runs
    /// in its frame: the place of that call (written with `LAST`).
    last: std::mem::MaybeUninit<Span>,
}

/// See `Waiting::called`.
const LAST: *const Span = std::ptr::dangling();

impl Waiting {
    /// Its code, and the position of the call.
    fn at(&self) -> (&FnCode, usize) {
        // SAFETY: its closure is alive, and holds its code (see `Running`);
        // both pointers are into the instructions of the chunk.
        unsafe {
            let code = &*self.code;
            (code, self.ip.offset_from(code.chunk.ops.as_ptr()) as usize - 1)
        }
    }

    /// Where the function it waits for was called.
    fn place(&self) -> Span {
        if self.called.is_null() {
            let (code, pc) = self.at();
            code.chunk.spans[pc].0
        } else if self.called == LAST {
            // SAFETY: written with `LAST`.
            unsafe { self.last.assume_init() }
        } else {
            // SAFETY: a place kept with the code that runs.
            unsafe { *self.called }
        }
    }
}

/// Which function of the group of `clo` has the code `code` (`None`: `clo` itself).
#[cold]
fn member_of(clo: Running, code: &FnCode) -> Option<u32> {
    let clo = clo.get()?;
    if std::ptr::eq(Rc::as_ptr(&clo.code), code) {
        return None;
    }
    let group = clo.siblings.as_ref()?;
    group.iter().position(|s| std::ptr::eq(Rc::as_ptr(&s.code), code)).map(|i| i as u32)
}

/// The nominal stack a nested call used in the tree-walking interpreter: the
/// budget of stack (`interp::set_stack_budget`) allows that many nested
/// calls, with their registers.
const CALL_COST: usize = 1024;

/// The definition and the code of the function `member` of the group of
/// `clo`, or of `clo` itself.
#[inline(always)]
fn member_code(clo: &Closure, member: Option<u32>) -> (&Rc<FnDef>, &Rc<FnCode>) {
    match member {
        None => (&clo.def, &clo.code),
        Some(i) => {
            let s = &clo.siblings.as_ref().expect("a function of a group")[i as usize];
            (&s.def, &s.code)
        }
    }
}

/// Takes the value out of a register, leaving `()`.
#[inline(always)]
fn take(slot: &mut Value) -> Value {
    std::mem::replace(slot, Value::Unit)
}

/// A copy of a value: the common small ones without a call.
#[inline(always)]
fn dup(v: &Value) -> Value {
    match v {
        Value::Int(n) => Value::Int(*n),
        Value::Bool(b) => Value::Bool(*b),
        Value::Unit => Value::Unit,
        Value::Func(f) => Value::Func(f.clone()),
        Value::Variant(var) => Value::Variant(var.clone()),
        v => v.clone(),
    }
}

use super::machine::{jumps as jump_there, unseen};
use super::stack::is_plain;

/// `*dst = *a op b`. Kept out of `exec`, like the functions after it: what
/// they need would make its frame, which nests with the calls of the
/// program, larger.
///
/// # Safety
/// `dst` and `a` are registers of the running frame, and so is `b`, or a
/// value outside of the stack.
#[inline(never)]
unsafe fn binop_to(op: BinOp, dst: *mut Value, a: *const Value, b: &Value, span: Span) -> Fallible<()> {
    let v = binop(op, unsafe { &*a }, b, span)?;
    set(unsafe { &mut *dst }, v);
    Ok(())
}

/// `*dst = obj[idx]`.
///
/// # Safety
/// Three registers of the running frame.
#[inline(never)]
unsafe fn index_to(dst: *mut Value, obj: *const Value, idx: *const Value, span: Span, idx_span: Span) -> Fallible<()> {
    let v = index(unsafe { &*obj }, unsafe { &*idx }, span, idx_span)?;
    set(unsafe { &mut *dst }, v);
    Ok(())
}

/// `Op::ForRange`: `list` and the register after it.
///
/// # Safety
/// Four registers of the running frame.
#[inline(never)]
unsafe fn for_range(list: *mut Value, a: *const Value, b: *const Value, span: Span) -> Fallible<()> {
    let (a, b) = unsafe { (&*a, &*b) };
    let (items, at) = match turns(a, b) {
        Some((last, first)) => (Value::Int(last), first),
        None => (range(a, b, span)?, 0),
    };
    unsafe {
        set(&mut *list, items);
        set(&mut *list.add(1), Value::Int(at));
    }
    Ok(())
}

/// `Op::SetItem`: is it done?
///
/// # Safety
/// Three registers of the running frame, `list` another one than the others.
#[inline(never)]
unsafe fn set_item(list: *mut Value, idx: *const Value, src: *mut Value, free: bool) -> bool {
    let (Value::List(l), Value::Int(n)) = (unsafe { &mut *list }, unsafe { &*idx }) else { return false };
    let Some(slot) = l.own_mut(*n) else { return false };
    let v = if free { take(unsafe { &mut *src }) } else { dup(unsafe { &*src }) };
    set(slot, v);
    true
}

/// `Op::ItemOp`: is it done?
///
/// # Safety
/// As for `set_item`.
#[inline(never)]
unsafe fn item_op(op: BinOp, list: *mut Value, idx: *const Value, src: *const Value) -> bool {
    let (Value::List(l), Value::Int(n)) = (unsafe { &mut *list }, unsafe { &*idx }) else { return false };
    let Some(slot) = l.own_mut(*n) else { return false };
    let Some(new) = super::change::item_op(op, slot, unsafe { &*src }) else { return false };
    set(slot, new);
    true
}

impl Interp {
    /// Runs `code` as a top-level expression whose first slots hold `values`
    /// (`test`: the body of a test, where a `?` gives the value; otherwise a
    /// `?` is an error at `span`).
    pub fn run_top(&mut self, code: &Rc<FnCode>, values: Vec<Value>, span: Span, test: bool) -> Fallible<Value> {
        let base = self.stack.len();
        let n = values.len();
        self.stack.extend(values);
        self.stack.grow_to(base + code.chunk.regs.max(n));
        let kind = if test { Kind::Test } else { Kind::Top };
        match self.exec(code, None, None, base, kind, span) {
            Exec::Return(v) => {
                debug_assert!(self.stack.is_plain_from(base), "values that hold memory left in a frame");
                Ok(v)
            }
            Exec::Error(d, ..) => Err(d),
            Exec::Tail(..) => unreachable!("no call in tail position at the top level"),
        }
    }

    /// Calls a function value with the `argc` values on top of the stack as
    /// arguments, and removes them: for built-in functions that call
    /// functions of the program, and for the tools.
    pub fn call_value(&mut self, f: Value, argc: usize, span: Span) -> Fallible<Value> {
        if let Some(r) = self.call_given(&f, argc, span) {
            return r;
        }
        // `map(upper)`, `filter(is_odd)`: a built-in function given to
        // another. Not in `call_given`, which stays small where it is inlined.
        if let Value::Builtin(b) = f {
            return self.call_given_builtin(b, argc, span);
        }
        let args = self.stack.len() - argc;
        // `call_member` runs the calls in tail position of `f` in its own
        // frame: a function given to `map` that calls `map` again last
        // (`fn(x) = deep(x + 1)`) nests fewer frames on the machine's stack.
        let r = self.call_nested(f, None, args, argc, span);
        // What is left above holds no memory: no need to free it value by value.
        self.pop_to(args);
        r
    }

    /// `call_value` for a function of the program given to a built-in
    /// function (`map`...), when no debugger watches and no limit is reached:
    /// what `call_member` and `call_loop` do then, in place, its frame freed
    /// with the arguments. `None`: not this case, nothing was done.
    #[inline(always)]
    pub fn call_given(&mut self, f: &Value, argc: usize, span: Span) -> Option<Fallible<Value>> {
        let Value::Func(clo) = f else { return None };
        let code = &clo.code;
        let (calls, values) = call_limits();
        if argc != code.arity || self.steps_left == 0 || self.calls_now() >= calls || self.stack.len() > values || self.stack_too_deep() {
            return None;
        }
        let args = self.stack.len() - argc;
        self.depth += 1;
        self.steps_left -= 1;
        self.ensure(args + code.chunk.regs);
        let mut test = None;
        let r = match self.exec(code, Some(clo), None, args, Kind::Call, span) {
            Exec::Return(v) => Ok(v),
            Exec::Error(d, called, member) => Err(self.call_failed(d, called, clo, member, args, code.chunk.regs)),
            Exec::Tail(next, next_member, next_args, next_argc, next_span, next_test) => {
                test = next_test.then_some(next_span);
                self.tail_chain_here(next, next_member, args, code.chunk.regs, next_args, next_argc, next_span, &mut test)
            }
        };
        // Nothing is left above `args`: the frame was freed when the function
        // ended, those of the calls it made too.
        self.stack.drop_plain(args);
        let r = if self.steps_left == 0 { self.return_hook(r) } else { r };
        self.depth -= 1;
        Some(match test {
            Some(at) => r.and_then(|v| truth(&v, at).map(Value::Bool)),
            None => r,
        })
    }

    /// `call_value` for a built-in function given to another one: what
    /// `call_nested` and `call_loop` do for it, without going through them
    /// (see `call_builtin_fast`), then the arguments are removed.
    #[inline(never)]
    fn call_given_builtin(&mut self, b: &'static crate::builtins::Builtin, argc: usize, span: Span) -> Fallible<Value> {
        let args = self.stack.len() - argc;
        let r = self.call_builtin_fast(b, args, argc, span);
        self.pop_to(args);
        r
    }

    /// Makes room on the stack for registers up to `len`.
    #[inline(always)]
    fn ensure(&mut self, len: usize) {
        self.stack.grow_to(len);
    }

    /// Frees the values of the registers `from..to`.
    #[inline(always)]
    fn reset(&mut self, from: usize, to: usize) {
        self.stack.reset(from, to);
    }

    /// A call of `f`, not a function of the program that `exec` can run
    /// itself: `call_member`, or what it does with a built-in function or a
    /// constructor, in place.
    #[inline(always)]
    fn call_fast(&mut self, f: Value, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        match f {
            Value::Builtin(b) => self.call_builtin_fast(b, args, argc, span),
            Value::Ctor(c) => self.construct_fast(c, args, argc, span),
            f => self.call_member(f, None, args, argc, span),
        }
    }

    /// A call of a built-in function: what `call_member`, `call_loop` and
    /// `call_other` do for it, without their frames on the machine's stack
    /// (a function given to `map` that calls `map` again nests these calls).
    #[inline(never)]
    fn call_builtin_fast(&mut self, b: &'static crate::builtins::Builtin, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        let (calls, values) = call_limits();
        if self.steps_left != 0 && self.calls_now() < calls && self.stack.len() <= values && !self.stack_too_deep() {
            self.depth += 1;
            self.steps_left -= 1;
            let r = self.call_builtin(b, args, argc, span);
            self.reset(args, args + argc);
            let r = if self.steps_left == 0 { self.return_hook(r) } else { r };
            self.depth -= 1;
            return r;
        }
        self.call_member(Value::Builtin(b), None, args, argc, span)
    }

    /// The names of a condition that is false, with their values.
    #[cold]
    #[inline(never)]
    fn shown(&self, p: &crate::compile::Promise, base: usize, clo: Option<&Closure>) -> Vec<(Sym, String)> {
        let value = |s: &Shown| match s {
            Shown::Local(slot) => self.stack.get(base + *slot as usize),
            Shown::Captured(i) => clo.and_then(|c| c.captured.get(*i as usize)),
            Shown::Global(s) => self.globals.get(s),
        };
        let all = p.shown.iter().filter_map(|(name, s)| value(s).map(|v| (*name, v)));
        all.filter(|(_, v)| !matches!(v, Value::Func(_) | Value::Builtin(_))).map(|(name, v)| (name, v.repr())).collect()
    }

    /// A value built by its constructor (`Circle(r)`): what `call_member`,
    /// `call_loop` and `construct` do for it, without their frames.
    #[inline(never)]
    fn construct_fast(&mut self, c: Rc<CtorInfo>, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        let (calls, values) = call_limits();
        if c.quick == argc && self.steps_left != 0 && self.calls_now() < calls && self.stack.len() <= values && !self.stack_too_deep() {
            self.steps_left -= 1;
            let fields = Fields::take_from(&mut self.stack[args..args + argc]);
            let r = Ok(Value::Variant(Rc::new(Variant { ctor: c, fields })));
            return if self.steps_left == 0 { self.return_hook(r) } else { r };
        }
        self.call_member(Value::Ctor(c), None, args, argc, span)
    }

    /// The frame at `base` (of `regs` registers) of the function `def`,
    /// called at `span`, stopped with the error `d`.
    #[cold]
    #[inline(never)]
    fn call_failed(
        &mut self,
        mut d: Box<Diagnostic>,
        called: Option<Span>,
        clo: &Closure,
        member: Option<u32>,
        base: usize,
        regs: usize,
    ) -> Box<Diagnostic> {
        if let Some(span) = called {
            if self.steps_left == 0 {
                d = self.error_hook(d);
            }
            add_frame(&mut d, member_code(clo, member).0, span);
        }
        self.reset(base, base + regs);
        d
    }

    /// The frame at `base` (of `regs` registers) made a call in tail position
    /// (`next`, with `argc` arguments from `args`): goes on in `call_loop`.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn tail_chain(
        &mut self,
        next: Value,
        member: Option<u32>,
        base: usize,
        regs: usize,
        args: usize,
        argc: usize,
        span: Span,
        test: &mut Option<Span>,
    ) -> Fallible<Value> {
        self.tail_chain_here(next, member, base, regs, args, argc, span, test)
    }

    /// `tail_chain`, in place: a function given to `map` that calls `map`
    /// again last nests one frame fewer on the machine's stack.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn tail_chain_here(
        &mut self,
        next: Value,
        member: Option<u32>,
        base: usize,
        regs: usize,
        args: usize,
        argc: usize,
        span: Span,
        test: &mut Option<Span>,
    ) -> Fallible<Value> {
        // A value built last (`Node(l v r)`) takes its fields where they
        // are, without counting as a call.
        if let Value::Ctor(c) = &next {
            if c.quick == argc {
                let fields = Fields::take_from(&mut self.stack[args..args + argc]);
                self.reset(base, base + regs);
                return Ok(Value::Variant(Rc::new(Variant { ctor: c.clone(), fields })));
            }
        }
        for i in 0..argc {
            self.stack.swap(base + i, args + i);
        }
        self.reset(base + argc, base + regs);
        self.call_loop(next, member, base, argc, span, test)
    }

    /// A call of `f` (or of the function `member` of its group) with the
    /// `argc` values from `args` on the stack as arguments, which it uses up.
    #[inline(never)]
    fn call_member(&mut self, f: Value, member: Option<u32>, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        self.call_nested(f, member, args, argc, span)
    }

    /// `call_member`, in place.
    #[inline(always)]
    fn call_nested(&mut self, f: Value, member: Option<u32>, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        let (calls, values) = call_limits();
        if self.calls_now() >= calls || self.stack.len() > values || self.stack_too_deep() {
            self.reset(args, args + argc);
            return Err(too_deep(self.calls_now(), span));
        }
        self.depth += 1;
        let mut test = None;
        let mut r = self.call_loop(f, member, args, argc, span, &mut test);
        if self.steps_left == 0 {
            r = self.return_hook(r);
        }
        self.depth -= 1;
        match test {
            Some(at) => r.and_then(|v| truth(&v, at).map(Value::Bool)),
            None => r,
        }
    }

    /// Runs a call whose frame starts at `base`, with the arguments in its
    /// first registers. A call in tail position runs in the same frame.
    /// `test` is set when the result must be true or false.
    #[inline(always)]
    fn call_loop(
        &mut self,
        mut f: Value,
        mut member: Option<u32>,
        base: usize,
        mut argc: usize,
        mut span: Span,
        test: &mut Option<Span>,
    ) -> Fallible<Value> {
        loop {
            if self.steps_left == 0 {
                if let Err(d) = self.call_hook(&f, member, base, argc, span) {
                    self.reset(base, base + argc);
                    return Err(d);
                }
            } else {
                self.steps_left -= 1;
            }
            let Value::Func(clo) = &f else { return self.call_other(f, base, argc, span) };
            let (def, code) = member_code(clo, member);
            let mut kind = Kind::Call;
            if argc != code.arity {
                let Some(pc) = code.entry(argc) else {
                    let d = fn_arity_error(def, argc, span);
                    self.reset(base, base + argc);
                    return Err(d);
                };
                kind = Kind::Entry(pc);
            }
            let regs = code.chunk.regs;
            self.ensure(base + regs);
            match self.exec(code, Some(clo), member, base, kind, span) {
                Exec::Return(v) => return Ok(v),
                Exec::Error(mut d, called, now) => {
                    if let Some(span) = called {
                        if self.steps_left == 0 {
                            d = self.error_hook(d);
                        }
                        add_frame(&mut d, member_code(clo, now).0, span);
                    }
                    self.reset(base, base + regs);
                    return Err(d);
                }
                Exec::Tail(next, next_member, args, next_argc, next_span, next_test) => {
                    if next_test {
                        *test = Some(next_span);
                    }
                    // A value built last (`Node(l v r)`) takes its fields
                    // where they are, without counting as a call.
                    if let Value::Ctor(c) = &next {
                        if c.quick == next_argc {
                            let fields = Fields::take_from(&mut self.stack[args..args + next_argc]);
                            self.reset(base, base + regs);
                            return Ok(Value::Variant(Rc::new(Variant { ctor: c.clone(), fields })));
                        }
                    }
                    // The arguments of the next call replace the frame (they
                    // are above it); the old values go above them, and are freed.
                    for i in 0..next_argc {
                        self.stack.swap(base + i, args + i);
                    }
                    self.reset(base + next_argc, base + regs);
                    f = next;
                    member = next_member;
                    argc = next_argc;
                    span = next_span;
                }
            }
        }
    }

    /// A call of something else than a function of the program, with the
    /// `argc` values from `args` on the stack.
    #[inline(never)]
    fn call_other(&mut self, f: Value, args: usize, argc: usize, span: Span) -> Fallible<Value> {
        let r = match f {
            Value::Builtin(b) => self.call_builtin(b, args, argc, span),
            Value::Ctor(c) => self.construct(c, args, argc, span),
            other => Err(not_callable(&other, span)),
        };
        self.reset(args, args + argc);
        r
    }

    /// Runs the instructions of `code` (of the closure `clo`, the function
    /// `member` of its group) in the frame at `base`, from the first one.
    /// `span`: where it was called, or the place of a top-level expression.
    ///
    /// The functions it calls run in the same loop: `enter` keeps what is
    /// needed to go on after the call (`Interp::waiting`), and the end of the
    /// function called gives its value back. The stack of the machine does not grow.
    // (`end` is found again by each `refresh!`, read or not after it.)
    #[allow(clippy::too_many_arguments, unused_assignments)]
    fn exec<'a>(
        &mut self,
        mut code: &'a FnCode,
        clo: Option<&'a Rc<Closure>>,
        member: Option<u32>,
        base: usize,
        kind: Kind,
        span: Span,
    ) -> Exec {
        let mut clo = Running::of(clo);
        // The functions that wait above this mark wait for this `exec`: when
        // there is none, the function that runs is the one it was called for.
        let first = self.waiting.len();
        debug_assert!(clo.0.is_null() || std::ptr::eq(code, Rc::as_ptr(member_code(clo.get().unwrap(), member).1)));
        // What each instruction needs, kept in registers of the machine:
        // where the instruction is, and where the registers of the frame
        // are. The rest is read where it is needed.
        let mut ip: *const Op = code.chunk.ops.as_ptr();
        if let Kind::Entry(pc) = kind {
            // SAFETY: an instruction of the chunk (`gen::function`).
            ip = unsafe { ip.add(pc as usize) };
        }
        debug_assert!(base + code.chunk.regs <= self.stack.len());
        // SAFETY: the registers of the frame are on the stack (see the module).
        let mut regs: *mut Value = unsafe { self.stack.as_mut_ptr().add(base) };
        // How many registers the caller of `exec` made room for, and frees.
        let room = code.chunk.regs;
        // Where the room of the stack ends, and how many functions may wait
        // before `may_call` is asked: a call within both is entered at once.
        // (Found at the first call: many functions given to `map` make none.)
        let mut end: *const Value = std::ptr::null();
        let mut top = 0;
        // Where the function that `exec` was called for was called, when it
        // is not `span`: it called itself last (see `Waiting::called`).
        let mut called: *const Span = std::ptr::null();
        let (error, traced) = 'run: loop {
            // The table of the chunk, read when an instruction needs it (the
            // compiler would read them all when the call starts).
            macro_rules! chunk {
                () => {
                    unseen(&code.chunk)
                };
            }
            // The position of the instruction that runs.
            macro_rules! pc {
                () => {
                    // SAFETY: both point into the instructions of the chunk.
                    unsafe { ip.offset_from(code.chunk.ops.as_ptr()) as usize - 1 }
                };
            }
            // Where the frame is on the stack.
            macro_rules! base {
                () => {
                    // SAFETY: a frame of the stack, which did not move since `refresh`.
                    unsafe { regs.offset_from(self.stack.as_ptr()) as usize }
                };
            }
            // The place where the running function was called.
            macro_rules! place {
                () => {
                    // SAFETY: null, or a place kept with the code that runs (see `called`).
                    self.place(unsafe { called.as_ref() }, first, span)
                };
            }
            // The running function starts again, called by this instruction.
            macro_rules! called_here {
                () => {{
                    let here: *const Span = &chunk!().spans[pc!()].0;
                    if self.waiting.len() == first {
                        called = here;
                    } else {
                        self.waiting.last_mut().expect("a function waits").called = here;
                    }
                }};
            }
            // The pointer to the registers, after something that may have moved
            // the stack, or used it otherwise (a call, a hook, a function of the
            // interpreter that writes a register).
            macro_rules! refresh {
                ($base:expr) => {
                    debug_assert!($base + code.chunk.regs <= self.stack.len());
                    // SAFETY: as above.
                    unsafe {
                        regs = self.stack.as_mut_ptr().add($base);
                        end = self.stack.as_ptr().add(self.stack.len());
                    }
                };
            }
            // A register read or written in place.
            macro_rules! r {
                ($r:expr) => {
                    // SAFETY: a register of the frame (`Chunk::check`).
                    unsafe { &*regs.add($r as usize) }
                };
            }
            macro_rules! w {
                ($r:expr, $v:expr) => {{
                    let v = $v;
                    // SAFETY: a register of the frame (`Chunk::check`), and no
                    // other reference to it is alive.
                    set(unsafe { &mut *regs.add($r as usize) }, v)
                }};
            }
            // A whole number written in a register: when it holds one already,
            // only the number changes.
            macro_rules! w_int {
                ($r:expr, $n:expr) => {{
                    let n = $n;
                    // SAFETY: as for `w`.
                    let slot = unsafe { &mut *regs.add($r as usize) };
                    match slot {
                        Value::Int(x) => *x = n,
                        slot => set(slot, Value::Int(n)),
                    }
                }};
            }
            macro_rules! fail {
                ($e:expr) => {
                    match $e {
                        Ok(v) => v,
                        Err(d) => break 'run (d, (!code.chunk.chooses(pc!())).then(|| place!())),
                    }
                };
            }
            // One more turn of a loop, counted as a call is.
            macro_rules! turn {
                () => {
                    if self.steps_left != 0 {
                        self.steps_left -= 1;
                    } else {
                        fail!(self.last_turn(at!()));
                    }
                };
            }
            macro_rules! at {
                () => {
                    chunk!().spans[pc!()].0
                };
            }
            macro_rules! at2 {
                () => {
                    chunk!().spans[pc!()].1
                };
            }
            // An operator on other values than two small whole numbers.
            macro_rules! slow {
                ($op:expr, $dst:expr, $a:expr, $b:expr) => {{
                    let (b, span) = ($b, at!());
                    // SAFETY: registers of the frame (`Chunk::check`); the
                    // operands are no longer used once the result is written.
                    let r = unsafe { binop_to($op, regs.add($dst as usize), regs.add($a as usize), b, span) };
                    fail!(r);
                }};
            }
            macro_rules! arith {
                ($checked:ident, $op:expr, $dst:expr, $a:expr, $b:expr) => {{
                    match (r!($a), r!($b)) {
                        (Value::Int(x), Value::Int(y)) => {
                            if let Some(n) = x.$checked(*y) {
                                w_int!($dst, n);
                                continue;
                            }
                        }
                        (Value::Float(x), Value::Float(y)) => {
                            let v = Value::Float(float_op($op, *x, *y));
                            w!($dst, v);
                            continue;
                        }
                        _ => {}
                    }
                    slow!($op, $dst, $a, r!($b));
                }};
            }
            macro_rules! arith_int {
                ($checked:ident, $op:expr, $dst:expr, $a:expr, $n:expr) => {{
                    if let Value::Int(x) = r!($a) {
                        if let Some(n) = x.$checked($n as i64) {
                            w_int!($dst, n);
                            continue;
                        }
                    }
                    slow!($op, $dst, $a, &Value::Int($n as i64));
                }};
            }
            // The next element of a `for` in the register `dst`: is there one?
            macro_rules! next {
                ($list:expr, $dst:expr) => {{
                    let index = $list + 1;
                    match (r!($list), r!(index)) {
                        (Value::Int(last), Value::Int(i)) => {
                            let (i, more) = (*i, i <= last);
                            if more {
                                w_int!($dst, i);
                                w_int!(index, i + 1);
                            }
                            more
                        }
                        (Value::List(l), Value::Int(i)) => {
                            let i = *i;
                            match l.as_slice().get(i as usize) {
                                Some(x) => {
                                    let x = dup(x);
                                    w!($dst, x);
                                    w_int!(index, i + 1);
                                    true
                                }
                                None => false,
                            }
                        }
                        _ => {
                            // A channel: its next value, or the end.
                            // (All of it there: a larger frame here takes some depth from
                            // every function that calls itself.)
                            let base = base!();
                            let r = self.channel_turn(chunk!(), base, pc!());
                            refresh!(base);
                            !fail!(r)
                        }
                    }
                }};
            }
            // `code`, the code of the function `clo` of the program (or of a
            // function of its group), called with the `argc` values from the
            // register `args`: what `call_member` and `call_loop` do with it, in
            // this loop. `own` gives the frame its count of the closure. Goes on
            // with `else` when it cannot run here (a debugger watches, a limit
            // is reached, the number of arguments is wrong): `call_member` does it.
            macro_rules! enter {
                ($callee:expr, $code:expr, $args:expr, $argc:expr, $dst:expr, own $own:block else $slow:block) => {{
                    let (callee, args): (Running, Reg) = ($callee, $args);
                    // SAFETY: the code of `callee`, which this frame owns until it ends.
                    let next: &'a FnCode = unsafe { &*Rc::as_ptr($code) };
                    if let (Some(start), true) = (start(next, $argc as usize), self.steps_left != 0) {
                        let mut at = regs.wrapping_add(args as usize);
                        let mut may = true;
                        if at.wrapping_add(next.chunk.regs).cast_const() > end || self.waiting.len() >= top {
                            let base = base!();
                            may = self.may_call(base + args as usize + next.chunk.regs);
                            top = self.may_wait();
                            refresh!(base);
                            at = regs.wrapping_add(args as usize);
                        }
                        if may {
                            self.steps_left -= 1;
                            $own
                            let n = self.waiting.len();
                            debug_assert!(n < self.waiting.capacity());
                            // SAFETY: room for it (`may_wait`).
                            unsafe {
                                let w = self.waiting.as_mut_ptr().add(n);
                                (&raw mut (*w).ip).write(ip);
                                (&raw mut (*w).code).write(code);
                                (&raw mut (*w).clo).write(clo);
                                (&raw mut (*w).called).write(std::ptr::null());
                                (&raw mut (*w).dst).write($dst);
                                (&raw mut (*w).args).write(args);
                                self.waiting.set_len(n + 1);
                            }
                            clo = callee;
                            code = next;
                            // SAFETY: as in `tail!`.
                            ip = unsafe { code.chunk.ops.as_ptr().add(start as usize) };
                            regs = at;
                            continue;
                        }
                    }
                    $slow
                }};
            }
            // A call in tail position. For the function that `exec` was called
            // for, its caller goes on (`call_loop`); one entered here is replaced
            // by the function called, in its frame.
            macro_rules! tail {
                ($callee:expr, $member:expr, $args:expr, $argc:expr, $test:expr) => {{
                    let (callee, now, args, argc, test): (Value, Option<u32>, Reg, u32, bool) = ($callee, $member, $args, $argc, $test);
                    let base = base!();
                    let (from, argc) = (base + args as usize, argc as usize);
                    if self.waiting.len() == first {
                        return Exec::Tail(callee, now, from, argc, at!(), test);
                    }
                    let ended = self.tail_here(callee, now, base, code.chunk.regs, from, argc, at!(), test);
                    // (It may have run other functions, in any of the three cases.)
                    refresh!(base);
                    match ended {
                        Tail::Runs(callee, start) => {
                            let place = at!();
                            let w = self.waiting.last_mut().expect("a function waits");
                            (w.called, w.last) = (LAST, std::mem::MaybeUninit::new(place));
                            let over = clo;
                            clo = Running(Rc::into_raw(callee));
                            // SAFETY: the code of `callee`, which this frame owns until it ends.
                            code = unsafe { &*Rc::as_ptr(member_code(clo.get().expect("a function"), now).1) };
                            // SAFETY: the function that ran in this frame.
                            unsafe { over.over() };
                            // SAFETY: 0, or where a call that gives fewer arguments
                            // starts (`FnCode::entry`): an instruction of the chunk.
                            ip = unsafe { code.chunk.ops.as_ptr().add(start as usize) };
                            continue;
                        }
                        Tail::Value(v) => break v,
                        Tail::Error(d) => break 'run (d, None),
                    }
                }};
            }
            // The instructions, until a function ends with this value
            // (otherwise than by `Return`).
            let value = loop {
                // SAFETY: `ip` is at an instruction of the chunk: it starts at the
                // first one, goes to the next one only after an instruction that
                // may go on (the last one does not), or jumps to one (`Chunk::check`).
                let op: &Op = unsafe { &*ip };
                ip = unsafe { ip.add(1) };
                debug_assert!(self.stack.holds(regs), "the stack moved: `refresh` is missing");
                #[cfg(test)]
                super::tests::saw(op);
                match *op {
                    Op::Move { dst, src } => w!(dst, dup(r!(src))),
                    Op::Take { dst, src } => {
                        // SAFETY: a register of the frame (`Chunk::check`), not
                        // `dst`; the reference ends at once.
                        let v = take(unsafe { &mut *regs.add(src as usize) });
                        w!(dst, v);
                    }
                    Op::Const { dst, k } => w!(dst, dup(&chunk!().consts[k as usize])),
                    Op::Int { dst, n } => w_int!(dst, n as i64),
                    Op::Captured { dst, i } => w!(dst, dup(&clo.get().expect("a closure").captured[i as usize])),
                    Op::Global { dst, g } => {
                        let v = fail!(self.global(chunk!(), g, pc!()));
                        w!(dst, v);
                    }
                    Op::Sibling { dst, i } => w!(dst, sibling(clo, i)),
                    Op::Closure { dst, f } => {
                        let base = base!();
                        self.closure(chunk!(), f, base, dst, clo);
                        refresh!(base);
                    }
                    Op::Group { g } => {
                        let base = base!();
                        self.group(chunk!(), g, base, clo);
                        refresh!(base);
                    }
                    Op::SetSelf { dst } => w!(dst, Value::Func(clo.counted())),

                    Op::Add { dst, a, b } => arith!(checked_add, BinOp::Add, dst, a, b),
                    Op::Sub { dst, a, b } => arith!(checked_sub, BinOp::Sub, dst, a, b),
                    Op::Mul { dst, a, b } => arith!(checked_mul, BinOp::Mul, dst, a, b),
                    Op::AddInt { dst, a, n } => arith_int!(checked_add, BinOp::Add, dst, a, n),
                    Op::SubInt { dst, a, n } => arith_int!(checked_sub, BinOp::Sub, dst, a, n),
                    Op::MulInt { dst, a, n } => arith_int!(checked_mul, BinOp::Mul, dst, a, n),
                    Op::ModInt { dst, a, n } => {
                        if let Value::Int(x) = r!(a) {
                            w_int!(dst, div_mod(*x, n).1);
                            continue;
                        }
                        slow!(BinOp::Mod, dst, a, &Value::Int(n as i64));
                    }
                    Op::DivInt { dst, a, n } => {
                        if let Value::Int(x) = r!(a) {
                            w_int!(dst, div_mod(*x, n).0);
                            continue;
                        }
                        slow!(BinOp::IntDiv, dst, a, &Value::Int(n as i64));
                    }
                    Op::Binary { op, dst, a, b } => {
                        if let (Value::Int(x), Value::Int(y)) = (r!(a), r!(b)) {
                            if let Some(v) = int_op(op, *x, *y) {
                                w!(dst, v);
                                continue;
                            }
                        }
                        slow!(op, dst, a, r!(b));
                    }
                    Op::BinaryInt { op, dst, a, n } => {
                        if let Value::Int(x) = r!(a) {
                            if let Some(v) = int_op(op, *x, n as i64) {
                                w!(dst, v);
                                continue;
                            }
                        }
                        slow!(op, dst, a, &Value::Int(n as i64));
                    }
                    Op::Unary { op, dst, src } => {
                        let v = match (op, r!(src)) {
                            (UnOp::Not, Value::Bool(b)) => Value::Bool(!b),
                            (UnOp::Neg, Value::Int(n)) if *n != i64::MIN => Value::Int(-n),
                            (_, v) => fail!(unary(op, v, at!(), at2!())),
                        };
                        w!(dst, v);
                    }
                    Op::Index { dst, obj, idx } => {
                        if let (Value::List(l), Value::Int(n)) = (r!(obj), r!(idx)) {
                            // (One not in the list from its start: `index`.)
                            if let Some(v) = l.as_slice().get(*n as usize) {
                                let v = dup(v);
                                w!(dst, v);
                                continue;
                            }
                        }
                        let (span, idx_span) = (at!(), at2!());
                        // SAFETY: as in `slow`.
                        let r = unsafe { index_to(regs.add(dst as usize), regs.add(obj as usize), regs.add(idx as usize), span, idx_span) };
                        fail!(r);
                    }
                    Op::Range { dst, a, b } => {
                        let v = fail!(range(r!(a), r!(b), at!()));
                        w!(dst, v);
                    }
                    Op::Try { dst, src } => match self.wrap(r!(src)) {
                        Wrap::Some | Wrap::Ok => w!(dst, Interp::payload(r!(src))),
                        Wrap::Other => fail!(Err(try_error(r!(src), at!()))),
                        // The running function returns it.
                        Wrap::None | Wrap::Err if kind != Kind::Top || self.waiting.len() != first => break r!(src).clone(),
                        // Outside of any function: an error, not one the debugger stops on.
                        Wrap::None | Wrap::Err => {
                            self.question_at_top = true;
                            break 'run (question_outside(place!()), None);
                        }
                    },
                    Op::TryOr { dst, src, to } => match self.wrap(r!(src)) {
                        Wrap::Some | Wrap::Ok => w!(dst, Interp::payload(r!(src))),
                        Wrap::Other => fail!(Err(try_error(r!(src), at!()))),
                        Wrap::None | Wrap::Err => {
                            w!(dst, r!(src).clone());
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    },
                    Op::Field { dst, src, site } => {
                        let base = base!();
                        // A record with the fields of the last one read here.
                        if let Value::Record(rec) = r!(src) {
                            if let Some(at) = chunk!().fields[site as usize].seen.get(rec) {
                                let v = rec.at(at[0]).clone();
                                drop(at);
                                w!(dst, v);
                                continue;
                            }
                        }
                        let found = self.field_or_fn(chunk!(), site, base, src, clo, pc!());
                        refresh!(base);
                        match fail!(found) {
                            Ok(v) => w!(dst, v),
                            Err((f, arg)) => {
                                let v = self.call_member(f, None, base + arg as usize, 1, at!());
                                refresh!(base);
                                w!(dst, fail!(v));
                            }
                        }
                    }

                    Op::List { dst, first, n } => {
                        // SAFETY: registers of the frame (`Chunk::check`), one at a time.
                        let items = (first..first + n).map(|i| take(unsafe { &mut *regs.add(i as usize) })).collect();
                        w!(dst, Value::list(items));
                    }
                    Op::ListNew { dst, cap } => w!(dst, Value::list(Vec::with_capacity(cap as usize))),
                    Op::ListFrom { dst, src } => match r!(src) {
                        Value::List(l) => w!(dst, Value::List(l.clone())),
                        other => fail!(Err(spread_error(other, at!(), true))),
                    },
                    Op::ListPush { dst, src } => {
                        let x = r!(src).clone();
                        // SAFETY: a register of the frame, the only reference to it.
                        if let Value::List(l) = unsafe { &mut *regs.add(dst as usize) } {
                            l.push_mut(x);
                        }
                    }
                    Op::ListSpread { dst, src } => {
                        let base = base!();
                        let r = self.list_spread(base + dst as usize, base + src as usize, chunk!().spans[pc!()]);
                        refresh!(base);
                        fail!(r);
                    }
                    Op::ListCheck { dst } => {
                        if matches!(r!(dst), Value::List(l) if l.len() > MAX_LIST) {
                            fail!(Err(too_big(true, at!())));
                        }
                    }
                    Op::Record { dst, shape, first } => {
                        let base = base!();
                        self.record(chunk!(), shape, base, dst, first);
                        refresh!(base);
                    }
                    Op::RecordNew { dst } => w!(dst, Value::Record(Rc::new(Record::new()))),
                    Op::RecordSets { dst, site } => {
                        let base = base!();
                        self.record_sets(&chunk!().updates[site as usize], base, dst);
                        refresh!(base);
                    }
                    Op::RecordSet { dst, key, src } => {
                        let base = base!();
                        self.record_set(chunk!(), key, base + dst as usize, base + src as usize);
                        refresh!(base);
                    }
                    Op::RecordSpread { dst, src, first } => {
                        let base = base!();
                        let r = self.record_spread(base + dst as usize, base + src as usize, first, at!());
                        refresh!(base);
                        fail!(r);
                    }
                    Op::TextLit { dst, k, cap } => {
                        let base = base!();
                        let r = self.text_lit(chunk!(), k, cap, base + dst as usize, at!());
                        refresh!(base);
                        fail!(r);
                    }
                    Op::TextVal { dst, src, cap, head } => {
                        let base = base!();
                        let r = self.text_piece(base + dst as usize, base + src as usize, cap, head, at!());
                        refresh!(base);
                        fail!(r);
                    }

                    // SAFETY (the jumps): an instruction of the chunk (`Chunk::check`).
                    Op::Jump { to } => ip = unsafe { ip.offset(to as i32 as isize) },
                    Op::Loop { to } => {
                        turn!();
                        ip = unsafe { ip.offset(to as i32 as isize) };
                    }
                    Op::ForPrep { list, names } => {
                        if let Some(items) = fail!(crate::builtins::for_items(r!(list), names as usize, at!(), at2!())) {
                            w!(list, items);
                        }
                    }
                    Op::ForRange { list, a, b } => {
                        let span = at!();
                        // SAFETY: registers of the frame (`Chunk::check`), one at a time.
                        let r = unsafe { for_range(regs.add(list as usize), regs.add(a as usize), regs.add(b as usize), span) };
                        fail!(r);
                    }
                    Op::ForNext { list, dst, to } => {
                        if !next!(list, dst) {
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::ForTurn { list, dst, to } => {
                        turn!();
                        if next!(list, dst) {
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::LoopCmp { op, jumps, a, b, to } => {
                        turn!();
                        let jump = match (r!(a), r!(b)) {
                            (Value::Int(x), Value::Int(y)) => jumps >> (x.cmp(y) as i8 + 1) as u8 & 1 != 0,
                            (x, y) => fail!(compare(op, x, y, at2!())),
                        };
                        if jump {
                            jump_there();
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::LoopCmpInt { op, jumps, a, n, to } => {
                        turn!();
                        let jump = match r!(a) {
                            Value::Int(x) => jumps >> (x.cmp(&(n as i64)) as i8 + 1) as u8 & 1 != 0,
                            x => fail!(compare(op, x, &Value::Int(n as i64), at2!())),
                        };
                        if jump {
                            jump_there();
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::SetItem { free, list, idx, src } => {
                        // SAFETY: three registers of the frame, the list another
                        // one than the two others (`Chunk::check`).
                        if unsafe { set_item(regs.add(list as usize), regs.add(idx as usize), regs.add(src as usize), free) } {
                            // SAFETY: an instruction follows the `Change` (`Chunk::check`).
                            ip = unsafe { ip.add(1) };
                        }
                    }
                    Op::ItemOp { op, list, idx, src } => {
                        // SAFETY: as for `SetItem`.
                        if unsafe { item_op(op, regs.add(list as usize), regs.add(idx as usize), regs.add(src as usize)) } {
                            ip = unsafe { ip.add(1) };
                        }
                    }
                    Op::SetGlobal { g, src, free } => {
                        let name = chunk!().globals[g as usize].name;
                        // SAFETY: a register of the frame, the only reference to it.
                        let v = if free { take(unsafe { &mut *regs.add(src as usize) }) } else { dup(r!(src)) };
                        self.globals.insert(name, v);
                    }
                    Op::Replace { site, done } => {
                        let base = base!();
                        let r = self.replace(chunk!(), site, base, pc!());
                        refresh!(base);
                        if fail!(r) {
                            // SAFETY: an instruction of the chunk (`Chunk::check`).
                            ip = unsafe { ip.offset(done as i32 as isize) };
                        }
                    }
                    Op::Change { site } => {
                        let base = base!();
                        let r = self.change(&chunk!().changes[site as usize], base, chunk!().regs);
                        refresh!(base);
                        fail!(r);
                    }
                    Op::JumpIf { cond, when, to } => match r!(cond) {
                        Value::Bool(b) => {
                            if *b == when {
                                jump_there();
                                ip = unsafe { ip.offset(to as i32 as isize) };
                            }
                        }
                        other => fail!(Err(condition_error(other, at!()))),
                    },
                    Op::JumpCmp { op, jumps, when, a, b, to } => {
                        let jump = match (r!(a), r!(b)) {
                            (Value::Int(x), Value::Int(y)) => jumps >> (x.cmp(y) as i8 + 1) as u8 & 1 != 0,
                            (x, y) => fail!(compare(op, x, y, at!())) == when,
                        };
                        if jump {
                            jump_there();
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::JumpCmpInt { op, jumps, when, a, n, to } => {
                        let jump = match r!(a) {
                            Value::Int(x) => jumps >> (x.cmp(&(n as i64)) as i8 + 1) as u8 & 1 != 0,
                            x => fail!(compare(op, x, &Value::Int(n as i64), at!())) == when,
                        };
                        if jump {
                            jump_there();
                            ip = unsafe { ip.offset(to as i32 as isize) };
                        }
                    }
                    Op::MatchCtor { src, site, fail } => {
                        let s = &chunk!().ctors[site as usize];
                        // SAFETY: a register of the frame; the names written
                        // below take other slots than `src`.
                        match unsafe { &mut *regs.add(src as usize) } {
                            Value::Variant(var) if var.ctor.id == s.id && var.fields.len() == s.binds.len() => {
                                // Nothing reads the value after it matches, and
                                // no other value shares it: its fields move to the names.
                                let only = if s.last { Rc::get_mut(var) } else { None };
                                if let Some(only) = only {
                                    for (bind, v) in s.binds.iter().zip(only.fields.iter_mut()) {
                                        if let Some(slot) = *bind {
                                            w!(slot, take(v));
                                        }
                                    }
                                } else {
                                    for (bind, v) in s.binds.iter().zip(&var.fields) {
                                        if let Some(slot) = *bind {
                                            // A slot of a name, never `src`: `var` stays as it is.
                                            w!(slot, dup(v));
                                        }
                                    }
                                }
                            }
                            _ => ip = unsafe { ip.offset(fail as i32 as isize) },
                        }
                    }
                    Op::Match { src, pat, fail } => {
                        let base = base!();
                        let yes = self.match_slots(chunk!(), pat, base, src);
                        refresh!(base);
                        if !yes {
                            ip = unsafe { ip.offset(fail as i32 as isize) };
                        }
                    }
                    Op::Let { src, pat } => {
                        let base = base!();
                        let yes = self.match_slots(chunk!(), pat, base, src);
                        refresh!(base);
                        if !yes {
                            fail!(Err(pattern_mismatch(at!(), r!(src))));
                        }
                    }
                    Op::NoCase { src } => fail!(Err(no_case(r!(src), at!()))),
                    Op::NoClause { argc } => {
                        let (def, place, base) = (member_code(clo.get().expect("a function"), member_of(clo, code)).0, place!(), base!());
                        break 'run (no_clause(def, &self.stack[base..base + argc as usize], place), None);
                    }
                    Op::Broken { p } => {
                        let p = chunk!().promises[p as usize].clone();
                        let base = base!();
                        let names = self.shown(&p, base, clo.get());
                        let def = clo.get().map(|c| &**member_code(c, member_of(clo, code)).0);
                        let d = broken_promise(p.kind, at!(), def, names, place!());
                        // A `requires` is about the call: the body did not start.
                        if p.kind == PromiseKind::Requires {
                            break 'run (d, None);
                        }
                        fail!(Err(d));
                    }
                    Op::Stop { info } => {
                        let base = base!();
                        let info = chunk!().stops[info as usize].clone();
                        self.debug_stop(at!(), &info, base);
                        refresh!(base);
                    }

                    Op::Call { dst, f, argc } => {
                        if let Value::Func(callee) = r!(f) {
                            enter!(Running(Rc::as_ptr(callee)), &callee.code, f + 1, argc, dst, own {
                                // The count of the register.
                                // SAFETY: a register of the frame, the only reference to it.
                                std::mem::forget(take(unsafe { &mut *regs.add(f as usize) }));
                            } else {});
                        }
                        // SAFETY: a register of the frame, the only reference to it.
                        let callee = take(unsafe { &mut *regs.add(f as usize) });
                        let base = base!();
                        let v = self.call_fast(callee, base + f as usize + 1, argc as usize, at!());
                        refresh!(base);
                        w!(dst, fail!(v));
                    }
                    Op::CallGlobal { argc, dst, g, args } => {
                        // SAFETY: a name of the chunk (`Chunk::check`).
                        let site = unsafe { chunk!().globals.get_unchecked(g as usize) };
                        let callee = Running(site.func.get());
                        if site.seen.get() == self.globals.stamp() && !callee.0.is_null() {
                            // A function seen here already: the names of the
                            // program did not change since, it is still alive.
                            enter!(callee, &(*callee.0).code, args, argc, dst, own { callee.count() } else {});
                        }
                        // (A function of the program comes here the first time only.)
                        let callee = fail!(self.global(chunk!(), g, pc!()));
                        let base = base!();
                        let v = self.call_fast(callee, base + args as usize, argc as usize, at!());
                        refresh!(base);
                        w!(dst, fail!(v));
                    }
                    Op::TailCallGlobal { site, test, free } => {
                        let s = &chunk!().calls[site as usize];
                        // A function that calls itself last starts again here.
                        if clo.get().is_some_and(|c| std::ptr::eq(Rc::as_ptr(&c.code), code))
                            && s.argc as usize == unseen(code).arity
                            && !test
                            && self.steps_left != 0
                            && self.is_global(chunk!(), s.g, clo)
                        {
                            self.steps_left -= 1;
                            called_here!();
                            restart(regs, s.args, s.argc, free);
                            ip = code.chunk.ops.as_ptr();
                            continue;
                        }
                        // A value built last (`Node(l v r)`), by a constructor seen here already.
                        let (from, argc) = (base!() + s.args as usize, s.argc as usize);
                        if !test {
                            if let Some(v) = self.built_global(chunk!(), s.g, from, argc) {
                                break v;
                            }
                        }
                        let callee = fail!(self.global(chunk!(), s.g, pc!()));
                        if let (Value::Ctor(_), false) = (&callee, test) {
                            if let Some(v) = self.built_last(&callee, from, argc, test) {
                                break v;
                            }
                        }
                        tail!(callee, None, s.args, s.argc, test);
                    }
                    Op::CallSibling { dst, site } => {
                        let s = &chunk!().siblings[site as usize];
                        let next = member_code(clo.get().expect("a function of a group"), Some(s.i)).1;
                        enter!(clo, next, s.args, s.argc, dst, own { clo.count() } else {
                            let (i, args, argc, base) = (s.i, s.args as usize, s.argc as usize, base!());
                            let v = self.call_member(Value::Func(clo.counted()), Some(i), base + args, argc, at!());
                            refresh!(base);
                            w!(dst, fail!(v));
                        });
                    }
                    Op::MethodFn { site, f } => {
                        let base = base!();
                        let func = self.method_fn(chunk!(), site, base, f, clo, pc!());
                        refresh!(base);
                        w!(f, fail!(func));
                    }
                    Op::CallMethod { dst, site, f } => {
                        let base = base!();
                        let (args, argc) = self.method_args(chunk!(), site, base, f + 1);
                        refresh!(base);
                        if let Value::Func(callee) = r!(f) {
                            enter!(Running(Rc::as_ptr(callee)), &callee.code, args, argc, dst, own {
                                // SAFETY: a register of the frame, the only reference to it.
                                std::mem::forget(take(unsafe { &mut *regs.add(f as usize) }));
                            } else {});
                        }
                        // SAFETY: a register of the frame, the only reference to it.
                        let callee = take(unsafe { &mut *regs.add(f as usize) });
                        let v = self.call_fast(callee, base + args as usize, argc as usize, at!());
                        refresh!(base);
                        w!(dst, fail!(v));
                    }
                    Op::TailCall { f, argc, test, free } => {
                        // A function that calls itself last starts again here.
                        if let Value::Func(c) = r!(f) {
                            if std::ptr::eq(Rc::as_ptr(c), clo.0)
                                && std::ptr::eq(Rc::as_ptr(&c.code), code)
                                && argc as usize == unseen(code).arity
                                && !test
                                && self.steps_left != 0
                            {
                                self.steps_left -= 1;
                                called_here!();
                                restart(regs, f + 1, argc, free);
                                ip = code.chunk.ops.as_ptr();
                                continue;
                            }
                        }
                        // SAFETY: a register of the frame, the only reference to it.
                        let callee = take(unsafe { &mut *regs.add(f as usize) });
                        let from = base!() + f as usize + 1;
                        if let (Value::Ctor(_), false) = (&callee, test) {
                            if let Some(v) = self.built_last(&callee, from, argc as usize, test) {
                                break v;
                            }
                        }
                        tail!(callee, None, f + 1, argc, test);
                    }
                    Op::TailCallSibling { site, test, free } => {
                        let s = &chunk!().siblings[site as usize];
                        let me = clo.get().expect("a function of a group");
                        if std::ptr::eq(Rc::as_ptr(member_code(me, Some(s.i)).1), code)
                            && s.argc as usize == unseen(code).arity
                            && !test
                            && self.steps_left != 0
                        {
                            self.steps_left -= 1;
                            called_here!();
                            restart(regs, s.args, s.argc, free);
                            ip = code.chunk.ops.as_ptr();
                            continue;
                        }
                        // Another function of the group, whose registers fit in
                        // the frame, runs in it at once: what `call_loop` does
                        // with this call, without leaving `exec`.
                        if !test {
                            let room = if self.waiting.len() == first { room } else { code.chunk.regs };
                            if let Some(next) = self.enter_sibling(me, s, regs, free, room) {
                                // (In the code of the group, which `clo` holds.)
                                called_here!();
                                code = next;
                                ip = code.chunk.ops.as_ptr();
                                continue;
                            }
                        }
                        tail!(Value::Func(clo.counted()), Some(s.i), s.args, s.argc, test);
                    }
                    Op::TailCallMethod { site, f, test } => {
                        let base = base!();
                        let (args, argc) = self.method_args(chunk!(), site, base, f + 1);
                        refresh!(base);
                        // SAFETY: a register of the frame, the only reference to it.
                        let callee = take(unsafe { &mut *regs.add(f as usize) });
                        tail!(callee, None, args, argc, test);
                    }
                    Op::Return { src, free } => {
                        // SAFETY: a register of the frame, the only reference to it.
                        let src = unsafe { &mut *regs.add(src as usize) };
                        if self.waiting.len() == first {
                            let value = take(src);
                            // SAFETY: the registers of the frame, with no reference to them.
                            unsafe { free_registers(regs, free as usize) };
                            return Exec::Return(value);
                        }
                        // The function that waits for the value goes on.
                        // SAFETY: more functions wait than when `exec`
                        // started; its frame is before this one, and the
                        // register of the result too (`Chunk::check`).
                        let w = unsafe { self.waited() };
                        unsafe {
                            regs = regs.sub(w.args as usize);
                            set(&mut *regs.add(w.dst as usize), take(src));
                            free_registers(regs.add(w.args as usize), free as usize);
                            clo.over();
                            code = &*w.code;
                        }
                        (clo, ip) = (w.clo, w.ip);
                    }
                }
            };
            if self.waiting.len() == first {
                // SAFETY: as for `Return`.
                unsafe { free_registers(regs, code.chunk.regs) };
                return Exec::Return(value);
            }
            // SAFETY: as for `Return`.
            let w = unsafe { self.waited() };
            unsafe {
                free_registers(regs, code.chunk.regs);
                clo.over();
                code = &*w.code;
                regs = regs.sub(w.args as usize);
            }
            (clo, ip) = (w.clo, w.ip);
            w!(w.dst, value);
        };
        // SAFETY: a frame of the stack.
        let base = unsafe { regs.offset_from(self.stack.as_ptr()) as usize };
        self.unwind(error, traced, (code, clo, base), called, first, span)
    }

    /// The function that waits last, which no longer does.
    ///
    /// # Safety
    /// There is one, and the reference is no longer used once another waits.
    #[inline(always)]
    unsafe fn waited<'a>(&mut self) -> &'a Waiting {
        debug_assert!(!self.waiting.is_empty());
        // SAFETY: what is above the length of the vector stays there until
        // something else is written.
        unsafe {
            let n = self.waiting.len() - 1;
            self.waiting.set_len(n);
            &*self.waiting.as_ptr().add(n)
        }
    }

    /// Where the running function was called: the function that waits for it
    /// knows it, or, for the one that `exec` was called for (`first` functions
    /// wait below it), `called` or else `span`.
    #[cold]
    #[inline(never)]
    fn place(&self, called: Option<&Span>, first: usize, span: Span) -> Span {
        match self.waiting.last() {
            Some(w) if self.waiting.len() > first => w.place(),
            _ => called.copied().unwrap_or(span),
        }
    }

    /// The running function (its code, its closure and its frame) stopped
    /// with the error `d` (`traced`: see `Exec::Error`), and so do the
    /// functions that wait for it, down to the one that `exec` was called for
    /// (`first` functions wait below it; `called`, `span`: see `place`).
    #[cold]
    #[inline(never)]
    fn unwind(
        &mut self,
        mut d: Box<Diagnostic>,
        mut traced: Option<Span>,
        (mut code, mut clo, mut base): (&FnCode, Running, usize),
        called: *const Span,
        first: usize,
        span: Span,
    ) -> Exec {
        while self.waiting.len() > first {
            d = self.call_failed(d, traced, clo.get().expect("a function"), member_of(clo, code), base, code.chunk.regs);
            // SAFETY: the function ends, `enter` or `tail` put it there.
            unsafe { clo.over() };
            let w = self.waiting.pop().expect("a function waits");
            // SAFETY: its closure is alive, and holds its code (see `Running`).
            code = unsafe { &*w.code };
            clo = w.clo;
            base -= w.args as usize;
            // SAFETY: null, or a place kept with the code that runs.
            traced = (!code.chunk.chooses(w.at().1)).then(|| self.place(unsafe { called.as_ref() }, first, span));
        }
        Exec::Error(d, traced, member_of(clo, code))
    }

    /// A function entered in `exec`, whose `regs` registers start at `base`,
    /// calls `next` last (see `Exec::Tail`): it runs in its place in `exec`,
    /// its arguments already there, or else what the call gives.
    #[allow(clippy::too_many_arguments)]
    #[inline(never)]
    fn tail_here(
        &mut self,
        next: Value,
        member: Option<u32>,
        base: usize,
        regs: usize,
        args: usize,
        argc: usize,
        span: Span,
        test: bool,
    ) -> Tail {
        match next {
            Value::Func(clo) if !test && self.steps_left != 0 && start(member_code(&clo, member).1, argc).is_some() => {
                let start = start(member_code(&clo, member).1, argc).expect("seen above");
                self.steps_left -= 1;
                for i in 0..argc {
                    self.stack.swap(base + i, args + i);
                }
                self.reset(base + argc, base + regs);
                self.ensure(base + member_code(&clo, member).1.chunk.regs);
                Tail::Runs(clo, start)
            }
            // (This one runs in another `exec`: a debugger watches, or the
            // call must give true or false.)
            Value::Func(_) if self.stack_too_deep() => {
                self.reset(base, base + regs);
                self.reset(args, args + argc);
                Tail::Error(too_deep(self.calls_now(), span))
            }
            next => {
                let mut test = test.then_some(span);
                let r = self.tail_chain(next, member, base, regs, args, argc, span, &mut test);
                let r = match test {
                    Some(at) => r.and_then(|v| truth(&v, at).map(Value::Bool)),
                    None => r,
                };
                match r {
                    Ok(v) => Tail::Value(v),
                    Err(d) => Tail::Error(d),
                }
            }
        }
    }

    /// The code of the function of the group of `me` called last at `s`,
    /// from the frame at `frame` (of `room` registers, those from `free` on
    /// hold no memory), when it runs in the frame at once: its arguments are
    /// then in place (see `Op::TailCallSibling`).
    /// Kept out of `exec`, whose frame on the machine's stack stays small.
    #[inline(never)]
    fn enter_sibling<'a>(
        &mut self,
        me: &'a Closure,
        s: &super::SiblingSite,
        frame: *mut Value,
        free: Reg,
        room: usize,
    ) -> Option<&'a FnCode> {
        let next = &me.siblings.as_ref().expect("a function of a group")[s.i as usize].code;
        if self.steps_left == 0 || s.argc as usize != next.arity || next.chunk.regs > room {
            return None;
        }
        self.steps_left -= 1;
        restart(frame, s.args, s.argc, free);
        Some(next)
    }

    /// Whether one more call may nest, whose registers go up to `len` on the
    /// stack: makes room for them, and for the function that will wait.
    #[inline(never)]
    fn may_call(&mut self, len: usize) -> bool {
        let (calls, values) = call_limits();
        let may = self.calls_now() < calls && self.stack.len() <= values;
        if may {
            self.stack.grow_to(len);
            if self.waiting.len() == self.waiting.capacity() {
                self.waiting.reserve(16);
            }
        }
        may
    }

    /// How many functions may wait in the room of `waiting`, within the limit of calls.
    #[inline(always)]
    fn may_wait(&self) -> usize {
        self.waiting.capacity().min(call_limits().0.saturating_sub(self.depth))
    }

    /// How many calls are in progress.
    #[inline(always)]
    pub fn calls_now(&self) -> usize {
        self.depth + self.waiting.len()
    }

    /// `Op::ForNext` over a channel: its next value goes in the register `dst`.
    /// Is there none any more?
    #[cold]
    #[inline(never)]
    fn channel_turn(&mut self, chunk: &Chunk, base: usize, pc: usize) -> Fallible<bool> {
        let (Op::ForNext { list, dst, .. } | Op::ForTurn { list, dst, .. }) = chunk.ops[pc] else { return Ok(true) };
        let value = crate::tasks::next_turn(self, &self.stack[base + list as usize], chunk.spans[pc].1)?;
        let over = value.is_none();
        if let Some(x) = value {
            self.stack[base + dst as usize] = x;
        }
        Ok(over)
    }

    /// A turn of a loop when no more calls are allowed, or a debugger
    /// watches: the error that stops it, if any.
    #[cold]
    #[inline(never)]
    fn last_turn(&mut self, span: Span) -> Fallible<()> {
        if self.debugger.is_some() {
            self.turn_hook(span);
            return Ok(());
        }
        // (The debugger's `print` runs without it: it always ends.)
        self.goes_on(span).unwrap_or_else(|| Err(crate::interp::endless_loop(span)))
    }

    /// A value built last (`Node(l v r)` in tail position), with its
    /// fields taken from the `argc` registers from `args`: what `call_loop`
    /// does with such a call (not counted as one), without going through it.
    #[inline(never)]
    fn built_last(&mut self, callee: &Value, args: usize, argc: usize, test: bool) -> Option<Value> {
        match callee {
            Value::Ctor(c) if c.quick == argc && !test => {
                let fields = Fields::take_from(&mut self.stack[args..args + argc]);
                Some(Value::Variant(Rc::new(Variant { ctor: c.clone(), fields })))
            }
            _ => None,
        }
    }

    /// `built_last` for the constructor that the name of the program
    /// `chunk.globals[g]` has as its value, when the instruction saw it
    /// already: built with it where it is kept, without a copy of it.
    #[inline(never)]
    fn built_global(&mut self, chunk: &Chunk, g: u32, args: usize, argc: usize) -> Option<Value> {
        let site = &chunk.globals[g as usize];
        if site.seen.get() != self.globals.stamp() {
            return None;
        }
        let seen = site.value.borrow();
        match &*seen {
            super::Seen::Plain(Value::Ctor(c)) if c.quick == argc => {
                let fields = Fields::take_from(&mut self.stack[args..args + argc]);
                Some(Value::Variant(Rc::new(Variant { ctor: c.clone(), fields })))
            }
            _ => None,
        }
    }

    /// The value of the name of the program `chunk.globals[g]` (E003 when it
    /// has none): the one the instruction saw last, while the names of the
    /// program did not change.
    #[inline(always)]
    fn global(&self, chunk: &Chunk, g: u32, at: usize) -> Fallible<Value> {
        let site = &chunk.globals[g as usize];
        if site.seen.get() == self.globals.stamp() {
            match &*site.value.borrow() {
                super::Seen::Plain(v) => return Ok(dup(v)),
                // The names of the program did not change: it is still alive.
                super::Seen::Func(f) => return Ok(Value::Func(f.upgrade().expect("a function of the program"))),
                super::Seen::Nothing => {}
            }
        }
        self.look_up(site, chunk.spans[at].0)
    }

    /// Whether the name of the program `chunk.globals[g]` has the function
    /// `clo` as its value (without a copy of it, when it was seen already).
    #[inline(always)]
    fn is_global(&self, chunk: &Chunk, g: u32, clo: Running) -> bool {
        let site = &chunk.globals[g as usize];
        if site.seen.get() != self.globals.stamp() {
            // Seen for the first time (a function that only calls itself
            // last reads its name here only): remembered for the next times.
            self.remember(site);
        }
        if site.seen.get() == self.globals.stamp() {
            return std::ptr::eq(site.func.get(), clo.0);
        }
        matches!(self.globals.get(&site.name), Some(Value::Func(f)) if std::ptr::eq(Rc::as_ptr(f), clo.0))
    }

    #[inline(never)]
    fn look_up(&self, site: &super::GlobalSite, span: Span) -> Fallible<Value> {
        match self.remember(site) {
            Some(v) => Ok(v.clone()),
            None => Err(self.unknown_name(site.name, &site.scope, span)),
        }
    }

    /// The value of the name of `site`, which the site keeps (see `Seen`)
    /// until the names of the program change.
    #[inline(never)]
    fn remember(&self, site: &super::GlobalSite) -> Option<&Value> {
        let v = self.globals.get(&site.name)?;
        let seen = match v {
            Value::Func(f) => Some(super::Seen::Func(Rc::downgrade(f))),
            // Not the values that may hold functions; but `None` or `Leaf`
            // (a value of a type whose fields hold no memory) is kept.
            Value::Variant(var) if var.fields.iter().all(is_plain) => Some(super::Seen::Plain(v.clone())),
            v if !is_container(v) => Some(super::Seen::Plain(v.clone())),
            _ => None,
        };
        site.func.set(match v {
            Value::Func(f) => Rc::as_ptr(f),
            _ => std::ptr::null(),
        });
        if let Some(seen) = seen {
            *site.value.borrow_mut() = seen;
            site.seen.set(self.globals.stamp());
        }
        Some(v)
    }

    /// Gives the names of the pattern `chunk.pats[pat]` the parts of the
    /// register `src` (the names take other slots than `src`): whether it matches.
    #[inline(never)]
    fn match_slots(&mut self, chunk: &Chunk, pat: u32, base: usize, src: Reg) -> bool {
        let p = &chunk.pats[pat as usize];
        if !may_match(p, &self.stack[base + src as usize]) {
            return false;
        }
        let v = take(&mut self.stack[base + src as usize]);
        let yes = match_pat(p, &v, &mut self.stack[base..], 0);
        self.stack[base + src as usize] = v;
        yes
    }

    /// A new closure of `chunk.lambdas[f]`, with the values it captures from
    /// the frame at `base`, in `dst`.
    #[inline(never)]
    fn closure(&mut self, chunk: &Chunk, f: u32, base: usize, dst: Reg, clo: Running) {
        let (def, code) = &chunk.lambdas[f as usize];
        let captured = self.captures(code, base, clo);
        let f = Closure { def: def.clone(), code: code.clone(), captured, siblings: None };
        set(&mut self.stack[base + dst as usize], Value::Func(Rc::new(f)));
    }

    /// `value.name` (`Op::Field`): the field, or else the function to call
    /// with the value, and the register of the argument.
    #[inline(never)]
    fn field_or_fn(
        &mut self,
        chunk: &Chunk,
        site: u32,
        base: usize,
        src: Reg,
        clo: Running,
        at: usize,
    ) -> Fallible<Result<Value, (Value, Reg)>> {
        let s = &chunk.fields[site as usize];
        let v = &self.stack[base + src as usize];
        if let Value::Record(r) = v {
            if let Some(i) = r.position(&s.key) {
                s.seen.keep(r, vec![i]);
                return Ok(Ok(r.at(i).clone()));
            }
        }
        if let Some(x) = field_of(v, &s.key) {
            return Ok(Ok(x));
        }
        // `xs.sum`: no field, so the function `sum`, if there is one.
        let f = match s.func {
            Callee::Global(g) => self.globals.get(&chunk.globals[g as usize].name).cloned(),
            func => Some(self.callee_value(func, base, clo)),
        };
        match f {
            Some(f) if f.is_callable() => {
                let v = v.clone();
                set(&mut self.stack[base + s.arg as usize], v);
                Ok(Err((f, s.arg)))
            }
            _ => Err(self.field(v, &s.key, chunk.spans[at].1).err().expect("no such field")),
        }
    }

    /// The record with the fields of `chunk.shapes[shape]` and the values
    /// from register `first` on, in `dst`.
    #[inline(never)]
    fn record(&mut self, chunk: &Chunk, shape: u32, base: usize, dst: Reg, first: Reg) {
        let shape = &chunk.shapes[shape as usize];
        let start = base + first as usize;
        let r = Record::taking(shape.clone(), &mut self.stack[start..start + shape.len()]);
        set(&mut self.stack[base + dst as usize], Value::Record(Rc::new(r)));
    }

    /// The fields of `site` of the record in the register `dst` take the
    /// values of their registers (`Op::RecordSets`).
    #[inline(never)]
    fn record_sets(&mut self, site: &super::UpdateSite, base: usize, dst: Reg) {
        let first = base + site.first as usize;
        if site.last {
            // `r` is read no more: the record may change in place.
            self.stack[base + site.from as usize] = Value::Unit;
        }
        let mut r = match take(&mut self.stack[base + dst as usize]) {
            Value::Record(r) => r,
            _ => unreachable!("a record being built"),
        };
        let fields = Rc::make_mut(&mut r);
        if let Some(at) = site.seen.get(fields) {
            // The same fields as last time: their positions are known.
            for (i, &p) in at.iter().enumerate() {
                fields.set_at(p, take(&mut self.stack[first + i]));
            }
        } else {
            for (i, key) in site.keys.iter().enumerate() {
                let v = take(&mut self.stack[first + i]);
                fields.set(key.clone(), v);
            }
            if let Some(at) = site.keys.iter().map(|k| fields.position(k)).collect() {
                site.seen.keep(fields, at);
            }
        }
        self.stack[base + dst as usize] = Value::Record(r);
    }

    /// `xs = set_at(xs i x)`, `xs = update_at(xs i f)` (`Op::Replace`), whose
    /// arguments are ready: whether it is done. Not when the call must be
    /// made as any other: it fails, another function has this name, a
    /// debugger watches, a limit is reached. An error is the one of the
    /// function given to `update_at`; `xs` keeps its value then.
    ///
    /// That function may call this again: what comes before and after its
    /// call is in functions of its own, which are not on the machine's stack
    /// while it runs.
    #[inline(never)]
    fn replace(&mut self, chunk: &Chunk, site: u32, base: usize, at: usize) -> Fallible<bool> {
        let s = &chunk.replaces[site as usize];
        if let Value::Dict(_) | Value::Set(_) = self.stack[base + s.args as usize] {
            return self.replace_key(chunk, s, base, at);
        }
        if s.argc != 3 {
            return Ok(false);
        }
        // What earlier code left in the registers that the call does not use
        // would count as another name of the list (`if xs == [] then ...`).
        // (The list has two names here: its own, and the argument.)
        let args = base + s.args as usize;
        if matches!(&self.stack[args], Value::List(l) if l.sharers() > 2) {
            // (The function of the call may be just before them.)
            let end = if let super::ReplaceFn::Global(_) = s.func { args } else { args - 1 };
            self.reset(base + s.unused as usize, end);
            self.reset(args + 3, base + chunk.regs);
        }
        let Some((list, i, calls)) = self.replaces(chunk, s, base, at)? else { return Ok(false) };
        if calls {
            // Everything stays in place while the function runs: it may read `xs`.
            let x = self.call_builtin_fast(&crate::builtins::UPDATED, args, 3, chunk.spans[at].0)?;
            self.replaced(s, base, list, i, x);
        } else {
            self.count_one();
            let x = take(&mut self.stack[args + 2]);
            self.reset(args, args + 2);
            self.replaced(s, base, list, i, x);
        }
        Ok(true)
    }

    /// The list and the position that the call after an `Op::Replace`
    /// changes, and whether it calls a function (`update_at`); `None` when
    /// the call must be made as any other (see `replace`).
    #[inline(never)]
    fn replaces(&mut self, chunk: &Chunk, s: &super::ReplaceSite, base: usize, at: usize) -> Fallible<Option<(List, usize, bool)>> {
        let f = match s.func {
            super::ReplaceFn::Global(g) => self.global(chunk, g, at)?,
            super::ReplaceFn::Reg(f) => self.stack[base + f as usize].clone(),
        };
        let Value::Builtin(b) = f else { return Ok(None) };
        let args = base + s.args as usize;
        let Some((i, calls)) = crate::builtins::replaces(b, &self.stack[args..args + 3]) else { return Ok(None) };
        // The same calls are counted and limited as in `call_builtin_fast`.
        let (depth, values) = call_limits();
        if self.no_shortcut() || self.calls_now() >= depth || self.stack.len() > values || self.stack_too_deep() {
            return Ok(None);
        }
        let Value::List(list) = &self.stack[args] else { return Ok(None) };
        Ok(Some((list.clone(), i, calls)))
    }

    /// Must the call after an `Op::Replace` be made as any other? A debugger
    /// watches it, or no more calls are allowed (`rythme profile` counts them
    /// at 0, with no limit).
    fn no_shortcut(&self) -> bool {
        self.watched || (self.steps_left < 2 && self.debugger.is_none())
    }

    /// One call fewer allowed, for the one that an `Op::Replace` does itself.
    fn count_one(&mut self) {
        self.steps_left = self.steps_left.saturating_sub(1);
    }

    /// `replace` for a dict or a set that is the value of a name of the
    /// program: `d = put(d key value)`, `d = update(d key first f)`...
    #[inline(never)]
    fn replace_key(&mut self, chunk: &Chunk, s: &super::ReplaceSite, base: usize, at: usize) -> Fallible<bool> {
        use crate::builtins::dicts::{key_change, KeyChange, UPDATED_KEY};
        let super::ReplaceName::Global(name) = s.name else { return Ok(false) };
        let f = match s.func {
            super::ReplaceFn::Global(g) => self.global(chunk, g, at)?,
            super::ReplaceFn::Reg(f) => self.stack[base + f as usize].clone(),
        };
        let Value::Builtin(b) = f else { return Ok(false) };
        let (args, argc) = (base + s.args as usize, s.argc as usize);
        // Another value now, for example after `d = put(d k f())`, where `f`
        // changes `d`: the call says what happens.
        let same = match (&self.stack[args], self.globals.part_mut(name)) {
            (Value::Dict(a), Some(Value::Dict(b))) | (Value::Set(a), Some(Value::Set(b))) => a.is_same(b),
            _ => false,
        };
        let (depth, values) = call_limits();
        if !same || self.no_shortcut() || self.calls_now() >= depth || self.stack.len() > values || self.stack_too_deep() {
            return Ok(false);
        }
        let Some(change) = key_change(b.name, &self.stack[args..args + argc]) else { return Ok(false) };
        let whole = self.stack[args].clone();
        let key = self.stack[args + 1].clone();
        let new = match change {
            // Everything stays in place while the function runs: it may read `d`.
            KeyChange::Call => Some(self.call_builtin_fast(&UPDATED_KEY, args, argc, chunk.spans[at].0)?),
            KeyChange::Set(i) => {
                self.count_one();
                Some(take(&mut self.stack[args + i]))
            }
            KeyChange::Add => {
                self.count_one();
                Some(Value::Unit)
            }
            KeyChange::Remove => {
                self.count_one();
                None
            }
        };
        self.reset(args, args + argc);
        self.key_replaced(name, whole, key, new);
        Ok(true)
    }

    /// The name gets `whole`, a dict or a set, with the value `new` for
    /// `key`, or without this key. It leaves its value first, as in `replaced`.
    #[inline(never)]
    fn key_replaced(&mut self, name: Sym, mut whole: Value, key: Value, new: Option<Value>) {
        if let Some(v) = self.globals.part_mut(name) {
            *v = Value::Unit;
        }
        if let Value::Dict(m) | Value::Set(m) = &mut whole {
            match new {
                Some(new) => m.set(key, new),
                None => m.unset(&key),
            }
        }
        if let Some(v) = self.globals.part_mut(name) {
            *v = whole;
        }
    }

    /// The name of `s` gets `list` with `x` at the position `i`. It leaves
    /// its list first, when it still has this one: what is left is `list`,
    /// alone if nothing else shares it.
    #[inline(never)]
    fn replaced(&mut self, s: &super::ReplaceSite, base: usize, list: List, i: usize, x: Value) {
        match s.name {
            super::ReplaceName::Local(slot) => {
                let slot = base + slot as usize;
                self.stack[slot] = Value::Unit;
                self.stack[slot] = Value::List(list.replace(i, x));
            }
            super::ReplaceName::Global(name) => match self.globals.take_list(name) {
                Some(old) => {
                    drop(old);
                    self.globals.put_back(name, list.replace(i, x));
                }
                None => drop(self.globals.insert(name, Value::List(list.replace(i, x)))),
            },
        }
    }

    /// The field `chunk.strs[key]` of the record at `dst` becomes the value at `src`.
    #[inline(never)]
    fn record_set(&mut self, chunk: &Chunk, key: u32, dst: usize, src: usize) {
        let v = self.stack[src].clone();
        if let Value::Record(r) = &mut self.stack[dst] {
            Rc::make_mut(r).set(chunk.strs[key as usize].clone(), v);
        }
    }

    /// Adds the piece of text `chunk.strs[k]` to the text being built at
    /// `dst`, or starts it with room for `cap` bytes (`Op::TextLit`).
    #[inline(never)]
    fn text_lit(&mut self, chunk: &Chunk, k: u32, cap: u32, dst: usize, span: Span) -> Fallible<()> {
        let piece = &chunk.strs[k as usize];
        if cap > 0 {
            set(&mut self.stack[dst], Value::Text(Text::with_room(piece, cap as usize)));
        } else if let Value::Text(t) = &mut self.stack[dst] {
            t.push_str(piece);
        }
        match &self.stack[dst] {
            Value::Text(t) if t.len() > MAX_TEXT => Err(too_big(false, span)),
            _ => Ok(()),
        }
    }

    /// Adds the value at `src`, shown, to the text being built at `dst` (`Op::TextVal`).
    #[inline(never)]
    fn text_piece(&mut self, dst: usize, src: usize, cap: u32, head: bool, span: Span) -> Fallible<()> {
        if cap > 0 {
            let t = match &self.stack[src] {
                // `"{acc}..."`: the rest is added after the text `acc`,
                // in the room it has when it can.
                Value::Text(t) if head => t.clone(),
                Value::Text(t) => Text::with_room(t, cap as usize),
                v => {
                    let mut s = String::with_capacity(cap as usize);
                    v.write_display(&mut s);
                    Text::from(s)
                }
            };
            set(&mut self.stack[dst], Value::Text(t));
        } else {
            let piece = self.stack[src].clone();
            if let Value::Text(t) = &mut self.stack[dst] {
                match &piece {
                    Value::Text(s) => t.push_str(s),
                    v => {
                        self.scratch.clear();
                        v.write_display(&mut self.scratch);
                        t.push_str(&self.scratch);
                    }
                }
            }
        }
        match &self.stack[dst] {
            Value::Text(t) if t.len() > MAX_TEXT => Err(too_big(false, span)),
            _ => Ok(()),
        }
    }

    /// Adds the elements of the list at `src` to the list being built at
    /// `dst` (`Op::ListSpread`); `spans`: the list, the spread item.
    #[inline(never)]
    fn list_spread(&mut self, dst: usize, src: usize, spans: (Span, Span)) -> Fallible<()> {
        let Value::List(l) = &self.stack[dst] else { unreachable!("a list being built") };
        let before = l.len();
        match &self.stack[src] {
            Value::List(more) if before + more.len() > MAX_LIST => Err(too_big(true, spans.0)),
            Value::List(more) => {
                let more = more.clone();
                if let Value::List(l) = &mut self.stack[dst] {
                    l.extend_mut(more.as_slice());
                }
                Ok(())
            }
            other => Err(spread_error(other, spans.1, true)),
        }
    }

    /// Adds the fields of the record at `src` to the record being built at `dst` (`Op::RecordSpread`).
    #[inline(never)]
    fn record_spread(&mut self, dst: usize, src: usize, first: bool, span: Span) -> Fallible<()> {
        match &self.stack[src] {
            // `{..r, ...}`: a copy of `r` to start with, which shares its names.
            Value::Record(from) if first => {
                let from = Value::Record(from.clone());
                set(&mut self.stack[dst], from);
            }
            Value::Record(from) => {
                let from = from.clone();
                if let Value::Record(r) = &mut self.stack[dst] {
                    let r = Rc::make_mut(r);
                    for (k, v) in from.iter() {
                        r.set(k.clone(), v.clone());
                    }
                }
            }
            other => return Err(spread_error(other, span, false)),
        }
        Ok(())
    }

    /// The local functions of `chunk.groups[g]`, made in their slots (`Op::Group`).
    #[inline(never)]
    fn group(&mut self, chunk: &Chunk, g: u32, base: usize, clo: Running) {
        let site = &chunk.groups[g as usize];
        // They all capture the same values.
        let captured = self.captures(&site.group[0].code, base, clo);
        for &(slot, i) in &site.slots {
            let s = &site.group[i as usize];
            let f = Closure { def: s.def.clone(), code: s.code.clone(), captured: captured.clone(), siblings: Some(site.group.clone()) };
            set(&mut self.stack[base + slot as usize], Value::Func(Rc::new(f)));
        }
    }

    /// The values a new closure of `code` captures from the frame at `base`.
    fn captures(&self, code: &FnCode, base: usize, clo: Running) -> Vec<Value> {
        code.captures
            .iter()
            .map(|c| match *c {
                crate::compile::Capture::Local(slot) => self.stack[base + slot as usize].clone(),
                crate::compile::Capture::Captured(i) => clo.get().expect("a closure").captured[i as usize].clone(),
                crate::compile::Capture::Sibling(i) => sibling(clo, i),
            })
            .collect()
    }

    /// The function a local name or a captured value holds (see `Callee`).
    fn callee_value(&self, func: Callee, base: usize, clo: Running) -> Value {
        match func {
            Callee::Local(slot) => self.stack[base + slot as usize].clone(),
            Callee::Captured(i) => clo.get().expect("a closure").captured[i as usize].clone(),
            Callee::Sibling(i) => sibling(clo, i),
            Callee::Global(_) => unreachable!("looked up by the caller"),
        }
    }

    /// The function of `recv.name(...)`, whose receiver is in `f + 1`: its
    /// field `name`, or else the function `name` (`Op::MethodFn`).
    #[inline(never)]
    fn method_fn(&self, chunk: &Chunk, site: u32, base: usize, f: Reg, clo: Running, at: usize) -> Fallible<Value> {
        let site = &chunk.methods[site as usize];
        let field = match &self.stack[base + f as usize + 1] {
            Value::Record(r) => r.get(&site.key).cloned(),
            _ => None,
        };
        Ok(match (field, site.func) {
            (Some(func), _) => func,
            (None, Callee::Global(g)) => {
                let global = &chunk.globals[g as usize];
                match self.globals.get(&global.name) {
                    Some(func) => func.clone(),
                    None => return Err(self.no_method(site.name, &global.scope, chunk.spans[at].1)),
                }
            }
            (None, func) => self.callee_value(func, base, clo),
        })
    }

    /// The arguments of a method call whose receiver is in the register
    /// `recv` of the frame at `base`: after it when the receiver has a field
    /// of the name, else from it on.
    #[inline(never)]
    fn method_args(&mut self, chunk: &Chunk, site: u32, base: usize, recv: Reg) -> (Reg, u32) {
        let site = &chunk.methods[site as usize];
        let v = &mut self.stack[base + recv as usize];
        let field = matches!(v, Value::Record(r) if r.get(&site.key).is_some());
        if field {
            set(v, Value::Unit);
            (recv + 1, site.argc)
        } else {
            (recv, site.argc + 1)
        }
    }

    /// `value.name(...)` when there is no function `name`.
    #[cold]
    #[inline(never)]
    fn no_method(&self, name: crate::symbol::Sym, scope: &crate::compile::Scope, span: Span) -> Box<Diagnostic> {
        let mut d = *self.unknown_name(name, scope, span);
        crate::hints::no_method(&mut d, name);
        d.boxed()
    }

    /// The stack of the machine is used beyond its budget.
    #[inline(always)]
    pub fn stack_too_deep(&self) -> bool {
        stack_position().abs_diff(self.stack_base) > STACK_BUDGET.load(std::sync::atomic::Ordering::Relaxed)
    }
}

/// How many calls may nest, and how many values their frames may hold
/// (`limits`, found when the budget or the depth is set).
#[inline(always)]
fn call_limits() -> (usize, usize) {
    (CALLS.load(std::sync::atomic::Ordering::Relaxed), VALUES.load(std::sync::atomic::Ordering::Relaxed))
}

static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new((4 << 20) / CALL_COST);
static VALUES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new((4 << 20) / VALUE_COST);

/// What a value counts for in the budget of stack: its size in Rythme 1.0,
/// so that the limits of nested calls stay the same with smaller values.
const VALUE_COST: usize = 24;

/// Sets the limits of `call_limits` for a budget of stack and a maximum depth
/// (`interp::set_stack_budget`, `interp::set_max_depth`).
pub fn set_limits(budget: usize, depth: usize) {
    CALLS.store(depth.min(budget / CALL_COST), std::sync::atomic::Ordering::Relaxed);
    VALUES.store(budget / VALUE_COST, std::sync::atomic::Ordering::Relaxed);
}

/// The instruction where a call of `code` with `argc` arguments starts; none
/// when it cannot have that many.
#[inline(always)]
fn start(code: &FnCode, argc: usize) -> Option<super::Pc> {
    if argc == code.arity {
        Some(0)
    } else {
        missing(code, argc)
    }
}

/// `start` of a call that gives fewer arguments, or too many.
#[cold]
#[inline(never)]
fn missing(code: &FnCode, argc: usize) -> Option<super::Pc> {
    code.entry(argc)
}

/// The function number `i` of the group of the closure `clo`, as a closure
/// of its own, which captures the same values.
#[inline(never)]
fn sibling(clo: Running, i: u32) -> Value {
    let clo = clo.get().expect("a function of a group");
    let group = clo.siblings.as_ref().expect("a function of a group");
    let s = &group[i as usize];
    Value::Func(Rc::new(Closure {
        def: s.def.clone(),
        code: s.code.clone(),
        captured: clo.captured.clone(),
        siblings: Some(group.clone()),
    }))
}

/// The running function, whose registers start at `frame`, calls itself in
/// tail position with the `argc` arguments in the registers from `args` on:
/// they take the place of its parameters (`args` is above them), and its
/// other registers are freed (those from `free` on hold no memory).
#[inline(always)]
fn restart(frame: *mut Value, args: Reg, argc: u32, free: Reg) {
    for i in 0..argc as usize {
        // SAFETY: registers of the frame (`Chunk::check`), distinct since
        // `args >= argc`; the references end at once.
        let (param, arg) = unsafe { (&mut *frame.add(i), &mut *frame.add(args as usize + i)) };
        set(param, take(arg));
    }
    if free > argc {
        // SAFETY: registers of the frame, with no reference to them.
        unsafe { free_registers(frame.add(argc as usize), (free - argc) as usize) };
    }
}

/// Frees the values of `n` registers from `first` on.
///
/// # Safety
/// They are registers of a frame, with no reference to them.
#[inline(always)]
unsafe fn free_registers(first: *mut Value, n: usize) {
    for i in 0..n {
        // SAFETY: said by the caller.
        let v = unsafe { &mut *first.add(i) };
        if !is_plain(v) {
            *v = Value::Unit;
        }
    }
}

/// A comparison of any two values, true or false.
#[inline(never)]
fn compare(op: BinOp, a: &Value, b: &Value, span: Span) -> Fallible<bool> {
    match binop(op, a, b, span)? {
        Value::Bool(b) => Ok(b),
        other => Err(condition_error(&other, span)),
    }
}
