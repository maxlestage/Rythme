//! Nuage DB: the metadata in SQL tables (`POST /v1/sql`), the archives in the registry's
//! own bucket when it has one (`R2_*`, see `bucket.rs`), else in Nuage Files (`POST
//! /v1/files/<name>` gives a signed link to upload them to the bucket, `GET
//! /v1/files/<name>?link` a signed link to download them).
//!
//! Plain HTTPS with ureq (rustls), on tokio's blocking threads. The token of the Nuage
//! application (`NUAGE_TOKEN`) is only sent to `NUAGE_URL`, never to the bucket, never
//! written in a log or a message.
//!
//! The tables (created at startup with `CREATE TABLE IF NOT EXISTS`):
//!
//! ```sql
//! users          (id SERIAL PRIMARY KEY, email TEXT UNIQUE, name TEXT UNIQUE,
//!                 password_hash TEXT, session_version INTEGER, created_at BIGINT)
//! api_tokens     (id TEXT PRIMARY KEY, user_id BIGINT, name TEXT, hash TEXT,
//!                 created_at BIGINT, last_used_at BIGINT)
//! packages       (name TEXT PRIMARY KEY, description TEXT, license TEXT, repository TEXT,
//!                 keywords TEXT, authors TEXT, latest TEXT, created_at BIGINT, updated_at BIGINT)
//! package_owners (id TEXT PRIMARY KEY, package TEXT, user_id BIGINT, added_at BIGINT)
//! versions       (id TEXT PRIMARY KEY, package TEXT, version TEXT, checksum TEXT, size BIGINT,
//!                 published_at BIGINT, published_by BIGINT, yanked INTEGER, archive TEXT,
//!                 manifest TEXT, readme TEXT)
//! sessions       (id TEXT PRIMARY KEY, user_id BIGINT, hash TEXT, created_at BIGINT,
//!                 last_seen_at BIGINT, device TEXT, ip TEXT, method TEXT)
//! passkeys       (id TEXT PRIMARY KEY, user_id BIGINT, name TEXT, public_key TEXT,
//!                 algorithm INTEGER, sign_count BIGINT, transports TEXT, backed_up INTEGER,
//!                 created_at BIGINT, last_used_at BIGINT)
//! account_security (user_id BIGINT PRIMARY KEY, webauthn_handle TEXT UNIQUE,
//!                 totp_secret TEXT, totp_enabled_at BIGINT, totp_last_step BIGINT)
//! recovery_codes (id TEXT PRIMARY KEY, user_id BIGINT, hash TEXT, created_at BIGINT)
//! security_events (id TEXT PRIMARY KEY, user_id BIGINT, kind TEXT, detail TEXT, at BIGINT,
//!                 device TEXT, ip TEXT)
//! ```
//!
//! The security of accounts is in tables of their own, never in new columns of `users`:
//! `prepare` stays a list of `CREATE … IF NOT EXISTS`.
//!
//! `versions.id` is `name@version` without build metadata: the primary key makes a
//! version immutable even when two publications race.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use super::bucket::Bucket;
use super::{
    AccountSecurity, Archive, Fut, MAX_EVENTS, Owner, Package, Passkey, Release, SecurityEvent, Session, Store, StoreError, Texts, Token,
    User, release_key,
};

/// The statements run at startup. Each one can run again.
const SCHEMA: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS users (\
        id SERIAL PRIMARY KEY, \
        email TEXT NOT NULL UNIQUE, \
        name TEXT NOT NULL UNIQUE, \
        password_hash TEXT NOT NULL, \
        session_version INTEGER NOT NULL DEFAULT 0, \
        created_at BIGINT NOT NULL)",
    "CREATE TABLE IF NOT EXISTS api_tokens (\
        id TEXT PRIMARY KEY, \
        user_id BIGINT NOT NULL, \
        name TEXT NOT NULL, \
        hash TEXT NOT NULL, \
        created_at BIGINT NOT NULL, \
        last_used_at BIGINT)",
    "CREATE INDEX IF NOT EXISTS api_tokens_user ON api_tokens (user_id)",
    "CREATE TABLE IF NOT EXISTS packages (\
        name TEXT PRIMARY KEY, \
        description TEXT NOT NULL, \
        license TEXT NOT NULL, \
        repository TEXT, \
        keywords TEXT NOT NULL, \
        authors TEXT NOT NULL, \
        latest TEXT NOT NULL, \
        created_at BIGINT NOT NULL, \
        updated_at BIGINT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS packages_updated ON packages (updated_at)",
    "CREATE TABLE IF NOT EXISTS package_owners (\
        id TEXT PRIMARY KEY, \
        package TEXT NOT NULL, \
        user_id BIGINT NOT NULL, \
        added_at BIGINT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS package_owners_package ON package_owners (package)",
    "CREATE TABLE IF NOT EXISTS versions (\
        id TEXT PRIMARY KEY, \
        package TEXT NOT NULL, \
        version TEXT NOT NULL, \
        checksum TEXT NOT NULL, \
        size BIGINT NOT NULL, \
        published_at BIGINT NOT NULL, \
        published_by BIGINT NOT NULL, \
        yanked INTEGER NOT NULL DEFAULT 0, \
        archive TEXT NOT NULL, \
        manifest TEXT NOT NULL, \
        readme TEXT)",
    "CREATE INDEX IF NOT EXISTS versions_package ON versions (package)",
    "CREATE TABLE IF NOT EXISTS sessions (\
        id TEXT PRIMARY KEY, \
        user_id BIGINT NOT NULL, \
        hash TEXT NOT NULL, \
        created_at BIGINT NOT NULL, \
        last_seen_at BIGINT NOT NULL, \
        device TEXT NOT NULL, \
        ip TEXT NOT NULL, \
        method TEXT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS sessions_user ON sessions (user_id)",
    "CREATE TABLE IF NOT EXISTS passkeys (\
        id TEXT PRIMARY KEY, \
        user_id BIGINT NOT NULL, \
        name TEXT NOT NULL, \
        public_key TEXT NOT NULL, \
        algorithm INTEGER NOT NULL, \
        sign_count BIGINT NOT NULL DEFAULT 0, \
        transports TEXT NOT NULL, \
        backed_up INTEGER NOT NULL DEFAULT 0, \
        created_at BIGINT NOT NULL, \
        last_used_at BIGINT)",
    "CREATE INDEX IF NOT EXISTS passkeys_user ON passkeys (user_id)",
    "CREATE TABLE IF NOT EXISTS account_security (\
        user_id BIGINT PRIMARY KEY, \
        webauthn_handle TEXT NOT NULL UNIQUE, \
        totp_secret TEXT, \
        totp_enabled_at BIGINT, \
        totp_last_step BIGINT)",
    "CREATE TABLE IF NOT EXISTS recovery_codes (\
        id TEXT PRIMARY KEY, \
        user_id BIGINT NOT NULL, \
        hash TEXT NOT NULL, \
        created_at BIGINT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS recovery_codes_user ON recovery_codes (user_id)",
    "CREATE TABLE IF NOT EXISTS security_events (\
        id TEXT PRIMARY KEY, \
        user_id BIGINT NOT NULL, \
        kind TEXT NOT NULL, \
        detail TEXT NOT NULL, \
        at BIGINT NOT NULL, \
        device TEXT NOT NULL, \
        ip TEXT NOT NULL)",
    "CREATE INDEX IF NOT EXISTS security_events_user ON security_events (user_id)",
];

const PACKAGE_COLUMNS: &str = "name, description, license, repository, keywords, authors, latest, created_at, updated_at";
const RELEASE_COLUMNS: &str = "package, version, checksum, size, published_at, published_by, yanked";

/// The HTTP side: one agent (its connections are reused), the address and the token.
struct Client {
    url: String,
    token: String,
    agent: ureq::Agent,
    /// The registry's own bucket for the archives; Nuage Files without it.
    bucket: Option<Bucket>,
}

impl Client {
    /// `POST /v1/sql`: the JSON answer, or the error it describes.
    fn post_sql(&self, body: &Value) -> Result<Value, StoreError> {
        // A write that met another commit (`conflict`) is tried again, twice.
        let mut attempt = 0;
        loop {
            attempt += 1;
            let mut res = self
                .agent
                .post(format!("{}/v1/sql", self.url))
                .header("Authorization", format!("Bearer {}", self.token))
                .send_json(body)
                .map_err(|e| StoreError::Backend(format!("Nuage DB unreachable: {e}")))?;
            let status = res.status().as_u16();
            let answer: Value = res
                .body_mut()
                .with_config()
                .limit(64 * 1024 * 1024)
                .read_json()
                .map_err(|e| StoreError::Backend(format!("Nuage DB answer: {e}")))?;
            if (200..300).contains(&status) && answer.get("error").is_none() {
                return Ok(answer);
            }
            let kind = answer["error"]["kind"].as_str().unwrap_or("").to_owned();
            let message = answer["error"]["message"].as_str().unwrap_or("").to_owned();
            match kind.as_str() {
                "unique_violation" => return Err(StoreError::Conflict(message)),
                "conflict" if attempt < 3 => std::thread::sleep(Duration::from_millis(20)),
                _ => {
                    return Err(StoreError::Backend(format!("Nuage DB {status} {kind}: {message}")));
                }
            }
        }
    }

    /// One statement with `?` parameters.
    fn sql(&self, sql: &str, params: Vec<Value>) -> Result<Value, StoreError> {
        self.post_sql(&json!({ "sql": sql, "params": params }))
    }

    /// Several statements, in one transaction: all of them or none.
    fn batch(&self, statements: &[(&str, Vec<Value>)]) -> Result<Value, StoreError> {
        let statements: Vec<Value> = statements.iter().map(|(sql, params)| json!({ "sql": sql, "params": params })).collect();
        self.post_sql(&json!({ "statements": statements }))
    }

    /// The rows of a `SELECT`.
    fn rows(&self, sql: &str, params: Vec<Value>) -> Result<Vec<Value>, StoreError> {
        let answer = self.sql(sql, params)?;
        Ok(answer["rows"].as_array().cloned().unwrap_or_default())
    }

    /// A request to `/v1/files/<name>` with the token: the JSON answer.
    fn files(&self, method: &str, name: &str, query: &str) -> Result<Value, StoreError> {
        let url = format!("{}/v1/files/{name}{query}", self.url);
        let auth = format!("Bearer {}", self.token);
        let res = match method {
            "POST" => self.agent.post(&url).header("Authorization", &auth).send_empty(),
            "DELETE" => self.agent.delete(&url).header("Authorization", &auth).call(),
            _ => self.agent.get(&url).header("Authorization", &auth).call(),
        };
        let mut res = res.map_err(|e| StoreError::Backend(format!("Nuage Files unreachable: {e}")))?;
        let status = res.status().as_u16();
        let answer: Value = res.body_mut().read_json().map_err(|e| StoreError::Backend(format!("Nuage Files answer: {e}")))?;
        if (200..300).contains(&status) && answer.get("error").is_none() {
            Ok(answer)
        } else {
            Err(StoreError::Backend(format!(
                "Nuage Files {status} {}: {}",
                answer["error"]["kind"].as_str().unwrap_or(""),
                answer["error"]["message"].as_str().unwrap_or("")
            )))
        }
    }

    /// Uploads an archive: to the registry's bucket, or through Nuage Files (a signed
    /// link from Nuage, then the bytes to its bucket, without the token).
    fn upload(&self, name: &str, bytes: &[u8]) -> Result<(), StoreError> {
        if let Some(bucket) = &self.bucket {
            return bucket.put(name, bytes);
        }
        let link = self.files("POST", name, "")?;
        let url = link["url"].as_str().ok_or_else(|| StoreError::Backend("Nuage Files gave no upload link".into()))?;
        let res = self
            .agent
            .put(url)
            .header("Content-Type", "application/gzip")
            .send(bytes)
            .map_err(|e| StoreError::Backend(format!("bucket unreachable: {e}")))?;
        let status = res.status().as_u16();
        if (200..300).contains(&status) { Ok(()) } else { Err(StoreError::Backend(format!("the bucket refused the upload: {status}"))) }
    }

    /// Deletes an archive (one a refused publication left behind).
    fn remove(&self, name: &str) -> Result<(), StoreError> {
        match &self.bucket {
            Some(bucket) => bucket.delete(name),
            None => self.files("DELETE", name, "").map(|_| ()),
        }
    }

    /// A signed link to download a file.
    fn link(&self, name: &str) -> Result<String, StoreError> {
        if let Some(bucket) = &self.bucket {
            return Ok(bucket.download_link(name));
        }
        let link = self.files("GET", name, "?link")?;
        link["url"].as_str().map(str::to_owned).ok_or_else(|| StoreError::Backend("Nuage Files gave no download link".into()))
    }
}

/// The store of Nuage DB.
pub struct NuageStore {
    client: Arc<Client>,
}

impl NuageStore {
    /// A store for the Nuage application of `url` (`https://…`) and `token`, with the
    /// archives in `bucket` (or in Nuage Files).
    pub fn new(url: &str, token: &str, bucket: Option<Bucket>) -> Result<NuageStore, String> {
        let url = url.trim().trim_end_matches('/').to_owned();
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err("NUAGE_URL must be the address of a Nuage DB server (https://…)".into());
        }
        if token.trim().is_empty() {
            return Err("NUAGE_TOKEN is empty: give the token of the Nuage application".into());
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent("rythme-registry")
            .build()
            .into();
        Ok(NuageStore { client: Arc::new(Client { url, token: token.trim().to_owned(), agent, bucket }) })
    }

    /// Runs `work` with the client on a blocking thread.
    fn run<'a, T, F>(&'a self, work: F) -> Fut<'a, T>
    where
        T: Send + 'static,
        F: FnOnce(&Client) -> Result<T, StoreError> + Send + 'static,
    {
        let client = self.client.clone();
        Box::pin(
            async move { tokio::task::spawn_blocking(move || work(&client)).await.map_err(|e| StoreError::Backend(format!("task: {e}")))? },
        )
    }
}

/// The name of an archive in Nuage Files: letters, digits, `.`, `_`, `-` and `/`. The
/// version may hold `+` (build metadata), written `_` (a build never has `_`). The
/// start of the checksum makes each upload its own file: a refused publication never
/// replaces the archive of a version already there.
pub fn file_name(name: &str, version: &str, checksum: &str) -> String {
    let version: String = version.chars().map(|c| if c == '+' { '_' } else { c }).collect();
    let digest = checksum.strip_prefix("sha256:").unwrap_or(checksum);
    let short: String = digest.chars().take(16).collect();
    format!("packages/{name}/{name}-{version}-{short}.tar.gz")
}

fn text(row: &Value, key: &str) -> String {
    match &row[key] {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn int(row: &Value, key: &str) -> i64 {
    match &row[key] {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Value::String(s) => s.trim().parse().unwrap_or(0),
        Value::Bool(b) => i64::from(*b),
        _ => 0,
    }
}

fn list(row: &Value, key: &str) -> Vec<String> {
    serde_json::from_str(&text(row, key)).unwrap_or_default()
}

fn package_of(row: &Value) -> Package {
    let repository = text(row, "repository");
    Package {
        name: text(row, "name"),
        description: text(row, "description"),
        license: text(row, "license"),
        repository: (!repository.is_empty()).then_some(repository),
        keywords: list(row, "keywords"),
        authors: list(row, "authors"),
        latest: text(row, "latest"),
        created_at: int(row, "created_at"),
        updated_at: int(row, "updated_at"),
    }
}

fn package_params(p: &Package) -> Vec<Value> {
    vec![
        json!(p.name),
        json!(p.description),
        json!(p.license),
        json!(p.repository),
        json!(serde_json::to_string(&p.keywords).unwrap_or_else(|_| "[]".into())),
        json!(serde_json::to_string(&p.authors).unwrap_or_else(|_| "[]".into())),
        json!(p.latest),
        json!(p.created_at),
        json!(p.updated_at),
    ]
}

fn release_of(row: &Value) -> Release {
    Release {
        package: text(row, "package"),
        version: text(row, "version"),
        checksum: text(row, "checksum"),
        size: u64::try_from(int(row, "size")).unwrap_or(0),
        published_at: int(row, "published_at"),
        published_by: int(row, "published_by"),
        yanked: int(row, "yanked") != 0,
    }
}

fn user_of(row: &Value) -> User {
    User {
        id: int(row, "id"),
        email: text(row, "email"),
        name: text(row, "name"),
        password_hash: text(row, "password_hash"),
        session_version: int(row, "session_version"),
        created_at: int(row, "created_at"),
    }
}

fn token_of(row: &Value) -> Token {
    let last = &row["last_used_at"];
    Token {
        id: text(row, "id"),
        user_id: int(row, "user_id"),
        name: text(row, "name"),
        hash: text(row, "hash"),
        created_at: int(row, "created_at"),
        last_used_at: (!last.is_null()).then(|| int(row, "last_used_at")),
    }
}

const USER_COLUMNS: &str = "id, email, name, password_hash, session_version, created_at";
const SESSION_COLUMNS: &str = "id, user_id, hash, created_at, last_seen_at, device, ip, method";
const PASSKEY_COLUMNS: &str = "id, user_id, name, public_key, algorithm, sign_count, transports, backed_up, created_at, last_used_at";
const SECURITY_COLUMNS: &str = "user_id, webauthn_handle, totp_secret, totp_enabled_at, totp_last_step";
const EVENT_COLUMNS: &str = "id, user_id, kind, detail, at, device, ip";

/// An integer column that may be `NULL`.
fn maybe_int(row: &Value, key: &str) -> Option<i64> {
    (!row[key].is_null()).then(|| int(row, key))
}

fn session_of(row: &Value) -> Session {
    Session {
        id: text(row, "id"),
        user_id: int(row, "user_id"),
        hash: text(row, "hash"),
        created_at: int(row, "created_at"),
        last_seen_at: int(row, "last_seen_at"),
        device: text(row, "device"),
        ip: text(row, "ip"),
        method: text(row, "method"),
    }
}

fn passkey_of(row: &Value) -> Passkey {
    Passkey {
        id: text(row, "id"),
        user_id: int(row, "user_id"),
        name: text(row, "name"),
        public_key: text(row, "public_key"),
        algorithm: int(row, "algorithm"),
        sign_count: int(row, "sign_count"),
        transports: text(row, "transports"),
        backed_up: int(row, "backed_up") != 0,
        created_at: int(row, "created_at"),
        last_used_at: maybe_int(row, "last_used_at"),
    }
}

fn security_of(row: &Value) -> AccountSecurity {
    AccountSecurity {
        user_id: int(row, "user_id"),
        webauthn_handle: text(row, "webauthn_handle"),
        totp_secret: (!row["totp_secret"].is_null()).then(|| text(row, "totp_secret")).filter(|s| !s.is_empty()),
        totp_enabled_at: maybe_int(row, "totp_enabled_at"),
        totp_last_step: maybe_int(row, "totp_last_step"),
    }
}

fn event_of(row: &Value) -> SecurityEvent {
    SecurityEvent {
        id: text(row, "id"),
        user_id: int(row, "user_id"),
        kind: text(row, "kind"),
        detail: text(row, "detail"),
        at: int(row, "at"),
        device: text(row, "device"),
        ip: text(row, "ip"),
    }
}

impl Store for NuageStore {
    fn describe(&self) -> String {
        match &self.client.bucket {
            Some(bucket) => format!("Nuage DB at {}, archives in the bucket {}", self.client.url, bucket.describe()),
            None => format!("Nuage DB at {}, archives in Nuage Files", self.client.url),
        }
    }

    fn prepare(&self) -> Fut<'_, ()> {
        self.run(|c| {
            for statement in SCHEMA {
                c.sql(statement, Vec::new())?;
            }
            Ok(())
        })
    }

    fn search<'a>(&'a self, words: &'a [String], limit: usize) -> Fut<'a, Vec<Package>> {
        let words = words.to_vec();
        self.run(move |c| {
            let mut sql = format!("SELECT {PACKAGE_COLUMNS} FROM packages WHERE 1 = 1");
            let mut params = Vec::new();
            for w in &words {
                sql.push_str(
                    " AND (instr(lower(name), ?) > 0 OR instr(lower(description), ?) > 0 \
                     OR instr(lower(keywords), ?) > 0)",
                );
                params.extend([json!(w), json!(w), json!(w)]);
            }
            sql.push_str(" ORDER BY updated_at DESC, name ASC LIMIT ?");
            params.push(json!(limit));
            Ok(c.rows(&sql, params)?.iter().map(package_of).collect())
        })
    }

    fn package<'a>(&'a self, name: &'a str) -> Fut<'a, Option<Package>> {
        let name = name.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {PACKAGE_COLUMNS} FROM packages WHERE name = ?");
            Ok(c.rows(&sql, vec![json!(name)])?.first().map(package_of))
        })
    }

    fn create_package<'a>(&'a self, package: &'a Package, owner: i64) -> Fut<'a, bool> {
        let package = package.clone();
        self.run(move |c| {
            let insert = format!("INSERT INTO packages ({PACKAGE_COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)");
            let owner_row = vec![json!(format!("{}:{owner}", package.name)), json!(package.name), json!(owner), json!(package.created_at)];
            let statements = [
                (insert.as_str(), package_params(&package)),
                ("INSERT INTO package_owners (id, package, user_id, added_at) VALUES (?, ?, ?, ?)", owner_row),
            ];
            match c.batch(&statements) {
                Ok(_) => Ok(true),
                Err(StoreError::Conflict(_)) => Ok(false),
                Err(e) => Err(e),
            }
        })
    }

    fn update_package<'a>(&'a self, package: &'a Package) -> Fut<'a, ()> {
        let package = package.clone();
        self.run(move |c| {
            let mut params = package_params(&package);
            let name = params.remove(0);
            params.push(name);
            c.sql(
                "UPDATE packages SET description = ?, license = ?, repository = ?, keywords = ?, \
                 authors = ?, latest = ?, created_at = ?, updated_at = ? WHERE name = ?",
                params,
            )?;
            Ok(())
        })
    }

    fn owners<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Owner>> {
        let name = name.to_owned();
        self.run(move |c| {
            let rows = c.rows(
                "SELECT o.user_id AS user_id, u.name AS name FROM package_owners o \
                 LEFT JOIN users u ON u.id = o.user_id WHERE o.package = ? \
                 ORDER BY o.added_at ASC, o.user_id ASC",
                vec![json!(name)],
            )?;
            Ok(rows.iter().map(|r| Owner { user_id: int(r, "user_id"), name: text(r, "name") }).collect())
        })
    }

    fn releases<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Release>> {
        let name = name.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {RELEASE_COLUMNS} FROM versions WHERE package = ?");
            Ok(c.rows(&sql, vec![json!(name)])?.iter().map(release_of).collect())
        })
    }

    fn add_release<'a>(&'a self, release: &'a Release, texts: &'a Texts, archive: &'a [u8]) -> Fut<'a, ()> {
        let (release, texts, archive) = (release.clone(), texts.clone(), archive.to_vec());
        self.run(move |c| {
            let key = release_key(&release.package, &release.version);
            let file = file_name(&release.package, &release.version, &release.checksum);
            c.upload(&file, &archive)?;
            let inserted = c.sql(
                "INSERT INTO versions (id, package, version, checksum, size, published_at, \
                 published_by, yanked, archive, manifest, readme) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                vec![
                    json!(key),
                    json!(release.package),
                    json!(release.version),
                    json!(release.checksum),
                    json!(release.size),
                    json!(release.published_at),
                    json!(release.published_by),
                    json!(i64::from(release.yanked)),
                    json!(file),
                    json!(texts.manifest),
                    json!(texts.readme),
                ],
            );
            if let Err(StoreError::Conflict(message)) = inserted {
                // Someone published this version first: remove this upload, unless it
                // is the very file of that version (the same bytes).
                let kept = c.rows("SELECT archive FROM versions WHERE id = ?", vec![json!(key)])?;
                if kept.first().is_none_or(|r| text(r, "archive") != file) {
                    let _ = c.remove(&file);
                }
                return Err(StoreError::Conflict(message));
            }
            inserted.map(|_| ())
        })
    }

    fn texts<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Texts>> {
        let (key, version) = (release_key(name, version), version.to_owned());
        self.run(move |c| {
            let rows = c.rows("SELECT manifest, readme FROM versions WHERE id = ? AND version = ?", vec![json!(key), json!(version)])?;
            Ok(rows.first().map(|r| Texts { manifest: text(r, "manifest"), readme: (!r["readme"].is_null()).then(|| text(r, "readme")) }))
        })
    }

    fn set_yanked<'a>(&'a self, name: &'a str, version: &'a str, yanked: bool) -> Fut<'a, bool> {
        let (key, version) = (release_key(name, version), version.to_owned());
        self.run(move |c| {
            let answer = c.sql(
                "UPDATE versions SET yanked = ? WHERE id = ? AND version = ?",
                vec![json!(i64::from(yanked)), json!(key), json!(version)],
            )?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn archive<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Archive>> {
        let (key, version) = (release_key(name, version), version.to_owned());
        self.run(move |c| {
            let rows = c.rows("SELECT archive FROM versions WHERE id = ? AND version = ?", vec![json!(key), json!(version)])?;
            match rows.first() {
                Some(row) => Ok(Some(Archive::Link(c.link(&text(row, "archive"))?))),
                None => Ok(None),
            }
        })
    }

    fn create_user<'a>(&'a self, user: &'a User) -> Fut<'a, User> {
        let user = user.clone();
        self.run(move |c| {
            let answer = c.sql(
                "INSERT INTO users (email, name, password_hash, session_version, created_at) \
                 VALUES (?, ?, ?, ?, ?)",
                vec![json!(user.email), json!(user.name), json!(user.password_hash), json!(user.session_version), json!(user.created_at)],
            )?;
            let mut id = int(&answer, "last_insert_id");
            if id == 0 {
                let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE email = ?");
                id = c.rows(&sql, vec![json!(user.email)])?.first().map_or(0, |r| int(r, "id"));
            }
            Ok(User { id, ..user })
        })
    }

    fn user<'a>(&'a self, id: i64) -> Fut<'a, Option<User>> {
        self.run(move |c| {
            let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE id = ?");
            Ok(c.rows(&sql, vec![json!(id)])?.first().map(user_of))
        })
    }

    fn user_by_email<'a>(&'a self, email: &'a str) -> Fut<'a, Option<User>> {
        let email = email.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE email = ?");
            Ok(c.rows(&sql, vec![json!(email)])?.first().map(user_of))
        })
    }

    fn user_by_name<'a>(&'a self, name: &'a str) -> Fut<'a, Option<User>> {
        let name = name.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {USER_COLUMNS} FROM users WHERE name = ?");
            Ok(c.rows(&sql, vec![json!(name)])?.first().map(user_of))
        })
    }

    fn create_token<'a>(&'a self, token: &'a Token) -> Fut<'a, ()> {
        let token = token.clone();
        self.run(move |c| {
            c.sql(
                "INSERT INTO api_tokens (id, user_id, name, hash, created_at, last_used_at) \
                 VALUES (?, ?, ?, ?, ?, ?)",
                vec![
                    json!(token.id),
                    json!(token.user_id),
                    json!(token.name),
                    json!(token.hash),
                    json!(token.created_at),
                    json!(token.last_used_at),
                ],
            )?;
            Ok(())
        })
    }

    fn token<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Token>> {
        let id = id.to_owned();
        self.run(move |c| {
            let rows = c.rows("SELECT id, user_id, name, hash, created_at, last_used_at FROM api_tokens WHERE id = ?", vec![json!(id)])?;
            Ok(rows.first().map(token_of))
        })
    }

    fn tokens<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Token>> {
        self.run(move |c| {
            let rows = c.rows(
                "SELECT id, user_id, name, hash, created_at, last_used_at FROM api_tokens \
                 WHERE user_id = ? ORDER BY created_at DESC, id ASC",
                vec![json!(user_id)],
            )?;
            Ok(rows.iter().map(token_of).collect())
        })
    }

    fn delete_token<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let id = id.to_owned();
        self.run(move |c| {
            let answer = c.sql("DELETE FROM api_tokens WHERE id = ? AND user_id = ?", vec![json!(id), json!(user_id)])?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn touch_token<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()> {
        let id = id.to_owned();
        self.run(move |c| {
            c.sql("UPDATE api_tokens SET last_used_at = ? WHERE id = ?", vec![json!(when), json!(id)])?;
            Ok(())
        })
    }

    fn set_password<'a>(&'a self, user_id: i64, hash: &'a str, session_version: i64) -> Fut<'a, ()> {
        let hash = hash.to_owned();
        self.run(move |c| {
            c.sql(
                "UPDATE users SET password_hash = ?, session_version = ? WHERE id = ?",
                vec![json!(hash), json!(session_version), json!(user_id)],
            )?;
            Ok(())
        })
    }

    fn create_session<'a>(&'a self, session: &'a Session) -> Fut<'a, ()> {
        let s = session.clone();
        self.run(move |c| {
            let sql = format!("INSERT INTO sessions ({SESSION_COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?)");
            c.sql(
                &sql,
                vec![
                    json!(s.id),
                    json!(s.user_id),
                    json!(s.hash),
                    json!(s.created_at),
                    json!(s.last_seen_at),
                    json!(s.device),
                    json!(s.ip),
                    json!(s.method),
                ],
            )?;
            Ok(())
        })
    }

    fn session<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Session>> {
        let id = id.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE id = ?");
            Ok(c.rows(&sql, vec![json!(id)])?.first().map(session_of))
        })
    }

    fn sessions<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Session>> {
        self.run(move |c| {
            let sql = format!("SELECT {SESSION_COLUMNS} FROM sessions WHERE user_id = ? ORDER BY last_seen_at DESC, id ASC");
            Ok(c.rows(&sql, vec![json!(user_id)])?.iter().map(session_of).collect())
        })
    }

    fn touch_session<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()> {
        let id = id.to_owned();
        self.run(move |c| {
            c.sql("UPDATE sessions SET last_seen_at = ? WHERE id = ?", vec![json!(when), json!(id)])?;
            Ok(())
        })
    }

    fn delete_session<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let id = id.to_owned();
        self.run(move |c| {
            let answer = c.sql("DELETE FROM sessions WHERE id = ? AND user_id = ?", vec![json!(id), json!(user_id)])?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn delete_sessions<'a>(&'a self, user_id: i64, keep: Option<&'a str>) -> Fut<'a, usize> {
        let keep = keep.map(str::to_owned);
        self.run(move |c| {
            let answer = match keep {
                Some(keep) => c.sql("DELETE FROM sessions WHERE user_id = ? AND id <> ?", vec![json!(user_id), json!(keep)])?,
                None => c.sql("DELETE FROM sessions WHERE user_id = ?", vec![json!(user_id)])?,
            };
            Ok(usize::try_from(int(&answer, "rows_affected")).unwrap_or(0))
        })
    }

    fn create_passkey<'a>(&'a self, passkey: &'a Passkey) -> Fut<'a, ()> {
        let p = passkey.clone();
        self.run(move |c| {
            let sql = format!("INSERT INTO passkeys ({PASSKEY_COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)");
            c.sql(
                &sql,
                vec![
                    json!(p.id),
                    json!(p.user_id),
                    json!(p.name),
                    json!(p.public_key),
                    json!(p.algorithm),
                    json!(p.sign_count),
                    json!(p.transports),
                    json!(i64::from(p.backed_up)),
                    json!(p.created_at),
                    json!(p.last_used_at),
                ],
            )?;
            Ok(())
        })
    }

    fn passkey<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Passkey>> {
        let id = id.to_owned();
        self.run(move |c| {
            let sql = format!("SELECT {PASSKEY_COLUMNS} FROM passkeys WHERE id = ?");
            Ok(c.rows(&sql, vec![json!(id)])?.first().map(passkey_of))
        })
    }

    fn passkeys<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Passkey>> {
        self.run(move |c| {
            let sql = format!("SELECT {PASSKEY_COLUMNS} FROM passkeys WHERE user_id = ? ORDER BY created_at ASC, id ASC");
            Ok(c.rows(&sql, vec![json!(user_id)])?.iter().map(passkey_of).collect())
        })
    }

    fn delete_passkey<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let id = id.to_owned();
        self.run(move |c| {
            let answer = c.sql("DELETE FROM passkeys WHERE id = ? AND user_id = ?", vec![json!(id), json!(user_id)])?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn use_passkey<'a>(&'a self, id: &'a str, sign_count: i64, when: i64) -> Fut<'a, bool> {
        let id = id.to_owned();
        self.run(move |c| {
            // The counter is checked by the update itself: two uses that race cannot
            // both pass with the same value.
            let answer = if sign_count == 0 {
                c.sql("UPDATE passkeys SET last_used_at = ? WHERE id = ? AND sign_count = 0", vec![json!(when), json!(id)])?
            } else {
                c.sql(
                    "UPDATE passkeys SET sign_count = ?, last_used_at = ? WHERE id = ? AND sign_count < ?",
                    vec![json!(sign_count), json!(when), json!(id), json!(sign_count)],
                )?
            };
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn security<'a>(&'a self, user_id: i64) -> Fut<'a, Option<AccountSecurity>> {
        self.run(move |c| {
            let sql = format!("SELECT {SECURITY_COLUMNS} FROM account_security WHERE user_id = ?");
            Ok(c.rows(&sql, vec![json!(user_id)])?.first().map(security_of))
        })
    }

    fn put_security<'a>(&'a self, security: &'a AccountSecurity) -> Fut<'a, ()> {
        let s = security.clone();
        self.run(move |c| {
            let update = || {
                c.sql(
                    "UPDATE account_security SET webauthn_handle = ?, totp_secret = ?, totp_enabled_at = ?, \
                     totp_last_step = ? WHERE user_id = ?",
                    vec![
                        json!(s.webauthn_handle),
                        json!(s.totp_secret),
                        json!(s.totp_enabled_at),
                        json!(s.totp_last_step),
                        json!(s.user_id),
                    ],
                )
            };
            if int(&update()?, "rows_affected") > 0 {
                return Ok(());
            }
            let sql = format!("INSERT INTO account_security ({SECURITY_COLUMNS}) VALUES (?, ?, ?, ?, ?)");
            let inserted = c.sql(
                &sql,
                vec![json!(s.user_id), json!(s.webauthn_handle), json!(s.totp_secret), json!(s.totp_enabled_at), json!(s.totp_last_step)],
            );
            match inserted {
                // Another request made the row in between: write over it.
                Err(StoreError::Conflict(_)) => update().map(|_| ()),
                other => other.map(|_| ()),
            }
        })
    }

    fn use_totp_step<'a>(&'a self, user_id: i64, step: i64) -> Fut<'a, bool> {
        self.run(move |c| {
            let answer = c.sql(
                "UPDATE account_security SET totp_last_step = ? \
                 WHERE user_id = ? AND (totp_last_step IS NULL OR totp_last_step < ?)",
                vec![json!(step), json!(user_id), json!(step)],
            )?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn set_recovery_codes<'a>(&'a self, user_id: i64, hashes: &'a [String]) -> Fut<'a, ()> {
        let hashes = hashes.to_vec();
        self.run(move |c| {
            let now = crate::time::now();
            let mut statements: Vec<(&str, Vec<Value>)> = vec![("DELETE FROM recovery_codes WHERE user_id = ?", vec![json!(user_id)])];
            for hash in &hashes {
                statements.push((
                    "INSERT INTO recovery_codes (id, user_id, hash, created_at) VALUES (?, ?, ?, ?)",
                    vec![json!(format!("{user_id}:{hash}")), json!(user_id), json!(hash), json!(now)],
                ));
            }
            c.batch(&statements)?;
            Ok(())
        })
    }

    fn use_recovery_code<'a>(&'a self, user_id: i64, hash: &'a str) -> Fut<'a, bool> {
        let hash = hash.to_owned();
        self.run(move |c| {
            // Deleting it is using it: two requests with the same code cannot both pass.
            let answer = c.sql("DELETE FROM recovery_codes WHERE user_id = ? AND hash = ?", vec![json!(user_id), json!(hash)])?;
            Ok(int(&answer, "rows_affected") > 0)
        })
    }

    fn recovery_codes_left<'a>(&'a self, user_id: i64) -> Fut<'a, usize> {
        self.run(move |c| {
            let rows = c.rows("SELECT id FROM recovery_codes WHERE user_id = ?", vec![json!(user_id)])?;
            Ok(rows.len())
        })
    }

    fn add_event<'a>(&'a self, event: &'a SecurityEvent) -> Fut<'a, ()> {
        let e = event.clone();
        self.run(move |c| {
            let sql = format!("INSERT INTO security_events ({EVENT_COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?)");
            c.sql(&sql, vec![json!(e.id), json!(e.user_id), json!(e.kind), json!(e.detail), json!(e.at), json!(e.device), json!(e.ip)])?;
            // Only the newest are kept.
            let rows = c.rows("SELECT id FROM security_events WHERE user_id = ? ORDER BY at DESC, id DESC", vec![json!(e.user_id)])?;
            let old: Vec<(&str, Vec<Value>)> =
                rows.iter().skip(MAX_EVENTS).map(|r| ("DELETE FROM security_events WHERE id = ?", vec![json!(text(r, "id"))])).collect();
            if !old.is_empty() {
                c.batch(&old)?;
            }
            Ok(())
        })
    }

    fn events<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<SecurityEvent>> {
        self.run(move |c| {
            let sql = format!("SELECT {EVENT_COLUMNS} FROM security_events WHERE user_id = ? ORDER BY at DESC, id DESC LIMIT ?");
            Ok(c.rows(&sql, vec![json!(user_id), json!(MAX_EVENTS)])?.iter().map(event_of).collect())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_schema_only_creates() {
        for statement in SCHEMA {
            assert!(
                statement.starts_with("CREATE TABLE IF NOT EXISTS") || statement.starts_with("CREATE INDEX IF NOT EXISTS"),
                "{statement}"
            );
        }
    }

    #[test]
    fn file_names_are_names_of_nuage_files() {
        let name = file_name("mathlib", "1.0.0+linux.x86-64", "sha256:0123456789abcdef0123");
        assert_eq!(name, "packages/mathlib/mathlib-1.0.0_linux.x86-64-0123456789abcdef.tar.gz");
        assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')));
    }

    #[test]
    fn addresses_are_checked() {
        assert!(NuageStore::new("data", "t", None).is_err());
        assert!(NuageStore::new("https://db.example.com", " ", None).is_err());
        assert!(NuageStore::new("https://db.example.com/", "t", None).is_ok());
    }
}
