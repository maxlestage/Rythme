//! The login system through the pages and their JSON endpoints, against the store in
//! memory: passkeys (adding, logging in, signing up), two-factor authentication with an
//! authenticator app and recovery codes, sessions, password rules and changes, and the
//! recent security activity.

mod common;

use std::sync::Arc;

use common::account;
use common::authenticator::{self, Authenticator, Ceremony, Key, b64, unb64};
use paquets::auth::Totp;
use paquets::vitesse::test::{TestAgent, TestClient};
use rythme_registry::accounts::{Accounts, PENDING_COOKIE, SESSION_COOKIE};
use rythme_registry::server::{Registry, app};
use rythme_registry::store::{MAX_EVENTS, MemoryStore, SecurityEvent, Store};
use serde_json::{Value, json};

const SITE: &str = "https://paquets.example";
const RP_ID: &str = "paquets.example";
const PASSWORD: &str = "a long password";

/// The registry at a public address of its own (`SITE_URL`): the origin of passkeys.
async fn client() -> TestClient {
    let accounts = Accounts::new("the secret of the tests, long enough for HMAC ....", true);
    app(Registry::new(Arc::new(MemoryStore::new()), accounts, Some(SITE.into()))).test().await
}

/// The text between `start` and the next `end`, after `start`.
fn between<'a>(html: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let from = html.find(start)? + start.len();
    let to = html[from..].find(end)? + from;
    Some(&html[from..to])
}

fn all_between<'a>(mut html: &'a str, start: &str, end: &str) -> Vec<&'a str> {
    let mut found = Vec::new();
    while let Some(from) = html.find(start) {
        html = &html[from + start.len()..];
        let Some(to) = html.find(end) else { break };
        found.push(&html[..to]);
        html = &html[to..];
    }
    found
}

async fn log_in(client: &TestClient, email: &str, password: &str) -> (TestAgent, paquets::vitesse::test::TestResponse) {
    let agent = client.agent();
    let res = agent.post("/en/login").form(&[("email", email), ("password", password), ("next", "/en/account")]).await;
    (agent, res)
}

// ----- passkeys ----------------------------------------------------------------------------------

/// Adds a passkey of `authenticator` to the account of `agent` through the endpoints,
/// as `/auth.js` does: the handle the server gave is kept in the authenticator.
async fn add_passkey(agent: &TestAgent, authenticator: &mut Authenticator, name: &str) -> paquets::vitesse::test::TestResponse {
    let options: Value = agent.post("/en/account/passkeys/options").json(&json!({})).await.json();
    assert_eq!(options["rp"]["id"], RP_ID, "{options}");
    assert_eq!(options["attestation"], "none");
    assert_eq!(options["authenticatorSelection"]["residentKey"], "required");
    assert_eq!(options["authenticatorSelection"]["userVerification"], "required");
    authenticator.user_handle = unb64(options["user"]["id"].as_str().unwrap());
    let ceremony = Authenticator::ceremony("webauthn.create", options["challenge"].as_str().unwrap(), SITE, RP_ID);
    agent.post("/en/account/passkeys").json(&json!({ "credential": authenticator.registration_json(&ceremony), "name": name })).await
}

/// Logs in with a passkey: a new browser, its options, the assertion.
async fn passkey_login(
    client: &TestClient,
    authenticator: &Authenticator,
    counter: u32,
) -> (TestAgent, paquets::vitesse::test::TestResponse) {
    let agent = client.agent();
    let options: Value = agent.post("/en/login/passkey/options").json(&json!({})).await.json();
    assert_eq!(options["rpId"], RP_ID);
    assert_eq!(options["userVerification"], "required");
    let ceremony = Ceremony { counter, ..Authenticator::ceremony("webauthn.get", options["challenge"].as_str().unwrap(), SITE, RP_ID) };
    let res = agent
        .post("/en/login/passkey")
        .json(&json!({ "credential": authenticator.assertion_json(&ceremony), "next": "/en/account" }))
        .await;
    (agent, res)
}

#[tokio::test]
async fn passkeys_are_added_and_log_in() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let mut key = Authenticator::new(Key::es256(7), b"ada-laptop");
    let res = add_passkey(&agent, &mut key, "laptop").await;
    assert_eq!(res.status(), 200, "{}", res.text());
    assert_eq!(res.json::<Value>()["redirect"], "/en/account?notice=passkey_added#passkeys");
    let page = agent.get("/en/account?notice=passkey_added").await.text();
    assert!(page.contains("Passkey added: you can log in with it now."), "{page}");
    assert!(page.contains("<strong>laptop</strong>"));
    assert!(page.contains("Passkey added: “laptop”"), "the security activity");
    // A second one, of another algorithm; the first is excluded from its options.
    let options: Value = agent.post("/en/account/passkeys/options").json(&json!({})).await.json();
    assert_eq!(options["excludeCredentials"][0]["id"], b64(b"ada-laptop"));
    let mut phone = Authenticator::new(Key::eddsa(3), b"ada-phone");
    assert_eq!(add_passkey(&agent, &mut phone, "").await.status(), 200);

    // Logging in with each, in a new browser: no password, no second factor.
    let (browser, res) = passkey_login(&client, &key, 0).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    assert_eq!(res.json::<Value>()["redirect"], "/en/account");
    assert!(browser.cookie(SESSION_COOKIE).is_some());
    let page = browser.get("/en/account").await;
    assert_eq!(page.status(), 200);
    assert!(page.text().contains("Logged in (passkey “laptop”)"), "{}", page.text());
    let (_, res) = passkey_login(&client, &phone, 0).await;
    assert_eq!(res.status(), 200, "{}", res.text());

    // The same name twice is fine, the same credential twice is not.
    let mut again = Authenticator::new(Key::es256(7), b"ada-laptop");
    assert_eq!(add_passkey(&agent, &mut again, "again").await.status(), 409);
}

#[tokio::test]
async fn passkey_challenges_are_used_once_and_bound() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let (eve, _) = account(&client, "eve").await;
    let mut key = Authenticator::new(Key::es256(7), b"ada-key");
    // A challenge the server never gave.
    let made_up = Authenticator::ceremony("webauthn.create", "bWFkZS11cA", SITE, RP_ID);
    let res = agent.post("/en/account/passkeys").json(&json!({ "credential": key.registration_json(&made_up) })).await;
    assert_eq!(res.status(), 400);
    // A challenge given to another account.
    let options: Value = eve.post("/en/account/passkeys/options").json(&json!({})).await.json();
    let theirs = Authenticator::ceremony("webauthn.create", options["challenge"].as_str().unwrap(), SITE, RP_ID);
    assert_eq!(agent.post("/en/account/passkeys").json(&json!({ "credential": key.registration_json(&theirs) })).await.status(), 400);
    // A login challenge to register: no.
    let login: Value = agent.post("/en/login/passkey/options").json(&json!({})).await.json();
    let wrong = Authenticator::ceremony("webauthn.create", login["challenge"].as_str().unwrap(), SITE, RP_ID);
    assert_eq!(agent.post("/en/account/passkeys").json(&json!({ "credential": key.registration_json(&wrong) })).await.status(), 400);
    // Another origin, and the challenge is gone after it.
    let options: Value = agent.post("/en/account/passkeys/options").json(&json!({})).await.json();
    key.user_handle = unb64(options["user"]["id"].as_str().unwrap());
    let challenge = options["challenge"].as_str().unwrap();
    let phished = Authenticator::ceremony("webauthn.create", challenge, "https://paquets.example.evil", RP_ID);
    assert_eq!(agent.post("/en/account/passkeys").json(&json!({ "credential": key.registration_json(&phished) })).await.status(), 422);
    let good = Authenticator::ceremony("webauthn.create", challenge, SITE, RP_ID);
    assert_eq!(agent.post("/en/account/passkeys").json(&json!({ "credential": key.registration_json(&good) })).await.status(), 400);
    // Without a session: nothing.
    let res = client.post("/en/account/passkeys/options").json(&json!({})).await;
    assert_eq!(res.status(), 401);

    // A login answer replayed.
    assert_eq!(add_passkey(&agent, &mut key, "key").await.status(), 200);
    let browser = client.agent();
    let options: Value = browser.post("/en/login/passkey/options").json(&json!({})).await.json();
    let ceremony = Authenticator::ceremony("webauthn.get", options["challenge"].as_str().unwrap(), SITE, RP_ID);
    let body = json!({ "credential": key.assertion_json(&ceremony) });
    assert_eq!(browser.post("/en/login/passkey").json(&body).await.status(), 200);
    assert_eq!(client.agent().post("/en/login/passkey").json(&body).await.status(), 400);
}

#[tokio::test]
async fn passkey_logins_are_checked() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let mut key = Authenticator::new(Key::rs256(), b"ada-rsa");
    assert_eq!(add_passkey(&agent, &mut key, "rsa").await.status(), 200);
    let attempt = |c: Ceremony| json!({ "credential": key.assertion_json(&c) });
    // Each of these is refused, with a fresh challenge each time.
    let mutations: Vec<Box<dyn Fn(Ceremony) -> Ceremony>> = vec![
        Box::new(|c| Ceremony { origin: "https://evil.example".into(), ..c }),
        Box::new(|c| Ceremony { rp_id: "evil.example".into(), ..c }),
        Box::new(|c| Ceremony { flags: authenticator::UP, ..c }),
        Box::new(|c| Ceremony { flags: authenticator::UV, ..c }),
    ];
    for mutate in &mutations {
        let browser = client.agent();
        let options: Value = browser.post("/en/login/passkey/options").json(&json!({})).await.json();
        let c = mutate(Authenticator::ceremony("webauthn.get", options["challenge"].as_str().unwrap(), SITE, RP_ID));
        let res = browser.post("/en/login/passkey").json(&attempt(c)).await;
        assert_eq!(res.status(), 401, "{}", res.text());
        assert!(browser.cookie(SESSION_COOKIE).is_none());
    }
    // A signature by another key with the same credential id.
    let thief = Authenticator { key: Key::es256(9), id: key.id.clone(), user_handle: key.user_handle.clone() };
    assert_eq!(passkey_login(&client, &thief, 0).await.1.status(), 401);
    // Another user handle.
    let lost = Authenticator { key: Key::rs256(), id: key.id.clone(), user_handle: b"someone else".to_vec() };
    assert_eq!(passkey_login(&client, &lost, 0).await.1.status(), 401);
    // A credential the site does not know: the browser is told which, to forget it.
    let unknown = Authenticator { key: Key::es256(5), id: b"unknown".to_vec(), user_handle: key.user_handle.clone() };
    let res = passkey_login(&client, &unknown, 0).await.1;
    assert_eq!(res.status(), 401);
    assert_eq!(res.json::<Value>()["unknownCredential"], b64(b"unknown"));
}

#[tokio::test]
async fn the_counter_of_a_passkey_only_goes_up() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let mut key = Authenticator::new(Key::es256(4), b"ada-counter");
    assert_eq!(add_passkey(&agent, &mut key, "key").await.status(), 200);
    // 3, then 3 again (a clone?), then 2, then 4.
    assert_eq!(passkey_login(&client, &key, 3).await.1.status(), 200);
    assert_eq!(passkey_login(&client, &key, 3).await.1.status(), 401);
    assert_eq!(passkey_login(&client, &key, 2).await.1.status(), 401);
    assert_eq!(passkey_login(&client, &key, 4).await.1.status(), 200);
}

#[tokio::test]
async fn sign_up_with_a_passkey_only() {
    let client = client().await;
    let browser = client.agent();
    // The name and the address are checked first.
    let res = browser.post("/en/signup/passkey/options").json(&json!({ "name": "A", "email": "nope" })).await;
    assert_eq!(res.status(), 422);
    assert!(res.json::<Value>()["error"].as_str().unwrap().contains("public name"));
    let options: Value =
        browser.post("/en/signup/passkey/options").json(&json!({ "name": "grace", "email": "Grace@Example.com" })).await.json();
    assert_eq!(options["user"]["name"], "grace@example.com");
    assert_eq!(options["user"]["displayName"], "grace");
    let mut key = Authenticator::new(Key::es256(11), b"grace-key");
    key.user_handle = unb64(options["user"]["id"].as_str().unwrap());
    let ceremony = Authenticator::ceremony("webauthn.create", options["challenge"].as_str().unwrap(), SITE, RP_ID);
    let res = browser.post("/en/signup/passkey").json(&json!({ "credential": key.registration_json(&ceremony) })).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    let page = browser.get("/en/account").await.text();
    assert!(page.contains("Account created with a passkey"), "{page}");
    assert!(page.contains("Set a password"), "no password yet");
    // No password: the password form never logs in.
    let (_, res) = log_in(&client, "grace@example.com", "").await;
    assert_eq!(res.status(), 422);
    // The passkey does.
    assert_eq!(passkey_login(&client, &key, 0).await.1.status(), 200);
    // The only way in cannot be removed.
    let id = b64(b"grace-key");
    let res = browser.post(&format!("/en/account/passkeys/{id}/delete")).await;
    assert_eq!(res.header("location"), Some("/en/account?notice=last_passkey"));
    let page = browser.get("/en/account?notice=last_passkey").await.text();
    assert!(page.contains("only way into your account"));
    assert!(page.contains("<strong>grace-key</strong>") || page.contains("grace"));
    // A password, without a current one; then the passkey may go.
    let res = browser
        .post("/en/account/password")
        .form(&[("password", "violet ink on paper"), ("password_confirmation", "violet ink on paper")])
        .await;
    assert_eq!(res.status(), 303, "{}", res.text());
    let res = browser.post(&format!("/en/account/passkeys/{id}/delete")).await;
    assert_eq!(res.header("location"), Some("/en/account?notice=passkey_removed"));
    let (_, res) = log_in(&client, "grace@example.com", "violet ink on paper").await;
    assert_eq!(res.status(), 303);
    // The deleted passkey is unknown now.
    assert_eq!(passkey_login(&client, &key, 0).await.1.status(), 401);
    // The same address again: taken.
    let res = client.agent().post("/en/signup/passkey/options").json(&json!({ "name": "grace2", "email": "grace@example.com" })).await;
    assert_eq!(res.status(), 422);
}

#[tokio::test]
async fn someone_else_cannot_remove_a_passkey() {
    let client = client().await;
    let (ada, _) = account(&client, "ada").await;
    let (eve, _) = account(&client, "eve").await;
    let mut key = Authenticator::new(Key::es256(7), b"ada-key");
    assert_eq!(add_passkey(&ada, &mut key, "key").await.status(), 200);
    let res = eve.post(&format!("/en/account/passkeys/{}/delete", b64(b"ada-key"))).await;
    assert_eq!(res.header("location"), Some("/en/account?notice=nothing"));
    assert_eq!(passkey_login(&client, &key, 0).await.1.status(), 200);
}

// ----- two-factor authentication -------------------------------------------------------------

#[test]
fn totp_follows_rfc_6238() {
    // RFC 6238, appendix B: the SHA-1 secret "12345678901234567890", 8 digits.
    let totp = Totp::new(b"12345678901234567890".to_vec()).digits(8);
    for (time, code) in [
        (59, "94287082"),
        (1_111_111_109, "07081804"),
        (1_111_111_111, "14050471"),
        (1_234_567_890, "89005924"),
        (2_000_000_000, "69279037"),
        (20_000_000_000, "65353130"),
    ] {
        assert_eq!(totp.code_at(time), code, "T = {time}");
    }
    // The registry's codes: 6 digits (the last 6 of the same numbers), 30 seconds, one
    // step of drift either way, and the step that was used.
    let totp = Totp::new(b"12345678901234567890".to_vec());
    assert_eq!(totp.code_at(59), "287082");
    let step = |code: &str, now: i64| rythme_registry::accounts::totp_step(&totp, code, now);
    assert_eq!(step("287082", 59), Some(1));
    assert_eq!(step("287082", 89), Some(1), "one step late");
    assert_eq!(step("287082", 30), Some(1));
    assert_eq!(step("287082", 0), Some(1), "one step early");
    assert_eq!(step("287082", 90), None, "two steps late");
    assert_eq!(step("287 082", 59), Some(1), "spaces are fine");
    assert_eq!(step("287083", 59), None);
    assert_eq!(step("28708", 59), None);
    assert_eq!(step("2870822", 59), None);
}

/// Turns on two-factor authentication for the account of `agent`: its secret and its
/// recovery codes.
async fn enable_two_factor(agent: &TestAgent) -> (Totp, Vec<String>) {
    let res = agent.post("/en/account/2fa/setup").await;
    assert_eq!(res.status(), 200);
    let html = res.text();
    assert!(html.contains("<svg"), "the QR code");
    assert!(html.contains("otpauth://totp/Rythme%20packages:"), "{html}");
    assert!(html.contains(r#"autocomplete="one-time-code""#) && html.contains(r#"inputmode="numeric""#));
    let secret = between(&html, r#"<code class="secret-key">"#, "</code>").unwrap().replace(' ', "");
    let setup = between(&html, r#"name="setup" value=""#, "\"").unwrap().to_owned();
    assert!(!setup.contains(&secret), "the secret is sealed in the form");
    let totp = Totp::from_base32(&secret).unwrap();
    // A wrong code first.
    let wrong = if totp.current_code() == "000000" { "111111" } else { "000000" };
    let res = agent.post("/en/account/2fa/enable").form(&[("setup", setup.as_str()), ("code", wrong)]).await;
    assert_eq!(res.status(), 422);
    let res = agent.post("/en/account/2fa/enable").form(&[("setup", setup.as_str()), ("code", totp.current_code().as_str())]).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    let html = res.text();
    let list = between(&html, r#"<ol class="recovery">"#, "</ol>").unwrap();
    let codes: Vec<String> = all_between(list, "<code>", "</code>").into_iter().map(str::to_owned).collect();
    assert_eq!(codes.len(), 10, "{html}");
    (totp, codes)
}

/// The code of the next time step: the current one served to turn it on.
fn next_code(totp: &Totp) -> String {
    totp.code_at(rythme_registry::time::now() as u64 + 30)
}

#[tokio::test]
async fn two_factor_logins() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let (totp, codes) = enable_two_factor(&agent).await;
    let page = agent.get("/en/account").await.text();
    assert!(page.contains("10 recovery code(s) left"), "{page}");
    assert!(page.contains("Two-factor authentication turned on"));

    // The password is not enough any more.
    let (browser, res) = log_in(&client, "ada@example.com", PASSWORD).await;
    assert_eq!(res.status(), 303);
    assert_eq!(res.header("location"), Some("/en/login/code?next=/en/account"));
    assert!(browser.cookie(SESSION_COOKIE).is_none());
    assert!(browser.cookie(PENDING_COOKIE).is_some());
    assert_eq!(browser.get("/en/account").await.status(), 303);
    let form = browser.get("/en/login/code?next=/en/account").await;
    assert_eq!(form.status(), 200);
    assert!(form.text().contains(r#"autocomplete="one-time-code""#));
    // A wrong code, then the right one, which works once.
    let res = browser.post("/en/login/code").form(&[("code", "000000"), ("next", "/en/account")]).await;
    assert_eq!(res.status(), 422);
    let code = next_code(&totp);
    let res = browser.post("/en/login/code").form(&[("code", code.as_str()), ("next", "/en/account")]).await;
    assert_eq!(res.status(), 303, "{}", res.text());
    assert_eq!(res.header("location"), Some("/en/account"));
    assert!(browser.cookie(SESSION_COOKIE).is_some());
    assert!(browser.cookie(PENDING_COOKIE).is_none(), "the step is over");
    assert!(browser.get("/en/account").await.text().contains("Logged in (password and app code)"));
    let (again, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    let res = again.post("/en/login/code").form(&[("code", code.as_str()), ("next", "/en/account")]).await;
    assert_eq!(res.status(), 422, "a code works once");

    // A recovery code, once.
    let (rescue, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    let res = rescue.post("/en/login/code").form(&[("recovery_code", codes[0].to_uppercase().as_str()), ("next", "/en/account")]).await;
    assert_eq!(res.status(), 303, "{}", res.text());
    let page = rescue.get("/en/account").await.text();
    assert!(page.contains("9 recovery code(s) left"), "{page}");
    assert!(page.contains("A recovery code was used"));
    let (twice, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    let res = twice.post("/en/login/code").form(&[("recovery_code", codes[0].as_str()), ("next", "/en/account")]).await;
    assert_eq!(res.status(), 422, "a recovery code works once");

    // Without the cookie of the first step, the code alone is nothing.
    let res = client.agent().post("/en/login/code").form(&[("recovery_code", codes[1].as_str())]).await;
    assert_eq!(res.status(), 422);
    assert_eq!(client.agent().get("/en/login/code").await.status(), 303);
    // A pending cookie is not a session cookie.
    let (pending, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    let value = pending.cookie(PENDING_COOKIE).unwrap();
    let forged = client.agent();
    forged.set_cookie(SESSION_COOKIE, &value);
    assert_eq!(forged.get("/en/account").await.status(), 303);

    // A passkey needs no code.
    let mut key = Authenticator::new(Key::es256(7), b"ada-key");
    assert_eq!(add_passkey(&agent, &mut key, "key").await.status(), 200);
    assert_eq!(passkey_login(&client, &key, 0).await.1.status(), 200);
}

#[tokio::test]
async fn wrong_codes_are_throttled() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let (totp, _) = enable_two_factor(&agent).await;
    let (browser, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    for _ in 0..5 {
        let res = browser.post("/en/login/code").form(&[("code", "000000")]).await;
        assert_eq!(res.status(), 422);
    }
    let code = next_code(&totp);
    let res = browser.post("/en/login/code").form(&[("code", code.as_str())]).await;
    assert_eq!(res.status(), 429);
    assert!(res.header("retry-after").is_some());
}

#[tokio::test]
async fn turning_two_factor_off_and_new_recovery_codes() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let (totp, codes) = enable_two_factor(&agent).await;
    // New codes need a code of the app (not a recovery code).
    let res = agent.post("/en/account/2fa/recovery").form(&[("code", codes[0].as_str())]).await;
    assert_eq!(res.status(), 422);
    let res = agent.post("/en/account/2fa/recovery").form(&[("code", next_code(&totp).as_str())]).await;
    assert_eq!(res.status(), 200);
    let html = res.text();
    let fresh: Vec<String> = all_between(between(&html, r#"<ol class="recovery">"#, "</ol>").unwrap(), "<code>", "</code>")
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(fresh.len(), 10);
    assert!(fresh.iter().all(|c| !codes.contains(c)));
    // The old codes no longer work; a new one turns it off.
    let res = agent.post("/en/account/2fa/disable").form(&[("code", codes[1].as_str())]).await;
    assert_eq!(res.status(), 422);
    let res = agent.post("/en/account/2fa/disable").form(&[("code", fresh[0].as_str())]).await;
    assert_eq!(res.header("location"), Some("/en/account?notice=totp_disabled"));
    let page = agent.get("/en/account").await.text();
    assert!(page.contains("Two-factor authentication turned off"));
    assert!(page.contains("Turn on two-factor authentication"));
    // The password is enough again.
    let (browser, res) = log_in(&client, "ada@example.com", PASSWORD).await;
    assert_eq!(res.header("location"), Some("/en/account"));
    assert!(browser.cookie(SESSION_COOKIE).is_some());
    // A setup form of another account does not open here.
    let (eve, _) = account(&client, "eve").await;
    let html = eve.post("/en/account/2fa/setup").await.text();
    let setup = between(&html, r#"name="setup" value=""#, "\"").unwrap().to_owned();
    let secret = between(&html, r#"<code class="secret-key">"#, "</code>").unwrap().replace(' ', "");
    let code = Totp::from_base32(&secret).unwrap().current_code();
    let res = agent.post("/en/account/2fa/enable").form(&[("setup", setup.as_str()), ("code", code.as_str())]).await;
    assert_eq!(res.status(), 422);
    assert!(res.text().contains("This setup has expired"), "{}", res.text());
}

#[tokio::test]
async fn recovery_codes_and_steps_in_the_store() {
    let store = MemoryStore::new();
    let hashes = vec!["a".to_owned(), "b".to_owned()];
    store.set_recovery_codes(1, &hashes).await.unwrap();
    store.set_recovery_codes(2, &["a".to_owned()]).await.unwrap();
    assert_eq!(store.recovery_codes_left(1).await.unwrap(), 2);
    assert!(store.use_recovery_code(1, "a").await.unwrap());
    assert!(!store.use_recovery_code(1, "a").await.unwrap(), "once");
    assert!(store.use_recovery_code(2, "a").await.unwrap(), "codes are per account");
    assert!(!store.use_recovery_code(2, "b").await.unwrap());
    assert_eq!(store.recovery_codes_left(1).await.unwrap(), 1);
    store.set_recovery_codes(1, &[]).await.unwrap();
    assert_eq!(store.recovery_codes_left(1).await.unwrap(), 0);

    let security = rythme_registry::store::AccountSecurity { user_id: 1, webauthn_handle: "h".into(), ..Default::default() };
    store.put_security(&security).await.unwrap();
    assert!(store.use_totp_step(1, 100).await.unwrap());
    assert!(!store.use_totp_step(1, 100).await.unwrap(), "a step once");
    assert!(!store.use_totp_step(1, 99).await.unwrap(), "never an older one");
    assert!(store.use_totp_step(1, 101).await.unwrap());
}

// ----- sessions ------------------------------------------------------------------------------------

/// The ids of the sessions an account page offers to log out.
fn session_ids(html: &str) -> Vec<&str> {
    all_between(html, "/en/account/sessions/", "/revoke\"").into_iter().filter(|id| id.bytes().all(|b| b.is_ascii_hexdigit())).collect()
}

#[tokio::test]
async fn sessions_are_listed_and_ended() {
    let client = client().await;
    let (first, _) = account(&client, "ada").await;
    let firefox = "Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0";
    let second = client.agent();
    let res = second.post("/en/login").header("user-agent", firefox).form(&[("email", "ada@example.com"), ("password", PASSWORD)]).await;
    assert_eq!(res.status(), 303);
    let (third, _) = log_in(&client, "ada@example.com", PASSWORD).await;

    let page = first.get("/en/account").await.text();
    assert!(page.contains("Firefox on Linux"), "{page}");
    assert!(page.contains("this device"));
    assert_eq!(page.matches("/en/account/sessions/").count(), 3, "two to log out, and everywhere else: {page}");
    assert!(!page.contains("127.0.0.1"), "never a whole address");
    let fr = first.get("/fr/account").await.text();
    assert!(fr.contains("Firefox sur Linux"));

    // Log out the Firefox one from the first browser.
    let ids = session_ids(&page);
    let firefox_row = page.find("Firefox on Linux").unwrap();
    let id = ids.iter().find(|id| page[firefox_row..].contains(&format!("/en/account/sessions/{id}/revoke"))).unwrap();
    let res = first.post(&format!("/en/account/sessions/{id}/revoke")).await;
    assert_eq!(res.header("location"), Some("/en/account?notice=session"));
    assert_eq!(second.get("/en/account").await.status(), 303, "logged out");
    assert_eq!(third.get("/en/account").await.status(), 200);
    // Someone else cannot end it.
    let (eve, _) = account(&client, "eve").await;
    let page = third.get("/en/account").await.text();
    for id in session_ids(&page) {
        eve.post(&format!("/en/account/sessions/{id}/revoke")).await;
    }
    assert_eq!(third.get("/en/account").await.status(), 200);
    assert_eq!(first.get("/en/account").await.status(), 200);

    // Everywhere else.
    let res = first.post("/en/account/sessions/revoke-others").await;
    assert_eq!(res.header("location"), Some("/en/account?notice=sessions"));
    assert_eq!(third.get("/en/account").await.status(), 303);
    let page = first.get("/en/account").await.text();
    assert!(page.contains("Other sessions logged out"));
    assert!(!page.contains("revoke-others"), "one session left");

    // Logging out ends the session in the store too: its cookie is worth nothing.
    let cookie = first.cookie(SESSION_COOKIE).unwrap();
    assert_eq!(first.post("/en/logout").await.status(), 303);
    let replay = client.agent();
    replay.set_cookie(SESSION_COOKIE, &cookie);
    assert_eq!(replay.get("/en/account").await.status(), 303);
}

// ----- passwords ---------------------------------------------------------------------------------

#[tokio::test]
async fn password_rules() {
    let client = client().await;
    let signup = |name: &'static str, password: &'static str| {
        let client = &client;
        async move {
            let email = format!("{name}@example.com");
            client
                .post("/en/signup")
                .form(&[("name", name), ("email", email.as_str()), ("password", password), ("password_confirmation", password)])
                .await
        }
    };
    for (name, password, why) in [
        ("ada", "short pw1", "10 characters or more"),
        ("ada", "password1234", "most frequent"),
        ("ada", "azerty2024!", "most frequent"),
        ("ada", "motdepasse!!", "most frequent"),
        ("ada", "Soleil 2026", "most frequent"),
        ("lovelace", "lovelace rules", "public name or your e-mail"),
        ("ada", "ada@example.com!", "public name or your e-mail"),
        ("ada", "aaaaaaaaaaaa", "repeats"),
        ("ada", "1234567890ab", "sequence"),
    ] {
        let res = signup(name, password).await;
        assert_eq!(res.status(), 422, "{password}");
        let html = res.text();
        assert!(html.contains(why), "{password}: {html}");
    }
    assert_eq!(signup("ada", "correct horse battery").await.status(), 303);
    let fr = client
        .post("/fr/signup")
        .form(&[("name", "bob"), ("email", "bob@example.com"), ("password", "password1234"), ("password_confirmation", "password1234")])
        .await;
    assert!(fr.text().contains("plus fréquents"));
    // The fields say what they are.
    let page = client.get("/en/signup").await.text();
    assert!(page.contains(r#"autocomplete="new-password""#) && page.contains(r#"minlength="10""#));
    assert!(page.contains(r#"autocomplete="username""#));
    let login = client.get("/en/login").await.text();
    assert!(login.contains(r#"autocomplete="username webauthn""#));
    assert!(login.contains(r#"autocomplete="current-password""#));
    assert!(login.contains("data-reveal=\"password\""), "the show button");
}

#[tokio::test]
async fn login_errors_say_nothing_of_the_address() {
    let client = client().await;
    account(&client, "ada").await;
    let (_, wrong) = log_in(&client, "ada@example.com", "not the password").await;
    let (_, nobody) = log_in(&client, "nobody@example.com", "not the password").await;
    assert_eq!(wrong.status(), 422);
    assert_eq!(nobody.status(), 422);
    let alert = |html: &str| between(html, r#"role="alert">"#, "</p>").unwrap().to_owned();
    assert_eq!(alert(&wrong.text()), alert(&nobody.text()));
}

#[tokio::test]
async fn changing_the_password() {
    let client = client().await;
    let (agent, _) = account(&client, "ada").await;
    let (other, _) = log_in(&client, "ada@example.com", PASSWORD).await;
    let change = |current: &'static str, new: &'static str, again: &'static str| {
        agent.post("/en/account/password").form(&[("current_password", current), ("password", new), ("password_confirmation", again)])
    };
    let res = change("not it at all", "a brand new phrase", "a brand new phrase").await;
    assert_eq!(res.status(), 422);
    assert!(res.text().contains("current password is not right"));
    let res = change(PASSWORD, "a brand new phrase", "a brand new phrasE").await;
    assert_eq!(res.status(), 422);
    let res = change(PASSWORD, "password123", "password123").await;
    assert_eq!(res.status(), 422);
    let res = change(PASSWORD, "a brand new phrase", "a brand new phrase").await;
    assert_eq!(res.status(), 303, "{}", res.text());
    assert_eq!(res.header("location"), Some("/en/account?notice=password"));
    // This browser stays in, the others are out.
    let page = agent.get("/en/account?notice=password").await.text();
    assert!(page.contains("Password changed. Every other session was logged out."));
    assert!(page.contains("Password changed"));
    assert_eq!(other.get("/en/account").await.status(), 303);
    assert_eq!(log_in(&client, "ada@example.com", PASSWORD).await.1.status(), 422);
    assert_eq!(log_in(&client, "ada@example.com", "a brand new phrase").await.1.status(), 303);
}

// ----- recent security activity ------------------------------------------------------------------

#[tokio::test]
async fn the_recent_security_activity() {
    // The store is kept at hand, to write more events than the rate limits allow forms.
    let store = Arc::new(MemoryStore::new());
    let accounts = Accounts::new("the secret of the tests, long enough for HMAC ....", true);
    let client = app(Registry::new(store.clone(), accounts, Some(SITE.into()))).test().await;
    let (agent, _) = account(&client, "ada").await;
    let page = agent.get("/en/account").await.text();
    let events = between(&page, r#"<ol class="events">"#, "</ol>").unwrap();
    // The newest first: the token, then the account.
    let token = events.find("API token created: “ci”").unwrap();
    let created = events.find("Account created").unwrap();
    assert!(token < created, "{events}");
    assert!(events.contains("<time datetime="));
    for i in 0..30 {
        let event = SecurityEvent {
            id: rythme_registry::accounts::event_id(),
            user_id: 1,
            kind: "token_created".into(),
            detail: format!("bot-{i}"),
            at: rythme_registry::time::now() + 1 + i,
            device: "Firefox|Linux".into(),
            ip: "203.0.113.*".into(),
        };
        store.add_event(&event).await.unwrap();
    }
    let page = agent.get("/en/account").await.text();
    let events = between(&page, r#"<ol class="events">"#, "</ol>").unwrap();
    assert_eq!(events.matches(r#"<li class="event">"#).count(), MAX_EVENTS, "{events}");
    assert!(events.find("“bot-29”").unwrap() < events.find("“bot-28”").unwrap());
    assert!(!events.contains("Account created") && !events.contains("“bot-9”"), "the oldest are gone");
    assert!(events.contains("Firefox on Linux · 203.0.113.*"));

    // In the store directly.
    let store = MemoryStore::new();
    for at in 0..25 {
        let event = SecurityEvent {
            id: rythme_registry::accounts::event_id(),
            user_id: 1,
            kind: "login".into(),
            detail: "password".into(),
            at,
            device: String::new(),
            ip: String::new(),
        };
        store.add_event(&event).await.unwrap();
    }
    let kept = store.events(1).await.unwrap();
    assert_eq!(kept.len(), MAX_EVENTS);
    assert_eq!(kept[0].at, 24);
    assert_eq!(kept[MAX_EVENTS - 1].at, 5);
    assert!(store.events(2).await.unwrap().is_empty());
}

// ----- the pages and the script --------------------------------------------------------------------

#[tokio::test]
async fn the_script_of_the_account_pages() {
    let client = client().await;
    for page in ["/en/login", "/fr/signup"] {
        let res = client.get(page).await;
        let html = res.text();
        let src = between(&html, r#"<script src=""#, "\"").unwrap().to_owned();
        assert!(src.starts_with("/auth.js?v="), "{src}");
        let csp = res.header("content-security-policy").unwrap();
        assert!(csp.contains("script-src 'self'") && !csp.contains("unsafe-inline' 'self'"), "{csp}");
        assert!(html.contains("data-passkey-"), "{html}");
        let js = client.get(&src).await;
        assert_eq!(js.status(), 200);
        assert_eq!(js.header("content-type"), Some("text/javascript; charset=utf-8"));
        assert!(js.text().contains("navigator.credentials.get"));
    }
    // The public pages do without it.
    assert!(!client.get("/en/").await.text().contains("/auth.js"));
    // The service worker never keeps the endpoints of accounts.
    let worker = client.get("/sw.js").await.text();
    for path in ["/en/login", "/fr/signup", "/en/account"] {
        assert!(worker.contains(&format!("\"{path}\"")), "{path}");
    }
    // JSON answers are never kept either.
    let res = client.post("/en/login/passkey/options").json(&json!({})).await;
    assert_eq!(res.header("cache-control"), Some("no-store"));
}
