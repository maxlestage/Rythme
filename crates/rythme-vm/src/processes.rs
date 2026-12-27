//! Stopping a program that Rythme started, with the programs it started
//! itself: `run(... {seconds: 5})` when the time is over, and `rythme run
//! --watch` when a file changes. Only what Rythme started is stopped, found
//! by its id and those of its children.

use std::process::{Child, Command};

/// Stops `child`, everything it started, and (`group`) its group of
/// processes, then forgets it. `false` when it goes on: the system does not
/// let an ordinary user stop a program that became another one (`sudo`).
pub fn stop(child: &mut Child, group: bool) -> bool {
    sys::stop(child.id(), group);
    let _ = child.kill();
    ended(child, 200)
}

/// Whether `child` ends in this time, in hundredths of a second.
fn ended(child: &mut Child, time: usize) -> bool {
    for _ in 0..time {
        if !matches!(child.try_wait(), Ok(None)) {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    false
}

/// Stops `child` as Ctrl-C does, which lets a Rythme program put the terminal
/// back as it was, and everything it started.
pub fn interrupt(child: &mut Child) {
    sys::interrupt(child.id());
    if !ended(child, 50) {
        stop(child, false);
    }
}

/// From now on, Ctrl-C (or the end asked by the system) also reaches this
/// process: the group of `child` when it has its own, or `child` alone.
/// Forgotten when the value is dropped.
pub struct Followed(Option<usize>);

pub fn follow(child: &Child, group: bool) -> Followed {
    Followed(sys::follow(child.id(), group))
}

impl Drop for Followed {
    fn drop(&mut self) {
        if let Some(i) = self.0 {
            sys::forget(i);
        }
    }
}

/// `command` starts in a group of processes of its own (nothing to do on
/// Windows, which finds the children of a process otherwise).
pub fn own_group(command: &mut Command) {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(command, 0);
    #[cfg(not(unix))]
    let _ = command;
}

/// Passes a signal on to the programs followed. Called from a signal
/// handler: no allocation, no lock.
#[cfg(unix)]
pub fn pass_on(signal: std::os::raw::c_int) {
    sys::pass_on(signal);
}

#[cfg(unix)]
mod sys {
    use std::os::raw::c_int;
    use std::process::Command;
    use std::sync::atomic::{AtomicI32, Ordering};
    use std::sync::Once;

    extern "C" {
        fn kill(pid: c_int, sig: c_int) -> c_int;
        fn signal(sig: c_int, handler: usize) -> usize;
        fn raise(sig: c_int) -> c_int;
    }

    const SIGHUP: c_int = 1;
    const SIGINT: c_int = 2;
    const SIGKILL: c_int = 9;
    const SIGTERM: c_int = 15;
    const SIGSTOP: c_int = if cfg!(target_os = "linux") { 19 } else { 17 };
    const SIGCONT: c_int = if cfg!(target_os = "linux") { 18 } else { 19 };
    const SIG_DFL: usize = 0;
    const SIG_ERR: usize = usize::MAX;

    /// What the signals are passed on to: a process, or minus a group; 0 is free.
    static FOLLOWED: [AtomicI32; 64] = [const { AtomicI32::new(0) }; 64];
    static WATCH: Once = Once::new();

    pub fn pass_on(sig: c_int) {
        for slot in &FOLLOWED {
            let to = slot.load(Ordering::SeqCst);
            if to != 0 {
                // SAFETY: `kill` may be called in a signal handler.
                unsafe { kill(to, sig) };
            }
        }
    }

    extern "C" fn on_signal(sig: c_int) {
        pass_on(sig);
        crate::builtins::terminal::restore();
        // SAFETY: `signal` and `raise` may be called in a signal handler; the
        // program then stops as this signal always stops it.
        unsafe {
            signal(sig, SIG_DFL);
            raise(sig);
        }
    }

    pub fn follow(pid: u32, group: bool) -> Option<usize> {
        WATCH.call_once(|| {
            for sig in [SIGHUP, SIGINT, SIGTERM] {
                // SAFETY: the handler only calls functions allowed in one. A
                // signal ignored from the start (`nohup`) stays ignored, and
                // a program that has Rythme inside it keeps its own handler.
                unsafe {
                    let before = signal(sig, on_signal as extern "C" fn(c_int) as usize);
                    if before != SIG_DFL && before != SIG_ERR {
                        signal(sig, before);
                    }
                }
            }
        });
        let pid = c_int::try_from(pid).ok()?;
        let to = if group { -pid } else { pid };
        FOLLOWED.iter().position(|slot| slot.compare_exchange(0, to, Ordering::SeqCst, Ordering::SeqCst).is_ok())
    }

    pub fn forget(slot: usize) {
        FOLLOWED[slot].store(0, Ordering::SeqCst);
    }

    /// The parent of each process of the computer: `(process, parent)`.
    fn parents() -> Vec<(c_int, c_int)> {
        if let Ok(entries) = std::fs::read_dir("/proc") {
            let found: Vec<_> = entries
                .flatten()
                .filter_map(|e| {
                    let pid = e.file_name().to_str()?.parse().ok()?;
                    let stat = std::fs::read(e.path().join("stat")).ok()?;
                    let stat = String::from_utf8_lossy(&stat);
                    // `12 (a name) S 1 ...`: the name may hold anything.
                    Some((pid, stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()?))
                })
                .collect();
            if !found.is_empty() {
                return found;
            }
        }
        // macOS has no /proc.
        let Ok(out) = Command::new("ps").args(["-axo", "pid=,ppid="]).output() else { return Vec::new() };
        let pair = |l: &str| {
            let mut words = l.split_whitespace().map(|w| w.parse().ok());
            Some((words.next()??, words.next()??))
        };
        String::from_utf8_lossy(&out.stdout).lines().filter_map(pair).collect()
    }

    fn send(pid: c_int, sig: c_int) {
        // SAFETY: `kill` only sends a signal.
        unsafe { kill(pid, sig) };
    }

    /// `pid` and everything it started, all paused. `pid` is a child not
    /// waited for yet, so its number cannot belong to another program; its
    /// children are paused before theirs are looked for, so that none starts
    /// another one, or ends and leaves its number.
    fn paused(pid: u32) -> Vec<c_int> {
        let Some(pid) = c_int::try_from(pid).ok().filter(|p| *p > 1) else { return Vec::new() };
        let mut all = vec![pid];
        send(pid, SIGSTOP);
        loop {
            let found: Vec<c_int> =
                parents().into_iter().filter(|(p, parent)| *p > 1 && all.contains(parent) && !all.contains(p)).map(|(p, _)| p).collect();
            if found.is_empty() {
                return all;
            }
            for p in found {
                send(p, SIGSTOP);
                all.push(p);
            }
        }
    }

    pub fn stop(pid: u32, group: bool) {
        let all = paused(pid);
        for p in &all {
            send(*p, SIGKILL);
        }
        if let (true, Some(pid)) = (group, all.first()) {
            send(-pid, SIGKILL);
        }
    }

    pub fn interrupt(pid: u32) {
        let all = paused(pid);
        for p in all.iter().skip(1) {
            send(*p, SIGKILL);
        }
        if let Some(pid) = all.first() {
            send(*pid, SIGINT);
            send(*pid, SIGCONT);
        }
    }
}

#[cfg(not(unix))]
mod sys {
    use std::process::{Command, Stdio};

    /// Ctrl-C reaches every program of a console on Windows.
    pub fn follow(_pid: u32, _group: bool) -> Option<usize> {
        None
    }

    pub fn forget(_slot: usize) {}

    pub fn interrupt(pid: u32) {
        stop(pid, false);
    }

    pub fn stop(pid: u32, _group: bool) {
        let mut c = Command::new("taskkill");
        c.args(["/F", "/T", "/PID", &pid.to_string()]);
        let _ = c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}
