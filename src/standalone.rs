//! `rythme build`: one program to give away, which runs on a computer
//! without Rythme. The executable is a copy of `rythme` itself (or, with
//! `--for`, of the ready-made `rythme` of another system, downloaded from
//! the releases that the installers use), followed by the program: every Rythme file it uses, then a fixed trailer.
//!
//! The trailer is the last 24 bytes: the length of the payload (8 bytes,
//! little endian) and the marker `%RYTHME-PROGRAM%`. The payload is the line
//! `rythme-program 1`, then records: a line `KIND LENGTH...` followed by
//! its fields, each exactly LENGTH bytes long, one after the other:
//!
//! - `main` the path of the program among the files;
//! - `file` a path (relative, written with `/`) and the source of that file;
//! - `use` the folder of a file, a path written after `use` in that folder,
//!   and the file it names.
//!
//! At startup, `main.rs` first asks [`find`] whether its own executable ends
//! with the trailer: if so, it never reads its arguments as commands, and
//! [`run`] runs the program as `rythme run` would, with every argument for
//! `args()`. Its files are read from the payload ([`source`]), never from
//! the disk, where someone else could change them. A `use` is found in the
//! table of the payload ([`resolve`]): the packages of a project need
//! neither their `rythme.toml` nor `RYTHME_HOME` there.
//!
//! As for `rythme install facile`, the downloads are made by `curl` and the
//! archives opened by `tar` (`unzip` when `tar` cannot open a zip).

use std::collections::{HashMap, HashSet};
use std::io::Write;
#[cfg(not(target_os = "wasi"))]
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::driver::Driver;
use crate::interp::Mode;
use crate::io::err_line;
use crate::io::RealPath;

mod wasm;

/// The marker at the very end of a built program.
pub const MAGIC: &[u8; 16] = b"%RYTHME-PROGRAM%";
/// The marker as bytes of the executable: read through `black_box`, it is
/// kept whole there, which tells `--for` that a downloaded rythme knows
/// built programs.
#[cfg(not(target_os = "wasi"))]
static MARKER: [u8; 16] = *MAGIC;
/// The trailer: the length of the payload (8 bytes) and the marker.
pub const TRAILER: usize = 24;
/// The first line of the payload, with the version of its format.
const HEADER: &str = "rythme-program 1\n";

/// Where the versions of Rythme are, as for `install.sh`: `<base>/v1.1.0/`.
/// `RYTHME_DOWNLOAD_URL` replaces it (a mirror, or the tests).
pub const RELEASES: &str = "https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases";

/// WebAssembly outside of a browser: one file for every system, that `wasmtime` runs, for example.
const WASM: &str = "wasm";

/// The systems of `--for`, with the archive of the release for each.
pub const SYSTEMS: &[(&str, &str)] = &[
    ("linux-x86_64", "rythme-linux-x86_64.tar.gz"),
    ("linux-arm64", "rythme-linux-arm64.tar.gz"),
    ("macos-arm64", "rythme-macos-arm64.tar.gz"),
    ("macos-x86_64", "rythme-macos-x86_64.tar.gz"),
    ("windows-x86_64", "rythme-windows-x86_64.zip"),
    ("windows-arm64", "rythme-windows-arm64.zip"),
    (WASM, "rythme-wasm.tar.gz"),
];

/// The name of this computer's system, as `--for` writes it.
pub fn host_system() -> String {
    if cfg!(target_os = "wasi") {
        return WASM.into();
    }
    let os = std::env::consts::OS;
    let arch = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        a => a,
    };
    format!("{os}-{arch}")
}

// ----- the payload -------------------------------------------------------------

/// A program and the files it uses, as `rythme build` writes it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Payload {
    /// The path of the program among `files`.
    pub main: String,
    /// Each file: its path (relative, with `/`) and its source.
    pub files: Vec<(String, String)>,
    /// Each `use`: the folder of the file that has it (`""` at the top), the
    /// path written, and the file it names.
    pub uses: Vec<(String, String, String)>,
}

impl Payload {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = HEADER.as_bytes().to_vec();
        let mut record = |kind: &str, fields: &[&str]| {
            let lengths: Vec<String> = fields.iter().map(|f| f.len().to_string()).collect();
            out.extend_from_slice(format!("{kind} {}\n", lengths.join(" ")).as_bytes());
            for f in fields {
                out.extend_from_slice(f.as_bytes());
            }
        };
        record("main", &[&self.main]);
        for (path, src) in &self.files {
            record("file", &[path, src]);
        }
        for (dir, written, to) in &self.uses {
            record("use", &[dir, written, to]);
        }
        out
    }

    /// The payload written by `encode`, or nothing when it is damaged or
    /// names a file outside of its folder.
    pub fn decode(bytes: &[u8]) -> Option<Payload> {
        let mut rest = bytes.strip_prefix(HEADER.as_bytes())?;
        let mut p = Payload::default();
        let mut main = None;
        while !rest.is_empty() {
            let end = rest.iter().position(|&b| b == b'\n')?;
            let line = std::str::from_utf8(&rest[..end]).ok()?;
            rest = &rest[end + 1..];
            let mut words = line.split(' ');
            let kind = words.next()?;
            let mut fields = Vec::new();
            for w in words {
                let n: usize = w.parse().ok()?;
                let field = rest.get(..n)?;
                fields.push(String::from_utf8(field.to_vec()).ok()?);
                rest = &rest[n..];
            }
            match (kind, fields.as_mut_slice()) {
                ("main", [m]) => main = Some(std::mem::take(m)),
                ("file", [path, src]) => p.files.push((std::mem::take(path), std::mem::take(src))),
                ("use", [dir, written, to]) => p.uses.push((std::mem::take(dir), std::mem::take(written), std::mem::take(to))),
                _ => return None,
            }
        }
        p.main = main?;
        let inside = p.files.iter().all(|(f, _)| safe_path(f)) && p.uses.iter().all(|(_, _, to)| safe_path(to));
        (inside && p.files.iter().any(|(f, _)| *f == p.main)).then_some(p)
    }
}

/// A relative path written with `/` that stays inside its folder.
fn safe_path(p: &str) -> bool {
    !p.is_empty() && p.split('/').all(|part| !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':']))
}

/// The 24 bytes that end a built program whose payload is `len` bytes long.
pub fn trailer(len: usize) -> [u8; TRAILER] {
    let mut t = [0u8; TRAILER];
    t[..8].copy_from_slice(&(len as u64).to_le_bytes());
    t[8..].copy_from_slice(MAGIC);
    t
}

/// The payload at the end of `bytes`, when they end with the trailer.
pub fn payload_of(bytes: &[u8]) -> Option<&[u8]> {
    let at = bytes.len().checked_sub(TRAILER)?;
    if &bytes[at + 8..] != MAGIC {
        return None;
    }
    let len = usize::try_from(u64::from_le_bytes(bytes[at..at + 8].try_into().ok()?)).ok()?;
    bytes.get(at.checked_sub(len)?..at)
}

// ----- a built program, at startup -----------------------------------------------

/// The payload at the end of this executable, when it is a program made by
/// `rythme build` (a damaged one gives an empty payload, which `run` refuses).
pub fn find() -> Option<Vec<u8>> {
    #[cfg(target_os = "wasi")]
    return wasm::find();
    #[cfg(not(target_os = "wasi"))]
    at_the_end()
}

#[cfg(not(target_os = "wasi"))]
fn at_the_end() -> Option<Vec<u8>> {
    let exe = std::env::current_exe().ok()?;
    let mut file = std::fs::File::open(exe).ok()?;
    let len = file.metadata().ok()?.len();
    let end = len.checked_sub(TRAILER as u64)?;
    file.seek(SeekFrom::Start(end)).ok()?;
    let mut t = [0u8; TRAILER];
    file.read_exact(&mut t).ok()?;
    if t[8..] != *std::hint::black_box(&MARKER) {
        return None;
    }
    let size = u64::from_le_bytes(t[..8].try_into().ok()?);
    let Some(start) = end.checked_sub(size) else { return Some(Vec::new()) };
    let mut payload = Vec::new();
    let read = file.seek(SeekFrom::Start(start)).and_then(|_| (&mut file).take(size).read_to_end(&mut payload));
    Some(if read.is_ok() { payload } else { Vec::new() })
}

/// The files of the running built program, by path, and the table of its `use`s.
struct Embedded {
    files: HashMap<String, String>,
    uses: HashMap<(String, String), String>,
}

/// The folder of the files of a built program: no disk can have it, as no
/// system accepts this character in a path.
const ROOT: &str = "\0rythme";

static EMBEDDED: OnceLock<Embedded> = OnceLock::new();

/// A path below `ROOT`, written with `/` (`""` for `ROOT` itself).
fn below(path: &Path) -> Option<String> {
    let rel = path.strip_prefix(ROOT).ok()?;
    let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    Some(parts.join("/"))
}

/// In a built program, the file named by `use written` in the folder `base`.
pub fn resolve(written: &str, base: &Path) -> Option<PathBuf> {
    let e = EMBEDDED.get()?;
    let dir = below(base)?;
    e.uses.get(&(dir, written.to_string())).map(|to| Path::new(ROOT).join(to))
}

/// In a built program, the source of its file `path`.
pub fn source(path: &Path) -> Option<String> {
    EMBEDDED.get()?.files.get(&below(path)?).cloned()
}

/// A path as messages show it: a file of a built program, by its path there.
pub fn shown(path: &Path) -> String {
    match EMBEDDED.get().and_then(|_| below(path)) {
        Some(rel) if !rel.is_empty() => rel,
        _ => path.display().to_string(),
    }
}

/// Runs the program of `payload` with these arguments, as `rythme run` would:
/// the exit code.
pub fn run(payload: &[u8], args: Vec<String>) -> i32 {
    crate::lang::set(crate::lang::detect());
    let Some(program) = Payload::decode(payload) else {
        err_line(&t!(
            "this program, made by `rythme build`, is damaged: build it again",
            "ce programme, fait par `rythme build`, est abîmé : construisez-le à nouveau"
        ));
        return 1;
    };
    let main = Path::new(ROOT).join(&program.main);
    let uses = program.uses.into_iter().map(|(dir, written, to)| ((dir, written), to)).collect();
    let _ = EMBEDDED.set(Embedded { files: program.files.into_iter().collect(), uses });
    let mut driver = Driver::new();
    // Its warnings were shown when it was built: they are for its author.
    driver.hide_warnings = true;
    driver.interp.script_args = args;
    let Some(module) = driver.load_file(&main) else { return 1 };
    if driver.execute(&module, Mode::Run).is_err() {
        return 1;
    }
    0
}

// ----- rythme build ----------------------------------------------------------------

fn usage(msg: String) -> i32 {
    err_line(&msg);
    err_line(&t!("see `rythme build --help`", "voir `rythme build --help`"));
    2
}

fn fail(msg: String) -> i32 {
    err_line(&format!("rythme: {msg}"));
    1
}

/// `rythme build [FILE.ry] [-o OUTPUT] [--native | --for SYSTEM]`.
pub fn command(args: &[String]) -> i32 {
    let mut file: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut system: Option<(&str, &str)> = None;
    let mut native = false;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let (name, inline) = match a.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (a.as_str(), None),
        };
        match name {
            "-o" | "--out" | "--output" | "--for" => {
                let Some(value) = inline.or_else(|| rest.next().cloned()) else {
                    return usage(t!("`{name}` needs a value", "`{name}` attend une valeur"));
                };
                if name == "--for" {
                    match SYSTEMS.iter().find(|(s, _)| *s == value) {
                        Some(&s) => system = Some(s),
                        None => {
                            let known = SYSTEMS.iter().map(|(s, _)| *s).collect::<Vec<_>>().join(", ");
                            return usage(t!(
                                "unknown system `{value}` for `--for`: write one of {known}",
                                "système inconnu `{value}` pour `--for` : écrivez l'un de {known}"
                            ));
                        }
                    }
                } else {
                    output = Some(PathBuf::from(value));
                }
            }
            "--native" if inline.is_none() => native = true,
            _ if a.starts_with('-') && a.len() > 1 => {
                return usage(t!(
                    "unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`",
                    "option inconnue `{a}` : `rythme build FICHIER.ry [-o SORTIE] [--native] [--for SYSTÈME]`"
                ));
            }
            _ if file.is_some() => {
                return usage(t!(
                    "`rythme build` makes one program at a time, from one file (not also `{a}`)",
                    "`rythme build` fait un programme à la fois, à partir d'un fichier (pas aussi `{a}`)"
                ));
            }
            _ => file = Some(a.clone()),
        }
    }
    if native && system.is_some_and(|(s, _)| s != host_system()) {
        return usage(t!(
            "`--native` makes a program for this computer only: leave out `--for`, or `--native`",
            "`--native` fait un programme pour cet ordinateur seulement : retirez `--for`, ou `--native`"
        ));
    }
    // Without a file, at the root of a project: its program, named after the project.
    let (file, project_name) = match file {
        Some(f) => (f, None),
        None => {
            let name = crate::project::find_root(Path::new("")).and_then(|root| crate::manifest::load(&root).ok()).map(|m| m.name);
            match crate::project::targets(crate::project::Cmd::Run) {
                Some(Ok(files)) => (files[0].clone(), name),
                Some(Err(())) => return 1,
                None => return usage(t!("which file? Example: rythme build hello.ry", "quel fichier ? Exemple : rythme build bonjour.ry")),
            }
        }
    };
    build(&file, project_name, output, system, native)
}

/// `rythme targets`: the systems of [`SYSTEMS`], and what to write for each.
pub fn targets_command(args: &[String]) -> i32 {
    if let Some(a) = args.first() {
        err_line(&t!("`rythme targets` takes no argument (not `{a}`)", "`rythme targets` ne prend pas d'argument (pas `{a}`)"));
        return 2;
    }
    let host = host_system();
    let mut lines = vec![(host.clone(), t!("this computer: rythme build", "cet ordinateur : rythme build"))];
    if crate::native::SYSTEMS.iter().any(|s| s.0 == host) {
        lines.push((String::new(), t!("in machine code: rythme build --native", "en code machine : rythme build --native")));
    }
    lines.extend(SYSTEMS.iter().filter(|s| s.0 != host).map(|(s, _)| (s.to_string(), format!("rythme build --for {s}"))));
    for (system, how) in lines {
        crate::io::out_line(&format!("  {system:<16}{how}"));
    }
    0
}

fn build(file: &str, project_name: Option<String>, output: Option<PathBuf>, system: Option<(&str, &str)>, native: bool) -> i32 {
    let mut driver = Driver::new();
    let path = match crate::driver::find_script(file) {
        Ok(p) => p,
        Err(d) => {
            driver.report(&d);
            return 1;
        }
    };
    // The check of `rythme check`: a program with errors is not built.
    driver.used = Some(Vec::new());
    let shown = path.display().to_string();
    if driver.load_file(&path).is_none() {
        let n = driver.errors;
        err_line(&t!("✗ {shown}: {n} error(s), nothing was built", "✗ {shown} : {n} erreur(s), rien n'a été construit"));
        return 1;
    }
    let payload = match gather(&driver, &path) {
        Ok(p) => p,
        Err(msg) => return fail(msg),
    };
    let target = system.map_or_else(host_system, |(s, _)| s.to_string());
    let windows = target.starts_with("windows");
    let output = output.unwrap_or_else(|| {
        let stem = project_name.unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
        PathBuf::from(match target.as_str() {
            WASM => format!("{stem}.wasm"),
            _ if windows => format!("{stem}.exe"),
            _ => stem,
        })
    });
    let out_shown = output.display().to_string();
    if output.is_dir() {
        return fail(t!(
            "`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`",
            "`{out_shown}` est un dossier : donnez le nom du programme à écrire, comme `-o {out_shown}/programme`"
        ));
    }
    // The program would take the place of a device or of a pipe, not go into it.
    if std::fs::metadata(&output).is_ok_and(|m| !m.is_file()) {
        return fail(t!(
            "`{out_shown}` is not an ordinary file (it is a device, a pipe or a socket): choose another name with `-o`",
            "`{out_shown}` n'est pas un fichier ordinaire (c'est un périphérique, un tube ou un socket) : choisissez un autre nom avec `-o`"
        ));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string());
    let same = |a: &Path, b: &Path| a.real().ok().is_some_and(|a| b.real().is_ok_and(|b| a == b));
    if same(&output, &path) || exe.as_ref().is_ok_and(|exe| same(&output, exe)) {
        return fail(t!(
            "the program cannot be written over `{out_shown}`: choose another name with `-o`",
            "le programme ne peut pas remplacer `{out_shown}` : choisissez un autre nom avec `-o`"
        ));
    }
    let program = match target.as_str() {
        WASM => "rythme.wasm",
        _ if windows => "rythme.exe",
        _ => "rythme",
    };
    let built = |count: usize| {
        if target.starts_with("macos") {
            sign(&output);
        }
        let size = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0) as f64 / 1_000_000.0;
        let size = format!("{size:.1}");
        let start = if target == WASM {
            format!("wasmtime --dir . {out_shown}")
        } else if output.components().count() > 1 || output.is_absolute() {
            out_shown.clone()
        } else if windows {
            format!(".\\{out_shown}")
        } else {
            format!("./{out_shown}")
        };
        let kind = if native { t!(" (machine code)", " (code machine)") } else { String::new() };
        crate::io::out(&t!(
            "Built {out_shown} for {target}{kind}: {count} Rythme file(s), {size} MB.\nIt runs without Rythme: {start}\n",
            "{out_shown} est construit pour {target}{kind} : {count} fichier(s) Rythme, {size} Mo.\nIl se lance sans Rythme : {start}\n"
        ));
        0
    };
    if native {
        return match crate::native::build(&path, &output) {
            Ok(()) => built(payload.files.len()),
            Err(why) => why.map_or(1, fail),
        };
    }
    // The executable to copy: this one, or the one of the system asked for.
    let mut tmp = None;
    let clean = |tmp: &Option<PathBuf>| tmp.iter().for_each(|t| drop(crate::folders::remove_all(t)));
    let base = match system {
        None => match exe {
            Ok(exe) => exe,
            Err(e) => {
                return fail(t!("cannot find the program rythme itself: {e}", "impossible de trouver le programme rythme lui-même : {e}"))
            }
        },
        Some((_, asset)) => {
            let temp = crate::io::temp_dir();
            let made = match crate::builtins::files::private_folder(&temp) {
                Ok(made) => tmp.insert(made),
                Err(e) => return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", temp.display())),
            };
            match download_program(asset, program, made) {
                Ok(p) => p,
                Err(msg) => {
                    clean(&tmp);
                    return fail(msg);
                }
            }
        }
    };
    // A rythme older than `rythme build` would read the arguments of the
    // program as its commands: the marker it looks for is in its code.
    let marker = if target == WASM { wasm::MARKER } else { MAGIC };
    if system.is_some() && !std::fs::read(&base).is_ok_and(|b| b.windows(marker.len()).any(|w| w == marker)) {
        clean(&tmp);
        let version = crate::VERSION;
        return fail(t!(
            "the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built",
            "le rythme {version} de {target} ne sait pas lancer les programmes faits par `rythme build` (il est plus ancien qu'eux) ; rien n'a été construit"
        ));
    }
    let written = write_program(&base, &payload.encode(), &output, target == WASM);
    clean(&tmp);
    if let Err(e) = written {
        let dir = output.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
        return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", dir.display()));
    }
    built(payload.files.len())
}

/// The files of the program, loaded by `driver`, and the table of their `use`s.
fn gather(driver: &Driver, main: &Path) -> Result<Payload, String> {
    let canon = |p: &Path| p.real().unwrap_or_else(|_| p.to_path_buf());
    let main = canon(main);
    let folder = main.parent().map(Path::to_path_buf).unwrap_or_default();
    // The files of the project (or of the folder of the program) keep their place.
    let root = crate::project::find_root(&folder).map(|r| canon(&r)).unwrap_or(folder);
    let files = driver.loaded_files();
    let names = names(&files, &root);
    let mut payload = Payload { main: names[&main].clone(), ..Payload::default() };
    for f in &files {
        let src = std::fs::read_to_string(f).map_err(|e| {
            let shown = f.display();
            t!("cannot read the file `{shown}`: {e}", "impossible de lire le fichier `{shown}` : {e}")
        })?;
        payload.files.push((names[f].clone(), src));
    }
    let mut seen = HashSet::new();
    for (from, written, to) in driver.used.iter().flatten() {
        let (Some(from), Some(to)) = (names.get(from), names.get(to)) else { continue };
        let dir = from.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        if seen.insert((dir.clone(), written.clone())) {
            payload.uses.push((dir, written.clone(), to.clone()));
        }
    }
    Ok(payload)
}

/// A part of a path that every system accepts as a name.
fn plain_part(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect();
    if s.is_empty() || s == "." || s == ".." {
        "_".to_string()
    } else {
        s
    }
}

fn slashed(rel: &Path) -> String {
    rel.components().map(|c| plain_part(&c.as_os_str().to_string_lossy())).collect::<Vec<_>>().join("/")
}

/// The path of each file in the payload: below `root` as it is, and the
/// other files (packages, folders around) in `deps/`, by package.
fn names(files: &[PathBuf], root: &Path) -> HashMap<PathBuf, String> {
    let mut names = HashMap::new();
    let mut taken = HashSet::new();
    let mut outside = Vec::new();
    for f in files {
        match f.strip_prefix(root) {
            Ok(rel) if rel.components().count() > 0 => {
                let name = slashed(rel);
                taken.insert(name.clone());
                names.insert(f.clone(), name);
            }
            _ => outside.push(f),
        }
    }
    let mut groups: HashMap<PathBuf, String> = HashMap::new();
    for f in outside {
        let folder = f.parent().map(Path::to_path_buf).unwrap_or_default();
        let group = crate::project::find_root(&folder).unwrap_or(folder);
        let rel = f.strip_prefix(&group).map(slashed).unwrap_or_else(|_| plain_part(&f.file_name().unwrap_or_default().to_string_lossy()));
        let n = groups.len();
        let prefix = groups.entry(group.clone()).or_insert_with(|| {
            let label = plain_part(&group.file_name().unwrap_or_default().to_string_lossy());
            let mut prefix = format!("deps/{label}");
            let mut i = n + 1;
            while taken.iter().any(|t| t.starts_with(&format!("{prefix}/"))) {
                i += 1;
                prefix = format!("deps/{label}-{i}");
            }
            prefix
        });
        let mut name = format!("{prefix}/{rel}");
        let mut i = 1;
        while taken.contains(&name) {
            i += 1;
            name = format!("{prefix}-{i}/{rel}");
        }
        taken.insert(name.clone());
        names.insert(f.clone(), name);
    }
    names
}

/// Writes `base`, then the payload and its trailer, to `output` (written
/// aside, then renamed: replacing a program that runs works); inside `base` for WebAssembly.
fn write_program(base: &Path, payload: &[u8], output: &Path, wasm: bool) -> std::io::Result<()> {
    let dir = output.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    // (A name that someone else can guess could already be there, as a link.)
    let aside = crate::builtins::files::private_folder(dir)?;
    let staged = aside.join("program");
    let written = (|| {
        if wasm {
            let made = wasm::with_program(&std::fs::read(base)?, payload);
            std::fs::write(&staged, made.ok_or(std::io::ErrorKind::InvalidData)?)?;
        } else {
            std::fs::copy(base, &staged)?;
            let mut f = std::fs::OpenOptions::new().append(true).open(&staged)?;
            f.write_all(payload)?;
            f.write_all(&trailer(payload.len()))?;
            f.flush()?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
        }
        std::fs::rename(&staged, output)
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&staged);
    }
    let _ = std::fs::remove_dir(&aside);
    written
}

/// Signs a program for macOS again (ad hoc), when `codesign` is there.
fn sign(output: &Path) {
    let shown = output.display();
    match Command::new("codesign").args(["--force", "-s", "-"]).arg(output).output() {
        Ok(o) if o.status.success() => {}
        Ok(o) => {
            let said = String::from_utf8_lossy(&o.stderr).trim().to_string();
            err_line(&t!(
                "warning: `codesign --force -s - {shown}` failed: {said}",
                "attention : `codesign --force -s - {shown}` a échoué : {said}"
            ));
        }
        Err(_) => err_line(&t!(
            "On the Mac, if macOS refuses to start it, sign it again there: codesign --force -s - {shown}",
            "Sur le Mac, si macOS refuse de le lancer, signez-le à nouveau là-bas : codesign --force -s - {shown}"
        )),
    }
}

/// Downloads the archive `asset` of the releases of this version, checks its
/// SHA-256 checksum and extracts it in a folder of `tmp`: the path of its
/// program `name` there.
pub(crate) fn download_program(asset: &str, name: &str, tmp: &Path) -> Result<PathBuf, String> {
    let version = format!("v{}", crate::VERSION);
    let base = std::env::var("RYTHME_DOWNLOAD_URL").ok().filter(|b| !b.is_empty()).unwrap_or_else(|| RELEASES.to_string());
    let url = format!("{}/{version}", base.trim_end_matches('/'));
    err_line(&t!("Downloading {asset} ({version})...", "Téléchargement de {asset} ({version})..."));
    let archive = tmp.join(asset);
    let sums = tmp.join("SHA256SUMS");
    for (file, to) in [(asset, &archive), ("SHA256SUMS", &sums)] {
        let from = format!("{url}/{file}");
        crate::tools::download(&from, to).map_err(|e| t!("could not download {from}: {e}", "impossible de télécharger {from} : {e}"))?;
    }
    let listed = std::fs::read_to_string(&sums).unwrap_or_default();
    let Some(expected) = crate::tools::listed_sum(&listed, asset) else {
        return Err(t!("{asset} is not listed in SHA256SUMS", "{asset} n'est pas dans SHA256SUMS"));
    };
    let actual = crate::sha256::hex(&std::fs::read(&archive).unwrap_or_default());
    if actual != expected {
        return Err(t!(
            "the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was built",
            "la somme SHA-256 de {asset} est fausse (attendue {expected}, obtenue {actual}) ; rien n'a été construit"
        ));
    }
    err_line(&t!("Checksum verified (SHA-256).", "Somme de contrôle vérifiée (SHA-256)."));
    let out = tmp.join("out");
    let _ = std::fs::create_dir_all(&out);
    let program = out.join(name);
    let zip = asset.ends_with(".zip");
    let tar = Command::new("tar").arg(if zip { "-xf" } else { "-xzf" }).arg(&archive).arg("-C").arg(&out).output();
    let mut said = match tar {
        Ok(o) if o.status.success() && program.is_file() => return Ok(program),
        Ok(o) => String::from_utf8_lossy(&o.stderr).trim().to_string(),
        Err(e) => e.to_string(),
    };
    // GNU tar does not open zip archives: `unzip` does.
    if zip {
        match Command::new("unzip").arg("-o").arg("-q").arg(&archive).arg("-d").arg(&out).output() {
            Ok(o) if o.status.success() && program.is_file() => return Ok(program),
            Ok(o) => said = String::from_utf8_lossy(&o.stderr).trim().to_string(),
            Err(_) => {}
        }
    }
    if said.is_empty() {
        said = t!("it does not contain {name}", "il ne contient pas {name}");
    }
    let e = said;
    Err(t!("could not extract {asset}: {e}", "impossible d'extraire {asset} : {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_payload_is_read_back_as_it_was_written() {
        let p = Payload {
            main: "app.ry".into(),
            files: vec![("app.ry".into(), "use lib\nprint(lib.x)\n".into()), ("lib.ry".into(), "x = \"é 2\"\n".into())],
            uses: vec![("".into(), "lib".into(), "lib.ry".into())],
        };
        let bytes = p.encode();
        assert_eq!(Payload::decode(&bytes), Some(p.clone()));
        let mut exe = b"\x7fELF...".to_vec();
        exe.extend_from_slice(&bytes);
        exe.extend_from_slice(&trailer(bytes.len()));
        assert_eq!(payload_of(&exe), Some(bytes.as_slice()));
        assert_eq!(payload_of(b"no trailer here, only a program"), None);
        // Damaged, or naming a file outside of its folder: refused.
        assert_eq!(Payload::decode(&bytes[..bytes.len() - 3]), None);
        let outside = Payload { uses: vec![("".into(), "x".into(), "../x.ry".into())], ..p };
        assert_eq!(Payload::decode(&outside.encode()), None);
    }

    #[test]
    fn files_outside_of_the_root_go_to_deps() {
        let root = Path::new("/p/app");
        let files = [PathBuf::from("/p/app/src/main.ry"), PathBuf::from("/p/lib/util.ry"), PathBuf::from("/p/app/a?b.ry")];
        let names = names(&files, root);
        assert_eq!(names[&files[0]], "src/main.ry");
        assert_eq!(names[&files[1]], "deps/lib/util.ry");
        assert_eq!(names[&files[2]], "a_b.ry");
    }
}
