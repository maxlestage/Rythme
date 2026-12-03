//! Where the registry keeps its data: the metadata of packages, their versions and
//! owners, the accounts (their sessions, passkeys, two-factor settings, recovery codes,
//! security events and API tokens), and the archives.
//!
//! Two implementations of [`Store`]:
//!
//! - [`NuageStore`]: Nuage DB, the owner's database. The metadata are SQL tables reached
//!   with `POST /v1/sql`, the archives are Nuage Files (a bucket such as Cloudflare R2):
//!   uploaded through a signed link, downloaded through a redirect to a signed link.
//! - [`MemoryStore`]: everything in memory, for the tests and for `cargo run` without
//!   `NUAGE_URL`.
//!
//! The rules (who may publish, which archive is valid…) are not here but in `api.rs`:
//! both stores only keep what they are given.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

pub mod bucket;
mod memory;
mod nuage;

pub use memory::MemoryStore;
pub use nuage::NuageStore;

/// What every method of [`Store`] returns.
pub type Fut<'a, T> = Pin<Box<dyn Future<Output = Result<T, StoreError>> + Send + 'a>>;

/// A failure of the store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// A row with the same key is already there (a version published twice, an e-mail
    /// address already used…).
    Conflict(String),
    /// The database or the bucket failed: details for the logs, never for clients.
    Backend(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Conflict(m) => write!(f, "conflict: {m}"),
            StoreError::Backend(m) => write!(f, "storage: {m}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// A package: the metadata of its newest version, and when it changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub description: String,
    pub license: String,
    pub repository: Option<String>,
    pub keywords: Vec<String>,
    pub authors: Vec<String>,
    /// The newest version that is not withdrawn (empty when all are).
    pub latest: String,
    pub created_at: i64,
    /// The last publication (search results are sorted by it, newest first).
    pub updated_at: i64,
}

/// One published version of a package. Never changed once stored, except `yanked`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub package: String,
    /// As written in `rythme.toml`.
    pub version: String,
    /// `sha256:` and the 64 hexadecimal digits of the archive.
    pub checksum: String,
    /// The size of the archive, in bytes.
    pub size: u64,
    pub published_at: i64,
    /// The id of the account that published it.
    pub published_by: i64,
    pub yanked: bool,
}

/// The texts of a version kept beside its archive, for the pages.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Texts {
    /// The `rythme.toml` of the archive.
    pub manifest: String,
    /// The `README.md` at the root of the archive, if any.
    pub readme: Option<String>,
}

/// An owner of a package: an account that may publish its versions and withdraw them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    pub user_id: i64,
    pub name: String,
}

/// An account.
#[derive(Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    /// Lowercased: the login.
    pub email: String,
    /// The public name, shown as the owner of packages.
    pub name: String,
    /// Argon2id (PHC string).
    pub password_hash: String,
    /// Changes when the password changes: older sessions stop working.
    pub session_version: i64,
    pub created_at: i64,
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("User").field("id", &self.id).field("name", &self.name).field("password_hash", &"<redacted>").finish_non_exhaustive()
    }
}

/// An API token. The token itself is shown once, when it is made; only its SHA-256 is
/// kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The public part of the token (`rythme_<id>_<secret>`), its key.
    pub id: String,
    pub user_id: i64,
    /// What it is for, chosen by its owner.
    pub name: String,
    /// The SHA-256 of the whole token, in hexadecimal.
    pub hash: String,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

/// A session of an account: one browser where someone logged in. The cookie carries its
/// id and a secret; only the SHA-256 of the secret is kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Public, random: the key, and what the account page names it by.
    pub id: String,
    pub user_id: i64,
    /// The SHA-256 of the secret of the cookie, in hexadecimal.
    pub hash: String,
    pub created_at: i64,
    pub last_seen_at: i64,
    /// The browser and the system, from the `User-Agent` (`Firefox|Windows`).
    pub device: String,
    /// The address, truncated (`203.0.113.*`, `2001:db8:85a3::/48`): never a whole one.
    pub ip: String,
    /// How it started: `password`, `password+totp`, `password+recovery`, `passkey`,
    /// `signup`.
    pub method: String,
}

/// A passkey (a WebAuthn credential) of an account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passkey {
    /// The credential id, in base64url: the key.
    pub id: String,
    pub user_id: i64,
    /// Chosen by its owner (`laptop`), or the device it was made on.
    pub name: String,
    /// Its public key as the authenticator gave it (a COSE key), in base64url.
    pub public_key: String,
    /// The COSE algorithm: -7 (ES256), -257 (RS256), -8 (EdDSA).
    pub algorithm: i64,
    /// The signature counter of the authenticator (0 for most synced passkeys).
    pub sign_count: i64,
    /// What the browser said about how to reach it (`internal,hybrid`).
    pub transports: String,
    /// Whether it is kept in a synced keychain (the BS flag).
    pub backed_up: bool,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

/// The second factors of an account, and the id of its passkeys' user.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct AccountSecurity {
    pub user_id: i64,
    /// The WebAuthn user handle of the account (random, base64url): the same for all
    /// its passkeys.
    pub webauthn_handle: String,
    /// The TOTP secret, encrypted with a key derived from `APP_KEY`; `None` when
    /// two-factor authentication is off.
    pub totp_secret: Option<String>,
    pub totp_enabled_at: Option<i64>,
    /// The time step of the last code accepted: a code works once.
    pub totp_last_step: Option<i64>,
}

impl fmt::Debug for AccountSecurity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccountSecurity")
            .field("user_id", &self.user_id)
            .field("totp", &self.totp_secret.as_ref().map(|_| "<redacted>"))
            .field("totp_enabled_at", &self.totp_enabled_at)
            .finish_non_exhaustive()
    }
}

/// Something that happened to the security of an account, for its owner to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityEvent {
    pub id: String,
    pub user_id: i64,
    /// `signup`, `login`, `passkey_added`, `passkey_removed`, `totp_enabled`,
    /// `totp_disabled`, `recovery_codes`, `recovery_code_used`, `password_changed`,
    /// `token_created`, `token_revoked`, `sessions_revoked`.
    pub kind: String,
    /// What it was about: the method of a login, the name of a passkey or a token.
    pub detail: String,
    pub at: i64,
    pub device: String,
    pub ip: String,
}

/// The security events kept for each account: the newest.
pub const MAX_EVENTS: usize = 20;

/// Where the bytes of an archive are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Archive {
    /// The bytes themselves (memory).
    Bytes(Vec<u8>),
    /// A signed link to download them (Nuage Files).
    Link(String),
}

/// The storage of the registry. Every method is one or a few requests to the database.
pub trait Store: Send + Sync + 'static {
    /// What the startup log says about the store.
    fn describe(&self) -> String;

    /// Creates the tables (Nuage), at startup.
    fn prepare(&self) -> Fut<'_, ()>;

    /// The packages whose name, description or keywords contain every word (lower case),
    /// the most recently published first.
    fn search<'a>(&'a self, words: &'a [String], limit: usize) -> Fut<'a, Vec<Package>>;

    fn package<'a>(&'a self, name: &'a str) -> Fut<'a, Option<Package>>;

    /// Creates a package and its first owner, unless the name is taken: `false` then.
    fn create_package<'a>(&'a self, package: &'a Package, owner: i64) -> Fut<'a, bool>;

    /// Replaces the metadata of an existing package.
    fn update_package<'a>(&'a self, package: &'a Package) -> Fut<'a, ()>;

    fn owners<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Owner>>;

    /// Every version of a package, in no particular order.
    fn releases<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Release>>;

    /// Stores a new version, its texts and its archive. [`StoreError::Conflict`] when the
    /// version (without its build metadata) is already there: nothing is changed then.
    fn add_release<'a>(&'a self, release: &'a Release, texts: &'a Texts, archive: &'a [u8]) -> Fut<'a, ()>;

    /// The texts of a version.
    fn texts<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Texts>>;

    /// Withdraws a version, or brings it back: `false` when there is no such version.
    fn set_yanked<'a>(&'a self, name: &'a str, version: &'a str, yanked: bool) -> Fut<'a, bool>;

    /// The archive of a version.
    fn archive<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Archive>>;

    /// Creates an account (its id is chosen by the store). [`StoreError::Conflict`] when
    /// the e-mail address or the name is taken.
    fn create_user<'a>(&'a self, user: &'a User) -> Fut<'a, User>;

    fn user<'a>(&'a self, id: i64) -> Fut<'a, Option<User>>;

    fn user_by_email<'a>(&'a self, email: &'a str) -> Fut<'a, Option<User>>;

    fn user_by_name<'a>(&'a self, name: &'a str) -> Fut<'a, Option<User>>;

    fn create_token<'a>(&'a self, token: &'a Token) -> Fut<'a, ()>;

    fn token<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Token>>;

    /// The tokens of an account, the newest first.
    fn tokens<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Token>>;

    /// Revokes a token of this account: `false` when it has no such token.
    fn delete_token<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool>;

    /// Notes when a token was last used.
    fn touch_token<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()>;

    /// Changes the password of an account and its session version (older sessions
    /// stop working).
    fn set_password<'a>(&'a self, user_id: i64, hash: &'a str, session_version: i64) -> Fut<'a, ()>;

    fn create_session<'a>(&'a self, session: &'a Session) -> Fut<'a, ()>;

    fn session<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Session>>;

    /// The sessions of an account, the most recently seen first.
    fn sessions<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Session>>;

    /// Notes when a session was last seen.
    fn touch_session<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()>;

    /// Ends a session of this account: `false` when it has no such session.
    fn delete_session<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool>;

    /// Ends every session of an account but `keep`: how many ended.
    fn delete_sessions<'a>(&'a self, user_id: i64, keep: Option<&'a str>) -> Fut<'a, usize>;

    /// [`StoreError::Conflict`] when the credential id is already registered.
    fn create_passkey<'a>(&'a self, passkey: &'a Passkey) -> Fut<'a, ()>;

    fn passkey<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Passkey>>;

    /// The passkeys of an account, the oldest first.
    fn passkeys<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Passkey>>;

    /// Removes a passkey of this account: `false` when it has no such passkey.
    fn delete_passkey<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool>;

    /// Notes a use of a passkey with its new counter, only if the counter went up (or
    /// both are 0, as with synced passkeys): `false` otherwise, nothing changed then.
    fn use_passkey<'a>(&'a self, id: &'a str, sign_count: i64, when: i64) -> Fut<'a, bool>;

    fn security<'a>(&'a self, user_id: i64) -> Fut<'a, Option<AccountSecurity>>;

    /// Creates or replaces the security settings of an account.
    fn put_security<'a>(&'a self, security: &'a AccountSecurity) -> Fut<'a, ()>;

    /// Notes that the TOTP code of `step` was used, only if no code of this step or a
    /// later one was: `false` otherwise (a code works once).
    fn use_totp_step<'a>(&'a self, user_id: i64, step: i64) -> Fut<'a, bool>;

    /// Replaces the recovery codes of an account (their SHA-256), all of them.
    fn set_recovery_codes<'a>(&'a self, user_id: i64, hashes: &'a [String]) -> Fut<'a, ()>;

    /// Uses a recovery code: `false` when the account has no such code (any more).
    fn use_recovery_code<'a>(&'a self, user_id: i64, hash: &'a str) -> Fut<'a, bool>;

    /// How many recovery codes an account has left.
    fn recovery_codes_left<'a>(&'a self, user_id: i64) -> Fut<'a, usize>;

    /// Notes an event, and keeps only the [`MAX_EVENTS`] newest of the account.
    fn add_event<'a>(&'a self, event: &'a SecurityEvent) -> Fut<'a, ()>;

    /// The events of an account, the newest first.
    fn events<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<SecurityEvent>>;
}

/// Whether a passkey may go from `stored` to `new` (WebAuthn § 7.2, step 22): the
/// counter only grows, unless the authenticator has none (both 0).
pub fn counter_ok(stored: i64, new: i64) -> bool {
    new > stored || (stored == 0 && new == 0)
}

/// The key of a version: the package and the version without its build metadata, which
/// does not make another version (`1.0.0+linux` is `1.0.0`).
pub fn release_key(name: &str, version: &str) -> String {
    let core = version.split('+').next().unwrap_or(version);
    format!("{name}@{core}")
}

/// Does `package` match every word (already in lower case)?
pub fn matches(package: &Package, words: &[String]) -> bool {
    let name = package.name.to_lowercase();
    let description = package.description.to_lowercase();
    let keywords = package.keywords.join(" ").to_lowercase();
    words.iter().all(|w| name.contains(w.as_str()) || description.contains(w.as_str()) || keywords.contains(w.as_str()))
}
