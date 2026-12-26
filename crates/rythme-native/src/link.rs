//! From the object file to the program: the linker of the system, called
//! through `cc`, and where the program is written.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The runtime, built by `build.rs`.
const RUNTIME: &[u8] = include_bytes!(env!("RYTHME_RUNTIME"));

/// Can the output be written there? `sources`: the files of the program.
pub fn output(path: &Path, sources: &[PathBuf]) -> Result<(), String> {
    let shown = path.display();
    if path.file_name().is_none() {
        return Err(format!("`{shown}` is not the name of a file: give one, like `-o program`"));
    }
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("cannot write `{shown}`: {e}")),
        Ok(m) if m.is_dir() => return Err(format!("`{shown}` is a folder: give the name of the file to write, like `-o {shown}/program`")),
        Ok(m) if !m.is_file() => return Err(format!("`{shown}` exists and is not a usual file: choose another name with `-o`")),
        Ok(_) => {}
    }
    let same = |a: &Path| a.canonicalize().is_ok_and(|a| path.canonicalize().is_ok_and(|b| a == b));
    if sources.iter().any(|s| same(s)) {
        return Err(format!("`{shown}` is a file of the program: choose another name with `-o`"));
    }
    if std::env::current_exe().is_ok_and(|exe| same(&exe)) {
        return Err(format!("`{shown}` is this command itself: choose another name with `-o`"));
    }
    Ok(())
}

/// A folder of our own, removed at the end.
struct Temp(PathBuf);

impl Temp {
    fn new() -> std::io::Result<Temp> {
        for n in 0..100 {
            let dir = std::env::temp_dir().join(format!("rythme-native-{}-{n}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Temp(dir)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other("no name left for a temporary folder"))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Writes a file at once: whole, or not at all.
pub fn write(path: &Path, bytes: &[u8], program: bool) -> Result<(), String> {
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    // (Not made from the name of the file, which may be as long as names can be.)
    let staged = dir.join(format!(".rythme-native-{}.new", std::process::id()));
    let written = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, if program { 0o777 } else { 0o666 });
        #[cfg(not(unix))]
        let _ = program;
        let mut file = options.open(&staged)?;
        let done = file.write_all(bytes).and_then(|()| file.sync_all()).and_then(|()| std::fs::rename(&staged, path));
        done.inspect_err(|_| drop(std::fs::remove_file(&staged)))
    })();
    written.map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

/// Makes the program `path` from the object file `object`.
pub fn program(object: &[u8], path: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("cannot write in the temporary folder: {e}");
    let temp = Temp::new().map_err(failed)?;
    let file = |name: &str| temp.0.join(name);
    std::fs::write(file("program.o"), object).map_err(failed)?;
    std::fs::write(file("runtime.a"), RUNTIME).map_err(failed)?;
    let mut cc = Command::new("cc");
    cc.arg("-o").arg(file("program")).arg(file("program.o")).arg(file("runtime.a"));
    // What the standard library of Rust uses; what nothing uses is left out.
    cc.args(["-Wl,--gc-sections", "-Wl,-s", "-lgcc_s", "-lutil", "-lrt", "-lpthread", "-lm", "-ldl", "-lc"]);
    let done = cc.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            "no linker: `cc` is not installed. It puts the machine code and the runtime together; it comes with a C compiler \
             (on Debian and Ubuntu: `sudo apt install gcc`)"
                .to_string()
        }
        _ => format!("cannot run the linker `cc`: {e}"),
    })?;
    if !done.status.success() {
        return Err(format!("the linker `cc` failed ({}):\n{}", done.status, String::from_utf8_lossy(&done.stderr).trim_end()));
    }
    let program = std::fs::read(file("program")).map_err(failed)?;
    write(path, &program, true)
}
