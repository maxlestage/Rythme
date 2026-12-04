//! The real window, on the main thread of the program.
//!
//! The interpreter runs on a thread of its own (for its large stack), but
//! macOS only lets the first thread of a program open windows. So the
//! `rythme` program keeps its main thread for them ([`claim_main_thread`],
//! [`MainThread::serve`]): the interpreter sends it each frame to show, and
//! gets back what the keyboard and the mouse did. Only pixels and plain
//! data go between the two threads, never values of Rythme.
//!
//! Without the feature `window` (and in WebAssembly), the same functions
//! exist and opening a window says that this build has none.
//!
//! A program that embeds Rythme can show the frames on a screen of its own
//! (Rythme Mobile on Android): it claims the main thread with
//! [`claim_main_thread_for_screens`] and serves the windows with
//! [`MainThread::serve_with`], giving the [`Screen`] that shows each frame.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::OnceLock;

use super::raster::Canvas;

/// A key, as Rythme names it: a character (`"a"`, `"1"`) or a name (`left`, `space`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Named(&'static str),
}

/// What the keyboard and the mouse did since the last frame.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// False once the window was closed by its user.
    pub open: bool,
    /// The keys pressed since the last frame, once each.
    pub pressed: Vec<Key>,
    /// The same, repeated while a key is held (for typing).
    pub repeated: Vec<Key>,
    pub released: Vec<Key>,
    /// The keys held down now.
    pub down: Vec<Key>,
    /// The characters typed, as the keyboard layout gives them (`é`, `A`...).
    pub typed: String,
    /// Where the mouse is in the window, in pixels.
    pub mouse: Option<(f64, f64)>,
    pub mouse_down: bool,
}

enum Request {
    Open {
        title: String,
        width: usize,
        height: usize,
        reply: Sender<Result<(), String>>,
    },
    Frame {
        pixels: Vec<u32>,
        width: usize,
        height: usize,
        reply: Sender<Input>,
    },
    Close,
    /// The interpreter's thread is done.
    Done,
}

static HOST: OnceLock<Sender<Request>> = OnceLock::new();

/// Set when the program that embeds Rythme shows the frames itself.
static EMBEDDED: AtomicBool = AtomicBool::new(false);

/// A screen of a program that embeds Rythme: it shows each frame of `play`
/// and `app`, and gives back what the user did since the last one (with
/// `open: true` while the screen is there).
pub trait Screen {
    /// Shows a frame of `width` × `height` pixels, each `0x00RRGGBB`.
    fn frame(&mut self, pixels: &[u32], width: usize, height: usize) -> Input;
}

/// The main thread of the `rythme` program, kept to show windows.
pub struct MainThread {
    requests: Receiver<Request>,
}

/// Wakes the main thread when the interpreter's thread ends, even by a panic.
pub struct Finished(Sender<Request>);

impl Drop for Finished {
    fn drop(&mut self) {
        let _ = self.0.send(Request::Done);
    }
}

/// Makes the calling thread (the first one of the program) the one of the
/// windows. Called once, before the interpreter's thread starts.
pub fn claim_main_thread() -> MainThread {
    let (tx, rx) = channel();
    let _ = HOST.set(tx);
    MainThread { requests: rx }
}

/// Like [`claim_main_thread`], for a program that shows the frames on a
/// screen of its own with [`MainThread::serve_with`], even in a build
/// without the feature `window`.
pub fn claim_main_thread_for_screens() -> MainThread {
    EMBEDDED.store(true, Ordering::SeqCst);
    claim_main_thread()
}

impl MainThread {
    /// To keep in the interpreter's thread until it ends.
    pub fn finished(&self) -> Finished {
        Finished(HOST.get().expect("claimed").clone())
    }

    /// Shows the windows asked until the interpreter's thread is done, then
    /// gives its exit code.
    pub fn serve(self, child: std::thread::JoinHandle<i32>) -> i32 {
        self.serve_with(child, backend::Backend::open)
    }

    /// Like [`MainThread::serve`], with the screens made by `open` (given
    /// the title, the width and the height asked by `play` or `app`).
    pub fn serve_with<S: Screen>(
        self,
        child: std::thread::JoinHandle<i32>,
        mut open: impl FnMut(&str, usize, usize) -> Result<S, String>,
    ) -> i32 {
        let mut backend: Option<S> = None;
        for request in self.requests.iter() {
            match request {
                Request::Open { title, width, height, reply } => {
                    let r = if backend.is_some() {
                        Err(t!(
                            "a window is already open: show one window at a time",
                            "une fenêtre est déjà ouverte : montrez une fenêtre à la fois"
                        ))
                    } else {
                        open(&title, width, height).map(|b| backend = Some(b))
                    };
                    let _ = reply.send(r);
                }
                Request::Frame { pixels, width, height, reply } => {
                    let input = match &mut backend {
                        Some(b) => b.frame(&pixels, width, height),
                        None => Input::default(),
                    };
                    let _ = reply.send(input);
                }
                Request::Close => backend = None,
                Request::Done => break,
            }
        }
        child.join().unwrap_or(101)
    }
}

/// An open window, seen from the interpreter's thread. Closed when dropped.
pub struct Window {
    host: Sender<Request>,
}

impl Window {
    /// Opens a window of `width` × `height` pixels.
    pub fn open(title: &str, width: u32, height: u32) -> Result<Window, String> {
        if !backend::AVAILABLE && !EMBEDDED.load(Ordering::SeqCst) {
            return Err(t!(
                "this build of Rythme has no windows (it was built without the feature `window`, or runs in a browser): draw without a window with `render` and `save_png`, or give `events` to replay",
                "cette version de Rythme n'a pas de fenêtres (elle a été construite sans la fonctionnalité `window`, ou tourne dans un navigateur) : dessinez sans fenêtre avec `render` et `save_png`, ou donnez des `events` à rejouer"
            ));
        }
        let Some(host) = HOST.get() else {
            return Err(t!(
                "windows open only in the `rythme` program: run the file with `rythme file.ry`",
                "les fenêtres ne s'ouvrent que dans le programme `rythme` : lancez le fichier avec `rythme fichier.ry`"
            ));
        };
        let (reply, answer) = channel();
        let request = Request::Open { title: title.to_string(), width: width as usize, height: height as usize, reply };
        if host.send(request).is_err() {
            return Err(t!("the window could not be opened", "la fenêtre n'a pas pu être ouverte"));
        }
        match answer.recv() {
            Ok(Ok(())) => Ok(Window { host: host.clone() }),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(t!("the window could not be opened", "la fenêtre n'a pas pu être ouverte")),
        }
    }

    /// Shows a frame, and gives what the user did since the last one.
    pub fn frame(&mut self, canvas: &Canvas) -> Input {
        let (reply, answer) = channel();
        let request = Request::Frame { pixels: canvas.pixels.clone(), width: canvas.width as usize, height: canvas.height as usize, reply };
        if self.host.send(request).is_err() {
            return Input::default();
        }
        answer.recv().unwrap_or_default()
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        let _ = self.host.send(Request::Close);
    }
}

#[cfg(all(feature = "window", not(target_arch = "wasm32")))]
mod backend {
    use std::cell::RefCell;
    use std::rc::Rc;

    use minifb::{InputCallback, Key as K, KeyRepeat, MouseButton, MouseMode, WindowOptions};

    use super::{Input, Key};

    pub const AVAILABLE: bool = true;

    pub struct Backend {
        window: minifb::Window,
        typed: Rc<RefCell<String>>,
    }

    /// Receives the characters typed, as the keyboard layout makes them.
    struct Typed(Rc<RefCell<String>>);

    impl InputCallback for Typed {
        fn add_char(&mut self, c: u32) {
            if let Some(c) = char::from_u32(c).filter(|c| !c.is_control()) {
                self.0.borrow_mut().push(c);
            }
        }
    }

    impl Backend {
        pub fn open(title: &str, width: usize, height: usize) -> Result<Backend, String> {
            let mut window = minifb::Window::new(title, width, height, WindowOptions::default()).map_err(|e| {
                t!(
                    "the window could not be opened: {e} (is there a screen? on Linux, X11 or Wayland must be running)",
                    "la fenêtre n'a pas pu être ouverte : {e} (y a-t-il un écran ? sous Linux, X11 ou Wayland doit tourner)"
                )
            })?;
            let typed = Rc::new(RefCell::new(String::new()));
            window.set_input_callback(Box::new(Typed(typed.clone())));
            Ok(Backend { window, typed })
        }
    }

    impl super::Screen for Backend {
        fn frame(&mut self, pixels: &[u32], width: usize, height: usize) -> Input {
            let shown = self.window.update_with_buffer(pixels, width, height).is_ok();
            let keys = |ks: Vec<K>| ks.into_iter().filter_map(key).collect::<Vec<_>>();
            Input {
                open: shown && self.window.is_open(),
                pressed: keys(self.window.get_keys_pressed(KeyRepeat::No)),
                repeated: keys(self.window.get_keys_pressed(KeyRepeat::Yes)),
                released: keys(self.window.get_keys_released()),
                down: keys(self.window.get_keys()),
                typed: std::mem::take(&mut *self.typed.borrow_mut()),
                mouse: self.window.get_mouse_pos(MouseMode::Discard).map(|(x, y)| (x as f64, y as f64)),
                mouse_down: self.window.get_mouse_down(MouseButton::Left),
            }
        }
    }

    /// The name of a key in Rythme.
    fn key(k: K) -> Option<Key> {
        let letters = "abcdefghijklmnopqrstuvwxyz";
        let ch = |i: usize| Some(Key::Char(letters.as_bytes()[i] as char));
        let digit = |d: u8| Some(Key::Char((b'0' + d) as char));
        let named = |n| Some(Key::Named(n));
        match k {
            K::A => ch(0),
            K::B => ch(1),
            K::C => ch(2),
            K::D => ch(3),
            K::E => ch(4),
            K::F => ch(5),
            K::G => ch(6),
            K::H => ch(7),
            K::I => ch(8),
            K::J => ch(9),
            K::K => ch(10),
            K::L => ch(11),
            K::M => ch(12),
            K::N => ch(13),
            K::O => ch(14),
            K::P => ch(15),
            K::Q => ch(16),
            K::R => ch(17),
            K::S => ch(18),
            K::T => ch(19),
            K::U => ch(20),
            K::V => ch(21),
            K::W => ch(22),
            K::X => ch(23),
            K::Y => ch(24),
            K::Z => ch(25),
            K::Key0 | K::NumPad0 => digit(0),
            K::Key1 | K::NumPad1 => digit(1),
            K::Key2 | K::NumPad2 => digit(2),
            K::Key3 | K::NumPad3 => digit(3),
            K::Key4 | K::NumPad4 => digit(4),
            K::Key5 | K::NumPad5 => digit(5),
            K::Key6 | K::NumPad6 => digit(6),
            K::Key7 | K::NumPad7 => digit(7),
            K::Key8 | K::NumPad8 => digit(8),
            K::Key9 | K::NumPad9 => digit(9),
            K::Left => named("left"),
            K::Right => named("right"),
            K::Up => named("up"),
            K::Down => named("down"),
            K::Space => named("space"),
            K::Enter | K::NumPadEnter => named("enter"),
            K::Escape => named("escape"),
            K::Backspace => named("backspace"),
            K::Delete => named("delete"),
            K::Tab => named("tab"),
            K::Home => named("home"),
            K::End => named("end"),
            K::PageUp => named("page_up"),
            K::PageDown => named("page_down"),
            K::LeftShift | K::RightShift => named("shift"),
            K::LeftCtrl | K::RightCtrl => named("control"),
            K::LeftAlt | K::RightAlt => named("alt"),
            K::F1 => named("f1"),
            K::F2 => named("f2"),
            K::F3 => named("f3"),
            K::F4 => named("f4"),
            K::F5 => named("f5"),
            K::F6 => named("f6"),
            K::F7 => named("f7"),
            K::F8 => named("f8"),
            K::F9 => named("f9"),
            K::F10 => named("f10"),
            K::F11 => named("f11"),
            K::F12 => named("f12"),
            K::Comma => Some(Key::Char(',')),
            K::Period => Some(Key::Char('.')),
            K::Slash => Some(Key::Char('/')),
            K::Semicolon => Some(Key::Char(';')),
            K::Apostrophe => Some(Key::Char('\'')),
            K::Minus | K::NumPadMinus => Some(Key::Char('-')),
            K::Equal => Some(Key::Char('=')),
            K::NumPadPlus => Some(Key::Char('+')),
            K::NumPadAsterisk => Some(Key::Char('*')),
            K::NumPadSlash => Some(Key::Char('/')),
            _ => None,
        }
    }
}

#[cfg(not(all(feature = "window", not(target_arch = "wasm32"))))]
mod backend {
    use super::Input;

    pub const AVAILABLE: bool = false;

    pub struct Backend;

    impl Backend {
        pub fn open(_: &str, _: usize, _: usize) -> Result<Backend, String> {
            Err(String::new())
        }
    }

    impl super::Screen for Backend {
        fn frame(&mut self, _: &[u32], _: usize, _: usize) -> Input {
            Input::default()
        }
    }
}
