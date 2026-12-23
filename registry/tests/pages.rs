//! The pages, in French and English: home and search, a package, publishing, accounts.

mod common;

use common::*;

#[tokio::test]
async fn the_root_follows_the_browser() {
    let client = client().await;
    let res = client.get("/").header("accept-language", "en-GB,en;q=0.9").await;
    assert!(res.status().is_redirection());
    assert_eq!(res.header("location"), Some("/en/"));
    let res = client.get("/").header("accept-language", "fr-FR").await;
    assert_eq!(res.header("location"), Some("/fr/"));
    let res = client.get("/").await;
    assert_eq!(res.header("location"), Some("/fr/"));
}

#[tokio::test]
async fn home_and_search_in_both_languages() {
    let client = client().await;
    let fr = client.get("/fr/").await;
    assert_eq!(fr.status(), 200);
    let html = fr.text();
    assert!(html.contains(r#"<html lang="fr""#), "{html}");
    assert!(html.contains("Les paquets de Rythme"));
    assert!(
        html.contains("Aucun paquet pour l'instant")
            || html.contains("Aucun paquet pour l&#39;instant")
            || html.contains("Aucun paquet pour l&#x27;instant")
    );
    assert!(html.contains(r#"href="/en/""#), "the switch to English");
    assert!(fr.header("content-security-policy").is_some_and(|csp| csp.contains("default-src 'self'")));
    let en = client.get("/en/").await.text();
    assert!(en.contains("Packages for Rythme"));
    assert!(en.contains("name=\"viewport\""));

    let (_, token) = account(&client, "ada").await;
    let mut description = manifest("mathlib", "1.0.0");
    description = description.replace("Vectors, matrices", "Vectors <i>and</i> matrices");
    let body = targz(&[("rythme.toml", description.as_bytes()), ("src/main.ry", b"1\n")]);
    assert_eq!(publish(&client, &token, "mathlib", "1.0.0", body).await.status(), 201);
    let found = client.get("/en/?q=vectors").await.text();
    assert!(found.contains("1 package(s) for"), "{found}");
    assert!(found.contains(r#"href="/en/packages/mathlib""#));
    assert!(!found.contains("<i>and</i>"), "descriptions are escaped");
    let none = client.get("/fr/?q=introuvable").await.text();
    assert!(none.contains("0 paquet(s)"));
}

#[tokio::test]
async fn the_page_of_a_package() {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    assert_eq!(publish(&client, &token, "mathlib", "1.0.0", package("mathlib", "1.0.0")).await.status(), 201);
    for lang in ["fr", "en"] {
        let res = client.get(&format!("/{lang}/packages/mathlib")).await;
        assert_eq!(res.status(), 200);
        let html = res.text();
        assert!(html.contains("rythme add mathlib"), "{html}");
        assert!(html.contains("registry = ") && html.contains("RYTHME_REGISTRY"), "the address of this registry: {html}");
        assert!(html.contains("<h2>Mathlib</h2>"), "the README, rendered: {html}");
        assert!(html.contains("<strong>Rythme</strong>"));
        assert!(!html.contains("<script>alert"), "raw HTML is escaped");
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.to_lowercase().contains("javascript:"));
        assert!(html.contains("/api/v1/packages/mathlib/1.0.0/archive"));
        assert!(html.contains("sha256:"));
        assert!(html.contains("ada"), "the owner");
    }
    let fr = client.get("/fr/packages/mathlib").await.text();
    assert!(fr.contains("Ajoutez-le à votre projet"));
    let res = client.get("/fr/packages/nothing").await;
    assert_eq!(res.status(), 404);
    assert!(
        res.text().contains("Cette page n'existe pas")
            || res.text().contains("Cette page n&#39;existe pas")
            || res.text().contains("Cette page n&#x27;existe pas")
    );
    assert_eq!(client.get("/de/").await.status(), 404);
    assert_eq!(client.get("/en/packages/Bad-Name").await.status(), 404);
}

#[tokio::test]
async fn how_to_publish() {
    let client = client().await;
    let en = client.get("/en/publish").await;
    assert_eq!(en.status(), 200);
    let html = en.text();
    assert!(html.contains("tar -czf"));
    assert!(html.contains("/api/v1/packages/mathlib/1.2.0"));
    let fr = client.get("/fr/publish").await.text();
    assert!(fr.contains("Publier un paquet"));
}

#[tokio::test]
async fn sign_up_log_in_log_out() {
    let client = client().await;
    // The account page needs a session.
    let res = client.get("/en/account").await;
    assert_eq!(res.status(), 303);
    assert_eq!(res.header("location"), Some("/en/login?next=/en/account"));
    assert_eq!(client.get("/fr/signup").await.status(), 200);
    assert_eq!(client.get("/fr/login").await.status(), 200);

    let (agent, _) = account(&client, "ada").await;
    let page = agent.get("/en/account").await;
    assert_eq!(page.status(), 200);
    assert_eq!(page.header("cache-control"), Some("no-store"));
    let html = page.text();
    assert!(html.contains("ada@example.com"));
    // The token is shown once only: not on the page any more.
    assert!(find_token(&html).is_none());
    assert!(html.contains("rythme_"), "its id is listed");
    assert!(agent.cookie(rythme_registry::accounts::SESSION_COOKIE).is_some());

    // Log out, then back in.
    let res = agent.post("/en/logout").await;
    assert_eq!(res.status(), 303);
    assert_eq!(agent.get("/en/account").await.status(), 303);
    let res =
        agent.post("/fr/login").form(&[("email", "ADA@example.com "), ("password", "a long password"), ("next", "/fr/account")]).await;
    assert_eq!(res.status(), 303, "{}", res.text());
    assert_eq!(res.header("location"), Some("/fr/account"));
    assert_eq!(agent.get("/fr/account").await.status(), 200);

    // Never to another site.
    let res = client
        .agent()
        .post("/en/login")
        .form(&[("email", "ada@example.com"), ("password", "a long password"), ("next", "//evil.example")])
        .await;
    assert_eq!(res.header("location"), Some("/en/account"));
    let res = client
        .agent()
        .post("/en/login")
        .form(&[("email", "ada@example.com"), ("password", "a long password"), ("next", "/\t/evil.example")])
        .await;
    assert_eq!(res.header("location"), Some("/en/account"));
}

#[tokio::test]
async fn sign_up_refusals() {
    let client = client().await;
    let form = |name: &'static str, email: &'static str, password: &'static str, again: &'static str| {
        [("name", name), ("email", email), ("password", password), ("password_confirmation", again)]
    };
    let cases = [
        form("A", "ada@example.com", "a long password", "a long password"),
        form("ada", "not an address", "a long password", "a long password"),
        form("ada", "ada@example.com", "short", "short"),
        form("ada", "ada@example.com", "a long password", "another password"),
    ];
    for case in cases {
        let res = client.post("/en/signup").form(&case).await;
        assert_eq!(res.status(), 422, "{case:?}");
        assert!(res.text().contains("role=\"alert\""));
    }
    account(&client, "ada").await;
    let res = client.post("/en/signup").form(&form("ada2", "ada@example.com", "a long password", "a long password")).await;
    assert_eq!(res.status(), 422);
    assert!(res.text().contains("already has an account"));
    let res = client.post("/fr/signup").form(&form("ada", "other@example.com", "a long password", "a long password")).await;
    assert_eq!(res.status(), 422);
    assert!(res.text().contains("déjà pris"));
}

#[tokio::test]
async fn failed_logins_are_throttled() {
    let client = client().await;
    account(&client, "ada").await;
    for _ in 0..5 {
        let res = client.post("/en/login").form(&[("email", "ada@example.com"), ("password", "wrong password")]).await;
        assert_eq!(res.status(), 422);
    }
    let res = client.post("/en/login").form(&[("email", "ada@example.com"), ("password", "a long password")]).await;
    assert_eq!(res.status(), 429);
    assert!(res.header("retry-after").is_some());
}

#[tokio::test]
async fn tokens_on_the_account_page() {
    let client = client().await;
    let (agent, token) = account(&client, "ada").await;
    // A token needs a name.
    let res = agent.post("/en/account/tokens").form(&[("name", " ")]).await;
    assert_eq!(res.status(), 422);
    // Someone else's session cannot revoke it.
    let (eve, _) = account(&client, "eve").await;
    let id = &token[7..19];
    eve.post(&format!("/en/account/tokens/{id}/revoke")).await;
    assert_eq!(publish(&client, &token, "mathlib", "1.0.0", package("mathlib", "1.0.0")).await.status(), 201);
    // Not without a session.
    let res = client.post(&format!("/en/account/tokens/{id}/revoke")).await;
    assert_eq!(res.status(), 303);
    assert_eq!(publish(&client, &token, "mathlib", "1.0.1", package("mathlib", "1.0.1")).await.status(), 201);
    let html = agent.get("/en/account").await.text();
    assert!(html.contains("last used"), "{html}");
}

#[tokio::test]
async fn files_of_the_site() {
    let client = client().await;
    let css = client.get("/registry.css").await;
    assert_eq!(css.status(), 200);
    assert!(css.text().contains("--accent"));
    assert_eq!(client.get("/logo.svg").await.status(), 200);
    let robots = client.get("/robots.txt").await.text();
    assert!(robots.contains("Disallow: /en/account"));
}

#[tokio::test]
async fn an_installable_app() {
    let client = client().await;
    for lang in ["fr", "en"] {
        let manifest = client.get(&format!("/{lang}/manifest.webmanifest")).await;
        assert_eq!(manifest.status(), 200);
        assert_eq!(manifest.header("content-type"), Some("application/manifest+json"));
        let json: serde_json::Value = manifest.json();
        assert_eq!(json["start_url"], format!("/{lang}/?source=app"));
        assert_eq!(json["display"], "standalone");
        for icon in json["icons"].as_array().unwrap() {
            let png = client.get(icon["src"].as_str().unwrap()).await;
            assert_eq!(png.status(), 200);
            assert!(png.bytes().starts_with(b"\x89PNG"));
        }
        let home = client.get(&format!("/{lang}/")).await.text();
        assert!(home.contains(&format!(r#"<link rel="manifest" href="/{lang}/manifest.webmanifest"/>"#)), "{home}");
        assert!(home.contains(r#"navigator.serviceWorker.register("/sw.js")"#));
        let offline = client.get(&format!("/{lang}/offline")).await;
        assert_eq!(offline.status(), 200);
        assert!(offline.text().contains("noindex"));
    }
    assert_eq!(client.get("/de/manifest.webmanifest").await.status(), 404);
    let worker = client.get("/sw.js").await;
    assert_eq!(worker.status(), 200);
    let js = worker.text();
    // The private pages and the API are never kept.
    for private in ["/api/", "/fr/account", "/en/login", "/fr/signup"] {
        assert!(js.contains(&format!("\"{private}\"")), "{js}");
    }
    assert!(js.contains("no-store"));
    assert!(!js.contains("__"), "{js}");
}

#[tokio::test]
async fn a_share_card_and_a_full_footer() {
    let client = client().await;
    let home = client.get("/fr/").await.text();
    assert!(home.contains(r#"<meta property="og:image" content="http"#), "{home}");
    assert!(home.contains("/pwa/share-fr.png"));
    assert!(home.contains(r#"<meta name="twitter:card" content="summary_large_image"/>"#));
    assert!(home.contains(r#"<meta property="og:image:width" content="1200"/>"#));
    let card = client.get("/pwa/share-en.png").await;
    assert_eq!(card.status(), 200);
    assert!(card.bytes().starts_with(b"\x89PNG"));
    assert_eq!(client.get("/pwa/nothing.png").await.status(), 404);
    for text in [
        "Registre",
        "Publier un paquet",
        "Installer Rythme",
        "Le manuel",
        "© 2026 Maxime Nathan Lestage. Tous droits réservés.",
        "programmer de tout",
        "Rythme est un projet indépendant",
        "Conçu et développé par Maxime Nathan Lestage",
        r##"href="#top" aria-label="Haut de page""##,
    ] {
        assert!(home.contains(text), "{text}");
    }
    // The website of Rythme is on GitHub Pages, and every link to its manual goes there.
    let manual = home.matches("https://maxlestage.github.io/Rythme/fr/reference/").count();
    assert!(manual > 0 && manual == home.matches("/fr/reference/").count(), "{home}");
    let en = client.get("/en/publish").await.text();
    assert!(en.contains("Registry") && en.contains("Install Rythme") && en.contains(r#"href="/fr/publish""#));
}

#[tokio::test]
async fn the_account_comes_in_a_server_island_and_public_pages_can_be_kept() {
    let client = client().await;
    let home = client.get("/fr/").await;
    assert_eq!(home.header("cache-control"), Some("public, max-age=30, stale-while-revalidate=300"));
    let html = home.text();
    assert!(html.contains(r#"<active-server-island data-src="/fr/fragments/account">"#), "{html}");
    assert!(home.header("content-security-policy").unwrap().contains("'sha256-"));
    // Nobody logged in: the plain link.
    let anonymous = client.get("/fr/fragments/account").await;
    assert_eq!(anonymous.header("cache-control"), Some("private, no-store"));
    assert!(anonymous.text().contains(">Compte</a>"), "{}", anonymous.text());
    // Logged in: the name, and private pages keep a plain link.
    let (agent, _) = account(&client, "ada").await;
    let mine = agent.get("/en/fragments/account").await.text();
    assert!(mine.contains("nav__avatar") && mine.contains("ada"), "{mine}");
    let page = agent.get("/en/account").await;
    assert_eq!(page.header("cache-control"), Some("no-store"));
    assert!(!page.text().contains("active-server-island"));
}
