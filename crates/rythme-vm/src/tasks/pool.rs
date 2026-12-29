//! The threads that run the tasks of a program: one per core at most while
//! they compute, more when they wait (`sleep`, a request, another program...).
//! They start when there is something to do for them.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::work::{self, Work};
use super::*;

/// A thread more than there are cores waits this long for a task, then ends.
const IDLE: Duration = Duration::from_secs(10);

/// The values of the top level that a task reads.
pub type Values = Arc<Vec<(String, Given)>>;

pub struct Job {
    pub work: Arc<Work>,
    pub name: String,
    pub args: Vec<Plain>,
    pub values: Values,
    /// The tasks it starts run on threads too (see `starts_apart`).
    pub apart: bool,
    /// Until it is over.
    pub alive: group::Alive,
}

struct Pool {
    queue: Mutex<Queue>,
    /// How many tasks no thread has begun, read without the lock.
    left: AtomicUsize,
    /// A task is there, or the program ended.
    news: Condvar,
    program: Program,
    lang: crate::lang::Lang,
    /// The tasks touch no more than the program itself.
    sandboxed: bool,
    /// Where they write, when it is not the terminal, and whether they read.
    output: Option<crate::io::Shared>,
    no_input: bool,
    /// See `set_step_limit`.
    budget: Option<Arc<AtomicI64>>,
    /// How many tasks may compute at the same time.
    cores: usize,
}

#[derive(Default)]
struct Queue {
    jobs: VecDeque<Job>,
    /// How many of them, at the front, were started by a task.
    inner: usize,
    threads: usize,
    /// Threads without a task.
    idle: usize,
    /// Threads whose task waits for something else than a core.
    waiting: usize,
    /// One of the threads without a task looks for one before it sleeps:
    /// small tasks come sooner than a thread wakes up.
    looking: bool,
    closed: bool,
}

/// The pool of the thread of a program, closed with it, and its group.
struct Owner(Arc<Pool>, Arc<group::Group>);

impl Drop for Owner {
    fn drop(&mut self) {
        self.0.queue().closed = true;
        self.0.news.notify_all();
        self.1.end();
    }
}

/// What a thread of a pool runs.
struct Current {
    pool: Arc<Pool>,
    values: Values,
    apart: bool,
}

thread_local! {
    static POOL: RefCell<Option<Owner>> = const { RefCell::new(None) };
    static CURRENT: RefCell<Option<Current>> = const { RefCell::new(None) };
}

pub fn reset() {
    POOL.with(|p| *p.borrow_mut() = None);
    group::enter(Arc::default());
    SENT.with(|s| s.borrow_mut().clear());
}

/// This thread belongs to a pool.
pub fn in_worker() -> bool {
    CURRENT.with(|c| c.borrow().is_some())
}

/// The values that a task started by this one reads: among those of this one,
/// which runs the code that starts it. `None` when it runs in place.
pub fn values_here() -> Option<Values> {
    CURRENT.with(|c| c.borrow().as_ref().filter(|c| c.apart).map(|c| c.values.clone()))
}

/// Gives a task to the threads of this thread's program (the first time, it
/// starts one); `false` when it must run in place: no program to load (the
/// REPL...), no thread.
pub fn submit(job: Job, sandboxed: bool) -> bool {
    if let Some(pool) = CURRENT.with(|c| c.borrow().as_ref().map(|c| c.pool.clone())) {
        return pool.push(job, true);
    }
    let pool = POOL.with(|p| {
        let mut p = p.borrow_mut();
        if p.is_none() {
            let program = PROGRAM.with(|c| c.borrow().clone())?;
            let cores = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(2, 8);
            let (queue, news, left) = Default::default();
            let lang = crate::lang::get();
            let (output, no_input) = (crate::io::shared(), crate::io::input_closed());
            let budget = BUDGET.with(|b| b.borrow().clone());
            let pool = Pool { queue, news, left, program, lang, sandboxed, output, no_input, budget, cores };
            *p = Some(Owner(Arc::new(pool), group::here()));
        }
        p.as_ref().map(|o| o.0.clone())
    });
    pool.is_some_and(|pool| pool.push(job, false))
}

/// Takes back a task that no thread has begun.
pub fn take_back(work: &Arc<Work>) -> Option<Job> {
    let pool = CURRENT.with(|c| c.borrow().as_ref().map(|c| c.pool.clone()));
    let pool = pool.or_else(|| POOL.with(|p| p.borrow().as_ref().map(|o| o.0.clone())))?;
    let mut q = pool.queue();
    let i = q.jobs.iter().position(|j| Arc::ptr_eq(&j.work, work))?;
    let job = q.remove(i);
    pool.left.store(q.jobs.len(), Ordering::Relaxed);
    job
}

/// No thread has begun this task (seen from a task: only it is concerned).
pub fn is_queued(work: &Arc<Work>) -> bool {
    let pool = CURRENT.with(|c| c.borrow().as_ref().map(|c| c.pool.clone()));
    pool.is_some_and(|p| p.queue().jobs.iter().any(|j| Arc::ptr_eq(&j.work, work)))
}

/// Runs `wait`, which leaves the core to other tasks.
pub fn waiting<A>(wait: impl FnOnce() -> A) -> A {
    let Some(pool) = CURRENT.with(|c| c.borrow().as_ref().map(|c| c.pool.clone())) else { return wait() };
    {
        let mut q = pool.queue();
        q.waiting += 1;
        pool.help(&mut q);
    }
    let r = wait();
    pool.queue().waiting -= 1;
    r
}

impl Queue {
    fn remove(&mut self, i: usize) -> Option<Job> {
        let job = self.jobs.remove(i);
        if job.is_some() && i < self.inner {
            self.inner -= 1;
        }
        job
    }
}

impl Pool {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `inner`: started by a task, which waits for it: before the others.
    fn push(self: &Arc<Pool>, job: Job, inner: bool) -> bool {
        let mut q = self.queue();
        let work = job.work.clone();
        if inner {
            let at = q.inner;
            q.jobs.insert(at, job);
            q.inner += 1;
        } else {
            q.jobs.push_back(job);
        }
        self.left.store(q.jobs.len(), Ordering::Relaxed);
        self.help(&mut q);
        if q.threads == 0 {
            // The system gives no thread.
            let i = q.jobs.iter().position(|j| Arc::ptr_eq(&j.work, &work));
            i.map(|i| q.remove(i));
            return false;
        }
        let asleep = q.idle > 0 && !q.looking;
        drop(q);
        if asleep {
            self.news.notify_one();
        }
        true
    }

    /// One thread more, when a task has none and a core is free.
    fn help(self: &Arc<Pool>, q: &mut Queue) {
        if q.jobs.len() <= q.idle || q.threads >= MOST_THREADS || q.threads - q.idle - q.waiting >= self.cores {
            return;
        }
        let pool = self.clone();
        let stack = crate::interp::stack_budget() + (128 << 20);
        let started = std::thread::Builder::new().name("rythme-task".into()).stack_size(stack).spawn(move || pool.work());
        if started.is_ok() {
            q.threads += 1;
        }
    }

    /// The next task; `None` when the thread is no longer needed.
    fn next(&self) -> Option<Job> {
        let mut q = self.queue();
        let job = loop {
            if let Some(job) = q.remove(0) {
                // (Those that sleep were not woken up for the ones it saw.)
                if q.idle > 0 && !q.jobs.is_empty() {
                    self.news.notify_one();
                }
                self.left.store(q.jobs.len(), Ordering::Relaxed);
                break Some(job);
            }
            if q.closed {
                break None;
            }
            if !q.looking {
                q.looking = true;
                drop(q);
                work::soon(|| self.left.load(Ordering::Relaxed) > 0);
                q = self.queue();
                q.looking = false;
                if !q.jobs.is_empty() || q.closed {
                    continue;
                }
            }
            q.idle += 1;
            let (back, late) = self.news.wait_timeout(q, IDLE).unwrap_or_else(PoisonError::into_inner);
            q = back;
            q.idle -= 1;
            if late.timed_out() && q.jobs.is_empty() && q.threads > self.cores {
                break None;
            }
        };
        if job.is_none() {
            q.threads -= 1;
        }
        job
    }

    /// A thread: loads the program once (without running any line of it),
    /// then runs the tasks it is given.
    fn work(self: Arc<Pool>) {
        crate::lang::set(self.lang);
        crate::io::share(self.output.clone());
        if self.no_input {
            crate::io::close_input();
        }
        BUDGET.with(|b| *b.borrow_mut() = self.budget.clone());
        let prepare = |it: &mut Interp| {
            it.sandboxed |= self.sandboxed;
            if let Some(setup) = WORKER_SETUP.get() {
                setup(it);
            }
        };
        let mut loaded = (self.program.load)(&self.program, &prepare).map(|program| Known { program, given: HashMap::new() });
        while let Some(job) = self.next() {
            let result = match &mut loaded {
                _ if job.work.is_stopped() => Err(cancelled()),
                Some(l) => {
                    CURRENT.with(|c| *c.borrow_mut() = Some(Current { pool: self.clone(), values: job.values.clone(), apart: job.apart }));
                    work::set_me(Some(job.work.clone()));
                    group::enter(job.alive.group());
                    let result = l.run(&job.name, &job.args, &job.values);
                    work::set_me(None);
                    CURRENT.with(|c| *c.borrow_mut() = None);
                    result
                }
                None => Err(Failure::new(t!(
                    "the program could not be loaded to run the task",
                    "le programme n'a pas pu être chargé pour lancer la tâche"
                ))),
            };
            if let Err(f) = &result {
                if !f.stopped && !channel::is_lonely(&f.message) {
                    job.alive.group().failed(&f.shown);
                }
            }
            job.work.finish(result);
        }
    }
}

/// What a thread knows of the program.
struct Known {
    program: Box<dyn Loaded>,
    /// The value each name was last given, or `None` when it was made here.
    given: HashMap<String, Option<Arc<Plain>>>,
}

impl Known {
    fn run(&mut self, name: &str, args: &[Plain], values: &Values) -> Result<Plain, Failure> {
        let it = self.program.interp();
        it.may_be_stopped();
        self.names(values)?;
        let it = self.program.interp();
        if !spend(1) {
            return Err(failure(&crate::interp::out_of_steps(Span::default())));
        }
        let first = NEXT_TASK.get();
        let args = args.iter().map(|a| value(it, a)).collect();
        let result = run_body(it, Sym::new(name), args, Span::default());
        // The tasks it started end with it: they are waited for, or stopped
        // when it failed.
        for id in first..NEXT_TASK.get() {
            match result {
                Ok(_) if !work::stopped() => settle(it, id, None),
                _ => stop(it, id, cancelled()),
            }
        }
        if work::stopped() {
            return Err(cancelled());
        }
        match result {
            Ok(v) => plain(it, &v).map_err(|why| {
                Failure::new(match why {
                    Stuck::Deep => t!(
                        "the result of an `async fn` has too many values inside each other",
                        "le résultat d'une `async fn` a trop de valeurs les unes dans les autres"
                    ),
                    Stuck::Function | Stuck::Running => t!(
                        "an `async fn` cannot give a function as its result",
                        "une `async fn` ne peut pas donner une fonction comme résultat"
                    ),
                })
            }),
            Err(d) => Err(failure(&d)),
        }
    }

    /// The names of the top level, as they were where the task was called.
    fn names(&mut self, values: &Values) -> Result<(), Failure> {
        for (name, v) in values.iter() {
            let sym = Sym::new(name);
            match v {
                // Already there, from an earlier task.
                Given::Value(v) if matches!(self.given.get(name), Some(Some(old)) if Arc::ptr_eq(old, v)) => {}
                Given::Value(v) => {
                    let it = self.program.interp();
                    let there = value(it, v);
                    it.globals.insert(sym, there);
                    self.given.insert(name.clone(), Some(v.clone()));
                }
                Given::Nothing => {
                    self.program.interp().globals.remove(sym);
                    self.given.remove(name);
                }
                Given::Made if matches!(self.given.get(name), Some(None)) => {}
                Given::Made => {
                    self.program.make(sym).map_err(|d| failure(&d))?;
                    self.given.insert(name.clone(), None);
                }
                Given::Own(v) => self.program.put(name, v),
            }
        }
        Ok(())
    }
}
