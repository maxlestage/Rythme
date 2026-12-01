//! The JSON API against the store in memory: publishing, searching, reading, downloading,
//! withdrawing, and every refusal.

mod common;

use common::*;
use serde_json::Value;

#[tokio::test]
async fn publish_search_info_download_yank() {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    let archive = package("mathlib", "1.0.0");
    let res = publish(&client, &token, "mathlib", "1.0.0", archive.clone()).await;
    assert_eq!(res.status(), 201, "{}", res.text());
    let body: Value = res.json();
    let checksum = rythme_registry::archive::checksum(&archive);
    assert_eq!(body["checksum"], checksum.as_str());
    assert!(checksum.starts_with("sha256:") && checksum.len() == 7 + 64);
    assert_eq!(body["size"], archive.len());
    assert_eq!(body["files"], serde_json::json!(["README.md", "rythme.toml", "src/main.ry", "src/vectors.ry"]));

    // Search: by name, description, keyword; every word must be there.
    for q in ["mathlib", "MATRICES", "vectors", "math vectors"] {
        let found: Value = client.get(&format!("/api/v1/packages?q={}", q.replace(' ', "+"))).await.json();
        assert_eq!(found["count"], 1, "{q}: {found}");
        assert_eq!(found["packages"][0]["name"], "mathlib");
        assert_eq!(found["packages"][0]["latest"], "1.0.0");
    }
    let none: Value = client.get("/api/v1/packages?q=vectors+json").await.json();
    assert_eq!(none["count"], 0);

    // The entry.
    let res = client.get("/api/v1/packages/mathlib").await;
    assert_eq!(res.status(), 200);
    let info: Value = res.json();
    assert_eq!(info["description"], "Vectors, matrices and a few numbers");
    assert_eq!(info["license"], "MIT");
    assert_eq!(info["keywords"], serde_json::json!(["math", "vectors"]));
    assert_eq!(info["authors"][0], "Ada Lovelace <ada@example.com>");
    assert_eq!(info["owners"], serde_json::json!(["ada"]));
    assert_eq!(info["versions"][0]["version"], "1.0.0");
    assert_eq!(info["versions"][0]["checksum"], checksum.as_str());
    assert_eq!(info["versions"][0]["yanked"], false);
    assert_eq!(info["versions"][0]["size"], archive.len());
    assert!(info["versions"][0]["published_at"].as_str().unwrap().ends_with('Z'));

    // The archive, byte for byte.
    let res = client.get("/api/v1/packages/mathlib/1.0.0/archive").await;
    assert_eq!(res.status(), 200);
    assert_eq!(res.header("content-type"), Some("application/gzip"));
    assert_eq!(res.header("x-checksum"), Some(checksum.as_str()));
    assert_eq!(res.bytes().as_ref(), archive.as_slice());
    assert_eq!(client.get("/api/v1/packages/mathlib/9.9.9/archive").await.status(), 404);

    // A second version: the newest is the latest; an older one published later is not.
    let res = publish(&client, &token, "mathlib", "1.1.0", package("mathlib", "1.1.0")).await;
    assert_eq!(res.status(), 201, "{}", res.text());
    let res = publish(&client, &token, "mathlib", "0.9.0", package("mathlib", "0.9.0")).await;
    assert_eq!(res.status(), 201, "{}", res.text());
    let info: Value = client.get("/api/v1/packages/mathlib").await.json();
    assert_eq!(info["latest"], "1.1.0");
    let versions: Vec<&str> = info["versions"].as_array().unwrap().iter().map(|v| v["version"].as_str().unwrap()).collect();
    assert_eq!(versions, ["1.1.0", "1.0.0", "0.9.0"]);

    // Withdrawn, then back.
    let res = client.post("/api/v1/packages/mathlib/1.1.0/yank").bearer(&token).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    let info: Value = client.get("/api/v1/packages/mathlib").await.json();
    assert_eq!(info["latest"], "1.0.0");
    assert_eq!(info["versions"][0]["yanked"], true);
    // Still downloadable, for the projects whose rythme.lock has it.
    assert_eq!(client.get("/api/v1/packages/mathlib/1.1.0/archive").await.status(), 200);
    let res = client.post("/api/v1/packages/mathlib/1.1.0/unyank").bearer(&token).await;
    assert_eq!(res.status(), 200);
    let info: Value = client.get("/api/v1/packages/mathlib").await.json();
    assert_eq!(info["latest"], "1.1.0");
    assert_eq!(info["versions"][0]["yanked"], false);
}

#[tokio::test]
async fn search_lists_the_newest_first() {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    for name in ["first", "second", "third"] {
        let res = publish(&client, &token, name, "0.1.0", package(name, "0.1.0")).await;
        assert_eq!(res.status(), 201, "{}", res.text());
        // Distinct publication times.
        tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    }
    let found: Value = client.get("/api/v1/packages").await.json();
    let names: Vec<&str> = found["packages"].as_array().unwrap().iter().map(|p| p["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["third", "second", "first"]);
    let res = publish(&client, &token, "first", "0.2.0", package("first", "0.2.0")).await;
    assert_eq!(res.status(), 201);
    let found: Value = client.get("/api/v1/packages?q=vectors").await.json();
    assert_eq!(found["packages"][0]["name"], "first");
    assert_eq!(client.get("/api/v1/packages/nothing").await.status(), 404);
}

#[tokio::test]
async fn the_system_tar_makes_valid_archives() {
    let Ok(status) = std::process::Command::new("tar").arg("--version").output() else {
        eprintln!("no `tar` here: skipped");
        return;
    };
    assert!(status.status.success());
    let dir = std::env::temp_dir().join(format!("rythme-registry-test-{}", std::process::id()));
    let folder = dir.join("geometry");
    std::fs::create_dir_all(folder.join("src")).unwrap();
    std::fs::write(folder.join("rythme.toml"), manifest("geometry", "2.0.0-beta.1")).unwrap();
    std::fs::write(folder.join("src/main.ry"), "print(1)\n").unwrap();
    std::fs::write(folder.join("README.md"), "# Geometry\n").unwrap();
    let archive = dir.join("geometry.tar.gz");
    let made = std::process::Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(&folder).arg(".").status().unwrap();
    assert!(made.success());
    let bytes = std::fs::read(&archive).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    let res = publish(&client, &token, "geometry", "2.0.0-beta.1", bytes).await;
    assert_eq!(res.status(), 201, "{}", res.text());
    let info: Value = client.get("/api/v1/packages/geometry").await.json();
    // Only a pre-release: it is the latest.
    assert_eq!(info["latest"], "2.0.0-beta.1");
}

#[tokio::test]
async fn tokens_are_required_and_checked() {
    let client = client().await;
    let (agent, token) = account(&client, "ada").await;
    let body = || package("mathlib", "1.0.0");
    // None.
    let res = client.put("/api/v1/packages/mathlib/1.0.0").body(body()).await;
    assert_eq!(res.status(), 401);
    assert_eq!(res.header("www-authenticate"), Some("Bearer"));
    // Not a token.
    let res = publish(&client, "nonsense", "mathlib", "1.0.0", body()).await;
    assert_eq!(res.status(), 401);
    // The right shape, the wrong secret.
    let mut wrong = token.clone();
    let last = wrong.pop().unwrap();
    wrong.push(if last == '0' { '1' } else { '0' });
    let res = publish(&client, &wrong, "mathlib", "1.0.0", body()).await;
    assert_eq!(res.status(), 401);
    // Revoked.
    let id = &token["rythme_".len().."rythme_".len() + 12];
    let res = agent.post(&format!("/en/account/tokens/{id}/revoke")).await;
    assert_eq!(res.status(), 303);
    let res = publish(&client, &token, "mathlib", "1.0.0", body()).await;
    assert_eq!(res.status(), 401, "{}", res.text());
    let page = agent.get("/en/account").await.text();
    assert!(page.contains("No token yet"), "{page}");
    // Nothing was published.
    assert_eq!(client.get("/api/v1/packages/mathlib").await.status(), 404);
}

#[tokio::test]
async fn only_owners_publish_and_withdraw() {
    let client = client().await;
    let (_, ada) = account(&client, "ada").await;
    let (_, eve) = account(&client, "eve").await;
    let res = publish(&client, &ada, "mathlib", "1.0.0", package("mathlib", "1.0.0")).await;
    assert_eq!(res.status(), 201);
    let res = publish(&client, &eve, "mathlib", "1.0.1", package("mathlib", "1.0.1")).await;
    assert_eq!(res.status(), 403, "{}", res.text());
    let res = client.post("/api/v1/packages/mathlib/1.0.0/yank").bearer(&eve).await;
    assert_eq!(res.status(), 403);
    let res = client.post("/api/v1/packages/mathlib/1.0.0/yank").await;
    assert_eq!(res.status(), 401);
    let res = client.post("/api/v1/packages/mathlib/3.0.0/yank").bearer(&ada).await;
    assert_eq!(res.status(), 404);
    let info: Value = client.get("/api/v1/packages/mathlib").await.json();
    assert_eq!(info["versions"].as_array().unwrap().len(), 1);
    assert_eq!(info["versions"][0]["yanked"], false);
    // Eve may publish a name of her own.
    let res = publish(&client, &eve, "evelib", "1.0.0", package("evelib", "1.0.0")).await;
    assert_eq!(res.status(), 201);
}

#[tokio::test]
async fn versions_never_change() {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    let first = package("mathlib", "1.0.0");
    assert_eq!(publish(&client, &token, "mathlib", "1.0.0", first.clone()).await.status(), 201);
    let res = publish(
        &client,
        &token,
        "mathlib",
        "1.0.0",
        targz(&[("rythme.toml", manifest("mathlib", "1.0.0").as_bytes()), ("src/main.ry", b"print(\"changed\")\n")]),
    )
    .await;
    assert_eq!(res.status(), 409, "{}", res.text());
    assert_eq!(res.json::<Value>()["code"], "version_exists");
    // Build metadata does not make another version.
    let res = publish(&client, &token, "mathlib", "1.0.0+linux", package("mathlib", "1.0.0+linux")).await;
    assert_eq!(res.status(), 409, "{}", res.text());
    // The first archive is still the one served.
    let res = client.get("/api/v1/packages/mathlib/1.0.0/archive").await;
    assert_eq!(res.bytes().as_ref(), first.as_slice());
}

async fn refused(body: Vec<u8>, name: &str, version: &str, status: u16, code: &str) {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    let res = publish(&client, &token, name, version, body).await;
    assert_eq!(res.status(), status, "{}", res.text());
    let answer: Value = res.json();
    assert_eq!(answer["code"], code, "{answer}");
    assert!(answer["error"].as_str().is_some_and(|e| !e.is_empty()));
    // Nothing is left behind.
    assert_eq!(client.get(&format!("/api/v1/packages/{name}")).await.status(), 404);
}

#[tokio::test]
async fn path_traversal_is_refused() {
    let good = manifest("mathlib", "1.0.0");
    let files: [(&str, &[u8]); 2] = [("rythme.toml", good.as_bytes()), ("src/main.ry", b"1\n")];
    for path in [&b"../evil.ry"[..], b"./src/../../evil.ry", b"/etc/evil.ry", b"src\\..\\evil.ry"] {
        let body = targz_with_raw(&files, path, tar::EntryType::Regular, None);
        refused(body, "mathlib", "1.0.0", 400, "unsafe_entry").await;
    }
}

#[tokio::test]
async fn links_and_special_files_are_refused() {
    let good = manifest("mathlib", "1.0.0");
    let files: [(&str, &[u8]); 2] = [("rythme.toml", good.as_bytes()), ("src/main.ry", b"1\n")];
    let symlink = targz_with_raw(&files, b"src/passwd.ry", tar::EntryType::Symlink, Some("/etc/passwd"));
    refused(symlink, "mathlib", "1.0.0", 400, "unsafe_entry").await;
    let hard = targz_with_raw(&files, b"src/x.ry", tar::EntryType::Link, Some("rythme.toml"));
    refused(hard, "mathlib", "1.0.0", 400, "unsafe_entry").await;
    let fifo = targz_with_raw(&files, b"src/fifo", tar::EntryType::Fifo, None);
    refused(fifo, "mathlib", "1.0.0", 400, "unsafe_entry").await;
}

#[tokio::test]
async fn names_and_versions_must_match_the_address() {
    refused(package("mathlib", "1.0.0"), "otherlib", "1.0.0", 422, "name_mismatch").await;
    refused(package("mathlib", "1.0.0"), "mathlib", "1.0.1", 422, "version_mismatch").await;
}

#[tokio::test]
async fn archives_too_big_are_refused() {
    let big = vec![0u8; rythme_registry::archive::MAX_ARCHIVE + 1];
    refused(big, "mathlib", "1.0.0", 413, "too_big").await;
    // A gzip bomb: small, but unpacks to more than the limit.
    let zeros = vec![0u8; 70 * 1024 * 1024];
    let bomb = targz(&[("rythme.toml", manifest("mathlib", "1.0.0").as_bytes()), ("src/zeros.ry", &zeros)]);
    assert!(bomb.len() < rythme_registry::archive::MAX_ARCHIVE);
    refused(bomb, "mathlib", "1.0.0", 413, "too_big").await;
}

#[tokio::test]
async fn bad_archives_and_manifests_are_refused() {
    refused(b"not a gzip".to_vec(), "mathlib", "1.0.0", 400, "not_gzip").await;
    refused(vec![0x1f, 0x8b, 0, 1, 2, 3], "mathlib", "1.0.0", 400, "bad_archive").await;
    let mut cut = package("mathlib", "1.0.0");
    cut.truncate(cut.len() / 2);
    refused(cut, "mathlib", "1.0.0", 400, "bad_archive").await;
    // No rythme.toml at the root (it is in a folder).
    let nested = targz(&[("mathlib/rythme.toml", manifest("mathlib", "1.0.0").as_bytes()), ("mathlib/src/main.ry", b"1\n")]);
    refused(nested, "mathlib", "1.0.0", 422, "no_manifest").await;
    // No code.
    let no_code = targz(&[("rythme.toml", manifest("mathlib", "1.0.0").as_bytes())]);
    refused(no_code, "mathlib", "1.0.0", 422, "no_code").await;
    // What `rythme publish` asks of rythme.toml.
    let toml = |text: &str| targz(&[("rythme.toml", text.as_bytes()), ("src/main.ry", b"1\n")]);
    let without_description = "name = \"mathlib\"\nversion = \"1.0.0\"\nlicense = \"MIT\"\n";
    refused(toml(without_description), "mathlib", "1.0.0", 422, "manifest").await;
    let without_license = "name = \"mathlib\"\nversion = \"1.0.0\"\ndescription = \"x\"\n";
    refused(toml(without_license), "mathlib", "1.0.0", 422, "manifest").await;
    let from_folder = format!("{}\n[dependencies]\ntools = {{ path = \"../tools\" }}\n", manifest("mathlib", "1.0.0"));
    refused(toml(&from_folder), "mathlib", "1.0.0", 422, "manifest").await;
    let unknown_key = format!("{}colour = \"blue\"\n", manifest("mathlib", "1.0.0"));
    refused(toml(&unknown_key), "mathlib", "1.0.0", 422, "manifest").await;
    let leading_zero = manifest("mathlib", "01.0.0");
    refused(toml(&leading_zero), "mathlib", "1.0.0", 422, "manifest").await;
    let six_keywords = manifest("mathlib", "1.0.0").replace("[\"math\", \"vectors\"]", "[\"a\", \"b\", \"c\", \"d\", \"e\", \"f\"]");
    refused(toml(&six_keywords), "mathlib", "1.0.0", 422, "manifest").await;
    // Duplicate entries.
    let twice = targz(&[("rythme.toml", manifest("mathlib", "1.0.0").as_bytes()), ("src/main.ry", b"1\n"), ("./src/main.ry", b"2\n")]);
    refused(twice, "mathlib", "1.0.0", 400, "unsafe_entry").await;
}

#[tokio::test]
async fn bad_names_and_versions_in_the_address() {
    let client = client().await;
    let (_, token) = account(&client, "ada").await;
    for (name, version, code) in [
        ("MathLib", "1.0.0", "bad_name"),
        ("match", "1.0.0", "bad_name"),
        ("math-lib", "1.0.0", "bad_name"),
        ("mathlib", "1.0", "bad_version"),
        ("mathlib", "latest", "bad_version"),
    ] {
        let res = publish(&client, &token, name, version, package("mathlib", "1.0.0")).await;
        assert_eq!(res.status(), 400, "{name} {version}: {}", res.text());
        assert_eq!(res.json::<Value>()["code"], code);
    }
    // A path that climbs is stopped by the shield (WAF) or not found.
    let status = client.get("/api/v1/packages/..%2F..").await.status().as_u16();
    assert!(status == 400 || status == 404, "{status}");
    assert_eq!(client.get("/api/v1/packages/Not_A_Name").await.status(), 404);
    assert_eq!(client.get("/api/v1/nothing").await.status(), 404);
}
