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
//! Where threads are not available (WebAssembly, the REPL, a worker running
//! a task) or a value can neither be sent nor made again, the task runs at
//! once, on the calling thread: the result is the same, only the waiting
//! changes.

// In WebAssembly there are no threads: tasks run when they are called, and
// what sends them elsewhere is not used.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use crate::builtins::{Builtin, Category};
use crate::diagnostic::{Diagnostic, Fallible};
use crate::interp::Interp;
use crate::source::Span;
use crate::symbol::Sym;
use crate::value::{CtorInfo, Fields, Record, Shape, Value, Variant};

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
    max: 2,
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
                Some(Value::Int(id)) => TASKS.with(|t| match t.borrow().get(*id as usize) {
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
        Value::Variant(var) => Plain::Variant(var.ctor.id.name().to_string(), all(&mut var.fields.iter())?),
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
}

enum State {
    Done(Value),
    Failed(Failure),
    Running(std::sync::mpsc::Receiver<Result<Plain, Failure>>),
    /// Taken by `await` while it waits.
    Taken,
}

thread_local! {
    static TASKS: RefCell<Vec<State>> = const { RefCell::new(Vec::new()) };
    static TASK_CTOR: RefCell<Option<Rc<CtorInfo>>> = const { RefCell::new(None) };
    /// This thread is a worker running tasks: an `async fn` it calls runs at once.
    static IN_WORKER: Cell<bool> = const { Cell::new(false) };
}

/// The constructor of the values `Task(n)` (not a global name: a task
/// cannot be made by hand).
fn task_ctor() -> Rc<CtorInfo> {
    TASK_CTOR.with(|c| {
        c.borrow_mut()
            .get_or_insert_with(|| {
                let task = Sym::new("Task");
                Rc::new(CtorInfo {
                    type_name: task,
                    name: task,
                    id: task,
                    type_id: task,
                    fields: vec![Sym::new("id")],
                    quick: 1,
                    rule: None,
                    index: 0,
                    doc: None,
                })
            })
            .clone()
    })
}

/// (A type of the program may have a constructor named `Task` too.)
fn is_task(v: &Variant) -> bool {
    Rc::ptr_eq(&v.ctor, &task_ctor())
}

fn new_task(state: State) -> Value {
    let id = TASKS.with(|t| {
        let mut t = t.borrow_mut();
        t.push(state);
        t.len() as i64 - 1
    });
    Value::Variant(Rc::new(Variant { ctor: task_ctor(), fields: Fields::one(Value::Int(id)) }))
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
    if !IN_WORKER.with(Cell::get) && !it.is_alone() && !it.pure_only && pool::ready() {
        if let Ok(sent) = args.iter().map(|a| plain(it, a)).collect::<Result<Vec<_>, _>>() {
            if let Some(values) = values_read(it, name) {
                if let Some(rx) = pool::submit(&name.name(), sent, values, it.sandboxed) {
                    return Ok(new_task(State::Running(rx)));
                }
            }
        }
    }
    // No other thread: the task runs now, and `await` gives its result.
    let body = it.globals.get(&name).cloned().unwrap_or(Value::Unit);
    match it.call(body, args, span) {
        Ok(v) => Ok(new_task(State::Done(v))),
        Err(d) => Ok(new_task(State::Failed(failure(&d)))),
    }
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
/// have one of them.
#[cfg(not(target_arch = "wasm32"))]
fn values_read(it: &Interp, name: Sym) -> Option<Vec<(String, Given)>> {
    let mut values = Vec::new();
    let mut made = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![name];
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
        }
    }
    // In the order of the program: a definition may use those before it.
    made.sort_unstable_by_key(|(order, _)| *order);
    values.extend(made.into_iter().map(|(_, s)| (s.name().to_string(), Given::Made)));
    Some(values)
}

fn failure(d: &Diagnostic) -> Failure {
    Failure { code: d.code, message: d.message.clone(), shown: d.render(false) }
}

/// The task a value stands for, or an error saying what `await` expects.
fn task_id(v: &Value, f: &str, span: Span) -> Fallible<usize> {
    if let Value::Variant(var) = v {
        if is_task(var) {
            if let Some(Value::Int(n)) = var.fields.first() {
                return Ok(*n as usize);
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

/// Waits for the task `id` and gives its result.
fn wait(it: &Interp, id: usize, span: Span) -> Fallible<Value> {
    let state = TASKS.with(|t| t.borrow_mut().get_mut(id).map(|s| std::mem::replace(s, State::Taken)));
    let done = match state {
        Some(State::Done(v)) => Ok(v),
        Some(State::Failed(f)) => Err(f),
        Some(State::Running(rx)) => match rx.recv() {
            Ok(Ok(p)) => Ok(value(it, &p)),
            Ok(Err(f)) => Err(f),
            Err(_) => Err(Failure {
                code: "E023",
                message: t!("the task stopped without a result", "la tâche s'est arrêtée sans résultat"),
                shown: String::new(),
            }),
        },
        Some(State::Taken) | None => {
            // Not reached: an awaited task keeps its result (below), and a
            // `Task` cannot be made by hand; kept so that nothing can panic.
            return Err(Diagnostic::error("E023", t!("this task was already awaited", "cette tâche a déjà été attendue"))
                .at(span)
                .help(t!(
                    "keep the result of `await` in a name and use that name again",
                    "gardez le résultat de `await` dans un nom et réutilisez ce nom"
                ))
                .boxed());
        }
    };
    // A task can be awaited again: its result stays.
    TASKS.with(|t| {
        if let Some(s) = t.borrow_mut().get_mut(id) {
            *s = match &done {
                Ok(v) => State::Done(v.clone()),
                Err(f) => State::Failed(f.clone()),
            };
        }
    });
    done.map_err(|f| {
        let mut d = Diagnostic::error(f.code, f.message).at(span).label(t!("in the task awaited here", "dans la tâche attendue ici"));
        if !f.shown.is_empty() {
            d = d.note(f.shown.trim_end().to_string());
        }
        d.boxed()
    })
}

/// `await task`: the result of the task.
pub fn await_task(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let id = task_id(&a[0], "await", span)?;
    wait(it, id, span)
}

/// `await_all(tasks)`: the results of the tasks of a list, in its order.
pub fn await_all(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let Value::List(tasks) = &a[0] else {
        let shown = a[0].describe();
        return Err(Diagnostic::error(
            "E006",
            t!("`await_all` expects a list of tasks, not {shown}", "`await_all` attend une liste de tâches, pas {shown}"),
        )
        .at(span)
        .boxed());
    };
    let ids = tasks.iter().map(|t| task_id(t, "await_all", span)).collect::<Fallible<Vec<_>>>()?;
    let values = ids.into_iter().map(|id| wait(it, id, span)).collect::<Fallible<Vec<_>>>()?;
    Ok(Value::list(values))
}

// ----- the program the workers load --------------------------------------------

/// A program loaded by a worker, without running any line of it.
pub trait Loaded {
    fn interp(&mut self) -> &mut Interp;
    /// Runs the definition of the top-level name `stored`, showing nothing.
    fn make(&mut self, stored: Sym) -> Result<(), Box<Diagnostic>>;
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

/// Notes the program run by this thread, for the workers of its tasks.
pub fn set_program(p: Option<Program>) {
    PROGRAM.with(|c| *c.borrow_mut() = p);
    #[cfg(not(target_arch = "wasm32"))]
    pool::reset();
}

#[cfg(not(target_arch = "wasm32"))]
mod pool {
    use super::*;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::Mutex;

    struct Job {
        name: String,
        args: Vec<Plain>,
        values: Vec<(String, Given)>,
        reply: Sender<Result<Plain, Failure>>,
    }

    thread_local! {
        static POOL: RefCell<Option<Sender<Job>>> = const { RefCell::new(None) };
    }

    pub(super) fn reset() {
        POOL.with(|p| *p.borrow_mut() = None);
        SENT.with(|s| s.borrow_mut().clear());
    }

    /// Is there a program that workers can load (not in the REPL...)?
    pub(super) fn ready() -> bool {
        PROGRAM.with(|c| c.borrow().is_some())
    }

    /// Sends a task to the workers of this thread's program (started the first
    /// time); `None` when there is no program to load (the REPL...).
    pub(super) fn submit(
        name: &str,
        args: Vec<Plain>,
        values: Vec<(String, Given)>,
        sandboxed: bool,
    ) -> Option<Receiver<Result<Plain, Failure>>> {
        let tx = POOL.with(|p| {
            let mut p = p.borrow_mut();
            if p.is_none() {
                *p = start(sandboxed);
            }
            p.clone()
        })?;
        let (reply, rx) = channel();
        tx.send(Job { name: name.to_string(), args, values, reply }).ok()?;
        Some(rx)
    }

    /// `sandboxed`: the tasks touch no more than the program itself.
    fn start(sandboxed: bool) -> Option<Sender<Job>> {
        let program = PROGRAM.with(|c| c.borrow().clone())?;
        let (tx, rx) = channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let workers = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 8);
        let lang = crate::lang::get();
        let stack = crate::interp::stack_budget() + (128 << 20);
        for i in 0..workers {
            let (rx, program) = (rx.clone(), program.clone());
            let spawned = std::thread::Builder::new()
                .name(format!("rythme-task-{i}"))
                .stack_size(stack)
                .spawn(move || work(program, lang, sandboxed, rx));
            if spawned.is_err() {
                return None;
            }
        }
        Some(tx)
    }

    /// What a worker knows of the program.
    struct Known {
        program: Box<dyn Loaded>,
        /// The value each name was last given, or `None` when it was made here.
        given: std::collections::HashMap<String, Option<Arc<Plain>>>,
    }

    /// A worker: loads the program once (without running any line of it),
    /// then runs the tasks it is given.
    fn work(program: Program, lang: crate::lang::Lang, sandboxed: bool, jobs: Arc<Mutex<Receiver<Job>>>) {
        crate::lang::set(lang);
        IN_WORKER.with(|w| w.set(true));
        let prepare = |it: &mut Interp| {
            it.sandboxed |= sandboxed;
            if let Some(setup) = WORKER_SETUP.get() {
                setup(it);
            }
        };
        let mut loaded = (program.load)(&program, &prepare).map(|program| Known { program, given: Default::default() });
        loop {
            let job = match jobs.lock() {
                Ok(rx) => rx.recv(),
                Err(_) => return,
            };
            let Ok(job) = job else { return };
            let result = match &mut loaded {
                Some(l) => run(l, &job.name, job.args, job.values),
                None => Err(Failure {
                    code: "E023",
                    message: t!(
                        "the program could not be loaded to run the task",
                        "le programme n'a pas pu être chargé pour lancer la tâche"
                    ),
                    shown: String::new(),
                }),
            };
            let _ = job.reply.send(result);
        }
    }

    fn run(l: &mut Known, name: &str, args: Vec<Plain>, values: Vec<(String, Given)>) -> Result<Plain, Failure> {
        // The names of the top level, as they were where the task was called.
        for (name, v) in values {
            let sym = Sym::new(&name);
            match v {
                // Already there, from an earlier task.
                Given::Value(v) if matches!(l.given.get(&name), Some(Some(old)) if Arc::ptr_eq(old, &v)) => {}
                Given::Value(v) => {
                    let it = l.program.interp();
                    let there = value(it, &v);
                    it.globals.insert(sym, there);
                    l.given.insert(name, Some(v));
                }
                Given::Nothing => {
                    l.program.interp().globals.remove(sym);
                    l.given.remove(&name);
                }
                Given::Made if matches!(l.given.get(&name), Some(None)) => {}
                Given::Made => {
                    l.program.make(sym).map_err(|d| failure(&d))?;
                    l.given.insert(name, None);
                }
            }
        }
        let it = l.program.interp();
        let body = it.globals.get(&Sym::new(name)).cloned().unwrap_or(Value::Unit);
        let args = args.iter().map(|a| value(it, a)).collect();
        match it.call(body, args, Span::default()) {
            Ok(v) => plain(it, &v).map_err(|why| Failure {
                code: "E023",
                message: match why {
                    Stuck::Deep => t!(
                        "the result of an `async fn` has too many values inside each other",
                        "le résultat d'une `async fn` a trop de valeurs les unes dans les autres"
                    ),
                    Stuck::Function | Stuck::Running => t!(
                        "an `async fn` cannot give a function as its result",
                        "une `async fn` ne peut pas donner une fonction comme résultat"
                    ),
                },
                shown: String::new(),
            }),
            Err(d) => Err(failure(&d)),
        }
    }
}
