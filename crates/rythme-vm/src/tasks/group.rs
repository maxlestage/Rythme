//! The threads of a program that can wake each other up: its own, and those
//! of its tasks. When all of them wait for each other, nothing will ever
//! come: one of those that wait for a channel is told so, and stops with an
//! error, instead of a program that never ends and says nothing.
//!
//! Only waits without a limit of time are noted here: a task that sleeps,
//! computes or reads the network may still send something.

use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::channel::{Chan, Need};
use super::work::Work;

#[derive(Default)]
pub struct Group {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    /// The tasks that are not over, begun or not.
    tasks: usize,
    waits: Vec<(Arc<Work>, On)>,
    /// How the last of the tasks that failed did, as it is shown.
    failed: Option<String>,
    /// The program ended: its tasks no longer wait for anything.
    over: bool,
}

/// What a thread waits for.
pub enum On {
    /// The end of one of these tasks.
    Tasks(Vec<Arc<Work>>),
    Channel(Arc<Chan>, Need),
}

impl On {
    fn is_ready(&self) -> bool {
        match self {
            On::Tasks(works) => works.iter().any(|w| w.is_finished()),
            On::Channel(c, need) => c.is_ready(*need),
        }
    }
}

thread_local! {
    static GROUP: RefCell<Arc<Group>> = RefCell::default();
}

/// The group of this thread.
pub fn here() -> Arc<Group> {
    GROUP.with(|g| g.borrow().clone())
}

pub fn enter(group: Arc<Group>) {
    GROUP.with(|g| *g.borrow_mut() = group);
}

/// A task that is not over: kept with it until its end.
pub struct Alive(Arc<Group>);

impl Alive {
    /// One more task, for the group of this thread.
    pub fn new() -> Alive {
        let group = here();
        group.inner().tasks += 1;
        Alive(group)
    }

    /// Its group.
    pub fn group(&self) -> Arc<Group> {
        self.0.clone()
    }
}

impl Drop for Alive {
    fn drop(&mut self) {
        let mut inner = self.0.inner();
        inner.tasks -= 1;
        inner.look();
    }
}

impl Group {
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A task stopped with this error.
    pub fn failed(&self, shown: &str) {
        self.inner().failed = Some(shown.to_string());
    }

    /// The error of the last task that failed: it may be the one that others wait for.
    pub fn failure(&self) -> Option<String> {
        self.inner().failed.clone()
    }

    /// The program ended, not its thread: the tasks that wait stop.
    pub fn end(&self) {
        let mut inner = self.inner();
        inner.over = true;
        inner.look();
    }
}

impl Inner {
    /// Tells one of the threads that wait, when all of them do.
    ///
    /// Nothing else can change what they wait for: a wait that is over, or
    /// that must stop, is seen here even when its thread still sleeps.
    fn look(&mut self) {
        if self.over {
            return self.waits.iter().for_each(|(who, _)| who.stop());
        }
        // (Its own thread is one more; and tasks that no thread can begin
        // change nothing.)
        let all = (self.tasks + 1).min(super::MOST_THREADS + 1);
        if self.waits.len() < all || self.waits.iter().any(|(who, on)| who.is_stopped() || on.is_ready()) {
            return;
        }
        if let Some(i) = self.waits.iter().position(|(_, on)| matches!(on, On::Channel(..))) {
            let (who, _) = self.waits.remove(i);
            who.give_up();
        }
    }
}

/// Sleeps until the bell of `me` rings; `false` when nothing will ever ring
/// it (see above).
pub fn pause(me: &Arc<Work>, on: On) -> bool {
    let group = here();
    {
        let mut inner = group.inner();
        inner.waits.push((me.clone(), on));
        inner.look();
    }
    me.pause(None);
    group.inner().waits.retain(|(who, _)| !Arc::ptr_eq(who, me));
    !me.gave_up()
}
