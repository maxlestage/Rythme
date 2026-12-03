//! The registry's own bucket for the archives, on Cloudflare R2 (or any S3-compatible
//! storage): its own bucket and its own keys, apart from the files of the other
//! applications of the Nuage DB server.
//!
//! The registry signs each request itself (AWS Signature Version 4, in the query string):
//! a link valid a few minutes to upload an archive, to delete one, or for a client to
//! download one. The keys never leave the server; only signed links do.
//!
//! The environment (all four, or none):
//!
//! | Variable | |
//! |---|---|
//! | `R2_BUCKET` | the bucket (`rythme-paquets`) |
//! | `R2_ENDPOINT` | `https://<account id>.r2.cloudflarestorage.com` |
//! | `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` | an R2 API token with Object Read & Write on that bucket only |
//! | `R2_REGION` | optional: `auto` |

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

use super::StoreError;

/// How long a download link stays valid.
const DOWNLOAD_SECONDS: u64 = 600;
/// How long an upload or delete link stays valid (used at once by the server).
const WRITE_SECONDS: u64 = 120;

/// A bucket and the keys to sign its links.
pub struct Bucket {
    /// `https://<account>.r2.cloudflarestorage.com`, without a trailing `/`.
    endpoint: String,
    /// The host of `endpoint`.
    host: String,
    bucket: String,
    region: String,
    key_id: String,
    secret: String,
    agent: ureq::Agent,
}

/// Without the keys: a bucket can be printed in a log or a test failure.
impl std::fmt::Debug for Bucket {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bucket")
            .field("bucket", &self.bucket)
            .field("host", &self.host)
            .field("region", &self.region)
            .finish_non_exhaustive()
    }
}

impl Bucket {
    /// The bucket the environment describes (`R2_*`), if any. Some of the variables
    /// without the others is an error: nothing is guessed.
    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Result<Option<Bucket>, String> {
        let names = ["R2_BUCKET", "R2_ENDPOINT", "R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY"];
        let values: Vec<Option<String>> = names.iter().map(|n| var(n).map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())).collect();
        if values.iter().all(Option::is_none) {
            return Ok(None);
        }
        if let Some(missing) = names.iter().zip(&values).find(|(_, v)| v.is_none()).map(|(n, _)| n) {
            return Err(format!(
                "{missing} is missing: set R2_BUCKET, R2_ENDPOINT, R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY, or none of them"
            ));
        }
        let [bucket, endpoint, key_id, secret]: [String; 4] =
            values.into_iter().map(Option::unwrap_or_default).collect::<Vec<_>>().try_into().unwrap_or_default();
        let region = var("R2_REGION").map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()).unwrap_or_else(|| "auto".into());
        Bucket::new(&endpoint, &bucket, &region, &key_id, &secret).map(Some)
    }

    /// A bucket at `endpoint` (`https://…`).
    pub fn new(endpoint: &str, bucket: &str, region: &str, key_id: &str, secret: &str) -> Result<Bucket, String> {
        let endpoint = endpoint.trim().trim_end_matches('/').to_owned();
        let Some(host) = endpoint.strip_prefix("https://").or_else(|| endpoint.strip_prefix("http://")) else {
            return Err("R2_ENDPOINT must be an address: https://<account id>.r2.cloudflarestorage.com".into());
        };
        let host = host.split('/').next().unwrap_or_default().to_owned();
        let valid_bucket =
            !bucket.is_empty() && bucket.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
        if host.is_empty() || !valid_bucket {
            return Err("R2_ENDPOINT or R2_BUCKET is not valid".into());
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent("rythme-registry")
            .build()
            .into();
        Ok(Bucket {
            endpoint,
            host,
            bucket: bucket.to_owned(),
            region: region.to_owned(),
            key_id: key_id.to_owned(),
            secret: secret.to_owned(),
            agent,
        })
    }

    /// What the logs say about it (never a key).
    pub fn describe(&self) -> String {
        format!("{} in {}", self.bucket, self.host)
    }

    /// A signed link to `method` the object `key`, valid `seconds` from `now`.
    fn link_at(&self, method: &str, key: &str, seconds: u64, now: SystemTime) -> String {
        let path = format!("/{}/{}", self.bucket, encode_path(key));
        let query = presign(&Presign {
            method,
            host: &self.host,
            path: &path,
            region: &self.region,
            key_id: &self.key_id,
            secret: &self.secret,
            seconds,
            now,
        });
        format!("{}{path}?{query}", self.endpoint)
    }

    /// A link for a client to download `key`, valid ten minutes.
    pub fn download_link(&self, key: &str) -> String {
        self.link_at("GET", key, DOWNLOAD_SECONDS, SystemTime::now())
    }

    /// Writes `bytes` at `key`.
    pub fn put(&self, key: &str, bytes: &[u8]) -> Result<(), StoreError> {
        let url = self.link_at("PUT", key, WRITE_SECONDS, SystemTime::now());
        let res = self
            .agent
            .put(&url)
            .header("Content-Type", "application/gzip")
            .send(bytes)
            .map_err(|e| StoreError::Backend(format!("the bucket is unreachable: {e}")))?;
        match res.status().as_u16() {
            200..=299 => Ok(()),
            status => Err(StoreError::Backend(format!("the bucket refused the upload: {status}"))),
        }
    }

    /// Deletes `key` (nothing if it is not there).
    pub fn delete(&self, key: &str) -> Result<(), StoreError> {
        let url = self.link_at("DELETE", key, WRITE_SECONDS, SystemTime::now());
        let res = self.agent.delete(&url).call().map_err(|e| StoreError::Backend(format!("the bucket is unreachable: {e}")))?;
        match res.status().as_u16() {
            200..=299 | 404 => Ok(()),
            status => Err(StoreError::Backend(format!("the bucket refused the deletion: {status}"))),
        }
    }
}

/// What a presigned link is made of.
struct Presign<'a> {
    method: &'a str,
    host: &'a str,
    /// Already encoded: `/bucket/key`.
    path: &'a str,
    region: &'a str,
    key_id: &'a str,
    secret: &'a str,
    seconds: u64,
    now: SystemTime,
}

/// The query string of a link signed with AWS Signature Version 4 (`X-Amz-…` and
/// `X-Amz-Signature`), the payload unsigned and only `host` signed.
fn presign(p: &Presign<'_>) -> String {
    let secs = p.now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (date, stamp) = amz_dates(secs);
    let scope = format!("{date}/{}/s3/aws4_request", p.region);
    let query = format!(
        "X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential={}&X-Amz-Date={stamp}&X-Amz-Expires={}&X-Amz-SignedHeaders=host",
        encode(&format!("{}/{scope}", p.key_id)),
        p.seconds
    );
    let canonical = format!("{}\n{}\n{query}\nhost:{}\n\nhost\nUNSIGNED-PAYLOAD", p.method, p.path, p.host);
    let to_sign = format!("AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}", hex(&Sha256::digest(canonical.as_bytes())));
    let mut key = hmac(format!("AWS4{}", p.secret).as_bytes(), date.as_bytes());
    for part in [p.region, "s3", "aws4_request"] {
        key = hmac(&key, part.as_bytes());
    }
    format!("{query}&X-Amz-Signature={}", hex(&hmac(&key, to_sign.as_bytes())))
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes keys of any size");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `("20130524", "20130524T000000Z")` for a Unix time.
fn amz_dates(secs: u64) -> (String, String) {
    let stamp = crate::time::rfc3339(i64::try_from(secs).unwrap_or(i64::MAX)).replace(['-', ':'], "");
    (stamp[..8].to_owned(), stamp)
}

/// URI encoding as S3 wants it: everything but `A-Z a-z 0-9 - _ . ~`.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// A key as a path: each segment encoded, the `/` kept.
fn encode_path(key: &str) -> String {
    key.split('/').map(encode).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of the AWS documentation ("Authenticating Requests: Using Query
    /// Parameters"): the same signature, to the last digit.
    #[test]
    fn signs_like_the_aws_documentation() {
        let query = presign(&Presign {
            method: "GET",
            host: "examplebucket.s3.amazonaws.com",
            path: "/test.txt",
            region: "us-east-1",
            key_id: "AKIAIOSFODNN7EXAMPLE",
            secret: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            seconds: 86_400,
            now: UNIX_EPOCH + Duration::from_secs(1_369_353_600),
        });
        assert!(query.starts_with("X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20130524%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=20130524T000000Z&X-Amz-Expires=86400&X-Amz-SignedHeaders=host"), "{query}");
        assert!(query.ends_with("&X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"), "{query}");
    }

    #[test]
    fn links_are_path_style_and_keep_the_keys_out() {
        let b = Bucket::new("https://acc.r2.cloudflarestorage.com/", "rythme-paquets", "auto", "KEYID", "SECRET").unwrap();
        let url = b.link_at("GET", "packages/math lib/a+b.tar.gz", 600, UNIX_EPOCH + Duration::from_secs(1_764_720_000));
        assert!(
            url.starts_with("https://acc.r2.cloudflarestorage.com/rythme-paquets/packages/math%20lib/a%2Bb.tar.gz?X-Amz-Algorithm="),
            "{url}"
        );
        assert!(url.contains("X-Amz-Credential=KEYID%2F20251203%2Fauto%2Fs3%2Faws4_request"), "{url}");
        assert!(!url.contains("SECRET"));
        assert_eq!(b.describe(), "rythme-paquets in acc.r2.cloudflarestorage.com");
    }

    #[test]
    fn all_four_variables_or_none() {
        assert!(Bucket::from_vars(|_| None).unwrap().is_none());
        let some = |n: &str| (n == "R2_BUCKET").then(|| "b".to_owned());
        assert!(Bucket::from_vars(some).unwrap_err().contains("R2_ENDPOINT is missing"));
        let all = |n: &str| {
            Some(match n {
                "R2_ENDPOINT" => "https://acc.r2.cloudflarestorage.com".to_owned(),
                "R2_REGION" => String::new(),
                _ => "x".to_owned(),
            })
        };
        assert_eq!(Bucket::from_vars(all).unwrap().unwrap().region, "auto");
        assert!(Bucket::new("acc.r2.cloudflarestorage.com", "b", "auto", "k", "s").is_err());
        assert!(Bucket::new("https://acc.r2.cloudflarestorage.com", "Bad_Name", "auto", "k", "s").is_err());
    }
}
