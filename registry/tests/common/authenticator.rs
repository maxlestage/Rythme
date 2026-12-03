//! A software authenticator for the tests: it makes what a browser and a passkey would
//! send, byte for byte (clientDataJSON, authenticator data, the attestation object in
//! CBOR, COSE keys, signatures), with fixed keys: ES256 (P-256), RS256 and EdDSA.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use p256::ecdsa::signature::Signer;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

pub fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn unb64(text: &str) -> Vec<u8> {
    URL_SAFE_NO_PAD.decode(text).expect("base64url")
}

// ----- a CBOR writer, for what authenticators write --------------------------------------

pub enum Cbor {
    Int(i64),
    Bytes(Vec<u8>),
    Text(&'static str),
    Map(Vec<(Cbor, Cbor)>),
}

fn head(major: u8, n: u64, out: &mut Vec<u8>) {
    let m = major << 5;
    match n {
        0..=23 => out.push(m | n as u8),
        24..=0xff => out.extend([m | 24, n as u8]),
        0x100..=0xffff => {
            out.push(m | 25);
            out.extend((n as u16).to_be_bytes());
        }
        0x1_0000..=0xffff_ffff => {
            out.push(m | 26);
            out.extend((n as u32).to_be_bytes());
        }
        _ => {
            out.push(m | 27);
            out.extend(n.to_be_bytes());
        }
    }
}

pub fn cbor(value: &Cbor) -> Vec<u8> {
    let mut out = Vec::new();
    write(value, &mut out);
    out
}

fn write(value: &Cbor, out: &mut Vec<u8>) {
    match value {
        Cbor::Int(i) if *i >= 0 => head(0, *i as u64, out),
        Cbor::Int(i) => head(1, (-1 - *i) as u64, out),
        Cbor::Bytes(b) => {
            head(2, b.len() as u64, out);
            out.extend(b);
        }
        Cbor::Text(t) => {
            head(3, t.len() as u64, out);
            out.extend(t.as_bytes());
        }
        Cbor::Map(entries) => {
            head(5, entries.len() as u64, out);
            for (k, v) in entries {
                write(k, out);
                write(v, out);
            }
        }
    }
}

// ----- keys ------------------------------------------------------------------------------

/// The two primes of a fixed RSA key of 2048 bits (made once with `openssl genrsa`).
const RSA_P: &str = "ebca331aee7e4cd3dae6f45737be4b5fec12e69f5225113a3181fe40867ea88eb082af79eea9d91653f414c1528e59674e10bed150940b96cfaa561fea027b0bef7b74a2dce65cce7e7e6164442642aa9cfa9064a07213ba9f41ba70cd1d41e044ffa7388aa073a704d0a5e5b245a1fa1101dc6990de6f434be4dfbffe854355";
const RSA_Q: &str = "c053f0744b1061a46b8ef279e3f346b9c1b5719333663870cbe82fd730686954c0eeef0a336dabafb0d9baab291b2e1108858098de280598550749b3150cdd106396d1fe3617fda5e77723945b9bdff20b5d4b5b75a9bdc53e4e35b387c5248737698415fbcec985af6c34d47940ec745220425a96fa3a63b9a8ae38bb730df7";

/// The first prime of the RSA key of the tests: an odd number of 1024 bits.
pub fn rsa_p() -> Vec<u8> {
    hex(RSA_P)
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

pub fn big(bytes: &[u8]) -> rsa::BoxedUint {
    rsa::BoxedUint::from_be_slice(bytes, (bytes.len() * 8) as u32).unwrap()
}

pub enum Key {
    Es256(p256::ecdsa::SigningKey),
    Rs256(Box<rsa::pkcs1v15::SigningKey<rsa::sha2::Sha256>>, rsa::PublicKey),
    EdDsa(ed25519_dalek::SigningKey),
}

impl Key {
    /// A P-256 key from a seed (a valid scalar for any seed from 1 to 127).
    pub fn es256(seed: u8) -> Key {
        Key::Es256(p256::ecdsa::SigningKey::from_slice(&[seed; 32]).unwrap())
    }

    pub fn rs256() -> Key {
        let private = rsa::PrivateKey::from_p_q(big(&hex(RSA_P)), big(&hex(RSA_Q)), rsa::BoxedUint::from(65_537u64)).unwrap();
        let public = private.to_public_key();
        Key::Rs256(Box::new(rsa::pkcs1v15::SigningKey::new(private)), public)
    }

    pub fn eddsa(seed: u8) -> Key {
        Key::EdDsa(ed25519_dalek::SigningKey::from_bytes(&[seed; 32]))
    }

    /// The public key, as a COSE key.
    pub fn cose(&self) -> Vec<u8> {
        match self {
            Key::Es256(key) => {
                let point = key.verifying_key().to_sec1_point(false);
                let bytes = point.as_bytes();
                cbor(&Cbor::Map(vec![
                    (Cbor::Int(1), Cbor::Int(2)),
                    (Cbor::Int(3), Cbor::Int(-7)),
                    (Cbor::Int(-1), Cbor::Int(1)),
                    (Cbor::Int(-2), Cbor::Bytes(bytes[1..33].to_vec())),
                    (Cbor::Int(-3), Cbor::Bytes(bytes[33..65].to_vec())),
                ]))
            }
            Key::Rs256(_, public) => {
                use rsa::traits::PublicKeyParts;
                cbor(&Cbor::Map(vec![
                    (Cbor::Int(1), Cbor::Int(3)),
                    (Cbor::Int(3), Cbor::Int(-257)),
                    (Cbor::Int(-1), Cbor::Bytes(public.n().to_be_bytes_trimmed_vartime().to_vec())),
                    (Cbor::Int(-2), Cbor::Bytes(public.e().to_be_bytes_trimmed_vartime().to_vec())),
                ]))
            }
            Key::EdDsa(key) => cbor(&Cbor::Map(vec![
                (Cbor::Int(1), Cbor::Int(1)),
                (Cbor::Int(3), Cbor::Int(-8)),
                (Cbor::Int(-1), Cbor::Int(6)),
                (Cbor::Int(-2), Cbor::Bytes(key.verifying_key().to_bytes().to_vec())),
            ])),
        }
    }

    pub fn sign(&self, message: &[u8]) -> Vec<u8> {
        match self {
            Key::Es256(key) => {
                let signature: p256::ecdsa::Signature = key.sign(message);
                signature.to_der().as_bytes().to_vec()
            }
            Key::Rs256(key, _) => {
                use rsa::signature::SignatureEncoding;
                let signature: rsa::pkcs1v15::Signature = rsa::signature::Signer::sign(key.as_ref(), message);
                signature.to_vec()
            }
            Key::EdDsa(key) => ed25519_dalek::Signer::sign(key, message).to_bytes().to_vec(),
        }
    }
}

// ----- the authenticator --------------------------------------------------------------------

pub const UP: u8 = 0x01;
pub const UV: u8 = 0x04;
pub const BE: u8 = 0x08;
pub const BS: u8 = 0x10;
pub const AT: u8 = 0x40;

/// What a ceremony is made with: each field can be made wrong by a test.
#[derive(Clone)]
pub struct Ceremony {
    pub kind: &'static str,
    pub challenge: String,
    pub origin: String,
    pub rp_id: String,
    pub flags: u8,
    pub counter: u32,
    pub cross_origin: bool,
}

pub struct Authenticator {
    pub key: Key,
    pub id: Vec<u8>,
    /// The user handle it was registered with.
    pub user_handle: Vec<u8>,
}

pub fn client_data(c: &Ceremony) -> Vec<u8> {
    let mut data = json!({ "type": c.kind, "challenge": c.challenge, "origin": c.origin });
    if c.cross_origin {
        data["crossOrigin"] = json!(true);
    }
    serde_json::to_vec(&data).unwrap()
}

impl Authenticator {
    pub fn new(key: Key, id: &[u8]) -> Authenticator {
        Authenticator { key, id: id.to_vec(), user_handle: Vec::new() }
    }

    /// A ceremony of `kind` as a good browser and authenticator would make it.
    pub fn ceremony(kind: &'static str, challenge: &str, origin: &str, rp_id: &str) -> Ceremony {
        Ceremony {
            kind,
            challenge: challenge.to_owned(),
            origin: origin.to_owned(),
            rp_id: rp_id.to_owned(),
            flags: UP | UV | if kind == "webauthn.create" { AT } else { 0 },
            counter: 0,
            cross_origin: false,
        }
    }

    pub fn auth_data(&self, c: &Ceremony) -> Vec<u8> {
        let mut data = Sha256::digest(c.rp_id.as_bytes()).to_vec();
        data.push(c.flags);
        data.extend(c.counter.to_be_bytes());
        if c.flags & AT != 0 {
            data.extend([0u8; 16]);
            data.extend((self.id.len() as u16).to_be_bytes());
            data.extend(&self.id);
            data.extend(self.key.cose());
        }
        data
    }

    /// `(clientDataJSON, attestationObject)` with the attestation `none`.
    pub fn attest(&self, c: &Ceremony) -> (Vec<u8>, Vec<u8>) {
        self.attest_as(c, "none", Cbor::Map(Vec::new()))
    }

    pub fn attest_as(&self, c: &Ceremony, fmt: &'static str, statement: Cbor) -> (Vec<u8>, Vec<u8>) {
        let object = Cbor::Map(vec![
            (Cbor::Text("fmt"), Cbor::Text(fmt)),
            (Cbor::Text("attStmt"), statement),
            (Cbor::Text("authData"), Cbor::Bytes(self.auth_data(c))),
        ]);
        (client_data(c), cbor(&object))
    }

    /// `(clientDataJSON, authenticatorData, signature)`.
    pub fn assert(&self, c: &Ceremony) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let client = client_data(c);
        let data = self.auth_data(c);
        let mut message = data.clone();
        message.extend(Sha256::digest(&client));
        let signature = self.key.sign(&message);
        (client, data, signature)
    }

    /// The JSON `/auth.js` sends after `navigator.credentials.create()`.
    pub fn registration_json(&self, c: &Ceremony) -> Value {
        let (client, attestation) = self.attest(c);
        json!({
            "id": b64(&self.id),
            "rawId": b64(&self.id),
            "type": "public-key",
            "response": { "clientDataJSON": b64(&client), "attestationObject": b64(&attestation), "transports": ["internal", "hybrid"] },
        })
    }

    /// The JSON `/auth.js` sends after `navigator.credentials.get()`.
    pub fn assertion_json(&self, c: &Ceremony) -> Value {
        let (client, data, signature) = self.assert(c);
        json!({
            "id": b64(&self.id),
            "rawId": b64(&self.id),
            "type": "public-key",
            "response": {
                "clientDataJSON": b64(&client),
                "authenticatorData": b64(&data),
                "signature": b64(&signature),
                "userHandle": b64(&self.user_handle),
            },
        })
    }
}
