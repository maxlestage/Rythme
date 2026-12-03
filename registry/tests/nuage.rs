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
}
