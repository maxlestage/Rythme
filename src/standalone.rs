//! `rythme build`: one program to give away, which runs on a computer
//! without Rythme. The executable is a copy of `rythme` itself (or, with
//! `--for`, of the ready-made `rythme` of another system, downloaded from
//! the releases of Cloudflare R2 that the installers use), followed by the
//! program: every Rythme file it uses, then a fixed trailer.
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
//! [`run`] writes the files in a cache folder named by the SHA-256 of the
//! payload (once), then runs the program as `rythme run` would, with every
//! argument for `args()`. A `use` is then found in the table of the
//! payload ([`resolve`]): the packages of a project need neither their
//! `rythme.toml` nor `RYTHME_HOME` there.
//!
//! As for `rythme install facile`, the downloads are made by `curl` and the
//! archives opened by `tar` (`unzip` when `tar` cannot open a zip).

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use crate::driver::Driver;
use crate::interp::Mode;
use crate::io::err_line;

/// The marker at the very end of a built program.
pub const MAGIC: &[u8; 16] = b"%RYTHME-PROGRAM%";
/// The marker as bytes of the executable: read through `black_box`, it is
/// kept whole there, which tells `--for` that a downloaded rythme knows
/// built programs.
static MARKER: [u8; 16] = *MAGIC;
/// The trailer: the length of the payload (8 bytes) and the marker.
pub const TRAILER: usize = 24;
/// The first line of the payload, with the version of its format.
const HEADER: &str = "rythme-program 1\n";

/// Where the versions of Rythme are, as for `install.sh`: `<base>/v1.1.0/`.
/// `RYTHME_DOWNLOAD_URL` replaces it (a mirror, or the tests).
pub const RELEASES: &str = "https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases";

/// The systems of `--for`, with the archive of the release for each.
pub const SYSTEMS: &[(&str, &str)] = &[
    ("linux-x86_64", "rythme-linux-x86_64.tar.gz"),
    ("linux-arm64", "rythme-linux-arm64.tar.gz"),
    ("macos-arm64", "rythme-macos-arm64.tar.gz"),
    ("macos-x86_64", "rythme-macos-x86_64.tar.gz"),
    ("windows-x86_64", "rythme-windows-x86_64.zip"),
];

/// The name of this computer's system, as `--for` writes it.
pub fn host_system() -> String {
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

/// The files of the running built program: where they were written, and the
/// table of its `use`s.
struct Embedded {
    root: PathBuf,
    uses: HashMap<(String, String), String>,
}

static EMBEDDED: OnceLock<Embedded> = OnceLock::new();

/// A path below `root`, written with `/` (`""` for `root` itself).
fn below(path: &Path, root: &Path) -> Option<String> {
    let rel = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    Some(parts.join("/"))
}

/// In a built program, the file named by `use written` in the folder `base`.
pub fn resolve(written: &str, base: &Path) -> Option<PathBuf> {
    let e = EMBEDDED.get()?;
    let dir = below(base, &e.root)?;
    e.uses.get(&(dir, written.to_string())).map(|to| e.root.join(to))
}

/// A path as messages show it: in a built program, without the cache folder.
pub fn shown(path: &Path) -> String {
    match EMBEDDED.get().and_then(|e| below(path, &e.root)) {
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
    let root = match extract(&program, payload) {
        Ok(root) => root,
        Err(msg) => {
            err_line(&msg);
            return 1;
        }
    };
    let uses = program.uses.iter().map(|(dir, written, to)| ((dir.clone(), written.clone()), to.clone())).collect();
    let _ = EMBEDDED.set(Embedded { root: root.clone(), uses });
    let mut driver = Driver::new();
    // Its warnings were shown when it was built: they are for its author.
    driver.hide_warnings = true;
    driver.interp.script_args = args;
    let Some(module) = driver.load_file(&root.join(&program.main)) else { return 1 };
    if driver.execute(&module, Mode::Run).is_err() {
        return 1;
    }
    0
}

/// The folders where built programs write their files: the cache folder of
/// the user, then the temporary folder.
fn cache_folders() -> Vec<PathBuf> {
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from).filter(|p| p.is_absolute());
    let user = if cfg!(windows) {
        var("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library").join("Caches"))
    } else {
        var("XDG_CACHE_HOME").or_else(|| var("HOME").map(|h| h.join(".cache")))
    };
    let mut out: Vec<PathBuf> = user.into_iter().map(|u| u.join("rythme").join("programs")).collect();
    out.push(std::env::temp_dir().join("rythme-programs"));
    out
}

/// Does `dir` hold exactly the files of the program?
fn holds(dir: &Path, p: &Payload) -> bool {
    p.files.iter().all(|(path, src)| std::fs::read(dir.join(path)).is_ok_and(|b| b == src.as_bytes()))
}

fn write_files(dir: &Path, p: &Payload) -> std::io::Result<()> {
    for (path, src) in &p.files {
        let file = dir.join(path);
        if let Some(parent) = file.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(file, src)?;
    }
    Ok(())
}

/// Writes the files of the program in a folder named by the SHA-256 of the
/// payload, unless they are there already: that folder.
fn extract(p: &Payload, payload: &[u8]) -> Result<PathBuf, String> {
    let key = crate::sha256::hex(payload);
    let mut failure = None;
    for base in cache_folders() {
        let dir = base.join(&key);
        if holds(&dir, p) {
            return Ok(dir);
        }
        // Written aside, then renamed: a program started twice at once never
        // reads half-written files.
        let fresh = base.join(format!("{key}-{}", std::process::id()));
        let _ = crate::project::remove_all(&fresh);
        if let Err(e) = write_files(&fresh, p) {
            let _ = crate::project::remove_all(&fresh);
            failure = Some((base, e));
            continue;
        }
        if std::fs::rename(&fresh, &dir).is_ok() {
            return Ok(dir);
        }
        // Another copy was quicker, or the folder holds something else.
        if holds(&dir, p) {
            let _ = crate::project::remove_all(&fresh);
            return Ok(dir);
        }
        if crate::project::remove_all(&dir).is_ok() && std::fs::rename(&fresh, &dir).is_ok() {
            return Ok(dir);
        }
        return Ok(fresh);
    }
    let (base, e) = failure.unwrap_or_else(|| (std::env::temp_dir(), std::io::Error::other("?")));
    let shown = base.display();
    Err(t!("cannot write the files of the program in `{shown}`: {e}", "impossible d'écrire les fichiers du programme dans `{shown}` : {e}"))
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

/// `rythme build [FILE.ry] [-o OUTPUT] [--for SYSTEM]`.
pub fn command(args: &[String]) -> i32 {
    let mut file: Option<String> = None;
    let mut output: Option<PathBuf> = None;
    let mut system: Option<(&str, &str)> = None;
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
            _ if a.starts_with('-') && a.len() > 1 => {
                return usage(t!(
                    "unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--for SYSTEM]`",
                    "option inconnue `{a}` : `rythme build FICHIER.ry [-o SORTIE] [--for SYSTÈME]`"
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
    build(&file, project_name, output, system)
}

fn build(file: &str, project_name: Option<String>, output: Option<PathBuf>, system: Option<(&str, &str)>) -> i32 {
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
        PathBuf::from(if windows { format!("{stem}.exe") } else { stem })
    });
    let out_shown = output.display().to_string();
    if output.is_dir() {
        return fail(t!(
            "`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`",
            "`{out_shown}` est un dossier : donnez le nom du programme à écrire, comme `-o {out_shown}/programme`"
        ));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string());
    let same = |a: &Path, b: &Path| a.canonicalize().ok().is_some_and(|a| b.canonicalize().is_ok_and(|b| a == b));
    if same(&output, &path) || exe.as_ref().is_ok_and(|exe| same(&output, exe)) {
        return fail(t!(
            "the program cannot be written over `{out_shown}`: choose another name with `-o`",
            "le programme ne peut pas remplacer `{out_shown}` : choisissez un autre nom avec `-o`"
        ));
    }
    // The executable to copy: this one, or the one of the system asked for.
    let tmp = std::env::temp_dir().join(format!("rythme-build-{}", std::process::id()));
    let base = match system {
        None => match exe {
            Ok(exe) => exe,
            Err(e) => {
                return fail(t!("cannot find the program rythme itself: {e}", "impossible de trouver le programme rythme lui-même : {e}"))
            }
        },
        Some((_, asset)) => {
            let _ = crate::project::remove_all(&tmp);
            if let Err(e) = std::fs::create_dir_all(&tmp) {
                return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", tmp.display()));
            }
            match download_rythme(asset, windows, &tmp) {
                Ok(p) => p,
                Err(msg) => {
                    let _ = crate::project::remove_all(&tmp);
                    return fail(msg);
                }
            }
        }
    };
    // A rythme older than `rythme build` would read the arguments of the
    // program as its commands: the marker it looks for is in its code.
    if system.is_some() && !std::fs::read(&base).is_ok_and(|b| b.windows(MAGIC.len()).any(|w| w == MAGIC)) {
        let _ = crate::project::remove_all(&tmp);
        let version = crate::VERSION;
        return fail(t!(
            "the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built",
            "le rythme {version} de {target} ne sait pas lancer les programmes faits par `rythme build` (il est plus ancien qu'eux) ; rien n'a été construit"
        ));
    }
    let written = write_program(&base, &payload.encode(), &output);
    let _ = crate::project::remove_all(&tmp);
    if let Err(e) = written {
        let dir = output.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
        return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", dir.display()));
    }
    if target.starts_with("macos") {
        sign(&output);
    }
    let count = payload.files.len();
    let size = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0) as f64 / 1_000_000.0;
    let size = format!("{size:.1}");
    let start = if output.components().count() > 1 || output.is_absolute() {
        out_shown.clone()
    } else if windows {
        format!(".\\{out_shown}")
    } else {
        format!("./{out_shown}")
    };
    crate::io::out(&t!(
        "Built {out_shown} for {target}: {count} Rythme file(s), {size} MB.\nIt runs without Rythme: {start}\n",
        "{out_shown} est construit pour {target} : {count} fichier(s) Rythme, {size} Mo.\nIl se lance sans Rythme : {start}\n"
    ));
    0
}

/// The files of the program, loaded by `driver`, and the table of their `use`s.
fn gather(driver: &Driver, main: &Path) -> Result<Payload, String> {
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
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
/// aside, then renamed: replacing a program that runs works).
fn write_program(base: &Path, payload: &[u8], output: &Path) -> std::io::Result<()> {
    let dir = output.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = output.file_name().unwrap_or_default().to_string_lossy();
    let staged = dir.join(format!(".{name}.new"));
    let written = (|| {
        std::fs::create_dir_all(dir)?;
        std::fs::copy(base, &staged)?;
        let mut f = std::fs::OpenOptions::new().append(true).open(&staged)?;
        f.write_all(payload)?;
        f.write_all(&trailer(payload.len()))?;
        f.flush()?;
        drop(f);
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

/// Downloads the `rythme` of this version for another system, checks its
/// SHA-256 checksum and extracts it in `tmp`: the path of the program.
fn download_rythme(asset: &str, windows: bool, tmp: &Path) -> Result<PathBuf, String> {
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
    let program = out.join(if windows { "rythme.exe" } else { "rythme" });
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
        let name = program.file_name().unwrap_or_default().to_string_lossy().into_owned();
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
        let files = [PathBuf::from("/p/app/src/main.ry"), PathBuf::from("/p/lib/util.ry"), PathBuf::from("/p/app/a:b.ry")];
        let names = names(&files, root);
        assert_eq!(names[&files[0]], "src/main.ry");
        assert_eq!(names[&files[1]], "deps/lib/util.ry");
        assert_eq!(names[&files[2]], "a_b.ry");
    }
}
