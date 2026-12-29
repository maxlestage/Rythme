//! `async fn` and `await`: tasks that run at the same time as the program.
//!
//! Calling an `async fn` starts it and gives a `Task` at once; `await task`
//! waits for its result. Rythme values never change and a function changes
//! nothing outside of it, so tasks can run on other threads without any
//! lock: each worker thread has an interpreter of its own, with the program
//! loaded, and tasks send it their arguments and get their results back as
//! copies. A task also comes with the values of the top level that its code
//! reads, as they are when it is called: the workers run no line of the
//! program by themselves (a second `input` or `random` would not give the
//! same value). One that holds a function cannot be sent: when nothing
//! changes it, the worker makes it itself from its definition.
//!
//! Where threads are not available (WebAssembly, the REPL) or a value can
//! neither be sent nor made again, the task runs at once, on the calling
//! thread: the result is the same, only the waiting changes. So does a task
//! started by a task, unless the code of that one uses `await_for`,
//! `await_first`, `cancel` or channels, which mean nothing in place
//! (`starts_apart`).
//!
//! `pool` has the threads, `work` what a running task is and how it stops,
//! `channel` the channels, `group` what tells a wait without an end.

// In WebAssembly there are no threads: tasks run when they are called, and
// what sends them elsewhere is not used.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::builtins::{Builtin, Category};
use crate::diagnostic::{Diagnostic, Fallible};
use crate::interp::Interp;
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::{CtorInfo, Fields, Record, Shape, Value, Variant};

mod channel;
mod group;
#[cfg(not(target_arch = "wasm32"))]
mod pool;
mod work;

pub use channel::{channel, close, is_channel, next_turn, numbered, receive, send};

use work::Work;
pub use work::{rest, stopped, Flag};

/// The threads of a program, however many of its tasks wait.
const MOST_THREADS: usize = 64;

/// The name of the hidden built-in that the code of an `async fn` calls to
/// start its task (a name no program can write).
pub const SPAWN_NAME: &str = "#spawn";

/// The value, for the code of an `async fn`, of a parameter that the call
/// leaves to its default value (a symbol no program can write).
pub const NOT_GIVEN: &str = "#default";

/// The name the body of the `async fn` `name` (as stored) is kept under.
pub fn body_name(stored: Sym) -> Sym {
    Sym::new(&format!("#async.{}", stored.name()))
}

/// Called by the code of every `async fn`: `#spawn("#async.name", [args])`.
pub static SPAWN: Builtin = Builtin {
    name: SPAWN_NAME,
    sig: "#spawn(name args)",
    min: 2,
    // (In machine code, the function of this name too: see `ast::async_starter`.)
    max: 3,
    cat: Category::Basics,
    en: "Starts the task of an `async fn` (used by the code of `async fn`).",
    fr: "Démarre la tâche d'une `async fn` (utilisé par le code des `async fn`).",
    example: "",
    func: spawn,
};

// ----- values that travel between threads -----------------------------------

/// A copy of a value that can be sent to another thread: everything but the
/// functions of the program (they may hold values of their interpreter) and
/// the tasks that still run.
enum Plain {
    Unit,
    Bool(bool),
    Int(i64),
    Big(String),
    Float(f64),
    Symbol(String),
    Text(String),
    List(Vec<Plain>),
    Record(Vec<(String, Plain)>),
    Variant(String, Vec<Plain>),
    Dict(Vec<(Plain, Plain)>),
    Set(Vec<Plain>),
    Builtin(&'static Builtin),
    /// A constructor with fields, not called: `Some`.
    Ctor(String),
    Channel(Arc<channel::Chan>),
    /// A finished task.
    Task(Box<Result<Plain, Failure>>),
}

/// Why a value cannot be sent.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stuck {
    /// It holds a function, and always will.
    Function,
    /// It holds a task that still runs.
    Running,
    /// It has too many levels.
    Deep,
}

/// The value as a `Plain`, when it can be sent.
fn plain(it: &Interp, v: &Value) -> Result<Plain, Stuck> {
    if it.stack_too_deep() {
        return Err(Stuck::Deep);
    }
    let all = |vs: &mut dyn Iterator<Item = &Value>| vs.map(|v| plain(it, v)).collect::<Result<Vec<_>, _>>();
    Ok(match v {
        Value::Unit => Plain::Unit,
        Value::Bool(b) => Plain::Bool(*b),
        Value::Int(n) => Plain::Int(*n),
        Value::Big(n) => Plain::Big(n.to_string()),
        Value::Float(x) => Plain::Float(*x),
        Value::Symbol(s) => Plain::Symbol(s.name().to_string()),
        Value::Text(t) => Plain::Text(t.as_str().to_string()),
        Value::List(l) => Plain::List(all(&mut l.iter())?),
        Value::Record(r) => Plain::Record(r.iter().map(|(k, v)| Ok((k.to_string(), plain(it, v)?))).collect::<Result<_, _>>()?),
        Value::Variant(var) if is_task(var) => {
            // (Its result is copied once `TASKS` is free again: it may be a task too.)
            let done = match var.fields.first() {
                Some(Value::Int(id)) => TASKS.with(|t| match t.borrow().get(*id as u32) {
                    Some(State::Done(v)) => Ok(Ok(v.clone())),
                    Some(State::Failed(f)) => Ok(Err(f.clone())),
                    _ => Err(Stuck::Running),
                })?,
                _ => return Err(Stuck::Running),
            };
            Plain::Task(Box::new(match done {
                Ok(v) => Ok(plain(it, &v)?),
                Err(f) => Err(f),
            }))
        }
        Value::Variant(var) => match channel::of_variant(var) {
            Some(c) => Plain::Channel(c),
            None => Plain::Variant(var.ctor.id.name().to_string(), all(&mut var.fields.iter())?),
        },
        Value::Dict(m) => Plain::Dict(m.iter().map(|(k, v)| Ok((plain(it, k)?, plain(it, v)?))).collect::<Result<_, _>>()?),
        Value::Set(m) => Plain::Set(all(&mut m.keys())?),
        Value::Builtin(b) => Plain::Builtin(b),
        Value::Ctor(c) => Plain::Ctor(c.id.name().to_string()),
        Value::Func(_) => return Err(Stuck::Function),
    })
}

/// The value a `Plain` stands for, in the interpreter `it`.
fn value(it: &Interp, p: &Plain) -> Value {
    match p {
        Plain::Unit => Value::Unit,
        Plain::Bool(b) => Value::Bool(*b),
        Plain::Int(n) => Value::Int(*n),
        Plain::Big(s) => match crate::bigint::BigInt::parse(s, 10) {
            Some(Ok(n)) => Value::Big(Rc::new(n)),
            _ => Value::Unit,
        },
        Plain::Float(x) => Value::Float(*x),
        Plain::Symbol(s) => Value::Symbol(Sym::new(s)),
        Plain::Text(s) => Value::text(s),
        Plain::List(xs) => Value::list(xs.iter().map(|x| value(it, x)).collect()),
        Plain::Record(fields) => {
            let keys = fields.iter().map(|(k, _)| Rc::from(k.as_str())).collect();
            let vals = fields.iter().map(|(_, v)| value(it, v)).collect();
            Value::Record(Rc::new(Record::with_shape(Rc::new(Shape::new(keys)), vals)))
        }
        Plain::Variant(id, fields) => {
            let fields: Fields = fields.iter().map(|x| value(it, x)).collect();
            match ctor(it, id) {
                Some(ctor) => Value::Variant(Rc::new(Variant { ctor, fields })),
                None => Value::Unit,
            }
        }
        Plain::Dict(pairs) => Value::Dict(crate::dict::Map::from_pairs(pairs.iter().map(|(k, v)| (value(it, k), value(it, v))).collect())),
        Plain::Set(keys) => Value::Set(crate::dict::Map::from_pairs(keys.iter().map(|k| (value(it, k), Value::Unit)).collect())),
        Plain::Builtin(b) => Value::Builtin(b),
        Plain::Ctor(id) => ctor(it, id).map_or(Value::Unit, Value::Ctor),
        Plain::Channel(c) => channel::value_of(c),
        Plain::Task(done) => new_task(match &**done {
            Ok(v) => State::Done(value(it, v)),
            Err(f) => State::Failed(f.clone()),
        }),
    }
}

/// The constructor stored as `id` in the interpreter: `Some`, `Ok`, a
/// constructor of the program.
fn ctor(it: &Interp, id: &str) -> Option<Rc<CtorInfo>> {
    let found = it.types.values().flatten().find(|c| &*c.id.name() == id).cloned();
    found.or_else(|| match it.globals.get(&Sym::new(id))? {
        Value::Ctor(c) => Some(c.clone()),
        Value::Variant(v) if v.fields.is_empty() => Some(v.ctor.clone()),
        _ => None,
    })
}

// ----- tasks ------------------------------------------------------------------

/// What `await` gets from a task that stopped with an error.
#[derive(Clone)]
struct Failure {
    code: &'static str,
    message: String,
    /// The whole message, with its place in the program.
    shown: String,
    /// The task was stopped: by `cancel`, or because it was too long.
    stopped: bool,
}

impl Failure {
    fn new(message: String) -> Failure {
        Failure { code: "E023", message, shown: String::new(), stopped: false }
    }
}

fn cancelled() -> Failure {
    Failure { stopped: true, ..Failure::new(t!("this task was cancelled", "cette tâche a été annulée")) }
}

/// The error that ends the code of a task asked to stop.
#[cold]
pub fn stopped_here(span: Span) -> Box<Diagnostic> {
    Diagnostic::error("E023", cancelled().message).at(span).boxed()
}

/// After a wait: an error when the task was asked to stop meanwhile.
pub fn go_on(span: Span) -> Fallible<()> {
    if stopped() {
        return Err(stopped_here(span));
    }
    Ok(())
}

/// This thread runs a task, which may be asked to stop.
pub fn inside() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    return pool::in_worker();
    #[cfg(target_arch = "wasm32")]
    false
}

/// Runs `wait`, which waits for something else than a core: another task may
/// compute meanwhile.
pub fn waiting<A>(wait: impl FnOnce() -> A) -> A {
    #[cfg(not(target_arch = "wasm32"))]
    return pool::waiting(wait);
    #[cfg(target_arch = "wasm32")]
    wait()
}

enum State {
    Done(Value),
    Failed(Failure),
    Running(Arc<Work>),
}

impl State {
    /// Nothing else than a value of the program needs it.
    fn is_over(&self) -> bool {
        match self {
            State::Running(w) => w.is_finished(),
            _ => true,
        }
    }
}

/// What the values `Task(n)` or `Channel(n)` of this thread stand for, by
/// their number, as long as one of them is there: a server that starts a task
/// for each request does not keep all their results.
struct Table<S> {
    held: HashMap<u32, (S, Weak<Variant>)>,
    /// How many it may hold before it looks for those that are gone.
    most: usize,
}

impl<S> Default for Table<S> {
    fn default() -> Table<S> {
        Table { held: HashMap::new(), most: 256 }
    }
}

impl<S> Table<S> {
    /// The value `ctor(n)`, which stands for `state`. `gone`: may this one be
    /// forgotten when no value stands for it?
    fn put(&mut self, n: u32, state: S, ctor: Rc<CtorInfo>, gone: impl Fn(&S) -> bool) -> Value {
        if self.held.len() >= self.most {
            self.held.retain(|_, (s, v)| v.strong_count() > 0 || !gone(s));
            self.most = 256.max(self.held.len() * 2);
        }
        let v = Rc::new(Variant { ctor, fields: Fields::one(Value::Int(n.into())) });
        self.held.insert(n, (state, Rc::downgrade(&v)));
        Value::Variant(v)
    }

    /// The value that stands for this number already.
    fn value(&self, n: u32) -> Option<Value> {
        self.held.get(&n).and_then(|(_, v)| v.upgrade()).map(Value::Variant)
    }

    fn get(&self, n: u32) -> Option<&S> {
        self.held.get(&n).map(|(s, _)| s)
    }

    fn get_mut(&mut self, n: u32) -> Option<&mut S> {
        self.held.get_mut(&n).map(|(s, _)| s)
    }
}

thread_local! {
    static TASKS: RefCell<Table<State>> = RefCell::default();
    static NEXT_TASK: Cell<u32> = const { Cell::new(0) };
}

/// The constructor of the values `Task(n)` or `Channel(n)` (not a global
/// name: they cannot be made by hand).
fn hidden_ctor(name: &str) -> Rc<CtorInfo> {
    let name = Sym::new(name);
    Rc::new(CtorInfo {
        type_name: name,
        name,
        id: name,
        type_id: name,
        fields: vec![Sym::new("id")],
        quick: 1,
        rule: None,
        index: 0,
        doc: None,
    })
}

fn task_ctor() -> Rc<CtorInfo> {
    thread_local! {
        static CTOR: Rc<CtorInfo> = hidden_ctor("Task");
    }
    CTOR.with(Rc::clone)
}

/// (A type of the program may have a constructor named `Task` too.)
fn is_task(v: &Variant) -> bool {
    Rc::ptr_eq(&v.ctor, &task_ctor())
}

fn new_task(state: State) -> Value {
    let id = NEXT_TASK.replace(NEXT_TASK.get().wrapping_add(1));
    TASKS.with(|t| t.borrow_mut().put(id, state, task_ctor(), State::is_over))
}

/// `#spawn(name, args)`: runs the body of an `async fn` as a task.
fn spawn(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (Value::Text(name), Value::List(args)) = (&a[0], &a[1]) else {
        return Ok(Value::Unit);
    };
    let name = Sym::new(name.as_str());
    // The last ones, which the task computes itself.
    let not_given = |a: &Value| matches!(a, Value::Symbol(s) if *s == Sym::new(NOT_GIVEN));
    let args: Vec<Value> = args.iter().take_while(|a| !not_given(a)).cloned().collect();
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(work) = start(it, name, &args) {
        return Ok(new_task(State::Running(work)));
    }
    // No other thread: the task runs now, and `await` gives its result.
    match run_body(it, name, args, span) {
        Ok(v) => Ok(new_task(State::Done(v))),
        Err(d) => Ok(new_task(State::Failed(failure(&d)))),
    }
}

/// Runs the body of a task, stored as `name`, on this thread.
fn run_body(it: &mut Interp, name: Sym, args: Vec<Value>, span: Span) -> Fallible<Value> {
    let body = it.globals.get(&name).cloned().unwrap_or(Value::Unit);
    match HOST.get() {
        Some(host) => (host.run)(it, body, args, span),
        None => it.call(body, args, span),
    }
}

pub fn is_a_task(v: &Value) -> bool {
    matches!(v, Value::Variant(var) if is_task(var))
}

/// A value of the program that hides what it stands for: a `Task`, a `Channel`.
pub fn is_hidden(v: &Value) -> bool {
    is_a_task(v) || is_channel(v)
}

// ----- the programs of machine code ---------------------------------------------

/// Something of a program that another thread may have.
pub type Own = Arc<dyn std::any::Any + Send + Sync>;

/// What a task reads, by name, and whether its own tasks run apart.
pub type Read = (Vec<(String, Own)>, bool);

/// How a program that keeps its values outside of the interpreter (the
/// machine code of `rythme build --native`) runs its tasks.
pub struct Host {
    /// Runs the body of a task.
    pub run: fn(&mut Interp, Value, Vec<Value>, Span) -> Fallible<Value>,
    /// What the task whose body is stored under this name reads; `None`: the
    /// task must run in place.
    pub read: fn(&Interp, Sym) -> Option<Read>,
}

static HOST: std::sync::OnceLock<Host> = std::sync::OnceLock::new();

/// For the whole life of the process.
pub fn set_host(host: Host) {
    let _ = HOST.set(host);
}

/// The copy of a value, for another thread.
pub struct Carried(Plain);

pub fn carry(it: &Interp, v: &Value) -> Option<Carried> {
    plain(it, v).ok().map(Carried)
}

pub fn carried(it: &Interp, c: &Carried) -> Value {
    value(it, &c.0)
}

/// Starts the task on another thread; `None` when it must run in place.
#[cfg(not(target_arch = "wasm32"))]
fn start(it: &Interp, name: Sym, args: &[Value]) -> Option<Arc<Work>> {
    if it.is_alone() || it.pure_only {
        return None;
    }
    let inner = pool::in_worker();
    let known = if inner { Some((pool::values_here()?, true)) } else { None };
    if !inner && PROGRAM.with(|c| c.borrow().is_none()) {
        return None;
    }
    let args = args.iter().map(|a| plain(it, a)).collect::<Result<Vec<_>, _>>().ok()?;
    let (values, apart) = match known {
        Some(known) => known,
        None => {
            let (values, apart) = match HOST.get() {
                Some(host) => {
                    let (values, apart) = (host.read)(it, name)?;
                    (values.into_iter().map(|(name, v)| (name, Given::Own(v))).collect(), apart)
                }
                None => values_read(it, name)?,
            };
            (Arc::new(values), apart)
        }
    };
    let work = Arc::new(Work::default());
    let job = pool::Job { work: work.clone(), name: name.name().to_string(), args, values, apart, alive: group::Alive::new() };
    if inner {
        work::me().started(&work);
    }
    pool::submit(job, it.sandboxed).then_some(work)
}

/// How a worker gets the value of a name of the top level.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
enum Given {
    /// A copy, shared by the tasks that read it.
    Value(Arc<Plain>),
    /// The name has no value yet.
    Nothing,
    /// The worker makes it from its definition.
    Made,
    /// See `Host`.
    Own(Own),
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// The copies already made, and the values they are copies of: a table
    /// that a thousand tasks read is copied once (`None`: it cannot be).
    static SENT: RefCell<crate::symbol::SymMap<(Value, Option<Arc<Plain>>)>> = RefCell::default();
}

/// The copy of the value of the name `s`: the one made for an earlier task,
/// when the name still has the same value.
#[cfg(not(target_arch = "wasm32"))]
fn copied(it: &Interp, s: Sym, v: &Value) -> Option<Arc<Plain>> {
    let known = SENT.with(|m| m.borrow().get(&s).filter(|(old, _)| old.is_same(v)).map(|(_, p)| p.clone()));
    if let Some(known) = known {
        return known;
    }
    let p = match plain(it, v) {
        Ok(p) => Some(Arc::new(p)),
        // The task it holds may be finished next time.
        Err(Stuck::Running) => return None,
        Err(Stuck::Function | Stuck::Deep) => None,
    };
    SENT.with(|m| m.borrow_mut().insert(s, (v.clone(), p.clone())));
    p
}

/// The values of the top level that the body of the task `name` may read, in
/// the functions it calls too, as they are now; `None` when a worker cannot
/// have one of them. And whether this code uses a function that only means
/// something for a task that runs apart (`starts_apart`).
#[cfg(not(target_arch = "wasm32"))]
fn values_read(it: &Interp, name: Sym) -> Option<(Vec<(String, Given)>, bool)> {
    let mut values = Vec::new();
    let mut made = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![name];
    let mut apart = false;
    while let Some(s) = todo.pop() {
        if !seen.insert(s) {
            continue;
        }
        let Some(v) = it.globals.get(&s) else {
            values.push((s.name().to_string(), Given::Nothing));
            continue;
        };
        if it.bound.contains_key(&s) {
            match copied(it, s, v) {
                Some(p) => values.push((s.name().to_string(), Given::Value(p))),
                None => {
                    let d = it.made_again(s)?;
                    todo.extend(d.names.iter().copied());
                    made.push((d.order, s));
                }
            }
        } else if let Value::Func(f) = v {
            f.code.names(&mut todo);
            // The body of an `async fn`, which its code calls by a text.
            todo.extend(Some(body_name(s)).filter(|b| it.globals.contains_key(b)));
        } else if let Value::Builtin(b) = v {
            apart |= starts_apart(b);
        }
    }
    // In the order of the program: a definition may use those before it.
    made.sort_unstable_by_key(|(order, _)| *order);
    values.extend(made.into_iter().map(|(_, s)| (s.name().to_string(), Given::Made)));
    Some((values, apart))
}

/// A task whose code uses one of these starts its own tasks on threads. The
/// others run theirs in place, one after the other, as they did before these
/// functions existed: what they print comes in the same order.
#[cfg(not(target_arch = "wasm32"))]
pub fn starts_apart(b: &Builtin) -> bool {
    matches!(b.name, "await_for" | "await_first" | "cancel" | "channel" | "send" | "receive" | "close")
}

fn failure(d: &Diagnostic) -> Failure {
    let mut d = d.clone();
    // The call that started the task has its place at the `await`.
    d.trace.retain(|(_, at)| *at != Span::default());
    Failure { code: d.code, message: d.message.clone(), shown: d.render(false), stopped: false }
}

/// The task a value stands for, or an error saying what `await` expects.
fn task_id(v: &Value, f: &str, span: Span) -> Fallible<u32> {
    if let Value::Variant(var) = v {
        if is_task(var) {
            if let Some(Value::Int(n)) = var.fields.first() {
                return Ok(*n as u32);
            }
        }
    }
    let shown = v.describe();
    Err(Diagnostic::error(
        "E006",
        t!(
            "`{f}` expects a Task, the result of a call to an `async fn`, not {shown}",
            "`{f}` attend une Task, le résultat de l'appel d'une `async fn`, pas {shown}"
        ),
    )
    .at(span)
    .help(t!(
        "define the function with `async fn`, then `await` what its call gives",
        "définissez la fonction avec `async fn`, puis faites `await` sur ce que donne son appel"
    ))
    .boxed())
}

/// The running task `id`, unless it is over.
fn running(id: u32) -> Option<Arc<Work>> {
    TASKS.with(|t| match t.borrow().get(id) {
        Some(State::Running(w)) => Some(w.clone()),
        _ => None,
    })
}

fn put(id: u32, state: State) {
    TASKS.with(|t| {
        if let Some(s) = t.borrow_mut().get_mut(id) {
            *s = state;
        }
    });
}

/// Keeps the result of a finished task: it can be awaited again.
fn keep(it: &Interp, id: u32, work: &Work) {
    match work.take() {
        Some(Ok(p)) => put(id, State::Done(value(it, &p))),
        Some(Err(f)) => put(id, State::Failed(f)),
        None => {}
    }
}

/// Keeps the result of the task `id` if it is over.
fn seen(it: &Interp, id: u32) {
    if let Some(work) = running(id).filter(|w| w.is_finished()) {
        keep(it, id, &work);
    }
}

/// Asks the task `id` to stop, unless it is over; `why` is then its result.
fn stop(it: &Interp, id: u32, why: Failure) {
    seen(it, id);
    if let Some(work) = running(id) {
        put(id, State::Failed(why));
        work.stop();
        #[cfg(not(target_arch = "wasm32"))]
        std::mem::drop(pool::take_back(&work));
    }
}

/// Runs in place the task `id`, which no thread has begun: the thread of a
/// task that waits for it can do it. (The thread of the program leaves it to
/// the others: its names may have changed since the call.)
fn run_here(it: &mut Interp, id: u32, work: &Arc<Work>) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    if pool::in_worker() {
        if let Some(job) = pool::take_back(work) {
            // It is now a part of this one.
            drop(job.alive);
            let args = job.args.iter().map(|a| value(it, a)).collect();
            let state = match run_body(it, Sym::new(&job.name), args, Span::default()) {
                Ok(v) => State::Done(v),
                Err(d) => State::Failed(failure(&d)),
            };
            put(id, state);
            return true;
        }
    }
    let _ = (it, id, work);
    false
}

/// Waits until the task `id` is over, or until `until`.
fn settle(it: &mut Interp, id: u32, until: Option<Instant>) {
    let Some(work) = running(id) else { return };
    if until.is_none() && run_here(it, id, &work) {
        return;
    }
    if work.is_finished() || waiting(|| work::first_done(std::slice::from_ref(&work), until)).is_some() {
        keep(it, id, &work);
    }
}

/// The result of the task `id` when it is over.
fn result(id: u32) -> Option<Result<Value, Failure>> {
    TASKS.with(|t| match t.borrow().get(id) {
        Some(State::Done(v)) => Some(Ok(v.clone())),
        Some(State::Failed(f)) => Some(Err(f.clone())),
        _ => None,
    })
}

/// The error of a task, at the `await` that waits for it.
fn failed(f: Failure, span: Span) -> Box<Diagnostic> {
    let mut d = Diagnostic::error(f.code, f.message).at(span).label(t!("in the task awaited here", "dans la tâche attendue ici"));
    if !f.shown.is_empty() {
        d = d.note(f.shown.trim_end().to_string());
    }
    if f.stopped {
        d = d.help(t!(
            "a cancelled task has no result; `await_for(task seconds)` gives an `Err` instead of an error",
            "une tâche annulée n'a pas de résultat ; `await_for(tache secondes)` donne un `Err` au lieu d'une erreur"
        ));
    }
    d.boxed()
}

/// Waits for the task `id` and gives its result.
fn wait(it: &mut Interp, id: u32, span: Span) -> Fallible<Value> {
    settle(it, id, None);
    go_on(span)?;
    match result(id) {
        Some(r) => r.map_err(|f| failed(f, span)),
        // Not reached: only a task that must stop leaves before the end.
        None => Err(stopped_here(span)),
    }
}

/// `await task`: the result of the task.
pub fn await_task(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let id = task_id(&a[0], "await", span)?;
    wait(it, id, span)
}

/// The tasks of a list.
fn task_ids(v: &Value, f: &str, span: Span) -> Fallible<Vec<u32>> {
    let Value::List(tasks) = v else {
        let shown = v.describe();
        return Err(Diagnostic::error(
            "E006",
            t!("`{f}` expects a list of tasks, not {shown}", "`{f}` attend une liste de tâches, pas {shown}"),
        )
        .at(span)
        .boxed());
    };
    tasks.iter().map(|t| task_id(t, f, span)).collect()
}

/// `await_all(tasks)`: the results of the tasks of a list, in its order.
pub fn await_all(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let ids = task_ids(&a[0], "await_all", span)?;
    let values = ids.into_iter().map(|id| wait(it, id, span)).collect::<Fallible<Vec<_>>>()?;
    Ok(Value::list(values))
}

/// `await_for(task seconds)`: `Ok(result)`, or `Err(message)` when the task
/// takes longer; it is then cancelled.
pub fn await_for(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let seconds = crate::builtins::seconds(a, 1, "await_for", span)?;
    let id = task_id(&a[0], "await_for", span)?;
    if running(id).is_some() {
        let far = Duration::from_secs(u32::MAX.into());
        settle(it, id, Some(Instant::now() + Duration::try_from_secs_f64(seconds).unwrap_or(far).min(far)));
        go_on(span)?;
        if running(id).is_some() {
            let s = if seconds < 2.0 { "" } else { "s" };
            let message = if seconds == 1.0 {
                t!("the task was not finished after 1 second", "la tâche n'avait pas fini après 1 seconde")
            } else {
                t!("the task was not finished after {seconds} seconds", "la tâche n'avait pas fini après {seconds} seconde{s}")
            };
            stop(it, id, Failure { stopped: true, ..Failure::new(message) });
        }
    }
    match result(id) {
        Some(Ok(v)) => Ok(it.ok(v)),
        Some(Err(f)) if f.stopped => Ok(it.err(Value::text(&f.message))),
        Some(Err(f)) => Err(failed(f, span)),
        None => Err(stopped_here(span)),
    }
}

/// `await_first(tasks)`: the result of the first task that is over; the
/// others are cancelled.
pub fn await_first(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let ids = task_ids(&a[0], "await_first", span)?;
    if ids.is_empty() {
        return Err(Diagnostic::error(
            "E023",
            t!(
                "`await_first` needs at least one task: the list is empty",
                "`await_first` a besoin d'au moins une tâche : la liste est vide"
            ),
        )
        .at(span)
        .boxed());
    }
    // One that is over already (in the order of the list), then those that run.
    ids.iter().for_each(|id| seen(it, *id));
    let over = |id: &u32| match result(*id) {
        Some(Err(f)) => !f.stopped,
        r => r.is_some(),
    };
    let mut first = ids.iter().copied().find(over);
    if first.is_none() {
        let (going, works): (Vec<u32>, Vec<_>) = ids.iter().filter_map(|id| Some((*id, running(*id)?))).unzip();
        first = match going.first() {
            // All cancelled.
            None => Some(ids[0]),
            // (No thread for any of them: this one does the first.)
            Some(id) if works.iter().all(is_queued) && run_here(it, *id, &works[0]) => Some(*id),
            Some(_) => waiting(|| work::first_done(&works, None)).map(|i| {
                keep(it, going[i], &works[i]);
                going[i]
            }),
        };
    }
    go_on(span)?;
    let Some(first) = first else { return Err(stopped_here(span)) };
    for id in ids {
        stop(it, id, cancelled());
    }
    wait(it, first, span)
}

/// No thread has begun this task.
fn is_queued(work: &Arc<Work>) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    return pool::is_queued(work);
    #[cfg(target_arch = "wasm32")]
    {
        let _ = work;
        false
    }
}

/// `cancel(task)`: asks a task to stop; nothing when it is over.
pub fn cancel(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let id = task_id(&a[0], "cancel", span)?;
    stop(it, id, cancelled());
    Ok(Value::Unit)
}

// ----- the program the workers load --------------------------------------------

/// A program loaded by a worker, without running any line of it.
pub trait Loaded {
    fn interp(&mut self) -> &mut Interp;
    /// Runs the definition of the top-level name `stored`, showing nothing.
    fn make(&mut self, stored: Sym) -> Result<(), Box<Diagnostic>>;
    /// Gives a name what `Host::read` found.
    fn put(&mut self, _name: &str, _value: &Own) {}
}

/// Loads a program in a worker; `prepare` changes its interpreter first.
pub type Load = fn(&Program, prepare: &dyn Fn(&mut Interp)) -> Option<Box<dyn Loaded>>;

/// What a worker needs to load the program: its source, where it is, and
/// what loads it (`driver`, which this module does not know).
#[derive(Clone)]
pub struct Program {
    pub name: String,
    pub src: String,
    pub path: Option<PathBuf>,
    pub base: PathBuf,
    pub load: Load,
}

thread_local! {
    static PROGRAM: RefCell<Option<Program>> = const { RefCell::new(None) };
}

/// What a host (a web framework...) does to the interpreter of each worker
/// before it loads the program: the same functions of its own as on its threads.
static WORKER_SETUP: std::sync::OnceLock<fn(&mut Interp)> = std::sync::OnceLock::new();

/// Sets what a host does to the interpreter of each worker (see
/// `WORKER_SETUP`); the first call wins.
pub fn on_worker_start(setup: fn(&mut Interp)) {
    let _ = WORKER_SETUP.set(setup);
}

thread_local! {
    /// The calls that the tasks of this program may still make, all together.
    static BUDGET: RefCell<Option<Arc<AtomicI64>>> = const { RefCell::new(None) };
}

/// From now on, the tasks started by this thread make no more than `calls`
/// calls, all together (nearly: they count by hundreds). See
/// `Interp::set_step_limit` for the program itself.
pub fn set_step_limit(calls: u64) {
    BUDGET.with(|b| b.borrow_mut().get_or_insert_with(Arc::default).store(calls.min(i64::MAX as u64) as i64, Ordering::Relaxed));
}

/// Counts calls of the task of this thread; `false`: they are too many.
pub fn spend(calls: u64) -> bool {
    BUDGET.with(|b| match b.borrow().as_ref() {
        Some(left) => left.fetch_sub(calls as i64, Ordering::Relaxed) >= calls as i64,
        None => true,
    })
}

/// Notes the program run by this thread, for the workers of its tasks.
pub fn set_program(p: Option<Program>) {
    PROGRAM.with(|c| *c.borrow_mut() = p);
    #[cfg(not(target_arch = "wasm32"))]
    pool::reset();
}
