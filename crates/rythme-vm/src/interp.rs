//! The interpreter: the values of the names of the program, the calls of
//! functions, and what the tools need (tests, the debugger). Expressions run
//! as the instructions of the virtual machine (`vm`), once `compile` has
//! turned their local names into numbered slots of the frames of the value
//! stack.
//!
//! Calls in tail position (the last thing a function does) do not grow the
//! stack, so recursive functions can loop millions of times.

use std::collections::HashMap;
use std::rc::Rc;

use crate::ast::*;
use crate::bigint::BigInt;
use crate::builtins::{Builtin, Outside as Kind, BUILTINS};
use crate::compile::{self, Pat, Scope};
use crate::diagnostic::{Diagnostic, Fallible};
use crate::kinds::{self, Held};
use crate::source::Span;
use crate::suggest;
use crate::symbol::{Sym, SymMap};
use crate::value::*;
use crate::whole;

#[derive(Clone)]
pub struct TestCase {
    pub name: Rc<str>,
    pub body: Rc<Expr>,
    pub span: Span,
    /// How the names of its file are stored.
    pub names: compile::Names,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Run,
    /// Load definitions, skip top-level expressions, collect tests.
    Test,
    Repl,
}

/// What `?`, `unwrap`... see in a value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wrap {
    Some,
    None,
    Ok,
    Err,
    Other,
}

const MAX_RANGE: i64 = 50_000_000;

/// The longest list (in elements) and text (in bytes) a program may build.
/// Beyond, the computer would run out of memory, and Rythme would stop
/// without a word; these limits stop a list or a text that grows without end.
pub const MAX_LIST: usize = 50_000_000;
pub const MAX_TEXT: usize = 100_000_000;

/// A list (or a text) would be longer than `MAX_LIST` (`MAX_TEXT`).
#[inline(never)]
pub fn too_big(list: bool, span: Span) -> Box<Diagnostic> {
    let msg = if list {
        t!("this list would be too large (more than {MAX_LIST} elements)", "cette liste serait trop grande (plus de {MAX_LIST} éléments)")
    } else {
        let mb = MAX_TEXT / 1_000_000;
        t!("this text would be too large (more than {mb} MB)", "ce texte serait trop grand (plus de {mb} Mo)")
    };
    Diagnostic::error("E023", msg)
        .at(span)
        .help(t!(
            "does it grow in a function that calls itself? Check that the function always reaches a case where it stops",
            "grandit-il dans une fonction qui s'appelle elle-même ? Vérifiez que la fonction atteint toujours un cas où elle s'arrête"
        ))
        .boxed()
}

/// How many bytes of stack the interpreter may use for nested calls. The
/// `rythme` command runs on a thread with a large stack and raises it. The
/// calls between functions of the program do not use the stack of the
/// machine: the budget allows one nested call per KB, with their values
/// (see `vm::run`), and only the calls made by built-in functions (`map`...)
/// are measured on the stack.
pub static STACK_BUDGET: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(4 << 20);

/// The budget of stack set by `set_stack_budget` (the workers of tasks get as much).
pub fn stack_budget() -> usize {
    STACK_BUDGET.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_stack_budget(bytes: usize) {
    STACK_BUDGET.store(bytes, std::sync::atomic::Ordering::Relaxed);
    crate::vm::run::set_limits(bytes, MAX_DEPTH.load(std::sync::atomic::Ordering::Relaxed));
}

/// Maximum number of nested calls, for hosts whose stack cannot be measured
/// (WebAssembly in a browser).
pub static MAX_DEPTH: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

pub fn set_max_depth(depth: usize) {
    MAX_DEPTH.store(depth, std::sync::atomic::Ordering::Relaxed);
    crate::vm::run::set_limits(STACK_BUDGET.load(std::sync::atomic::Ordering::Relaxed), depth);
}

/// Approximate address of the top of the stack.
#[inline(always)]
pub fn stack_position() -> usize {
    if cfg!(miri) {
        // The addresses that Miri gives say nothing of the depth.
        return 0;
    }
    let marker = 0u8;
    std::hint::black_box(&marker) as *const u8 as usize
}

/// The names of the program and their values: a map (`SymMap`) to read,
/// changed through `insert`, which notes each change with a new stamp, so
/// that an instruction that reads a name can keep its value until the next
/// change (see `vm::GlobalSite`).
pub struct Globals {
    map: SymMap<Value>,
    stamp: u64,
}

/// A number never given before, for `Globals::stamp`.
fn new_stamp() -> u64 {
    static STAMPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    STAMPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Globals {
    /// Gives `name` the value `v`, and returns the value it had.
    pub fn insert(&mut self, name: Sym, v: Value) -> Option<Value> {
        self.stamp = new_stamp();
        self.map.insert(name, v)
    }

    /// Takes the list `name` has as its value, to change it and give it
    /// back at once with `put_back`: an instruction never keeps a list (see
    /// `run::remember`), so the stamp stays.
    pub fn take_list(&mut self, name: Sym) -> Option<List> {
        match self.map.get_mut(&name) {
            Some(v @ Value::List(_)) => match std::mem::replace(v, Value::Unit) {
                Value::List(l) => Some(l),
                _ => unreachable!(),
            },
            _ => None,
        }
    }

    /// Gives back a list to the name `take_list` took it from.
    pub fn put_back(&mut self, name: Sym, l: List) {
        if let Some(v) = self.map.get_mut(&name) {
            *v = Value::List(l);
        }
    }

    /// The value of `name`, to change a part of it: a list, a record or a
    /// dict, which an instruction never keeps, so the stamp stays.
    pub fn container_mut(&mut self, name: Sym) -> Option<&mut Value> {
        self.map.get_mut(&name).filter(|v| matches!(v, Value::List(_) | Value::Record(_) | Value::Dict(_)))
    }

    /// Where the value of `name` is, to give back what `container_mut` gave.
    pub fn part_mut(&mut self, name: Sym) -> Option<&mut Value> {
        self.map.get_mut(&name)
    }

    /// Takes the value of `name` away: it has none yet.
    pub fn remove(&mut self, name: Sym) {
        self.stamp = new_stamp();
        self.map.remove(&name);
    }

    /// Different after every change (and for every map).
    #[inline(always)]
    pub fn stamp(&self) -> u64 {
        self.stamp
    }
}

impl Clone for Globals {
    fn clone(&self) -> Globals {
        Globals { map: self.map.clone(), stamp: new_stamp() }
    }
}

impl Default for Globals {
    fn default() -> Globals {
        Globals { map: SymMap::default(), stamp: new_stamp() }
    }
}

impl std::ops::Deref for Globals {
    type Target = SymMap<Value>;

    fn deref(&self) -> &SymMap<Value> {
        &self.map
    }
}

impl IntoIterator for Globals {
    type Item = (Sym, Value);
    type IntoIter = std::collections::hash_map::IntoIter<Sym, Value>;

    fn into_iter(self) -> Self::IntoIter {
        self.map.into_iter()
    }
}

/// What the code that runs at the top level uses of the outside.
#[derive(Default)]
struct Outside {
    /// Something wants to know it.
    watched: bool,
    /// Nothing of it may be used.
    alone: bool,
    used: bool,
}

/// A definition of the top level, `name = value`.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub struct Made {
    /// Its place among those of the program, in the order they ran.
    pub order: usize,
    /// The names of the program its code uses.
    pub names: Vec<Sym>,
    /// A function written there: making it runs nothing.
    function: bool,
    /// Making it used nothing of the outside.
    alone: bool,
    /// Does nothing change the names it uses (found when a task needs it)?
    fixed: std::cell::Cell<Option<bool>>,
}

pub struct Interp {
    pub globals: Globals,
    pub types: HashMap<Sym, Vec<Rc<CtorInfo>>>,
    pub tests: Vec<TestCase>,
    pub script_args: Vec<String>,
    /// Run for a tool that must not touch the computer (`--sandbox`): no
    /// files, folders or environment variables (see `builtins::system::in_browser`).
    pub sandboxed: bool,
    /// Where the values of `check_all` and `sample` come from (`rythme test --seed N`).
    pub property_seed: u64,
    /// How the top-level names of the file being run are stored (see
    /// `compile::Names`); set by the driver before running each file.
    pub names: compile::Names,
    /// How many calls are in progress, besides those of `waiting` (see `call_depth`).
    pub depth: usize,
    pub stack_base: usize,
    /// The registers of the running functions, one frame after the other:
    /// their arguments, local names and temporary values.
    pub stack: crate::vm::Stack,
    /// The functions that wait for the result of a call (see `vm::run`).
    pub waiting: Vec<crate::vm::run::Waiting>,
    /// The stack of the functions that a builtin calls, kept between calls.
    spare: crate::vm::Stack,
    /// A `?` ended a top-level expression (an error, but not one of the program
    /// that the debugger stops on).
    pub question_at_top: bool,
    /// Room to show values in texts (`"{x}"`), kept between uses.
    pub scratch: String,
    /// Top-level names of the running file that are not defined yet.
    pending: SymMap<Span>,
    /// Those that `name = value` gave a value to: a block of the top level
    /// changes them (in the interactive mode, those of the earlier lines too).
    pub values: SymMap<()>,
    /// The same for every file run so far.
    pub bound: SymMap<()>,
    /// The names of the top level that get a new value somewhere in the
    /// program, and how the other ones were made (see `tasks`).
    changed: SymMap<()>,
    made: SymMap<Rc<Made>>,
    /// Calls that may still be made (see `set_step_limit`). A debugger keeps
    /// it at 0, so that each call goes through `call_hook`.
    pub steps_left: u64,
    /// For a task, how many calls it makes before it looks whether it must
    /// stop (0: not a task), and when it last looked.
    slice: u64,
    looked: Option<std::time::Instant>,
    /// What follows the program: the debugger (`rythme debug`, `rythme dap`)
    /// or `rythme profile`.
    pub debugger: Option<Box<dyn crate::watcher::Watcher>>,
    /// A debugger watches: the code is prepared with the places where it may
    /// pause, and built-in functions keep one stack (see `call_builtin`).
    pub watched: bool,
    /// The debugger evaluates an expression: built-in functions with an
    /// effect (output, files, input) are refused.
    pub pure_only: bool,
    outside: Outside,
    /// Code of the top level was stopped (see `eval_for_names`): the names
    /// may miss the values it gives.
    incomplete: bool,
    rng: u64,
    some: Rc<CtorInfo>,
    none_info: Rc<CtorInfo>,
    none: Value,
    ok: Rc<CtorInfo>,
    err: Rc<CtorInfo>,
}

/// The names of a session, their values and its types: to come back to them.
pub struct Kept {
    globals: Globals,
    types: HashMap<Sym, Vec<Rc<CtorInfo>>>,
    bound: SymMap<()>,
}

impl Default for Interp {
    fn default() -> Self {
        Self::new()
    }
}

impl Interp {
    pub fn new() -> Interp {
        let option = Sym::new("Option");
        let result = Sym::new("Result");
        let ctor = |t: Sym, n: &str, fields: &[&str], index: usize| {
            Rc::new(CtorInfo {
                type_name: t,
                name: Sym::new(n),
                id: Sym::new(n),
                type_id: t,
                fields: fields.iter().map(|f| Sym::new(f)).collect(),
                quick: fields.len(),
                rule: None,
                index,
                doc: None,
            })
        };
        // In the order of `<`, as in Rust: `None < Some(x)`, `Ok(x) < Err(e)`.
        let some = ctor(option, "Some", &["value"], 1);
        let none_info = ctor(option, "None", &[], 0);
        let ok = ctor(result, "Ok", &["value"], 0);
        let err = ctor(result, "Err", &["error"], 1);
        let none = Value::Variant(Rc::new(Variant { ctor: none_info.clone(), fields: Fields::none() }));

        let mut globals = Globals::default();
        for b in BUILTINS {
            globals.insert(Sym::new(b.name), Value::Builtin(b));
        }
        globals.insert(Sym::new("pi"), Value::Float(std::f64::consts::PI));
        globals.insert(Sym::new(crate::tasks::SPAWN_NAME), Value::Builtin(&crate::tasks::SPAWN));
        globals.insert(some.name, Value::Ctor(some.clone()));
        globals.insert(none_info.name, none.clone());
        globals.insert(ok.name, Value::Ctor(ok.clone()));
        globals.insert(err.name, Value::Ctor(err.clone()));

        let mut types = HashMap::new();
        types.insert(option, vec![some.clone(), none_info.clone()]);
        types.insert(result, vec![ok.clone(), err.clone()]);

        let seed = ((crate::io::now() * 1e9) as u64 ^ 0x2545_F491_4F6C_DD1D) | 1;

        Interp {
            globals,
            types,
            tests: Vec::new(),
            script_args: Vec::new(),
            // Set by the tools that run programs for others (`rythme mcp`), for every command.
            sandboxed: !cfg!(target_arch = "wasm32") && std::env::var_os("RYTHME_SANDBOX").is_some_and(|v| v == "1"),
            property_seed: crate::builtins::property::DEFAULT_SEED,
            names: compile::Names::default(),
            depth: 0,
            stack_base: stack_position(),
            stack: crate::vm::Stack::new(),
            waiting: Vec::new(),
            spare: crate::vm::Stack::new(),
            question_at_top: false,
            scratch: String::new(),
            pending: SymMap::default(),
            values: SymMap::default(),
            bound: SymMap::default(),
            changed: SymMap::default(),
            made: SymMap::default(),
            steps_left: u64::MAX,
            slice: 0,
            looked: None,
            debugger: None,
            watched: false,
            pure_only: false,
            outside: Outside::default(),
            incomplete: false,
            rng: seed,
            some,
            none_info,
            none,
            ok,
            err,
        }
    }

    // ----- Option and Result ------------------------------------------

    pub fn some(&self, v: Value) -> Value {
        Value::Variant(Rc::new(Variant { ctor: self.some.clone(), fields: Fields::one(v) }))
    }

    pub fn none(&self) -> Value {
        self.none.clone()
    }

    pub fn ok(&self, v: Value) -> Value {
        Value::Variant(Rc::new(Variant { ctor: self.ok.clone(), fields: Fields::one(v) }))
    }

    pub fn err(&self, v: Value) -> Value {
        Value::Variant(Rc::new(Variant { ctor: self.err.clone(), fields: Fields::one(v) }))
    }

    pub fn option(&self, v: Option<Value>) -> Value {
        match v {
            Some(v) => self.some(v),
            None => self.none(),
        }
    }

    pub fn wrap(&self, v: &Value) -> Wrap {
        let Value::Variant(var) = v else { return Wrap::Other };
        if Rc::ptr_eq(&var.ctor, &self.some) {
            Wrap::Some
        } else if Rc::ptr_eq(&var.ctor, &self.none_info) {
            Wrap::None
        } else if Rc::ptr_eq(&var.ctor, &self.ok) {
            Wrap::Ok
        } else if Rc::ptr_eq(&var.ctor, &self.err) {
            Wrap::Err
        } else {
            Wrap::Other
        }
    }

    /// The value inside `Some(x)`, `Ok(x)` or `Err(x)`.
    pub fn payload(v: &Value) -> Value {
        match v {
            Value::Variant(var) => var.fields.first().cloned().unwrap_or(Value::Unit),
            _ => Value::Unit,
        }
    }

    /// Stops the evaluation with an error after `calls` more function calls, so
    /// that any program, even one that never ends, can be run safely (tests).
    pub fn set_step_limit(&mut self, calls: u64) {
        self.steps_left = calls;
    }

    /// The program run is a task: every few calls or turns of a loop, it
    /// looks whether it is asked to stop.
    pub fn may_be_stopped(&mut self) {
        self.slice = 256;
        self.steps_left = self.slice;
    }

    /// The calls counted by `steps_left` are all made. For a task: goes on,
    /// or stops when it is asked to; `None` for any other program.
    #[cold]
    #[inline(never)]
    pub fn goes_on(&mut self, span: Span) -> Option<Fallible<()>> {
        if self.slice == 0 {
            return None;
        }
        // (Then no call is allowed any more.)
        if crate::tasks::stopped() {
            return Some(Err(crate::tasks::stopped_here(span)));
        }
        // Often enough for slow calls, seldom enough for quick ones.
        let now = std::time::Instant::now();
        let slow = now.duration_since(self.looked.replace(now).unwrap_or(now)).as_millis() >= 5;
        self.slice = if slow { (self.slice / 4).max(1) } else { (self.slice * 2).min(1 << 14) };
        self.steps_left = self.slice;
        Some(Ok(()))
    }

    /// The calls allowed by `set_step_limit` are all made.
    pub fn out_of_steps(&self) -> bool {
        self.steps_left == 0 && self.debugger.is_none()
    }

    pub fn random_u64(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    /// The draws of `random` and `shuffle` that follow depend only on `seed`
    /// (`random_seed(n)`, `rythme run --seed N`): the same seed, the same draws.
    pub fn seed_random(&mut self, seed: i64) {
        // SplitMix64 spreads close seeds apart; xorshift needs a state that is not 0.
        let mut z = (seed as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        self.rng = if z == 0 { 0x2545_F491_4F6C_DD1D } else { z };
    }

    // ----- definitions -------------------------------------------------

    pub fn register_type(&mut self, t: &TypeDef) {
        let mut ctors = Vec::new();
        for (index, v) in t.variants.iter().enumerate() {
            let rule = t.rule.as_ref().map(|def| {
                let code = compile::function_known(def, &self.names, self.watched, &|_| false);
                let check = Closure { def: def.clone(), code: Rc::new(code), captured: Vec::new(), siblings: None };
                Rule { def: def.clone(), check: Value::Func(Rc::new(check)) }
            });
            let info = Rc::new(CtorInfo {
                type_name: t.name,
                name: v.name,
                id: self.stored(v.name),
                type_id: self.stored(t.name),
                fields: v.fields.clone(),
                quick: if rule.is_some() { usize::MAX } else { v.fields.len() },
                rule,
                index,
                doc: t.doc.clone(),
            });
            let value = if v.fields.is_empty() {
                Value::Variant(Rc::new(Variant { ctor: info.clone(), fields: Fields::none() }))
            } else {
                Value::Ctor(info.clone())
            };
            let name = self.stored(v.name);
            self.globals.insert(name, value);
            self.not_a_value(name);
            ctors.push(info);
        }
        self.types.insert(self.stored(t.name), ctors);
    }

    pub fn define_fn(&mut self, def: &Rc<FnDef>) {
        self.define_fn_known(def, &SymMap::default());
    }

    /// Like `define_fn`, knowing the names the file defines before it runs
    /// (`defined`, as stored): a call of one of them, or of a name that has a
    /// value already, needs no check (see `compile::Known`).
    fn define_fn_known(&mut self, def: &Rc<FnDef>, defined: &SymMap<()>) {
        if let Some(name) = def.name {
            self.not_a_value(self.stored(name));
            let known = |s: Sym| self.globals.contains_key(&s) || defined.contains_key(&s);
            if def.is_async && crate::ast::promises(&def.clauses[0].body).any(|p| p.kind == PromiseKind::Requires) {
                // What the call needs is checked there, before the task starts.
                let body = crate::tasks::body_name(self.stored(name));
                let start = (Sym::new(crate::tasks::SPAWN_NAME), &*body.name());
                let (call, task) = compile::async_functions(def, &self.names, self.watched, &known, start);
                for (name, code) in [(body, task), (self.stored(name), call)] {
                    let clo = Closure { def: def.clone(), code: Rc::new(code), captured: Vec::new(), siblings: None };
                    self.globals.insert(name, Value::Func(Rc::new(clo)));
                }
                return;
            }
            let code = compile::function_known(def, &self.names, self.watched, &known);
            let clo = Closure { def: def.clone(), code: Rc::new(code), captured: Vec::new(), siblings: None };
            if def.is_async {
                // The body is kept under a hidden name, and the name of the
                // function calls `#spawn` with it: a call gives a Task.
                let body = crate::tasks::body_name(self.stored(name));
                self.globals.insert(body, Value::Func(Rc::new(clo)));
                let starter = async_starter(def, body);
                let code = compile::function_known(&starter, &self.names, self.watched, &|_| true);
                let clo = Closure { def: starter, code: Rc::new(code), captured: Vec::new(), siblings: None };
                self.globals.insert(self.stored(name), Value::Func(Rc::new(clo)));
                return;
            }
            self.globals.insert(self.stored(name), Value::Func(Rc::new(clo)));
        }
    }

    /// The name under which a top-level name of the running file is stored.
    pub fn stored(&self, s: Sym) -> Sym {
        self.names.get(&s).copied().unwrap_or(s)
    }

    /// Runs the items of a module (its `use` dependencies must already have run).
    pub fn exec_items(&mut self, items: &[Item], mode: Mode) -> Fallible<Option<Value>> {
        self.define_items(items);
        let mut last = None;
        for item in items {
            last = None;
            match item {
                Item::Stmt(Stmt::Let(pat, e)) => {
                    let mut names = Vec::new();
                    let (v, outside) = self.watching_outside(false, |it| it.eval_top_noting(e, Some(&mut names)));
                    let v = v.map_err(|d| self.explain_incomplete(d))?;
                    let made = Made {
                        order: self.made.len(),
                        names,
                        function: matches!(e.kind, ExprKind::Lambda(_)),
                        alone: !outside,
                        fixed: Default::default(),
                    };
                    self.note_made(pat, made);
                    self.bind_global(pat, v)?;
                }
                Item::Stmt(Stmt::Expr(e)) => {
                    if mode != Mode::Test {
                        last = Some(self.eval_top(e)?);
                    } else {
                        self.eval_for_names(e)?;
                    }
                }
                Item::Test(name, body, span) if mode == Mode::Test => {
                    self.tests.push(TestCase { name: name.clone(), body: body.clone(), span: *span, names: self.names.clone() });
                }
                _ => {}
            }
        }
        Ok(last)
    }

    pub fn keep(&self) -> Kept {
        Kept { globals: self.globals.clone(), types: self.types.clone(), bound: self.bound.clone() }
    }

    pub fn put_kept(&mut self, kept: Kept) {
        (self.globals, self.types, self.bound) = (kept.globals, kept.types, kept.bound);
    }

    /// Defines the types and functions of a module, and notes the names its
    /// top-level definitions will give (for "not defined yet").
    pub fn define_items(&mut self, items: &[Item]) {
        self.changed.extend(crate::check::changed_values(items).into_iter().map(|s| (self.names.get(&s).copied().unwrap_or(s), ())));
        let mut defined = SymMap::default();
        for item in items {
            match item {
                Item::Type(t) => defined.extend(t.variants.iter().map(|v| (self.stored(v.name), ()))),
                Item::Stmt(Stmt::Fn(def)) => defined.extend(def.name.map(|n| (self.stored(n), ()))),
                _ => {}
            }
        }
        for item in items {
            match item {
                Item::Type(t) => self.register_type(t),
                Item::Stmt(Stmt::Fn(def)) => self.define_fn_known(def, &defined),
                _ => {}
            }
        }
        self.pending.clear();
        for item in items {
            if let Item::Stmt(Stmt::Let(pat, _)) = item {
                let mut names = Vec::new();
                pat.bindings(&mut names);
                let names: Vec<(Sym, Span)> = names.into_iter().map(|(s, sp)| (self.stored(s), sp)).collect();
                self.pending.extend(names.into_iter().filter(|(s, _)| !self.globals.contains_key(s)));
            }
        }
    }

    /// Gives the names of a top-level definition `pattern = value`.
    pub fn bind_global(&mut self, pat: &Pattern, v: Value) -> Fallible<()> {
        let mut binds = Vec::new();
        if !match_pattern(pat, &v, &self.names, &mut binds) {
            return Err(pattern_mismatch(pat.span, &v));
        }
        for (s, v) in binds {
            let s = self.stored(s);
            self.pending.remove(&s);
            self.values.insert(s, ());
            self.bound.insert(s, ());
            self.globals.insert(s, v);
        }
        Ok(())
    }

    /// This name of the program is now a function or a constructor: a block
    /// does not change it anymore (in the interactive mode).
    fn not_a_value(&mut self, stored: Sym) {
        self.values.remove(&stored);
        self.bound.remove(&stored);
        self.made.remove(&stored);
    }

    /// Notes how the names of a definition are made.
    fn note_made(&mut self, pat: &Pattern, made: Made) {
        let made = Rc::new(made);
        let mut names = Vec::new();
        pat.bindings(&mut names);
        for (s, _) in names {
            self.made.insert(self.stored(s), made.clone());
        }
    }

    /// The definition of the name `s`, when running it again somewhere else
    /// surely gives the same value: nothing changes the names it uses, and
    /// it asked nothing of the outside.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn made_again(&self, s: Sym) -> Option<&Made> {
        let made = &**self.made.get(&s).filter(|_| !self.changed.contains_key(&s))?;
        // (What it uses keeps its value: looked at once.)
        let same = made.function
            || made.alone && {
                let fixed = made.fixed.get().unwrap_or_else(|| !self.reaches_changed(&made.names));
                made.fixed.set(Some(fixed));
                fixed
            };
        same.then_some(made)
    }

    /// Do these names of the program, or what the functions they stand for
    /// use, include one that the program changes?
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    fn reaches_changed(&self, names: &[Sym]) -> bool {
        let mut seen = SymMap::default();
        let mut todo = names.to_vec();
        let mut values: Vec<&Value> = Vec::new();
        loop {
            if let Some(v) = values.pop() {
                match v {
                    Value::Func(f) => {
                        f.code.names(&mut todo);
                        f.siblings.iter().flat_map(|g| g.iter()).for_each(|g| g.code.names(&mut todo));
                        values.extend(&f.captured);
                    }
                    Value::List(l) => values.extend(l.iter().filter(|v| v.may_hold_functions())),
                    Value::Record(r) => values.extend(r.iter().map(|(_, v)| v)),
                    Value::Variant(v) => values.extend(v.fields.iter()),
                    Value::Dict(m) => values.extend(m.iter().map(|(_, v)| v)),
                    _ => {}
                }
            } else if let Some(s) = todo.pop() {
                if seen.insert(s, ()).is_none() {
                    if self.changed.contains_key(&s) {
                        return true;
                    }
                    values.extend(self.globals.get(&s));
                }
            } else {
                return false;
            }
        }
    }

    /// Runs code of the top level, and says whether it used something of the
    /// outside. `alone`: such a use stops it.
    fn watching_outside<T>(&mut self, alone: bool, f: impl FnOnce(&mut Interp) -> T) -> (T, bool) {
        let around = std::mem::replace(&mut self.outside, Outside { watched: true, alone, used: false });
        let r = f(self);
        let used = std::mem::replace(&mut self.outside, around).used;
        self.outside.used |= used;
        (r, used)
    }

    /// Only the names of the program matter, and nothing of the outside may
    /// be used (see `eval_for_names`): tasks run at once.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn is_alone(&self) -> bool {
        self.outside.alone
    }

    /// A built-in function is called while `outside` is watched.
    #[cold]
    #[inline(never)]
    fn note_builtin(&mut self, b: &'static Builtin, span: Span) -> Fallible<()> {
        let kind = crate::builtins::outside(b);
        if self.outside.alone && matches!(kind, Kind::Talks | Kind::Host) {
            self.outside.used = true;
            // (Not shown: see `eval_for_names`.)
            return Err(crate::builtins::effect_refused(b.name, span));
        }
        if !self.outside.alone && matches!(kind, Kind::Talks | Kind::Varies) {
            self.outside.used = true;
        }
        Ok(())
    }

    /// Evaluates code of the top level that is not a definition, when only
    /// the values of the names matter (`rythme test`, `rythme steps FILE
    /// EXPRESSION`): what gives a new value to a name of the program runs,
    /// and what it writes is not shown. If it comes to talk with the outside
    /// (`input`, `sleep`, files, `exit`...), it stops there, and the names
    /// keep the values they had before it.
    pub fn eval_for_names(&mut self, e: &Expr) -> Fallible<()> {
        if !crate::check::gives_values(e, &|s| self.values.contains_key(&self.stored(s))) {
            return Ok(());
        }
        let before: Vec<(Sym, Option<Value>)> = self.changed.keys().map(|s| (*s, self.globals.get(s).cloned())).collect();
        let (r, stopped) = self.watching_outside(true, |it| crate::io::captured_by(|| it.eval_top(e)).0);
        self.incomplete |= stopped;
        match r {
            Ok(_) if !stopped => return Ok(()),
            // (An error may come from a value that was not given.)
            Err(d) if !self.incomplete => return Err(d),
            _ => {}
        }
        for (s, v) in before {
            match v {
                Some(v) => drop(self.globals.insert(s, v)),
                None => self.globals.remove(s),
            }
        }
        Ok(())
    }

    /// An error of a definition that may miss what an earlier line gives.
    pub fn explain_incomplete(&self, d: Box<Diagnostic>) -> Box<Diagnostic> {
        if !self.incomplete {
            return d;
        }
        d.note(t!(
            "in `rythme test` and `rythme steps`, the loops and branches that use `input`, files... do not run: a name may miss the value they give it",
            "dans `rythme test` et `rythme steps`, les boucles et les branches qui utilisent `input`, des fichiers... ne s'exécutent pas : la valeur qu'elles donnent à un nom peut manquer"
        ))
        .boxed()
    }

    fn top_code(&self, e: &Expr) -> compile::Code {
        let known = |s: Sym| self.globals.contains_key(&s);
        let values = |s: Sym| self.values.contains_key(&s);
        compile::top_known(e, &self.names, self.watched, &known, &values)
    }

    /// Evaluates an expression outside of any function.
    pub fn eval_top(&mut self, e: &Expr) -> Fallible<Value> {
        self.eval_top_noting(e, None)
    }

    /// The same, with the names of the program that its code uses.
    fn eval_top_noting(&mut self, e: &Expr, names: Option<&mut Vec<Sym>>) -> Fallible<Value> {
        let code = self.top_code(e);
        if let Some(names) = names {
            code.code.names(names);
        }
        let base = self.stack.len();
        let mut r = self.run_top(&code.code, Vec::new(), e.span, false);
        // A `?` outside of a function is not an error the debugger pauses on.
        if !std::mem::take(&mut self.question_at_top) && self.watched {
            if let Err(d) = r {
                r = Err(self.error_hook(d));
            }
        }
        self.end_top(base);
        r
    }

    /// Evaluates the body of a test (like a function body: `?` is allowed).
    pub fn eval_test(&mut self, test: &TestCase) -> Fallible<Value> {
        let known = |s: Sym| self.globals.contains_key(&s);
        let code = compile::test_known(&test.body, &test.names, &known);
        let base = self.stack.len();
        let r = self.run_top(&code.code, Vec::new(), code.span, true);
        self.end_top(base);
        r
    }

    /// Evaluates prepared code whose first slots hold `values`, on top of
    /// the running frames (the debugger's `print`).
    pub fn eval_code(&mut self, code: &compile::Code, values: Vec<Value>) -> Fallible<Value> {
        let base = self.stack.len();
        let r = self.run_top(&code.code, values, code.span, false);
        self.question_at_top = false;
        self.pop_to(base);
        r
    }

    /// The same for a part of the code of a function (see `compile::part`),
    /// or of the top level.
    pub fn run_part(&mut self, code: &compile::Code, values: Vec<Value>, function: bool) -> Fallible<Value> {
        let base = self.stack.len();
        let r = self.run_top(&code.code, values, code.span, function);
        self.question_at_top = false;
        self.pop_to(base);
        r
    }

    /// Removes the frame of a top-level expression. Back at the top level,
    /// gives back the memory that a deep recursion used.
    fn end_top(&mut self, base: usize) {
        self.stack.truncate(base);
        if base == 0 && self.stack.capacity() > 1 << 16 {
            self.stack = crate::vm::Stack::new();
            self.spare = crate::vm::Stack::new();
        }
    }

    /// Removes the values above `len` from the stack.
    #[inline(always)]
    pub fn pop_to(&mut self, len: usize) {
        self.stack.truncate(len);
    }

    pub fn unknown_name(&self, s: Sym, scope: &Scope, span: Span) -> Box<Diagnostic> {
        let name = s.shown().name();
        if let Some(def) = self.pending.get(&s) {
            // `total += 1` for a `total` without a value.
            if def.file == span.file && def.start <= span.start {
                return crate::check::no_value_yet(s, span).boxed();
            }
            return Diagnostic::error("E003", t!("`{name}` is not defined yet", "`{name}` n'est pas encore défini"))
                .at(span)
                .label(t!("used here", "utilisé ici"))
                .secondary(*def, t!("defined later, here", "défini plus loin, ici"))
                .help(t!(
                    "the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)",
                    "le fichier s'exécute de haut en bas : déplacez cette définition au-dessus de la ligne qui l'utilise (directement ou via une fonction)"
                ))
                .boxed();
        }
        let mut d =
            Diagnostic::error("E003", t!("unknown name `{name}`", "nom inconnu `{name}`")).at(span).label(t!("not defined", "non défini"));
        if let Some(h) = suggest::alias_hint(&name) {
            d = d.help(h);
        } else {
            let known = self.globals.iter().filter(|(s, _)| !s.is_stored());
            let (builtin, own): (Vec<_>, Vec<_>) = known.partition(|(_, v)| matches!(v, Value::Builtin(_)));
            let own: Vec<Rc<str>> = scope.names().into_iter().chain(own.into_iter().map(|(s, _)| *s)).map(|s| s.name()).collect();
            let builtin: Vec<Rc<str>> = builtin.into_iter().map(|(s, _)| s.name()).collect();
            if let Some(best) = suggest::closest_name(&name, own.iter().map(|s| &**s), builtin.iter().map(|s| &**s)) {
                d = d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?"));
            }
        }
        d.boxed()
    }

    pub fn field(&self, v: &Value, name: &str, span: Span) -> Fallible<Value> {
        match v {
            Value::Record(r) => r.get(name).cloned().ok_or_else(|| {
                let mut d =
                    Diagnostic::error("E010", t!("this record has no field `{name}`", "cet enregistrement n'a pas de champ `{name}`"))
                        .at(span)
                        .label(t!("unknown field", "champ inconnu"));
                if let Some(best) = suggest::closest(name, r.keys().iter().map(|k| &**k)) {
                    d = d.help(t!("did you mean `{best}`?", "vouliez-vous dire `{best}` ?"));
                }
                if r.is_empty() {
                    d = d.note(t!("the record is empty: {{}}", "l'enregistrement est vide : {{}}"));
                } else {
                    let keys: Vec<String> = r.keys().iter().take(12).map(|k| format!("`{k}`")).collect();
                    d = d.note(t!("its fields are: {}", "ses champs sont : {}", keys.join(", ")));
                }
                d.help(t!(
                    "to get an Option instead of an error, use `get(record \"{name}\")`",
                    "pour obtenir une Option au lieu d'une erreur, utilisez `get(enregistrement \"{name}\")`"
                ))
                .boxed()
            }),
            Value::Variant(var) => match var.ctor.fields.iter().position(|f| &*f.name() == name) {
                Some(i) => Ok(var.fields[i].clone()),
                None => {
                    let ctor = var.ctor.name;
                    let mut d = Diagnostic::error("E010", t!("`{ctor}` has no field `{name}`", "`{ctor}` n'a pas de champ `{name}`"))
                        .at(span)
                        .label(t!("unknown field", "champ inconnu"));
                    if var.ctor.fields.is_empty() {
                        d = d.note(t!("`{ctor}` has no fields", "`{ctor}` n'a aucun champ"));
                    } else {
                        let f: Vec<String> = var.ctor.fields.iter().map(|f| format!("`{f}`")).collect();
                        d = d.note(t!("the fields of `{ctor}` are: {}", "les champs de `{ctor}` sont : {}", f.join(", ")));
                    }
                    d = d.help(t!(
                        "a value of type `{}` may be another variant: use `match` to handle each case",
                        "une valeur du type `{}` peut être une autre variante : utilisez `match` pour traiter chaque cas",
                        var.ctor.type_name
                    ));
                    Err(d.boxed())
                }
            },
            other => {
                let mut d = Diagnostic::error("E010", t!("{} has no fields", "{} n'a pas de champs", other.describe()))
                    .at(span)
                    .label(t!("no field `{name}` here", "pas de champ `{name}` ici"));
                if crate::builtins::removed(name).is_none() && matches!(other, Value::Text(_)) {
                    if let Some((help, fix)) = crate::hints::joined_by_dot(span, false) {
                        return Err(d.help(help).fix(fix).boxed());
                    }
                }
                if let Some(h) = suggest::method_hint(name) {
                    return Err(d.help(h).boxed());
                }
                // Neither a field nor a function: maybe a function with a close name.
                let funcs = self.globals.iter().filter(|(s, f)| f.is_callable() && !s.is_stored() && !s.is_ctor());
                let (builtin, own): (Vec<_>, Vec<_>) = funcs.partition(|(_, f)| matches!(f, Value::Builtin(_)));
                let names = |fs: Vec<(&Sym, &Value)>| fs.into_iter().map(|(s, _)| s.name()).collect::<Vec<_>>();
                let (own, builtin) = (names(own), names(builtin));
                if let Some(best) = suggest::closest_name(name, own.iter().map(|s| &**s), builtin.iter().map(|s| &**s)) {
                    d = d.help(t!(
                        "did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)",
                        "vouliez-vous dire `.{best}` ? (`valeur.{best}` appelle `{best}(valeur)`)"
                    ));
                }
                Err(d.boxed())
            }
        }
    }

    // ----- calls -------------------------------------------------------

    /// Calls a function value with arguments.
    pub fn call(&mut self, f: Value, args: Vec<Value>, span: Span) -> Fallible<Value> {
        let argc = args.len();
        self.stack.extend(args);
        self.call_value(f, argc, span)
    }

    /// Calls a function value with one argument (like `call`, without a vector).
    pub fn call1(&mut self, f: &Value, a: Value, span: Span) -> Fallible<Value> {
        self.stack.push(a);
        if let Some(r) = self.call_given(f, 1, span) {
            return r;
        }
        self.call_value(f.clone(), 1, span)
    }

    /// Calls a function value with two arguments (like `call`, without a vector).
    pub fn call2(&mut self, f: &Value, a: Value, b: Value, span: Span) -> Fallible<Value> {
        self.stack.push(a);
        self.stack.push(b);
        if let Some(r) = self.call_given(f, 2, span) {
            return r;
        }
        self.call_value(f.clone(), 2, span)
    }

    /// Calls a builtin with the `argc` values from `base` on as arguments.
    /// (Kept out of `call_loop`, so that each nested call uses little stack.)
    #[inline(never)]
    pub fn call_builtin(&mut self, b: &'static crate::builtins::Builtin, base: usize, argc: usize, span: Span) -> Fallible<Value> {
        if argc < b.min || argc > b.max {
            return Err(builtin_arity_error(b, argc, span));
        }
        if self.outside.watched {
            self.note_builtin(b, span)?;
        }
        if self.watched {
            return self.call_builtin_watched(b, base, argc, span);
        }
        // The builtin reads its arguments where they are, and the
        // functions it calls (`map`...) get a stack of their own.
        let spare = std::mem::take(&mut self.spare);
        let mut stack = std::mem::replace(&mut self.stack, spare);
        let r = if argc > 1 && crate::builtins::dicts::is_alone(&stack[base]) {
            let changed = crate::builtins::dicts::change_alone(self, b.name, &mut stack[base..base + argc], span);
            changed.unwrap_or_else(|| (b.func)(self, &stack[base..base + argc], span))
        } else {
            (b.func)(self, &stack[base..base + argc], span)
        };
        let mut spare = std::mem::replace(&mut self.stack, stack);
        spare.truncate(0);
        self.spare = spare;
        r
    }

    /// Calls a builtin while a debugger watches: on the same stack, so that
    /// the debugger sees every frame while a function given to `map` runs.
    #[cold]
    #[inline(never)]
    fn call_builtin_watched(&mut self, b: &'static crate::builtins::Builtin, base: usize, argc: usize, span: Span) -> Fallible<Value> {
        if self.pure_only && crate::builtins::has_effect(b.name) {
            return Err(crate::builtins::effect_refused(b.name, span));
        }
        let args = self.stack[base..base + argc].to_vec();
        (b.func)(self, &args, span)
    }

    // ----- the debugger ------------------------------------------------

    /// Runs `f` with the watcher taken out of the interpreter (so that both can
    /// be changed); without a watcher, gives back `arg`.
    fn with_watcher<A>(&mut self, arg: A, f: impl FnOnce(&mut dyn crate::watcher::Watcher, &mut Interp, A) -> A) -> A {
        let Some(mut w) = self.debugger.take() else { return arg };
        let r = f(&mut *w, self, arg);
        self.debugger = Some(w);
        r
    }

    /// A loop goes round while a debugger watches.
    #[cold]
    #[inline(never)]
    pub fn turn_hook(&mut self, at: Span) {
        self.with_watcher((), |w, _, ()| w.turn(at))
    }

    /// A place where the debugger may pause (only in code prepared for it).
    #[cold]
    #[inline(never)]
    pub fn debug_stop(&mut self, at: Span, info: &Rc<compile::StopInfo>, base: usize) {
        self.with_watcher((), |w, it, ()| w.stop(it, at, info, base))
    }

    /// No more calls allowed (see `set_step_limit`), or a debugger watches
    /// each call: `f` starts with its arguments from `base` on.
    #[cold]
    #[inline(never)]
    pub fn call_hook(&mut self, f: &Value, member: Option<u32>, base: usize, argc: usize, span: Span) -> Fallible<()> {
        if self.debugger.is_none() {
            return self.goes_on(span).unwrap_or_else(|| Err(out_of_steps(span)));
        }
        self.with_watcher(Ok(()), |w, it, _| w.call(it, f, member, base, argc, span))
    }

    /// A call watched by a debugger returns.
    #[cold]
    #[inline(never)]
    pub fn return_hook(&mut self, r: Fallible<Value>) -> Fallible<Value> {
        self.with_watcher(r, |w, it, r| w.returned(it, r))
    }

    /// An error stops the program watched by a debugger: it may pause there.
    #[cold]
    #[inline(never)]
    pub fn error_hook(&mut self, d: Box<Diagnostic>) -> Box<Diagnostic> {
        self.with_watcher(d, |w, it, d| w.error(it, d))
    }

    /// The values of the stack (the frames of the running functions).
    pub fn stack_values(&self) -> &[Value] {
        &self.stack
    }

    /// How many calls are in progress.
    pub fn call_depth(&self) -> usize {
        self.calls_now()
    }

    /// Builds a value of a type (`Some(x)`, `Circle(r)`) from the `argc`
    /// values from `base` on.
    #[inline(never)]
    pub fn construct(&mut self, c: Rc<CtorInfo>, base: usize, argc: usize, span: Span) -> Fallible<Value> {
        if argc != c.fields.len() {
            return Err(ctor_arity_error(&c, argc, span));
        }
        if let Some(rule) = &c.rule {
            let args = self.stack[base..base + argc].to_vec();
            let kept = self.call(rule.check.clone(), args, rule.def.span)?;
            if !truth(&kept, rule.def.span)? {
                let names = c.fields.iter().zip(&self.stack[base..base + argc]).map(|(f, v)| (*f, v.repr()));
                return Err(broken_rule(c.name, rule.def.span, names.collect(), span));
            }
        }
        let fields = Fields::take_from(&mut self.stack[base..base + argc]);
        Ok(Value::Variant(Rc::new(Variant { ctor: c, fields })))
    }
}

// ----- helpers ----------------------------------------------------------

/// Like `match_pattern`, for a prepared pattern: the names go to their slots,
/// `slots` holding the slots of the frame from number `first` on.
pub fn match_pat(p: &Pat, v: &Value, slots: &mut [Value], first: usize) -> bool {
    match (p, v) {
        (Pat::Any, _) => true,
        (Pat::Bind(slot), _) => {
            set(&mut slots[*slot as usize - first], v.clone());
            true
        }
        (Pat::Unit, Value::Unit) => true,
        (Pat::Bool(a), Value::Bool(b)) => a == b,
        (Pat::Int(a), Value::Int(b)) => a == b,
        (Pat::Int(a), Value::Float(b)) => cmp_int_float(*a, *b) == Some(std::cmp::Ordering::Equal),
        (Pat::Big(a), Value::Big(b)) => a == b,
        (Pat::Big(a), Value::Float(b)) => a.cmp_f64(*b) == Some(std::cmp::Ordering::Equal),
        (Pat::Float(a), Value::Float(b)) => a == b,
        (Pat::Float(a), Value::Int(b)) => cmp_int_float(*b, *a) == Some(std::cmp::Ordering::Equal),
        (Pat::Text(a), Value::Text(b)) => a == b,
        (Pat::Symbol(a), Value::Symbol(b)) => a == b,
        (Pat::Range(lo, hi), _) => in_range(*lo, *hi, v),
        (Pat::Prefix(a, rest), Value::Text(b)) => {
            b.strip_prefix(&**a).is_some_and(|r| match_pat(rest, &Value::Text(r.into()), slots, first))
        }
        (Pat::Ctor(name, pats), Value::Variant(var)) => {
            var.ctor.id == *name && pats.len() == var.fields.len() && match_each(pats, &var.fields, slots, first)
        }
        (Pat::List(pats, rest), Value::List(l)) => {
            let n = pats.len();
            let len_ok = match rest {
                None => l.len() == n,
                Some(_) => l.len() >= n,
            };
            if !len_ok {
                return false;
            }
            if !match_each(pats, l.as_slice(), slots, first) {
                return false;
            }
            if let Some(Some(slot)) = rest {
                set(&mut slots[*slot as usize - first], Value::List(l.slice(n, l.len())));
            }
            true
        }
        (Pat::Record(fields), Value::Record(r)) => fields.iter().all(|(k, p)| r.get(k).is_some_and(|x| match_pat(p, x, slots, first))),
        (Pat::Or(alts), _) => alts.iter().any(|a| match_pat(a, v, slots, first)),
        _ => false,
    }
}

/// Whether `p` may match `v`: `false` when an obvious difference (another
/// whole number, another constructor) rules it out, without a call.
#[inline(always)]
pub fn may_match(p: &Pat, v: &Value) -> bool {
    match (p, v) {
        (Pat::Int(a), Value::Int(b)) => a == b,
        (Pat::Ctor(name, _), Value::Variant(var)) => var.ctor.id == *name,
        _ => true,
    }
}

/// `match_pat` on each value with the pattern at the same place; names and
/// `_`, the most common parts, without a nested call.
#[inline(always)]
fn match_each(pats: &[Pat], vals: &[Value], slots: &mut [Value], first: usize) -> bool {
    for (p, v) in pats.iter().zip(vals) {
        let ok = match p {
            Pat::Any => true,
            Pat::Bind(slot) => {
                set(&mut slots[*slot as usize - first], v.clone());
                true
            }
            _ => match_pat(p, v, slots, first),
        };
        if !ok {
            return false;
        }
    }
    true
}

/// The field `name` of a record or of a value built with a constructor.
pub fn field_of(v: &Value, name: &str) -> Option<Value> {
    match v {
        Value::Record(r) => r.get(name).cloned(),
        Value::Variant(var) => var.ctor.fields.iter().position(|f| &*f.name() == name).map(|i| var.fields[i].clone()),
        _ => None,
    }
}

/// Whether `v` matches `p`, giving the names it binds to `out`. `names` are
/// the top-level names of the file of the pattern (see `compile::Names`).
pub fn match_pattern(p: &Pattern, v: &Value, names: &SymMap<Sym>, out: &mut Vec<(Sym, Value)>) -> bool {
    match (&p.kind, v) {
        (PatKind::Wildcard, _) => true,
        (PatKind::Bind(s), _) => {
            out.push((*s, v.clone()));
            true
        }
        (PatKind::Unit, Value::Unit) => true,
        (PatKind::Bool(a), Value::Bool(b)) => a == b,
        (PatKind::Int(a), Value::Int(b)) => a == b,
        (PatKind::Int(a), Value::Float(b)) => cmp_int_float(*a, *b) == Some(std::cmp::Ordering::Equal),
        (PatKind::Big(a), Value::Big(b)) => a == b,
        (PatKind::Big(a), Value::Float(b)) => a.cmp_f64(*b) == Some(std::cmp::Ordering::Equal),
        (PatKind::Float(a), Value::Float(b)) => a == b,
        (PatKind::Float(a), Value::Int(b)) => cmp_int_float(*b, *a) == Some(std::cmp::Ordering::Equal),
        (PatKind::Text(a), Value::Text(b)) => a == b,
        (PatKind::Symbol(a), Value::Symbol(b)) => a == b,
        (PatKind::Range(lo, hi), _) => in_range(*lo, *hi, v),
        (PatKind::Prefix(a, rest), Value::Text(b)) => {
            b.strip_prefix(&**a).is_some_and(|r| match_pattern(rest, &Value::Text(r.into()), names, out))
        }
        (PatKind::Ctor(name, pats), Value::Variant(var)) => {
            var.ctor.id == names.get(name).copied().unwrap_or(*name)
                && pats.len() == var.fields.len()
                && pats.iter().zip(&var.fields).all(|(p, f)| match_pattern(p, f, names, out))
        }
        (PatKind::List(pats, rest), Value::List(l)) => {
            let n = pats.len();
            let len_ok = match rest {
                None => l.len() == n,
                Some(_) => l.len() >= n,
            };
            if !len_ok {
                return false;
            }
            if !pats.iter().zip(l.iter()).all(|(p, x)| match_pattern(p, x, names, out)) {
                return false;
            }
            if let Some(Some((s, _))) = rest {
                out.push((*s, Value::List(l.slice(n, l.len()))));
            }
            true
        }
        (PatKind::Record(fields), Value::Record(r)) => {
            fields.iter().all(|(k, p)| r.get(k).is_some_and(|x| match_pattern(p, x, names, out)))
        }
        (PatKind::Or(alts), _) => {
            let mark = out.len();
            for a in alts {
                if match_pattern(a, v, names, out) {
                    return true;
                }
                out.truncate(mark);
            }
            false
        }
        _ => false,
    }
}

#[inline(never)]
pub fn unary(op: UnOp, v: &Value, span: Span, operand: Span) -> Fallible<Value> {
    match (op, v) {
        (UnOp::Neg, Value::Int(n)) => Ok(n.checked_neg().map_or_else(|| whole::value(BigInt::from_i64(*n).neg()), Value::Int)),
        (UnOp::Neg, Value::Big(n)) => Ok(whole::value(n.neg())),
        (UnOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
        (UnOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
        (UnOp::Neg, other) => {
            let mut d =
                Diagnostic::error("E005", t!("cannot use `-` on {}", "impossible d'utiliser `-` sur {}", other.describe())).at(span);
            d.helps.extend(Held::of_value(other, kinds::written(operand)).map(|h| h.help(crate::types::INT)));
            Err(d.boxed())
        }
        (UnOp::Not, other) => Err(condition_error(other, operand)),
    }
}

#[inline(never)]
pub fn fn_arity_error(def: &FnDef, got: usize, span: Span) -> Box<Diagnostic> {
    let name = def.name.map(|n| n.name().to_string()).unwrap_or_else(|| "fn".to_string());
    arity_error(&name, &def.signature(), def.min_arity(), def.arity, got, span, Some(def.span))
}

#[inline(never)]
pub fn no_clause(def: &FnDef, args: &[Value], span: Span) -> Box<Diagnostic> {
    let name = def.name.map(|n| n.name().to_string()).unwrap_or_else(|| "fn".to_string());
    let shown: Vec<String> = args.iter().map(|a| a.repr()).collect();
    let mut d = Diagnostic::error(
        "E006",
        t!(
            "no definition of `{name}` accepts these arguments: {name}({})",
            "aucune définition de `{name}` n'accepte ces arguments : {name}({})",
            crate::value::join_written(&shown)
        ),
    )
    .at(span)
    .label(t!("called here", "appelée ici"));
    for clause in def.clauses.iter().take(4) {
        d = d.secondary(clause.span, t!("does not match", "ne correspond pas"));
    }
    d.help(t!(
        "add a definition that handles this case, for example one that ends with a plain name or `_`",
        "ajoutez une définition qui traite ce cas, par exemple une qui se termine par un simple nom ou `_`"
    ))
    .boxed()
}

/// `n = 3`, `n = 3, name = "Ada"`: the values of the names of a condition.
fn with_values(names: &[(Sym, String)]) -> Option<String> {
    let shown: Vec<String> = names
        .iter()
        .take(4)
        .map(
            |(s, v)| {
                if v.chars().count() > 60 {
                    format!("{s} = {}...", v.chars().take(57).collect::<String>())
                } else {
                    format!("{s} = {v}")
                }
            },
        )
        .collect();
    (!shown.is_empty()).then(|| shown.join(", "))
}

/// E029: the condition of a promise is false. `call`: where the function
/// `def` was called, for a `requires`, which is about the call.
#[cold]
#[inline(never)]
pub fn broken_promise(kind: PromiseKind, cond: Span, def: Option<&FnDef>, names: Vec<(Sym, String)>, call: Span) -> Box<Diagnostic> {
    let text = crate::ast::short_text(cond);
    let name = def.and_then(|d| d.name).map(|n| n.name().to_string()).unwrap_or_else(|| "fn".to_string());
    let values = with_values(&names);
    let promise = t!("this promise is broken", "cette promesse n'est pas tenue");
    match kind {
        PromiseKind::Requires => {
            let label = match values {
                Some(v) => t!("called here, with {v}", "appelée ici, avec {v}"),
                None => t!("called here", "appelée ici"),
            };
            Diagnostic::error("E029", t!("`{name}` requires `{text}`", "`{name}` demande `{text}`"))
                .at(call)
                .label(label)
                .secondary(cond, promise)
                .help(t!("change what this call gives, or the promise", "changez ce que donne cet appel, ou la promesse"))
        }
        PromiseKind::Ensures => {
            let d = Diagnostic::error("E029", t!("`{name}` ensures `{text}`", "`{name}` garantit `{text}`")).at(cond);
            match values {
                Some(v) => d.label(t!("false here, with {v}", "faux ici, avec {v}")),
                None => d.label(promise),
            }
            .help(t!(
                "the mistake is in `{name}`, or in what it promises, not in the call",
                "l'erreur est dans `{name}`, ou dans ce qu'elle promet, pas dans l'appel"
            ))
        }
        PromiseKind::Invariant => {
            let d = Diagnostic::error("E029", t!("this loop does not keep `{text}`", "cette boucle ne garde pas `{text}`")).at(cond);
            match values {
                Some(v) => d.label(t!("false here, with {v}", "faux ici, avec {v}")),
                None => d.label(promise),
            }
            .help(t!(
                "an `invariant` is true before each turn of the loop, and when it ends",
                "un `invariant` est vrai avant chaque tour de la boucle, et quand elle finit"
            ))
        }
    }
    .boxed()
}

/// E029: a value of a type whose condition is false; `name`: its constructor.
#[cold]
#[inline(never)]
pub fn broken_rule(name: Sym, cond: Span, names: Vec<(Sym, String)>, span: Span) -> Box<Diagnostic> {
    let text = crate::ast::short_text(cond);
    let d = Diagnostic::error("E029", t!("`{name}` requires `{text}`", "`{name}` demande `{text}`")).at(span);
    match with_values(&names) {
        Some(v) => d.label(t!("made here, with {v}", "créée ici, avec {v}")),
        None => d.label(t!("made here", "créée ici")),
    }
    .secondary(cond, t!("the condition of the type", "la condition du type"))
    .help(t!(
        "check the value before making it: `if {text} then {name}(...) else ...`",
        "vérifiez la valeur avant de la créer : `if {text} then {name}(...) else ...`"
    ))
    .boxed()
}

#[inline(never)]
pub fn too_deep(depth: usize, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E014", t!("too many nested calls ({depth} calls in progress)", "trop d'appels imbriqués ({depth} appels en cours)"))
        .at(span)
        .label(t!("this call goes too deep", "cet appel va trop loin"))
        .help(t!(
            "a recursive function that never stops? Check that it always reaches a base case.\nOtherwise, use a loop, which has no limit:\n  total = 0\n  for x in xs do total += x\nor make the recursive call the last thing the function does, with an accumulator:\n  fn add([] acc) = acc\n  fn add([x ..rest] acc) = add(rest acc + x)",
            "une fonction récursive qui ne s'arrête jamais ? Vérifiez qu'elle atteint toujours un cas de base.\nSinon, utilisez une boucle, qui n'a pas de limite :\n  total = 0\n  for x in xs do total += x\nou faites de l'appel récursif la dernière chose que fait la fonction, avec un accumulateur :\n  fn somme([] acc) = acc\n  fn somme([x ..reste] acc) = somme(reste acc + x)"
        ))
        .boxed()
}

#[inline(never)]
pub fn out_of_steps(span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "the program was stopped: it made more calls than allowed for this run",
            "le programme a été arrêté : il a fait plus d'appels que permis pour cette exécution"
        ),
    )
    .at(span)
    .help(t!(
        "does it call itself, or repeat a `while`, forever? Check that it always reaches an end",
        "s'appelle-t-il, ou répète-t-il un `while`, sans fin ? Vérifiez qu'il atteint toujours une fin"
    ))
    .boxed()
}

/// The same for a loop.
#[inline(never)]
pub fn endless_loop(span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "",
        t!(
            "the program was stopped: this loop goes on for longer than allowed for this run",
            "le programme a été arrêté : cette boucle dure plus longtemps que permis pour cette exécution"
        ),
    )
    .at(span)
    .help(t!(
        "does something change in the loop, so that it ends? `while` repeats as long as its condition is true",
        "quelque chose change-t-il dans la boucle, pour qu'elle s'arrête ? `while` répète tant que sa condition est vraie"
    ))
    .boxed()
}

#[inline(never)]
pub fn add_frame(d: &mut Diagnostic, def: &FnDef, span: Span) {
    let name = def.name.map(|n| n.name().to_string()).unwrap_or_default();
    d.push_frame(name, span);
}

#[inline(never)]
fn builtin_arity_error(b: &crate::builtins::Builtin, got: usize, span: Span) -> Box<Diagnostic> {
    arity_error(b.name, b.sig, b.min, b.max, got, span, None)
}

#[inline(never)]
fn ctor_arity_error(c: &CtorInfo, got: usize, span: Span) -> Box<Diagnostic> {
    let fields: Vec<String> = c.fields.iter().map(|f| f.name().to_string()).collect();
    let sig = format!("{}({})", c.name, fields.join(" "));
    arity_error(&c.name.name(), &sig, c.fields.len(), c.fields.len(), got, span, None)
}

#[inline(never)]
pub fn not_callable(v: &Value, span: Span) -> Box<Diagnostic> {
    let mut d = Diagnostic::error("E009", t!("{} is not a function", "{} n'est pas une fonction", v.describe()))
        .at(span)
        .label(t!("cannot be called", "ne peut pas être appelé"));
    if let Value::Variant(var) = v {
        if var.fields.is_empty() {
            d = d.help(t!(
                "`{0}` is a value, not a function: write `{0}` without parentheses",
                "`{0}` est une valeur, pas une fonction : écrivez `{0}` sans parenthèses",
                var.ctor.name
            ));
        }
    }
    d.boxed()
}

#[inline(never)]
pub fn no_case(v: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E006", t!("no case of this `match` handles {}", "aucun cas de ce `match` ne traite {}", v.describe()))
        .at(span)
        .label(t!("this value", "cette valeur"))
        .help(t!(
            "add a case for this value, or a last case `_ -> ...` that handles everything else",
            "ajoutez un cas pour cette valeur, ou un dernier cas `_ -> ...` qui traite tout le reste"
        ))
        .boxed()
}

#[inline(never)]
pub fn try_error(v: &Value, span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "E016",
        t!("`?` needs an Option or a Result, but got {}", "`?` a besoin d'une Option ou d'un Result, mais a reçu {}", v.describe()),
    )
    .at(span)
    .help(t!(
        "`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function",
        "`?` sort la valeur de `Some(x)` / `Ok(x)`, et renvoie `None` / `Err(e)` depuis la fonction en cours"
    ))
    .boxed()
}

pub fn pattern_mismatch(span: Span, v: &Value) -> Box<Diagnostic> {
    Diagnostic::error("E006", t!("the value {} does not match this pattern", "la valeur {} ne correspond pas à ce motif", v.describe()))
        .at(span)
        .help(crate::mistakes::parts_in_pattern(span).unwrap_or_else(|| {
            t!(
                "use `match` to handle the different possible shapes of a value",
                "utilisez `match` pour traiter les différentes formes possibles d'une valeur"
            )
        }))
        .boxed()
}

pub fn question_outside(span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E016", t!("`?` can only be used inside a function", "`?` ne peut être utilisé que dans une fonction"))
        .at(span)
        .help(t!(
            "outside of a function, handle the value with `match` or `unwrap_or`",
            "en dehors d'une fonction, traitez la valeur avec `match` ou `unwrap_or`"
        ))
        .boxed()
}

pub fn spread_error(v: &Value, span: Span, list: bool) -> Box<Diagnostic> {
    let what = if list { t!("a list", "une liste") } else { t!("a record", "un enregistrement") };
    let mut d =
        Diagnostic::error("E005", t!("`..` expects {what} here, but got {}", "`..` attend {what} ici, mais a reçu {}", v.describe()))
            .at(span);
    if let Some(held) = Held::of_value(v, None) {
        d = d.help(held.help(if list { crate::types::LIST } else { 0 }));
    } else if let (Some(help), false) = (kinds::build_again_value(v), list) {
        d = d.help(help);
    }
    d.boxed()
}

pub fn truth(v: &Value, span: Span) -> Fallible<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        other => Err(condition_error(other, span)),
    }
}

pub fn condition_error(v: &Value, span: Span) -> Box<Diagnostic> {
    let mut d = Diagnostic::error(
        "E005",
        t!(
            "a condition must be `true` or `false`, but this is {}",
            "une condition doit être `true` ou `false`, mais ceci est {}",
            v.describe()
        ),
    )
    .at(span)
    .label(t!("not a Bool", "pas un Bool"));
    d = match v {
        Value::Int(_) | Value::Big(_) | Value::Float(_) => {
            d.help(t!("compare it explicitly, for example `x != 0` or `x > 0`", "comparez explicitement, par exemple `x != 0` ou `x > 0`"))
        }
        Value::List(_) | Value::Text(_) | Value::Record(_) | Value::Dict(_) | Value::Set(_) => d.help(t!(
            "to test if it is empty, use `is_empty(x)` or `not is_empty(x)`",
            "pour tester si c'est vide, utilisez `is_empty(x)` ou `not is_empty(x)`"
        )),
        Value::Variant(_) => d.help(t!(
            "use `is_some(x)`, `is_ok(x)`, or `match` to look inside",
            "utilisez `is_some(x)`, `is_ok(x)`, ou `match` pour regarder à l'intérieur"
        )),
        _ => d,
    };
    d.boxed()
}

pub fn div_zero(span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E008", t!("division by zero", "division par zéro"))
        .at(span)
        .help(t!(
            "check the divisor first: `if b == 0 then ... else a / b`,\nor return a Result: `if b == 0 then Err(\"division by zero\") else Ok(a / b)`",
            "vérifiez d'abord le diviseur : `if b == 0 then ... else a / b`,\nou renvoyez un Result : `if b == 0 then Err(\"division par zéro\") else Ok(a / b)`"
        ))
        .boxed()
}

pub fn zero_to_negative_power(span: Span) -> Box<Diagnostic> {
    let mut d = div_zero(span);
    d.notes.push(t!("`0 ** -n` is `1 / 0 ** n`", "`0 ** -n` vaut `1 / 0 ** n`"));
    d
}

pub fn arity_error(name: &str, sig: &str, min: usize, max: usize, got: usize, span: Span, def: Option<Span>) -> Box<Diagnostic> {
    let s = if min == 1 { "" } else { "s" };
    let expected = if min == max {
        t!("{min} argument{s}", "{min} argument{s}")
    } else if max == usize::MAX {
        t!("at least {min} argument{s}", "au moins {min} argument{s}")
    } else if max == min + 1 {
        t!("{min} or {max} arguments", "{min} ou {max} arguments")
    } else {
        t!("{min} to {max} arguments", "de {min} à {max} arguments")
    };
    let verb = if got == 1 { "was given" } else { "were given" };
    let given = t!("{got} {verb}", "{got}");
    let mut d =
        Diagnostic::error("E004", t!("`{name}` takes {expected}, but {given}", "`{name}` attend {expected}, mais en a reçu {given}"))
            .at(span)
            .label(t!("{got} argument(s) here", "{got} argument(s) ici"))
            .help(t!("usage: `{sig}`", "utilisation : `{sig}`"));
    if let Some(def) = def {
        d = d.secondary(def, t!("defined here", "définie ici"));
    } else if name == "ask" && got == 1 {
        d.helps.insert(
            0,
            t!(
                "to ask something to the user, write `input(\"Your name? \")`; `ask` asks another program",
                "pour demander quelque chose à l'utilisateur, écrivez `input(\"Votre nom ? \")` ; `ask` demande à un autre programme"
            ),
        );
    }
    d.boxed()
}

fn op_error(op: BinOp, l: &Value, r: &Value, span: Span) -> Box<Diagnostic> {
    let sym = op.symbol();
    let (lt, rt) = (l.type_name(), r.type_name());
    let mut d = Diagnostic::error("E005", t!("cannot use `{sym}` with {lt} and {rt}", "impossible d'utiliser `{sym}` avec {lt} et {rt}"))
        .at(span)
        .label(format!("{} {sym} {}", l.describe(), r.describe()));
    let is_text = |v: &Value| matches!(v, Value::Text(_));
    let is_list = |v: &Value| matches!(v, Value::List(_));
    let is_num = |v: &Value| matches!(v, Value::Int(_) | Value::Big(_) | Value::Float(_));
    let is_dict_or_set = |v: &Value| matches!(v, Value::Dict(_) | Value::Set(_));
    let (ln, rn) = kinds::operands(span);
    let held = Held::of_value(l, ln.clone()).or_else(|| Held::of_value(r, rn.clone()));
    let dates = kinds::date_value(l).zip(kinds::date_value(r));
    if let Some(note) = l.homonym_types(r) {
        d = d.note(note);
    } else if let Some(held) = held {
        let other = if matches!(l, Value::Variant(_)) { r } else { l };
        d = d.help(held.help(crate::types::kind_of(other)));
    } else if let Some(help) = dates.and_then(|(a, b)| kinds::dates(op, ln.clone(), rn, a || b)) {
        d = d.help(help);
    } else if op == BinOp::Add && is_list(l) && is_text(r) {
        d = d.help(add_to_list(ln.filter(|_| kinds::changes_name(span)), kinds::added(span)));
        // `print(names + "!")`.
        if !kinds::changes_name(span) {
            d = d.help(value_in_text());
        }
    } else if op == BinOp::Mul && is_text(l) && is_num(r) && !kinds::after_text(span) {
        d = d.help(convert_first()).help(repeat());
    } else if matches!(op, BinOp::Add | BinOp::Sub) && is_dict_or_set(l) && is_dict_or_set(r) {
        d = d.help(t!(
            "to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`",
            "pour réunir deux ensembles ou deux dictionnaires, utilisez `union(a b)` ; pour retirer l'un de l'autre, `difference(a b)`"
        ));
    } else if op == BinOp::Add && (is_text(l) || is_text(r)) {
        d = d.help(value_in_text());
    } else if op == BinOp::Add && (is_list(l) || is_list(r)) {
        d = d.help(add_to_list(ln.filter(|_| kinds::changes_name(span)), kinds::added(span)));
    } else if op == BinOp::Mul && (is_text(l) || is_list(l)) && is_num(r) {
        d = d.help(repeat());
    } else if (is_text(l) && is_num(r)) || (is_num(l) && is_text(r)) {
        d = d.help(convert_first());
    }
    d.boxed()
}

pub fn value_in_text() -> String {
    t!(
        "to build a text with a value inside, use braces: \"total: {{x}}\"\nor convert the value first: text(x)",
        "pour construire un texte contenant une valeur, utilisez des accolades : \"total : {{x}}\"\nou convertissez d'abord la valeur : text(x)"
    )
}

/// `xs + x` where `xs` is a list. `name`: the one that `xs += x` changes.
pub fn add_to_list(name: Option<String>, x: Option<String>) -> String {
    match name {
        Some(name) => {
            let x = x.unwrap_or_else(|| "x".into());
            t!(
                "to add an element to a list: `{name} = push({name} {x})`",
                "pour ajouter un élément à une liste : `{name} = push({name} {x})`"
            )
        }
        None => t!(
            "to add one element to a list, use `push(list x)` or `[..list x]`",
            "pour ajouter un élément à une liste, utilisez `push(liste x)` ou `[..liste x]`"
        ),
    }
}

pub fn repeat() -> String {
    t!("to repeat a text or a list, use `repeat(x n)`", "pour répéter un texte ou une liste, utilisez `repeat(x n)`")
}

pub fn convert_first() -> String {
    t!(
        "convert the text to a number first, with `int(t)` or `float(t)`",
        "convertissez d'abord le texte en nombre, avec `int(t)` ou `float(t)`"
    )
}

/// Puts a value in a slot, dropping the one it replaces (looked at first:
/// most hold no memory, and are only written over).
#[inline(always)]
pub fn set(slot: &mut Value, v: Value) {
    if matches!(slot, Value::Unit | Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::Symbol(_) | Value::Builtin(_)) {
        std::mem::forget(std::mem::replace(slot, v));
    } else {
        *slot = v;
    }
}

/// `x // n` and `x % n` for `n` greater than 0, rounded down. Most divisions
/// are by 2, or of small numbers, which the machine divides faster.
#[inline(always)]
pub fn div_mod(x: i64, n: i32) -> (i64, i64) {
    let n = n as i64;
    if n & (n - 1) == 0 {
        (x >> n.trailing_zeros(), x & (n - 1))
    } else if let Ok(x) = u32::try_from(x) {
        let n = n as u32;
        ((x / n) as i64, (x % n) as i64)
    } else {
        (x.div_euclid(n), x.rem_euclid(n))
    }
}

/// Two `Float`s added, subtracted or multiplied (`binop` for the rest).
#[inline(always)]
pub fn float_op(op: BinOp, x: f64, y: f64) -> f64 {
    match op {
        BinOp::Add => x + y,
        BinOp::Sub => x - y,
        BinOp::Mul => x * y,
        _ => unreachable!("an operator of `binop`"),
    }
}

/// `binop` on two whole numbers, for the common operators; `None` leaves the
/// other cases and the errors to `binop`.
#[inline(always)]
pub fn int_op(op: BinOp, a: i64, b: i64) -> Option<Value> {
    Some(match op {
        BinOp::Add => Value::Int(a.checked_add(b)?),
        BinOp::Sub => Value::Int(a.checked_sub(b)?),
        BinOp::Mul => Value::Int(a.checked_mul(b)?),
        // Rounded down, and the remainder has the sign of the divisor.
        BinOp::IntDiv if b > 0 => Value::Int(a.div_euclid(b)),
        BinOp::Mod if b > 0 => Value::Int(a.rem_euclid(b)),
        BinOp::Eq => Value::Bool(a == b),
        BinOp::Ne => Value::Bool(a != b),
        BinOp::Lt => Value::Bool(a < b),
        BinOp::Le => Value::Bool(a <= b),
        BinOp::Gt => Value::Bool(a > b),
        BinOp::Ge => Value::Bool(a >= b),
        _ => return None,
    })
}

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Int(n) => Some(*n as f64),
        Value::Big(n) => Some(n.to_f64()),
        Value::Float(f) => Some(*f),
        _ => None,
    }
}

pub fn binop(op: BinOp, l: &Value, r: &Value, span: Span) -> Fallible<Value> {
    use Value::*;
    match op {
        BinOp::Eq => return Ok(Bool(l.equals(r))),
        BinOp::Ne => return Ok(Bool(!l.equals(r))),
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let Some(o) = l.compare(r) else {
                if [l, r].iter().any(|v| matches!(v, Float(f) if f.is_nan())) {
                    return Err(Diagnostic::error(
                        "E005",
                        t!("`nan` (not a number) cannot be compared", "`nan` (pas un nombre) ne peut pas être comparé"),
                    )
                    .at(span)
                    .label(format!("{} {} {}", l.describe(), op.symbol(), r.describe()))
                    .help(t!(
                        "`nan` is the result of a calculation that has none, like `0.0 * inf`: check where this value comes from",
                        "`nan` est le résultat d'un calcul qui n'en a pas, comme `0.0 * inf` : vérifiez d'où vient cette valeur"
                    ))
                    .boxed());
                }
                let mut d = op_error(op, l, r, span);
                let held = |v| Held::of_value(v, None).is_some();
                if l.type_name() != r.type_name() && !held(l) && !held(r) {
                    d.helps.push(t!(
                        "only values of the same kind can be compared",
                        "seules des valeurs de même nature peuvent être comparées"
                    ));
                }
                return Err(d);
            };
            use std::cmp::Ordering::*;
            return Ok(Bool(match op {
                BinOp::Lt => o == Less,
                BinOp::Le => o != Greater,
                BinOp::Gt => o == Greater,
                _ => o != Less,
            }));
        }
        _ => {}
    }
    match (l, r) {
        (Int(a), Int(b)) => {
            let (a, b) = (*a, *b);
            let res = match op {
                BinOp::Add => a.checked_add(b),
                BinOp::Sub => a.checked_sub(b),
                BinOp::Mul => a.checked_mul(b),
                BinOp::Div => {
                    if b == 0 {
                        return Err(div_zero(span));
                    }
                    return Ok(Float(a as f64 / b as f64));
                }
                BinOp::IntDiv => {
                    if b == 0 {
                        return Err(div_zero(span));
                    }
                    // Only `i64::MIN // -1` does not fit.
                    a.checked_div(b).map(|q| if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q })
                }
                BinOp::Mod => {
                    if b == 0 {
                        return Err(div_zero(span));
                    }
                    if b == -1 {
                        // The remainder is always 0 (and i64::MIN % -1 would overflow).
                        return Ok(Int(0));
                    }
                    a.checked_rem(b).map(|m| if m != 0 && ((m < 0) != (b < 0)) { m + b } else { m })
                }
                BinOp::Pow => {
                    if b < 0 {
                        if a == 0 {
                            return Err(zero_to_negative_power(span));
                        }
                        return Ok(Float((a as f64).powf(b as f64)));
                    }
                    match a {
                        // These never grow, whatever the exponent.
                        0 => Some(if b == 0 { 1 } else { 0 }),
                        1 => Some(1),
                        -1 => Some(if b % 2 == 0 { 1 } else { -1 }),
                        _ => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)),
                    }
                }
                _ => unreachable!(),
            };
            match res {
                Some(n) => Ok(Int(n)),
                // Too large for 64 bits: computed with large numbers.
                None => whole::binop(op, l, r, span),
            }
        }
        (Int(_) | Big(_), Int(_) | Big(_)) => whole::binop(op, l, r, span),
        (Int(_) | Big(_) | Float(_), Int(_) | Big(_) | Float(_)) => {
            let (a, b) = (num(l).unwrap(), num(r).unwrap());
            Ok(Float(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => {
                    if b == 0.0 {
                        return Err(div_zero(span));
                    }
                    a / b
                }
                BinOp::IntDiv => {
                    if b == 0.0 {
                        return Err(div_zero(span));
                    }
                    (a / b).floor()
                }
                BinOp::Mod => {
                    if b == 0.0 {
                        return Err(div_zero(span));
                    }
                    // Exact, and with the sign of `b`: `-1.5 % 2.0` is 0.5, `5.0 % inf` is 5.0.
                    let m = a % b;
                    if m != 0.0 && (m < 0.0) != (b < 0.0) {
                        m + b
                    } else {
                        m
                    }
                }
                BinOp::Pow => {
                    if a == 0.0 && b < 0.0 {
                        return Err(zero_to_negative_power(span));
                    }
                    if a < 0.0 && b.is_finite() && b.fract() != 0.0 {
                        return Err(Diagnostic::error(
                            "E023",
                            t!(
                                "a negative number ({}) to a fractional power ({}) has no value among real numbers",
                                "un nombre négatif ({}) à une puissance non entière ({}) n'a pas de valeur parmi les nombres réels",
                                fmt_float(a),
                                fmt_float(b)
                            ),
                        )
                        .at(span)
                        .help(t!(
                            "use `abs(x) ** p` for the power of its absolute value",
                            "utilisez `abs(x) ** p` pour la puissance de sa valeur absolue"
                        ))
                        .boxed());
                    }
                    a.powf(b)
                }
                _ => unreachable!(),
            }))
        }
        (Text(a), Text(b)) if op == BinOp::Add => {
            if a.len() + b.len() > MAX_TEXT {
                return Err(too_big(false, span));
            }
            Ok(Text(a.concat(b)))
        }
        // `"age: " + 36` is `"age: 36"`.
        (Text(_), Int(_) | Big(_) | Float(_)) if op == BinOp::Add => binop(op, l, &Value::text(&r.display()), span),
        (Int(_) | Big(_) | Float(_), Text(_)) if op == BinOp::Add => binop(op, &Value::text(&l.display()), r, span),
        (List(a), List(b)) if op == BinOp::Add => {
            if a.len() + b.len() > MAX_LIST {
                return Err(too_big(true, span));
            }
            Ok(List(a.concat(b.as_slice())))
        }
        _ => Err(op_error(op, l, r, span)),
    }
}

/// What a `for` goes through for `a..b` without making the list: the last
/// number and the first one. `None`: `range` makes the list, or the error.
#[inline(always)]
pub fn turns(a: &Value, b: &Value) -> Option<(i64, i64)> {
    match (a, b) {
        // (The number after the last one is a whole number of 64 bits too.)
        (Value::Int(a), Value::Int(b)) if b.saturating_sub(*a) < MAX_RANGE && *b < i64::MAX => Some((*b, *a)),
        _ => None,
    }
}

pub fn range(a: &Value, b: &Value, span: Span) -> Fallible<Value> {
    if let (Value::Int(a), Value::Int(b)) = (a, b) {
        if b < a {
            return Ok(Value::list(Vec::new()));
        }
        if b.saturating_sub(*a) < MAX_RANGE {
            return Ok(Value::list((*a..=*b).map(Value::Int).collect()));
        }
    }
    match (whole::big(a), whole::big(b)) {
        (Some(a), Some(b)) => {
            if b < a {
                return Ok(Value::list(Vec::new()));
            }
            let one = BigInt::from_i64(1);
            let size = b.sub(&a).add(&one);
            match size.to_i64() {
                Some(n) if n <= MAX_RANGE => {
                    // Large numbers, but not many of them.
                    let mut n_items = Vec::with_capacity(n as usize);
                    let mut x = a.into_owned();
                    for _ in 0..n {
                        let next = x.add(&one);
                        n_items.push(whole::value(x));
                        x = next;
                    }
                    Ok(Value::list(n_items))
                }
                _ => Err(Diagnostic::error(
                    "E023",
                    t!("this range is too large ({} elements)", "cet intervalle est trop grand ({} éléments)", size),
                )
                .at(span)
                .help(t!(
                    "ranges are lists: keep them under {MAX_RANGE} elements",
                    "les intervalles sont des listes : gardez-les sous {MAX_RANGE} éléments"
                ))
                .boxed()),
            }
        }
        _ => Err(Diagnostic::error(
            "E005",
            t!(
                "a range needs whole numbers, but got {} and {}",
                "un intervalle a besoin de nombres entiers, mais a reçu {} et {}",
                a.describe(),
                b.describe()
            ),
        )
        .at(span)
        .help(
            match (a, b) {
                (Value::Float(_), _) => kinds::whole_number(None, kinds::range_side(span, true)),
                (_, Value::Float(_)) => kinds::whole_number(None, kinds::range_side(span, false)),
                _ => Held::of_value(a, kinds::range_side(span, true))
                    .or_else(|| Held::of_value(b, kinds::range_side(span, false)))
                    .map(|h| h.help(crate::types::INT)),
            }
            .unwrap_or_else(|| {
                t!("example: `1..10` is the list of the numbers from 1 to 10", "exemple : `1..10` est la liste des nombres de 1 à 10")
            }),
        )
        .boxed()),
    }
}

/// The help for `record[:name]`: a symbol is not the name of a field.
pub fn symbol_field_help(field: &str, record: Option<&str>) -> String {
    let r = record.map_or_else(|| t!("record", "enregistrement"), str::to_string);
    t!(
        "`:{field}` is a symbol, not a text: write `{r}.{field}` or `{r}[\"{field}\"]`, or `get({r} \"{field}\")` to receive an Option",
        "`:{field}` est un symbole, pas un texte : écrivez `{r}.{field}` ou `{r}[\"{field}\"]`, ou `get({r} \"{field}\")` pour obtenir une Option"
    )
}

#[inline(never)]
pub fn index(o: &Value, i: &Value, span: Span, idx_span: Span) -> Fallible<Value> {
    let out_of_range = |n: &dyn std::fmt::Display, len: usize, what: String| {
        let mut d = Diagnostic::error("E007", t!("index {n} is out of range: {what}", "l'indice {n} est hors limites : {what}"))
            .at(idx_span)
            .label(t!("no element here", "aucun élément ici"));
        if len > 0 && n.to_string() == len.to_string() {
            let list = Span { end: idx_span.start.saturating_sub(1).max(span.start), ..span };
            d.helps.extend(kinds::past_the_end(kinds::written(list).as_deref(), kinds::written(idx_span).as_deref()));
        }
        if len > 0 {
            d = d.help(t!(
                "valid indices go from 0 to {} (or -1 for the last element)",
                "les indices valides vont de 0 à {} (ou -1 pour le dernier élément)",
                len - 1
            ));
        }
        d.help(t!(
            "to get an Option instead of an error, use `get(x {n})`",
            "pour obtenir une Option au lieu d'une erreur, utilisez `get(x {n})`"
        ))
        .boxed()
    };
    match (o, i) {
        (Value::List(l), Value::Int(n)) => {
            let len = l.len();
            match resolve_index(*n, len) {
                Some(k) => Ok(l.as_slice()[k].clone()),
                None => Err(out_of_range(
                    n,
                    len,
                    if len == 0 {
                        t!("the list is empty", "la liste est vide")
                    } else {
                        t!("the list has {len} element(s)", "la liste a {len} élément(s)")
                    },
                )),
            }
        }
        (Value::Text(s), Value::Int(n)) => {
            let len = s.chars().count();
            match resolve_index(*n, len) {
                Some(k) => Ok(Value::text(&s.chars().nth(k).unwrap().to_string())),
                None => Err(out_of_range(
                    n,
                    len,
                    if len == 0 {
                        t!("the text is empty", "le texte est vide")
                    } else {
                        t!("the text has {len} character(s)", "le texte a {len} caractère(s)")
                    },
                )),
            }
        }
        (Value::List(l), Value::Big(n)) => {
            Err(out_of_range(n, l.len(), t!("the list has {} element(s)", "la liste a {} élément(s)", l.len())))
        }
        (Value::Text(s), Value::Big(n)) => {
            let len = s.chars().count();
            Err(out_of_range(n, len, t!("the text has {len} character(s)", "le texte a {len} caractère(s)")))
        }
        (Value::Record(r), Value::Text(k)) => r.get(k).cloned().ok_or_else(|| {
            let mut d = Diagnostic::error("E010", t!("this record has no field `{k}`", "cet enregistrement n'a pas de champ `{k}`"));
            d.helps.extend(crate::hints::counting(idx_span));
            d.at(idx_span)
                .help(t!(
                    "use `get(record key)` to receive an Option instead",
                    "utilisez `get(enregistrement clé)` pour obtenir une Option à la place"
                ))
                .boxed()
        }),
        (Value::Record(_), k) => {
            let d = Diagnostic::error(
                "E005",
                t!("the name of a field must be a text, but got {}", "le nom d'un champ doit être un texte, mais a reçu {}", k.describe()),
            )
            .at(idx_span);
            Err(match k {
                Value::Symbol(s) => d.help(symbol_field_help(&s.name(), None)),
                _ => d.help(t!(
                    "read a field with `record[\"name\"]` or `record.name`",
                    "lisez un champ avec `enregistrement[\"nom\"]` ou `enregistrement.nom`"
                )),
            }
            .boxed())
        }
        (Value::Dict(m), k) => {
            let found = if crate::dict::bad_key(k).is_none() { m.get(k) } else { None };
            found.cloned().ok_or_else(|| {
                let mut d =
                    Diagnostic::error("E010", t!("this dict has no key {}", "ce dictionnaire n'a pas de clé {}", k.repr())).at(idx_span);
                d.helps.extend(crate::hints::counting(idx_span));
                // `:a` for `"a"`, or `"a"` for `:a`.
                let other = match k {
                    Value::Symbol(s) => Some(Value::text(&s.name())),
                    Value::Text(t) if crate::lexer::is_symbol_name(t) => Some(Value::Symbol(Sym::new(t))),
                    _ => None,
                };
                if let Some(other) = other.filter(|o| m.get(o).is_some()) {
                    let (key, shown) = (k.repr(), other.repr());
                    d = d.help(t!(
                        "the dict has the key {shown}, which is not the same key as {key}: write `[{shown}]`",
                        "le dictionnaire a la clé {shown}, qui n'est pas la même clé que {key} : écrivez `[{shown}]`"
                    ));
                }
                d.help(t!(
                    "use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first",
                    "utilisez `get(dico clé)` pour obtenir une Option à la place, ou `contains(dico clé)` pour vérifier d'abord"
                ))
                .boxed()
            })
        }
        (Value::List(_) | Value::Text(_), other) => {
            let mut d = Diagnostic::error(
                "E005",
                t!(
                    "an index must be a whole number (Int), but got {}",
                    "un indice doit être un nombre entier (Int), mais a reçu {}",
                    other.describe()
                ),
            )
            .at(idx_span);
            if let Value::Float(_) = other {
                d.helps.extend(kinds::whole_number(None, kinds::written(idx_span)));
            } else if let Some(held) = Held::of_value(other, kinds::written(idx_span)) {
                d = d.help(held.help(crate::types::INT));
            }
            Err(d.boxed())
        }
        (other, _) => {
            let list = Span { end: idx_span.start.saturating_sub(1).max(span.start), ..span };
            let held = Held::of_value(other, kinds::written(list));
            let mut d = Diagnostic::error("E005", t!("cannot use `[...]` on {}", "impossible d'utiliser `[...]` sur {}", other.describe()))
                .at(span);
            d.helps.extend(held.map(|h| h.help(if matches!(i, Value::Int(_)) { crate::types::LIST } else { 0 })));
            Err(d
                .help(t!(
                    "`[...]` works on lists, texts, records and dicts",
                    "`[...]` fonctionne sur les listes, les textes, les enregistrements et les dictionnaires"
                ))
                .boxed())
        }
    }
}

/// Turns a possibly negative index into a position, if it is in range.
pub fn resolve_index(n: i64, len: usize) -> Option<usize> {
    let len = len as i64;
    let k = if n < 0 { len + n } else { n };
    if k >= 0 && k < len {
        Some(k as usize)
    } else {
        None
    }
}

/// The function that stands for the `async fn` `def` (whose body is stored as
/// `body`): `fn name(#a0, #a1...) = #spawn("#async.name", [#a0, #a1...])`.
fn async_starter(def: &Rc<FnDef>, body: Sym) -> Rc<FnDef> {
    use crate::ast::{Clause, Expr, ExprKind, ListItem, PatKind, Pattern};
    let span = def.span;
    let params: Vec<Sym> = (0..def.arity).map(|i| Sym::new(&format!("#a{i}"))).collect();
    let var = |s: Sym| Expr::new(ExprKind::Var(s), span);
    let args = Expr::new(ExprKind::List(params.iter().map(|&p| ListItem::One(var(p))).collect()), span);
    let name = Expr::new(ExprKind::Text(Rc::from(&*body.name())), span);
    let call = Expr::new(ExprKind::Call(Box::new(var(Sym::new(crate::tasks::SPAWN_NAME))), vec![name, args]), span);
    // A value that the call does not give is not given to the task either.
    let none = |d: &Expr| Expr::new(ExprKind::Symbol(Sym::new(crate::tasks::NOT_GIVEN)), d.span);
    let clause = Clause {
        params: params.iter().map(|&p| Pattern::new(PatKind::Bind(p), span)).collect(),
        defaults: def.defaults().iter().map(none).collect(),
        guard: None,
        body: call,
        span,
        ret: None,
    };
    Rc::new(FnDef { name: def.name, clauses: vec![Rc::new(clause)], arity: def.arity, doc: def.doc.clone(), span, is_async: true })
}
