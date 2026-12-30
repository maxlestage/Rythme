//! What a task is while it runs: its result when it has one, whether it must
//! stop, and how the thread that waits for it is woken up.
//!
//! Nothing stops a thread by force: that would leave its memory in an unknown
//! state. A task looks by itself, now and then, whether it is asked to stop:
//! at its calls and at the turns of its loops (`Interp::goes_on`), and while
//! it waits (`rest`, `first_done`, a program that `run` started...).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use super::{group, Failure, Plain};

/// A task, seen by the thread that runs it and by the one that started it.
#[derive(Default)]
pub struct Work {
    stopped: AtomicBool,
    finished: AtomicBool,
    /// What it waits for never comes (see `group`).
    alone: AtomicBool,
    inner: Mutex<Inner>,
    /// Rung when something changes for the thread that runs this task.
    bell: Condvar,
}

#[derive(Default)]
struct Inner {
    /// The bell was rung since the last pause.
    rung: bool,
    result: Option<Result<Plain, Failure>>,
    /// The tasks that wait for the end of this one.
    waiting: Vec<Weak<Work>>,
    /// The tasks that this one started: they stop with it.
    children: Vec<Weak<Work>>,
}

thread_local! {
    /// The task this thread runs; the thread of the program has one too, that
    /// nothing stops.
    static ME: RefCell<Option<Arc<Work>>> = const { RefCell::new(None) };
}

/// The task this thread runs.
pub fn me() -> Arc<Work> {
    ME.with(|m| m.borrow_mut().get_or_insert_with(Arc::default).clone())
}

pub fn set_me(work: Option<Arc<Work>>) {
    ME.with(|m| *m.borrow_mut() = work);
}

/// The task of this thread is asked to stop.
pub fn stopped() -> bool {
    ME.with(|m| m.borrow().as_ref().is_some_and(|w| w.is_stopped()))
}

/// Whether the task of this thread is asked to stop, at an address that is
/// good as long as this lives.
pub struct Flag(Arc<Work>);

impl Flag {
    pub fn now() -> Flag {
        Flag(me())
    }

    pub fn at(&self) -> *const AtomicBool {
        &self.0.stopped
    }
}

impl Work {
    /// (A thread that panicked while it held the lock left nothing half done.)
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    pub fn ring(&self) {
        self.inner().rung = true;
        self.bell.notify_all();
    }

    /// What this thread waits for never comes.
    pub fn give_up(&self) {
        self.alone.store(true, Ordering::SeqCst);
        self.ring();
    }

    /// It was told so, once.
    pub fn gave_up(&self) -> bool {
        self.alone.swap(false, Ordering::SeqCst)
    }

    /// Asks the task to stop, with those it started.
    pub fn stop(&self) {
        // Before the list is read: a task added to it later sees the flag.
        self.stopped.store(true, Ordering::SeqCst);
        let children = {
            let mut inner = self.inner();
            inner.rung = true;
            std::mem::take(&mut inner.children)
        };
        self.bell.notify_all();
        for child in children.iter().filter_map(Weak::upgrade) {
            child.stop();
        }
    }

    /// `child` was started by this task.
    pub fn started(&self, child: &Arc<Work>) {
        let mut inner = self.inner();
        // Those that are over are forgotten, now and then.
        if inner.children.len() == inner.children.capacity() {
            inner.children.retain(|c| c.strong_count() > 0);
        }
        inner.children.push(Arc::downgrade(child));
        drop(inner);
        if self.is_stopped() {
            child.stop();
        }
    }

    pub fn finish(&self, result: Result<Plain, Failure>) {
        let waiting = {
            let mut inner = self.inner();
            inner.result = Some(result);
            self.finished.store(true, Ordering::SeqCst);
            std::mem::take(&mut inner.waiting)
        };
        for w in waiting.iter().filter_map(Weak::upgrade) {
            w.ring();
        }
    }

    /// The result of a finished task, given once.
    pub fn take(&self) -> Option<Result<Plain, Failure>> {
        self.inner().result.take()
    }

    /// The end of this task will wake `who` up (unless it is over already).
    fn wake(&self, who: &Arc<Work>) {
        let mut inner = self.inner();
        if !self.is_finished() {
            inner.waiting.retain(|w| w.strong_count() > 0 && !std::ptr::eq(w.as_ptr(), Arc::as_ptr(who)));
            inner.waiting.push(Arc::downgrade(who));
        }
    }

    /// Waits for the bell, or for `until`.
    pub fn pause(&self, until: Option<Instant>) {
        let mut inner = self.inner();
        if !inner.rung {
            inner = match until {
                None => self.bell.wait(inner).unwrap_or_else(PoisonError::into_inner),
                Some(t) => {
                    let left = t.saturating_duration_since(Instant::now());
                    self.bell.wait_timeout(inner, left).unwrap_or_else(PoisonError::into_inner).0
                }
            };
        }
        inner.rung = false;
    }
}

/// Whether `ready` becomes true in a few microseconds.
pub fn soon(ready: impl Fn() -> bool) -> bool {
    for i in 0..10 {
        if ready() {
            return true;
        }
        if i < 7 {
            (0..1 << i).for_each(|_| std::hint::spin_loop());
        } else {
            std::thread::yield_now();
        }
    }
    ready()
}

/// Waits until one of `works` is over and gives its place, the first in the
/// list when several are; `None` when `until` comes first, or when the task
/// that waits must stop.
pub fn first_done(works: &[Arc<Work>], until: Option<Instant>) -> Option<usize> {
    let over = || works.iter().position(|w| w.is_finished());
    // Small tasks end sooner than a thread falls asleep and wakes up.
    if works.len() == 1 && soon(|| works[0].is_finished()) {
        return Some(0);
    }
    let me = me();
    for w in works {
        w.wake(&me);
    }
    loop {
        if let Some(i) = over() {
            return Some(i);
        }
        if me.is_stopped() || until.is_some_and(|t| Instant::now() >= t) {
            return None;
        }
        match until {
            // (A task is always over some day, but it may wait for this one.)
            None => drop(group::pause(&me, group::On::Tasks(works.to_vec()))),
            Some(_) => me.pause(until),
        }
    }
}

/// Waits, or less when the task is asked to stop.
pub fn rest(time: Duration) {
    // Without other threads, nothing can end this wait.
    if cfg!(target_arch = "wasm32") {
        return std::thread::sleep(time);
    }
    // (Too far to be counted: without an end.)
    let until = Instant::now().checked_add(time);
    let me = me();
    while !me.is_stopped() && until.is_none_or(|t| Instant::now() < t) {
        me.pause(until);
    }
}
