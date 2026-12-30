//! The interactive mode: type code, see the result immediately.

#[cfg(target_arch = "wasm32")]
#[path = "repl/lines.rs"]
mod keyboard;
#[cfg(not(target_arch = "wasm32"))]
#[path = "repl/typed.rs"]
mod keyboard;

use keyboard::Keyboard;

use crate::builtins::BUILTINS;
use crate::driver::Driver;
use crate::interp::Mode;
use crate::lexer::{KEYWORDS, LOOP_WORDS, PROMISE_WORDS};
use crate::symbol::Sym;
use crate::value::Value;
use crate::{help, lang, lexer, parser, source, suggest};

const COMMANDS: &[&str] = &[":help", ":quit", ":doc", ":load", ":reset", ":lang", ":learn", ":explain", ":names", ":steps"];

fn names(driver: &Driver) -> Vec<String> {
    let mut out: Vec<String> = driver.interp.globals.keys().filter(|s| !s.is_stored()).map(|s| s.name().to_string()).collect();
    out.extend(KEYWORDS.iter().chain(LOOP_WORDS).chain(PROMISE_WORDS).map(|k| k.to_string()));
    out.extend(COMMANDS.iter().map(|c| c.to_string()));
    out
}

/// Is this input unfinished (an open bracket, a block without `end`...)?
pub(crate) fn incomplete(code: &str) -> bool {
    let file = source::add("<repl>", code);
    match lexer::lex(code, file) {
        Err(d) => d.incomplete,
        Ok(lexed) => match parser::parse_with_layout(lexed) {
            Err(d) => d.incomplete,
            // `if ... else` on several lines: its `end`, or a blank line.
            Ok((_, layout)) => layout.open_if.is_some_and(|at| code.get(at as usize..) == Some("\n")),
        },
    }
}

fn new_driver() -> Driver {
    let mut d = Driver::new();
    d.repl = true;
    d
}

/// What was typed.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
enum Typed {
    Line(String),
    /// Ctrl-C.
    Stop,
    /// The end of the input (Ctrl-D).
    End,
    Failed(String),
}

enum Next {
    Continue,
    Quit,
}

pub fn run() -> i32 {
    let mut driver = new_driver();
    crate::io::out_line(&format!(
        "Rythme {} — {}",
        crate::VERSION,
        t!(":help for help, :quit to leave", ":help pour l'aide, :quit pour quitter")
    ));
    let mut keyboard = match Keyboard::new(driver.color) {
        Ok(k) => k,
        Err(e) => {
            crate::io::err_line(&e);
            return 1;
        }
    };
    let mut buffer = String::new();
    // The last code run, so that a pasted `|> step` line can continue it.
    let mut last_input: Option<String> = None;
    loop {
        keyboard.complete(names(&driver));
        let prompt = if buffer.is_empty() { "ry> " } else { "..> " };
        match keyboard.read(prompt) {
            Typed::Line(line) => {
                if buffer.is_empty() {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if trimmed.starts_with(':') {
                        keyboard.remember(trimmed);
                        match command(&mut driver, trimmed) {
                            Next::Quit => break,
                            Next::Continue => continue,
                        }
                    }
                    match trimmed {
                        "exit" | "quit" | "quitter" => break,
                        "help" | "aide" => {
                            crate::io::out_line(&help::topic("repl").unwrap_or_default());
                            continue;
                        }
                        _ => {}
                    }
                    if let Some(answer) = command_line(&driver, trimmed) {
                        keyboard.remember(trimmed);
                        crate::io::out_line(&answer);
                        continue;
                    }
                    // A line starting with `|>` or `.name` continues the previous code
                    // (a multi-line pipeline pasted line by line).
                    let continues =
                        trimmed.starts_with("|>") || (trimmed.starts_with('.') && trimmed[1..].starts_with(char::is_alphabetic));
                    if let (true, Some(prev)) = (continues, &last_input) {
                        buffer.push_str(prev);
                    }
                }
                buffer.push_str(&line);
                buffer.push('\n');
                // Wait for the end of an unfinished block; blank lines are kept,
                // and two blank lines in a row run the code anyway.
                if incomplete(&buffer) && !buffer.ends_with("\n\n\n") {
                    continue;
                }
                keyboard.remember(buffer.trim_end());
                eval(&mut driver, &buffer);
                last_input = Some(std::mem::take(&mut buffer));
            }
            Typed::Stop => {
                if buffer.is_empty() {
                    crate::io::out_line(&t!("(type :quit to leave)", "(tapez :quit pour quitter)"));
                } else {
                    buffer.clear();
                    crate::io::out_line(&t!("(cancelled)", "(annulé)"));
                }
            }
            Typed::End => {
                // Unfinished code at the end of the input: show what is missing.
                if !buffer.trim().is_empty() {
                    eval(&mut driver, &buffer);
                }
                break;
            }
            Typed::Failed(e) => {
                crate::io::err_line(&t!("cannot read what is typed: {e}", "impossible de lire ce qui est tapé : {e}"));
                break;
            }
        }
    }
    keyboard.save();
    0
}

/// `rythme hello.ry` typed here instead of in the terminal: what to type.
fn command_line(driver: &Driver, line: &str) -> Option<String> {
    let rest = line.strip_prefix("rythme")?;
    let mut words = rest.split_whitespace();
    let word = words.next();
    // `rythme = 3` is code, and so is every use of a name `rythme`.
    let typed = !rest.starts_with(|c: char| !c.is_whitespace())
        && word.is_none_or(|w| w.starts_with(|c: char| c.is_alphanumeric() || "-_./~".contains(c)));
    if !typed || driver.interp.globals.contains_key(&Sym::new("rythme")) {
        return None;
    }
    let next = words.next();
    let is_file = |f: &str| f.ends_with(".ry") || std::path::Path::new(&format!("{f}.ry")).is_file();
    let here = match (word, next) {
        (Some("run" | "lancer"), Some(f)) if is_file(f) => format!(":load {f}"),
        (Some("help" | "aide"), Some(name)) => format!(":doc {name}"),
        (Some("explain" | "expliquer"), Some(code)) => format!(":explain {code}"),
        (Some("help" | "aide"), None) => ":help".to_string(),
        (Some("learn" | "apprendre"), _) => ":learn".to_string(),
        (Some(w), _) if crate::cli::is_command(w) => {
            return Some(t!(
                "you are already in Rythme: type :quit to go back to the terminal, then `{line}`",
                "vous êtes déjà dans Rythme : tapez :quit pour revenir au terminal, puis `{line}`"
            ))
        }
        (Some(f), _) if is_file(f) => format!(":load {f}"),
        _ => {
            return Some(t!(
                "you are already in Rythme: type some code, or :quit to go back to the terminal",
                "vous êtes déjà dans Rythme : tapez du code, ou :quit pour revenir au terminal"
            ))
        }
    };
    Some(t!(
        "you are already in Rythme: type {here}, or :quit to go back to the terminal",
        "vous êtes déjà dans Rythme : tapez {here}, ou :quit pour revenir au terminal"
    ))
}

fn eval(driver: &mut Driver, code: &str) {
    let cwd = std::env::current_dir().unwrap_or_default();
    driver.hold_warnings = true;
    let result = driver.load_source("<repl>", code, None, &cwd).map(|m| driver.execute(&m, Mode::Repl));
    driver.hold_warnings = false;
    crate::io::show_held();
    if let Some(Ok(Some(v))) = result {
        if !matches!(v, Value::Unit) {
            if driver.color {
                crate::io::out_line(&format!("\x1b[36m{}\x1b[0m", v.repr()));
            } else {
                crate::io::out_line(&v.repr());
            }
        }
    }
}

fn command(driver: &mut Driver, input: &str) -> Next {
    let mut parts = input.splitn(2, char::is_whitespace);
    let cmd = parts.next().unwrap_or("");
    let arg = parts.next().unwrap_or("").trim();
    match cmd {
        ":quit" | ":q" | ":exit" | ":quitter" => return Next::Quit,
        ":help" | ":h" | ":?" | ":aide" => crate::io::out_line(&help::topic("repl").unwrap_or_default()),
        ":doc" => {
            if arg.is_empty() {
                crate::io::out_line(&t!("usage: :doc NAME (a function, a topic...)", "utilisation : :doc NOM (une fonction, un sujet...)"));
            } else if let Some(v) = driver.interp.globals.get(&Sym::new(arg)).cloned() {
                crate::io::out_line(help::help_for_value(&driver.interp, Some(&v)).trim_end());
            } else {
                crate::io::out_line(help::topic(arg).unwrap_or_else(|| help::unknown_topic(arg)).trim_end());
            }
        }
        ":load" | ":charger" => {
            if arg.is_empty() {
                crate::io::out_line(&t!("usage: :load file.ry", "utilisation : :load fichier.ry"));
            } else {
                let mut path = std::path::PathBuf::from(arg);
                // Like `rythme file`: `.ry` is added only if needed.
                if path.extension().is_none() && !path.is_file() {
                    path.set_extension("ry");
                }
                if let Some(m) = driver.reload_file(&path) {
                    if driver.execute(&m, Mode::Run).is_ok() {
                        crate::io::out_line(&t!("{} loaded", "{} chargé", path.display()));
                    }
                }
            }
        }
        ":reset" => {
            *driver = new_driver();
            crate::io::out_line(&t!("Everything was forgotten.", "Tout a été oublié."));
        }
        ":lang" | ":langue" => match lang::parse(arg) {
            Some(l) => {
                lang::set(l);
                crate::io::out_line(&t!("Messages are now in English.", "Les messages sont maintenant en français."));
            }
            None => {
                let codes = lang::codes();
                crate::io::out_line(&t!("usage: :lang fr  (or another of {codes})", "utilisation : :lang fr  (ou une autre de {codes})"))
            }
        },
        ":learn" | ":apprendre" => crate::learn::learn(arg.parse().unwrap_or(1)),
        ":explain" | ":expliquer" => match arg.split_whitespace().next() {
            None => crate::io::out_line(&t!(
                "usage: :explain CODE, like :explain E003   (codes: {})",
                "utilisation : :expliquer CODE, comme :expliquer E003   (codes : {})",
                help::CODES.join(" ")
            )),
            Some(code) => match help::explain(code) {
                Some(text) => crate::io::out_line(&text),
                None => crate::io::out_line(&t!(
                    "unknown code `{code}`. Known codes: {}",
                    "code inconnu `{code}`. Codes connus : {}",
                    help::CODES.join(" ")
                )),
            },
        },
        ":steps" | ":etapes" | ":étapes" => {
            if arg.is_empty() {
                crate::io::out_line(&t!(
                    "usage: :steps EXPRESSION, like :steps fib(4)",
                    "utilisation : :etapes EXPRESSION, comme :etapes fib(4)"
                ));
            } else {
                let cwd = std::env::current_dir().unwrap_or_default();
                if let Some(m) = driver.load_source("<repl>", arg, None, &cwd) {
                    let _ = crate::steps::run_module(driver, &m, crate::steps::Options::default(), None);
                }
            }
        }
        ":names" | ":noms" => {
            let builtin: std::collections::HashSet<&str> = BUILTINS.iter().map(|b| b.name).collect();
            let mut own: Vec<String> = driver
                .interp
                .globals
                .keys()
                .filter(|s| !s.is_stored())
                .map(|s| s.name().to_string())
                .filter(|n| !builtin.contains(n.as_str()) && !matches!(n.as_str(), "pi" | "Some" | "None" | "Ok" | "Err"))
                .collect();
            own.sort();
            if own.is_empty() {
                crate::io::out_line(&t!("Nothing defined yet.", "Rien n'est encore défini."));
            } else {
                crate::io::out_line(&own.join("  "));
            }
        }
        other => {
            let mut msg = t!("unknown command `{other}`", "commande inconnue `{other}`");
            if let Some(best) = suggest::closest(other, COMMANDS.iter().copied()) {
                msg.push_str(&t!(" — did you mean `{best}`?", " — vouliez-vous dire `{best}` ?"));
            }
            crate::io::out_line(&format!("{msg}  ({})", t!(":help lists the commands", ":help liste les commandes")));
        }
    }
    Next::Continue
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
