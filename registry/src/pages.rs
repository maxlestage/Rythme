//! The pages, in French and English: home with the search, the page of a package, how to
//! publish, sign up, log in, and the account with its API tokens. Rendered on the server
//! with Paquets (`Page`, whose Content-Security-Policy allows exactly what it writes), with
//! the colors and fonts of the website of Rythme. The only script registers the service
//! worker of the app (`pwa`).

use paquets::prelude::*;
use paquets::vitesse::Cookie;

use crate::accounts::{self, SESSION_COOKIE};
use crate::api::{latest, sorted, words};
use crate::archive;
use crate::i18n::{self, Lang};
use crate::markdown;
use crate::server::{Registry, client_ip, home_path, registry, secure};
use crate::store::{Owner, Package, Release, StoreError, Token, User};
use crate::time;

/// The styles, with their version for `?v=`.
pub const CSS: &str = include_str!("../assets/registry.css");
const LOGO: &str = include_str!("../assets/logo.svg");
/// The fonts of the website of Rythme.
const FONTS: &str = "https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,600;12..96,800&family=IBM+Plex+Sans:wght@400;500;600&family=JetBrains+Mono:wght@400;600&display=swap";
/// The website of Rythme.
const RYTHME_SITE: &str = "https://rythme-6d6a3aaac0c6.herokuapp.com";
/// The installers of Rythme, on Cloudflare R2.
const INSTALL_SH: &str = "https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh";

/// FNV-1a, enough to tell versions of a file apart.
pub fn version_of(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    format!("{h:016x}")[..10].to_owned()
}

/// `GET /registry.css`.
pub async fn stylesheet(_req: Request) -> Response {
    Response::new()
        .header("content-type", "text/css; charset=utf-8")
        .header("cache-control", "public, max-age=31536000, immutable")
        .send(CSS)
}

/// `GET /logo.svg` (and `/favicon.ico`).
pub async fn logo(_req: Request) -> Response {
    Response::new().header("content-type", "image/svg+xml").header("cache-control", "public, max-age=86400").send(LOGO)
}

/// `GET /robots.txt`.
pub async fn robots(req: Request) -> Response {
    let origin = registry(&req).origin(&req);
    Response::new()
        .header("content-type", "text/plain; charset=utf-8")
        .send(format!(
            "User-agent: *\nAllow: /\nDisallow: /fr/account\nDisallow: /en/account\nDisallow: /api/\n\n# The packages as JSON: {origin}/api/v1/packages\n"
        ))
}

// ----- the frame of every page ----------------------------------------------------

/// What the layout needs to know about the page.
struct Frame<'a> {
    lang: Lang,
    /// The path of this page, without the language (`/packages/mathlib`).
    path: &'a str,
    title: String,
    description: String,
    origin: String,
    /// Not for search engines (forms, account).
    private: bool,
    status: u16,
}

fn nav_link(href: String, text: &str, active: bool) -> Element {
    let link = a().class("nav__link").href(href).text(text.to_owned());
    li().child(if active { link.class("is-active").attr("aria-current", "page") } else { link })
}

fn layout(frame: Frame<'_>, content: Element) -> Page {
    let lang = frame.lang;
    let here = format!("/{}{}", lang.code(), frame.path);
    let other = lang.other();
    let mut seo = Seo::new()
        .site_name(lang.t("Rythme packages", "Paquets Rythme"))
        .base_url(frame.origin.clone())
        .locale(lang.locale())
        .og_type("website")
        .image(crate::pwa::share_image(lang))
        .meta_property("og:image:type", "image/png")
        .meta_property("og:image:width", crate::pwa::SHARE_WIDTH)
        .meta_property("og:image:height", crate::pwa::SHARE_HEIGHT)
        .meta_property("og:image:alt", crate::pwa::share_alt(lang))
        .meta_name("twitter:image:alt", crate::pwa::share_alt(lang));
    for l in Lang::ALL.into_iter().filter(|l| *l != lang) {
        seo = seo.meta_property("og:locale:alternate", l.locale());
    }
    if frame.private {
        seo = seo.noindex(true);
    } else {
        seo = seo.canonical(here.clone());
        for l in Lang::ALL {
            seo = seo.alternate(l.code(), format!("/{}{}", l.code(), frame.path));
        }
    }
    let section = frame.path.split('/').nth(1).unwrap_or("");
    let header = header().class("bar").child(
        div()
            .class("bar__inner")
            .child(
                a().class("brand")
                    .href(home_path(lang))
                    .attr("aria-label", lang.t("Rythme packages: home", "Paquets Rythme : accueil"))
                    .child(span().class("beats").attr("aria-hidden", "true").children((0..4).map(|_| i())))
                    .child(span().class("brand__word").text("Rythme"))
                    .child(span().class("brand__tag").text(lang.t("packages", "paquets"))),
            )
            .child(
                nav().class("nav").attr("aria-label", lang.t("Main", "Principal")).child(
                    ul().class("nav__list")
                        .child(nav_link(home_path(lang), lang.t("Packages", "Paquets"), matches!(section, "" | "packages")))
                        .child(nav_link(format!("/{}/publish", lang.code()), lang.t("Publish", "Publier"), section == "publish"))
                        .child(if frame.private {
                            nav_link(
                                format!("/{}/account", lang.code()),
                                lang.t("Account", "Compte"),
                                matches!(section, "account" | "login" | "signup"),
                            )
                        } else {
                            // The page is the same for everyone (and can be cached): who is
                            // logged in comes after it, in a server island.
                            li().child(server_island(format!("/{}/fragments/account", lang.code()), account_link(lang, None)))
                        })
                        .child(
                            li().child(
                                a().class("nav__link nav__lang")
                                    .href(format!("/{}{}", other.code(), frame.path))
                                    .attr("hreflang", other.code())
                                    .attr("lang", other.code())
                                    .text(other.name()),
                            ),
                        ),
                ),
            ),
    );
    let footer = site_footer(lang, frame.path);
    let body = div()
        .class("site")
        .child(a().class("skip").href("#main").text(lang.t("Skip to the content", "Aller au contenu")))
        .child(header)
        .child(content.id("main"))
        .child(footer);
    Page::new(frame.title)
        .lang(lang.code())
        .description(frame.description)
        .seo(seo)
        .plain()
        .stylesheet(FONTS)
        .stylesheet(format!("/registry.css?v={}", version_of(CSS.as_bytes())))
        .head(concat!(
            r#"<meta name="color-scheme" content="light dark"/>"#,
            r##"<meta name="theme-color" content="#eef1f6" media="(prefers-color-scheme: light)"/>"##,
            r##"<meta name="theme-color" content="#0e1118" media="(prefers-color-scheme: dark)"/>"##,
            r#"<link rel="icon" href="/logo.svg" type="image/svg+xml"/>"#,
            r#"<link rel="preconnect" href="https://fonts.googleapis.com"/>"#,
            r#"<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin=""/>"#,
        ))
        .head(crate::pwa::head(lang))
        // Pages change with an animation, and the next one is loaded when a link is hovered.
        .view_transitions()
        .prefetch(Prefetch::Hover)
        .body(body)
        .status(frame.status)
}

/// A column of links of the footer.
fn foot_column(title: &str, links: Vec<Element>) -> Element {
    nav()
        .class("foot__col")
        .attr("aria-label", title.to_owned())
        .child(h2().class("foot__title").text(title.to_owned()))
        .child(ul().class("foot__list").children(links.into_iter().map(|l| li().child(l))))
}

fn foot_link(href: impl Into<String>, text: &str) -> Element {
    a().href(href.into()).text(text.to_owned())
}

fn foot_out(href: impl Into<String>, text: &str) -> Element {
    a().href(href.into()).attr("rel", "noopener").text(text.to_owned())
}

/// The footer of every page: what the registry is, its pages, Rythme, help, and the
/// language.
fn site_footer(lang: Lang, path: &str) -> Element {
    let code = lang.code();
    let site = |page: &str| format!("{RYTHME_SITE}/{code}/{page}");
    let brand = div()
        .class("foot__brand")
        .child(
            a().class("brand brand--foot")
                .href(home_path(lang))
                .attr("aria-label", lang.t("Rythme packages: home", "Paquets Rythme : accueil"))
                .child(span().class("beats").attr("aria-hidden", "true").children((0..4).map(|_| i())))
                .child(span().class("brand__word").text("Rythme"))
                .child(span().class("brand__tag").text(lang.t("packages", "paquets"))),
        )
        .child(p().class("foot__pitch").text(lang.t(
            "The official package registry of Rythme, the language to program anything: scripts, the terminal, games, desktop apps and the web.",
            "Le registre officiel des paquets de Rythme, le langage pour programmer de tout : scripts, terminal, jeux, applications de bureau et web.",
        )))
        .child(
            ul().class("foot__trust")
                .child(li().text(lang.t("Nothing of a package runs on this server", "Rien d'un paquet ne s'exécute sur ce serveur")))
                .child(li().text(lang.t("Every archive checked with SHA-256", "Chaque archive vérifiée par SHA-256")))
                .child(li().text(lang.t("Published versions never change", "Une version publiée ne change jamais"))),
        );
    let registry = foot_column(
        lang.t("Registry", "Registre"),
        vec![
            foot_link(home_path(lang), lang.t("Search packages", "Chercher des paquets")),
            foot_link(format!("/{code}/publish"), lang.t("Publish a package", "Publier un paquet")),
            foot_link(format!("/{code}/account"), lang.t("My account", "Mon compte")),
            foot_link("/api/v1/packages", lang.t("JSON API (v1)", "API JSON (v1)")),
        ],
    );
    let rythme = foot_column(
        "Rythme",
        vec![
            foot_out(site(""), lang.t("The website", "Le site")),
            foot_out(site("install/"), lang.t("Install Rythme", "Installer Rythme")),
            foot_out(site("learn/"), lang.t("Learn", "Apprendre")),
            foot_out(site("playground/"), lang.t("Playground", "Bac à sable")),
        ],
    );
    let help = foot_column(
        lang.t("Help", "Aide"),
        vec![
            foot_out(site("reference/"), lang.t("The manual", "Le manuel")),
            foot_out(site("packages/"), lang.t("Packages, step by step", "Les paquets pas à pas")),
            foot_out(INSTALL_SH, lang.t("The installer (install.sh)", "L'installateur (install.sh)")),
            foot_out(site("ai/"), lang.t("Rythme for AI assistants", "Rythme pour les assistants IA")),
        ],
    );
    let other = lang.other();
    let bottom = div()
        .class("foot__bottom")
        .child(p().class("foot__legal").text(lang.t(
            "© 2026 Rythme. Built in Rust with Paquets, data in Nuage DB.",
            "© 2026 Rythme. Construit en Rust avec Paquets, données dans Nuage DB.",
        )))
        .child(
            p().class("foot__meta")
                .child(
                    a().class("foot__lang")
                        .href(format!("/{}{}", other.code(), path))
                        .attr("hreflang", other.code())
                        .attr("lang", other.code())
                        .text(other.name()),
                )
                .child(span().text(format!("API v1 · Rythme {}", rythme::VERSION))),
        );
    footer().class("foot").child(
        div().class("foot__inner").child(div().class("foot__grid").child(brand).child(registry).child(rythme).child(help)).child(bottom),
    )
}

/// `GET /:lang/offline`: what the app shows when the network is gone and the page was
/// never visited.
pub async fn offline(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else { return not_found(&req) };
    let content = html::main().class("wrap narrow").child(
        section()
            .class("panel")
            .child(p().class("eyebrow").text(lang.t("Offline", "Hors ligne")))
            .child(h1().text(lang.t("No network for now", "Pas de réseau pour l'instant")))
            .child(p().class("lead").text(lang.t(
                "The pages you have already opened stay available. The others come back with the network.",
                "Les pages déjà ouvertes restent disponibles. Les autres reviennent avec le réseau.",
            )))
            .child(p().child(a().class("btn btn--primary").href(home_path(lang)).text(lang.t("Try again", "Réessayer")))),
    );
    let mut f = frame(&req, lang, "/offline", lang.t("Offline", "Hors ligne").to_owned(), String::new());
    f.private = true;
    respond(layout(f, content), false)
}

/// A page as a response; `private` ones are never cached. The others are the same for
/// every visitor (the account comes in a server island), so browsers may keep them a
/// little while, and show them at once while they ask for a newer one.
fn respond(page: Page, private: bool) -> Response {
    let cache = if private { "no-store" } else { "public, max-age=30, stale-while-revalidate=300" };
    page.into_response().header("cache-control", cache)
}

/// The account link of the bar: the name of the visitor when they are logged in.
fn account_link(lang: Lang, user: Option<&User>) -> Element {
    let link = a().class("nav__link").href(format!("/{}/account", lang.code()));
    match user {
        Some(user) => link
            .class("nav__user")
            .attr("aria-label", format!("{} {}", lang.t("Account of", "Compte de"), user.name))
            .child(span().class("nav__avatar").attr("aria-hidden", "true").text(initial(&user.name)))
            .child(span().text(user.name.clone())),
        None => link.text(lang.t("Account", "Compte")),
    }
}

/// The first letter of a name, in capitals.
fn initial(name: &str) -> String {
    name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}

/// `GET /:lang/fragments/account`: the account link for this visitor (server island of the
/// bar of public pages).
pub async fn account_fragment(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else { return not_found(&req) };
    let user = current_user(&req).await;
    Fragment::new(account_link(lang, user.as_ref())).into_response()
}

fn lang_of(req: &Request) -> Option<Lang> {
    req.param("lang").and_then(Lang::parse)
}

fn frame<'a>(req: &Request, lang: Lang, path: &'a str, title: String, description: String) -> Frame<'a> {
    Frame { lang, path, title, description, origin: registry(req).origin(req), private: false, status: 200 }
}

/// The "not found" page, in the language of the address or of the visitor.
pub fn not_found(req: &Request) -> Response {
    let lang =
        req.path().split('/').nth(1).and_then(Lang::parse).unwrap_or_else(|| i18n::pick(req.header("accept-language").unwrap_or("")));
    let content = html::main().class("wrap narrow").child(
        section()
            .class("panel")
            .child(p().class("eyebrow").text("404"))
            .child(h1().text(lang.t("This page does not exist", "Cette page n'existe pas")))
            .child(p().class("lead").text(lang.t(
                "The address may be mistyped, or the package may not be published yet.",
                "L'adresse est peut-être mal écrite, ou le paquet n'est pas encore publié.",
            )))
            .child(
                p().child(a().class("btn btn--primary").href(home_path(lang)).text(lang.t("Search the packages", "Chercher les paquets"))),
            ),
    );
    let mut f = frame(req, lang, "/", lang.t("Not found", "Introuvable").to_owned(), String::new());
    f.private = true;
    f.status = 404;
    respond(layout(f, content), false)
}

fn unavailable(req: &Request, e: StoreError) -> Response {
    eprintln!("rythme-registry: {e}");
    let lang = lang_of(req).unwrap_or(Lang::Fr);
    let content = html::main().class("wrap narrow").child(
        section().class("panel").child(h1().text(lang.t("The registry is not available", "Le registre n'est pas disponible"))).child(
            p().class("lead").text(lang.t(
                "Its storage does not answer right now: try again in a moment.",
                "Son stockage ne répond pas pour l'instant : réessayez dans un moment.",
            )),
        ),
    );
    let mut f = frame(req, lang, "/", "503".into(), String::new());
    f.private = true;
    f.status = 503;
    respond(layout(f, content), true)
}

// ----- home and search -------------------------------------------------------------

fn chips(keywords: &[String]) -> Element {
    ul().class("chips").attr("aria-label", "keywords").children(keywords.iter().map(|k| li().class("chip").text(k.clone())))
}

fn card(lang: Lang, p: &Package) -> Element {
    let mut title = h3().class("card__title").child(a().href(format!("/{}/packages/{}", lang.code(), p.name)).text(p.name.clone()));
    if !p.latest.is_empty() {
        title = title.child(span().class("ver").text(p.latest.clone()));
    }
    li().class("card")
        .child(title)
        .child(paquets::prelude::p().class("card__text").text(p.description.clone()))
        .child(chips(&p.keywords))
        .child(paquets::prelude::p().class("card__meta").text(format!("{} {}", lang.t("Published", "Publié le"), time::day(p.updated_at))))
}

/// `GET /{lang}/`: the search, and the newest packages.
pub async fn home(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let q = req.query("q").unwrap_or_default().trim().to_owned();
    let found = match registry(&req).store.search(&words(&q), 50).await {
        Ok(found) => found,
        Err(e) => return unavailable(&req, e),
    };
    let heading = if q.is_empty() {
        lang.t("Newest packages", "Derniers paquets publiés").to_owned()
    } else {
        match (lang, found.len()) {
            (Lang::En, n) => format!("{n} package(s) for “{q}”"),
            (Lang::Fr, n) => format!("{n} paquet(s) pour « {q} »"),
        }
    };
    let results = if found.is_empty() {
        p().class("empty").text(if q.is_empty() {
            lang.t("No package yet: be the first to publish one.", "Aucun paquet pour l'instant : publiez le premier.")
        } else {
            lang.t("No package has every word of the search.", "Aucun paquet n'a tous les mots de la recherche.")
        })
    } else {
        ul().class("cards").children(found.iter().map(|p| card(lang, p)))
    };
    let content = html::main()
        .class("wrap")
        .child(
            section()
                .class("hero")
                .child(p().class("eyebrow").text(lang.t("Package registry", "Registre de paquets")))
                .child(h1().text(lang.t("Packages for Rythme", "Les paquets de Rythme")))
                .child(p().class("lead").text(lang.t(
                    "Find a package, add it to your project with one command, or publish your own.",
                    "Trouvez un paquet, ajoutez-le à votre projet en une commande, ou publiez le vôtre.",
                )))
                .child(
                    form()
                        .class("search")
                        .attr("role", "search")
                        .attr("method", "get")
                        .attr("action", home_path(lang))
                        .child(label().class("sr-only").attr("for", "q").text(lang.t("Search the packages", "Chercher dans les paquets")))
                        .child(
                            input()
                                .attr("type", "search")
                                .attr("id", "q")
                                .attr("name", "q")
                                .attr("value", q.clone())
                                .attr("maxlength", "200")
                                .attr("placeholder", lang.t("vectors, json, dates…", "vecteurs, json, dates…")),
                        )
                        .child(button().class("btn btn--primary").attr("type", "submit").text(lang.t("Search", "Chercher"))),
                ),
        )
        .child(section().class("results").attr("aria-live", "polite").child(h2().text(heading)).child(results));
    let title = lang.t("Rythme packages", "Paquets Rythme").to_owned();
    let description = lang
        .t(
            "The package registry of Rythme: search, add and publish packages of Rythme code.",
            "Le registre des paquets de Rythme : chercher, ajouter et publier des paquets de code Rythme.",
        )
        .to_owned();
    respond(layout(frame(&req, lang, "/", title, description), content), false)
}

// ----- the page of a package ----------------------------------------------------------

fn size_text(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// A repository is a link only when it is an `https://` address.
fn repository(url: &str) -> Element {
    if url.starts_with("https://") {
        a().href(url.to_owned()).attr("rel", "nofollow noopener").text(url.to_owned())
    } else {
        code().text(url.to_owned())
    }
}

fn fact(term: &str, value: Element) -> [Element; 2] {
    [dt().text(term.to_owned()), dd().child(value)]
}

fn versions(lang: Lang, name: &str, releases: &[Release]) -> Element {
    ul().class("versions").children(releases.iter().map(|r| {
        let mut row = li()
            .class("version")
            .child(
                a().class("version__name")
                    .href(format!("/api/v1/packages/{name}/{}/archive", r.version))
                    .attr("download", format!("{name}-{}.tar.gz", r.version))
                    .attr("title", lang.t("Download the archive", "Télécharger l'archive"))
                    .text(r.version.clone()),
            )
            .child(time().attr("datetime", time::rfc3339(r.published_at)).text(time::day(r.published_at)))
            .child(span().class("version__size").text(size_text(r.size)));
        if r.yanked {
            row = row.child(span().class("badge").text(lang.t("withdrawn", "retirée")));
        }
        row.child(code().class("version__sum").attr("title", r.checksum.clone()).text(r.checksum.clone()))
    }))
}

struct Details {
    package: Package,
    owners: Vec<Owner>,
    releases: Vec<Release>,
    readme: Option<String>,
}

async fn details(reg: &Registry, name: &str) -> Result<Option<Details>, StoreError> {
    let Some(package) = reg.store.package(name).await? else {
        return Ok(None);
    };
    let owners = reg.store.owners(name).await?;
    let releases = sorted(reg.store.releases(name).await?);
    // The README of the newest version (the one `rythme add` takes, else the newest).
    let shown = match latest(&releases) {
        v if !v.is_empty() => Some(v),
        _ => releases.first().map(|r| r.version.clone()),
    };
    let readme = match shown {
        Some(v) => reg.store.texts(name, &v).await?.and_then(|t| t.readme),
        None => None,
    };
    Ok(Some(Details { package, owners, releases, readme }))
}

/// `GET /{lang}/packages/{name}`.
pub async fn package(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let name = req.param("name").unwrap_or("").to_owned();
    if !archive::is_name(&name) {
        return not_found(&req);
    }
    let d = match details(registry(&req), &name).await {
        Ok(Some(d)) => d,
        Ok(None) => return not_found(&req),
        Err(e) => return unavailable(&req, e),
    };
    let pkg = &d.package;
    let mut heading = h1().class("pkg__name").text(pkg.name.clone());
    if !pkg.latest.is_empty() {
        heading = heading.child(span().class("ver").text(pkg.latest.clone()));
    }
    let install = div()
        .class("install")
        .child(p_text("install__label", lang.t("Add it to your project", "Ajoutez-le à votre projet")))
        .child(pre().class("cmd").child(code().text(format!("rythme add {}", pkg.name))))
        .child(p_text(
            "note",
            lang.t(
                "Then `use NAME/FILE` in your code. `rythme add` writes the dependency in rythme.toml and installs it.",
                "Puis `use NOM/FICHIER` dans votre code. `rythme add` écrit la dépendance dans rythme.toml et l'installe.",
            ),
        ));
    let readme = match &d.readme {
        Some(text) => article().class("prose").html(markdown::render(text)),
        None => p().class("empty").text(lang.t("This package has no README.md.", "Ce paquet n'a pas de README.md.")),
    };
    let mut facts: Vec<Element> = Vec::new();
    facts.extend(fact(lang.t("License", "Licence"), span().text(pkg.license.clone())));
    if let Some(url) = &pkg.repository {
        facts.extend(fact(lang.t("Repository", "Dépôt"), repository(url)));
    }
    if !pkg.keywords.is_empty() {
        facts.extend(fact(lang.t("Keywords", "Mots-clés"), chips(&pkg.keywords)));
    }
    if !pkg.authors.is_empty() {
        facts.extend(fact(lang.t("Authors", "Auteurs"), span().text(pkg.authors.join(", "))));
    }
    let owners: Vec<String> = d.owners.iter().map(|o| o.name.clone()).collect();
    facts.extend(fact(lang.t("Owners", "Propriétaires"), span().text(owners.join(", "))));
    facts
        .extend(fact(lang.t("Published", "Publié"), span().text(format!("{} → {}", time::day(pkg.created_at), time::day(pkg.updated_at)))));
    let mut side = aside()
        .class("pkg__side")
        .child(dl().class("facts").children(facts))
        .child(h2().text(lang.t("Versions", "Versions")))
        .child(versions(lang, &pkg.name, &d.releases));
    if pkg.latest.is_empty() {
        side = side.child(p_text(
            "note",
            lang.t(
                "Every version is withdrawn: `rythme add` takes none of them.",
                "Toutes les versions sont retirées : `rythme add` n'en prend aucune.",
            ),
        ));
    }
    let content = html::main().class("wrap").child(
        article()
            .class("pkg")
            .child(
                header()
                    .class("pkg__head")
                    .child(p_text("eyebrow", lang.t("Package", "Paquet")))
                    .child(heading)
                    .child(p_text("lead", &pkg.description)),
            )
            .child(div().class("pkg__grid").child(div().class("pkg__main").child(install).child(readme)).child(side)),
    );
    let path = format!("/packages/{}", pkg.name);
    let title = format!("{} · {}", pkg.name, lang.t("Rythme packages", "Paquets Rythme"));
    respond(layout(frame(&req, lang, &path, title, pkg.description.clone()), content), false)
}

fn p_text(class: &str, text: &str) -> Element {
    p().class(class.to_owned()).text(text.to_owned())
}

// ----- how to publish -------------------------------------------------------------

fn step(title: &str, text: &str, code_text: Option<String>) -> Element {
    let mut item = li().class("step").child(h3().text(title.to_owned())).child(p().text(text.to_owned()));
    if let Some(c) = code_text {
        item = item.child(pre().class("cmd").child(code().text(c)));
    }
    item
}

/// `GET /{lang}/publish`.
pub async fn publish(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let origin = registry(&req).origin(&req);
    let toml = "name = \"mathlib\"\nversion = \"1.2.0\"\ndescription = \"Vectors, matrices and a few numbers\"\nlicense = \"MIT\"\nkeywords = [\"math\", \"vectors\"]\nauthors = [\"Ada Lovelace <ada@example.com>\"]\nrepository = \"https://github.com/someone/mathlib\"   # optional".to_owned();
    let steps = ol()
        .class("steps")
        .child(step(
            lang.t("1. An account and a token", "1. Un compte et un jeton"),
            lang.t(
                "Create an account, then an API token on your account page. The token is shown once: keep it in a safe place, like a variable of your CI.",
                "Créez un compte, puis un jeton d'API sur la page de votre compte. Le jeton n'est montré qu'une fois : gardez-le en lieu sûr, comme une variable de votre CI.",
            ),
            None,
        ))
        .child(step(
            lang.t("2. rythme.toml", "2. rythme.toml"),
            lang.t(
                "The package is a folder with its rythme.toml and its .ry files. Besides name and version, the registry needs a description (one sentence, 200 characters at most) and a license; at most 5 keywords in lower case; no dependency from a folder.",
                "Le paquet est un dossier avec son rythme.toml et ses fichiers .ry. En plus de name et version, le registre demande une description (une phrase, 200 caractères au plus) et une licence ; au plus 5 mots-clés en minuscules ; aucune dépendance vers un dossier.",
            ),
            Some(toml),
        ))
        .child(step(
            lang.t("3. Check it", "3. Vérifiez-le"),
            lang.t(
                "Nothing of a package runs on the registry: check and test it yourself first.",
                "Rien d'un paquet ne s'exécute sur le registre : vérifiez-le et testez-le vous-même d'abord.",
            ),
            Some("rythme check . && rythme test .".into()),
        ))
        .child(step(
            lang.t("4. The archive", "4. L'archive"),
            lang.t(
                "From inside the folder of the package, so that rythme.toml is at the root of the archive. 10 MB at most; regular files only (no links).",
                "Depuis l'intérieur du dossier du paquet, pour que rythme.toml soit à la racine de l'archive. 10 Mo au plus ; des fichiers ordinaires seulement (pas de liens).",
            ),
            Some("cd mathlib\ntar -czf ../mathlib-1.2.0.tar.gz --exclude=.git .".into()),
        ))
        .child(step(
            lang.t("5. Send it", "5. Envoyez-la"),
            lang.t(
                "The name and the version of the address must be those of rythme.toml. A published version never changes: to fix it, publish the next one.",
                "Le nom et la version de l'adresse doivent être ceux de rythme.toml. Une version publiée ne change plus jamais : pour la corriger, publiez la suivante.",
            ),
            Some(format!(
                "curl --fail-with-body -X PUT \\\n  -H \"Authorization: Bearer $RYTHME_TOKEN\" \\\n  -H \"Content-Type: application/gzip\" \\\n  --data-binary @../mathlib-1.2.0.tar.gz \\\n  {origin}/api/v1/packages/mathlib/1.2.0"
            )),
        ))
        .child(step(
            lang.t("6. Withdraw a version", "6. Retirer une version"),
            lang.t(
                "A withdrawn version stays downloadable for the projects whose rythme.lock has it, but is never chosen again. unyank brings it back.",
                "Une version retirée reste téléchargeable pour les projets dont le rythme.lock l'a, mais n'est plus jamais choisie. unyank la rétablit.",
            ),
            Some(format!(
                "curl --fail-with-body -X POST -H \"Authorization: Bearer $RYTHME_TOKEN\" \\\n  {origin}/api/v1/packages/mathlib/1.2.0/yank"
            )),
        ));
    let endpoints = [
        ("GET", "/api/v1/packages?q=WORDS", lang.t("search, newest first", "chercher, les plus récents d'abord")),
        (
            "GET",
            "/api/v1/packages/NAME",
            lang.t("a package: metadata, owners, versions", "un paquet : métadonnées, propriétaires, versions"),
        ),
        ("GET", "/api/v1/packages/NAME/VERSION/archive", lang.t("the .tar.gz", "le .tar.gz")),
        ("PUT", "/api/v1/packages/NAME/VERSION", lang.t("publish (token)", "publier (jeton)")),
        ("POST", "/api/v1/packages/NAME/VERSION/yank", lang.t("withdraw (owners)", "retirer (propriétaires)")),
        ("POST", "/api/v1/packages/NAME/VERSION/unyank", lang.t("bring back (owners)", "rétablir (propriétaires)")),
    ];
    let api = ul().class("endpoints").children(endpoints.iter().map(|(method, path, what)| {
        li().child(span().class("method").text(*method)).child(code().text(*path)).child(span().class("endpoint__what").text(*what))
    }));
    let content = html::main()
        .class("wrap narrow")
        .child(
            section()
                .class("hero hero--small")
                .child(p_text("eyebrow", lang.t("Publish", "Publier")))
                .child(h1().text(lang.t("Publish a package", "Publier un paquet")))
                .child(p_text(
                    "lead",
                    lang.t(
                        "A package is a folder of Rythme code with its rythme.toml. You send it as a .tar.gz, with a token of your account.",
                        "Un paquet est un dossier de code Rythme avec son rythme.toml. Vous l'envoyez en .tar.gz, avec un jeton de votre compte.",
                    ),
                )),
        )
        .child(steps)
        .child(
            section()
                .class("panel")
                .child(h2().text(lang.t("The JSON API", "L'API JSON")))
                .child(api)
                .child(p_text(
                    "note",
                    lang.t(
                        "Errors are {\"error\": \"…\", \"code\": \"…\"} with the HTTP status: 401 a missing or wrong token, 403 a package of someone else, 409 a version already published, 413 an archive too large, 400 and 422 an archive or a rythme.toml that is refused.",
                        "Les erreurs sont {\"error\": \"…\", \"code\": \"…\"} avec le statut HTTP : 401 un jeton absent ou faux, 403 le paquet de quelqu'un d'autre, 409 une version déjà publiée, 413 une archive trop grande, 400 et 422 une archive ou un rythme.toml refusés.",
                    ),
                )),
        );
    let title = format!("{} · {}", lang.t("Publish", "Publier"), lang.t("Rythme packages", "Paquets Rythme"));
    let description =
        lang.t("How to publish a Rythme package on the registry.", "Comment publier un paquet Rythme sur le registre.").to_owned();
    respond(layout(frame(&req, lang, "/publish", title, description), content), false)
}

// ----- accounts ----------------------------------------------------------------------

/// The account of the session cookie, if it is valid and still current.
pub async fn current_user(req: &Request) -> Option<User> {
    let reg = registry(req);
    let (id, version) = reg.accounts.session_claim(req.cookie(SESSION_COOKIE)?)?;
    let user = reg.store.user(id).await.ok()??;
    (user.session_version == version).then_some(user)
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Fields {
    name: String,
    email: String,
    password: String,
    password_confirmation: String,
    next: String,
}

/// A local page to go back to, never another site.
fn safe_next(next: &str, lang: Lang) -> String {
    // Browsers drop tabs and new lines from addresses: `/\t/evil.example` would become
    // `//evil.example`, another site.
    let local = next.starts_with('/') && !next.starts_with("//") && !next.contains('\\') && !next.chars().any(char::is_control);
    if local { next.to_owned() } else { format!("/{}/account", lang.code()) }
}

fn see_other(location: String) -> Response {
    Response::new().status(303).header("location", location)
}

fn field(label_text: &str, name: &'static str, kind: &'static str, value: &str, autocomplete: &'static str) -> Element {
    let mut control =
        input().attr("type", kind).attr("name", name).attr("id", name).attr("required", "").attr("autocomplete", autocomplete);
    if kind != "password" {
        control = control.attr("value", value.to_owned());
    } else {
        control = control.attr("minlength", "8");
    }
    label().class("field").attr("for", name).child(span().text(label_text.to_owned())).child(control)
}

fn alert(message: &str) -> Element {
    p().class("alert").attr("role", "alert").text(message.to_owned())
}

fn auth_page(req: &Request, lang: Lang, path: &str, title: &str, content: Vec<Element>, status: u16) -> Response {
    let main = html::main().class("wrap narrow").child(section().class("panel auth").child(h1().text(title.to_owned())).children(content));
    let mut f = frame(req, lang, path, format!("{title} · {}", lang.t("Rythme packages", "Paquets Rythme")), String::new());
    f.private = true;
    f.status = status;
    respond(layout(f, main), true)
}

fn login_view(req: &Request, lang: Lang, fields: &Fields, error: Option<&str>, status: u16) -> Response {
    let mut content = Vec::new();
    if let Some(e) = error {
        content.push(alert(e));
    }
    content.push(
        form()
            .class("form")
            .attr("method", "post")
            .attr("action", format!("/{}/login", lang.code()))
            .child(field(lang.t("E-mail", "Adresse e-mail"), "email", "email", &fields.email, "email"))
            .child(field(lang.t("Password", "Mot de passe"), "password", "password", "", "current-password"))
            .child(input().attr("type", "hidden").attr("name", "next").attr("value", fields.next.clone()))
            .child(button().class("btn btn--primary").attr("type", "submit").text(lang.t("Log in", "Se connecter"))),
    );
    content.push(p().class("note").child(
        a().href(format!("/{}/signup", lang.code())).text(lang.t("No account yet? Create one", "Pas encore de compte ? Créez-en un")),
    ));
    auth_page(req, lang, "/login", lang.t("Log in", "Connexion"), content, status)
}

/// `GET /{lang}/login`.
pub async fn login_page(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let fields = Fields { next: req.query("next").unwrap_or_default().into_owned(), ..Fields::default() };
    login_view(&req, lang, &fields, None, 200)
}

/// `POST /{lang}/login`.
pub async fn login(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let email = fields.email.trim().to_lowercase();
    let key = paquets::auth::LoginThrottle::key(&email, client_ip(&req));
    if let Err(wait) = reg.accounts.throttle.check(&key) {
        let minutes = wait.as_secs().div_ceil(60).max(1);
        let message = match lang {
            Lang::En => format!("Too many attempts: try again in {minutes} minute(s)."),
            Lang::Fr => format!("Trop d'essais : réessayez dans {minutes} minute(s)."),
        };
        return login_view(&req, lang, &fields, Some(&message), 429).header("retry-after", wait.as_secs().max(1).to_string());
    }
    let user = match reg.store.user_by_email(&email).await {
        Ok(u) => u,
        Err(e) => return unavailable(&req, e),
    };
    let valid = reg.accounts.verify(&fields.password, user.as_ref().map(|u| u.password_hash.clone())).await;
    let Some(user) = user.filter(|_| valid) else {
        reg.accounts.throttle.hit(&key);
        let message = lang.t(
            "This e-mail address and this password do not match an account.",
            "Cette adresse e-mail et ce mot de passe ne correspondent à aucun compte.",
        );
        return login_view(&req, lang, &fields, Some(message), 422);
    };
    reg.accounts.throttle.clear(&key);
    see_other(safe_next(&fields.next, lang)).cookie(reg.accounts.session_cookie(&user, secure(&req)))
}

fn signup_view(req: &Request, lang: Lang, fields: &Fields, errors: &[String], status: u16) -> Response {
    let mut content: Vec<Element> = errors.iter().map(|e| alert(e)).collect();
    content.push(
        form()
            .class("form")
            .attr("method", "post")
            .attr("action", format!("/{}/signup", lang.code()))
            .child(field(
                lang.t("Public name (owner of your packages)", "Nom public (propriétaire de vos paquets)"),
                "name",
                "text",
                &fields.name,
                "username",
            ))
            .child(p_text("hint", lang.t("2 to 39 of a-z, 0-9, - and _.", "2 à 39 caractères parmi a-z, 0-9, - et _.")))
            .child(field(lang.t("E-mail (never shown)", "Adresse e-mail (jamais montrée)"), "email", "email", &fields.email, "email"))
            .child(field(
                lang.t("Password (8 characters or more)", "Mot de passe (8 caractères ou plus)"),
                "password",
                "password",
                "",
                "new-password",
            ))
            .child(field(
                lang.t("The password again", "Le mot de passe à nouveau"),
                "password_confirmation",
                "password",
                "",
                "new-password",
            ))
            .child(button().class("btn btn--primary").attr("type", "submit").text(lang.t("Create my account", "Créer mon compte"))),
    );
    content.push(
        p().class("note")
            .child(a().href(format!("/{}/login", lang.code())).text(lang.t("I already have an account", "J'ai déjà un compte"))),
    );
    auth_page(req, lang, "/signup", lang.t("Create an account", "Créer un compte"), content, status)
}

/// `GET /{lang}/signup`.
pub async fn signup_page(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    signup_view(&req, lang, &Fields::default(), &[], 200)
}

/// `POST /{lang}/signup`.
pub async fn signup(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let name = fields.name.trim().to_owned();
    let email = accounts::clean_email(&fields.email);
    let mut errors = Vec::new();
    if !accounts::is_user_name(&name) {
        errors.push(
            lang.t(
                "The public name: 2 to 39 of a-z, 0-9, - and _, starting with a letter or a digit.",
                "Le nom public : 2 à 39 caractères parmi a-z, 0-9, - et _, commençant par une lettre ou un chiffre.",
            )
            .to_owned(),
        );
    }
    if email.is_none() {
        errors.push(lang.t("This is not an e-mail address.", "Ce n'est pas une adresse e-mail.").to_owned());
    }
    if fields.password.chars().count() < 8 || fields.password.len() > 1024 {
        errors.push(lang.t("The password: 8 characters or more.", "Le mot de passe : 8 caractères ou plus.").to_owned());
    } else if fields.password != fields.password_confirmation {
        errors.push(lang.t("The two passwords are different.", "Les deux mots de passe sont différents.").to_owned());
    }
    let taken_email = lang.t("This e-mail address already has an account.", "Cette adresse e-mail a déjà un compte.");
    let taken_name = lang.t("This public name is taken.", "Ce nom public est déjà pris.");
    if let (true, Some(email)) = (errors.is_empty(), &email) {
        match (reg.store.user_by_email(email).await, reg.store.user_by_name(&name).await) {
            (Ok(by_email), Ok(by_name)) => {
                if by_email.is_some() {
                    errors.push(taken_email.to_owned());
                }
                if by_name.is_some() {
                    errors.push(taken_name.to_owned());
                }
            }
            (Err(e), _) | (_, Err(e)) => return unavailable(&req, e),
        }
    }
    let Some(email) = email.filter(|_| errors.is_empty()) else {
        return signup_view(&req, lang, &fields, &errors, 422);
    };
    let hash = match reg.accounts.hash(&fields.password).await {
        Ok(h) => h,
        Err(_) => {
            let e = lang.t("This password cannot be used.", "Ce mot de passe ne peut pas servir.");
            return signup_view(&req, lang, &fields, &[e.to_owned()], 422);
        }
    };
    let user = User { id: 0, email, name, password_hash: hash, session_version: 0, created_at: time::now() };
    let user = match reg.store.create_user(&user).await {
        Ok(u) => u,
        Err(StoreError::Conflict(_)) => {
            let e = format!("{taken_email} / {taken_name}");
            return signup_view(&req, lang, &fields, &[e], 422);
        }
        Err(e) => return unavailable(&req, e),
    };
    see_other(format!("/{}/account", lang.code())).cookie(reg.accounts.session_cookie(&user, secure(&req)))
}

/// `POST /{lang}/logout`.
pub async fn logout(req: Request) -> Response {
    let lang = lang_of(&req).unwrap_or(Lang::Fr);
    see_other(home_path(lang)).cookie(Cookie::new(SESSION_COOKIE, "").path("/").http_only(true).max_age(std::time::Duration::ZERO))
}

fn to_login(lang: Lang) -> Response {
    see_other(format!("/{0}/login?next=/{0}/account", lang.code()))
}

fn account_view(req: &Request, lang: Lang, user: &User, tokens: &[Token], new_token: Option<&str>, error: Option<&str>) -> Response {
    let mut content: Vec<Element> = vec![p().class("lead").text(match lang {
        Lang::En => format!("Logged in as {} ({}).", user.name, user.email),
        Lang::Fr => format!("Connecté en tant que {} ({}).", user.name, user.email),
    })];
    if let Some(e) = error {
        content.push(alert(e));
    }
    if let Some(token) = new_token {
        content.push(
            div()
                .class("token-new")
                .attr("role", "status")
                .child(p().child(strong().text(lang.t(
                    "Your new token, shown only this once: copy it now.",
                    "Votre nouveau jeton, montré cette fois seulement : copiez-le maintenant.",
                ))))
                .child(pre().class("cmd").child(code().text(token.to_owned()))),
        );
    }
    content.push(h2().text(lang.t("API tokens", "Jetons d'API")));
    content.push(p_text(
        "note",
        lang.t(
            "A token publishes and withdraws the versions of your packages: `Authorization: Bearer <token>`. Only its SHA-256 is kept.",
            "Un jeton publie et retire les versions de vos paquets : `Authorization: Bearer <jeton>`. Seul son SHA-256 est gardé.",
        ),
    ));
    if tokens.is_empty() {
        content.push(p().class("empty").text(lang.t("No token yet.", "Aucun jeton pour l'instant.")));
    } else {
        content.push(ul().class("tokens").children(tokens.iter().map(|t| {
            let used = match t.last_used_at {
                Some(when) => format!("{} {}", lang.t("last used", "dernier usage le"), time::day(when)),
                None => lang.t("never used", "jamais utilisé").to_owned(),
            };
            li().class("token")
                .child(strong().text(t.name.clone()))
                .child(code().text(format!("rythme_{}_…", t.id)))
                .child(span().class("token__meta").text(format!("{} {} · {used}", lang.t("created", "créé le"), time::day(t.created_at))))
                .child(
                    form()
                        .attr("method", "post")
                        .attr("action", format!("/{}/account/tokens/{}/revoke", lang.code(), t.id))
                        .child(button().class("btn btn--sm btn--stop").attr("type", "submit").text(lang.t("Revoke", "Révoquer"))),
                )
        })));
    }
    content.push(
        form()
            .class("form form--inline")
            .attr("method", "post")
            .attr("action", format!("/{}/account/tokens", lang.code()))
            .child(field(lang.t("Name of a new token", "Nom d'un nouveau jeton"), "name", "text", "", "off"))
            .child(button().class("btn btn--primary").attr("type", "submit").text(lang.t("Create a token", "Créer un jeton"))),
    );
    content.push(
        form()
            .class("logout")
            .attr("method", "post")
            .attr("action", format!("/{}/logout", lang.code()))
            .child(button().class("btn btn--ghost").attr("type", "submit").text(lang.t("Log out", "Se déconnecter"))),
    );
    auth_page(req, lang, "/account", lang.t("Your account", "Votre compte"), content, if error.is_some() { 422 } else { 200 })
}

/// `GET /{lang}/account`.
pub async fn account(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(user) = current_user(&req).await else {
        return to_login(lang);
    };
    match registry(&req).store.tokens(user.id).await {
        Ok(tokens) => account_view(&req, lang, &user, &tokens, None, None),
        Err(e) => unavailable(&req, e),
    }
}

/// The most tokens an account may hold.
const MAX_TOKENS: usize = 20;

/// `POST /{lang}/account/tokens`: a new token, shown once.
pub async fn create_token(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(user) = current_user(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let name = fields.name.trim().to_owned();
    let tokens = match reg.store.tokens(user.id).await {
        Ok(t) => t,
        Err(e) => return unavailable(&req, e),
    };
    let problem = if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        Some(lang.t(
            "Give the token a name of 1 to 64 characters, like “laptop” or “ci”.",
            "Donnez au jeton un nom de 1 à 64 caractères, comme « portable » ou « ci ».",
        ))
    } else if tokens.len() >= MAX_TOKENS {
        Some(lang.t("20 tokens at most: revoke one first.", "20 jetons au plus : révoquez-en un d'abord."))
    } else {
        None
    };
    if let Some(problem) = problem {
        return account_view(&req, lang, &user, &tokens, None, Some(problem));
    }
    let (id, token) = accounts::new_token();
    let stored = Token { id, user_id: user.id, name, hash: accounts::hash_token(&token), created_at: time::now(), last_used_at: None };
    if let Err(e) = reg.store.create_token(&stored).await {
        return unavailable(&req, e);
    }
    let mut tokens = tokens;
    tokens.insert(0, stored);
    account_view(&req, lang, &user, &tokens, Some(&token), None)
}

/// `POST /{lang}/account/tokens/{id}/revoke`.
pub async fn revoke_token(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(user) = current_user(&req).await else {
        return to_login(lang);
    };
    let id = req.param("id").unwrap_or("").to_owned();
    if let Err(e) = registry(&req).store.delete_token(user.id, &id).await {
        return unavailable(&req, e);
    }
    see_other(format!("/{}/account", lang.code()))
}
