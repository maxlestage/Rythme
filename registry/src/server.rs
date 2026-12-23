//! The server: a `paquets::App` with the JSON API (`api.rs`), the pages in French and
//! English (`pages.rs`), Paquets' security shield with the registry's limits, and the
//! store chosen by the environment.

use std::io;
use std::sync::Arc;

use paquets::prelude::*;
use paquets::securite::ClientIpSource;
use paquets::securite::prelude::{BodyLimit, Quota, RateLimit};

use crate::accounts::Accounts;
use crate::archive::MAX_ARCHIVE;
use crate::i18n::{self, Lang};
use crate::store::{MemoryStore, NuageStore, Store};
use crate::{account, api, pages, pwa};

/// Everything the handlers share.
pub struct Registry {
    pub store: Arc<dyn Store>,
    pub accounts: Accounts,
    /// The public address (`SITE_URL`), else taken from each request.
    pub site_url: Option<String>,
}

impl Registry {
    pub fn new(store: Arc<dyn Store>, accounts: Accounts, site_url: Option<String>) -> Registry {
        let site_url =
            site_url.map(|u| u.trim().trim_end_matches('/').to_owned()).filter(|u| u.starts_with("https://") || u.starts_with("http://"));
        Registry { store, accounts, site_url }
    }

    /// A registry in memory, for the tests: cheap password hashes, a fixed secret.
    pub fn for_tests() -> Registry {
        Registry::new(Arc::new(MemoryStore::new()), Accounts::new("the secret of the tests, long enough for HMAC ....", true), None)
    }

    /// The public address of the site, without a final `/`.
    pub fn origin(&self, req: &Request) -> String {
        if let Some(url) = &self.site_url {
            return url.clone();
        }
        let first = |name: &str| req.header(name).map(|v| v.split(',').next().unwrap_or("").trim().to_owned());
        let forwarded = |name: &str| if behind_proxy() { first(name) } else { None };
        let host = forwarded("x-forwarded-host").or_else(|| first("host")).unwrap_or_default();
        if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':')) {
            return "http://localhost:3000".into();
        }
        let https = forwarded("x-forwarded-proto").as_deref() == Some("https") || req.secure();
        format!("{}://{host}", if https { "https" } else { "http" })
    }
}

/// The registry of the handlers.
pub fn registry(req: &Request) -> &'static Registry {
    req.state::<Registry>()
}

/// Is the registry behind a proxy (`BEHIND_PROXY=1`)? Only then are the headers
/// `X-Forwarded-*` trusted: anybody can send them.
fn behind_proxy() -> bool {
    std::env::var("BEHIND_PROXY").is_ok_and(|v| v.trim() == "1")
}

/// Is the request made over HTTPS (a proxy says it in `X-Forwarded-Proto`)?
pub fn secure(req: &Request) -> bool {
    req.secure() || (behind_proxy() && req.header("x-forwarded-proto") == Some("https"))
}

/// The address of the visitor: behind a proxy, the last one of `X-Forwarded-For`, which
/// the proxy adds (the connection itself comes from the proxy).
pub fn client_ip(req: &Request) -> Option<std::net::IpAddr> {
    if behind_proxy()
        && let Some(ip) = req.header("x-forwarded-for").and_then(|v| v.rsplit(',').next()).and_then(|ip| ip.trim().parse().ok())
    {
        return Some(ip);
    }
    req.ip()
}

/// The security shield: Paquets' recommended one (WAF, CSRF by Fetch Metadata, headers,
/// bot blocker…), with the registry's body limit and rate limits.
fn shield() -> paquets::securite::Shield {
    let writes = [Method::PUT, Method::POST, Method::DELETE];
    let rate = RateLimit::new(Quota::per_second(20).burst(100))
        // The API, read by programs.
        .route("/api/", Quota::per_second(10).burst(60))
        // Publishing and withdrawing versions.
        .route_methods("/api/v1/packages", writes.clone(), Quota::per_minute(30).burst(30))
        // Sign up, log in (passwords, codes, passkeys), the account: every form and
        // every passkey request of the pages.
        .route_methods("/fr/", writes.clone(), Quota::per_minute(20).burst(20))
        .route_methods("/en/", writes, Quota::per_minute(20).burst(20));
    // The visitor of each rate limit, as `client_ip` finds it.
    let visitor = if behind_proxy() { ClientIpSource::XForwardedFor { trusted_hops: 0 } } else { ClientIpSource::Peer };
    paquets::shield()
        .client_ip(visitor)
        .guard(BodyLimit::new(64 * 1024).route("/api/v1/packages/", (MAX_ARCHIVE + 1) as u64))
        .guard(rate)
        .build()
}

/// The application, ready to run or to test.
pub fn app(registry: Registry) -> App {
    let mut app = App::new();
    // Paquets' own database is not used (the store keeps everything): in memory, whatever
    // the environment says.
    app.database("memory");
    app.security(shield());
    app.middleware(middleware::compress());
    app.state(registry);

    app.get("/", root);
    app.get("/registry.css", pages::stylesheet);
    app.get("/auth.js", pages::auth_script);
    app.get("/logo.svg", pages::logo);
    app.get("/favicon.ico", pages::logo);
    app.get("/robots.txt", pages::robots);
    app.get("/sw.js", pwa::worker);
    app.get("/pwa/:file", pwa::file);

    app.get("/api/v1/packages", api::search);
    app.get("/api/v1/packages/:name", api::info);
    app.get("/api/v1/packages/:name/:version/archive", api::download);
    app.put("/api/v1/packages/:name/:version", api::publish);
    app.post("/api/v1/packages/:name/:version/yank", api::yank);
    app.post("/api/v1/packages/:name/:version/unyank", api::unyank);

    app.get("/:lang", pages::home);
    app.get("/:lang/manifest.webmanifest", pwa::manifest);
    app.get("/:lang/offline", pages::offline);
    app.get("/:lang/fragments/account", pages::account_fragment);
    app.get("/:lang/packages/:name", pages::package);
    app.get("/:lang/publish", pages::publish);
    app.get("/:lang/login", account::login_page);
    app.post("/:lang/login", account::login);
    app.get("/:lang/login/code", account::code_page);
    app.post("/:lang/login/code", account::login_code);
    app.post("/:lang/login/passkey/options", account::passkey_login_options);
    app.post("/:lang/login/passkey", account::passkey_login);
    app.get("/:lang/signup", account::signup_page);
    app.post("/:lang/signup", account::signup);
    app.post("/:lang/signup/passkey/options", account::passkey_signup_options);
    app.post("/:lang/signup/passkey", account::passkey_signup);
    app.post("/:lang/logout", account::logout);
    app.get("/:lang/account", account::account);
    app.post("/:lang/account/tokens", account::create_token);
    app.post("/:lang/account/tokens/:id/revoke", account::revoke_token);
    app.post("/:lang/account/passkeys/options", account::passkey_register_options);
    app.post("/:lang/account/passkeys", account::passkey_register);
    app.post("/:lang/account/passkeys/:id/delete", account::passkey_delete);
    app.post("/:lang/account/2fa/setup", account::totp_setup);
    app.post("/:lang/account/2fa/enable", account::totp_enable);
    app.post("/:lang/account/2fa/disable", account::totp_disable);
    app.post("/:lang/account/2fa/recovery", account::recovery_codes);
    app.post("/:lang/account/password", account::change_password);
    app.post("/:lang/account/sessions/revoke-others", account::revoke_other_sessions);
    app.post("/:lang/account/sessions/:id/revoke", account::revoke_session);

    app.fallback(|req: Request| async move {
        if req.path().starts_with("/api/") {
            api::error(404, "not_found", "no such endpoint: see GET /api/v1/packages")
        } else {
            pages::not_found(&req)
        }
    });
    app
}

/// `/`: the home page in the visitor's language.
async fn root(req: Request) -> Response {
    let lang = i18n::pick(req.header("accept-language").unwrap_or(""));
    Redirect::to(home_path(lang)).into_response().header("vary", "Accept-Language").header("cache-control", "no-cache")
}

/// `/fr/`, `/en/`.
pub fn home_path(lang: Lang) -> String {
    format!("/{}/", lang.code())
}

/// The store the environment chooses: Nuage DB with `NUAGE_URL` and `NUAGE_TOKEN` (the
/// archives in the registry's own bucket with `R2_*`, else in Nuage Files), memory
/// otherwise.
pub fn store_from_env() -> io::Result<Arc<dyn Store>> {
    let var = |name: &str| std::env::var(name).ok().filter(|v| !v.trim().is_empty());
    match var("NUAGE_URL") {
        Some(url) => {
            let token = var("NUAGE_TOKEN").unwrap_or_default();
            let bucket = crate::store::bucket::Bucket::from_vars(var).map_err(io::Error::other)?;
            let store = NuageStore::new(&url, &token, bucket).map_err(io::Error::other)?;
            Ok(Arc::new(store))
        }
        None => {
            if behind_proxy() {
                eprintln!("rythme-registry: NUAGE_URL is not set: the data is kept in memory and lost at each restart");
            }
            Ok(Arc::new(MemoryStore::new()))
        }
    }
}

/// `cargo run`: the server, on `PORT`, or 3000.
pub fn run() -> io::Result<()> {
    let store = store_from_env()?;
    // The tables, before the first request.
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(store.prepare())
        .map_err(|e| io::Error::other(format!("the store is not ready: {e}")))?;
    println!("rythme-registry: store {}", store.describe());
    let accounts = Accounts::new(&Accounts::secret_from_env(), false);
    let site_url = std::env::var("SITE_URL").ok();
    app(Registry::new(store, accounts, site_url)).run()
}
