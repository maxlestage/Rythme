//! The terminal: the screen (clear it, move the cursor, draw a whole frame),
//! colors and styles of texts, its size, and the keys of the keyboard read one
//! at a time, without Enter, for menus and games.
//!
//! What is written goes through `crate::io` like `print`. When the output is
//! not a terminal (a file, a pipe, the tests, the playground), the functions
//! that move or clear write nothing, `style` gives the text as it is, `draw_screen`
//! prints its lines one after the other, and the keys cannot be read: an `Err`
//! says why.
//!
//! Reading keys needs the terminal in "raw" mode: no echo, no waiting for
//! Enter. On Unix, the flags of `termios` (through the C library, as Rust
//! does itself), on Windows the mode of the console (`SetConsoleMode`). The
//! mode stays raw from the first key read, so that keys typed while the
//! program draws do not show; `input` puts it back to normal, and so do the
//! end of the program and Ctrl-C (which still stops it, like everywhere).

use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::*;
use crate::symbol::Sym;

// ----- the screen ------------------------------------------------------------

/// Is the standard output a terminal that understands escape codes?
pub fn screen() -> bool {
    if cfg!(target_os = "unknown") || crate::io::redirected() || !std::io::stdout().is_terminal() {
        return false;
    }
    if std::env::var_os("TERM").is_some_and(|t| t == "dumb") {
        return false;
    }
    sys::enable_codes()
}

/// Writes these escape codes, if the output is a terminal.
fn codes(s: &str) {
    if screen() {
        crate::io::out(s);
    }
}

pub(super) fn clear_screen(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    codes("\x1b[2J\x1b[H");
    Ok(Value::Unit)
}

/// The code that puts the cursor at `row` and `column`, counted from 0.
fn cursor_code(row: i64, column: i64) -> String {
    format!("\x1b[{};{}H", row + 1, column + 1)
}

pub(super) fn move_cursor(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let row = int(a, 0, "move_cursor", span)?;
    let column = int(a, 1, "move_cursor", span)?;
    if row < 0 || column < 0 || row > 99_999 || column > 99_999 {
        return Err(invalid(
            t!(
                "`move_cursor` counts rows and columns from 0 (the top left corner), so it needs numbers from 0 to 99999, not {row} and {column}",
                "`move_cursor` compte les lignes et les colonnes à partir de 0 (le coin en haut à gauche), il lui faut donc des nombres de 0 à 99999, pas {row} et {column}"
            ),
            span,
        ));
    }
    codes(&cursor_code(row, column));
    Ok(Value::Unit)
}

/// Is the cursor hidden by the program? It is shown again when the program ends.
static CURSOR_HIDDEN: AtomicBool = AtomicBool::new(false);

pub(super) fn hide_cursor(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    if screen() {
        sys::watch_exit();
        CURSOR_HIDDEN.store(true, AtomicOrdering::SeqCst);
        crate::io::out("\x1b[?25l");
    }
    Ok(Value::Unit)
}

pub(super) fn show_cursor(_: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    if screen() {
        CURSOR_HIDDEN.store(false, AtomicOrdering::SeqCst);
        crate::io::out("\x1b[?25h");
    }
    Ok(Value::Unit)
}

/// The codes of a whole frame: from the top left corner, each line, the end
/// of each line cleared (a shorter line leaves nothing of the previous frame),
/// then the rest of the screen. Written at once, the frame never flickers.
fn frame(lines: &[String]) -> String {
    let mut out = String::from("\x1b[H");
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(line);
        out.push_str("\x1b[K");
    }
    out.push_str("\x1b[J");
    out
}

pub(super) fn draw_screen(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let l = list(a, 0, "draw_screen", span)?;
    let lines: Vec<String> = l.iter().map(Value::display).collect();
    if lines.iter().map(|s| s.len() + 8).sum::<usize>() > MAX_TEXT {
        return Err(too_big(false, span));
    }
    if screen() {
        crate::io::out(&frame(&lines));
    } else {
        // A file or a pipe gets the frames one after the other, as lines.
        let mut out = String::new();
        for line in &lines {
            out.push_str(line);
            out.push('\n');
        }
        crate::io::out(&out);
    }
    Ok(Value::Unit)
}

pub(super) fn terminal_size(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    if !screen() {
        return Ok(it.err(text_value(t!(
            "the output of the program is not a terminal (but a file, another program or a test), so it has no size",
            "la sortie du programme n'est pas un terminal (mais un fichier, un autre programme ou un test), elle n'a donc pas de taille"
        ))));
    }
    Ok(match sys::size() {
        Some((columns, rows)) => {
            let mut r = Record::new();
            r.set(Rc::from("columns"), Value::Int(i64::from(columns)));
            r.set(Rc::from("rows"), Value::Int(i64::from(rows)));
            it.ok(Value::Record(Rc::new(r)))
        }
        None => it.err(text_value(t!(
            "the terminal does not tell its size (the variables COLUMNS and LINES can give it)",
            "le terminal ne donne pas sa taille (les variables COLUMNS et LINES peuvent la donner)"
        ))),
    })
}

// ----- colors and styles -------------------------------------------------------

/// The styles of `style`, with their codes (SGR, ECMA-48).
const STYLES: &[(&str, u8)] = &[
    ("bold", 1),
    ("dim", 2),
    ("italic", 3),
    ("underline", 4),
    ("reverse", 7),
    ("black", 30),
    ("red", 31),
    ("green", 32),
    ("yellow", 33),
    ("blue", 34),
    ("magenta", 35),
    ("cyan", 36),
    ("white", 37),
    ("gray", 90),
    ("on_black", 40),
    ("on_red", 41),
    ("on_green", 42),
    ("on_yellow", 43),
    ("on_blue", 44),
    ("on_magenta", 45),
    ("on_cyan", 46),
    ("on_white", 47),
    ("on_gray", 100),
];

/// Are colors written? `NO_COLOR` turns them off, `CLICOLOR_FORCE` writes
/// them even to a file or a pipe (for `less -R`), as most programs do.
fn colors() -> bool {
    if cfg!(target_os = "unknown") || std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var_os("CLICOLOR_FORCE").is_some_and(|v| !v.is_empty() && v != "0") && !crate::io::redirected() {
        return true;
    }
    screen()
}

/// The text with the codes of these styles around it. A styled text inside
/// it ends with the code that resets every style: the styles of the outside
/// are given again after it.
fn styled(s: &str, codes: &[u8]) -> String {
    if codes.is_empty() {
        return s.to_string();
    }
    let start = format!("\x1b[{}m", codes.iter().map(u8::to_string).collect::<Vec<_>>().join(";"));
    format!("{start}{}\x1b[0m", s.replace("\x1b[0m", &format!("\x1b[0m{start}")))
}

pub(super) fn style(_: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let s = text(a, 0, "style", span)?;
    let names: Vec<&Value> = match &a[1] {
        Value::List(l) => l.iter().collect(),
        v => vec![v],
    };
    let all = || STYLES.iter().map(|(n, _)| format!(":{n}")).collect::<Vec<_>>().join(" ");
    let mut found = Vec::with_capacity(names.len());
    for v in names {
        let Value::Symbol(sym) = v else {
            let got = v.describe();
            return Err(Diagnostic::error(
                "E005",
                t!(
                    "`style` needs a style like :red, or a list of styles like [:bold :green], not {got}",
                    "`style` a besoin d'un style comme :red, ou d'une liste de styles comme [:bold :green], pas {got}"
                ),
            )
            .at(span)
            .help(usage("style"))
            .boxed());
        };
        let name = sym.name();
        match STYLES.iter().find(|(n, _)| **n == *name) {
            Some((_, code)) => found.push(*code),
            None => {
                let styles = all();
                return Err(invalid(
                    t!("unknown style `:{name}`: the styles are {styles}", "style inconnu `:{name}` : les styles sont {styles}"),
                    span,
                ));
            }
        }
    }
    Ok(if colors() { text_value(styled(s, &found)) } else { a[0].clone() })
}

// ----- keys ----------------------------------------------------------------------

/// A key of the keyboard: a character, or a key with a name (`:up`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Char(char),
    Named(&'static str),
}

impl Key {
    fn value(self) -> Value {
        match self {
            Key::Char(c) => text_value(c.to_string()),
            Key::Named(n) => Value::Symbol(Sym::new(n)),
        }
    }
}

/// What the start of the bytes read from a terminal is.
#[derive(PartialEq, Eq, Debug)]
pub enum Decoded {
    /// A key, written by this many bytes.
    Key(Key, usize),
    /// This many bytes that are not a key (an unknown escape sequence): skipped.
    Skip(usize),
    /// The start of a key: more bytes are on their way.
    Incomplete,
    /// No bytes.
    Empty,
}

const CTRL: [&str; 26] = [
    "ctrl_a", "ctrl_b", "ctrl_c", "ctrl_d", "ctrl_e", "ctrl_f", "ctrl_g", "ctrl_h", "ctrl_i", "ctrl_j", "ctrl_k", "ctrl_l", "ctrl_m",
    "ctrl_n", "ctrl_o", "ctrl_p", "ctrl_q", "ctrl_r", "ctrl_s", "ctrl_t", "ctrl_u", "ctrl_v", "ctrl_w", "ctrl_x", "ctrl_y", "ctrl_z",
];

/// The key of a control character: Enter, Tab, Backspace, or Ctrl and a letter.
fn control(b: u8) -> Option<Key> {
    Some(Key::Named(match b {
        b'\r' | b'\n' => "enter",
        b'\t' => "tab",
        0x7f | 0x08 => "backspace",
        0x1b => "escape",
        1..=26 => CTRL[usize::from(b - 1)],
        _ => return None,
    }))
}

/// The key of the final letter of `ESC [ ... x` or `ESC O x`.
fn letter_key(b: u8) -> Option<&'static str> {
    Some(match b {
        b'A' => "up",
        b'B' => "down",
        b'C' => "right",
        b'D' => "left",
        b'H' => "home",
        b'F' => "end",
        b'P' => "f1",
        b'Q' => "f2",
        b'R' => "f3",
        b'S' => "f4",
        b'Z' => "shift_tab",
        b'M' => "enter",
        _ => return None,
    })
}

/// The key of `ESC [ n ~`.
fn tilde_key(n: u32) -> Option<&'static str> {
    Some(match n {
        1 | 7 => "home",
        2 => "insert",
        3 => "delete",
        4 | 8 => "end",
        5 => "page_up",
        6 => "page_down",
        11 => "f1",
        12 => "f2",
        13 => "f3",
        14 => "f4",
        15 => "f5",
        17 => "f6",
        18 => "f7",
        19 => "f8",
        20 => "f9",
        21 => "f10",
        23 => "f11",
        24 => "f12",
        _ => return None,
    })
}

/// The first key written in `bytes`, as terminals write them: UTF-8 for
/// characters, control characters, and the escape sequences of VT100 and
/// xterm for arrows, function keys... (with Shift or Ctrl, the same key).
pub fn decode(bytes: &[u8]) -> Decoded {
    let Some(&first) = bytes.first() else { return Decoded::Empty };
    if first == 0x1b {
        return match bytes.get(1) {
            None => Decoded::Incomplete,
            Some(b'[') => {
                // ESC [ parameters (0x30-0x3F), intermediates (0x20-0x2F), final (0x40-0x7E).
                let mut i = 2;
                while i < bytes.len() && (0x20..=0x3f).contains(&bytes[i]) {
                    i += 1;
                }
                if i >= bytes.len() {
                    return if i > 32 { Decoded::Skip(i) } else { Decoded::Incomplete };
                }
                let fin = bytes[i];
                if !(0x40..=0x7e).contains(&fin) {
                    return Decoded::Skip(i);
                }
                let params = std::str::from_utf8(&bytes[2..i]).unwrap_or("");
                let key =
                    if fin == b'~' { params.split(';').next().and_then(|n| n.parse().ok()).and_then(tilde_key) } else { letter_key(fin) };
                match key {
                    Some(k) => Decoded::Key(Key::Named(k), i + 1),
                    None => Decoded::Skip(i + 1),
                }
            }
            Some(b'O') => match bytes.get(2) {
                None => Decoded::Incomplete,
                Some(&b) => match letter_key(b) {
                    Some(k) => Decoded::Key(Key::Named(k), 3),
                    None => Decoded::Skip(3),
                },
            },
            // Escape, then another key (Alt and a key, or Escape typed twice).
            Some(_) => Decoded::Key(Key::Named("escape"), 1),
        };
    }
    if first == b'\r' && bytes.get(1) == Some(&b'\n') {
        return Decoded::Key(Key::Named("enter"), 2);
    }
    if first < 0x20 || first == 0x7f {
        return match control(first) {
            Some(k) => Decoded::Key(k, 1),
            None => Decoded::Skip(1),
        };
    }
    let len = match first {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return Decoded::Skip(1),
    };
    if bytes.len() < len {
        // A character cut in two: the rest comes, unless what is there is already wrong.
        return if bytes[1..].iter().all(|b| b & 0xc0 == 0x80) { Decoded::Incomplete } else { Decoded::Skip(1) };
    }
    match std::str::from_utf8(&bytes[..len]).ok().and_then(|s| s.chars().next()) {
        Some(c) => Decoded::Key(Key::Char(c), len),
        None => Decoded::Skip(1),
    }
}

/// The key when nothing more comes after an incomplete start: Escape alone,
/// or nothing (a cut character, skipped).
fn decode_alone(bytes: &[u8]) -> Decoded {
    if bytes.first() == Some(&0x1b) {
        Decoded::Key(Key::Named("escape"), 1)
    } else {
        Decoded::Skip(1)
    }
}

/// Why keys cannot be read here, if they cannot.
fn no_keys(it: &Interp, f: &str) -> Option<String> {
    if cfg!(target_arch = "wasm32") {
        return Some(browser(f));
    }
    if it.sandboxed {
        return Some(sandbox(f));
    }
    if crate::io::input_closed() || crate::io::redirected() || !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Some(t!(
            "`{f}` reads the keys of a terminal, but this program does not run in one (its input or its output is a file, another program or a test): run it in a terminal, or read lines with `input`",
            "`{f}` lit les touches d'un terminal, mais ce programme ne tourne pas dans un terminal (son entrée ou sa sortie est un fichier, un autre programme ou un test) : lancez-le dans un terminal, ou lisez des lignes avec `input`"
        ));
    }
    if !sys::SUPPORTED {
        return Some(t!(
            "`{f}` cannot read the keys one by one on this system: read lines with `input`",
            "`{f}` ne peut pas lire les touches une par une sur ce système : lisez des lignes avec `input`"
        ));
    }
    None
}

pub fn browser(f: &str) -> String {
    if cfg!(target_os = "wasi") {
        return wasi(f);
    }
    t!(
        "`{f}` is not available in the browser: the playground has no terminal and no network. Run the program on your computer: rythme file.ry",
        "`{f}` n'est pas disponible dans le navigateur : le playground n'a ni terminal ni réseau. Lancez le programme sur votre ordinateur : rythme fichier.ry"
    )
}

/// The same in WebAssembly outside of a browser (`rythme.wasm`).
pub fn wasi(f: &str) -> String {
    t!(
        "`{f}` is not available in `rythme.wasm`: a program in WebAssembly has files, but no network, no keys and no other programs. Run it with the Rythme of your computer: rythme file.ry",
        "`{f}` n'est pas disponible dans `rythme.wasm` : un programme en WebAssembly a des fichiers, mais ni réseau, ni touches, ni autres programmes. Lancez-le avec le Rythme de votre ordinateur : rythme fichier.ry"
    )
}

pub fn sandbox(f: &str) -> String {
    t!(
        "`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) has no keyboard and no network. Run it yourself: rythme file.ry",
        "`{f}` n'est pas disponible dans le bac à sable : un programme lancé par un outil (`--sandbox`) n'a ni clavier ni réseau. Lancez-le vous-même : rythme fichier.ry"
    )
}

/// The bytes read from the keyboard but not yet given as keys (several keys
/// typed quickly, or pasted, arrive together).
static PENDING: Mutex<Vec<u8>> = Mutex::new(Vec::new());

/// How long to wait for the rest of an escape sequence after `ESC`: the
/// Escape key alone writes only `ESC`.
const ESCAPE_WAIT: Duration = Duration::from_millis(30);

/// The next key, waiting until `deadline` (forever with `None`): `Ok(None)`
/// when it passed without a key.
fn next_key(deadline: Option<Instant>) -> Result<Option<Key>, String> {
    sys::raw()?;
    let mut pending = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    loop {
        let decoded = decode(&pending);
        match decoded {
            Decoded::Key(k, n) => {
                pending.drain(..n);
                return Ok(Some(k));
            }
            Decoded::Skip(n) => {
                pending.drain(..n);
                continue;
            }
            Decoded::Incomplete | Decoded::Empty => {}
        }
        let wait =
            if decoded == Decoded::Incomplete { Some(ESCAPE_WAIT) } else { deadline.map(|d| d.saturating_duration_since(Instant::now())) };
        let mut buf = [0u8; 64];
        match sys::read_bytes(&mut buf, wait)? {
            Some(0) => {
                return Err(t!(
                    "the keyboard input was closed: no more keys to read",
                    "la saisie au clavier a été fermée : plus aucune touche à lire"
                ))
            }
            Some(n) => pending.extend_from_slice(&buf[..n]),
            None if decoded == Decoded::Incomplete => match decode_alone(&pending) {
                Decoded::Key(k, n) => {
                    pending.drain(..n);
                    return Ok(Some(k));
                }
                Decoded::Skip(n) => {
                    pending.drain(..n);
                }
                _ => {}
            },
            None => return Ok(None),
        }
    }
}

pub(super) fn read_key(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    crate::io::show_held();
    if let Some(e) = no_keys(it, "read_key") {
        return Ok(it.err(text_value(e)));
    }
    Ok(match next_key(None) {
        // Without a deadline, the wait ends with a key.
        Ok(k) => it.ok(k.map_or(Value::Unit, Key::value)),
        Err(e) => it.err(text_value(e)),
    })
}

pub(super) fn read_key_timeout(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    crate::io::show_held();
    let ms = number(a, 0, "read_key_timeout", span)?;
    if ms.is_nan() || !(0.0..=86_400_000.0).contains(&ms) {
        return Err(invalid(
            t!(
                "`read_key_timeout` waits a number of milliseconds from 0 to 86400000 (a day), not {ms}",
                "`read_key_timeout` attend un nombre de millisecondes de 0 à 86400000 (un jour), pas {ms}"
            ),
            span,
        ));
    }
    if let Some(e) = no_keys(it, "read_key_timeout") {
        return Ok(it.err(text_value(e)));
    }
    let deadline = Instant::now() + Duration::from_secs_f64(ms / 1000.0);
    Ok(match next_key(Some(deadline)) {
        Ok(k) => {
            let key = it.option(k.map(Key::value));
            it.ok(key)
        }
        Err(e) => it.err(text_value(e)),
    })
}

/// Before `input` reads a line: the terminal back to normal, with the echo
/// and Enter.
pub fn cooked() {
    sys::cooked();
}

/// What the end of the program, or Ctrl-C, puts back: the mode of the
/// terminal and the cursor. Only what is allowed in a signal handler.
#[cfg_attr(target_os = "unknown", allow(dead_code))]
pub fn restore() {
    sys::cooked();
    if CURSOR_HIDDEN.swap(false, AtomicOrdering::SeqCst) {
        sys::write_out(b"\x1b[?25h");
    }
}

// ----- the system ------------------------------------------------------------------

#[cfg(all(
    unix,
    any(
        all(
            any(target_os = "linux", target_os = "android"),
            not(any(
                target_arch = "powerpc",
                target_arch = "powerpc64",
                target_arch = "mips",
                target_arch = "mips64",
                target_arch = "sparc64"
            ))
        ),
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    )
))]
mod sys {
    //! Unix: `termios` without `ICANON` and `ECHO` (`ISIG` stays, so that Ctrl-C
    //! stops the program; a handler puts the terminal back first), `poll` to
    //! wait for a key, `ioctl(TIOCGWINSZ)` for the size.
    use std::os::raw::{c_int, c_short, c_ulong, c_void};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Once, OnceLock};
    use std::time::Duration;

    pub const SUPPORTED: bool = true;

    #[cfg(any(target_os = "linux", target_os = "android"))]
    mod flags {
        pub type Flag = u32;
        pub const ICANON: Flag = 0o2;
        pub const ECHO: Flag = 0o10;
        pub const TIOCGWINSZ: std::os::raw::c_ulong = 0x5413;
        pub type NFds = std::os::raw::c_ulong;
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    mod flags {
        pub type Flag = std::os::raw::c_ulong;
        pub const ICANON: Flag = 0x100;
        pub const ECHO: Flag = 0x8;
        pub const TIOCGWINSZ: std::os::raw::c_ulong = 0x4008_7468;
        pub type NFds = std::os::raw::c_uint;
    }
    #[cfg(any(target_os = "freebsd", target_os = "openbsd", target_os = "netbsd", target_os = "dragonfly"))]
    mod flags {
        pub type Flag = std::os::raw::c_uint;
        pub const ICANON: Flag = 0x100;
        pub const ECHO: Flag = 0x8;
        pub const TIOCGWINSZ: std::os::raw::c_ulong = 0x4008_7468;
        pub type NFds = std::os::raw::c_uint;
    }
    use flags::*;

    /// The `struct termios` of C: its four flags come first everywhere; `rest`
    /// is larger than what follows them on every system (the control
    /// characters and the speeds), which this code never reads.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Termios {
        iflag: Flag,
        oflag: Flag,
        cflag: Flag,
        lflag: Flag,
        rest: [u64; 12],
    }

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: c_short,
        revents: c_short,
    }

    #[repr(C)]
    struct WinSize {
        rows: u16,
        columns: u16,
        x: u16,
        y: u16,
    }

    extern "C" {
        fn tcgetattr(fd: c_int, t: *mut Termios) -> c_int;
        fn tcsetattr(fd: c_int, when: c_int, t: *const Termios) -> c_int;
        fn poll(fds: *mut PollFd, n: NFds, timeout: c_int) -> c_int;
        fn read(fd: c_int, buf: *mut c_void, n: usize) -> isize;
        fn write(fd: c_int, buf: *const c_void, n: usize) -> isize;
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn signal(sig: c_int, handler: usize) -> usize;
        fn raise(sig: c_int) -> c_int;
        fn atexit(f: extern "C" fn()) -> c_int;
    }

    const TCSANOW: c_int = 0;
    const POLLIN: c_short = 1;
    const SIGINT: c_int = 2;
    const SIG_DFL: usize = 0;
    const SIG_IGN: usize = 1;

    /// The mode of the terminal before the program changed it.
    static ORIGINAL: OnceLock<Termios> = OnceLock::new();
    static RAW: AtomicBool = AtomicBool::new(false);
    static WATCH: Once = Once::new();

    pub fn enable_codes() -> bool {
        true
    }

    extern "C" fn at_exit() {
        super::restore();
    }

    extern "C" fn on_interrupt(sig: c_int) {
        crate::processes::pass_on(sig);
        super::restore();
        // SAFETY: `signal` and `raise` may be called in a signal handler; the
        // program then stops as Ctrl-C always stops it.
        unsafe {
            signal(SIGINT, SIG_DFL);
            raise(SIGINT);
        }
    }

    /// The end of the program and Ctrl-C put the terminal back.
    pub fn watch_exit() {
        WATCH.call_once(|| {
            // SAFETY: both functions are given handlers that only call
            // functions allowed in a signal handler (`tcsetattr`, `write`).
            unsafe {
                atexit(at_exit);
                // A program started with Ctrl-C ignored (in the background) keeps ignoring it.
                if signal(SIGINT, on_interrupt as extern "C" fn(c_int) as usize) == SIG_IGN {
                    signal(SIGINT, SIG_IGN);
                }
            }
        });
    }

    /// The terminal in raw mode (once: it stays so).
    pub fn raw() -> Result<(), String> {
        if RAW.load(Ordering::SeqCst) {
            return Ok(());
        }
        let mut t = Termios { iflag: 0, oflag: 0, cflag: 0, lflag: 0, rest: [0; 12] };
        // SAFETY: `t` is larger than the `termios` of the system, which `tcgetattr` fills.
        if unsafe { tcgetattr(0, &mut t) } != 0 {
            let e = std::io::Error::last_os_error();
            return Err(t!("cannot use the terminal: {e}", "impossible d'utiliser le terminal : {e}"));
        }
        let original = *ORIGINAL.get_or_init(|| t);
        watch_exit();
        let mut raw = original;
        raw.lflag &= !(ICANON | ECHO);
        // SAFETY: `raw` is a `termios` given by the system, with two flags changed.
        if unsafe { tcsetattr(0, TCSANOW, &raw) } != 0 {
            let e = std::io::Error::last_os_error();
            return Err(t!("cannot use the terminal: {e}", "impossible d'utiliser le terminal : {e}"));
        }
        RAW.store(true, Ordering::SeqCst);
        Ok(())
    }

    /// The terminal as it was. Called from a signal handler: no allocation, no lock.
    pub fn cooked() {
        if RAW.swap(false, Ordering::SeqCst) {
            if let Some(t) = ORIGINAL.get() {
                // SAFETY: `t` is the `termios` the system gave.
                unsafe { tcsetattr(0, TCSANOW, t) };
            }
        }
    }

    pub fn write_out(bytes: &[u8]) {
        // SAFETY: the pointer and the length are those of `bytes`.
        unsafe { write(1, bytes.as_ptr().cast(), bytes.len()) };
    }

    /// Reads bytes of the keyboard, waiting at most `wait` (forever with
    /// `None`) for the first one: `Ok(None)` if none came.
    pub fn read_bytes(buf: &mut [u8], wait: Option<Duration>) -> Result<Option<usize>, String> {
        let timeout: c_int = match wait {
            None => -1,
            Some(d) => d.as_millis().min(c_int::MAX as u128) as c_int,
        };
        loop {
            let mut fd = PollFd { fd: 0, events: POLLIN, revents: 0 };
            // SAFETY: one valid `pollfd`.
            let n = unsafe { poll(&mut fd, 1, timeout) };
            if n < 0 {
                let e = std::io::Error::last_os_error();
                // A signal (the window resized): wait again.
                if e.kind() == std::io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(t!("cannot read the keyboard: {e}", "impossible de lire le clavier : {e}"));
            }
            if n == 0 {
                return Ok(None);
            }
            // SAFETY: the pointer and the length are those of `buf`.
            let got = unsafe { read(0, buf.as_mut_ptr().cast(), buf.len()) };
            if got < 0 {
                let e = std::io::Error::last_os_error();
                if matches!(e.kind(), std::io::ErrorKind::Interrupted | std::io::ErrorKind::WouldBlock) {
                    continue;
                }
                return Err(t!("cannot read the keyboard: {e}", "impossible de lire le clavier : {e}"));
            }
            return Ok(Some(got as usize));
        }
    }

    /// The columns and rows of the terminal of the standard output.
    pub fn size() -> Option<(u16, u16)> {
        let mut w = WinSize { rows: 0, columns: 0, x: 0, y: 0 };
        // SAFETY: `TIOCGWINSZ` writes a `winsize` into `w`.
        if unsafe { ioctl(1, TIOCGWINSZ, &mut w as *mut WinSize) } == 0 && w.columns > 0 && w.rows > 0 {
            return Some((w.columns, w.rows));
        }
        let var = |name: &str| std::env::var(name).ok().and_then(|v| v.trim().parse::<u16>().ok()).filter(|n| *n > 0);
        Some((var("COLUMNS")?, var("LINES")?))
    }
}

#[cfg(windows)]
mod sys {
    //! Windows: the mode of the console (`SetConsoleMode`), its input events
    //! (`ReadConsoleInputW`), and the escape codes turned on for its output.
    use std::os::raw::{c_int, c_void};
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::{Once, OnceLock};
    use std::time::{Duration, Instant};

    use super::{Decoded, Key};

    pub const SUPPORTED: bool = true;

    type Handle = *mut c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeyEvent {
        key_down: i32,
        repeat: u16,
        virtual_key: u16,
        scan_code: u16,
        char: u16,
        control: u32,
    }

    /// An `INPUT_RECORD`: its kind, then the largest of its events (16 bytes).
    #[repr(C)]
    struct InputRecord {
        kind: u16,
        event: KeyEvent,
    }

    #[repr(C)]
    struct ScreenBufferInfo {
        size: [i16; 2],
        cursor: [i16; 2],
        attributes: u16,
        window: [i16; 4],
        max_size: [i16; 2],
    }

    extern "system" {
        fn GetStdHandle(n: u32) -> Handle;
        fn GetConsoleMode(h: Handle, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: Handle, mode: u32) -> i32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn ReadConsoleInputW(h: Handle, records: *mut InputRecord, n: u32, read: *mut u32) -> i32;
        fn GetConsoleScreenBufferInfo(h: Handle, info: *mut ScreenBufferInfo) -> i32;
        fn SetConsoleCtrlHandler(handler: Option<extern "system" fn(u32) -> i32>, add: i32) -> i32;
        fn WriteFile(h: Handle, buf: *const c_void, n: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    }
    extern "C" {
        fn atexit(f: extern "C" fn()) -> c_int;
    }

    const STD_INPUT: u32 = -10i32 as u32;
    const STD_OUTPUT: u32 = -11i32 as u32;
    const LINE_INPUT: u32 = 0x2;
    const ECHO_INPUT: u32 = 0x4;
    const VIRTUAL_TERMINAL_PROCESSING: u32 = 0x4;
    const KEY_EVENT: u16 = 1;
    const WAIT_OBJECT_0: u32 = 0;
    const WAIT_TIMEOUT: u32 = 0x102;
    const INFINITE: u32 = u32::MAX;

    static ORIGINAL: AtomicU32 = AtomicU32::new(0);
    static RAW: AtomicBool = AtomicBool::new(false);
    static WATCH: Once = Once::new();
    static CODES: OnceLock<bool> = OnceLock::new();

    fn handle(n: u32) -> Handle {
        // SAFETY: no argument but a constant.
        unsafe { GetStdHandle(n) }
    }

    /// Escape codes in the console (Windows 10 and later).
    pub fn enable_codes() -> bool {
        *CODES.get_or_init(|| {
            let h = handle(STD_OUTPUT);
            let mut mode = 0;
            // SAFETY: `mode` is a valid place for the mode.
            unsafe { GetConsoleMode(h, &mut mode) != 0 && SetConsoleMode(h, mode | VIRTUAL_TERMINAL_PROCESSING) != 0 }
        })
    }

    extern "C" fn at_exit() {
        super::restore();
    }

    extern "system" fn on_ctrl(_: u32) -> i32 {
        super::restore();
        // Not handled: Windows stops the program, as Ctrl-C always does.
        0
    }

    pub fn watch_exit() {
        WATCH.call_once(|| {
            crate::io::at_quit(super::restore);
            // SAFETY: both handlers only call functions of the console.
            unsafe {
                atexit(at_exit);
                SetConsoleCtrlHandler(Some(on_ctrl), 1);
            }
        });
    }

    pub fn raw() -> Result<(), String> {
        if RAW.load(Ordering::SeqCst) {
            return Ok(());
        }
        let h = handle(STD_INPUT);
        let mut mode = 0;
        // SAFETY: `mode` is a valid place for the mode.
        if unsafe { GetConsoleMode(h, &mut mode) } == 0 {
            let e = std::io::Error::last_os_error();
            return Err(t!("cannot use the terminal: {e}", "impossible d'utiliser le terminal : {e}"));
        }
        ORIGINAL.store(mode, Ordering::SeqCst);
        watch_exit();
        // SAFETY: a mode of the console, with two flags removed.
        if unsafe { SetConsoleMode(h, mode & !(LINE_INPUT | ECHO_INPUT)) } == 0 {
            let e = std::io::Error::last_os_error();
            return Err(t!("cannot use the terminal: {e}", "impossible d'utiliser le terminal : {e}"));
        }
        RAW.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn cooked() {
        if RAW.swap(false, Ordering::SeqCst) {
            // SAFETY: the mode the console had.
            unsafe { SetConsoleMode(handle(STD_INPUT), ORIGINAL.load(Ordering::SeqCst)) };
        }
    }

    pub fn write_out(bytes: &[u8]) {
        let mut written = 0;
        // SAFETY: the pointer and the length are those of `bytes`.
        unsafe { WriteFile(handle(STD_OUTPUT), bytes.as_ptr().cast(), bytes.len() as u32, &mut written, std::ptr::null_mut()) };
    }

    /// The key of a key event: its virtual key code, or its character.
    fn key_of(e: &KeyEvent) -> Option<Key> {
        let named = match e.virtual_key {
            0x26 => "up",
            0x28 => "down",
            0x25 => "left",
            0x27 => "right",
            0x24 => "home",
            0x23 => "end",
            0x21 => "page_up",
            0x22 => "page_down",
            0x2d => "insert",
            0x2e => "delete",
            0x1b => "escape",
            0x70..=0x7b => ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"][usize::from(e.virtual_key - 0x70)],
            _ => {
                let c = char::from_u32(u32::from(e.char)).filter(|c| *c != '\0')?;
                return match super::decode(c.to_string().as_bytes()) {
                    Decoded::Key(k, _) => Some(k),
                    _ => None,
                };
            }
        };
        Some(Key::Named(named))
    }

    /// Windows gives keys, not bytes: each key is written as the bytes a Unix
    /// terminal would give, for the decoder.
    pub fn read_bytes(buf: &mut [u8], wait: Option<Duration>) -> Result<Option<usize>, String> {
        let h = handle(STD_INPUT);
        let deadline = wait.map(|d| Instant::now() + d);
        loop {
            let ms = match deadline {
                None => INFINITE,
                Some(d) => d.saturating_duration_since(Instant::now()).as_millis().min(u128::from(INFINITE - 1)) as u32,
            };
            // SAFETY: a handle of the console.
            match unsafe { WaitForSingleObject(h, ms) } {
                WAIT_OBJECT_0 => {}
                WAIT_TIMEOUT => return Ok(None),
                _ => {
                    let e = std::io::Error::last_os_error();
                    return Err(t!("cannot read the keyboard: {e}", "impossible de lire le clavier : {e}"));
                }
            }
            let mut record =
                InputRecord { kind: 0, event: KeyEvent { key_down: 0, repeat: 0, virtual_key: 0, scan_code: 0, char: 0, control: 0 } };
            let mut n = 0;
            // SAFETY: room for one record.
            if unsafe { ReadConsoleInputW(h, &mut record, 1, &mut n) } == 0 {
                let e = std::io::Error::last_os_error();
                return Err(t!("cannot read the keyboard: {e}", "impossible de lire le clavier : {e}"));
            }
            if n == 0 || record.kind != KEY_EVENT || record.event.key_down == 0 {
                continue;
            }
            let Some(key) = key_of(&record.event) else { continue };
            let bytes = encode(key);
            let len = bytes.len().min(buf.len());
            buf[..len].copy_from_slice(&bytes.as_bytes()[..len]);
            return Ok(Some(len));
        }
    }

    /// The bytes that a terminal writes for a key, which `decode` reads back.
    fn encode(key: Key) -> String {
        match key {
            Key::Char(c) => c.to_string(),
            Key::Named(name) => match name {
                "up" => "\x1b[A".into(),
                "down" => "\x1b[B".into(),
                "right" => "\x1b[C".into(),
                "left" => "\x1b[D".into(),
                "home" => "\x1b[H".into(),
                "end" => "\x1b[F".into(),
                "insert" => "\x1b[2~".into(),
                "delete" => "\x1b[3~".into(),
                "page_up" => "\x1b[5~".into(),
                "page_down" => "\x1b[6~".into(),
                "f1" => "\x1bOP".into(),
                "f2" => "\x1bOQ".into(),
                "f3" => "\x1bOR".into(),
                "f4" => "\x1bOS".into(),
                "f5" => "\x1b[15~".into(),
                "f6" => "\x1b[17~".into(),
                "f7" => "\x1b[18~".into(),
                "f8" => "\x1b[19~".into(),
                "f9" => "\x1b[20~".into(),
                "f10" => "\x1b[21~".into(),
                "f11" => "\x1b[23~".into(),
                "f12" => "\x1b[24~".into(),
                "enter" => "\r".into(),
                "tab" => "\t".into(),
                "backspace" => "\x7f".into(),
                // Escape then nothing: the decoder waits a little, then gives Escape.
                "escape" => "\x1b".into(),
                ctrl => match super::CTRL.iter().position(|c| *c == ctrl) {
                    Some(i) => ((i as u8 + 1) as char).to_string(),
                    None => String::new(),
                },
            },
        }
    }

    pub fn size() -> Option<(u16, u16)> {
        let mut info = ScreenBufferInfo { size: [0; 2], cursor: [0; 2], attributes: 0, window: [0; 4], max_size: [0; 2] };
        // SAFETY: `info` is a valid place for the information.
        if unsafe { GetConsoleScreenBufferInfo(handle(STD_OUTPUT), &mut info) } == 0 {
            return None;
        }
        let columns = info.window[2] - info.window[0] + 1;
        let rows = info.window[3] - info.window[1] + 1;
        (columns > 0 && rows > 0).then_some((columns as u16, rows as u16))
    }
}

#[cfg(not(any(
    windows,
    all(
        unix,
        any(
            all(
                any(target_os = "linux", target_os = "android"),
                not(any(
                    target_arch = "powerpc",
                    target_arch = "powerpc64",
                    target_arch = "mips",
                    target_arch = "mips64",
                    target_arch = "sparc64"
                ))
            ),
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "dragonfly"
        )
    )
)))]
mod sys {
    //! Elsewhere (the browser, other systems): no keys one by one, no size.
    use std::time::Duration;

    pub const SUPPORTED: bool = false;

    pub fn enable_codes() -> bool {
        !cfg!(target_os = "unknown")
    }
    pub fn watch_exit() {}
    pub fn raw() -> Result<(), String> {
        Ok(())
    }
    pub fn cooked() {}
    #[cfg_attr(target_os = "unknown", allow(dead_code))]
    pub fn write_out(_: &[u8]) {}
    pub fn read_bytes(_: &mut [u8], _: Option<Duration>) -> Result<Option<usize>, String> {
        Ok(Some(0))
    }
    pub fn size() -> Option<(u16, u16)> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(bytes: &[u8]) -> Decoded {
        decode(bytes)
    }

    #[test]
    fn keys_from_bytes() {
        let named = |n| Key::Named(n);
        for (bytes, k, len) in [
            (&b"a"[..], Key::Char('a'), 1),
            (b"Q", Key::Char('Q'), 1),
            (b" ", Key::Char(' '), 1),
            ("é".as_bytes(), Key::Char('é'), 2),
            ("日".as_bytes(), Key::Char('日'), 3),
            ("🎵x".as_bytes(), Key::Char('🎵'), 4),
            (b"\x1b[A", named("up"), 3),
            (b"\x1b[B", named("down"), 3),
            (b"\x1b[C", named("right"), 3),
            (b"\x1b[D", named("left"), 3),
            (b"\x1bOA", named("up"), 3),
            (b"\x1b[1;5D", named("left"), 6),
            (b"\x1b[H", named("home"), 3),
            (b"\x1b[4~", named("end"), 4),
            (b"\x1b[3~", named("delete"), 4),
            (b"\x1b[5~", named("page_up"), 4),
            (b"\x1b[6;2~", named("page_down"), 6),
            (b"\x1bOP", named("f1"), 3),
            (b"\x1b[24~", named("f12"), 5),
            (b"\x1b[Z", named("shift_tab"), 3),
            (b"\r", named("enter"), 1),
            (b"\n", named("enter"), 1),
            (b"\r\n", named("enter"), 2),
            (b"\t", named("tab"), 1),
            (b"\x7f", named("backspace"), 1),
            (b"\x08", named("backspace"), 1),
            (b"\x01", named("ctrl_a"), 1),
            (b"\x1a", named("ctrl_z"), 1),
            (b"\x1b\x1b", named("escape"), 1),
            (b"\x1bx", named("escape"), 1),
            (b"ab", Key::Char('a'), 1),
        ] {
            assert_eq!(key(bytes), Decoded::Key(k, len), "{bytes:?}");
        }
    }

    #[test]
    fn incomplete_and_unknown_bytes() {
        assert_eq!(key(b""), Decoded::Empty);
        assert_eq!(key(b"\x1b"), Decoded::Incomplete);
        assert_eq!(key(b"\x1b["), Decoded::Incomplete);
        assert_eq!(key(b"\x1b[1;5"), Decoded::Incomplete);
        assert_eq!(key(b"\x1bO"), Decoded::Incomplete);
        assert_eq!(key(&"é".as_bytes()[..1]), Decoded::Incomplete);
        assert_eq!(key(b"\xc3a"), Decoded::Skip(1));
        assert_eq!(key(b"\xff"), Decoded::Skip(1));
        assert_eq!(key(b"\x1b[99~"), Decoded::Skip(5));
        assert_eq!(key(b"\x1b[200~"), Decoded::Skip(6));
        assert_eq!(key(b"\x1bOx"), Decoded::Skip(3));
        assert_eq!(key(b"\0"), Decoded::Skip(1));
        // A sequence that never ends is dropped, not waited for forever.
        let long = [b"\x1b[".as_slice(), &[b'1'; 40]].concat();
        assert!(matches!(key(&long), Decoded::Skip(_)));
        // Escape alone, after the wait.
        assert_eq!(decode_alone(b"\x1b"), Decoded::Key(Key::Named("escape"), 1));
        assert_eq!(decode_alone(b"\x1b["), Decoded::Key(Key::Named("escape"), 1));
        assert_eq!(decode_alone(b"\xc3"), Decoded::Skip(1));
    }

    #[test]
    fn every_byte_sequence_gives_an_answer() {
        // No sequence makes the decoder stop or take more than it has.
        let mut seed = 7u64;
        for _ in 0..20_000 {
            let mut bytes = Vec::new();
            for _ in 0..(seed % 8) {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let pick = (seed >> 33) as u8;
                bytes.push(if pick.is_multiple_of(3) { [0x1b, b'[', b'O', b';', b'1', b'~'][usize::from(pick / 3 % 6)] } else { pick });
            }
            match decode(&bytes) {
                Decoded::Key(_, n) | Decoded::Skip(n) => assert!(n >= 1 && n <= bytes.len(), "{bytes:?}"),
                Decoded::Incomplete => assert!(!bytes.is_empty()),
                Decoded::Empty => assert!(bytes.is_empty()),
            }
        }
    }

    #[test]
    fn keys_as_values() {
        assert_eq!(Key::Char('a').value().repr(), "\"a\"");
        assert_eq!(Key::Named("up").value().repr(), ":up");
    }

    #[test]
    fn escape_codes() {
        assert_eq!(cursor_code(0, 0), "\x1b[1;1H");
        assert_eq!(cursor_code(4, 10), "\x1b[5;11H");
        assert_eq!(frame(&["ab".into(), "c".into()]), "\x1b[Hab\x1b[K\nc\x1b[K\x1b[J");
        assert_eq!(frame(&[]), "\x1b[H\x1b[J");
        assert_eq!(styled("hi", &[1, 31]), "\x1b[1;31mhi\x1b[0m");
        assert_eq!(styled("hi", &[]), "hi");
        // A styled text inside another one: the outside style comes back after it.
        let inner = styled("b", &[32]);
        assert_eq!(styled(&format!("a{inner}c"), &[1]), "\x1b[1ma\x1b[32mb\x1b[0m\x1b[1mc\x1b[0m");
    }
}
