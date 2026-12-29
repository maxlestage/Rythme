//! Makes a program of machine code from a Rythme program:
//!
//! ```text
//! cargo run --release -- build file.ry -o program
//! cargo run --release -- object file.ry --target aarch64-apple-ios -o file.o
//! ```

use std::path::{Path, PathBuf};

use rythme::driver::{find_script, Driver};
use rythme::t;
use rythme_native::program::{self, Failed};
use rythme_native::{cranelift::Cranelift, link, Backend, Options, Refused, Target};

/// A program may be nested deeply: its forms are read with recursion.
const STACK: usize = 1 << 30;

/// The code of the programs that `build` makes, which run here. (On macOS and
/// Windows too: the runtime puts it in memory, and it calls nothing else.)
const HERE: &str = if cfg!(target_arch = "aarch64") { "aarch64-unknown-linux-gnu" } else { "x86_64-unknown-linux-gnu" };

const USAGE: &str = "rythme-native build FILE.ry [-o PROGRAM]
    a program for this system, which runs without Rythme
rythme-native object FILE.ry --target TARGET [-o FILE.o]
    only the machine code, for another system: made, never run by us";

fn main() {
    // (A word that is not UTF-8 is refused, as by `rythme`.)
    let args = std::env::args_os().skip(1).map(|a| a.into_string()).collect::<Result<Vec<String>, _>>();
    let args = args.map_err(|bad| (2, format!("`{}` is not valid UTF-8", bad.to_string_lossy())));
    let run = std::thread::Builder::new().stack_size(STACK).spawn(|| match args.and_then(command) {
        Ok(()) => 0,
        Err((code, why)) => {
            if !why.is_empty() {
                eprintln!("{why}");
            }
            code
        }
    });
    let code = match run {
        Ok(run) => run.join().unwrap_or(101),
        Err(e) => {
            eprintln!("no memory to read a program: {e}");
            1
        }
    };
    std::process::exit(code);
}

type Done = Result<(), (i32, String)>;

fn command(mut args: Vec<String>) -> Done {
    rythme::lang::set(rythme::lang::detect());
    let usage = |why: &str| (2, format!("{why}\n{USAGE}").trim_start().to_string());
    let mut option = |name: &str| -> Result<Option<String>, (i32, String)> {
        let Some(i) = args.iter().position(|a| a == name) else { return Ok(None) };
        // (`-o --target`: a word is missing. A file may be named `./-o`.)
        if args.get(i + 1).is_none_or(|a| a.starts_with('-')) {
            return Err(usage(&format!("`{name}` wants a word after it")));
        }
        args.remove(i);
        Ok(Some(args.remove(i)))
    };
    let (output, target) = (option("-o")?.map(PathBuf::from), option("--target")?);
    // (`rythme build` has shown the warnings.)
    let quiet = args.iter().position(|a| a == "--quiet").map(|i| args.remove(i)).is_some();
    let [command, file] = &args[..] else { return Err(usage("")) };
    match (command.as_str(), target) {
        ("build", None) => {
            if !cfg!(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"), all(windows, target_arch = "x86_64"))) {
                return Err((
                    1,
                    "`build` only makes programs on Linux, macOS and Windows today; `object` makes the machine code for other systems"
                        .into(),
                ));
            }
            make(file, output, HERE, true, quiet)
        }
        ("object", Some(target)) => make(file, output, &target, false, quiet),
        ("object", None) => Err(usage("which system? For example `--target aarch64-apple-darwin`")),
        ("build", Some(_)) => Err(usage("`build` makes programs for this system only")),
        _ => Err(usage(&format!("no command `{command}`"))),
    }
}

fn make(file: &str, output: Option<PathBuf>, target: &str, build: bool, quiet: bool) -> Done {
    let fail = |why: String| (1, why);
    let path = find_script(file).map_err(|d| fail(d.render(rythme::diagnostic::use_color())))?;
    let output = output.unwrap_or_else(|| {
        let stem = Path::new(path.file_stem().unwrap_or_default());
        if build {
            PathBuf::from(format!("{}{}", stem.display(), std::env::consts::EXE_SUFFIX))
        } else {
            stem.with_extension("o")
        }
    });
    let mut driver = Driver::new();
    driver.hide_warnings = quiet;
    // (It has shown the errors of the program itself.)
    let refused = |n: rythme_native::NotYet| {
        fail(format!(
            "{n}\n{}",
            t!(
                "nothing was built: without `--native`, `rythme build` makes a program of it",
                "rien n'a été construit : sans `--native`, `rythme build` en fait un programme"
            )
        ))
    };
    let program = program::load(&mut driver, &path).map_err(|e| match e {
        Failed::Shown => fail(String::new()),
        Failed::NotYet(n) => refused(n),
    })?;
    link::output(&output, &driver.loaded_files()).map_err(fail)?;
    let object = Cranelift.object(&program, &Target(target.into()), Options { optimize: true, windows: build && cfg!(windows) }).map_err(
        |e| match e {
            Refused::NotYet(n) => refused(n),
            Refused::Target(why) => fail(why),
        },
    )?;
    if build {
        link::program(&object, !program.written.is_empty(), &output).map_err(fail)
    } else {
        link::write(&output, &object, false).map_err(fail)
    }
}
