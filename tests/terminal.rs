//! The terminal: colors, the cursor, frames and keys. Outside a terminal
//! (the tests run the program with its output in a pipe), nothing but text is
//! written and the keys give `Err`; on Linux, a pseudo-terminal plays the
//! keyboard and checks the raw mode, the keys read and what Ctrl-C leaves.

mod common;

use common::{fails, ok, rythme};
use std::process::Command;

#[test]
fn outside_a_terminal_only_text_is_written() {
    let code = "clear_screen()\nmove_cursor(3 4)\nhide_cursor()\nprint(style(\"hi\" [:bold :red]) style(\"x\" :on_blue))\nshow_cursor()\ndraw_screen([\"a\" 1 [2]])\ndraw_screen([])\nprint(\"end\")";
    let r = rythme(&["-e", code]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "hi x\na\n1\n[2]\nend\n");
    assert!(!r.stdout.contains('\x1b'));
}

#[test]
fn keys_and_size_need_a_terminal() {
    ok(
        "print(is_err(read_key()) is_err(read_key_timeout(10)) is_err(terminal_size()))\nprint(match read_key()\n  Err(e) -> contains(e \"terminal\")\n  Ok(_) -> false\nend)",
        "true true true\ntrue",
    );
    let r = rythme(&["-e", "print(terminal_size())"]);
    assert!(r.stdout.contains("is not a terminal"), "{}", r.stdout);
}

#[test]
fn colors_can_be_forced_or_turned_off() {
    let run = |vars: &[(&str, &str)]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_rythme"));
        c.args(["-e", "print(style(\"hi\" [:bold :red]) style(\"x\" []) style(\"in {style(\"b\" :green)} out\" :underline))"]);
        c.env_remove("NO_COLOR").env_remove("CLICOLOR_FORCE");
        for (k, v) in vars {
            c.env(k, v);
        }
        String::from_utf8(c.output().unwrap().stdout).unwrap()
    };
    assert_eq!(run(&[]), "hi x in b out\n");
    assert_eq!(run(&[("CLICOLOR_FORCE", "1")]), "\x1b[1;31mhi\x1b[0m x \x1b[4min \x1b[32mb\x1b[0m\x1b[4m out\x1b[0m\n");
    assert_eq!(run(&[("CLICOLOR_FORCE", "0")]), "hi x in b out\n");
    assert_eq!(run(&[("CLICOLOR_FORCE", "1"), ("NO_COLOR", "1")]), "hi x in b out\n");
}

#[test]
fn wrong_arguments() {
    let r = fails("style(\"x\" :purple)", "E023");
    assert!(r.stderr.contains("unknown style `:purple`: the styles are :bold"), "{}", r.stderr);
    let r = fails("style(\"x\" \"red\")", "E005");
    assert!(r.stderr.contains("`style` needs a style like :red"), "{}", r.stderr);
    fails("style(5 :red)", "E005");
    fails("style(\"x\" [:red 1])", "E005");
    fails("move_cursor(-1 0)", "E023");
    fails("move_cursor(0 \"a\")", "E005");
    fails("read_key_timeout(-5)", "E023");
    fails("read_key_timeout(\"a\")", "E005");
    fails("draw_screen(\"text\")", "E005");
}

#[test]
fn your_own_functions_keep_their_names() {
    let r = rythme(&["-e", "fn draw_screen(x) = x * 2\nfn style(a b) = a + b\nprint(draw_screen(21) style(1 2))"]);
    assert_eq!(r.stdout, "42 3\n", "{}", r.stderr);
    let r = rythme(&["-e", "fn read_key() = \"k\"\nprint(read_key())"]);
    assert_eq!(r.stdout, "k\n", "{}", r.stderr);
}

#[test]
fn the_playground_and_tools_cannot_read_keys() {
    let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(["-e", "print(read_key())"])
        .env("RYTHME_SANDBOX", "1")
        .env("RYTHME_LANG", "en")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains("not available in the sandbox"));
}

#[test]
fn the_help_topic() {
    let r = rythme(&["help", "terminal"]);
    assert!(r.stdout.starts_with("THE TERMINAL"), "{}", r.stdout);
    for name in ["read_key_timeout", "draw_screen", "style", "terminal_size", "clear_screen"] {
        assert!(r.stdout.contains(name), "{name}");
    }
    let r = rythme(&["--lang", "fr", "help", "clavier"]);
    assert!(r.stdout.starts_with("LE TERMINAL"), "{}", r.stdout);
}

/// A real terminal: a pseudo-terminal whose other side the test writes to.
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
mod pty {
    use std::fs::File;
    use std::io::{Read, Write};
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::raw::{c_char, c_int, c_ulong};
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    #[repr(C)]
    struct Termios {
        iflag: u32,
        oflag: u32,
        cflag: u32,
        lflag: u32,
        rest: [u64; 12],
    }

    extern "C" {
        fn posix_openpt(flags: c_int) -> c_int;
        fn grantpt(fd: c_int) -> c_int;
        fn unlockpt(fd: c_int) -> c_int;
        fn ptsname_r(fd: c_int, buf: *mut c_char, len: usize) -> c_int;
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn setsid() -> c_int;
        fn tcgetattr(fd: c_int, t: *mut Termios) -> c_int;
    }

    const ICANON: u32 = 0o2;
    const ECHO: u32 = 0o10;

    struct Pty {
        master: File,
        output: Arc<Mutex<Vec<u8>>>,
        child: std::process::Child,
        slave: File,
    }

    impl Pty {
        fn start(code: &str) -> Pty {
            // SAFETY: plain calls of the C library on the descriptor it gives.
            let (master, slave) = unsafe {
                let fd = posix_openpt(0o2 | 0o400); // O_RDWR | O_NOCTTY
                assert!(fd >= 0);
                assert_eq!(grantpt(fd), 0);
                assert_eq!(unlockpt(fd), 0);
                let mut name = [0 as c_char; 128];
                assert_eq!(ptsname_r(fd, name.as_mut_ptr(), name.len()), 0);
                let path = std::ffi::CStr::from_ptr(name.as_ptr()).to_str().unwrap().to_string();
                // 24 rows, 80 columns (TIOCSWINSZ).
                let size: [u16; 4] = [24, 80, 0, 0];
                ioctl(fd, 0x5414, size.as_ptr());
                (File::from_raw_fd(fd), std::fs::OpenOptions::new().read(true).write(true).open(path).unwrap())
            };
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_rythme"));
            cmd.args(["-e", code])
                .env("RYTHME_LANG", "en")
                .env("NO_COLOR", "1")
                .env_remove("CLICOLOR_FORCE")
                .stdin(Stdio::from(slave.try_clone().unwrap()))
                .stdout(Stdio::from(slave.try_clone().unwrap()))
                .stderr(Stdio::from(slave.try_clone().unwrap()));
            // SAFETY: only async-signal-safe calls between fork and exec.
            unsafe {
                cmd.pre_exec(|| {
                    // A session of its own, whose terminal is the pseudo-terminal: Ctrl-C reaches it.
                    setsid();
                    ioctl(0, 0x540E, 0); // TIOCSCTTY
                    Ok(())
                });
            }
            let child = cmd.spawn().unwrap();
            let output = Arc::new(Mutex::new(Vec::new()));
            let mut reader = master.try_clone().unwrap();
            let out = output.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                while let Ok(n) = reader.read(&mut buf) {
                    if n == 0 {
                        break;
                    }
                    out.lock().unwrap().extend_from_slice(&buf[..n]);
                }
            });
            Pty { master, output, child, slave }
        }

        fn text(&self) -> String {
            String::from_utf8_lossy(&self.output.lock().unwrap()).into_owned()
        }

        /// Waits until the program has written `what`.
        fn wait_for(&self, what: &str) {
            let end = Instant::now() + Duration::from_secs(20);
            while !self.text().contains(what) {
                assert!(Instant::now() < end, "never written: {what:?}\nwritten: {:?}", self.text());
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        fn send(&mut self, bytes: &[u8]) {
            self.master.write_all(bytes).unwrap();
        }

        fn raw(&self) -> bool {
            let mut t = Termios { iflag: 0, oflag: 0, cflag: 0, lflag: 0, rest: [0; 12] };
            // SAFETY: `t` is larger than the `termios` of Linux.
            assert_eq!(unsafe { tcgetattr(self.slave.as_raw_fd(), &mut t) }, 0);
            t.lflag & (ICANON | ECHO) == 0
        }

        fn wait(&mut self) -> std::process::ExitStatus {
            let end = Instant::now() + Duration::from_secs(20);
            loop {
                if let Some(status) = self.child.try_wait().unwrap() {
                    return status;
                }
                assert!(Instant::now() < end, "the program did not stop: {:?}", self.text());
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }

    impl Drop for Pty {
        fn drop(&mut self) {
            let _ = self.child.kill();
        }
    }

    #[test]
    fn keys_one_at_a_time_in_a_terminal() {
        let code = r#"print(terminal_size())
hide_cursor()
print("ready")
fn show(n) = if n == 0 then () else show_one(n)
fn show_one(n)
  print(inspect(read_key()))
  show(n - 1)
end
show(6)
print(read_key_timeout(50))
print("then")
print(read_key_timeout(5000))
name = input("name? ")
print("hello {name}")
draw_screen(["frame" "two"])
print()
print(read_key())"#;
        let mut t = Pty::start(code);
        t.wait_for("ready\r\n");
        // Several keys at once, an arrow, an accent, Escape alone, Ctrl-A, Enter.
        t.send("aé\x1b[A".as_bytes());
        t.wait_for(":up");
        assert!(t.raw(), "no echo and no line while reading keys");
        t.send(b"\x1b");
        t.wait_for(":escape");
        t.send(b"\x01\r");
        t.wait_for(":enter");
        t.wait_for("Ok(None)");
        t.wait_for("then");
        t.send(b"\x1b[24~");
        t.wait_for("Ok(Some(:f12))");
        // `input` gives the terminal back: the name typed is shown, then read.
        t.wait_for("name? ");
        assert!(!t.raw());
        t.send(b"Ada\n");
        t.wait_for("hello Ada");
        t.wait_for("\x1b[Hframe\x1b[K\r\ntwo\x1b[K\x1b[J");
        // Ctrl-C while waiting for a key: the program stops, the terminal is
        // as it was and the cursor shown.
        let mut tries = 0;
        while !t.raw() {
            tries += 1;
            assert!(tries < 2000, "read_key never put the terminal in raw mode");
            std::thread::sleep(Duration::from_millis(10));
        }
        t.send(b"\x03");
        let status = t.wait();
        assert_eq!(status.signal(), Some(2), "{status:?}");
        assert!(!t.raw(), "the terminal is back to normal after Ctrl-C");
        t.wait_for("\x1b[?25h");
        let text = t.text();
        assert!(text.starts_with("Ok({columns: 80, rows: 24})\r\n\x1b[?25lready\r\n"), "{text:?}");
        assert!(
            text.contains("Ok(\"a\")\r\nOk(\"é\")\r\nOk(:up)\r\nOk(:escape)\r\nOk(:ctrl_a)\r\nOk(:enter)\r\nOk(None)\r\nthen\r\n"),
            "{text:?}"
        );
        assert!(text.ends_with("\x1b[?25h"), "the cursor is shown again: {text:?}");
        assert!(!text.contains("aé"), "the keys are not echoed: {text:?}");
    }

    #[test]
    fn the_end_of_the_program_gives_the_terminal_back() {
        let mut t = Pty::start("hide_cursor()\nprint(read_key())\nprint(1 / 0)");
        t.wait_for("\x1b[?25l");
        let mut tries = 0;
        while !t.raw() {
            tries += 1;
            assert!(tries < 2000);
            std::thread::sleep(Duration::from_millis(10));
        }
        t.send(b"x");
        let status = t.wait();
        assert_eq!(status.code(), Some(1));
        assert!(!t.raw());
        t.wait_for("\x1b[?25h");
        let text = t.text();
        assert!(text.contains("Ok(\"x\")") && text.contains("division by zero") && text.ends_with("\x1b[?25h"), "{text:?}");
    }
}
