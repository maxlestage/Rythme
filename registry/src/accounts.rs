//! Accounts, built on Paquets' auth and securite:
//!
//! - passwords hashed with Argon2id (`paquets::auth::PasswordHasher`) off the async
//!   threads, and chosen by the rules of NIST SP 800-63B (`PasswordPolicy`): 10
//!   characters or more, not a frequent one, not the name or the address of the account;
//! - failed logins and wrong second-factor codes throttled per account and address
//!   (`paquets::auth::LoginThrottle`: 5 failures, then 15 minutes);
//! - sessions: a row in the store (where, when, how) and a signed cookie (securite's
//!   `Signer`, HMAC-SHA256, `HttpOnly`, `SameSite=Lax`) that carries the account, its
//!   session version (a new password ends every session), the id of the session and a
//!   secret whose SHA-256 only is kept: a session ends when its row goes;
//! - two-factor authentication with an authenticator app (TOTP, RFC 6238: SHA-1, 6
//!   digits, 30 seconds, one step of drift, each code once), its secret encrypted with
//!   a key derived from `APP_KEY` (XChaCha20-Poly1305), and 10 recovery codes of 60 bits
//!   kept as SHA-256; between the password and the code, a signed cookie of 5 minutes;
//! - passkeys (`webauthn.rs`), whose challenges are kept here.
//!
//! API tokens are `rythme_<id>_<secret>`: 192 random bits of secret, shown once; the
//! store keeps the id and the SHA-256 of the whole token, compared in constant time.

use std::net::IpAddr;
use std::time::Duration;

use paquets::auth::{LoginThrottle, PasswordHasher, Totp};
use paquets::securite::crypt::Encrypter;
use paquets::securite::password_policy::{PasswordPolicy, Violation};
use paquets::securite::signing::Signer;
use paquets::vitesse::{Cookie, SameSite};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::i18n::Lang;
use crate::store::{Session, Token, User};
use crate::webauthn::Challenges;

/// The name of the session cookie.
pub const SESSION_COOKIE: &str = "rythme_registry_session";
/// The cookie between the password and the second factor.
pub const PENDING_COOKIE: &str = "rythme_registry_2fa";
/// How long a session lasts.
pub const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 3600);
/// How long the second step of a login waits for its code.
const PENDING_TTL: Duration = Duration::from_secs(5 * 60);
/// How long a TOTP secret being set up waits for its first code.
const SETUP_TTL: Duration = Duration::from_secs(15 * 60);
/// The prefix of API tokens.
pub const TOKEN_PREFIX: &str = "rythme_";
/// The name authenticator apps show for the codes.
pub const TOTP_ISSUER: &str = "Rythme packages";
/// How many recovery codes an account gets.
pub const RECOVERY_CODES: usize = 10;
/// The shortest password.
pub const MIN_PASSWORD: usize = 10;
/// The longest password (Argon2 of a huge one would be a denial of service).
pub const MAX_PASSWORD: usize = 256;
/// Frequent passwords, besides those securite refuses already.
const COMMON_PASSWORDS: &str = include_str!("../assets/common-passwords.txt");

/// Passwords, sessions, second factors and the throttle of failed attempts.
pub struct Accounts {
    hasher: PasswordHasher,
    pub throttle: LoginThrottle,
    session: Signer,
    pending: Signer,
    totp: Encrypter,
    /// The WebAuthn challenges given out.
    pub challenges: Challenges,
}

/// What a session cookie says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub user_id: i64,
    pub version: i64,
    pub session_id: String,
    pub secret: String,
}

impl Accounts {
    /// With the secret that signs the sessions (32 bytes or more: `APP_KEY`). `fast`:
    /// cheap password hashes, for the tests only.
    pub fn new(secret: &str, fast: bool) -> Accounts {
        // A key of its own for the TOTP secrets, derived from APP_KEY.
        let key: [u8; 32] = Sha256::new().chain_update(b"rythme-registry totp secrets\0").chain_update(secret.as_bytes()).finalize().into();
        Accounts {
            hasher: if fast { PasswordHasher::insecure_fast_for_tests() } else { PasswordHasher::new() },
            throttle: LoginThrottle::new(5, Duration::from_secs(15 * 60)),
            session: Signer::new(secret).purpose("rythme-registry-session"),
            pending: Signer::new(secret).purpose("rythme-registry-second-factor"),
            totp: Encrypter::new(&key).purpose("rythme-registry-totp"),
            challenges: Challenges::new(),
        }
    }

    /// The secret of `APP_KEY`, or a random one (sessions then end when the server
    /// stops).
    pub fn secret_from_env() -> String {
        match std::env::var("APP_KEY") {
            Ok(key) if key.trim().len() >= 32 => key.trim().to_owned(),
            _ => {
                eprintln!(
                    "rythme-registry: no APP_KEY of 32 bytes or more: a random key is used, so \
                     sessions end when the server restarts (set APP_KEY: `openssl rand -base64 48`)"
                );
                random_hex(32)
            }
        }
    }

    /// The Argon2id hash of a password.
    pub async fn hash(&self, password: &str) -> Result<String, String> {
        let hasher = self.hasher.clone();
        let password = password.to_owned();
        blocking(move || hasher.hash(&password).map_err(|e| e.to_string())).await
    }

    /// Whether `password` matches `hash`; without a hash (no such account, or an account
    /// with passkeys only), the same work is done, so that unknown addresses take as
    /// long as known ones.
    pub async fn verify(&self, password: &str, hash: Option<String>) -> bool {
        let hasher = self.hasher.clone();
        let password = password.to_owned();
        blocking(move || match hash.filter(|h| !h.is_empty()) {
            Some(hash) => hasher.verify(&password, &hash),
            None => hasher.verify_dummy(&password),
        })
        .await
    }

    /// The session cookie of `session`, whose secret is `secret`.
    pub fn session_cookie(&self, user: &User, session: &Session, secret: &str, secure: bool) -> Cookie {
        let claim = format!("{}:{}:{}:{secret}", user.id, user.session_version, session.id);
        cookie(SESSION_COOKIE, self.session.sign_with_ttl(&claim, SESSION_TTL), SESSION_TTL, secure)
    }

    /// What a valid session cookie says.
    pub fn session_claim(&self, cookie: &str) -> Option<Claim> {
        let claim = self.session.unsign(cookie).ok()?;
        let mut parts = claim.split(':');
        let claim = Claim {
            user_id: parts.next()?.parse().ok()?,
            version: parts.next()?.parse().ok()?,
            session_id: parts.next()?.to_owned(),
            secret: parts.next()?.to_owned(),
        };
        parts.next().is_none().then_some(claim)
    }

    /// The cookie of the second step of a login: this account, for 5 minutes.
    pub fn pending_cookie(&self, user: &User, secure: bool) -> Cookie {
        let claim = format!("{}:{}:{}", user.id, user.session_version, random_hex(8));
        cookie(PENDING_COOKIE, self.pending.sign_with_ttl(&claim, PENDING_TTL), PENDING_TTL, secure)
    }

    /// `(user id, session version)` of a valid cookie of the second step.
    pub fn pending_claim(&self, cookie: &str) -> Option<(i64, i64)> {
        let claim = self.pending.unsign(cookie).ok()?;
        let mut parts = claim.split(':');
        Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
    }

    /// A TOTP secret as stored: encrypted.
    pub fn seal_totp(&self, user_id: i64, secret: &str) -> String {
        self.totp.encrypt_in(&format!("totp:{user_id}"), secret.as_bytes(), None)
    }

    /// The TOTP of an account, from its stored secret.
    pub fn open_totp(&self, user_id: i64, sealed: &str) -> Option<Totp> {
        let secret = self.totp.decrypt_in(&format!("totp:{user_id}"), sealed).ok()?;
        Totp::from_base32(std::str::from_utf8(&secret).ok()?).ok()
    }

    /// A secret being set up, sealed for the form of the account page (15 minutes).
    pub fn seal_setup(&self, user_id: i64, secret: &str) -> String {
        self.totp.encrypt_in(&format!("totp-setup:{user_id}"), secret.as_bytes(), Some(SETUP_TTL))
    }

    /// The secret being set up, if the form is that account's and still fresh.
    pub fn open_setup(&self, user_id: i64, sealed: &str) -> Option<String> {
        let secret = self.totp.decrypt_in(&format!("totp-setup:{user_id}"), sealed).ok()?;
        let secret = String::from_utf8(secret).ok()?;
        Totp::from_base32(&secret).ok().map(|_| secret)
    }
}

/// A cookie of the registry: the whole site, never read by scripts, sent on same-site
/// requests and top-level navigations only.
fn cookie(name: &str, value: String, ttl: Duration, secure: bool) -> Cookie {
    Cookie::new(name, value).path("/").http_only(true).same_site(SameSite::Lax).secure(secure).max_age(ttl)
}

/// The cookie that deletes `name`.
pub fn removal(name: &str, secure: bool) -> Cookie {
    cookie(name, String::new(), Duration::ZERO, secure)
}

/// Runs slow work (Argon2) on tokio's blocking threads.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    match tokio::task::spawn_blocking(work).await {
        Ok(value) => value,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}

/// `n` random bytes, in hexadecimal.
pub fn random_hex(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    getrandom::fill(&mut bytes).expect("the system has no source of random numbers");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of a text, in hexadecimal.
pub fn sha256_hex(text: &str) -> String {
    rythme::sha256::hex(text.as_bytes())
}

/// Two texts compared in constant time.
fn same(a: &str, b: &str) -> bool {
    bool::from(a.as_bytes().ct_eq(b.as_bytes()))
}

// ----- sessions ----------------------------------------------------------------------------

/// A new session of `user_id`: the row to store and the secret of its cookie.
pub fn new_session(user_id: i64, device: String, ip: String, method: &str, now: i64) -> (Session, String) {
    let secret = random_hex(24);
    let session = Session {
        id: random_hex(12),
        user_id,
        hash: sha256_hex(&secret),
        created_at: now,
        last_seen_at: now,
        device,
        ip,
        method: method.to_owned(),
    };
    (session, secret)
}

/// Is the session of `claim` this stored one, and still young enough?
pub fn session_matches(claim: &Claim, stored: &Session, now: i64) -> bool {
    let young = now - stored.created_at <= i64::try_from(SESSION_TTL.as_secs()).unwrap_or(i64::MAX);
    stored.user_id == claim.user_id && same(&sha256_hex(&claim.secret), &stored.hash) && young
}

/// The browser and the system of a `User-Agent`, as `Browser|System` (either may be
/// empty): enough to tell one's devices apart, nothing more is kept.
pub fn device_of(user_agent: &str) -> String {
    let has = |s: &str| user_agent.contains(s);
    let browser = if has("Edg/") || has("EdgA/") || has("EdgiOS/") {
        "Edge"
    } else if has("OPR/") || has("Opera") {
        "Opera"
    } else if has("SamsungBrowser") {
        "Samsung Internet"
    } else if has("Firefox/") || has("FxiOS/") {
        "Firefox"
    } else if has("Chrome/") || has("CriOS/") || has("Chromium/") {
        "Chrome"
    } else if has("Safari/") && has("Version/") {
        "Safari"
    } else if user_agent.starts_with("rythme") {
        "Rythme"
    } else if has("curl/") {
        "curl"
    } else {
        ""
    };
    let system = if has("iPhone") || has("iPod") {
        "iOS"
    } else if has("iPad") {
        "iPadOS"
    } else if has("Android") {
        "Android"
    } else if has("CrOS") {
        "ChromeOS"
    } else if has("Mac OS X") || has("Macintosh") {
        "macOS"
    } else if has("Windows") {
        "Windows"
    } else if has("Linux") || has("X11") {
        "Linux"
    } else {
        ""
    };
    format!("{browser}|{system}")
}

/// A device in plain words: `Firefox on Windows`, `Firefox sur Windows`.
pub fn device_text(device: &str, lang: Lang) -> String {
    let (browser, system) = device.split_once('|').unwrap_or((device, ""));
    match (browser, system) {
        ("", "") => lang.t("Unknown device", "Appareil inconnu").to_owned(),
        (b, "") => b.to_owned(),
        ("", s) => s.to_owned(),
        (b, s) => format!("{b} {} {s}", lang.t("on", "sur")),
    }
}

/// An address, truncated: the network, never the device (`203.0.113.*`,
/// `2001:db8:85a3::/48`).
pub fn truncated_ip(ip: Option<IpAddr>) -> String {
    match ip.map(|ip| ip.to_canonical()) {
        Some(IpAddr::V4(v4)) => {
            let [a, b, c, _] = v4.octets();
            format!("{a}.{b}.{c}.*")
        }
        Some(IpAddr::V6(v6)) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}::/48", s[0], s[1], s[2])
        }
        None => String::new(),
    }
}

/// The id of a security event: the time first, so that ids sort like events.
pub fn event_id() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    format!("{nanos:024}{}", random_hex(4))
}

// ----- passwords ---------------------------------------------------------------------------

/// What is wrong with a new password, in `lang` (nothing: it may be used). It must have
/// 10 to 256 characters, not be a frequent password, nor contain the name or the
/// address of the account, nor be a run of repeated or consecutive characters.
pub fn password_problems(password: &str, name: &str, email: &str, lang: Lang) -> Vec<String> {
    let common = COMMON_PASSWORDS.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    let policy = PasswordPolicy::new().min_length(MIN_PASSWORD).max_length(MAX_PASSWORD).context([name, email]).blocklist(common);
    let Err(error) = policy.check(password) else {
        return Vec::new();
    };
    error
        .violations()
        .iter()
        .map(|v| match v {
            Violation::TooShort { min } => match lang {
                Lang::En => format!("The password needs {min} characters or more."),
                Lang::Fr => format!("Le mot de passe doit avoir {min} caractères ou plus."),
            },
            Violation::TooLong { max } => match lang {
                Lang::En => format!("The password can have {max} characters at most."),
                Lang::Fr => format!("Le mot de passe peut avoir {max} caractères au plus."),
            },
            Violation::Common => lang
                .t(
                    "This password is one of the most frequent ones: attackers try those first. Choose another one, a few words for example.",
                    "Ce mot de passe fait partie des plus fréquents : ce sont les premiers qu'on essaie. Choisissez-en un autre, quelques mots par exemple.",
                )
                .to_owned(),
            Violation::Context => lang
                .t(
                    "The password must not contain your public name or your e-mail address.",
                    "Le mot de passe ne doit contenir ni votre nom public ni votre adresse e-mail.",
                )
                .to_owned(),
            Violation::Repetitive => {
                lang.t("The password repeats the same few characters.", "Le mot de passe répète les mêmes quelques caractères.").to_owned()
            }
            Violation::Sequential => lang
                .t(
                    "The password is mostly a sequence, like 12345 or abcde.",
                    "Le mot de passe est surtout une suite, comme 12345 ou abcde.",
                )
                .to_owned(),
            _ => lang.t("Choose another password.", "Choisissez un autre mot de passe.").to_owned(),
        })
        .collect()
}

// ----- two-factor authentication -----------------------------------------------------------

/// A new TOTP secret, in base32 (160 random bits).
pub fn new_totp_secret() -> String {
    Totp::generate().secret_base32()
}

/// The `otpauth://` address of the QR code.
pub fn totp_uri(secret: &str, account: &str) -> Option<String> {
    Some(Totp::from_base32(secret).ok()?.provisioning_uri(TOTP_ISSUER, account))
}

/// The secret in groups of 4, to type it by hand.
pub fn grouped(secret: &str) -> String {
    secret.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).into_owned()).collect::<Vec<_>>().join(" ")
}

/// The time step a TOTP code is valid for at `now` (one step of drift either way); the
/// store then makes sure each step is used once.
pub fn totp_step(totp: &Totp, code: &str, now: i64) -> Option<i64> {
    let now = u64::try_from(now).ok()?;
    totp.verify_at(code, now).and_then(|step| i64::try_from(step).ok())
}

/// New recovery codes: `xxxx-xxxx-xxxx`, 12 characters of 32 (60 random bits), without
/// the letters that look like digits (`i`, `l`, `o`, and the digit `1`).
pub fn new_recovery_codes() -> Vec<String> {
    const ALPHABET: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz023456789";
    (0..RECOVERY_CODES)
        .map(|_| {
            let mut raw = [0u8; 12];
            getrandom::fill(&mut raw).expect("the system has no source of random numbers");
            let chars: Vec<char> = raw.iter().map(|b| char::from(ALPHABET[usize::from(b & 31)])).collect();
            chars.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")
        })
        .collect()
}

/// What the store keeps of a recovery code: the SHA-256 of the code without dashes,
/// spaces or capitals (as people type it).
pub fn hash_recovery_code(code: &str) -> String {
    let clean: String = code.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect();
    sha256_hex(&format!("rythme-registry recovery code:{clean}"))
}

/// Does this look like a recovery code (12 letters and digits)?
pub fn is_recovery_code(code: &str) -> bool {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).count() == 12
        && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == ' ')
}

// ----- API tokens --------------------------------------------------------------------------

/// A new API token: `(id, the whole token)`.
pub fn new_token() -> (String, String) {
    let id = random_hex(6);
    let token = format!("{TOKEN_PREFIX}{id}_{}", random_hex(24));
    (id, token)
}

/// The SHA-256 of a token, in hexadecimal: what the store keeps.
pub fn hash_token(token: &str) -> String {
    sha256_hex(token)
}

/// The id of a token as written: `rythme_<12 hex>_<48 hex>`.
pub fn token_id(token: &str) -> Option<&str> {
    let rest = token.strip_prefix(TOKEN_PREFIX)?;
    let (id, secret) = rest.split_once('_')?;
    let hex = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    (hex(id, 12) && hex(secret, 48)).then_some(id)
}

/// Does `token` match what the store keeps?
pub fn token_matches(token: &str, stored: &Token) -> bool {
    same(&hash_token(token), &stored.hash)
}

/// An e-mail address, lowercased, that looks like one.
pub fn clean_email(address: &str) -> Option<String> {
    let address = address.trim().to_lowercase();
    let (local, domain) = address.split_once('@')?;
    let ok = !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && address.len() <= 254
        && !address.chars().any(|c| c.is_whitespace() || c.is_control())
        && !domain.contains('@');
    ok.then_some(address)
}

/// A public name: 2 to 39 of `a-z 0-9 - _`, starting with a letter or a digit.
pub fn is_user_name(name: &str) -> bool {
    (2..=39).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        && name.bytes().next().is_some_and(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn accounts() -> Accounts {
        Accounts::new("a secret that is long enough for the tests ......", true)
    }

    fn user() -> User {
        User { id: 7, email: "ada@example.com".into(), name: "ada".into(), password_hash: String::new(), session_version: 2, created_at: 0 }
    }

    #[test]
    fn tokens_are_random_and_checked() {
        let (id, token) = new_token();
        assert_eq!(token_id(&token), Some(id.as_str()));
        assert_ne!(new_token().1, token);
        let stored = Token { id: id.clone(), user_id: 1, name: "ci".into(), hash: hash_token(&token), created_at: 0, last_used_at: None };
        assert!(token_matches(&token, &stored));
        let mut other = token.clone();
        other.pop();
        other.push(if token.ends_with('0') { '1' } else { '0' });
        assert!(!token_matches(&other, &stored));
        assert_eq!(token_id("rythme_xyz"), None);
        assert_eq!(token_id("Bearer abc"), None);
    }

    #[test]
    fn sessions_are_signed_and_stored() {
        let accounts = accounts();
        let user = user();
        let (session, secret) = new_session(7, "Firefox|Linux".into(), String::new(), "password", 1000);
        let cookie = accounts.session_cookie(&user, &session, &secret, false);
        let claim = accounts.session_claim(cookie.value()).unwrap();
        assert_eq!((claim.user_id, claim.version, claim.session_id.as_str()), (7, 2, session.id.as_str()));
        assert!(session_matches(&claim, &session, 2000));
        // Too old, another account, another secret.
        assert!(!session_matches(&claim, &session, 1000 + 31 * 24 * 3600));
        assert!(!session_matches(&claim, &Session { user_id: 8, ..session.clone() }, 2000));
        assert!(!session_matches(&Claim { secret: "0".repeat(48), ..claim.clone() }, &session, 2000));
        // Not signed, or signed for the second factor.
        assert_eq!(accounts.session_claim(&format!("7:2:{}:{secret}", session.id)), None);
        let pending = accounts.pending_cookie(&user, false);
        assert_eq!(accounts.session_claim(pending.value()), None);
        assert_eq!(accounts.pending_claim(pending.value()), Some((7, 2)));
        assert_eq!(accounts.pending_claim(cookie.value()), None);
    }

    #[test]
    fn totp_secrets_are_sealed() {
        let accounts = accounts();
        let secret = new_totp_secret();
        let sealed = accounts.seal_totp(7, &secret);
        assert!(!sealed.contains(&secret));
        let totp = accounts.open_totp(7, &sealed).unwrap();
        assert_eq!(totp.secret_base32(), secret);
        assert!(accounts.open_totp(8, &sealed).is_none(), "bound to the account");
        let setup = accounts.seal_setup(7, &secret);
        assert_eq!(accounts.open_setup(7, &setup), Some(secret.clone()));
        assert_eq!(accounts.open_setup(8, &setup), None);
        assert!(accounts.open_totp(7, &setup).is_none());
        let other = Accounts::new("another secret, long enough for the tests ........", true);
        assert!(other.open_totp(7, &sealed).is_none());
        assert_eq!(grouped("ABCDEFGHIJ"), "ABCD EFGH IJ");
        assert!(totp_uri(&secret, "ada@example.com").unwrap().starts_with("otpauth://totp/Rythme%20packages:ada%40example.com?secret="));
    }

    #[test]
    fn recovery_codes() {
        let codes = new_recovery_codes();
        assert_eq!(codes.len(), 10);
        for code in &codes {
            assert_eq!(code.len(), 14, "{code}");
            assert!(is_recovery_code(code));
            assert_eq!(hash_recovery_code(code), hash_recovery_code(&code.to_uppercase().replace('-', " ")));
        }
        let mut unique = codes.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), 10);
        assert!(!is_recovery_code("123456"));
    }

    #[test]
    fn devices_and_addresses() {
        let chrome_mac =
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
        assert_eq!(device_of(chrome_mac), "Chrome|macOS");
        let safari_iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
        assert_eq!(device_of(safari_iphone), "Safari|iOS");
        let edge =
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0";
        assert_eq!(device_of(edge), "Edge|Windows");
        assert_eq!(device_of("Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0"), "Firefox|Linux");
        assert_eq!(device_of(""), "|");
        assert_eq!(device_text("Firefox|Linux", Lang::Fr), "Firefox sur Linux");
        assert_eq!(device_text("Firefox|Linux", Lang::En), "Firefox on Linux");
        assert_eq!(device_text("|", Lang::En), "Unknown device");
        assert_eq!(truncated_ip("203.0.113.42".parse().ok()), "203.0.113.*");
        assert_eq!(truncated_ip("::ffff:203.0.113.42".parse().ok()), "203.0.113.*");
        assert_eq!(truncated_ip("2001:db8:85a3:8d3:1319:8a2e:370:7348".parse().ok()), "2001:db8:85a3::/48");
        assert_eq!(truncated_ip(None), "");
        assert!(event_id() < event_id());
    }

    #[test]
    fn addresses_and_names() {
        assert_eq!(clean_email(" Ada@Example.com "), Some("ada@example.com".into()));
        assert_eq!(clean_email("ada"), None);
        assert_eq!(clean_email("a@b"), None);
        assert!(is_user_name("ada") && is_user_name("ada-l_2"));
        assert!(!is_user_name("a") && !is_user_name("-ada") && !is_user_name("Ada"));
    }
}
