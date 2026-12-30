//! `rythme build --native`: a program of machine code. Another program makes
//! it, `rythme-native` (`crates/rythme-native`, docs/architecture/NATIVE.md):
//! most people never need its 30 MB, so it comes from the releases the first
//! time, with its checksum, and stays in `RYTHME_HOME/native/VERSION/`.
//!
//! `RYTHME_NATIVE` gives the path of another one (the tests).

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::io::err_line;
use crate::standalone::{download_program, host_system};

/// The systems for which `rythme-native` makes programs: each one for itself.
pub const SYSTEMS: &[(&str, &str)] = &[
    ("linux-x86_64", "rythme-native-linux-x86_64.tar.gz"),
    ("linux-arm64", "rythme-native-linux-arm64.tar.gz"),
    ("macos-arm64", "rythme-native-macos-arm64.tar.gz"),
    ("macos-x86_64", "rythme-native-macos-x86_64.tar.gz"),
    ("windows-x86_64", "rythme-native-windows-x86_64.zip"),
    ("windows-arm64", "rythme-native-windows-arm64.zip"),
];

/// Makes the program `output` from the file `path`. `Err`: what to say, or
/// nothing when it is said already.
pub fn build(path: &Path, output: &Path) -> Result<(), Option<String>> {
    let compiler = compiler().map_err(Some)?;
    if let Some(dir) = output.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", dir.display()))?;
    }
    // (The file has shown its warnings already.)
    let done = Command::new(&compiler)
        .args(["build", "--quiet", "-o"])
        .arg(Path::new(".").join(output))
        .arg(path)
        .env("RYTHME_LANG", crate::lang::code())
        .status()
        .map_err(|e| t!("cannot run `{}`: {e}", "impossible de lancer `{}` : {e}", compiler.display()))?;
    if done.success() {
        Ok(())
    } else {
        Err(None)
    }
}

/// The path of `rythme-native`, downloaded when it is not there yet.
fn compiler() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("RYTHME_NATIVE").filter(|p| !p.is_empty()) {
        return Ok(p.into());
    }
    let system = host_system();
    let Some((_, asset)) = SYSTEMS.iter().find(|s| s.0 == system) else {
        let known = SYSTEMS.iter().map(|s| s.0).collect::<Vec<_>>().join(", ");
        return Err(t!(
            "`--native` does not exist for {system} yet, only for {known}; without it, `rythme build` works here too",
            "`--native` n'existe pas encore pour {system}, seulement pour {known} ; sans elle, `rythme build` marche ici aussi"
        ));
    };
    let home = crate::project::rythme_home().map_err(|d| d.message)?.join("native");
    let folder = home.join(crate::VERSION);
    let name = format!("rythme-native{}", std::env::consts::EXE_SUFFIX);
    let program = folder.join(&name);
    if program.is_file() {
        return Ok(program);
    }
    let cannot = |e: std::io::Error| t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", home.display());
    std::fs::create_dir_all(&home).map_err(cannot)?;
    // Whole, or not there at all: a stopped download leaves no half program.
    let aside = crate::builtins::files::private_folder(&home).map_err(cannot)?;
    let made = download_program(asset, &name, &aside).and_then(|p| {
        let ready = p.parent().expect("the folder where it was extracted");
        match std::fs::rename(ready, &folder) {
            Err(e) if !program.is_file() => Err(cannot(e)),
            // (Or another `rythme build` was faster.)
            _ => Ok(()),
        }
    });
    let _ = crate::folders::remove_all(&aside);
    made?;
    err_line(&t!("Kept in {} for the next times.", "Gardé dans {} pour les prochaines fois.", folder.display()));
    Ok(program)
}
