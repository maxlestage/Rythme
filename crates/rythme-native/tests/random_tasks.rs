//! The programs of the other random tests, whose lines `print(...)` ask tasks
//! for what they show; or, one time out of two, start them and never ask:
//! those that fail do it on their thread, where nothing may be left.

mod common;

use common::{deep, functions, lists, random_programs, records};

/// The same, whose functions print nothing: `print(a b)` is `inspect([a b])`.
/// (`None`: a call that this does not read.)
fn silent(made: &str) -> Option<String> {
    let mut out = String::new();
    for line in made.lines() {
        let mut rest = line;
        // (The lines of the program itself become tasks.)
        while let (false, Some(at)) = (line.starts_with("print("), rest.find("print(")) {
            let (before, after) = rest.split_at(at + 6);
            let (mut open, mut text) = (1, false);
            let end = after.find(|c| {
                text ^= c == '"';
                open += if text { 0 } else { (c == '(') as i32 - (c == ')') as i32 };
                open == 0
            });
            let (args, more) = after.split_at(end?);
            out += &format!("{}inspect([{args}]", &before[..at]);
            rest = more;
        }
        out += &format!("{rest}\n");
    }
    Some(out)
}

fn program(seed: u64) -> String {
    let made = match seed % 8 / 2 {
        0 => lists::program(seed),
        1 => records::program(seed),
        2 => functions::program(seed),
        _ => deep::program(seed),
    };
    // (What several tasks print would come in any order.)
    let silent = if seed % 2 == 0 { None } else { silent(&made) };
    let asked = silent.is_none();
    let made = silent.unwrap_or(made);
    let mut out = String::new();
    for (i, line) in made.lines().enumerate() {
        let Some(shown) = line.strip_prefix("print(").and_then(|l| l.strip_suffix(')')) else {
            out += &format!("{line}\n");
            continue;
        };
        out += &format!("async fn task{i}() = [{shown}]\n");
        out += &if asked { format!("print(await task{i}())\n") } else { format!("_ = task{i}()\n") };
    }
    if !asked {
        out += "sleep(0.2)\n";
    }
    out
}

#[test]
fn random_programs_with_tasks() {
    random_programs(400, program);
}
