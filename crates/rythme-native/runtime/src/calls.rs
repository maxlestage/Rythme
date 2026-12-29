//! The functions used as values: from the machine code to `rythme` and back,
//! and the calls that `rythme` makes of a function of the program (the key of
//! `sort_by`, what `find` asks...).
//!
//! For `rythme`, a function of the program is a small function of its own,
//! `fn name(a b) = #machine(row a b)`, where `#machine` runs the machine code.
//! The number `row` is the address of the function, which must live as long:
//! those that a call receives live until it ends, and those that a function of
//! the program gives back to it are kept until then (`Call::kept`).

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use rythme::ast::{Clause, Expr, ExprKind, FnDef, PatKind, Pattern, TypeExpr, TypeKind};
use rythme::builtins::Builtin;
use rythme::compile::FnCode;
use rythme::diagnostic::{Diagnostic, Fallible};
use rythme::interp::Interp;
use rythme::source::Span;
use rythme::symbol::Sym;
use rythme::value::{Closure, Rule, Value};

use crate::bridge::Bridge;
use crate::{abi, failure, image, landing, list, object, state, trace, with_interp, Here, Raw, CALLS, NONE};

/// A call of `rythme` in progress.
struct Call {
    here: Here,
    /// What it received.
    bridge: *const Bridge<'static>,
    /// The values given back to it that hold functions.
    kept: Vec<Raw>,
    /// It is the start of a task, called there: nothing below is its business.
    root: Option<Span>,
    /// It goes on after an error of a function of the program.
    goes_on: bool,
}

/// How `rythme` sees a function of the program.
type Form = (Rc<FnDef>, Rc<FnCode>);

thread_local! {
    static CALLS_NOW: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
    static MACHINE: Cell<*mut Interp> = const { Cell::new(std::ptr::null_mut()) };
    /// The lowest address of the stack for the calls of the program.
    static LOWEST: Cell<usize> = const { Cell::new(0) };
    /// Where it starts.
    static HIGHEST: Cell<usize> = const { Cell::new(0) };
    static FORMS: OnceCell<Vec<OnceCell<Form>>> = const { OnceCell::new() };
}

/// Some address of the stack, near the top.
#[inline(never)]
fn near() -> usize {
    let here = 0u8;
    std::ptr::from_ref(std::hint::black_box(&here)) as usize
}

/// This thread has this much stack, where `kept` is not for the nested calls.
pub fn limit(stack: usize, kept: usize) {
    // (Without calls that may nest, they all have their place.)
    let nested = state().info.frame > 0;
    LOWEST.set(if nested { (near() + kept).saturating_sub(stack) } else { 0 });
    HIGHEST.set(near());
}

/// Where the stack starts, for the machine of `rythme`.
pub fn highest() -> usize {
    HIGHEST.get()
}

/// Runs `f`, which may call functions of the program, for the machine code at
/// `here`. Also gives the values to forget once its answer is translated.
pub fn during<T>(here: Here, bridge: &Bridge, f: impl FnOnce() -> T) -> (T, Vec<Raw>) {
    // (The lifetime is only forgotten until the end of this function.)
    let bridge = std::ptr::from_ref(bridge).cast();
    enter(here, bridge, false, f)
}

/// The same, for one that goes on after an error of a function of the program.
pub fn during_all<T>(here: Here, bridge: &Bridge, f: impl FnOnce() -> T) -> (T, Vec<Raw>) {
    let bridge = std::ptr::from_ref(bridge).cast();
    failure::catching(|| enter(here, bridge, true, f))
}

/// The same without `rythme`: only the places of the calls are for it.
pub fn inside<T>(here: Here, f: impl FnOnce() -> T) -> T {
    enter(here, std::ptr::null(), false, f).0
}

/// Between two calls of `inside`: what stops here is not in one of them.
pub fn outside<T>(f: impl FnOnce() -> T) -> T {
    let call = CALLS_NOW.with(|c| c.borrow_mut().pop()).expect("a call in progress");
    struct Back(Option<Call>);
    impl Drop for Back {
        fn drop(&mut self) {
            CALLS_NOW.with(|c| c.borrow_mut().extend(self.0.take()));
        }
    }
    let _back = Back(Some(call));
    f()
}

fn enter<T>(here: Here, bridge: *const Bridge<'static>, goes_on: bool, f: impl FnOnce() -> T) -> (T, Vec<Raw>) {
    /// When `f` does not return: what the machine code held there is freed.
    struct Stopped;
    impl Drop for Stopped {
        fn drop(&mut self) {
            let call = CALLS_NOW.with(|c| c.borrow_mut().pop()).expect("this call");
            call.kept.into_iter().for_each(list::forget);
            failure::free(call.here);
        }
    }
    CALLS_NOW.with(|c| c.borrow_mut().push(Call { here, bridge, kept: Vec::new(), root: None, goes_on }));
    let stopped = Stopped;
    let r = f();
    std::mem::forget(stopped);
    (r, CALLS_NOW.with(|c| c.borrow_mut().pop()).expect("this call").kept)
}

/// Runs the code of a task, that `it` called at `span`.
pub fn root<T>(it: &mut Interp, span: Span, f: impl FnOnce() -> T) -> T {
    let here = Here { site: NONE, fp: 0, kept: NONE };
    CALLS_NOW.with(|c| c.borrow_mut().push(Call { here, bridge: std::ptr::null(), kept: Vec::new(), root: Some(span), goes_on: false }));
    let r = lend(it, f);
    CALLS_NOW.with(|c| c.borrow_mut().pop());
    r
}

/// Runs `f`, for which this machine of `rythme` is the one of the program.
pub fn lend<T>(it: &mut Interp, f: impl FnOnce() -> T) -> T {
    let before = MACHINE.replace(it);
    let r = f();
    MACHINE.set(before);
    r
}

/// What the call in progress received.
pub fn under<'a>() -> Option<&'a Bridge<'a>> {
    let last = CALLS_NOW.with(|c| c.borrow().last().map(|c| c.bridge));
    // SAFETY: `during` holds this `Bridge` until its call ends, after every
    // function that this call makes; nothing changes it before.
    last.filter(|b| !b.is_null()).map(|b| unsafe { &*b.cast() })
}

/// Where the machine code called `rythme`, the last call first; or where a
/// task was called.
pub fn places() -> Vec<Result<Here, Span>> {
    CALLS_NOW.with(|c| c.borrow().iter().rev().map(|c| c.root.map_or(Ok(c.here), Err)).collect())
}

/// The error of a task called at `span`, when no more calls may nest.
pub fn too_deep(span: Span) -> Box<Diagnostic> {
    let last = places().into_iter().find_map(Result::ok);
    rythme::interp::too_deep(last.map_or(0, |here| trace(here).nested), span)
}

/// Gives the machine of `rythme` that calls a function of the program now.
pub fn with_machine<T>(f: impl FnOnce(Option<&mut Interp>) -> T) -> T {
    let now = MACHINE.replace(std::ptr::null_mut());
    // SAFETY: `machine` lends it until the machine code returns, and does not
    // use it before; it is taken from `MACHINE` while it is used here.
    let r = f(unsafe { now.as_mut() });
    MACHINE.set(now);
    r
}

/// A function of the program to call with some number of arguments.
pub struct Machine {
    row: i64,
    code: usize,
    back: landing::Back,
    /// How many calls may still nest.
    left: i64,
}

impl Machine {
    /// None when it is not one, or takes another number of arguments. The
    /// function must live as long.
    #[inline(never)]
    pub fn new(f: Raw, n: usize, here: Here) -> Option<Machine> {
        let machine = Machine::find(f, n)?;
        if machine.is_too_deep() {
            crate::rythme_too_deep(here.site.into(), here.fp, here.kept.into());
        }
        Some(machine)
    }

    /// The same: [`Machine::is_too_deep`] says whether it may be called.
    pub fn find(f: Raw, n: usize) -> Option<Machine> {
        let (number, info) = (list::of(f), &state().info);
        if number == abi::LANGUAGE || n >= info.width as usize {
            return None;
        }
        // SAFETY: the compiler writes, for each function and each number of
        // arguments that it takes, the code that receives this many values.
        let (code, back) = unsafe {
            let code = *image().entries.add(2 * (number as usize * info.width as usize + n));
            (code, std::mem::transmute::<usize, landing::Back>(*image().backs.add(n)))
        };
        let left = near().saturating_sub(LOWEST.get()) / (info.frame as usize).max(1);
        (code != 0).then_some(Machine { row: f.bits, code, back, left: (left as i64).min(CALLS) })
    }

    pub fn is_too_deep(&self) -> bool {
        self.left == 0
    }

    /// Takes over the arguments, as many as `new` was told.
    #[inline(always)]
    pub fn call(&self, args: &[Raw]) -> Raw {
        if failure::inside() {
            return self.call_in_task(args).unwrap_or_else(|| failure::go_on());
        }
        let mut out = Raw { kind: abi::UNIT, bits: 0 };
        // (The code takes over the function too.)
        list::dup(list::function_at(self.row));
        (self.back)(&mut out, self.code, self.row, args.as_ptr(), self.left);
        out
    }

    /// The same; `None` when an error stopped it: `failure::go_on` comes next.
    pub fn try_call(&self, args: &[Raw]) -> Option<Raw> {
        if failure::inside() {
            return self.call_in_task(args);
        }
        Some(self.call(args))
    }

    #[inline(never)]
    fn call_in_task(&self, args: &[Raw]) -> Option<Raw> {
        let mut out = Raw { kind: abi::UNIT, bits: 0 };
        list::dup(list::function_at(self.row));
        if landing::call(self.back, &mut out, self.code, self.row, args.as_ptr(), self.left) {
            return Some(out);
        }
        failure::landed();
        None
    }
}

/// The text of a value, as `print` writes it.
pub fn display(r: Raw) -> String {
    crate::seen(r).display()
}

/// `#machine(row a b)`.
fn machine(it: &mut Interp, args: &[Value], _: Span) -> Fallible<Value> {
    let (Value::Int(bits), args) = args.split_first().expect("a function") else { unreachable!("the address of a function") };
    let absent = absent();
    // (Those that the call does not give.)
    let args = &args[..args.iter().position(|a| a.equals(&absent)).unwrap_or(args.len())];
    let f = list::dup(list::function_at(*bits));
    let here = CALLS_NOW.with(|c| c.borrow().last().map(|c| c.here)).expect("a call in progress");
    let machine = Machine::find(f, args.len()).expect("a function that takes these arguments");
    if machine.is_too_deep() {
        list::forget(f);
        return Err(outside(|| rythme::interp::too_deep(trace(here).nested, here.span())));
    }
    let before = MACHINE.replace(it);
    let given: Vec<Raw> = args.iter().map(|v| Bridge::now().raw(v.clone())).collect();
    let out = machine.try_call(&given);
    list::forget(f);
    let Some(out) = out else {
        MACHINE.set(before);
        let goes_on = CALLS_NOW.with(|c| c.borrow().last().is_some_and(|c| c.goes_on));
        return Err(if goes_on { failure::taken() } else { failure::told() });
    };
    let mut bridge = Bridge::now();
    let v = bridge.value(out);
    if bridge.functions {
        CALLS_NOW.with(|c| c.borrow_mut().last_mut().expect("a call in progress").kept.push(out));
    } else {
        list::forget(out);
    }
    MACHINE.set(before);
    Ok(v)
}

static NATIVE: Builtin = Builtin { name: "#machine", func: machine, min: 1, max: usize::MAX, ..rythme::builtins::BUILTINS[0] };

fn absent() -> Value {
    Value::Symbol(Sym::new("#absent"))
}

/// The function as `rythme` sees it.
pub fn value(f: Raw) -> Value {
    let number = list::of(f);
    if number == abi::LANGUAGE {
        let x = list::elements(f)[0];
        return crate::value(x.kind, x.bits);
    }
    let info = &state().info;
    let (def, code) = FORMS.with(|forms| {
        let forms = forms.get_or_init(|| info.callables.iter().map(|_| OnceCell::new()).collect());
        let at = number as usize - 1;
        forms[at].get_or_init(|| form(&info.callables[at])).clone()
    });
    Value::Func(Rc::new(Closure { def, code, captured: vec![Value::Int(f.bits), Value::Int(number)], siblings: None }))
}

/// The condition of a type, written there, that this function checks.
pub fn rule(f: Raw, at: Span) -> Rule {
    let def = shown(&state().info.callables[list::of(f) as usize - 1], at);
    Rule { def: Rc::new(def), check: value(f) }
}

/// `fn(row) = fn name(a b) = #machine(row a b)`, called once.
fn form(c: &abi::Callable) -> Form {
    let at = crate::span(c.at);
    let e = |kind| Expr::new(kind, at);
    let var = |name: &str| e(ExprKind::Var(Sym::new(name)));
    let bind = |name: &str| Pattern::new(PatKind::Bind(Sym::new(name)), at);
    let (min, max) = c.arities();
    let names: Vec<String> = (0..max).map(|i| format!("#p{i}")).collect();
    let args = std::iter::once("#row").chain(names.iter().map(String::as_str)).map(var).collect();
    let clause = |params, defaults, body| Clause { params, defaults, guard: None, body, span: at, ret: None };
    let inner = clause(
        names.iter().map(|n| bind(n)).collect(),
        (min..max).map(|_| var("#absent")).collect(),
        e(ExprKind::Call(Box::new(var("#machine")), args)),
    );
    let function = |name: Option<Sym>, c: Clause| {
        let def = FnDef { name, arity: c.params.len(), clauses: vec![Rc::new(c)], doc: None, span: at, is_async: false };
        e(ExprKind::Lambda(Rc::new(def)))
    };
    let inner = function((!c.name.is_empty()).then(|| Sym::new(&c.name)), inner);
    let outer = function(None, clause(vec![bind("#row")], Vec::new(), inner));
    let f = with_interp(|it| {
        it.globals.insert(Sym::new("#machine"), Value::Builtin(&NATIVE));
        it.globals.insert(Sym::new("#absent"), absent());
        let outer = it.eval_top(&outer)?;
        it.call(outer, vec![Value::Int(0)], at)
    });
    match f {
        Ok(Value::Func(f)) => (Rc::new(shown(c, at)), f.code.clone()),
        _ => unreachable!("a function"),
    }
}

/// Its definition, for the errors: only its name and its parameters.
fn shown(c: &abi::Callable, at: Span) -> FnDef {
    let named = |t: &String| Rc::new(TypeExpr { kind: TypeKind::Var(Sym::new(t)), span: at });
    let clause = Clause {
        params: c.params.iter().map(|p| Pattern::new(PatKind::Bind(Sym::new(p)), at)).collect(),
        defaults: c.defaults.iter().map(|d| Expr::new(ExprKind::Unit, crate::span(*d))).collect(),
        guard: None,
        body: Expr::new(ExprKind::Unit, at),
        span: at,
        ret: (!c.ret.is_empty()).then(|| named(&c.ret)),
    };
    let name = (!c.name.is_empty()).then(|| Sym::new(&c.name));
    FnDef { name, arity: c.params.len(), clauses: vec![Rc::new(clause)], doc: None, span: at, is_async: false }
}

/// The function for the machine code, which owns it.
pub fn raw(v: Value) -> Raw {
    if let Value::Func(f) = &v {
        if let Some(bits) = ours(f) {
            return list::dup(list::function_at(bits));
        }
    }
    list::function(abi::LANGUAGE, std::iter::once(object(v)))
}

/// The address of the function, when it is one that `value` made.
pub fn ours(f: &Closure) -> Option<i64> {
    let [Value::Int(bits), Value::Int(number)] = f.captured[..] else { return None };
    let known = |forms: &Vec<OnceCell<Form>>| forms.get(number as usize - 1)?.get().map(|(def, _)| Rc::ptr_eq(def, &f.def));
    FORMS.with(|forms| forms.get().and_then(known)).filter(|yes| *yes).map(|_| bits)
}
