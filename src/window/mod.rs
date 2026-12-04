//! Windows: 2D drawings and games (`play`), desktop applications (`app`),
//! and the same pictures drawn without a window (`render`, `save_png`).
//!
//! Everything is drawn by Rythme itself, pixel by pixel ([`raster`], with
//! the bitmap font of [`font`]); the widgets of applications are placed and
//! drawn by [`ui`]; [`png`] writes a frame as a PNG file. Only showing the
//! frame and reading the keyboard and the mouse need a real window
//! ([`host`], with the crate minifb, behind the feature `window`): without
//! it, and in tests, the same programs run on events given as data.
//!
//! The built-in functions that use them are in `builtins/window.rs`.

pub mod font;
pub mod host;
pub mod png;
pub mod raster;
pub mod ui;

pub use host::{claim_main_thread, claim_main_thread_for_screens, Input, Key, MainThread, Screen};

/// Can this build of Rythme open windows?
pub fn has_windows() -> bool {
    cfg!(all(feature = "window", not(target_arch = "wasm32")))
}
