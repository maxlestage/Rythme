//! The JSON API, version 1.
//!
//! | Request | Answer |
//! |---|---|
//! | `GET /api/v1/packages?q=WORDS` | the packages with every word in their name, description or keywords, newest first |
//! | `GET /api/v1/packages/{name}` | the package: metadata, owners, versions |
//! | `GET /api/v1/packages/{name}/{version}/archive` | the `.tar.gz` (a redirect to a signed link, or the bytes) |
//! | `PUT /api/v1/packages/{name}/{version}` | publishes a version: `Authorization: Bearer <token>`, the `.tar.gz` as body |
//! | `POST /api/v1/packages/{name}/{version}/yank` | withdraws a version (owners only) |
//! | `POST /api/v1/packages/{name}/{version}/unyank` | brings it back (owners only) |
//!
//! Errors are `{"error": "message", "code": "code"}` with the HTTP status.

use std::cmp::Ordering;

use paquets::prelude::*;
use rythme::semver::Version;
use serde_json::Value;

use crate::accounts;
use crate::archive::{self, MAX_ARCHIVE, Refusal};
use crate::server::{Registry, registry};
use crate::store::{Archive, Package, Release, StoreError, Texts, User};
use crate::time;

/// An error answer.
pub fn error(status: u16, code: &str, message: impl Into<String>) -> Response {
    Response::new().status(status).header("cache-control", "no-store").json(json!({ "error": message.into(), "code": code }))
}

fn refused(r: Refusal) -> Response {
    error(r.status, r.code, r.message)
}

/// A failure of the store: logged, and a generic answer.
fn unavailable(e: StoreError) -> Response {
    eprintln!("rythme-registry: {e}");
    error(503, "unavailable", "the registry cannot reach its storage right now: try again in a moment")
}

/// A JSON answer that anyone may read (CORS), not cached for long.
fn public_json(value: Value) -> Response {
    Response::new().header("cache-control", "public, max-age=30").header("access-control-allow-origin", "*").json(value)
}

/// The words of a search: lower case, at most 10, each at most 64 characters.
pub fn words(q: &str) -> Vec<String> {
    q.split_whitespace().map(|w| w.to_lowercase()).filter(|w| w.chars().count() <= 64).take(10).collect()
}

fn package_json(p: &Package) -> Value {
    json!({
        "name": p.name,
        "description": p.description,
        "latest": (!p.latest.is_empty()).then_some(&p.latest),
        "license": p.license,
        "repository": p.repository,
        "keywords": p.keywords,
        "authors": p.authors,
        "created_at": time::rfc3339(p.created_at),
        "updated_at": time::rfc3339(p.updated_at),
    })
}

/// `GET /api/v1/packages?q=WORDS&limit=N`.
pub async fn search(req: Request) -> Response {
    let reg = registry(&req);
    let words = words(&req.query("q").unwrap_or_default());
    let limit = req.query("limit").and_then(|l| l.parse::<usize>().ok()).unwrap_or(50).clamp(1, 100);
    match reg.store.search(&words, limit).await {
        Ok(found) => public_json(json!({
            "query": words.join(" "),
            "count": found.len(),
            "packages": found.iter().map(package_json).collect::<Vec<_>>(),
        })),
        Err(e) => unavailable(e),
    }
}

/// The versions of a package, the newest first (by semantic versioning).
pub fn sorted(mut releases: Vec<Release>) -> Vec<Release> {
    releases.sort_by(|a, b| compare(&b.version, &a.version));
    releases
}

fn compare(a: &str, b: &str) -> Ordering {
    match (Version::parse(a), Version::parse(b)) {
        (Some(a), Some(b)) => a.cmp(&b),
        _ => a.cmp(b),
    }
}

/// The version that `rythme add` would take: the newest that is not withdrawn,
/// a pre-release only when there is nothing else.
pub fn latest(releases: &[Release]) -> String {
    let live = releases.iter().filter(|r| !r.yanked);
    let stable = live
        .clone()
        .filter(|r| Version::parse(&r.version).is_some_and(|v| !v.is_prerelease()))
        .max_by(|a, b| compare(&a.version, &b.version));
    stable.or_else(|| live.max_by(|a, b| compare(&a.version, &b.version))).map(|r| r.version.clone()).unwrap_or_default()
}

fn release_json(r: &Release, name: &str) -> Value {
    json!({
        "version": r.version,
        "checksum": r.checksum,
        "published_at": time::rfc3339(r.published_at),
        "yanked": r.yanked,
        "size": r.size,
        "archive": format!("/api/v1/packages/{name}/{}/archive", r.version),
    })
}

/// `GET /api/v1/packages/{name}`.
pub async fn info(req: Request) -> Response {
    let reg = registry(&req);
    let name = req.param("name").unwrap_or("").to_owned();
    if !archive::is_name(&name) {
        return error(404, "not_found", format!("no package `{name}`"));
    }
    let package = match reg.store.package(&name).await {
        Ok(Some(p)) => p,
        Ok(None) => return error(404, "not_found", format!("no package `{name}`")),
        Err(e) => return unavailable(e),
    };
    let (owners, releases) = match (reg.store.owners(&name).await, reg.store.releases(&name).await) {
        (Ok(o), Ok(r)) => (o, r),
        (Err(e), _) | (_, Err(e)) => return unavailable(e),
    };
    let mut body = package_json(&package);
    body["owners"] = json!(owners.iter().map(|o| &o.name).collect::<Vec<_>>());
    body["versions"] = json!(sorted(releases).iter().map(|r| release_json(r, &name)).collect::<Vec<_>>());
    public_json(body)
}

/// `GET /api/v1/packages/{name}/{version}/archive`.
pub async fn download(req: Request) -> Response {
    let reg = registry(&req);
    let name = req.param("name").unwrap_or("").to_owned();
    let version = req.param("version").unwrap_or("").to_owned();
    let missing = || error(404, "not_found", format!("no version {version} of `{name}`"));
    if !archive::is_name(&name) || !archive::is_version(&version) {
        return missing();
    }
    let releases = match reg.store.releases(&name).await {
        Ok(r) => r,
        Err(e) => return unavailable(e),
    };
    let Some(release) = releases.into_iter().find(|r| r.version == version) else {
        return missing();
    };
    match reg.store.archive(&name, &version).await {
        Ok(Some(Archive::Bytes(bytes))) => Response::new()
            .header("content-type", "application/gzip")
            .header("content-disposition", format!("attachment; filename=\"{name}-{version}.tar.gz\""))
            .header("x-checksum", release.checksum)
            .header("cache-control", "public, max-age=86400, immutable")
            .send(bytes),
        Ok(Some(Archive::Link(url))) => {
            Response::new().status(307).header("location", url).header("x-checksum", release.checksum).header("cache-control", "no-store")
        }
        Ok(None) => missing(),
        Err(e) => unavailable(e),
    }
}

/// The account of the API token of the request, or the answer that refuses it.
pub async fn authenticate(req: &Request, reg: &Registry) -> Result<User, Response> {
    let refuse = |message: &str| Err(error(401, "unauthorized", message).header("www-authenticate", "Bearer"));
    let Some(header) = req.header("authorization") else {
        return refuse("an API token is needed: `Authorization: Bearer <token>` (make one on your account page)");
    };
    let token = header.strip_prefix("Bearer ").or_else(|| header.strip_prefix("bearer ")).unwrap_or("").trim();
    let Some(id) = accounts::token_id(token) else {
        return refuse("this API token is not valid");
    };
    let stored = match reg.store.token(id).await {
        Ok(t) => t,
        Err(e) => return Err(unavailable(e)),
    };
    let Some(stored) = stored.filter(|s| accounts::token_matches(token, s)) else {
        return refuse("this API token is not valid, or it was revoked");
    };
    let user = match reg.store.user(stored.user_id).await {
        Ok(Some(u)) => u,
        Ok(None) => return refuse("the account of this API token no longer exists"),
        Err(e) => return Err(unavailable(e)),
    };
    let now = time::now();
    if stored.last_used_at.is_none_or(|t| now - t > 60)
        && let Err(e) = reg.store.touch_token(&stored.id, now).await
    {
        eprintln!("rythme-registry: {e}");
    }
    Ok(user)
}

/// Is `user` an owner of `name`?
async fn owns(reg: &Registry, name: &str, user: &User) -> Result<bool, StoreError> {
    Ok(reg.store.owners(name).await?.iter().any(|o| o.user_id == user.id))
}

fn not_owner(name: &str) -> Response {
    error(403, "forbidden", format!("you are not an owner of `{name}`: only its owners publish and withdraw its versions"))
}

/// `PUT /api/v1/packages/{name}/{version}`: publishes a version.
pub async fn publish(req: Request) -> Response {
    let mut req = req;
    let reg = registry(&req);
    let name = req.param("name").unwrap_or("").to_owned();
    let version = req.param("version").unwrap_or("").to_owned();
    if !archive::is_name(&name) {
        return error(
            400,
            "bad_name",
            format!(
                "`{name}` cannot be the name of a package: a Rythme name in lower case (letters, digits, `_`, not a keyword), {} characters at most",
                archive::MAX_NAME
            ),
        );
    }
    if !archive::is_version(&version) {
        return error(400, "bad_version", format!("`{version}` is not a version of semantic versioning, like 1.2.0"));
    }
    let user = match authenticate(&req, reg).await {
        Ok(u) => u,
        Err(res) => return res,
    };
    // Before reading the body: someone else's package is refused at once.
    let existing = match reg.store.package(&name).await {
        Ok(p) => p,
        Err(e) => return unavailable(e),
    };
    if existing.is_some() {
        match owns(reg, &name, &user).await {
            Ok(true) => {}
            Ok(false) => return not_owner(&name),
            Err(e) => return unavailable(e),
        }
    }
    req.set_body_limit(MAX_ARCHIVE);
    let bytes = match req.bytes().await {
        Ok(b) => b.to_vec(),
        Err(e) if e.status().as_u16() == 413 => {
            return error(413, "too_big", format!("the archive is larger than {} MB", MAX_ARCHIVE / (1024 * 1024)));
        }
        Err(_) => return error(400, "bad_body", "the body could not be read"),
    };
    let checked = {
        let (name, version) = (name.clone(), version.clone());
        let work = tokio::task::spawn_blocking(move || archive::check(&bytes, &name, &version).map(|c| (c, bytes)));
        match work.await {
            Ok(Ok(checked)) => checked,
            Ok(Err(refusal)) => return refused(refusal),
            Err(e) => {
                eprintln!("rythme-registry: archive check: {e}");
                return error(500, "internal", "the archive could not be checked");
            }
        }
    };
    let (checked, bytes) = checked;
    let now = time::now();
    let releases = match reg.store.releases(&name).await {
        Ok(r) => r,
        Err(e) => return unavailable(e),
    };
    if let Some(same) = releases.iter().find(|r| compare(&r.version, &version) == Ordering::Equal) {
        return already(&name, &same.version);
    }
    let mut package = Package {
        name: name.clone(),
        description: checked.description.clone(),
        license: checked.license.clone(),
        repository: checked.repository.clone(),
        keywords: checked.keywords.clone(),
        authors: checked.authors.clone(),
        latest: String::new(),
        created_at: now,
        updated_at: now,
    };
    match existing {
        Some(old) => {
            // The metadata of the newest version win.
            let newest = releases.iter().all(|r| compare(&version, &r.version) == Ordering::Greater);
            if !newest {
                package = Package { updated_at: now, ..old.clone() };
            }
            package.created_at = old.created_at;
        }
        None => match reg.store.create_package(&package, user.id).await {
            Ok(true) => {}
            // Taken a moment ago: only by this account itself is it fine.
            Ok(false) => match owns(reg, &name, &user).await {
                Ok(true) => {}
                Ok(false) => return not_owner(&name),
                Err(e) => return unavailable(e),
            },
            Err(e) => return unavailable(e),
        },
    }
    let release = Release {
        package: name.clone(),
        version: version.clone(),
        checksum: checked.checksum.clone(),
        size: checked.size,
        published_at: now,
        published_by: user.id,
        yanked: false,
    };
    let texts = Texts { manifest: checked.manifest.clone(), readme: checked.readme.clone() };
    match reg.store.add_release(&release, &texts, &bytes).await {
        Ok(()) => {}
        Err(StoreError::Conflict(_)) => return already(&name, &version),
        Err(e) => return unavailable(e),
    }
    let mut all = releases;
    all.push(release.clone());
    package.latest = latest(&all);
    if let Err(e) = reg.store.update_package(&package).await {
        eprintln!("rythme-registry: {e}");
    }
    let origin = reg.origin(&req);
    Response::new().status(201).header("cache-control", "no-store").header("location", format!("/api/v1/packages/{name}")).json(json!({
        "name": name,
        "version": version,
        "checksum": release.checksum,
        "size": release.size,
        "published_at": time::rfc3339(now),
        "files": checked.files,
        "url": format!("{origin}/en/packages/{name}"),
        "message": format!("published {name} {version}"),
    }))
}

fn already(name: &str, version: &str) -> Response {
    error(
        409,
        "version_exists",
        format!("{name} {version} is already published, and a published version never changes: raise the version in rythme.toml"),
    )
}

/// `POST /api/v1/packages/{name}/{version}/yank`.
pub async fn yank(req: Request) -> Response {
    set_yanked(req, true).await
}

/// `POST /api/v1/packages/{name}/{version}/unyank`.
pub async fn unyank(req: Request) -> Response {
    set_yanked(req, false).await
}

async fn set_yanked(req: Request, yanked: bool) -> Response {
    let reg = registry(&req);
    let name = req.param("name").unwrap_or("").to_owned();
    let version = req.param("version").unwrap_or("").to_owned();
    let user = match authenticate(&req, reg).await {
        Ok(u) => u,
        Err(res) => return res,
    };
    let missing = || error(404, "not_found", format!("no version {version} of `{name}`"));
    if !archive::is_name(&name) || !archive::is_version(&version) {
        return missing();
    }
    let package = match reg.store.package(&name).await {
        Ok(Some(p)) => p,
        Ok(None) => return missing(),
        Err(e) => return unavailable(e),
    };
    match owns(reg, &name, &user).await {
        Ok(true) => {}
        Ok(false) => return not_owner(&name),
        Err(e) => return unavailable(e),
    }
    match reg.store.set_yanked(&name, &version, yanked).await {
        Ok(true) => {}
        Ok(false) => return missing(),
        Err(e) => return unavailable(e),
    }
    match reg.store.releases(&name).await {
        Ok(releases) => {
            let package = Package { latest: latest(&releases), ..package };
            if let Err(e) = reg.store.update_package(&package).await {
                eprintln!("rythme-registry: {e}");
            }
        }
        Err(e) => eprintln!("rythme-registry: {e}"),
    }
    Response::new().header("cache-control", "no-store").json(json!({ "name": name, "version": version, "yanked": yanked }))
}
