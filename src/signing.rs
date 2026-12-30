//! The signature of a package: who made it, whatever the server that keeps it.
//!
//! `rythme publish` signs with a key that stays with the author
//! (`RYTHME_HOME/signing.key`, made the first time, or the variable
//! `RYTHME_SIGNING_KEY`). The signature travels in the archive, in the file
//! `rythme.sig` at its root: a registry has nothing to know about it. It is
//! made with Ed25519, over the checksum and the path of every other file, so
//! `rythme.toml`, with the name and the version, is signed too.
//!
//! `rythme install` checks it, and `rythme.lock` keeps the key: the next
//! versions of the package must be signed with the same one. The first
//! installation believes the registry; after it, a registry that was broken
//! into can no longer give another package under this name.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use ed25519_compact::{KeyPair, PublicKey, Seed, Signature};

use crate::diagnostic::Diagnostic;
use crate::manifest;
use crate::project;

/// The file of the signature, at the root of the archive.
pub const SIGNATURE: &str = "rythme.sig";
const PUBLIC: &str = "ed25519:";
const SECRET: &str = "ed25519-secret:";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok()).collect()
}

/// `ed25519:` and the 64 hexadecimal digits of a public key.
fn public_key(text: &str) -> Option<PublicKey> {
    PublicKey::from_slice(&unhex(text.strip_prefix(PUBLIC)?)?).ok()
}

/// Is this a public key, as `rythme.lock` writes it?
pub fn is_key(text: &str) -> bool {
    public_key(text).is_some()
}

/// What is signed: the checksum and the path of each file, sorted by paths.
fn message(files: &mut [(String, Vec<u8>)]) -> String {
    files.sort();
    files.iter().fold("rythme package 1\n".to_string(), |mut text, (path, content)| {
        let _ = writeln!(text, "{}  {path}", crate::sha256::hex(content));
        text
    })
}

/// The key of the author, for signing.
pub struct Key {
    pair: KeyPair,
    /// The file that was made for it just now.
    pub made: Option<PathBuf>,
}

fn error(msg: String) -> Diagnostic {
    Diagnostic::error("E025", msg)
}

fn read_secret(text: &str) -> Option<KeyPair> {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#'))?;
    let seed = Seed::from_slice(&unhex(line.strip_prefix(SECRET)?)?).ok()?;
    Some(KeyPair::from_seed(seed))
}

impl Key {
    /// The key of `RYTHME_SIGNING_KEY`, or the one of `signing.key`, made when there is none.
    pub fn own() -> Result<Key, Box<Diagnostic>> {
        if let Some(text) = std::env::var("RYTHME_SIGNING_KEY").ok().filter(|t| !t.trim().is_empty()) {
            let pair = read_secret(&text).ok_or_else(|| {
                error(t!("the variable RYTHME_SIGNING_KEY is not a key", "la variable RYTHME_SIGNING_KEY n'est pas une clé"))
                    .help(t!(
                        "it holds the text of the file `signing.key`: `{SECRET}` and 64 digits",
                        "elle contient le texte du fichier `signing.key` : `{SECRET}` et 64 chiffres"
                    ))
                    .boxed()
            })?;
            return Ok(Key { pair, made: None });
        }
        let path = project::rythme_home()?.join("signing.key");
        let shown = path.display();
        match std::fs::read_to_string(&path) {
            Ok(text) => match read_secret(&text) {
                Some(pair) => Ok(Key { pair, made: None }),
                None => Err(error(t!("`{shown}` is not a key", "`{shown}` n'est pas une clé"))
                    .help(t!(
                        "take the copy that you kept: with another key, the projects that use your packages refuse your next versions",
                        "reprenez la copie que vous avez gardée : avec une autre clé, les projets qui utilisent vos paquets refusent vos prochaines versions"
                    ))
                    .boxed()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let pair = KeyPair::from_seed(Seed::generate());
                write_secret(&path, &pair).map_err(|e| error(t!("cannot write `{shown}`: {e}", "impossible d'écrire `{shown}` : {e}")).boxed())?;
                Ok(Key { pair, made: Some(path) })
            }
            Err(e) => Err(error(t!("cannot read `{shown}`: {e}", "impossible de lire `{shown}` : {e}")).boxed()),
        }
    }

    pub fn public(&self) -> String {
        format!("{PUBLIC}{}", hex(&*self.pair.pk))
    }

    /// The text of `rythme.sig` for these files (their paths are relative to `root`).
    pub fn sign(&self, root: &Path, files: &[String]) -> Result<String, Box<Diagnostic>> {
        let mut read = Vec::new();
        for f in files {
            let content =
                std::fs::read(root.join(f)).map_err(|e| error(t!("cannot read `{f}`: {e}", "impossible de lire `{f}` : {e}")).boxed())?;
            read.push((f.clone(), content));
        }
        let signature = self.pair.sk.sign(message(&mut read), None);
        Ok(format!("key = \"{}\"\nsignature = \"{PUBLIC}{}\"\n", self.public(), hex(&*signature)))
    }
}

/// Written in a new file that only its owner can read.
fn write_secret(path: &Path, pair: &KeyPair) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    let text = t!(
        "# The key that signs your packages. Keep this file private, and keep a copy of it.",
        "# La clé qui signe vos paquets. Gardez ce fichier pour vous, et gardez-en une copie."
    );
    writeln!(file, "{text}\n{SECRET}{}", hex(&*pair.sk.seed()))
}

/// The key that signed the package opened in `dir`, once its signature is
/// checked against every file there; nothing when the package is not signed.
/// `Err` says why the signature is refused.
pub fn signed_by(dir: &Path) -> Result<Option<String>, String> {
    let path = dir.join(SIGNATURE);
    if !path.is_file() {
        return Ok(None);
    }
    let unreadable = || t!("`{SIGNATURE}` cannot be read", "`{SIGNATURE}` ne peut pas être lu");
    let text = std::fs::read_to_string(&path).map_err(|_| unreadable())?;
    let doc = manifest::parse(&text, u32::MAX).map_err(|_| unreadable())?;
    let field = |name: &str| {
        doc.top.iter().find(|e| e.key == name).and_then(|e| match &e.value {
            manifest::Value::Text(t) => Some(t.clone()),
            _ => None,
        })
    };
    let (key, signature) = field("key").zip(field("signature")).ok_or_else(unreadable)?;
    let public = public_key(&key).ok_or_else(unreadable)?;
    let bytes = signature.strip_prefix(PUBLIC).and_then(unhex).ok_or_else(unreadable)?;
    let signature = Signature::from_slice(&bytes).map_err(|_| unreadable())?;
    let mut files = Vec::new();
    read_all(dir, "", &mut files).map_err(|e| e.to_string())?;
    files.retain(|(path, _)| path != SIGNATURE);
    public
        .verify(message(&mut files), &signature)
        .map_err(|_| t!("its files are not those that its author signed", "ses fichiers ne sont pas ceux que son auteur a signés"))?;
    Ok(Some(key))
}

fn read_all(dir: &Path, prefix: &str, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.file_type()?.is_dir() {
            read_all(&entry.path(), &format!("{path}/"), out)?;
        } else {
            out.push((path, std::fs::read(entry.path())?));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first two signatures of RFC 8032, 7.1: the crate gives what the standard says.
    #[test]
    fn the_signatures_of_the_standard() {
        for (seed, public, message, signature) in [
            (
                "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
                "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
                "",
                "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
            ),
            (
                "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
                "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c",
                "72",
                "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
            ),
        ] {
            let pair = read_secret(&format!("# a comment\n{SECRET}{seed}\n")).unwrap();
            let message = unhex(message).unwrap();
            assert_eq!(hex(&*pair.pk), public);
            assert_eq!(hex(&*pair.sk.sign(&message, None)), signature);
            let signature = Signature::from_slice(&unhex(signature).unwrap()).unwrap();
            assert!(pair.pk.verify(&message, &signature).is_ok());
            assert!(pair.pk.verify(b"another", &signature).is_err());
        }
    }

    #[test]
    fn a_package_changed_after_its_signature() {
        let dir = std::env::temp_dir().join(format!("rythme-signing-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("rythme.toml"), "name = \"a\"\n").unwrap();
        std::fs::write(dir.join("src/main.ry"), "print(1)\n").unwrap();
        assert_eq!(signed_by(&dir), Ok(None));
        let key = Key { pair: KeyPair::from_seed(Seed::generate()), made: None };
        let files = ["src/main.ry".to_string(), "rythme.toml".to_string()];
        std::fs::write(dir.join(SIGNATURE), key.sign(&dir, &files).unwrap()).unwrap();
        assert_eq!(signed_by(&dir), Ok(Some(key.public())));
        assert!(is_key(&key.public()));
        // A file more, a file changed, a file moved: refused.
        std::fs::write(dir.join("src/more.ry"), "").unwrap();
        assert!(signed_by(&dir).is_err());
        std::fs::remove_file(dir.join("src/more.ry")).unwrap();
        std::fs::write(dir.join("src/main.ry"), "print(2)\n").unwrap();
        assert!(signed_by(&dir).is_err());
        std::fs::write(dir.join("src/main.ry"), "print(1)\n").unwrap();
        assert!(signed_by(&dir).is_ok());
        std::fs::rename(dir.join("src/main.ry"), dir.join("src/other.ry")).unwrap();
        assert!(signed_by(&dir).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
