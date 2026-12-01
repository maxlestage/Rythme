//! Accounts, built on Paquets' auth: passwords hashed with Argon2id
//! (`paquets::auth::PasswordHasher`) off the async threads, failed logins throttled
//! per account and address (`paquets::auth::LoginThrottle`: 5 failures, then 15
//! minutes), and the session in a signed cookie (securite's `Signer`, HMAC-SHA256,
//! `HttpOnly`, `SameSite=Lax`), invalidated when the password changes.
//!
//! API tokens are `rythme_<id>_<secret>`: 192 random bits of secret, shown once; the
//! store keeps the id and the SHA-256 of the whole token, compared in constant time.

use std::time::Duration;

use paquets::auth::{LoginThrottle, PasswordHasher};
use paquets::securite::signing::Signer;
use paquets::vitesse::{Cookie, SameSite};
use subtle::ConstantTimeEq;

use crate::store::{Token, User};

/// The name of the session cookie.
pub const SESSION_COOKIE: &str = "rythme_registry_session";
/// How long a session lasts.
const SESSION_TTL: Duration = Duration::from_secs(30 * 24 * 3600);
/// The prefix of API tokens.
pub const TOKEN_PREFIX: &str = "rythme_";

/// Passwords, sessions and the throttle of failed logins.
pub struct Accounts {
    hasher: PasswordHasher,
    pub throttle: LoginThrottle,
    session: Signer,
}

impl Accounts {
    /// With the secret that signs the sessions (32 bytes or more: `APP_KEY`). `fast`:
    /// cheap password hashes, for the tests only.
    pub fn new(secret: &str, fast: bool) -> Accounts {
        Accounts {
            hasher: if fast { PasswordHasher::insecure_fast_for_tests() } else { PasswordHasher::new() },
            throttle: LoginThrottle::new(5, Duration::from_secs(15 * 60)),
            session: Signer::new(secret).purpose("rythme-registry-session"),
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

    /// Whether `password` matches `hash`; without a hash (no such account), the same
    /// work is done, so that unknown addresses take as long as known ones.
    pub async fn verify(&self, password: &str, hash: Option<String>) -> bool {
        let hasher = self.hasher.clone();
        let password = password.to_owned();
        blocking(move || match hash {
            Some(hash) => hasher.verify(&password, &hash),
            None => hasher.verify_dummy(&password),
        })
        .await
    }

    /// The session cookie of `user`.
    pub fn session_cookie(&self, user: &User, secure: bool) -> Cookie {
        let claim = format!("{}:{}", user.id, user.session_version);
        Cookie::new(SESSION_COOKIE, self.session.sign_with_ttl(&claim, SESSION_TTL))
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(secure)
            .max_age(SESSION_TTL)
    }

    /// `(user id, session version)` of a valid session cookie.
    pub fn session_claim(&self, cookie: &str) -> Option<(i64, i64)> {
        let claim = self.session.unsign(cookie).ok()?;
        let (id, version) = claim.split_once(':')?;
        Some((id.parse().ok()?, version.parse().ok()?))
    }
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

/// A new API token: `(id, the whole token)`.
pub fn new_token() -> (String, String) {
    let id = random_hex(6);
    let token = format!("{TOKEN_PREFIX}{id}_{}", random_hex(24));
    (id, token)
}

/// The SHA-256 of a token, in hexadecimal: what the store keeps.
pub fn hash_token(token: &str) -> String {
    rythme::sha256::hex(token.as_bytes())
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
    bool::from(hash_token(token).as_bytes().ct_eq(stored.hash.as_bytes()))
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
    fn sessions_are_signed() {
        let accounts = Accounts::new("a secret that is long enough for the tests ......", true);
        let user = User {
            id: 7,
            email: "ada@example.com".into(),
            name: "ada".into(),
            password_hash: String::new(),
            session_version: 2,
            created_at: 0,
        };
        let cookie = accounts.session_cookie(&user, false);
        assert_eq!(accounts.session_claim(cookie.value()), Some((7, 2)));
        assert_eq!(accounts.session_claim("7:2"), None);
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
