//! The archive of a version: a `.tar.gz` made by `tar -czf`, with `rythme.toml` at its
//! root and the `.ry` files of the package.
//!
//! It is read in memory, never extracted to disk, and nothing in it is ever run: gzip and
//! tar are parsed here, each entry must be a regular file (or a folder) with a safe
//! relative path, and `rythme.toml` is read by Rythme's own reader
//! (`rythme::manifest::load`), so that the registry accepts exactly the packages that
//! Rythme reads. Then the rules of `rythme publish` for the package index: a version of
//! semantic versioning, a description, a license, keywords, no dependency from a folder.

use std::collections::BTreeSet;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use rythme::manifest::Source;
use rythme::semver::Version;

/// The largest archive accepted: 10 MB.
pub const MAX_ARCHIVE: usize = 10 * 1024 * 1024;
/// The most bytes the archive may unpack to (a gzip bomb stops there).
const MAX_UNPACKED: u64 = 64 * 1024 * 1024;
/// The most entries in an archive.
const MAX_ENTRIES: usize = 5_000;
/// The longest path of an entry.
const MAX_PATH: usize = 512;
/// The largest `rythme.toml`.
const MAX_MANIFEST: usize = 64 * 1024;
/// The largest `README.md` kept for the page of the package.
const MAX_README: usize = 512 * 1024;
/// The longest name of a package (as in the package index of Rythme).
pub const MAX_NAME: usize = 64;
/// The longest version.
pub const MAX_VERSION: usize = 64;

/// Why an archive is refused: an HTTP status, a stable code for programs, a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

impl Refusal {
    pub fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Refusal { status, code, message: message.into() }
    }
}

/// What a valid archive holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub name: String,
    pub version: String,
    pub description: String,
    pub license: String,
    pub repository: Option<String>,
    pub keywords: Vec<String>,
    pub authors: Vec<String>,
    /// The text of `rythme.toml`.
    pub manifest: String,
    /// The text of `README.md` at the root, when there is one (and it is UTF-8 text of
    /// a reasonable size).
    pub readme: Option<String>,
    /// The paths of the files, sorted.
    pub files: Vec<String>,
    /// `sha256:` and the 64 hexadecimal digits of the archive.
    pub checksum: String,
    pub size: u64,
}

/// Is `name` the name of a package, as Rythme accepts it (`use name/file`)?
pub fn is_name(name: &str) -> bool {
    name.len() <= MAX_NAME && rythme::manifest::is_package_name(name)
}

/// Is `version` a version of semantic versioning, as Rythme reads it?
pub fn is_version(version: &str) -> bool {
    version.len() <= MAX_VERSION && Version::parse(version).is_some()
}

/// `sha256:` and the SHA-256 of `bytes`.
pub fn checksum(bytes: &[u8]) -> String {
    format!("sha256:{}", rythme::sha256::hex(bytes))
}

/// Checks the archive sent for `name` `version` (already checked as a name and a
/// version). CPU work: run it on a blocking thread.
pub fn check(bytes: &[u8], name: &str, version: &str) -> Result<Checked, Refusal> {
    if bytes.len() > MAX_ARCHIVE {
        return Err(too_big());
    }
    if bytes.len() < 2 || bytes[..2] != [0x1f, 0x8b] {
        return Err(Refusal::new(400, "not_gzip", "the body is not a gzip file: send the .tar.gz made by `tar -czf`"));
    }
    let entries = read_entries(bytes)?;
    let paths: BTreeSet<&str> = entries.iter().map(|(p, _)| p.as_str()).collect();
    let Some((_, manifest)) = entries.iter().find(|(p, _)| p == "rythme.toml") else {
        let nested = paths
            .iter()
            .find(|p| p.ends_with("/rythme.toml"))
            .map(|p| format!(" (found `{p}`: make the archive from inside the folder of the package, `tar -czf ../{name}-{version}.tar.gz -C FOLDER .`)"))
            .unwrap_or_default();
        return Err(Refusal::new(422, "no_manifest", format!("the archive has no `rythme.toml` at its root{nested}")));
    };
    if manifest.len() > MAX_MANIFEST {
        return Err(Refusal::new(422, "manifest", "`rythme.toml` is too large"));
    }
    let manifest = String::from_utf8(manifest.clone()).map_err(|_| Refusal::new(422, "manifest", "`rythme.toml` is not UTF-8 text"))?;
    if !paths.iter().any(|p| p.ends_with(".ry")) {
        return Err(Refusal::new(422, "no_code", "the archive has no `.ry` file: a package is Rythme code"));
    }
    let m = read_manifest(&manifest)?;
    if m.name != name {
        return Err(Refusal::new(
            422,
            "name_mismatch",
            format!("`rythme.toml` says `name = \"{}\"`, but the address is for `{name}`", m.name),
        ));
    }
    if m.version != version {
        return Err(Refusal::new(
            422,
            "version_mismatch",
            format!("`rythme.toml` says `version = \"{}\"`, but the address is for {version}", m.version),
        ));
    }
    let readme = entries
        .iter()
        .find(|(p, _)| p.eq_ignore_ascii_case("readme.md"))
        .filter(|(_, b)| b.len() <= MAX_README)
        .and_then(|(_, b)| String::from_utf8(b.clone()).ok());
    Ok(Checked {
        name: m.name,
        version: m.version,
        description: m.description,
        license: m.license,
        repository: m.repository,
        keywords: m.keywords,
        authors: m.authors,
        manifest,
        readme,
        files: paths.iter().map(|p| (*p).to_owned()).collect(),
        checksum: checksum(bytes),
        size: bytes.len() as u64,
    })
}

fn too_big() -> Refusal {
    Refusal::new(413, "too_big", format!("the archive is larger than {} MB", MAX_ARCHIVE / (1024 * 1024)))
}

/// The path of an entry, cleaned: `./src/main.ry` → `src/main.ry`; `None` for the
/// root itself (`./`). Refused: absolute paths, `..`, backslashes, drive letters,
/// control characters, paths that are not UTF-8.
pub fn clean_path(raw: &[u8]) -> Result<Option<String>, String> {
    let shown = String::from_utf8_lossy(raw).into_owned();
    let text = std::str::from_utf8(raw).map_err(|_| format!("`{shown}`: not UTF-8"))?;
    if text.len() > MAX_PATH {
        return Err(format!("`{shown}`: the path is too long"));
    }
    if text.starts_with('/') {
        return Err(format!("`{shown}`: an absolute path"));
    }
    if text.chars().any(|c| c.is_control() || c == '\\' || c == ':') {
        return Err(format!("`{}`: a path with a backslash, a `:` or a control character", shown.escape_debug()));
    }
    let mut parts = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => return Err(format!("`{shown}`: a path that goes up with `..`")),
            part => parts.push(part),
        }
    }
    Ok((!parts.is_empty()).then(|| parts.join("/")))
}

/// The regular files of the archive: (path, content).
fn read_entries(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, Refusal> {
    let bad = |what: String| Refusal::new(400, "bad_archive", what);
    let unsafe_entry = |what: String| Refusal::new(400, "unsafe_entry", what);
    let gzip = flate2::read::GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(gzip.take(MAX_UNPACKED + 1));
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut unpacked: u64 = 0;
    let entries = archive.entries().map_err(|e| bad(format!("not a tar archive: {e}")))?;
    for (count, entry) in entries.enumerate() {
        let mut entry = entry.map_err(|e| bad(format!("not a valid .tar.gz: {e}")))?;
        if count >= MAX_ENTRIES {
            return Err(bad(format!("more than {MAX_ENTRIES} entries")));
        }
        let kind = entry.header().entry_type();
        let raw = entry.path_bytes().into_owned();
        let shown = String::from_utf8_lossy(&raw).into_owned();
        if kind.is_pax_global_extensions() || kind.is_pax_local_extensions() {
            continue;
        }
        if kind.is_symlink() || kind.is_hard_link() {
            return Err(unsafe_entry(format!("`{shown}` is a link: only regular files are accepted")));
        }
        let path = clean_path(&raw).map_err(unsafe_entry)?;
        if kind.is_dir() {
            continue;
        }
        if !(kind.is_file() || kind.is_contiguous()) {
            return Err(unsafe_entry(format!("`{shown}` is not a regular file (a device, a pipe or another special entry)")));
        }
        let Some(path) = path else {
            return Err(unsafe_entry(format!("`{shown}` is not a file name")));
        };
        if !seen.insert(path.clone()) {
            return Err(unsafe_entry(format!("`{path}` is in the archive twice")));
        }
        let size = entry.header().size().unwrap_or(0);
        unpacked = unpacked.saturating_add(size);
        if unpacked > MAX_UNPACKED {
            return Err(too_big_unpacked());
        }
        let mut content = Vec::with_capacity(usize::try_from(size.min(1 << 20)).unwrap_or(0));
        entry.read_to_end(&mut content).map_err(|e| bad(format!("`{path}` cannot be read: {e}")))?;
        files.push((path, content));
    }
    // The rest of the gzip stream, so that a truncated or corrupt file (its CRC) is
    // noticed.
    let mut rest = archive.into_inner();
    io::copy(&mut rest, &mut io::sink()).map_err(|e| bad(format!("not a valid gzip file: {e}")))?;
    if rest.limit() == 0 {
        return Err(too_big_unpacked());
    }
    Ok(files)
}

fn too_big_unpacked() -> Refusal {
    Refusal::new(413, "too_big", format!("the archive unpacks to more than {} MB", MAX_UNPACKED / (1024 * 1024)))
}

/// What the registry needs from `rythme.toml`.
struct Meta {
    name: String,
    version: String,
    description: String,
    license: String,
    repository: Option<String>,
    keywords: Vec<String>,
    authors: Vec<String>,
}

/// A private folder of this process, where `rythme.toml` is written for Rythme's reader
/// (which reads a folder). One at a time.
fn manifest_dir() -> Result<&'static Path, Refusal> {
    static DIR: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    let dir = DIR.get_or_init(|| {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
        let mut random = [0u8; 8];
        let _ = getrandom::fill(&mut random);
        let suffix: String = random.iter().map(|b| format!("{b:02x}")).collect();
        let dir = std::env::temp_dir().join(format!("rythme-registry-{}-{nanos}-{suffix}", std::process::id()));
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(&dir).map(|()| dir).map_err(|e| e.to_string())
    });
    match dir {
        Ok(dir) => Ok(dir.as_path()),
        Err(e) => Err(Refusal::new(500, "internal", format!("no folder to read rythme.toml: {e}"))),
    }
}

/// The message of a diagnostic of Rythme, with its helps, and `rythme.toml` instead of
/// the private folder.
fn describe(d: &rythme::diagnostic::Diagnostic, dir: &Path) -> String {
    let mut text = d.message.clone();
    for help in &d.helps {
        text.push_str(&format!(" (help: {help})"));
    }
    let file = dir.join("rythme.toml").display().to_string();
    text.replace(&file, "rythme.toml").replace(&dir.display().to_string(), ".")
}

/// Reads `rythme.toml` as Rythme does, then checks what `rythme publish` checks.
fn read_manifest(text: &str) -> Result<Meta, Refusal> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let invalid = |message: String| Refusal::new(422, "manifest", message);
    let dir = manifest_dir()?;
    let m = {
        let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
        std::fs::write(dir.join("rythme.toml"), text)
            .map_err(|e| Refusal::new(500, "internal", format!("cannot write rythme.toml: {e}")))?;
        rythme::manifest::load(dir).map_err(|d| invalid(format!("rythme.toml: {}", describe(&d, dir))))?
    };
    if m.name.len() > MAX_NAME {
        return Err(invalid(format!("the name is too long: {MAX_NAME} characters at most")));
    }
    if Version::parse(&m.version).is_none() || m.version.len() > MAX_VERSION {
        return Err(invalid(format!(
            "`{}` is not a version of semantic versioning: like `version = \"1.2.0\"`, without zeros at the start of a number",
            m.version
        )));
    }
    let description = m.description.clone().unwrap_or_default();
    if description.is_empty() {
        return Err(invalid("rythme.toml has no `description`: add `description = \"What it is for, in one sentence\"`".into()));
    }
    if description.chars().count() > 200 || description.contains('\n') {
        return Err(invalid("the `description` is too long: one sentence, at most 200 characters".into()));
    }
    let license = m.license.clone().unwrap_or_default();
    if license.is_empty() {
        return Err(invalid("rythme.toml has no `license`: add `license = \"MIT\"` (or the license of the package)".into()));
    }
    for k in &m.keywords {
        if k.is_empty() || k.chars().count() > 24 || !k.chars().all(|c| c.is_lowercase() || c.is_numeric() || c == '-') {
            return Err(invalid(format!("`{k}` is not a keyword: a word in lower case, at most 24 characters")));
        }
    }
    if m.keywords.len() > 5 {
        return Err(invalid("at most 5 keywords".into()));
    }
    if m.authors.len() > 20 || m.authors.iter().any(|a| a.chars().count() > 200) {
        return Err(invalid("too many authors, or an author too long".into()));
    }
    for dep in &m.deps {
        if let Source::Path(p) = &dep.source {
            return Err(invalid(format!(
                "a published package cannot use a folder of this computer: `{}` comes from `{p}`; publish it too, then write `{} = {{ version = \"^...\" }}`",
                dep.name, dep.name
            )));
        }
    }
    Ok(Meta { name: m.name, version: m.version, description, license, repository: m.repository, keywords: m.keywords, authors: m.authors })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_cleaned_or_refused() {
        assert_eq!(clean_path(b"./src/main.ry"), Ok(Some("src/main.ry".into())));
        assert_eq!(clean_path(b"rythme.toml"), Ok(Some("rythme.toml".into())));
        assert_eq!(clean_path(b"./"), Ok(None));
        assert_eq!(clean_path(b"src//a.ry"), Ok(Some("src/a.ry".into())));
        for bad in [&b"../evil.ry"[..], b"src/../../evil", b"/etc/passwd", b"C:/x.ry", b"src\\..\\x", b"a\nb", b"\xff.ry"] {
            assert!(clean_path(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn names_and_versions_follow_rythme() {
        assert!(is_name("mathlib") && is_name("my_lib2") && is_name("_x"));
        for bad in ["MathLib", "my-lib", "2d", "", "a/b", "..", "type", "match"] {
            assert!(!is_name(bad), "{bad}");
        }
        assert!(is_version("1.2.0") && is_version("1.0.0-beta.2") && is_version("1.0.0+linux"));
        for bad in ["1.2", "01.2.0", "1.2.0-", "v1.2.0", ""] {
            assert!(!is_version(bad), "{bad}");
        }
    }
}
