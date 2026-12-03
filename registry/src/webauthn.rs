//! Passkeys: the server side of WebAuthn (Level 3), without attestation.
//!
//! - registration (`navigator.credentials.create`): the client data must be of type
//!   `webauthn.create`, carry a challenge this server gave out (once, for 5 minutes) and
//!   the origin of the site; the authenticator data must be for the hash of our rpId,
//!   with the user present and verified, and hold the new credential: its id and its
//!   public key (a COSE key: ES256 on P-256, RS256 of 2048 bits or more, or EdDSA on
//!   Ed25519). The attestation statement is never relied on: `none` is what browsers
//!   send when asked for it, and any other format is read as `none`.
//! - authentication (`navigator.credentials.get`): the same checks with `webauthn.get`,
//!   then the signature of `authenticatorData ‖ SHA-256(clientDataJSON)` with the public
//!   key stored at registration, and the signature counter, which may never go back
//!   (unless the authenticator has none: always 0).
//!
//! The CBOR of the attestation object and of COSE keys is read by a small decoder of
//! the subset WebAuthn uses (definite lengths only, as CTAP2 writes them).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::DecodePaddingMode;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// COSE algorithms: ECDSA with P-256 and SHA-256.
pub const ES256: i64 = -7;
/// RSASSA-PKCS1-v1_5 with SHA-256.
pub const RS256: i64 = -257;
/// EdDSA (Ed25519).
pub const EDDSA: i64 = -8;
/// The algorithms offered to authenticators, preferred first.
pub const ALGORITHMS: [i64; 3] = [EDDSA, ES256, RS256];

/// The flags of authenticator data.
pub const USER_PRESENT: u8 = 0x01;
pub const USER_VERIFIED: u8 = 0x04;
pub const BACKUP_ELIGIBLE: u8 = 0x08;
pub const BACKED_UP: u8 = 0x10;
pub const ATTESTED: u8 = 0x40;
pub const EXTENSIONS: u8 = 0x80;

/// The longest credential id WebAuthn allows.
pub const MAX_CREDENTIAL_ID: usize = 1023;

/// Why a passkey was refused. The pages only say "this passkey could not be used"; the
/// details are for the logs and the tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Not base64url, not JSON, not CBOR, or bytes that do not make authenticator data.
    Encoding,
    /// `clientDataJSON.type` is not the ceremony's.
    Type,
    /// Not the challenge given out for this ceremony.
    Challenge,
    /// Another origin, or a cross-origin iframe.
    Origin,
    /// Authenticator data for another rpId.
    RpId,
    /// The user was not present (UP flag).
    UserPresence,
    /// The user was not verified (UV flag).
    UserVerification,
    /// Registration without a credential, or an id too long.
    Credential,
    /// A COSE key of an algorithm or a curve we do not take, or a broken one.
    Key,
    /// The signature does not match.
    Signature,
    /// The signature counter went back: maybe a cloned authenticator.
    Counter,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::Encoding => "malformed WebAuthn data",
            Error::Type => "wrong clientData type",
            Error::Challenge => "unknown or reused challenge",
            Error::Origin => "wrong origin",
            Error::RpId => "wrong rpId hash",
            Error::UserPresence => "user not present",
            Error::UserVerification => "user not verified",
            Error::Credential => "no usable credential",
            Error::Key => "unsupported or invalid public key",
            Error::Signature => "bad signature",
            Error::Counter => "signature counter went back",
        })
    }
}

impl std::error::Error for Error {}

// ----- base64url ------------------------------------------------------------------------

/// Base64url without padding, as WebAuthn writes it; reads it with or without padding.
const B64: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::URL_SAFE,
    GeneralPurposeConfig::new().with_encode_padding(false).with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

pub fn b64(bytes: &[u8]) -> String {
    B64.encode(bytes)
}

pub fn unb64(text: &str) -> Option<Vec<u8>> {
    B64.decode(text.trim()).ok()
}

/// `n` random bytes in base64url (challenges, user handles).
pub fn random_b64(n: usize) -> String {
    let mut bytes = vec![0u8; n];
    getrandom::fill(&mut bytes).expect("the system has no source of random numbers");
    b64(&bytes)
}

// ----- CBOR -----------------------------------------------------------------------------

/// A CBOR value of the subset WebAuthn uses.
#[derive(Debug, Clone, PartialEq)]
pub enum Cbor {
    Int(i128),
    Bytes(Vec<u8>),
    Text(String),
    Array(Vec<Cbor>),
    Map(Vec<(Cbor, Cbor)>),
    Bool(bool),
    Null,
    Undefined,
    Float(f64),
}

impl Cbor {
    /// The value of `key` in a map with integer keys (COSE).
    pub fn get_int(&self, key: i128) -> Option<&Cbor> {
        match self {
            Cbor::Map(entries) => entries.iter().find(|(k, _)| *k == Cbor::Int(key)).map(|(_, v)| v),
            _ => None,
        }
    }

    /// The value of `key` in a map with text keys (the attestation object).
    pub fn get_text(&self, key: &str) -> Option<&Cbor> {
        match self {
            Cbor::Map(entries) => entries.iter().find(|(k, _)| matches!(k, Cbor::Text(t) if t == key)).map(|(_, v)| v),
            _ => None,
        }
    }

    fn int(&self) -> Option<i128> {
        match self {
            Cbor::Int(i) => Some(*i),
            _ => None,
        }
    }

    fn bytes(&self) -> Option<&[u8]> {
        match self {
            Cbor::Bytes(b) => Some(b),
            _ => None,
        }
    }
}

/// How deep CBOR may nest (COSE keys and extensions are shallow).
const MAX_DEPTH: usize = 16;

/// Decodes one CBOR item at the start of `input`: the item and how many bytes it took.
pub fn cbor(input: &[u8]) -> Result<(Cbor, usize), Error> {
    let mut at = 0;
    let value = item(input, &mut at, 0)?;
    Ok((value, at))
}

/// Decodes `input`, which must be exactly one CBOR item.
pub fn cbor_exact(input: &[u8]) -> Result<Cbor, Error> {
    let (value, used) = cbor(input)?;
    if used == input.len() { Ok(value) } else { Err(Error::Encoding) }
}

fn take<'a>(input: &'a [u8], at: &mut usize, n: usize) -> Result<&'a [u8], Error> {
    let end = at.checked_add(n).filter(|end| *end <= input.len()).ok_or(Error::Encoding)?;
    let bytes = &input[*at..end];
    *at = end;
    Ok(bytes)
}

/// The argument of a head: the value of `info` or of the 1, 2, 4 or 8 bytes after it.
fn argument(input: &[u8], at: &mut usize, info: u8) -> Result<u64, Error> {
    Ok(match info {
        0..=23 => u64::from(info),
        24 => u64::from(take(input, at, 1)?[0]),
        25 => u64::from(u16::from_be_bytes(take(input, at, 2)?.try_into().map_err(|_| Error::Encoding)?)),
        26 => u64::from(u32::from_be_bytes(take(input, at, 4)?.try_into().map_err(|_| Error::Encoding)?)),
        27 => u64::from_be_bytes(take(input, at, 8)?.try_into().map_err(|_| Error::Encoding)?),
        // 28..30 are reserved, 31 is an indefinite length: CTAP2 never writes them.
        _ => return Err(Error::Encoding),
    })
}

/// A length, which can never be more than what is left of the input.
fn length(input: &[u8], at: &mut usize, info: u8) -> Result<usize, Error> {
    let n = argument(input, at, info)?;
    usize::try_from(n).ok().filter(|n| *n <= input.len() - *at).ok_or(Error::Encoding)
}

fn item(input: &[u8], at: &mut usize, depth: usize) -> Result<Cbor, Error> {
    if depth > MAX_DEPTH {
        return Err(Error::Encoding);
    }
    let head = take(input, at, 1)?[0];
    let (major, info) = (head >> 5, head & 0x1f);
    Ok(match major {
        0 => Cbor::Int(i128::from(argument(input, at, info)?)),
        1 => Cbor::Int(-1 - i128::from(argument(input, at, info)?)),
        2 => {
            let n = length(input, at, info)?;
            Cbor::Bytes(take(input, at, n)?.to_vec())
        }
        3 => {
            let n = length(input, at, info)?;
            Cbor::Text(String::from_utf8(take(input, at, n)?.to_vec()).map_err(|_| Error::Encoding)?)
        }
        4 => {
            // Each item takes one byte at least.
            let n = length(input, at, info)?;
            let mut items = Vec::with_capacity(n);
            for _ in 0..n {
                items.push(item(input, at, depth + 1)?);
            }
            Cbor::Array(items)
        }
        5 => {
            let n = length(input, at, info)?;
            let mut entries: Vec<(Cbor, Cbor)> = Vec::with_capacity(n);
            for _ in 0..n {
                let key = item(input, at, depth + 1)?;
                let value = item(input, at, depth + 1)?;
                if entries.iter().any(|(k, _)| *k == key) {
                    // A key twice: which one would count?
                    return Err(Error::Encoding);
                }
                entries.push((key, value));
            }
            Cbor::Map(entries)
        }
        // Tags: the tagged item itself.
        6 => {
            argument(input, at, info)?;
            item(input, at, depth + 1)?
        }
        _ => match info {
            20 => Cbor::Bool(false),
            21 => Cbor::Bool(true),
            22 => Cbor::Null,
            23 => Cbor::Undefined,
            25 => {
                take(input, at, 2)?;
                Cbor::Float(f64::NAN)
            }
            26 => Cbor::Float(f64::from(f32::from_be_bytes(take(input, at, 4)?.try_into().map_err(|_| Error::Encoding)?))),
            27 => Cbor::Float(f64::from_be_bytes(take(input, at, 8)?.try_into().map_err(|_| Error::Encoding)?)),
            _ => return Err(Error::Encoding),
        },
    })
}

// ----- authenticator data -----------------------------------------------------------------

/// What an authenticator signs about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct AuthData {
    pub rp_id_hash: [u8; 32],
    pub flags: u8,
    pub sign_count: u32,
    /// The new credential (registration only): its id and its COSE public key.
    pub credential: Option<(Vec<u8>, Vec<u8>)>,
}

impl AuthData {
    pub fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// Reads authenticator data: `rpIdHash (32) ‖ flags (1) ‖ signCount (4)`, then the
/// attested credential (`aaguid (16) ‖ idLength (2) ‖ id ‖ COSE key`) when AT is set,
/// then the extensions (a CBOR map) when ED is set, and nothing after.
pub fn parse_auth_data(bytes: &[u8]) -> Result<AuthData, Error> {
    let mut at = 0;
    let rp_id_hash: [u8; 32] = take(bytes, &mut at, 32)?.try_into().map_err(|_| Error::Encoding)?;
    let flags = take(bytes, &mut at, 1)?[0];
    let sign_count = u32::from_be_bytes(take(bytes, &mut at, 4)?.try_into().map_err(|_| Error::Encoding)?);
    let mut credential = None;
    if flags & ATTESTED != 0 {
        take(bytes, &mut at, 16)?;
        let len = u16::from_be_bytes(take(bytes, &mut at, 2)?.try_into().map_err(|_| Error::Encoding)?);
        let id = take(bytes, &mut at, usize::from(len))?.to_vec();
        let (_, used) = cbor(&bytes[at..])?;
        let key = take(bytes, &mut at, used)?.to_vec();
        credential = Some((id, key));
    }
    if flags & EXTENSIONS != 0 {
        let (extensions, used) = cbor(&bytes[at..])?;
        if !matches!(extensions, Cbor::Map(_)) {
            return Err(Error::Encoding);
        }
        at += used;
    }
    if at != bytes.len() {
        return Err(Error::Encoding);
    }
    Ok(AuthData { rp_id_hash, flags, sign_count, credential })
}

// ----- COSE keys ------------------------------------------------------------------------

/// A public key of a passkey, ready to check signatures.
pub enum PublicKey {
    Es256(p256::ecdsa::VerifyingKey),
    Rs256(Box<rsa::pkcs1v15::VerifyingKey<Sha256>>),
    EdDsa(ed25519_dalek::VerifyingKey),
}

impl fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PublicKey::Es256(_) => "PublicKey::Es256",
            PublicKey::Rs256(_) => "PublicKey::Rs256",
            PublicKey::EdDsa(_) => "PublicKey::EdDsa",
        })
    }
}

impl PublicKey {
    /// The COSE algorithm of the key.
    pub fn algorithm(&self) -> i64 {
        match self {
            PublicKey::Es256(_) => ES256,
            PublicKey::Rs256(_) => RS256,
            PublicKey::EdDsa(_) => EDDSA,
        }
    }

    /// Checks `signature` over `message`.
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), Error> {
        use p256::ecdsa::signature::Verifier;
        match self {
            PublicKey::Es256(key) => {
                // WebAuthn's ES256 signatures are ASN.1 DER.
                let sig = p256::ecdsa::Signature::from_der(signature).map_err(|_| Error::Signature)?;
                key.verify(message, &sig).map_err(|_| Error::Signature)
            }
            PublicKey::Rs256(key) => {
                let sig = rsa::pkcs1v15::Signature::try_from(signature).map_err(|_| Error::Signature)?;
                key.verify(message, &sig).map_err(|_| Error::Signature)
            }
            PublicKey::EdDsa(key) => {
                let sig = ed25519_dalek::Signature::from_slice(signature).map_err(|_| Error::Signature)?;
                key.verify_strict(message, &sig).map_err(|_| Error::Signature)
            }
        }
    }
}

/// Reads a COSE key (RFC 9053): EC2 P-256 with ES256, RSA with RS256, OKP Ed25519 with
/// EdDSA. Its `alg` must be there, and one of ours.
pub fn parse_cose_key(bytes: &[u8]) -> Result<PublicKey, Error> {
    let key = cbor_exact(bytes).map_err(|_| Error::Key)?;
    let kty = key.get_int(1).and_then(Cbor::int).ok_or(Error::Key)?;
    let alg = key.get_int(3).and_then(Cbor::int).ok_or(Error::Key)?;
    let param = |label: i128| key.get_int(label).and_then(Cbor::bytes).ok_or(Error::Key);
    match (kty, alg) {
        // EC2, ES256, crv P-256.
        (2, -7) => {
            if key.get_int(-1).and_then(Cbor::int) != Some(1) {
                return Err(Error::Key);
            }
            let (x, y) = (param(-2)?, param(-3)?);
            if x.len() != 32 || y.len() != 32 {
                return Err(Error::Key);
            }
            let mut point = Vec::with_capacity(65);
            point.push(4);
            point.extend_from_slice(x);
            point.extend_from_slice(y);
            p256::ecdsa::VerifyingKey::from_sec1_bytes(&point).map(PublicKey::Es256).map_err(|_| Error::Key)
        }
        // RSA, RS256.
        (3, -257) => {
            let (n, e) = (param(-1)?, param(-2)?);
            let bits = |b: &[u8]| u32::try_from(b.len() * 8).map_err(|_| Error::Key);
            let n = rsa::BoxedUint::from_be_slice(n, bits(n)?).map_err(|_| Error::Key)?;
            let e = rsa::BoxedUint::from_be_slice(e, bits(e)?).map_err(|_| Error::Key)?;
            let key = rsa::PublicKey::new_with_size_limits(n, e, 2048..=8192).map_err(|_| Error::Key)?;
            Ok(PublicKey::Rs256(Box::new(rsa::pkcs1v15::VerifyingKey::<Sha256>::new(key))))
        }
        // OKP, EdDSA, crv Ed25519.
        (1, -8) => {
            if key.get_int(-1).and_then(Cbor::int) != Some(6) {
                return Err(Error::Key);
            }
            let x: [u8; 32] = param(-2)?.try_into().map_err(|_| Error::Key)?;
            ed25519_dalek::VerifyingKey::from_bytes(&x).map(PublicKey::EdDsa).map_err(|_| Error::Key)
        }
        _ => Err(Error::Key),
    }
}

// ----- the ceremonies ---------------------------------------------------------------------

/// What a ceremony must match.
#[derive(Debug, Clone)]
pub struct Expected<'a> {
    /// The challenge given out, in base64url.
    pub challenge: &'a str,
    /// The origin of the site (`https://registry.example`, `http://localhost:3000`).
    pub origin: &'a str,
    /// The rpId: the host of the origin.
    pub rp_id: &'a str,
}

#[derive(Deserialize)]
struct ClientData {
    #[serde(rename = "type")]
    kind: String,
    challenge: String,
    origin: String,
    #[serde(rename = "crossOrigin", default)]
    cross_origin: Option<bool>,
}

/// The challenge a `clientDataJSON` carries (to find the ceremony it belongs to).
pub fn challenge_of(client_data_json: &[u8]) -> Option<String> {
    serde_json::from_slice::<ClientData>(client_data_json).ok().map(|c| c.challenge)
}

fn check_client_data(client_data_json: &[u8], kind: &str, expected: &Expected<'_>) -> Result<(), Error> {
    let client: ClientData = serde_json::from_slice(client_data_json).map_err(|_| Error::Encoding)?;
    if client.kind != kind {
        return Err(Error::Type);
    }
    if !bool::from(client.challenge.as_bytes().ct_eq(expected.challenge.as_bytes())) {
        return Err(Error::Challenge);
    }
    if client.origin != expected.origin || client.cross_origin == Some(true) {
        return Err(Error::Origin);
    }
    Ok(())
}

fn check_auth_data(data: &AuthData, expected: &Expected<'_>) -> Result<(), Error> {
    let hash: [u8; 32] = Sha256::digest(expected.rp_id.as_bytes()).into();
    if !bool::from(data.rp_id_hash.ct_eq(&hash)) {
        return Err(Error::RpId);
    }
    if !data.has(USER_PRESENT) {
        return Err(Error::UserPresence);
    }
    // A passkey is two factors only when the authenticator checked who holds it.
    if !data.has(USER_VERIFIED) {
        return Err(Error::UserVerification);
    }
    // Backed up without being eligible is a contradiction (§ 6.1.3).
    if data.has(BACKED_UP) && !data.has(BACKUP_ELIGIBLE) {
        return Err(Error::Encoding);
    }
    Ok(())
}

/// A credential that passed registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewCredential {
    pub id: Vec<u8>,
    /// The COSE key, as the authenticator wrote it.
    pub public_key: Vec<u8>,
    pub algorithm: i64,
    pub sign_count: u32,
    pub backed_up: bool,
}

/// Checks the answer of `navigator.credentials.create()` (§ 7.1).
pub fn verify_registration(client_data_json: &[u8], attestation_object: &[u8], expected: &Expected<'_>) -> Result<NewCredential, Error> {
    check_client_data(client_data_json, "webauthn.create", expected)?;
    let object = cbor_exact(attestation_object)?;
    // The format and its statement are not relied on: `none` is all we ask for.
    let fmt = match object.get_text("fmt") {
        Some(Cbor::Text(fmt)) => fmt.as_str(),
        _ => return Err(Error::Encoding),
    };
    match object.get_text("attStmt") {
        Some(Cbor::Map(statement)) if fmt != "none" || statement.is_empty() => {}
        _ => return Err(Error::Encoding),
    }
    let auth_data = object.get_text("authData").and_then(Cbor::bytes).ok_or(Error::Encoding)?;
    let data = parse_auth_data(auth_data)?;
    check_auth_data(&data, expected)?;
    let (id, public_key) = data.credential.clone().ok_or(Error::Credential)?;
    if id.is_empty() || id.len() > MAX_CREDENTIAL_ID {
        return Err(Error::Credential);
    }
    let key = parse_cose_key(&public_key)?;
    Ok(NewCredential { id, public_key, algorithm: key.algorithm(), sign_count: data.sign_count, backed_up: data.has(BACKED_UP) })
}

/// An assertion that passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assertion {
    pub sign_count: u32,
    pub backed_up: bool,
}

/// Checks the answer of `navigator.credentials.get()` (§ 7.2) against the stored public
/// key (COSE) and counter of the credential.
pub fn verify_assertion(
    client_data_json: &[u8],
    authenticator_data: &[u8],
    signature: &[u8],
    public_key: &[u8],
    stored_count: i64,
    expected: &Expected<'_>,
) -> Result<Assertion, Error> {
    check_client_data(client_data_json, "webauthn.get", expected)?;
    let data = parse_auth_data(authenticator_data)?;
    check_auth_data(&data, expected)?;
    let key = parse_cose_key(public_key)?;
    let mut message = authenticator_data.to_vec();
    message.extend_from_slice(&Sha256::digest(client_data_json));
    key.verify(&message, signature)?;
    if !crate::store::counter_ok(stored_count, i64::from(data.sign_count)) {
        return Err(Error::Counter);
    }
    Ok(Assertion { sign_count: data.sign_count, backed_up: data.has(BACKED_UP) })
}

// ----- challenges ------------------------------------------------------------------------

/// What a challenge was given out for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ceremony {
    /// Logging in, with any passkey of the site.
    Login,
    /// Adding a passkey to this account.
    Register { user_id: i64 },
    /// Creating an account with a passkey: its name, its address and its user handle.
    Signup { name: String, email: String, handle: String },
}

/// How long a challenge may be answered.
pub const CHALLENGE_TTL: Duration = Duration::from_secs(5 * 60);
/// How many challenges may wait at once (older ones are dropped first).
const MAX_CHALLENGES: usize = 10_000;

/// The challenges given out and not answered yet: random, 32 bytes, used once, for
/// [`CHALLENGE_TTL`]. Kept in memory: a restart only means asking again.
#[derive(Default)]
pub struct Challenges {
    pending: Mutex<HashMap<String, (Ceremony, Instant)>>,
}

impl Challenges {
    pub fn new() -> Challenges {
        Challenges::default()
    }

    /// A new challenge for `ceremony`, in base64url.
    pub fn issue(&self, ceremony: Ceremony) -> String {
        let challenge = random_b64(32);
        let now = Instant::now();
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        pending.retain(|_, (_, expires)| *expires > now);
        if pending.len() >= MAX_CHALLENGES
            && let Some(oldest) = pending.iter().min_by_key(|(_, (_, expires))| *expires).map(|(k, _)| k.clone())
        {
            pending.remove(&oldest);
        }
        pending.insert(challenge.clone(), (ceremony, now + CHALLENGE_TTL));
        challenge
    }

    /// Takes a challenge back: its ceremony if it was given out and has not expired. It
    /// can never be taken again, whatever happens next.
    pub fn take(&self, challenge: &str) -> Option<Ceremony> {
        let mut pending = self.pending.lock().unwrap_or_else(PoisonError::into_inner);
        let (ceremony, expires) = pending.remove(challenge)?;
        (expires > Instant::now()).then_some(ceremony)
    }
}

/// The rpId of an origin: its host, without the scheme or the port.
pub fn rp_id(origin: &str) -> String {
    let host = origin.split_once("://").map_or(origin, |(_, rest)| rest);
    let host = host.split('/').next().unwrap_or(host);
    match host.strip_prefix('[') {
        // An IPv6 address cannot be an rpId anyway; keep it as it is.
        Some(_) => host.to_owned(),
        None => host.rsplit_once(':').map_or(host, |(h, _)| h).to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cbor_subset() {
        // {1: 2, 3: -7, -1: h'0102', "a": [true, null]}
        let bytes = [0xa4, 0x01, 0x02, 0x03, 0x26, 0x20, 0x42, 0x01, 0x02, 0x61, b'a', 0x82, 0xf5, 0xf6];
        let value = cbor_exact(&bytes).unwrap();
        assert_eq!(value.get_int(1), Some(&Cbor::Int(2)));
        assert_eq!(value.get_int(3), Some(&Cbor::Int(-7)));
        assert_eq!(value.get_int(-1), Some(&Cbor::Bytes(vec![1, 2])));
        assert_eq!(value.get_text("a"), Some(&Cbor::Array(vec![Cbor::Bool(true), Cbor::Null])));
        // Truncated, trailing bytes, lengths beyond the input, indefinite lengths,
        // duplicate keys, too deep.
        assert!(cbor_exact(&bytes[..bytes.len() - 1]).is_err());
        assert!(cbor_exact(&[0x01, 0x02]).is_err());
        assert!(cbor_exact(&[0x5b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]).is_err());
        assert!(cbor_exact(&[0x9f, 0x01, 0xff]).is_err());
        assert!(cbor_exact(&[0xa2, 0x01, 0x01, 0x01, 0x02]).is_err());
        assert!(cbor_exact(&[0x81; 40]).is_err());
        assert_eq!(cbor_exact(&[0x3b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]).unwrap(), Cbor::Int(-(1i128 << 64)));
    }

    #[test]
    fn base64url_and_rp_ids() {
        assert_eq!(b64(&[0xfb, 0xff]), "-_8");
        assert_eq!(unb64("-_8"), Some(vec![0xfb, 0xff]));
        assert_eq!(unb64("-_8="), Some(vec![0xfb, 0xff]));
        assert_eq!(unb64("+/8"), None);
        assert_eq!(rp_id("http://localhost:8765"), "localhost");
        assert_eq!(rp_id("https://paquets.example.com"), "paquets.example.com");
    }

    #[test]
    fn challenges_are_used_once() {
        let challenges = Challenges::new();
        let a = challenges.issue(Ceremony::Login);
        let b = challenges.issue(Ceremony::Register { user_id: 3 });
        assert_ne!(a, b);
        assert_eq!(unb64(&a).map(|c| c.len()), Some(32));
        assert_eq!(challenges.take(&b), Some(Ceremony::Register { user_id: 3 }));
        assert_eq!(challenges.take(&b), None);
        assert_eq!(challenges.take("made-up"), None);
        assert_eq!(challenges.take(&a), Some(Ceremony::Login));
    }
}
