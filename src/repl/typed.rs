//! Reading what is typed, with colors, completion and the lines typed before.

use std::borrow::Cow;
use std::path::PathBuf;

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{Context, Editor, Helper};

use super::Typed;
use crate::lexer::{KEYWORDS, LOOP_WORDS};

pub struct Keyboard {
    editor: Editor<RyHelper, DefaultHistory>,
    history: Option<PathBuf>,
}

impl Keyboard {
    pub fn new(color: bool) -> Result<Keyboard, String> {
        let mut editor: Editor<RyHelper, DefaultHistory> = Editor::new().map_err(|e| e.to_string())?;
        editor.set_helper(Some(RyHelper { names: Vec::new(), color }));
        let history = history_path();
        if let Some(h) = &history {
            let _ = editor.load_history(h);
        }
        Ok(Keyboard { editor, history })
    }

    /// The names that the Tab key completes.
    pub fn complete(&mut self, names: Vec<String>) {
        if let Some(h) = self.editor.helper_mut() {
            h.names = names;
        }
    }

    pub fn read(&mut self, prompt: &str) -> Typed {
        match self.editor.readline(prompt) {
            Ok(line) => Typed::Line(line),
            Err(ReadlineError::Interrupted) => Typed::Stop,
            Err(ReadlineError::Eof) => Typed::End,
            Err(e) => Typed::Failed(e.to_string()),
        }
    }

    /// `code` comes back with the up arrow.
    pub fn remember(&mut self, code: &str) {
        let _ = self.editor.add_history_entry(code);
    }

    pub fn save(&mut self) {
        if let Some(h) = &self.history {
            let _ = self.editor.save_history(h);
        }
    }
}

struct RyHelper {
    names: Vec<String>,
    color: bool,
}

impl Completer for RyHelper {
    type Candidate = Pair;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> rustyline::Result<(usize, Vec<Pair>)> {
        let start = line[..pos]
            .char_indices()
            .rev()
            .find(|(_, c)| !(c.is_alphanumeric() || *c == '_' || *c == ':'))
            .map(|(i, c)| i + c.len_utf8())
            .unwrap_or(0);
        let word = &line[start..pos];
        if word.is_empty() {
            return Ok((pos, Vec::new()));
        }
        let mut found: Vec<Pair> =
            self.names.iter().filter(|n| n.starts_with(word)).map(|n| Pair { display: n.clone(), replacement: n.clone() }).collect();
        found.sort_by(|a, b| a.display.cmp(&b.display));
        found.dedup_by(|a, b| a.display == b.display);
        Ok((start, found))
    }
}

impl Hinter for RyHelper {
    type Hint = String;
}

impl Highlighter for RyHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        if self.color {
            Cow::Owned(colorize(line))
        } else {
            Cow::Borrowed(line)
        }
    }

    fn highlight_char(&self, _line: &str, _pos: usize, _kind: CmdKind) -> bool {
        self.color
    }
}

/// Colors for the code typed in the REPL: keywords, texts, numbers, constructors, comments.
fn colorize(line: &str) -> String {
    const RESET: &str = "\x1b[0m";
    let chars: Vec<(usize, char)> = line.char_indices().collect();
    let at = |i: usize| chars.get(i).map(|(b, _)| *b).unwrap_or(line.len());
    let mut out = String::with_capacity(line.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        let (start, c) = chars[i];
        let mut j = i + 1;
        let color = if c == '#' {
            j = chars.len();
            "\x1b[90m"
        } else if c == '"' {
            while j < chars.len() {
                match chars[j].1 {
                    '\\' => j += 2,
                    '"' => {
                        j += 1;
                        break;
                    }
                    _ => j += 1,
                }
            }
            j = j.min(chars.len());
            "\x1b[32m"
        } else if c.is_ascii_digit() {
            while j < chars.len()
                && (chars[j].1.is_ascii_alphanumeric()
                    || chars[j].1 == '_'
                    || (chars[j].1 == '.' && chars.get(j + 1).is_some_and(|n| n.1.is_ascii_digit())))
            {
                j += 1;
            }
            "\x1b[33m"
        } else if c.is_alphabetic() || c == '_' {
            while j < chars.len() && (chars[j].1.is_alphanumeric() || chars[j].1 == '_') {
                j += 1;
            }
            let word = &line[start..at(j)];
            if KEYWORDS.contains(&word) || LOOP_WORDS.contains(&word) {
                "\x1b[35m"
            } else if c.is_uppercase() {
                "\x1b[36m"
            } else {
                ""
            }
        } else {
            ""
        };
        let text = &line[start..at(j)];
        if color.is_empty() {
            out.push_str(text);
        } else {
            out.push_str(color);
            out.push_str(text);
            out.push_str(RESET);
        }
        i = j;
    }
    out
}

impl Validator for RyHelper {}

impl Helper for RyHelper {}

fn history_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".rythme_history"))
}

#[cfg(test)]
mod tests {
    use super::colorize;

    fn strip(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c in chars.by_ref() {
                    if c == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn colorize_keeps_the_text_unchanged() {
        for line in [
            "",
            "fn f(x) = x * 2",
            "print(\"été {x}\") # comment",
            "\"unclosed",
            "\"ends with \\",
            "1.5e3 + 0xff",
            "Some(élément)",
            "日本 = 1",
        ] {
            assert_eq!(strip(&colorize(line)), line);
        }
        assert!(colorize("fn").contains("\x1b[35m"));
    }
}
