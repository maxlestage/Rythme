//! docs/language/SPECIFICATION.md: each rule has a program, and says what it must do. They are run
//! here with the virtual machine; the same programs, kept in `tests/spec/`, are run by the native
//! code, by WASI and by the module of the browser, which are compared with the virtual machine.
//!
//! After a change of the document: `RYTHME_SPEC_WRITE=1 cargo test --test spec` writes `tests/spec/`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

struct Program {
    /// `4.10-2`: the second program of the rule 4.10.
    name: String,
    code: String,
    output: String,
    /// `E005 2:7`, or nothing when the program ends well.
    error: String,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn programs() -> Vec<Program> {
    let text = std::fs::read_to_string(root().join("docs/language/SPECIFICATION.md")).unwrap().replace("\r\n", "\n");
    let mut out: Vec<Program> = Vec::new();
    let mut rules: Vec<(String, usize)> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some(title) = line.strip_prefix("### ") {
            let rule = title.split(' ').next().unwrap().to_string();
            assert!(rules.iter().all(|(r, _)| *r != rule), "two rules have the number {rule}");
            rules.push((rule, 0));
        } else if let Some(kind) = line.strip_prefix("```") {
            let block: String = lines.by_ref().take_while(|l| *l != "```").map(|l| format!("{l}\n")).collect();
            let (rule, count) = rules.last_mut().expect("a program outside of the rules");
            match kind {
                "rythme" => {
                    *count += 1;
                    out.push(Program { name: format!("{rule}-{count}"), code: block, output: String::new(), error: String::new() });
                }
                "text" => out.last_mut().unwrap().output = block,
                "erreur" => out.last_mut().unwrap().error = block.trim().to_string(),
                _ => panic!("{rule}: a block `{kind}`"),
            }
        }
    }
    for (rule, count) in &rules {
        assert!(*count > 0 || rule.starts_with("1."), "the rule {rule} has no program");
    }
    for p in &out {
        assert!(!p.output.is_empty() || !p.error.is_empty(), "{}: what must it do?", p.name);
    }
    out
}

/// `error[E005]: ...`, then `--> file.ry:2:7`: `E005 2:7`.
fn error_of(messages: &str) -> String {
    let mut lines = messages.lines().skip_while(|l| !l.starts_with("error["));
    let code = lines.next().and_then(|l| l.get(6..10)).unwrap_or_default();
    let place = lines.next().and_then(|l| l.split_once(".ry:")).map_or("", |(_, at)| at);
    format!("{code} {place}").trim().to_string()
}

#[test]
fn each_rule_is_followed() {
    let dir = std::env::temp_dir().join(format!("rythme-spec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut bad = Vec::new();
    for lang in ["en", "fr"] {
        for p in programs() {
            let file = dir.join(format!("{}.ry", p.name));
            std::fs::write(&file, &p.code).unwrap();
            let ran = Command::new(env!("CARGO_BIN_EXE_rythme"))
                .arg("run")
                .arg(&file)
                .env("RYTHME_LANG", lang)
                .env("NO_COLOR", "1")
                .stdin(Stdio::null())
                .output()
                .unwrap();
            let output = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
            // (The French messages start with `erreur[`.)
            let messages = String::from_utf8_lossy(&ran.stderr).replace("\nerreur[", "\nerror[").replacen("erreur[", "error[", 1);
            let error = if ran.status.success() { String::new() } else { error_of(&messages) };
            let code = i32::from(!p.error.is_empty());
            if output != p.output || error != p.error || ran.status.code() != Some(code) {
                bad.push(format!("{} ({lang}): {output:?} {error:?}\n    instead of {:?} {:?}\n{messages}", p.name, p.output, p.error));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_other_engines_run_the_same_programs() {
    let dir: &Path = &root().join("tests/spec");
    let programs = programs();
    if std::env::var_os("RYTHME_SPEC_WRITE").is_some() {
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).unwrap();
        for p in &programs {
            std::fs::write(dir.join(format!("{}.ry", p.name)), &p.code).unwrap();
        }
    }
    let kept = std::fs::read_dir(dir).unwrap().count();
    let same = programs
        .iter()
        .all(|p| std::fs::read_to_string(dir.join(format!("{}.ry", p.name))).is_ok_and(|code| code.replace("\r\n", "\n") == p.code));
    assert!(same && kept == programs.len(), "tests/spec/ is not up to date: RYTHME_SPEC_WRITE=1 cargo test --test spec");
}
