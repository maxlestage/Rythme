//! Where the output of a program goes: the terminal, or a buffer when Rythme
//! runs inside a web page (the playground).

use std::cell::RefCell;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::source::Span;

/// Start and end of an error message inside captured output.
pub const ERR_START: char = '\u{1}';
pub const ERR_END: char = '\u{2}';

/// Where the output goes instead of the terminal: the text, and whether it
/// is an error message.
pub type Sink = Box<dyn Fn(&str, bool)>;

/// A text that several threads write: those of a program and of its tasks.
pub type Shared = Arc<Mutex<String>>;

thread_local! {
    static CAPTURE: RefCell<Option<String>> = const { RefCell::new(None) };
    static SHARED: RefCell<Option<Shared>> = const { RefCell::new(None) };
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
    static NO_INPUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What runs when the program calls `exit(code)` (see [`on_exit`]).
pub type ExitHook = Box<dyn FnOnce(i32)>;

thread_local! {
    static EXIT_HOOK: RefCell<Option<ExitHook>> = const { RefCell::new(None) };
}

/// `hook` runs when the program calls `exit(code)`, just before Rythme stops
/// (`rythme run --format json` prints its report there).
pub fn on_exit(hook: ExitHook) {
    EXIT_HOOK.with(|h| *h.borrow_mut() = Some(hook));
}

/// Forgets the hook given to [`on_exit`].
pub fn clear_on_exit() {
    EXIT_HOOK.with(|h| *h.borrow_mut() = None);
}

/// Runs the hook given to [`on_exit`], if any.
pub fn before_exit(code: i32) {
    show_held();
    if let Some(hook) = EXIT_HOOK.with(|h| h.borrow_mut().take()) {
        hook(code);
    }
}

/// What [`quit`] does last: the terminal back as it was.
static LAST: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

pub fn at_quit(last: fn()) {
    let _ = LAST.set(last);
}

/// Ends the process now, tasks that still run included.
///
/// On Windows, `ExitProcess` stops the other threads, wherever they are, then runs the last code
/// of the libraries: when one of them waits for a lock of a thread stopped so, it never ends.
/// `TerminateProcess` stops everything at once.
pub fn quit(code: i32) -> ! {
    #[cfg(windows)]
    {
        extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn TerminateProcess(process: *mut std::ffi::c_void, code: u32) -> i32;
        }
        let _ = std::io::stdout().flush();
        if let Some(last) = LAST.get() {
            last();
        }
        // SAFETY: the handle is that of this process.
        unsafe { TerminateProcess(GetCurrentProcess(), code as u32) };
    }
    std::process::exit(code)
}

/// From now on, output goes to `sink` (the debugger of an editor, whose
/// standard output carries its protocol).
pub fn set_sink(sink: Sink) {
    SINK.with(|s| *s.borrow_mut() = Some(sink));
}

fn sunk(text: &str, err: bool) -> bool {
    SINK.with(|s| match s.borrow().as_ref() {
        Some(sink) => {
            sink(text, err);
            true
        }
        None => false,
    })
}

/// `sunk` for a line: the line break is added only when there is a sink.
fn sunk_line(text: &str) -> bool {
    SINK.with(|s| match s.borrow().as_ref() {
        Some(sink) => {
            sink(&format!("{text}\n"), false);
            true
        }
        None => false,
    })
}

static STAYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// From now on, a program that calls `exit` stops with an error, not the whole
/// process: an application runs it (`embed/`).
pub fn stay() {
    STAYS.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Does `exit` stop only the program? (See `stay`. In a web page, always.)
pub fn stays() -> bool {
    cfg!(target_os = "unknown") || STAYS.load(std::sync::atomic::Ordering::Relaxed)
}

/// From now on, the program reads no input: `input` finds its end (the
/// standard input carries the protocol of the debugger).
pub fn close_input() {
    NO_INPUT.with(|n| n.set(true));
}

/// From now on, what this thread writes goes to `to` (an application reads it).
pub fn share(to: Option<Shared>) {
    SHARED.with(|s| *s.borrow_mut() = to);
}

/// What `share` was given on this thread.
pub fn shared() -> Option<Shared> {
    SHARED.with(|s| s.borrow().clone())
}

/// What was written since the last time.
pub fn take_shared() -> String {
    shared().map(|s| std::mem::take(&mut *s.lock().unwrap_or_else(PoisonError::into_inner))).unwrap_or_default()
}

/// Is the input closed by `close_input`?
pub fn input_closed() -> bool {
    NO_INPUT.with(|n| n.get())
}

/// From now on, output is kept in a buffer instead of being printed.
pub fn capture() {
    CAPTURE.with(|c| *c.borrow_mut() = Some(String::new()));
}

/// What `f` writes, instead of printing it (or adding it to what is captured
/// around it).
pub fn captured_by<T>(f: impl FnOnce() -> T) -> (T, String) {
    let outer = CAPTURE.with(|c| c.borrow_mut().replace(String::new()));
    let r = f();
    (r, CAPTURE.with(|c| std::mem::replace(&mut *c.borrow_mut(), outer)).unwrap_or_default())
}

/// Stops capturing and returns what was written. Error messages are wrapped
/// in `ERR_START` ... `ERR_END`.
pub fn take_captured() -> String {
    CAPTURE.with(|c| c.borrow_mut().take().unwrap_or_default())
}

/// Does the output go somewhere else than the standard output (a buffer, or
/// the sink of a debugger)? The codes of the terminal are then left out.
pub fn redirected() -> bool {
    CAPTURE.with(|c| c.borrow().is_some()) || SHARED.with(|s| s.borrow().is_some()) || SINK.with(|s| s.borrow().is_some())
}

fn captured(f: impl FnOnce(&mut String)) -> bool {
    CAPTURE.with(|c| match c.borrow_mut().as_mut() {
        Some(buf) => {
            f(buf);
            true
        }
        None => SHARED.with(|s| match s.borrow().as_ref() {
            Some(shared) => {
                f(&mut shared.lock().unwrap_or_else(PoisonError::into_inner));
                true
            }
            None => false,
        }),
    })
}

/// When the reader of the output went away (`rythme prog.ry | head`), stop
/// quietly instead of computing output that nobody will read.
fn stop_if_closed(result: std::io::Result<()>) {
    if let Err(e) = result {
        if e.kind() == std::io::ErrorKind::BrokenPipe {
            quit(0);
        }
    }
}

thread_local! {
    /// Warnings not shown yet: the place of each one, and its text.
    static HELD: RefCell<Vec<(Option<Span>, String)>> = const { RefCell::new(Vec::new()) };
}

/// Shows this warning before anything else is written or read, or at the end
/// of the program. An error at the same place makes it useless (`forget_held`).
pub fn hold(at: Option<Span>, text: String) {
    HELD.with(|h| h.borrow_mut().push((at, text)));
}

/// Is a warning waiting to be shown?
pub fn holding() -> bool {
    HELD.with(|h| !h.borrow().is_empty())
}

pub fn forget_held(at: Span) {
    HELD.with(|h| h.borrow_mut().retain(|(a, _)| *a != Some(at)));
}

/// Shows the warnings that wait.
pub fn show_held() {
    for (_, text) in HELD.with(|h| std::mem::take(&mut *h.borrow_mut())) {
        err(&text);
    }
}

/// Writes text on the standard output.
pub fn out(text: &str) {
    show_held();
    if !captured(|b| b.push_str(text)) && !sunk(text, false) {
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        stop_if_closed(lock.write_all(text.as_bytes()).and_then(|_| lock.flush()));
    }
}

pub fn out_line(text: &str) {
    show_held();
    if !captured(|b| {
        b.push_str(text);
        b.push('\n');
    }) && !sunk_line(text)
    {
        let stdout = std::io::stdout();
        let mut lock = stdout.lock();
        stop_if_closed(writeln!(lock, "{text}"));
    }
}

/// Writes text on the error output. If it cannot be written (closed or full),
/// the text is lost, but the program goes on.
pub fn err(text: &str) {
    show_held();
    if !captured(|b| {
        b.push(ERR_START);
        b.push_str(text);
        b.push(ERR_END);
    }) && !sunk(text, true)
    {
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().write_all(text.as_bytes());
    }
}

pub fn err_line(text: &str) {
    err(&format!("{text}\n"));
}

/// Current time in seconds.
#[cfg(not(target_os = "unknown"))]
pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

/// Current time in seconds, given by the web page.
#[cfg(target_os = "unknown")]
pub fn now() -> f64 {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn rythme_now() -> f64;
    }
    // SAFETY: the playground page provides this function; it takes no argument.
    unsafe { rythme_now() / 1000.0 }
}

/// How many minutes the local time is ahead of UTC at the moment `secs`
/// (seconds since 1970), if the system tells: on Unix, from its time zone
/// settings (`TZ`, `/etc/localtime`).
#[cfg(all(unix, target_pointer_width = "64"))]
pub fn local_offset(secs: i64) -> Option<i64> {
    use std::os::raw::{c_int, c_long};
    /// The `struct tm` of C: its first nine fields are the same everywhere;
    /// `rest` leaves room for the fields that some systems add after them.
    #[repr(C)]
    struct Tm {
        sec: c_int,
        min: c_int,
        hour: c_int,
        mday: c_int,
        mon: c_int,
        year: c_int,
        wday: c_int,
        yday: c_int,
        isdst: c_int,
        rest: [u64; 8],
    }
    extern "C" {
        // On 64-bit Unix systems, `time_t` is a `long`.
        fn localtime_r(t: *const c_long, tm: *mut Tm) -> *mut Tm;
    }
    let t: c_long = secs;
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, rest: [0; 8] };
    // SAFETY: both pointers point to valid values of the right size, and
    // `localtime_r` writes only into `tm`.
    if unsafe { localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    let days = days_from_civil(i64::from(tm.year) + 1900, i64::from(tm.mon) + 1, i64::from(tm.mday));
    let local = days * 86_400 + i64::from(tm.hour) * 3600 + i64::from(tm.min) * 60 + i64::from(tm.sec);
    Some((local - secs).div_euclid(60))
}

/// How many minutes the local time is ahead of UTC, given by the web page.
#[cfg(target_os = "unknown")]
pub fn local_offset(secs: i64) -> Option<i64> {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn rythme_offset(ms: f64) -> f64;
    }
    // SAFETY: the playground page provides this function; it takes a number.
    let minutes = unsafe { rythme_offset(secs as f64 * 1000.0) };
    minutes.is_finite().then(|| minutes.round() as i64)
}

/// Elsewhere, the local offset is not known: dates are in UTC.
#[cfg(not(any(all(unix, target_pointer_width = "64"), target_os = "unknown")))]
pub fn local_offset(_secs: i64) -> Option<i64> {
    None
}

/// The folder of the temporary files. In WebAssembly, only the folders that were given exist:
/// that of `TMPDIR`, `/tmp`, or else the current one.
pub fn temp_dir() -> PathBuf {
    if !cfg!(target_os = "wasi") {
        return std::env::temp_dir();
    }
    let given = std::env::var_os("TMPDIR").map(PathBuf::from).into_iter().chain([PathBuf::from("/tmp")]);
    given.into_iter().find(|p| p.is_dir()).unwrap_or_else(|| PathBuf::from("."))
}

/// A number that no other program running now has (in WebAssembly, nothing gives one).
pub fn process_id() -> u32 {
    if cfg!(target_arch = "wasm32") {
        return 0;
    }
    std::process::id()
}

pub trait RealPath {
    /// The one full path of an existing file or folder, however it is written: without `..`, nor
    /// links. In WebAssembly, the links stay: nothing says where they go.
    fn real(&self) -> std::io::Result<PathBuf>;
}

impl RealPath for Path {
    fn real(&self) -> std::io::Result<PathBuf> {
        if !cfg!(target_os = "wasi") {
            return self.canonicalize();
        }
        std::fs::metadata(self)?;
        let mut path = std::env::current_dir().unwrap_or_default();
        for part in self.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir => drop(path.pop()),
                part => path.push(part),
            }
        }
        Ok(path)
    }
}

/// The number of days from 1 January 1970 to this day (negative before).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
