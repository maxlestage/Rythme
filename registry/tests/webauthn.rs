//! Passkeys checked by the server, with deterministic test vectors: keys of the tests
//! (P-256, RSA 2048, Ed25519), and every byte of what browsers and authenticators send
//! built here. Good ceremonies pass; a wrong origin, rpId, challenge, type, flag,
//! counter or signature fails.

mod common;

use common::authenticator::*;
use rythme_registry::webauthn::{self, Error, Expected};

const ORIGIN: &str = "https://paquets.example";
const RP_ID: &str = "paquets.example";
const CHALLENGE: &str = "c2VydmVyLWNoYWxsZW5nZS0zMi1ieXRlcy0hISEhISE";

fn expected() -> Expected<'static> {
    Expected { challenge: CHALLENGE, origin: ORIGIN, rp_id: RP_ID }
}

fn keys() -> Vec<(i64, Authenticator)> {
    vec![
        (webauthn::ES256, Authenticator::new(Key::es256(7), b"credential-es256")),
        (webauthn::RS256, Authenticator::new(Key::rs256(), b"credential-rs256")),
        (webauthn::EDDSA, Authenticator::new(Key::eddsa(9), b"credential-eddsa")),
    ]
}

fn create() -> Ceremony {
    Authenticator::ceremony("webauthn.create", CHALLENGE, ORIGIN, RP_ID)
}

fn get() -> Ceremony {
    Authenticator::ceremony("webauthn.get", CHALLENGE, ORIGIN, RP_ID)
}

fn register(a: &Authenticator, c: &Ceremony) -> Result<webauthn::NewCredential, Error> {
    let (client, attestation) = a.attest(c);
    webauthn::verify_registration(&client, &attestation, &expected())
}

fn assert_with(a: &Authenticator, c: &Ceremony, stored_count: i64) -> Result<webauthn::Assertion, Error> {
    let (client, data, signature) = a.assert(c);
    webauthn::verify_assertion(&client, &data, &signature, &a.key.cose(), stored_count, &expected())
}

#[test]
fn registration_with_attestation_none() {
    for (alg, a) in keys() {
        let credential = register(&a, &create()).unwrap_or_else(|e| panic!("{alg}: {e}"));
        assert_eq!(credential.id, a.id);
        assert_eq!(credential.algorithm, alg);
        assert_eq!(credential.public_key, a.key.cose());
        assert_eq!(credential.sign_count, 0);
        assert!(!credential.backed_up);
        // A synced passkey says so.
        let synced = Ceremony { flags: UP | UV | AT | BE | BS, ..create() };
        assert!(register(&a, &synced).unwrap().backed_up);
    }
    // Another format is read as `none`: its statement is never relied on.
    let a = Authenticator::new(Key::es256(7), b"id");
    let (client, attestation) = a.attest_as(&create(), "packed", Cbor::Map(vec![(Cbor::Text("alg"), Cbor::Int(-7))]));
    assert!(webauthn::verify_registration(&client, &attestation, &expected()).is_ok());
}

#[test]
fn registration_refusals() {
    let a = Authenticator::new(Key::es256(7), b"credential");
    let cases: Vec<(Ceremony, Error)> = vec![
        (Ceremony { origin: "https://evil.example".into(), ..create() }, Error::Origin),
        (Ceremony { origin: "http://paquets.example".into(), ..create() }, Error::Origin),
        (Ceremony { cross_origin: true, ..create() }, Error::Origin),
        (Ceremony { rp_id: "evil.example".into(), ..create() }, Error::RpId),
        (Ceremony { challenge: "b3RoZXItY2hhbGxlbmdl".into(), ..create() }, Error::Challenge),
        (Ceremony { kind: "webauthn.get", ..create() }, Error::Type),
        (Ceremony { flags: UV | AT, ..create() }, Error::UserPresence),
        (Ceremony { flags: UP | AT, ..create() }, Error::UserVerification),
        (Ceremony { flags: UP | UV, ..create() }, Error::Credential),
        (Ceremony { flags: UP | UV | AT | BS, ..create() }, Error::Encoding),
    ];
    for (ceremony, error) in cases {
        assert_eq!(register(&a, &ceremony), Err(error));
    }
    // `none` with a statement.
    let (client, attestation) = a.attest_as(&create(), "none", Cbor::Map(vec![(Cbor::Text("x"), Cbor::Int(1))]));
    assert_eq!(webauthn::verify_registration(&client, &attestation, &expected()), Err(Error::Encoding));
    // A credential id longer than 1023 bytes.
    let long = Authenticator::new(Key::es256(7), &[1u8; 1024]);
    assert_eq!(register(&long, &create()), Err(Error::Credential));
    // Not JSON, not CBOR, trailing bytes.
    let (client, mut attestation) = a.attest(&create());
    assert_eq!(webauthn::verify_registration(b"{", &attestation, &expected()), Err(Error::Encoding));
    assert_eq!(webauthn::verify_registration(&client, b"\xff", &expected()), Err(Error::Encoding));
    attestation.push(0);
    assert_eq!(webauthn::verify_registration(&client, &attestation, &expected()), Err(Error::Encoding));
}

#[test]
fn keys_we_do_not_take() {
    // ES384 (-35), a P-256 key on the wrong curve number, an RSA key of 1024 bits.
    let es384 = cbor(&Cbor::Map(vec![(Cbor::Int(1), Cbor::Int(2)), (Cbor::Int(3), Cbor::Int(-35)), (Cbor::Int(-1), Cbor::Int(2))]));
    assert_eq!(webauthn::parse_cose_key(&es384).map(|_| ()), Err(Error::Key));
    let mut cose = Key::es256(3).cose();
    let at = cose.windows(2).position(|w| w == [0x20, 0x01]).unwrap();
    cose[at + 1] = 0x02;
    assert_eq!(webauthn::parse_cose_key(&cose).map(|_| ()), Err(Error::Key));
    // A modulus of 1024 bits (one of the primes of the test key: odd, the right size).
    let small_n = rsa_p();
    let rsa1024 = cbor(&Cbor::Map(vec![
        (Cbor::Int(1), Cbor::Int(3)),
        (Cbor::Int(3), Cbor::Int(-257)),
        (Cbor::Int(-1), Cbor::Bytes(small_n)),
        (Cbor::Int(-2), Cbor::Bytes(vec![1, 0, 1])),
    ]));
    assert_eq!(webauthn::parse_cose_key(&rsa1024).map(|_| ()), Err(Error::Key));
    // A point that is not on the curve.
    let mut off = Key::es256(3).cose();
    let last = off.len() - 1;
    off[last] ^= 1;
    assert_eq!(webauthn::parse_cose_key(&off).map(|_| ()), Err(Error::Key));
    // Without `alg`.
    let no_alg =
        cbor(&Cbor::Map(vec![(Cbor::Int(1), Cbor::Int(1)), (Cbor::Int(-1), Cbor::Int(6)), (Cbor::Int(-2), Cbor::Bytes(vec![0; 32]))]));
    assert_eq!(webauthn::parse_cose_key(&no_alg).map(|_| ()), Err(Error::Key));
}

#[test]
fn assertions_of_each_algorithm() {
    for (alg, a) in keys() {
        let ok = assert_with(&a, &get(), 0).unwrap_or_else(|e| panic!("{alg}: {e}"));
        assert_eq!(ok.sign_count, 0);
        // Signed by another key: refused.
        let other = Authenticator::new(if alg == webauthn::EDDSA { Key::eddsa(10) } else { Key::es256(8) }, &a.id);
        let (client, data, signature) = other.assert(&get());
        assert_eq!(webauthn::verify_assertion(&client, &data, &signature, &a.key.cose(), 0, &expected()), Err(Error::Signature), "{alg}");
        // One bit changed in what was signed, or in the signature.
        let (client, mut data, signature) = a.assert(&get());
        data[33] ^= 0x01;
        assert!(webauthn::verify_assertion(&client, &data, &signature, &a.key.cose(), 0, &expected()).is_err(), "{alg}");
        let (client, data, mut signature) = a.assert(&get());
        let mid = signature.len() / 2;
        signature[mid] ^= 0x01;
        assert_eq!(webauthn::verify_assertion(&client, &data, &signature, &a.key.cose(), 0, &expected()), Err(Error::Signature), "{alg}");
        // Other client data than the one signed (its hash is in the signature).
        let (mut client, data, signature) = a.assert(&get());
        client.push(b' ');
        assert_eq!(webauthn::verify_assertion(&client, &data, &signature, &a.key.cose(), 0, &expected()), Err(Error::Signature), "{alg}");
    }
}

#[test]
fn assertion_refusals() {
    let a = Authenticator::new(Key::es256(7), b"credential");
    let cases: Vec<(Ceremony, Error)> = vec![
        (Ceremony { origin: "https://evil.example".into(), ..get() }, Error::Origin),
        (Ceremony { origin: "https://paquets.example:8443".into(), ..get() }, Error::Origin),
        (Ceremony { cross_origin: true, ..get() }, Error::Origin),
        (Ceremony { rp_id: "example".into(), ..get() }, Error::RpId),
        (Ceremony { challenge: "b2xkLWNoYWxsZW5nZQ".into(), ..get() }, Error::Challenge),
        (Ceremony { kind: "webauthn.create", ..get() }, Error::Type),
        (Ceremony { kind: "payment.get", ..get() }, Error::Type),
        (Ceremony { flags: UV, ..get() }, Error::UserPresence),
        (Ceremony { flags: UP, ..get() }, Error::UserVerification),
    ];
    for (ceremony, error) in cases {
        assert_eq!(assert_with(&a, &ceremony, 0), Err(error));
    }
}

#[test]
fn the_signature_counter_never_goes_back() {
    let a = Authenticator::new(Key::es256(7), b"credential");
    let at = |counter: u32, stored: i64| assert_with(&a, &Ceremony { counter, ..get() }, stored);
    assert_eq!(at(1, 0).unwrap().sign_count, 1);
    assert_eq!(at(6, 5).unwrap().sign_count, 6);
    assert_eq!(at(5, 5), Err(Error::Counter), "the same value twice: maybe a clone");
    assert_eq!(at(4, 5), Err(Error::Counter));
    assert_eq!(at(0, 5), Err(Error::Counter), "an authenticator that had a counter keeps it");
    // Synced passkeys have none: always 0.
    assert!(at(0, 0).is_ok());
}

#[test]
fn authenticator_data_is_read_exactly() {
    let a = Authenticator::new(Key::es256(7), b"credential");
    let data = a.auth_data(&Ceremony { counter: 0x0102_0304, ..create() });
    let parsed = webauthn::parse_auth_data(&data).unwrap();
    assert_eq!(parsed.sign_count, 0x0102_0304);
    assert_eq!(parsed.credential, Some((b"credential".to_vec(), a.key.cose())));
    assert!(webauthn::parse_auth_data(&data[..36]).is_err());
    assert!(webauthn::parse_auth_data(&data[..data.len() - 1]).is_err());
    let mut longer = data.clone();
    longer.push(0xa0);
    assert!(webauthn::parse_auth_data(&longer).is_err(), "bytes after the key without the ED flag");
    // With the ED flag, a map of extensions may follow.
    let mut with_extensions = a.auth_data(&Ceremony { flags: UP | UV | 0x80, ..get() });
    with_extensions.extend(cbor(&Cbor::Map(vec![(Cbor::Text("credProtect"), Cbor::Int(2))])));
    assert!(webauthn::parse_auth_data(&with_extensions).is_ok());
}
