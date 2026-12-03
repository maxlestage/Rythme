//! The registry as an installable app (PWA): a web app manifest for each language, its
//! icons, a service worker, an offline page, and the share images of the pages.
//!
//! The worker keeps the public pages (the packages, how to publish) for when the network
//! is gone, and never the private ones: the account, logging in and signing up (and their
//! second factor and passkey endpoints, all under those paths), the API, and every
//! response marked `no-store`. It does nothing but that.

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::pages::CSS;

/// The images, under `/pwa/`: the icons of the app and the share cards (1200 × 630).
const FILES: [(&str, &[u8]); 6] = [
    ("icon-192.png", include_bytes!("../assets/pwa/icon-192.png")),
    ("icon-512.png", include_bytes!("../assets/pwa/icon-512.png")),
    ("icon-maskable-512.png", include_bytes!("../assets/pwa/icon-maskable-512.png")),
    ("apple-touch-icon.png", include_bytes!("../assets/pwa/apple-touch-icon.png")),
    ("share-fr.png", include_bytes!("../assets/pwa/share-fr.png")),
    ("share-en.png", include_bytes!("../assets/pwa/share-en.png")),
];

/// The share image of the pages in `lang`, its size and what it shows.
pub fn share_image(lang: Lang) -> String {
    format!("/pwa/share-{}.png", lang.code())
}
pub const SHARE_WIDTH: &str = "1200";
pub const SHARE_HEIGHT: &str = "630";
pub fn share_alt(lang: Lang) -> &'static str {
    lang.t(
        "Rythme packages: find a package, add it in one command, publish your own.",
        "Paquets Rythme : trouvez un paquet, ajoutez-le en une commande, publiez le vôtre.",
    )
}

/// What the `<head>` of every page adds for the app.
pub fn head(lang: Lang) -> String {
    let code = lang.code();
    let title = lang.t("Packages", "Paquets");
    format!(
        concat!(
            r#"<link rel="manifest" href="/{code}/manifest.webmanifest"/>"#,
            r#"<link rel="apple-touch-icon" href="/pwa/apple-touch-icon.png"/>"#,
            r#"<meta name="mobile-web-app-capable" content="yes"/>"#,
            r#"<meta name="apple-mobile-web-app-title" content="{title}"/>"#,
            r#"<meta name="apple-mobile-web-app-status-bar-style" content="default"/>"#,
            "<script>{register}</script>",
        ),
        code = code,
        title = title,
        register = REGISTER,
    )
}

/// Registers the worker once the page has loaded (written inline: the page's
/// Content-Security-Policy allows it by its hash).
const REGISTER: &str = r#"if("serviceWorker"in navigator)addEventListener("load",function(){navigator.serviceWorker.register("/sw.js")})"#;

/// `GET /pwa/:file`.
pub async fn file(req: Request) -> Response {
    let name = req.param("file").unwrap_or("");
    match FILES.iter().find(|(n, _)| *n == name) {
        Some((_, bytes)) => {
            Response::new().header("content-type", "image/png").header("cache-control", "public, max-age=604800").send(bytes.to_vec())
        }
        None => crate::pages::not_found(&req),
    }
}

/// The manifest of the app in `lang`, as JSON.
pub fn manifest_json(lang: Lang) -> String {
    let code = lang.code();
    let field = |s: &str| serde_json::to_string(s).unwrap_or_default();
    format!(
        r##"{{"id":"/{code}/","name":{name},"short_name":{short},"description":{description},"lang":"{code}","start_url":"/{code}/?source=app","scope":"/","display":"standalone","background_color":"#eef1f6","theme_color":"#eef1f6","categories":["developer","utilities"],"icons":[{{"src":"/pwa/icon-192.png","sizes":"192x192","type":"image/png","purpose":"any"}},{{"src":"/pwa/icon-512.png","sizes":"512x512","type":"image/png","purpose":"any"}},{{"src":"/pwa/icon-maskable-512.png","sizes":"512x512","type":"image/png","purpose":"maskable"}}],"shortcuts":[{{"name":{publish},"url":"/{code}/publish"}},{{"name":{account},"url":"/{code}/account"}}]}}"##,
        name = field(lang.t("Rythme packages", "Paquets Rythme")),
        short = field(lang.t("Packages", "Paquets")),
        description = field(lang.t(
            "The package registry of Rythme: find, add and publish packages.",
            "Le registre des paquets de Rythme : trouver, ajouter et publier des paquets.",
        )),
        publish = field(lang.t("Publish a package", "Publier un paquet")),
        account = field(lang.t("My account", "Mon compte")),
    )
}

/// `GET /:lang/manifest.webmanifest`.
pub async fn manifest(req: Request) -> Response {
    let Some(lang) = req.param("lang").and_then(Lang::parse) else {
        return crate::pages::not_found(&req);
    };
    Response::new()
        .header("content-type", "application/manifest+json")
        .header("cache-control", "public, max-age=3600")
        .send(manifest_json(lang))
}

/// What the worker never keeps: the network answers, or nothing does.
const PRIVATE: [&str; 11] = [
    "/api/",
    "/fr/account",
    "/en/account",
    "/fr/login",
    "/en/login",
    "/fr/signup",
    "/en/signup",
    "/fr/logout",
    "/en/logout",
    "/fr/fragments/",
    "/en/fragments/",
];

const WORKER: &str = r#"// The service worker of the Rythme packages: public pages kept for offline use.
const CACHE = "rythme-paquets-__VERSION__";
const PRECACHE = ["/fr/offline", "/en/offline", "/registry.css?v=__CSS__", "/logo.svg", "/pwa/icon-192.png"];
const PRIVATE = __PRIVATE__;

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(PRECACHE)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("rythme-paquets-") && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

function keep(request, response) {
  const control = response.headers.get("cache-control") || "";
  if (response.ok && response.type === "basic" && !control.includes("no-store")) {
    const copy = response.clone();
    caches.open(CACHE).then((cache) => cache.put(request, copy));
  }
  return response;
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (PRIVATE.some((prefix) => url.pathname.startsWith(prefix))) return;
  if (request.mode === "navigate") {
    const offline = url.pathname.startsWith("/en") ? "/en/offline" : "/fr/offline";
    event.respondWith(
      fetch(request)
        .then((response) => keep(request, response))
        .catch(() => caches.match(request).then((hit) => hit || caches.match(offline)).then((hit) => hit || Response.error())),
    );
    return;
  }
  event.respondWith(
    caches.match(request).then((hit) => {
      const network = fetch(request).then((response) => keep(request, response));
      if (hit) {
        event.waitUntil(network.catch(() => {}));
        return hit;
      }
      return network;
    }),
  );
});
"#;

/// The worker, with its version: a new stylesheet, worker or registry installs a new
/// worker, which drops the old caches.
pub fn worker_js() -> String {
    let css = crate::pages::version_of(CSS.as_bytes());
    let version = crate::pages::version_of(format!("{}{css}{WORKER}", env!("CARGO_PKG_VERSION")).as_bytes());
    WORKER
        .replace("__VERSION__", &version)
        .replace("__CSS__", &css)
        .replace("__PRIVATE__", &serde_json::to_string(&PRIVATE).unwrap_or_default())
}

/// `GET /sw.js`.
pub async fn worker(_req: Request) -> Response {
    Response::new().header("content-type", "text/javascript; charset=utf-8").header("cache-control", "no-cache").send(worker_js())
}
