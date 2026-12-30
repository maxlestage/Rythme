//! The registry of packages: the server that keeps the packages of Rythme
//! (its code is in `registry/` of this repository), and where `rythme
//! search`, `info`, `add`, `install`, `update`, `publish` and `yank` go. There
//! is no public one for now: `rythme.toml` or the variable `RYTHME_REGISTRY`
//! chooses a registry, and without one these commands say what works instead
//! ([`none_chosen`]).
//!
//! It speaks the JSON API v1 of `registry/src/api.rs`: `GET
//! /api/v1/packages?q=WORDS`, `GET /api/v1/packages/NAME` (its versions, the
//! newest first, each with the `sha256:` checksum of its archive), `GET
//! /api/v1/packages/NAME/VERSION/archive` (the `.tar.gz`), `PUT
//! /api/v1/packages/NAME/VERSION` (publishes, with an API token) and `POST
//! .../yank` or `.../unyank`. As `http_get` does, the requests are made by
//! the program `curl`, given its address, headers and token on its standard
//! input (never on its command line), and archives are made and opened by
//! the program `tar`: Rythme keeps no dependency for HTTPS or archives.
//!
//! What comes from the registry is not trusted: names are checked before
//! they become paths, an archive must have the checksum that the registry
//! (or `rythme.lock`) gives, its entries are listed before it is opened and
//! must be plain files and folders below its own folder, and nothing of a
//! package runs when it is installed. The registry is reached with https
//! only (http only on this computer, 127.0.0.1 or localhost, for tests).
//!
//! The git index of `index.rs` stays for the projects that choose one
//! (`index = "..."` in `rythme.toml`, or the variable `RYTHME_INDEX`).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::diagnostic::Diagnostic;
use crate::index::{self, clean, Entry, Index, Release};
use crate::manifest::{self, Manifest, MANIFEST};
use crate::project;
use crate::semver::Version;
use crate::signing;

// The playground has no language server, and never reaches a registry: the
// same small JSON reader, compiled here, keeps it building.
#[cfg(not(target_os = "unknown"))]
pub use crate::lsp::json::Json;
#[cfg(target_os = "unknown")]
#[path = "lsp/json.rs"]
#[allow(dead_code)]
mod json;
#[cfg(target_os = "unknown")]
pub use json::Json;

/// The largest archive the registry takes (and that Rythme downloads).
const MAX_ARCHIVE: usize = 10 * 1024 * 1024;
/// The most files in an archive.
const MAX_FILES: usize = 5_000;

/// Where the address of the registry comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Setting {
    /// `registry = "..."` in `rythme.toml`.
    Project,
    /// The variable `RYTHME_REGISTRY`.
    Variable,
    /// The `rythme.lock` of a project that chooses no registry.
    Lock,
}

pub struct Registry {
    /// The address, without `/` at the end.
    pub url: String,
    pub setting: Setting,
}

/// Where the packages of a project come from: the registry, or a package
/// index that the project or the variable `RYTHME_INDEX` chose.
pub enum Place {
    Registry(Registry),
    Index(Index),
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Does a project with these keys (or the variables) use a package index
/// instead of a registry? In this order: `registry` of `rythme.toml`,
/// `index` of `rythme.toml`, `RYTHME_REGISTRY`, `RYTHME_INDEX`.
pub fn uses_index(registry: Option<&str>, index: Option<&str>) -> bool {
    registry.is_none() && (index.is_some() || (variable("RYTHME_REGISTRY").is_none() && variable("RYTHME_INDEX").is_some()))
}

/// Is there no registry and no package index at all, neither in these keys of
/// `rythme.toml` nor in the variables?
pub fn is_none_chosen(registry: Option<&str>, index: Option<&str>) -> bool {
    registry.is_none() && index.is_none() && variable("RYTHME_REGISTRY").is_none() && variable("RYTHME_INDEX").is_none()
}

/// The message of a command that needs a registry when none is chosen: there
/// is no public one, and what works.
pub fn none_chosen() -> Box<Diagnostic> {
    error(t!("there is no public registry of packages for now", "il n'y a pas de registre public des paquets pour l'instant"))
        .note(t!(
            "neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry",
            "ni `rythme.toml` ni la variable RYTHME_REGISTRY ne choisit un registre"
        ))
        .help(t!(
            "without a registry, a package comes from git or from a folder, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}",
            "sans registre, un paquet vient de git ou d'un dossier, dans `rythme.toml` :\n[dependencies]\nmathlib = {{ git = \"https://github.com/quelqu-un/mathlib\", tag = \"v1.0.0\" }}\noutils = {{ path = \"../outils\" }}"
        ))
        .help(t!(
            "to use a registry, write `registry = \"https://packages.example.org\"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)",
            "pour utiliser un registre, écrivez `registry = \"https://packages.example.org\"` en haut de `rythme.toml`, avec son adresse, ou définissez la variable RYTHME_REGISTRY (voir `rythme help packages`)"
        ))
        .boxed()
}

/// The packages of a project (its `registry`, its `index` and its folder),
/// or of the variables. Nothing is downloaded.
pub fn place_for(registry: Option<&str>, index: Option<(&str, &Path)>) -> Result<Place, Box<Diagnostic>> {
    if uses_index(registry, index.map(|(i, _)| i)) {
        return Index::new(index).map(Place::Index);
    }
    Registry::chosen(registry).map(Place::Registry)
}

/// The packages of the project `m` (see [`place_for`]).
pub fn place(m: Option<&Manifest>) -> Result<Place, Box<Diagnostic>> {
    place_for(m.and_then(|m| m.registry.as_deref()), m.and_then(|m| m.index.as_deref().map(|i| (i, m.dir.as_path()))))
}

/// Is this the address of a registry: `https://host...`, or `http://` on
/// this computer? The message says why not.
pub fn check_url(url: &str) -> Result<(), String> {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    let rest = lower.strip_prefix("https://").or_else(|| lower.strip_prefix("http://"));
    let host = rest.map(|r| r.split(['/', '?', '#']).next().unwrap_or(""));
    let local = host.is_some_and(|h| {
        let name = if h.starts_with('[') {
            h.split(']').next().unwrap_or("").to_string() + "]"
        } else {
            h.split(':').next().unwrap_or("").to_string()
        };
        matches!(name.as_str(), "127.0.0.1" | "localhost" | "[::1]")
    });
    let fine = match host {
        Some(h) => !h.is_empty() && (lower.starts_with("https://") || local),
        None => false,
    };
    if !fine || u.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '"' | '\\' | '@' | '?' | '#')) {
        return Err(t!(
            "`{u}` is not the address of a registry: write `https://...` (`http://` only for this computer: 127.0.0.1 or localhost)",
            "`{u}` n'est pas l'adresse d'un registre : écrivez `https://...` (`http://` seulement pour cet ordinateur : 127.0.0.1 ou localhost)"
        ));
    }
    Ok(())
}

fn error(msg: String) -> Diagnostic {
    Diagnostic::error("E025", msg)
}

fn cannot_write(e: std::io::Error, p: &Path) -> Box<Diagnostic> {
    error(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", p.display())).boxed()
}

/// An answer of the registry.
pub struct Answer {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Option<Json> {
        Json::parse(&String::from_utf8_lossy(&self.body)).ok()
    }
}

/// A text written between quotes in a configuration file of curl.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A part of an address, with every byte but letters, digits and `-._~` written `%XX`.
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

/// A request to the registry, and how it went wrong.
enum Failure {
    NoCurl,
    Curl(String),
}

/// What a program that takes `input` on its standard input writes on its
/// standard output, or what it says when it fails (`None`: not found).
fn pipe(cmd: &mut Command, input: Vec<u8>) -> Result<Vec<u8>, Option<String>> {
    let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            None
        } else {
            Some(e.to_string())
        }
    })?;
    let mut stdin = child.stdin.take().ok_or_else(|| Some("stdin".to_string()))?;
    // Written by another thread: the program answers while it reads, and its answer could fill the pipe.
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let mut stderr = child.stderr.take();
    let reader = std::thread::spawn(move || {
        if let Some(e) = stderr.as_mut() {
            let _ = e.read_to_end(&mut err);
        }
        err
    });
    if let Some(mut o) = child.stdout.take() {
        let _ = o.read_to_end(&mut out);
    }
    let _ = writer.join();
    let err = reader.join().unwrap_or_default();
    let status = child.wait().map_err(|e| Some(e.to_string()))?;
    if status.success() {
        Ok(out)
    } else {
        Err(Some(String::from_utf8_lossy(&err).trim().trim_start_matches("curl: ").to_string()))
    }
}

/// The program `tar` with these arguments in `dir`, given `input`: what it writes.
fn tar(args: &[&str], input: Vec<u8>, dir: &Path) -> Result<Vec<u8>, Box<Diagnostic>> {
    let mut cmd = Command::new("tar");
    // No `._` files of macOS in the archives.
    cmd.args(args).current_dir(if dir.as_os_str().is_empty() { Path::new(".") } else { dir }).env("COPYFILE_DISABLE", "1");
    pipe(&mut cmd, input).map_err(|said| match said {
        None => error(t!("the program `tar` was not found", "le programme `tar` est introuvable"))
            .note(t!(
                "Rythme uses tar to make and open the archives of packages",
                "Rythme utilise tar pour faire et ouvrir les archives des paquets"
            ))
            .help(t!(
                "install it: it comes with Windows 10, macOS and Linux",
                "installez-le : il est fourni avec Windows 10, macOS et Linux"
            ))
            .boxed(),
        Some(said) => error(t!("tar failed: {said}", "tar a échoué : {said}")).boxed(),
    })
}

/// Is this path of an archive safe to write below a folder: relative, no
/// `..`, no `\`, no drive, no control character?
fn safe_path(p: &str) -> bool {
    !p.is_empty()
        && !p.starts_with('/')
        && !p.chars().any(|c| c.is_control() || c == '\\' || c == ':')
        && !p.split('/').any(|part| part == "..")
}

// ----- the registry -----------------------------------------------------------------

impl Registry {
    /// The registry of `rythme.toml` (`registry`), or of the variable
    /// `RYTHME_REGISTRY`, or the message that none is chosen.
    pub fn chosen(project: Option<&str>) -> Result<Registry, Box<Diagnostic>> {
        let (url, setting) = match (project, variable("RYTHME_REGISTRY")) {
            (Some(p), _) => (p.trim().to_string(), Setting::Project),
            (None, Some(v)) => (v, Setting::Variable),
            (None, None) => return Err(none_chosen()),
        };
        let url = url.trim_end_matches('/').to_string();
        if let Err(msg) = check_url(&url) {
            let d = error(msg);
            let d = match setting {
                Setting::Project => d.note(t!("set by `registry` in `rythme.toml`", "donné par `registry` dans `rythme.toml`")),
                Setting::Variable => d.note(t!("set by the variable RYTHME_REGISTRY", "donné par la variable RYTHME_REGISTRY")),
                Setting::Lock => d,
            };
            return Err(d.boxed());
        }
        Ok(Registry { url, setting })
    }

    /// The registry that `rythme.lock` names (its address was checked when it was read).
    pub fn locked(url: &str) -> Registry {
        Registry { url: url.to_string(), setting: Setting::Lock }
    }

    /// The page of the account, where API tokens are made.
    pub fn account_page(&self) -> String {
        format!("{}/{}/account", self.url, if crate::lang::code() == "fr" { "fr" } else { "en" })
    }

    /// The page of a package on the site of the registry.
    pub fn page(&self, name: &str) -> String {
        format!("{}/{}/packages/{name}", self.url, if crate::lang::code() == "fr" { "fr" } else { "en" })
    }

    /// A request to the registry with curl: `method` on `path` (which starts
    /// with `/`), with the token and the file to send when there are.
    fn call(&self, method: &str, path: &str, token: Option<&str>, upload: Option<&Path>) -> Result<Answer, Box<Diagnostic>> {
        let mut config = format!("url = {}\n", quoted(&format!("{}{path}", self.url)));
        config.push_str(&format!("header = {}\n", quoted(&format!("User-Agent: rythme/{}", crate::VERSION))));
        config.push_str(&format!("header = {}\n", quoted("Accept: application/json")));
        // A registry on this computer is never reached through a proxy.
        config.push_str("noproxy = \"127.0.0.1,localhost,::1\"\n");
        if method != "GET" {
            config.push_str(&format!("request = {}\n", quoted(method)));
        }
        if let Some(token) = token {
            config.push_str(&format!("header = {}\n", quoted(&format!("Authorization: Bearer {token}"))));
        }
        match upload {
            Some(file) => {
                config.push_str(&format!("header = {}\n", quoted("Content-Type: application/gzip")));
                config.push_str(&format!("data-binary = {}\n", quoted(&format!("@{}", file.display()))));
            }
            None if method != "GET" => config.push_str("data-binary = \"\"\n"),
            None => {}
        }
        // https only, also after a redirection (to the signed link of an archive); http on this computer.
        let protocols = if self.url.to_ascii_lowercase().starts_with("http://") { "=http,https" } else { "=https" };
        let time = if upload.is_some() || path.ends_with("/archive") { "300" } else { "60" };
        let max = (MAX_ARCHIVE * 2).to_string();
        let mut cmd = Command::new("curl");
        cmd.args([
            "--disable",
            "--silent",
            "--show-error",
            "--location",
            "--max-redirs",
            "5",
            "--proto",
            protocols,
            "--proto-redir",
            protocols,
        ]);
        cmd.args(["--connect-timeout", "15", "--max-time", time, "--max-filesize", &max, "--write-out", "\n%{http_code}", "--config", "-"]);
        let failure = match pipe(&mut cmd, config.into_bytes()) {
            Ok(mut out) => {
                let code = out.iter().rposition(|b| *b == b'\n').map(|i| out.split_off(i));
                let status = code.and_then(|c| String::from_utf8_lossy(&c).trim().parse::<u16>().ok());
                match status {
                    Some(status) if status >= 100 => return Ok(Answer { status, body: out }),
                    _ => Failure::Curl(String::new()),
                }
            }
            Err(None) => Failure::NoCurl,
            Err(Some(said)) => Failure::Curl(said),
        };
        let url = &self.url;
        Err(match failure {
            Failure::NoCurl => error(t!("the program `curl` was not found", "le programme `curl` est introuvable"))
                .note(t!("Rythme uses curl to reach the registry of packages", "Rythme utilise curl pour joindre le registre des paquets"))
                .help(t!(
                    "install it: it comes with Windows 10, macOS and most Linux systems (on Debian or Ubuntu: sudo apt install curl)",
                    "installez-le : il est fourni avec Windows 10, macOS et la plupart des systèmes Linux (sur Debian ou Ubuntu : sudo apt install curl)"
                ))
                .boxed(),
            Failure::Curl(said) => {
                let d = error(t!("cannot reach the registry {url}", "impossible de joindre le registre {url}"));
                let d = if said.is_empty() { d } else { d.note(t!("curl says: {said}", "curl dit : {said}")) };
                d.help(t!(
                    "check the connection to the network; with `rythme.lock` and the packages already downloaded, `rythme install` needs no network",
                    "vérifiez la connexion au réseau ; avec `rythme.lock` et les paquets déjà téléchargés, `rythme install` n'a pas besoin du réseau"
                ))
                .boxed()
            }
        })
    }

    /// The message for an answer that is not the one expected: every
    /// refusal of the API, with what the registry says.
    pub fn refused(&self, a: &Answer, name: &str, version: Option<&str>) -> Box<Diagnostic> {
        let json = a.json();
        let said = json.as_ref().and_then(|j| j.get("error").as_str().map(clean));
        let (url, status) = (&self.url, a.status);
        let what = match version {
            Some(v) => format!("`{name}` {v}"),
            None => format!("`{name}`"),
        };
        let d = match status {
            401 => error(t!("the registry {url} refused the API token", "le registre {url} a refusé le jeton d'API")).help(self.login_help()),
            403 => error(t!("you are not an owner of `{name}` on {url}", "vous n'êtes pas propriétaire de `{name}` sur {url}")).help(t!(
                "only its owners publish and withdraw its versions: choose another `name` in `rythme.toml`, or ask an owner",
                "seuls ses propriétaires publient et retirent ses versions : choisissez un autre `name` dans `rythme.toml`, ou demandez à un propriétaire"
            )),
            404 => error(t!("{what} is not on the registry {url}", "{what} n'est pas sur le registre {url}")),
            409 => error(t!("{what} is already published on {url}", "{what} est déjà publié sur {url}")).help(t!(
                "a published version never changes: raise `version` in `rythme.toml`",
                "une version publiée ne change jamais : augmentez `version` dans `rythme.toml`"
            )),
            413 => error(t!("the archive of {what} is too large for the registry", "l'archive de {what} est trop grande pour le registre")).help(t!(
                "at most 10 MB, and 64 MB once unpacked",
                "au plus 10 Mo, et 64 Mo une fois décompressée"
            )),
            422 => error(t!("the registry {url} refused {what}", "le registre {url} a refusé {what}")).help(t!(
                "fix `rythme.toml` as it says, then run `rythme publish` again",
                "corrigez `rythme.toml` comme il le dit, puis relancez `rythme publish`"
            )),
            429 => error(t!("too many requests to the registry {url}", "trop de requêtes au registre {url}"))
                .help(t!("wait a minute, then try again", "attendez une minute, puis réessayez")),
            503 => error(t!("the registry {url} cannot reach its storage right now", "le registre {url} ne peut pas joindre son stockage pour l'instant"))
                .help(t!("try again in a moment", "réessayez dans un moment")),
            400 => error(t!("the registry {url} refused the request for {what}", "le registre {url} a refusé la requête pour {what}")),
            _ => error(t!("the registry {url} answered {status} for {what}", "le registre {url} a répondu {status} pour {what}")),
        };
        match said.filter(|s| !s.is_empty()) {
            Some(said) => d.note(t!("the registry says: {said}", "le registre dit : {said}")).boxed(),
            None => d.boxed(),
        }
    }

    fn unreadable(&self) -> Box<Diagnostic> {
        let url = &self.url;
        error(t!(
            "the registry {url} sent an answer that Rythme cannot read",
            "le registre {url} a envoyé une réponse que Rythme ne sait pas lire"
        ))
        .help(t!(
            "check the address of the registry (`registry` in `rythme.toml`, or the variable RYTHME_REGISTRY)",
            "vérifiez l'adresse du registre (`registry` dans `rythme.toml`, ou la variable RYTHME_REGISTRY)"
        ))
        .boxed()
    }

    pub fn login_help(&self) -> String {
        let page = self.account_page();
        t!(
            "make an API token on {page}, then give it to `rythme login` (or to the variable RYTHME_TOKEN)",
            "créez un jeton d'API sur {page}, puis donnez-le à `rythme login` (ou à la variable RYTHME_TOKEN)"
        )
    }

    /// The packages with every word in their name, description or keywords,
    /// the most recently published first (every package without words).
    pub fn search(&self, words: &[String]) -> Result<Vec<Entry>, Box<Diagnostic>> {
        let q: Vec<String> = words.iter().map(|w| encode(w.trim())).filter(|w| !w.is_empty()).collect();
        let a = self.call("GET", &format!("/api/v1/packages?q={}&limit=100", q.join("%20")), None, None)?;
        if a.status != 200 {
            return Err(self.refused(&a, &words.join(" "), None));
        }
        let json = a.json().ok_or_else(|| self.unreadable())?;
        Ok(json.get("packages").as_array().iter().filter_map(|p| entry_of(p, None)).collect())
    }

    /// A package and its versions, or nothing when the registry does not have it.
    pub fn package(&self, name: &str) -> Result<Option<Entry>, Box<Diagnostic>> {
        index::check_name(name)?;
        let a = self.call("GET", &format!("/api/v1/packages/{name}"), None, None)?;
        match a.status {
            200 => {}
            404 => return Ok(None),
            _ => return Err(self.refused(&a, name, None)),
        }
        let json = a.json().ok_or_else(|| self.unreadable())?;
        entry_of(&json, Some(name)).map(Some).ok_or_else(|| self.unreadable())
    }

    /// A package, or the message that the registry does not have it.
    pub fn find(&self, name: &str) -> Result<Entry, Box<Diagnostic>> {
        if let Some(e) = self.package(name)? {
            return Ok(e);
        }
        let url = &self.url;
        Err(error(t!("no package `{name}` on the registry {url}", "aucun paquet `{name}` sur le registre {url}"))
            .help(t!(
                "`rythme search WORDS` finds packages by the words of their name and description",
                "`rythme search MOTS` trouve des paquets par les mots de leur nom et de leur description"
            ))
            .boxed())
    }

    /// The archive of a version, as the registry sends it.
    fn download(&self, name: &str, version: &str) -> Result<Vec<u8>, Box<Diagnostic>> {
        let a = self.call("GET", &format!("/api/v1/packages/{name}/{version}/archive"), None, None)?;
        if a.status != 200 {
            return Err(self.refused(&a, name, Some(version)));
        }
        Ok(a.body)
    }

    /// Publishes the archive `file` of `name` `version`: the answer of the registry.
    pub fn publish(&self, name: &str, version: &str, file: &Path, token: &str) -> Result<Json, Box<Diagnostic>> {
        let a = self.call("PUT", &format!("/api/v1/packages/{name}/{version}"), Some(token), Some(file))?;
        if a.status != 201 && a.status != 200 {
            return Err(self.refused(&a, name, Some(version)));
        }
        a.json().ok_or_else(|| self.unreadable())
    }

    /// Withdraws a version (or brings it back, `undo`).
    pub fn yank(&self, name: &str, version: &str, undo: bool, token: &str) -> Result<(), Box<Diagnostic>> {
        let action = if undo { "unyank" } else { "yank" };
        let a = self.call("POST", &format!("/api/v1/packages/{name}/{version}/{action}"), Some(token), None)?;
        if a.status != 200 {
            return Err(self.refused(&a, name, Some(version)));
        }
        Ok(())
    }

    // ----- installing -----------------------------------------------------------------

    /// Downloads a version into its folder, after checking the checksum of
    /// its archive (from the registry, or from `rythme.lock` when `locked`);
    /// nothing of the package runs. Gives whether it was downloaded.
    pub(crate) fn fetch(&self, name: &str, version: &str, checksum: &str, locked: bool) -> Result<bool, Box<Diagnostic>> {
        let dir = install_dir(name, &self.url, version, checksum)?;
        if dir.join(MANIFEST).is_file() {
            return Ok(false);
        }
        if locked {
            // The registry must still give the checksum that rythme.lock keeps.
            let listed = self.package(name)?.and_then(|e| e.releases.into_iter().find(|r| r.version.to_string() == version));
            if let Some(r) = listed.filter(|r| r.checksum != checksum) {
                let d = error(t!(
                    "the registry gives another checksum for `{name}` {version} than `rythme.lock`",
                    "le registre donne une autre somme de contrôle pour `{name}` {version} que `rythme.lock`"
                ));
                return Err(d
                    .note(t!("expected: {checksum}\nfound:    {}", "attendue : {checksum}\ntrouvée :  {}", r.checksum))
                    .note(t!(
                        "nothing was installed, and nothing of the package ran",
                        "rien n'a été installé, et rien du paquet n'a été lancé"
                    ))
                    .help(t!(
                        "a published version never changes: do not use this version, and tell the maintainers of the registry",
                        "une version publiée ne change jamais : n'utilisez pas cette version, et prévenez les responsables du registre"
                    ))
                    .boxed());
            }
        }
        let bytes = self.download(name, version)?;
        let found = format!("sha256:{}", crate::sha256::hex(&bytes));
        if found != checksum {
            let d = error(t!(
                "the archive of `{name}` {version} does not have its checksum",
                "l'archive de `{name}` {version} n'a pas sa somme de contrôle"
            ));
            return Err(d
                .note(t!("expected: {checksum}\nfound:    {found}", "attendue : {checksum}\ntrouvée :  {found}"))
                .note(t!("nothing was installed, and nothing of the package ran", "rien n'a été installé, et rien du paquet n'a été lancé"))
                .help(t!(
                    "do not use this version; tell the maintainers of the registry",
                    "n'utilisez pas cette version ; prévenez les responsables du registre"
                ))
                .boxed());
        }
        unpack(&bytes, &dir, name, version)?;
        Ok(true)
    }

    // ----- API tokens -------------------------------------------------------------------

    /// The API token for this registry: the variable `RYTHME_TOKEN`, or the
    /// one that `rythme login` kept.
    pub fn token(&self) -> Result<Option<String>, Box<Diagnostic>> {
        if let Some(t) = variable("RYTHME_TOKEN") {
            return Ok(Some(t));
        }
        Ok(tokens()?.into_iter().find(|(url, _)| *url == self.url).map(|(_, t)| t))
    }
}

impl Place {
    /// Gets the newest copy of an index (nothing to do for a registry).
    pub fn refresh(&mut self) -> Result<(), Box<Diagnostic>> {
        match self {
            Place::Index(i) => i.refresh(),
            Place::Registry(_) => Ok(()),
        }
    }

    /// A package, or the message that it is not there.
    pub fn find(&mut self, name: &str) -> Result<Entry, Box<Diagnostic>> {
        match self {
            Place::Index(i) => i.find(name),
            Place::Registry(r) => r.find(name),
        }
    }

    /// Is this the copy of an index that was downloaded (and could be newer)?
    pub fn copy_updated(&self) -> bool {
        matches!(self, Place::Index(i) if i.updated().is_some())
    }
}

/// The folder of a version of a package from a registry, under
/// `RYTHME_HOME/packages`, named after the registry, the version and its checksum.
pub(crate) fn install_dir(name: &str, registry: &str, version: &str, checksum: &str) -> Result<PathBuf, Box<Diagnostic>> {
    let hex: String = checksum.trim_start_matches("sha256:").chars().take(16).collect();
    let leaf: String = format!("{version}-{hex}")
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    Ok(project::cache_root()?.join(format!("{name}-{}", project::fingerprint(registry))).join(leaf))
}

/// A package of the registry from its JSON: the answer of `GET
/// /api/v1/packages/NAME` (with `versions` and `owners`), or one package of
/// a search (with `latest`). Nothing when it has no name of Rythme.
fn entry_of(j: &Json, name: Option<&str>) -> Option<Entry> {
    let text = |k: &str| clean(j.get(k).as_str().unwrap_or(""));
    let list = |k: &str| j.get(k).as_array().iter().filter_map(|v| v.as_str()).map(clean).collect::<Vec<_>>();
    let found = text("name");
    let name = name.map_or(found, str::to_string);
    if !manifest::is_package_name(&name) {
        return None;
    }
    let mut releases: Vec<Release> = j
        .get("versions")
        .as_array()
        .iter()
        .filter_map(|v| {
            let version = Version::parse(v.get("version").as_str()?)?;
            let checksum = v.get("checksum").as_str().filter(|c| index::is_checksum(c))?.to_string();
            let yanked = v.get("yanked").as_bool().unwrap_or(false).then(String::new);
            Some(Release { version, tag: None, commit: String::new(), checksum, yanked })
        })
        .collect();
    if releases.is_empty() {
        // A search gives only the newest version, for showing it.
        if let Some(version) = j.get("latest").as_str().and_then(Version::parse) {
            releases.push(Release { version, tag: None, commit: String::new(), checksum: String::new(), yanked: None });
        }
    }
    releases.sort_by(|a, b| b.version.cmp(&a.version));
    Some(Entry {
        name,
        description: text("description"),
        repository: text("repository"),
        license: text("license"),
        keywords: list("keywords"),
        authors: list("authors"),
        owners: list("owners"),
        releases,
    })
}

/// Opens the archive of a version into `dir`. Its entries are listed first:
/// only plain files and folders, with safe paths; then it is opened into a
/// new folder, checked again, and renamed `dir`.
fn unpack(bytes: &[u8], dir: &Path, name: &str, version: &str) -> Result<(), Box<Diagnostic>> {
    let bad = |why: String| {
        error(t!("the archive of `{name}` {version} is refused: {why}", "l'archive de `{name}` {version} est refusée : {why}"))
            .note(t!("nothing was installed, and nothing of the package ran", "rien n'a été installé, et rien du paquet n'a été lancé"))
            .boxed()
    };
    let parent = dir.parent().map(Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&parent).map_err(|e| cannot_write(e, &parent))?;
    let names = String::from_utf8_lossy(&tar(&["-t", "-z", "-f", "-"], bytes.to_vec(), &parent)?).to_string();
    let listed: Vec<&str> = names.lines().filter(|l| !l.is_empty()).collect();
    if listed.len() > MAX_FILES {
        return Err(bad(t!("more than {MAX_FILES} files", "plus de {MAX_FILES} fichiers")));
    }
    if let Some(p) = listed.iter().find(|p| !safe_path(p)) {
        return Err(bad(t!("the path `{}` goes out of its folder", "le chemin `{}` sort de son dossier", clean(p))));
    }
    // `-` a file, `d` a folder: a link, a device or a pipe is refused.
    let long = String::from_utf8_lossy(&tar(&["-t", "-v", "-z", "-f", "-"], bytes.to_vec(), &parent)?).to_string();
    if let Some(l) = long
        .lines()
        .find(|l| !l.is_empty() && (!(l.starts_with('-') || l.starts_with('d')) || l.contains(" link to ") || l.contains(" -> ")))
    {
        return Err(bad(t!("`{}` is not a plain file", "`{}` n'est pas un simple fichier", clean(l))));
    }
    let leaf = dir.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
    let tmp = parent.join(format!(".download-{leaf}-{}", crate::io::process_id()));
    crate::folders::remove_all(&tmp).map_err(|e| cannot_write(e, &tmp))?;
    std::fs::create_dir_all(&tmp).map_err(|e| cannot_write(e, &tmp))?;
    let result = (|| {
        let tmp_text = tmp.display().to_string();
        tar(&["-x", "-z", "-o", "-f", "-", "-C", &tmp_text], bytes.to_vec(), &parent)?;
        // What was written: plain files and folders only.
        fn walk(p: &Path, count: &mut usize) -> Result<(), String> {
            for e in std::fs::read_dir(p).map_err(|e| e.to_string())?.flatten() {
                let meta = std::fs::symlink_metadata(e.path()).map_err(|e| e.to_string())?;
                *count += 1;
                if meta.is_dir() {
                    walk(&e.path(), count)?;
                } else if !meta.is_file() {
                    return Err(e.file_name().to_string_lossy().to_string());
                }
            }
            Ok(())
        }
        let mut count = 0;
        if let Err(p) = walk(&tmp, &mut count) {
            return Err(bad(t!("`{}` is not a plain file", "`{}` n'est pas un simple fichier", clean(&p))));
        }
        if !tmp.join(MANIFEST).is_file() {
            return Err(bad(t!("it has no `rythme.toml` at its root", "elle n'a pas de `rythme.toml` à sa racine")));
        }
        signing::signed_by(&tmp).map_err(bad)?;
        crate::folders::remove_all(dir).map_err(|e| cannot_write(e, dir))?;
        std::fs::rename(&tmp, dir).map_err(|e| cannot_write(e, dir))
    })();
    if result.is_err() {
        let _ = crate::folders::remove_all(&tmp);
    }
    result
}

/// Makes the `.tar.gz` of a package: these files (paths relative to `root`,
/// with `/`), and `rythme.sig` from the folder `signature`, as `tar -czf` writes it.
pub fn pack(root: &Path, files: &[String], signature: Option<&Path>) -> Result<Vec<u8>, Box<Diagnostic>> {
    // `./` first: a name that starts with `-` is not read as an option.
    let names: Vec<String> = files.iter().map(|f| format!("./{f}")).collect();
    let (first, rest) = names.split_first().expect("a package has its `rythme.toml`");
    let list: String = rest.iter().map(|f| format!("{f}\n")).collect();
    // The first name before `-C`: the `tar` of macOS and Windows reads a `-C`
    // that comes before any name as the folder of all of them.
    let mut args = vec!["-c", "-z", "-f", "-", "-T", "-", first];
    let from = signature.map(|s| s.display().to_string());
    if let Some(from) = &from {
        args.extend(["-C", from, "./rythme.sig"]);
    }
    tar(&args, list.into_bytes(), root)
}

/// The files that go into the archive of a package: `rythme.toml`, every
/// `.ry` file (outside of hidden folders), and `README`, `LICENSE` (or
/// `LICENCE`, `COPYING`) and `CHANGELOG` at its root, whatever their
/// extension. Sorted, with `/`. Links are left out.
pub fn package_files(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let Ok(kind) = e.file_type() else { continue };
            if name.starts_with('.') || kind.is_symlink() {
                continue;
            }
            let path = format!("{prefix}{name}");
            let top = prefix.is_empty();
            let upper = name.to_ascii_uppercase();
            let notes =
                ["README", "LICENSE", "LICENCE", "COPYING", "CHANGELOG"].iter().any(|n| upper == *n || upper.starts_with(&format!("{n}.")));
            if kind.is_dir() {
                walk(&e.path(), &format!("{path}/"), out);
            } else if kind.is_file() && (name.ends_with(".ry") || (top && (name == MANIFEST || notes))) {
                out.push(path);
            }
        }
    }
    let mut out = Vec::new();
    walk(if root.as_os_str().is_empty() { Path::new(".") } else { root }, "", &mut out);
    out.sort();
    out
}

/// Can this path go into an archive that the registry takes?
pub fn sendable(p: &str) -> bool {
    safe_path(p) && p.len() <= 512
}

pub const MAX_SENT: usize = MAX_ARCHIVE;
pub const MAX_SENT_FILES: usize = MAX_FILES;

// ----- the file of the tokens ----------------------------------------------------------

/// `RYTHME_HOME/credentials.toml`: the API tokens of `rythme login`, one per
/// registry, as `"https://registry" = "token"`; readable only by its owner.
pub fn credentials() -> Result<PathBuf, Box<Diagnostic>> {
    Ok(project::rythme_home()?.join("credentials.toml"))
}

/// The tokens kept: (registry, token).
fn tokens() -> Result<Vec<(String, String)>, Box<Diagnostic>> {
    let path = credentials()?;
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Vec::new()) };
    let doc = manifest::parse(&text, u32::MAX).map_err(|_| {
        let shown = path.display();
        error(t!("`{shown}` cannot be read", "`{shown}` ne peut pas être lu"))
            .help(t!("delete it, then run `rythme login` again", "supprimez-le, puis relancez `rythme login`"))
            .boxed()
    })?;
    Ok(doc
        .top
        .iter()
        .filter_map(|e| match &e.value {
            manifest::Value::Text(t) => Some((e.key.clone(), t.clone())),
            _ => None,
        })
        .collect())
}

/// Writes the tokens, in a file that only its owner can read.
fn write_tokens(all: &[(String, String)]) -> Result<PathBuf, Box<Diagnostic>> {
    let path = credentials()?;
    if all.is_empty() {
        let _ = std::fs::remove_file(&path);
        return Ok(path);
    }
    let mut text = String::from("# The API tokens of `rythme login`, one per registry. Keep this file private.\n");
    for (url, token) in all {
        text.push_str(&format!("{} = {}\n", manifest::quote(url), manifest::quote(token)));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| cannot_write(e, parent))?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(0o600);
        // Also when the file was there before, with other permissions.
        if path.exists() {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(|e| cannot_write(e, &path))?;
        }
    }
    let mut file = options.open(&path).map_err(|e| cannot_write(e, &path))?;
    file.write_all(text.as_bytes()).map_err(|e| cannot_write(e, &path))?;
    Ok(path)
}

/// Keeps the token of a registry (in place of the one there was).
pub fn save_token(url: &str, token: &str) -> Result<PathBuf, Box<Diagnostic>> {
    let mut all: Vec<(String, String)> = tokens().unwrap_or_default().into_iter().filter(|(u, _)| u != url).collect();
    all.push((url.to_string(), token.to_string()));
    write_tokens(&all)
}

/// Forgets the token of a registry: was there one?
pub fn remove_token(url: &str) -> Result<(bool, PathBuf), Box<Diagnostic>> {
    let all = tokens().unwrap_or_default();
    let kept: Vec<(String, String)> = all.iter().filter(|(u, _)| u != url).cloned().collect();
    if kept.len() == all.len() {
        return Ok((false, credentials()?));
    }
    write_tokens(&kept).map(|p| (true, p))
}

/// Does this look like an API token: printable, without spaces?
pub fn is_token(t: &str) -> bool {
    (8..=512).contains(&t.len()) && t.chars().all(|c| c.is_ascii_graphic() && c != '"' && c != '\\')
}

#[cfg(test)]
mod tests {
    use super::{check_url, encode, safe_path};

    #[test]
    fn addresses_of_registries() {
        for ok in ["https://example.com", "https://example.com/r", "http://127.0.0.1:8080", "http://localhost:3000", "http://[::1]:3000"] {
            assert!(check_url(ok).is_ok(), "{ok}");
        }
        for bad in ["http://example.com", "ftp://x", "example.com", "https://", "https://a b", "https://u:p@x.com", "file:///tmp", ""] {
            assert!(check_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn paths_of_archives() {
        for ok in ["rythme.toml", "./src/a.ry", "src/", "a..b/c.ry"] {
            assert!(safe_path(ok), "{ok}");
        }
        for bad in ["/etc/passwd", "../x", "a/../../x", "a\\b", "C:/x", ""] {
            assert!(!safe_path(bad), "{bad}");
        }
        assert_eq!(encode("a b+é"), "a%20b%2B%C3%A9");
    }
}
