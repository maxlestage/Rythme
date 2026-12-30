//! `rythme run --watch file.ry`: runs the program, then again each time one
//! of its `.ry` files changes, until Ctrl-C. The program runs in a process of
//! its own, so that one that never ends (a server, a window) is stopped and
//! started again too.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::driver::{self, Driver};
use crate::io::RealPath;
use crate::io::{err_line, out_line};
use crate::processes;

/// How often the files are looked at: no dependency, and it works the same
/// on every system.
pub(crate) const PAUSE: Duration = Duration::from_millis(500);

/// The state of the files watched: their paths, dates and sizes.
pub(crate) type Stamp = Vec<(PathBuf, Option<std::time::SystemTime>, u64)>;

pub(crate) fn stamp(files: &[PathBuf]) -> Stamp {
    let mut all: Stamp = files.iter().filter_map(|p| std::fs::metadata(p).ok().map(|m| (p.clone(), m.modified().ok(), m.len()))).collect();
    all.sort();
    all.dedup();
    all
}

/// The names of the files that changed, came or went.
pub(crate) fn changed(before: &Stamp, now: &Stamp) -> String {
    let new = now.iter().filter(|f| !before.contains(f));
    let gone = before.iter().filter(|f| !now.iter().any(|n| n.0 == f.0));
    let mut names: Vec<String> = Vec::new();
    for f in new.chain(gone) {
        let name = f.0.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(", ")
}

/// Runs `name` with `args`, again and again. `options`: those of `rythme run`.
pub fn run(name: &str, options: &[String], args: &[String]) -> i32 {
    let path = match driver::find_program(name, args) {
        Ok(p) => p,
        Err(d) => {
            Driver::new().report(&d);
            return 1;
        }
    };
    let rythme = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            err_line(&t!("cannot start the program: {e}", "impossible de lancer le programme : {e}"));
            return 1;
        }
    };
    let mut files = Files::default();
    // (Now, as it may be missing for a moment later.)
    let full = path.real().unwrap_or_else(|_| path.clone());
    loop {
        // (Before the program starts: a change made meanwhile is seen.)
        files.read_again(&full);
        let before = files.stamp();
        let mut child = match Command::new(&rythme).arg("run").args(options).arg(&path).args(args).spawn() {
            Ok(child) => child,
            Err(e) => {
                err_line(&t!("cannot start the program: {e}", "impossible de lancer le programme : {e}"));
                return 1;
            }
        };
        let followed = processes::follow(&child, false);
        let mut running = true;
        let names = 'watch: loop {
            for _ in 0..10 {
                std::thread::sleep(PAUSE / 10);
                if running && !matches!(child.try_wait(), Ok(None)) {
                    running = false;
                    let n = files.count(&before);
                    out_line(&t!(
                        "\nWatching {n} file(s): the program runs again when one changes (Ctrl+C to stop).",
                        "\nSurveillance de {n} fichier(s) : le programme est relancé quand l'un d'eux change (Ctrl+C pour arrêter)."
                    ));
                }
            }
            let now = files.stamp();
            if now != before {
                break 'watch changed(&before, &now);
            }
        };
        if running {
            processes::interrupt(&mut child);
        }
        drop(followed);
        out_line(&t!("\n── {names} changed: running again ──\n", "\n── {names} a changé : nouvelle exécution ──\n"));
        // (An editor may write a file in two times.)
        std::thread::sleep(PAUSE / 10);
    }
}

/// The files watched.
#[derive(Default)]
struct Files {
    known: Vec<PathBuf>,
    /// When the program has errors, its folder: the file that is missing may
    /// come there.
    folder: Option<PathBuf>,
}

impl Files {
    /// Finds the files of the program again; those known before stay when it
    /// has errors.
    fn read_again(&mut self, path: &Path) {
        let mut driver = Driver::new();
        driver.quiet = true;
        // (So that the files with problems are noted.)
        driver.shown = Some(Default::default());
        let loaded = driver.load_file(path).is_some();
        if loaded {
            self.known.clear();
        }
        self.folder = path.parent().filter(|_| !loaded).map(Path::to_path_buf);
        self.known.extend(driver.loaded_files());
        self.known.extend(driver.found.iter().map(|f| f.path.clone()));
        self.known.push(path.to_path_buf());
        self.known.sort();
        self.known.dedup();
    }

    /// How many files are watched, with those that are missing now.
    fn count(&self, now: &Stamp) -> usize {
        self.known.iter().filter(|p| !now.iter().any(|f| f.0 == **p)).count() + now.len()
    }

    fn stamp(&self) -> Stamp {
        let mut files = self.known.clone();
        let entries = self.folder.iter().filter_map(|f| std::fs::read_dir(f).ok()).flatten().flatten();
        files.extend(entries.map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "ry")));
        stamp(&files)
    }
}
