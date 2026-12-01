//! `rythme install facile`: installs Facile, the web framework of Rythme,
//! from its ready-to-use program, without Rust or cargo. The program and its
//! `SHA256SUMS` are downloaded from Cloudflare R2, where each version of
//! Facile is put (`facile/<tag>/` and `facile/latest/`); the archive is
//! checked against its SHA-256 checksum before anything is written, then
//! `facile` goes next to `rythme` (or in `--dir`).
//!
//! As `http_get` does, the downloads are made by the program `curl`, and the
//! archive is opened by `tar` (both come with Windows 10 and later, macOS
//! and Linux): Rythme keeps no dependency for HTTPS or archives.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the versions of Facile are: `<base>/latest/` and `<base>/<tag>/`.
/// `FACILE_DOWNLOAD_URL` replaces it (a mirror, or the tests).
pub const FACILE_DOWNLOADS: &str = "https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/facile";

/// The archive of Facile for this computer, if there is one: Linux and macOS
/// (on Windows, Facile runs in WSL).
pub fn facile_asset() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => Some("facile-linux-x86_64.tar.gz"),
        ("linux", "aarch64") => Some("facile-linux-arm64.tar.gz"),
        ("macos", "x86_64") => Some("facile-macos-x86_64.tar.gz"),
        ("macos", "aarch64") => Some("facile-macos-arm64.tar.gz"),
        _ => None,
    }
}

fn fail(message: String) -> i32 {
    crate::io::err_line(&format!("rythme: {message}"));
    1
}

/// `rythme install facile [--version TAG] [--dir DIR]`.
pub fn install(args: &[String]) -> i32 {
    let mut version = "latest".to_string();
    let mut dir: Option<PathBuf> = None;
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        let value = |v: Option<&String>, name: &str| -> Result<String, i32> {
            v.cloned().ok_or_else(|| fail(t!("`{name}` needs a value", "`{name}` attend une valeur")))
        };
        match a.as_str() {
            "--version" => match value(rest.next(), "--version") {
                Ok(v) => version = v,
                Err(code) => return code,
            },
            "--dir" => match value(rest.next(), "--dir") {
                Ok(v) => dir = Some(PathBuf::from(v)),
                Err(code) => return code,
            },
            other => {
                if let Some(v) = other.strip_prefix("--version=") {
                    version = v.to_string();
                } else if let Some(v) = other.strip_prefix("--dir=") {
                    dir = Some(PathBuf::from(v));
                } else {
                    return fail(t!(
                        "unknown option `{other}`: `rythme install facile [--version v0.2.0] [--dir FOLDER]`",
                        "option inconnue `{other}` : `rythme install facile [--version v0.2.0] [--dir DOSSIER]`"
                    ));
                }
            }
        }
    }
    if version != "latest" && !version.starts_with('v') {
        version = format!("v{version}");
    }
    let Some(asset) = facile_asset() else {
        let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
        return fail(t!(
            "Facile has no ready-to-use program for this system ({os} {arch}): it runs on Linux and macOS, and on Windows in WSL",
            "Facile n'a pas de programme prêt à l'emploi pour ce système ({os} {arch}) : il tourne sous Linux et macOS, et sous Windows dans WSL"
        ));
    };
    let dir = match dir {
        Some(d) => d,
        None => match std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
            Some(d) => d,
            None => PathBuf::from("."),
        },
    };
    let base = std::env::var("FACILE_DOWNLOAD_URL").unwrap_or_else(|_| FACILE_DOWNLOADS.to_string());
    let url = format!("{}/{version}", base.trim_end_matches('/'));
    let tmp = std::env::temp_dir().join(format!("rythme-facile-{}", std::process::id()));
    let _ = crate::project::remove_all(&tmp);
    if let Err(e) = std::fs::create_dir_all(&tmp) {
        return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", tmp.display()));
    }
    let code = install_from(&url, asset, &version, &tmp, &dir);
    let _ = crate::project::remove_all(&tmp);
    code
}

/// Downloads `url` into the file `to` with curl (also used by `rythme build --for`).
pub(crate) fn download(url: &str, to: &Path) -> Result<(), String> {
    let out = Command::new("curl")
        .args(["--disable", "-fsSL", "--retry", "3", "--proto", "=https,http", "-o"])
        .arg(to)
        .arg(url)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// The checksum of `asset` in the text of a `SHA256SUMS` file (the format of
/// `sha256sum`: two spaces, or a star for binary mode).
pub(crate) fn listed_sum(listed: &str, asset: &str) -> Option<String> {
    listed.lines().find_map(|l| {
        let (sum, name) = l.split_once(char::is_whitespace)?;
        (name.trim().trim_start_matches('*') == asset).then(|| sum.trim().to_lowercase())
    })
}

fn install_from(url: &str, asset: &str, version: &str, tmp: &Path, dir: &Path) -> i32 {
    crate::io::err_line(&t!("Downloading {asset} ({version})...", "Téléchargement de {asset} ({version})..."));
    let archive = tmp.join(asset);
    let sums = tmp.join("SHA256SUMS");
    for (file, to) in [(asset, &archive), ("SHA256SUMS", &sums)] {
        let from = format!("{url}/{file}");
        if let Err(e) = download(&from, to) {
            return fail(t!("could not download {from}: {e}", "impossible de télécharger {from} : {e}"));
        }
    }
    let listed = std::fs::read_to_string(&sums).unwrap_or_default();
    let Some(expected) = listed_sum(&listed, asset) else {
        return fail(t!("{asset} is not listed in SHA256SUMS", "{asset} n'est pas dans SHA256SUMS"));
    };
    let actual = crate::sha256::hex(&std::fs::read(&archive).unwrap_or_default());
    if actual != expected {
        return fail(t!(
            "the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was installed",
            "la somme SHA-256 de {asset} est fausse (attendue {expected}, obtenue {actual}) ; rien n'a été installé"
        ));
    }
    crate::io::err_line(&t!("Checksum verified (SHA-256).", "Somme de contrôle vérifiée (SHA-256)."));
    let out = tmp.join("out");
    let _ = std::fs::create_dir_all(&out);
    let flags = if asset.ends_with(".zip") { "-xf" } else { "-xzf" };
    let opened = Command::new("tar").arg(flags).arg(&archive).arg("-C").arg(&out).output();
    let program = if cfg!(windows) { "facile.exe" } else { "facile" };
    match opened {
        Ok(o) if o.status.success() && out.join(program).is_file() => {}
        Ok(o) => {
            let e = String::from_utf8_lossy(&o.stderr).trim().to_string();
            return fail(t!("could not extract {asset}: {e}", "impossible d'extraire {asset} : {e}"));
        }
        Err(e) => return fail(t!("could not extract {asset}: {e}", "impossible d'extraire {asset} : {e}")),
    }
    let target = dir.join(program);
    let staged = dir.join(format!(".{program}.new"));
    // Copied next to the target, then renamed: replacing a running program works.
    let placed = std::fs::create_dir_all(dir).and_then(|_| std::fs::copy(out.join(program), &staged)).and_then(|_| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
        }
        std::fs::rename(&staged, &target)
    });
    if let Err(e) = placed {
        let _ = std::fs::remove_file(&staged);
        return fail(t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", dir.display()));
    }
    let shown = target.display();
    crate::io::out(&t!(
        "Facile {version} is installed: {shown}\nTry it: facile new my-app, then facile dev my-app\n",
        "Facile {version} est installé : {shown}\nEssayez : facile new mon-app, puis facile dev mon-app\n"
    ));
    0
}
