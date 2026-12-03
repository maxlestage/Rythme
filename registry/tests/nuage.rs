//! The same journey against a real Nuage DB server, when one is given:
//!
//! ```sh
//! RYTHME_REGISTRY_TEST_NUAGE_URL=http://127.0.0.1:8080 \
//! RYTHME_REGISTRY_TEST_NUAGE_TOKEN=<token of a throwaway application> cargo test --test nuage
//! ```
//!
//! With `RYTHME_REGISTRY_TEST_R2_BUCKET`, `…_R2_ENDPOINT`, `…_R2_ACCESS_KEY_ID` and
//! `…_R2_SECRET_ACCESS_KEY` too, the archives go to that bucket instead of Nuage Files.
//!
//! Without these variables the test does nothing. It writes to the application it is
//! given: never point it at the production one.

mod common;

use std::sync::Arc;

use common::*;
use rythme_registry::accounts::Accounts;
use rythme_registry::server::{Registry, app};
use rythme_registry::store::bucket::Bucket;
use rythme_registry::store::{NuageStore, Store};
use serde_json::Value;

#[tokio::test(flavor = "multi_thread")]
async fn the_journey_against_nuage() {
    let (Ok(url), Ok(token)) = (std::env::var("RYTHME_REGISTRY_TEST_NUAGE_URL"), std::env::var("RYTHME_REGISTRY_TEST_NUAGE_TOKEN")) else {
        eprintln!("RYTHME_REGISTRY_TEST_NUAGE_URL is not set: skipped");
        return;
    };
    let bucket = || Bucket::from_vars(|n| std::env::var(format!("RYTHME_REGISTRY_TEST_{n}")).ok()).unwrap();
    let store = NuageStore::new(&url, &token, bucket()).unwrap();
    store.prepare().await.unwrap();
    // Twice: the schema can be created again.
    store.prepare().await.unwrap();
    let registry = Registry::new(Arc::new(store), Accounts::new("the secret of the tests, long enough for HMAC ....", true), None);
    let client = app(registry).test().await;
    // Names of their own, so that the test can run again on the same application.
    let run = rythme_registry::accounts::random_hex(4);
    let (ada, eve) = (format!("ada{run}"), format!("eve{run}"));
    let (_, ada_token) = account(&client, &ada).await;
    let (_, eve_token) = account(&client, &eve).await;
    let name = format!("mathlib_{run}");

    let archive = package(&name, "1.0.0");
    let res = publish(&client, &ada_token, &name, "1.0.0", archive.clone()).await;
    assert_eq!(res.status(), 201, "{}", res.text());
    let res = publish(&client, &ada_token, &name, "1.1.0", package(&name, "1.1.0")).await;
    assert_eq!(res.status(), 201, "{}", res.text());

    let found: Value = client.get(&format!("/api/v1/packages?q={name}")).await.json();
    assert_eq!(found["count"], 1, "{found}");
    assert_eq!(found["packages"][0]["latest"], "1.1.0");
    let found: Value = client.get(&format!("/api/v1/packages?q=matrices+{run}")).await.json();
    assert_eq!(found["count"], 1, "{found}");

    let info: Value = client.get(&format!("/api/v1/packages/{name}")).await.json();
    assert_eq!(info["owners"], serde_json::json!([ada]));
    assert_eq!(info["versions"][1]["checksum"], rythme_registry::archive::checksum(&archive).as_str());
    assert_eq!(info["keywords"], serde_json::json!(["math", "vectors"]));

    // The archive: a redirect to a signed link of the bucket, that gives the same bytes.
    let res = client.get(&format!("/api/v1/packages/{name}/1.0.0/archive")).await;
    assert_eq!(res.status(), 307, "{}", res.text());
    let link = res.header("location").unwrap().to_owned();
    let mut got = ureq::get(&link).call().unwrap();
    let bytes = got.body_mut().read_to_vec().unwrap();
    assert_eq!(bytes, archive);

    // Refusals that reach the store.
    let res = publish(&client, &ada_token, &name, "1.0.0", package(&name, "1.0.0")).await;
    assert_eq!(res.status(), 409, "{}", res.text());
    let res = publish(&client, &eve_token, &name, "2.0.0", package(&name, "2.0.0")).await;
    assert_eq!(res.status(), 403, "{}", res.text());

    // Withdrawn and back.
    let res = client.post(&format!("/api/v1/packages/{name}/1.1.0/yank")).bearer(&ada_token).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    let info: Value = client.get(&format!("/api/v1/packages/{name}")).await.json();
    assert_eq!(info["latest"], "1.0.0");
    assert_eq!(info["versions"][0]["yanked"], true);
    let res = client.post(&format!("/api/v1/packages/{name}/1.1.0/unyank")).bearer(&ada_token).await;
    assert_eq!(res.status(), 200);

    // A race lost in the store itself: refused, and the file of the existing version kept.
    let second = NuageStore::new(&url, &token, bucket()).unwrap();
    let late = rythme_registry::store::Release {
        package: name.clone(),
        version: "1.0.0+late".into(),
        checksum: rythme_registry::archive::checksum(b"other bytes"),
        size: 11,
        published_at: 0,
        published_by: 0,
        yanked: false,
    };
    let texts = rythme_registry::store::Texts::default();
    let raced = second.add_release(&late, &texts, b"other bytes").await;
    assert!(matches!(raced, Err(rythme_registry::store::StoreError::Conflict(_))), "{raced:?}");
    let res = client.get(&format!("/api/v1/packages/{name}/1.0.0/archive")).await;
    let link = res.header("location").unwrap().to_owned();
    let mut got = ureq::get(&link).call().unwrap();
    assert_eq!(got.body_mut().read_to_vec().unwrap(), archive);

    // The page, with its README.
    let html = client.get(&format!("/fr/packages/{name}")).await.text();
    assert!(html.contains("<h2>Mathlib</h2>"), "{html}");

    // The security of accounts, in its own tables.
    let store = NuageStore::new(&url, &token, bucket()).unwrap();
    let user = store.user_by_name(&ada).await.unwrap().unwrap();
    let sessions = store.sessions(user.id).await.unwrap();
    assert!(!sessions.is_empty(), "the sign-up made a session");
    let (session, _) = rythme_registry::accounts::new_session(user.id, "Firefox|Linux".into(), "203.0.113.*".into(), "password", 1);
    store.create_session(&session).await.unwrap();
    assert_eq!(store.session(&session.id).await.unwrap(), Some(session.clone()));
    store.touch_session(&session.id, 2).await.unwrap();
    assert_eq!(store.session(&session.id).await.unwrap().unwrap().last_seen_at, 2);
    assert_eq!(store.delete_sessions(user.id, Some(&session.id)).await.unwrap(), sessions.len());
    assert!(store.delete_session(user.id, &session.id).await.unwrap());
    assert!(store.sessions(user.id).await.unwrap().is_empty());

    let passkey = rythme_registry::store::Passkey {
        id: format!("credential-{run}"),
        user_id: user.id,
        name: "laptop".into(),
        public_key: "pQECAyYgASFYIA".into(),
        algorithm: -7,
        sign_count: 0,
        transports: "internal".into(),
        backed_up: true,
        created_at: 1,
        last_used_at: None,
    };
    store.create_passkey(&passkey).await.unwrap();
    assert!(matches!(store.create_passkey(&passkey).await, Err(rythme_registry::store::StoreError::Conflict(_))));
    assert_eq!(store.passkeys(user.id).await.unwrap(), vec![passkey.clone()]);
    assert!(store.use_passkey(&passkey.id, 0, 5).await.unwrap(), "0 and 0: no counter");
    assert!(store.use_passkey(&passkey.id, 3, 6).await.unwrap());
    assert!(!store.use_passkey(&passkey.id, 3, 7).await.unwrap(), "the counter only goes up");
    let used = store.passkey(&passkey.id).await.unwrap().unwrap();
    assert_eq!((used.sign_count, used.last_used_at), (3, Some(6)));
    assert!(store.delete_passkey(user.id, &passkey.id).await.unwrap());

    let security =
        rythme_registry::store::AccountSecurity { user_id: user.id, webauthn_handle: format!("handle-{run}"), ..Default::default() };
    store.put_security(&security).await.unwrap();
    let on = rythme_registry::store::AccountSecurity { totp_secret: Some("sealed".into()), totp_enabled_at: Some(9), ..security.clone() };
    store.put_security(&on).await.unwrap();
    assert_eq!(store.security(user.id).await.unwrap(), Some(on));
    assert!(store.use_totp_step(user.id, 10).await.unwrap());
    assert!(!store.use_totp_step(user.id, 10).await.unwrap());
    store.set_recovery_codes(user.id, &["h1".to_owned(), "h2".to_owned()]).await.unwrap();
    assert!(store.use_recovery_code(user.id, "h1").await.unwrap());
    assert!(!store.use_recovery_code(user.id, "h1").await.unwrap());
    assert_eq!(store.recovery_codes_left(user.id).await.unwrap(), 1);

    for at in 0..25 {
        let event = rythme_registry::store::SecurityEvent {
            id: rythme_registry::accounts::event_id(),
            user_id: user.id,
            kind: "login".into(),
            detail: "password".into(),
            at: 1_000_000_000_000 + at,
            device: String::new(),
            ip: String::new(),
        };
        store.add_event(&event).await.unwrap();
    }
    let events = store.events(user.id).await.unwrap();
    assert_eq!(events.len(), rythme_registry::store::MAX_EVENTS);
    assert_eq!(events[0].at, 1_000_000_000_024);
}
