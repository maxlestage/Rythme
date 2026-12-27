//! The command `rythme fmt`: which files to format, and what it says. The
//! formatter itself is in [`crate::format`].

use std::path::{Path, PathBuf};

use crate::diagnostic::{self, Diagnostic};
use crate::format::format_named;
use crate::{io, suggest};

/// `rythme fmt [--check] FILE|FOLDER|- ...`. Returns the exit code.
pub fn command(args: &[String]) -> i32 {
    let mut check = false;
    let mut targets = Vec::new();
    for a in args {
        match a.as_str() {
            "--check" | "--verifier" | "--vérifier" => check = true,
            // `-` alone is the standard input; a file whose name starts with `-` is written `./-x.ry`.
            o if o.starts_with('-') && o != "-" => {
                let mut msg = t!("unknown option `{o}` for `rythme fmt`", "option inconnue `{o}` pour `rythme fmt`");
                if let Some(best) = suggest::closest(o, ["--check"]) {
                    msg.push_str(&t!("\ndid you mean `{best}`?", "\nvouliez-vous dire `{best}` ?"));
                }
                msg.push_str(&t!("\nsee `rythme help fmt`", "\nvoir `rythme help fmt`"));
                eprintln!("{msg}");
                return 2;
            }
            _ => targets.push(a.as_str()),
        }
    }
    if targets.is_empty() {
        eprintln!(
            "{}",
            t!(
                "which files? Example: rythme fmt hello.ry\n  a folder formats all its .ry files: rythme fmt .\n  - reads the code from the standard input\n  --check only checks, for continuous integration\nsee `rythme help fmt`",
                "quels fichiers ? Exemple : rythme fmt bonjour.ry\n  un dossier met en forme tous ses fichiers .ry : rythme fmt .\n  - lit le code sur l'entrée standard\n  --check vérifie seulement, pour l'intégration continue\nvoir `rythme help fmt`"
            )
        );
        return 2;
    }
    let mut run = Run { check, changed: 0, unchanged: 0, errors: 0, color: diagnostic::use_color() };
    let mut files = 0;
    for target in targets {
        if target == "-" {
            run.stdin();
            continue;
        }
        // `rythme fmt hello` formats `hello.ry`, like `rythme run hello`.
        let with_ext = PathBuf::from(format!("{target}.ry"));
        let path = if !Path::new(target).exists() && Path::new(target).extension().is_none() && with_ext.is_file() {
            with_ext.as_path()
        } else {
            Path::new(target)
        };
        if path.is_dir() {
            let mut found = Vec::new();
            ry_files(path, &mut found);
            if found.is_empty() {
                eprintln!("{}", t!("no .ry file in `{target}`", "aucun fichier .ry dans `{target}`"));
            }
            for f in found {
                run.file(&f);
                files += 1;
            }
        } else if path.is_file() {
            run.file(path);
            files += 1;
        } else {
            run.report(&not_found(path));
            run.errors += 1;
        }
    }
    if files > 0 {
        run.summary();
    }
    if run.errors > 0 || (check && run.changed > 0) {
        1
    } else {
        0
    }
}

struct Run {
    check: bool,
    changed: usize,
    unchanged: usize,
    errors: usize,
    color: bool,
}

impl Run {
    fn report(&self, d: &Diagnostic) {
        io::err(&format!("{}\n", d.render(self.color)));
    }

    fn file(&mut self, path: &Path) {
        let shown = path.display().to_string();
        // The messages of the other commands: not UTF-8 (and maybe UTF-16), no permission...
        let src = match crate::driver::read_source(path) {
            Ok(s) => s,
            Err(d) => {
                self.report(&d);
                self.errors += 1;
                return;
            }
        };
        let out = match format_named(&shown, &src) {
            Ok(out) => out,
            Err(diags) => {
                diags.iter().for_each(|d| self.report(d));
                self.errors += 1;
                return;
            }
        };
        if out == src {
            self.unchanged += 1;
        } else if self.check {
            io::out_line(&t!("needs formatting: {shown}", "à mettre en forme : {shown}"));
            self.changed += 1;
        } else if let Err(e) = std::fs::write(path, out) {
            self.report(&Diagnostic::error(
                "E017",
                t!("cannot write the file `{shown}`: {e}", "impossible d'écrire le fichier `{shown}` : {e}"),
            ));
            self.errors += 1;
        } else {
            io::out_line(&t!("formatted: {shown}", "mis en forme : {shown}"));
            self.changed += 1;
        }
    }

    /// `-`: the code comes from the standard input, the result goes to the standard output.
    fn stdin(&mut self) {
        let mut src = String::new();
        if let Err(e) = std::io::Read::read_to_string(&mut std::io::stdin(), &mut src) {
            self.report(&Diagnostic::error(
                "E017",
                t!("cannot read the standard input: {e}", "impossible de lire l'entrée standard : {e}"),
            ));
            self.errors += 1;
            return;
        }
        match format_named("<stdin>", &src) {
            Ok(out) if self.check => {
                if out != src {
                    io::out_line(&t!("needs formatting: <stdin>", "à mettre en forme : <stdin>"));
                    self.changed += 1;
                }
            }
            Ok(out) => io::out(&out),
            Err(diags) => {
                diags.iter().for_each(|d| self.report(d));
                self.errors += 1;
            }
        }
    }

    fn summary(&self) {
        let (changed, unchanged, errors) = (self.changed, self.unchanged, self.errors);
        let line = if !self.check {
            t!("{changed} file(s) formatted, {unchanged} already formatted", "{changed} fichier(s) mis en forme, {unchanged} déjà en forme")
        } else if changed == 0 && errors == 0 {
            t!("✓ {unchanged} file(s) already formatted", "✓ {unchanged} fichier(s) déjà en forme")
        } else {
            t!(
                "✗ {changed} file(s) to format, {unchanged} already formatted; `rythme fmt` (without --check) formats them",
                "✗ {changed} fichier(s) à mettre en forme, {unchanged} déjà en forme ; `rythme fmt` (sans --check) les met en forme"
            )
        };
        io::out_line(&line);
        if errors > 0 {
            io::out_line(&t!(
                "✗ {errors} file(s) left as they are because of errors",
                "✗ {errors} fichier(s) laissé(s) tel(s) quel(s) à cause d'erreurs"
            ));
        }
    }
}

/// The `.ry` files of a folder and of its subfolders (except hidden ones, like `.git`), sorted.
pub(crate) fn ry_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let path = e.path();
        let hidden = e.file_name().to_string_lossy().starts_with('.');
        match e.file_type() {
            Ok(t) if t.is_dir() && !hidden => ry_files(&path, found),
            Ok(t) if t.is_file() && path.extension().is_some_and(|x| x == "ry") => found.push(path),
            _ => {}
        }
    }
}

pub(crate) fn not_found(path: &Path) -> Diagnostic {
    let shown = path.display();
    let mut d = Diagnostic::error("E017", t!("file or folder `{shown}` not found", "fichier ou dossier `{shown}` introuvable"));
    let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let wanted = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let names: Vec<String> =
        std::fs::read_dir(dir).map(|es| es.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
    if let Some(best) = suggest::closest(&wanted, names.iter().map(String::as_str)) {
        d = d.help(t!("did you mean `{}`?", "vouliez-vous dire `{}` ?", dir.join(best).display()));
    }
    d
}
