//! What the tests share: the registry in memory, accounts with their tokens, and archives,
//! good and bad.
#![allow(dead_code)]

pub mod authenticator;

use std::io::Write;

use flate2::Compression;
use flate2::write::GzEncoder;
use paquets::vitesse::test::{TestAgent, TestClient};
use rythme_registry::server::{Registry, app};

/// The application with an empty store in memory.
pub async fn client() -> TestClient {
    app(Registry::for_tests()).test().await
}

/// Signs up `name` and makes an API token: the browser of that account, and its token.
pub async fn account(client: &TestClient, name: &str) -> (TestAgent, String) {
    let agent = client.agent();
    let email = format!("{name}@example.com");
    let res = agent
        .post("/en/signup")
        .form(&[("name", name), ("email", email.as_str()), ("password", "a long password"), ("password_confirmation", "a long password")])
        .await;
    assert_eq!(res.status(), 303, "{}", res.text());
    let res = agent.post("/en/account/tokens").form(&[("name", "ci")]).await;
    assert_eq!(res.status(), 200, "{}", res.text());
    let token = find_token(&res.text()).expect("the new token is on the page");
    (agent, token)
}

/// The token shown on the account page.
pub fn find_token(html: &str) -> Option<String> {
    let start = html.find("rythme_")?;
    let token: String = html[start..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    (token.len() == "rythme_".len() + 12 + 1 + 48).then_some(token)
}

/// A `rythme.toml`.
pub fn manifest(name: &str, version: &str) -> String {
    format!(
        "name = \"{name}\"\nversion = \"{version}\"\ndescription = \"Vectors, matrices and a few numbers\"\nlicense = \"MIT\"\nkeywords = [\"math\", \"vectors\"]\nauthors = [\"Ada Lovelace <ada@example.com>\"]\n"
    )
}

/// A `.tar.gz` of these files, as `tar -czf` makes it from inside the folder (`./…`).
pub fn targz(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut builder = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    let mut dir = tar::Header::new_gnu();
    dir.set_entry_type(tar::EntryType::Directory);
    dir.set_mode(0o755);
    dir.set_size(0);
    builder.append_data(&mut dir, "./", std::io::empty()).unwrap();
    for (path, content) in files {
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(content.len() as u64);
        builder.append_data(&mut header, format!("./{path}"), *content).unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap()
}

/// A good package.
pub fn package(name: &str, version: &str) -> Vec<u8> {
    let manifest = manifest(name, version);
    targz(&[
        ("rythme.toml", manifest.as_bytes()),
        ("src/main.ry", b"print(\"hello\")\n"),
        ("src/vectors.ry", b"fn add(a, b) = a + b\n"),
        ("README.md", b"# Mathlib\n\nVectors for **Rythme**.\n\n<script>alert('x')</script>\n\n[bad](javascript:alert(1))\n"),
    ])
}

/// A `.tar.gz` with one more entry written by hand: any path, any type, as an attacker
/// would make it (the tar crate refuses to write such paths itself).
pub fn targz_with_raw(files: &[(&str, &[u8])], raw_path: &[u8], kind: tar::EntryType, link: Option<&str>) -> Vec<u8> {
    let mut tar_bytes = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_bytes);
        for (path, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_mode(0o644);
            header.set_size(content.len() as u64);
            builder.append_data(&mut header, path, *content).unwrap();
        }
        let content: &[u8] = if kind == tar::EntryType::Regular { b"evil" } else { b"" };
        let mut header = tar::Header::new_old();
        {
            let old = header.as_old_mut();
            old.name[..raw_path.len()].copy_from_slice(raw_path);
        }
        header.set_entry_type(kind);
        header.set_mode(0o644);
        header.set_size(content.len() as u64);
        if let Some(target) = link {
            let old = header.as_old_mut();
            old.linkname[..target.len()].copy_from_slice(target.as_bytes());
        }
        header.set_cksum();
        builder.append(&header, content).unwrap();
        builder.finish().unwrap();
    }
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar_bytes).unwrap();
    gz.finish().unwrap()
}

/// `PUT /api/v1/packages/{name}/{version}` with this token and body.
pub async fn publish(client: &TestClient, token: &str, name: &str, version: &str, body: Vec<u8>) -> paquets::vitesse::test::TestResponse {
    client.put(&format!("/api/v1/packages/{name}/{version}")).bearer(token).header("content-type", "application/gzip").body(body).await
}
