//! A program that embeds Rythme shows the frames of `play` and `app` on a
//! screen of its own (Rythme Mobile does on Android): `claim_main_thread_for_screens`,
//! then `MainThread::serve_with`. In a file of its own: the main thread is
//! claimed once per program.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rythme::driver::Driver;
use rythme::interp::Mode;
use rythme::window::{Input, Screen};

/// A screen that keeps the frames it shows and clicks once in the middle.
struct Fake {
    frames: Arc<Mutex<Vec<(usize, usize, u32)>>>,
}

impl Screen for Fake {
    fn frame(&mut self, pixels: &[u32], width: usize, height: usize) -> Input {
        let mut frames = self.frames.lock().unwrap();
        frames.push((width, height, pixels[0]));
        let first = frames.len() == 1;
        Input { open: true, mouse: Some((10.0, 10.0)), mouse_down: first, ..Input::default() }
    }
}

#[test]
fn a_program_that_embeds_rythme_shows_the_frames_itself() {
    let main = rythme::window::claim_main_thread_for_screens();
    let finished = main.finished();
    let code = "
fn step(n event) = match event
  {click} -> :quit
  _ -> n + 1
end
fn draw(n) = [rect(0 0 40 30 :red)]
print(play({width: 40 height: 30 title: \"Screen\"} 0 step draw))
";
    let child = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || {
            let _finished = finished;
            rythme::io::capture();
            let mut d = Driver::new();
            d.color = false;
            let ok = d.load_source("screen.ry", code, None, Path::new(".")).map(|m| d.execute(&m, Mode::Run).is_ok());
            let out = rythme::io::take_captured();
            assert_eq!(ok, Some(true), "{out}");
            assert!(out.contains("Ok("), "{out}");
            0
        })
        .unwrap();
    let frames = Arc::new(Mutex::new(Vec::new()));
    let titles = Arc::new(Mutex::new(Vec::new()));
    let (shown, asked) = (frames.clone(), titles.clone());
    let code = main.serve_with(child, move |title, width, height| {
        asked.lock().unwrap().push((title.to_string(), width, height));
        Ok(Fake { frames: shown.clone() })
    });
    assert_eq!(code, 0);
    assert_eq!(*titles.lock().unwrap(), vec![("Screen".to_string(), 40, 30)]);
    let frames = frames.lock().unwrap();
    assert!(!frames.is_empty());
    assert_eq!((frames[0].0, frames[0].1), (40, 30));
    assert_eq!(frames[0].2 & 0xffffff, 0xe62937, "the first pixel is red: {:06x}", frames[0].2);
}
