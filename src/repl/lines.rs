//! Reading what is typed, line by line: in WebAssembly, no terminal gives its keys.

use std::io::BufRead;

use super::Typed;

pub struct Keyboard;

impl Keyboard {
    pub fn new(_color: bool) -> Result<Keyboard, String> {
        Ok(Keyboard)
    }

    pub fn complete(&mut self, _names: Vec<String>) {}

    pub fn read(&mut self, prompt: &str) -> Typed {
        crate::io::out(prompt);
        crate::io::show_held();
        let mut line = String::new();
        match std::io::stdin().lock().read_line(&mut line) {
            Ok(0) => Typed::End,
            Ok(_) => Typed::Line(line.trim_end_matches(['\n', '\r']).to_string()),
            Err(e) => Typed::Failed(e.to_string()),
        }
    }

    pub fn remember(&mut self, _code: &str) {}

    pub fn save(&mut self) {}
}
