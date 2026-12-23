# Rythme packages: the registry

The package registry of [Rythme](https://maxlestage.github.io/Rythme/): publish, search and
download Rythme packages. A [Paquets](https://github.com/maxlestage/Paquets) app, in Rust only;
its data lives in Nuage DB (SQL tables for the metadata) and its archives in its own bucket on
Cloudflare R2 (`rythme-paquets`, its own keys; Nuage Files when it has none).

- **Pages** in French and English (`/fr/…`, `/en/…`; `/` follows the browser's language):
  home with the search, the page of each package (description, versions, `rythme add NAME`,
  its `README.md` rendered from Markdown), how to publish, sign up, log in, the account
  with its security settings and API tokens. Server-rendered, mobile first; the only
  script of the pages of accounts (`/auth.js`) adds passkeys, and everything else works
  without it.
- **Login**: passkeys first (WebAuthn, passwordless and phishing-resistant), or a password
  with an optional second factor (an authenticator app, recovery codes); sessions listed
  and ended from the account page; a recent security activity. See
  [Accounts and login](#accounts-and-login).
- **JSON API v1** under `/api/v1/packages`.
- **Security**: Paquets' shield (WAF, CSRF by Fetch Metadata, security headers, a strict
  Content-Security-Policy, bot blocker, rate limits) with the registry's limits; passwords
  hashed with Argon2id; sessions stored and signed; tokens kept only as SHA-256; archives parsed in memory, never extracted, never
  run; README rendered without raw HTML.

**English** · [Français](#français)

## A package

A package is a folder with its `rythme.toml` and its `.ry` files, exactly as Rythme reads it
(`rythme::manifest::load`, from the interpreter itself). Besides `name` and `version`, the
registry asks what `rythme publish` asks: a `description` (one sentence, 200 characters at
most), a `license`, at most 5 keywords in lower case, no dependency from a folder.

```toml
name = "mathlib"
version = "1.2.0"
description = "Vectors, matrices and a few numbers"
license = "MIT"
keywords = ["math", "vectors"]
authors = ["Ada Lovelace <ada@example.com>"]
repository = "https://github.com/someone/mathlib"   # optional
```

Publishing (a token comes from the account page, shown once):

```sh
cd mathlib
tar -czf ../mathlib-1.2.0.tar.gz --exclude=.git .
curl --fail-with-body -X PUT \
  -H "Authorization: Bearer $RYTHME_TOKEN" \
  -H "Content-Type: application/gzip" \
  --data-binary @../mathlib-1.2.0.tar.gz \
  https://REGISTRY/api/v1/packages/mathlib/1.2.0
```

## Accounts and login

- **Passkeys** (WebAuthn Level 3), the recommended way in. From the account page, add
  several, each with a name (or the device it was made on), the day it was added and last
  used, a "synced" mark for passkeys of a password manager, and remove them (never the last
  way into an account). Log in with the "Log in with a passkey" button, or straight from the
  autofill of the e-mail field (`autocomplete="username webauthn"`, conditional mediation)
  where the browser offers it. An account can also be created with a passkey only, without a
  password. A passkey login asks for no second factor: it already is two.
  - On the server (`src/webauthn.rs`): challenges of 32 random bytes kept in memory for 5
    minutes and used once (a restart only means asking again); the rpId is the host of
    `SITE_URL` (else of the request) and the origin must be exactly the site's; the client
    data type, the user-present and user-verified flags, the signature counter (refused when
    it does not go up, unless it is always 0 as with synced passkeys) and the user handle
    are checked; signatures in ES256 (P-256), RS256 (2048 bits or more) and EdDSA (Ed25519),
    checked with the RustCrypto crates (`p256`, `rsa`, `ed25519-dalek`); the CBOR of
    attestation objects and COSE keys is read by a small decoder of its own. The
    attestation `none` is asked for and nothing relies on attestation statements.
  - In the browser (`assets/auth.js`, served at `/auth.js?v=…`, allowed by the CSP as
    `'self'`): `navigator.credentials.create/get`, base64url and JSON, no build step. It
    tells the password manager which passkeys an account still has and which are unknown
    (the Signal API) where the browser has it.
- **Two-factor authentication** with an authenticator app: TOTP (RFC 6238: SHA-1, 6 digits,
  30 seconds, one step of drift either way, each code accepted once), turned on from the
  account page with a QR code drawn on the server (SVG) or the key in groups of 4, and a
  first code; its secret is encrypted with a key derived from `APP_KEY`
  (XChaCha20-Poly1305). 10 recovery codes (60 random bits each, kept as SHA-256, each used
  once) are shown once; new ones replace them. With it on, a password login goes through a
  second step (`/{lang}/login/code`) bound to a signed cookie of 5 minutes. Wrong codes are
  throttled like passwords. Turning it off or making new recovery codes asks for a code.
- **Sessions**: each login is a row (`sessions`: the browser and the system in plain words,
  when it started and was last seen, how it logged in, the address truncated to its
  network: `203.0.113.*`, `2001:db8:85a3::/48`); the cookie carries the account, the session
  version, the session's id and a secret kept as SHA-256 (`HttpOnly`, `SameSite=Lax`,
  `Secure` in production, 30 days). "Log out" on a session, "Log out everywhere else", and a
  new password ends every other session.
- **Passwords**: 10 to 256 characters, not one of the most frequent (securite's list and
  [`assets/common-passwords.txt`](assets/common-passwords.txt), with digits or symbols
  around them too), not containing the public name or the e-mail address, not a run of
  repeated or consecutive characters (`PasswordPolicy`, NIST SP 800-63B). Changing it asks
  for the current one. The fields have their `autocomplete` (`username`, `current-password`,
  `new-password`, `one-time-code`, `webauthn`), codes their `inputmode="numeric"`, passwords
  a show/hide button (with the script). A failed login never says whether the address has an
  account.
- **Recent security activity**: the last 20 events of the account (sign-up, logins and how,
  passkeys added or removed, two-factor on or off, recovery codes made or used, password
  changed, tokens created or revoked, sessions ended), with the device and the truncated
  address.

What to know when running it:

- Set `SITE_URL` in production: passkeys are bound to its host (the rpId). Changing the
  domain later makes the passkeys of that domain unusable (accounts keep their password, if
  any).
- `APP_KEY` signs sessions and encrypts the TOTP secrets: changing it logs everyone out, and
  accounts with two-factor authentication then log in with a passkey or a recovery code
  (their recovery codes do not depend on it), then turn it on again.
- The WebAuthn challenges and the throttles of failed attempts live in the memory of the
  process: the registry runs as one process. With several, a passkey ceremony could reach
  another process than its challenge (it fails, and the user tries again).

## Endpoints

| Method | Path | What |
|---|---|---|
| `GET` | `/api/v1/packages?q=WORDS&limit=50` | packages with every word in their name, description or keywords, the most recently published first (`limit` 1 to 100) |
| `GET` | `/api/v1/packages/{name}` | the package: description, license, repository, keywords, authors, `latest`, `owners`, `versions` (`version`, `checksum` `sha256:<hex>`, `published_at`, `yanked`, `size`, `archive`), newest first |
| `GET` | `/api/v1/packages/{name}/{version}/archive` | the `.tar.gz`: `307` to a signed link of the bucket (or the bytes, in memory); header `x-checksum` |
| `PUT` | `/api/v1/packages/{name}/{version}` | publishes: `Authorization: Bearer <token>`, the `.tar.gz` as the body; `201` with the checksum |
| `POST` | `/api/v1/packages/{name}/{version}/yank` | withdraws a version (owners only): still downloadable, never chosen again |
| `POST` | `/api/v1/packages/{name}/{version}/unyank` | brings it back (owners only) |

Errors are `{"error": "message", "code": "code"}`:

| Status | Code | When |
|---|---|---|
| 400 | `bad_name`, `bad_version` | the address has no package name of Rythme (lower case, not a keyword, 64 characters at most) or no version of semantic versioning |
| 400 | `not_gzip`, `bad_archive` | not a gzip, not a tar, truncated, more than 5 000 entries |
| 400 | `unsafe_entry` | a path that is absolute or climbs with `..`, a backslash, a link, a device, a file twice |
| 401 | `unauthorized` | no token, a wrong or revoked one |
| 403 | `forbidden` | the package belongs to other accounts |
| 409 | `version_exists` | the version is already published (build metadata does not make another version): versions never change |
| 413 | `too_big` | the archive is larger than 10 MB, or unpacks to more than 64 MB |
| 422 | `no_manifest`, `no_code`, `manifest`, `name_mismatch`, `version_mismatch` | no `rythme.toml` at the root, no `.ry` file, a `rythme.toml` that Rythme or `rythme publish` refuses, a name or version that differs from the address |
| 429 | | too many requests (rate limits) |
| 503 | `unavailable` | the storage does not answer |

Pages: `/{lang}/` (search: `?q=`), `/{lang}/packages/{name}`, `/{lang}/publish`,
`/{lang}/signup`, `/{lang}/login`, `/{lang}/login/code` (the second factor),
`/{lang}/logout` (POST), `/{lang}/account`, with `{lang}` `fr` or `en`. Forms of the account
(POST): `/{lang}/account/tokens`, `…/tokens/{id}/revoke`, `…/passkeys/{id}/delete`,
`…/2fa/setup`, `…/2fa/enable`, `…/2fa/disable`, `…/2fa/recovery`, `…/password`,
`…/sessions/{id}/revoke`, `…/sessions/revoke-others`. JSON endpoints of passkeys (POST, for
`/auth.js`): `/{lang}/login/passkey/options` and `/{lang}/login/passkey`,
`/{lang}/signup/passkey/options` and `/{lang}/signup/passkey`,
`/{lang}/account/passkeys/options` and `/{lang}/account/passkeys`. The service worker never
keeps any of them (`/…/login`, `/…/signup`, `/…/account` are private to it).

Rate limits (per address): 20 requests a second (bursts of 100) everywhere, 10 a second on
`/api/`, 30 a minute for `PUT`/`POST` on `/api/v1/packages`, 20 a minute for the forms and
the passkey requests of the pages; 5 failed logins (or wrong current passwords) per account
and address, then 15 minutes; the same for wrong second-factor codes.

## Environment variables

| Variable | Meaning |
|---|---|
| `NUAGE_URL` | the Nuage DB server (`https://…`). Without it, everything is kept in memory (development, tests). |
| `NUAGE_TOKEN` | a read-and-write token of the Nuage application `rythme-paquets`. |
| `R2_BUCKET`, `R2_ENDPOINT` | the registry's own bucket for the archives: `rythme-paquets`, `https://<account id>.r2.cloudflarestorage.com`. Without the four `R2_*`, the archives go to Nuage Files (the Nuage server must then keep files, `NUAGE_FILES_S3_*`). |
| `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` | the keys of an R2 API token with **Object Read & Write** on that bucket only (Cloudflare → R2 → Manage API tokens). They never leave the server: clients get links signed for ten minutes. |
| `APP_KEY` | the secret that signs sessions and encrypts the TOTP secrets, 32 bytes or more (`openssl rand -base64 48`). Without it, a random one: sessions end at each restart. |
| `SITE_URL` | the public address, for absolute links and the rpId of passkeys (set it in production; else taken from each request). |
| `PORT` | the port, 3000 otherwise. |
| `BEHIND_PROXY` | `1` when the registry is behind a proxy (HTTPS usually ends there): it then trusts `X-Forwarded-Proto` and `X-Forwarded-Host`, for the public address when `SITE_URL` is not set, and the last address of `X-Forwarded-For`, which the proxy adds, for the limits per visitor and the list of sessions. Never set it when visitors reach the registry directly: they could write these headers themselves. |

## The tables in Nuage DB

Created at startup (`CREATE TABLE IF NOT EXISTS`, `src/store/nuage.rs`):

| Table | Columns |
|---|---|
| `users` | `id SERIAL PRIMARY KEY`, `email TEXT UNIQUE`, `name TEXT UNIQUE`, `password_hash TEXT` (Argon2id), `session_version INTEGER`, `created_at BIGINT` |
| `api_tokens` | `id TEXT PRIMARY KEY` (the public part of the token), `user_id BIGINT`, `name TEXT`, `hash TEXT` (SHA-256 of the token), `created_at BIGINT`, `last_used_at BIGINT` |
| `packages` | `name TEXT PRIMARY KEY`, `description`, `license`, `repository`, `keywords` (JSON), `authors` (JSON), `latest`, `created_at`, `updated_at` |
| `package_owners` | `id TEXT PRIMARY KEY` (`name:user_id`), `package TEXT`, `user_id BIGINT`, `added_at BIGINT` |
| `versions` | `id TEXT PRIMARY KEY` (`name@version` without build metadata: a version is published once), `package`, `version`, `checksum`, `size`, `published_at`, `published_by`, `yanked INTEGER`, `archive` (the file in Nuage Files), `manifest` (`rythme.toml`), `readme` |
| `sessions` | `id TEXT PRIMARY KEY` (public, random), `user_id BIGINT`, `hash TEXT` (SHA-256 of the secret of the cookie), `created_at`, `last_seen_at`, `device TEXT` (`Browser\|System`), `ip TEXT` (truncated), `method TEXT` |
| `passkeys` | `id TEXT PRIMARY KEY` (the credential id, base64url), `user_id BIGINT`, `name`, `public_key TEXT` (the COSE key, base64url), `algorithm INTEGER`, `sign_count BIGINT`, `transports TEXT`, `backed_up INTEGER`, `created_at`, `last_used_at` |
| `account_security` | `user_id BIGINT PRIMARY KEY`, `webauthn_handle TEXT UNIQUE` (the user handle of the account's passkeys), `totp_secret TEXT` (encrypted, `NULL` when off), `totp_enabled_at`, `totp_last_step BIGINT` |
| `recovery_codes` | `id TEXT PRIMARY KEY` (`user_id:hash`), `user_id BIGINT`, `hash TEXT` (SHA-256), `created_at` |
| `security_events` | `id TEXT PRIMARY KEY` (sorts by time), `user_id BIGINT`, `kind`, `detail`, `at BIGINT`, `device`, `ip` (the 20 newest of each account are kept) |

Indexes: `api_tokens (user_id)`, `packages (updated_at)`, `package_owners (package)`,
`versions (package)`, `sessions (user_id)`, `passkeys (user_id)`, `recovery_codes (user_id)`,
`security_events (user_id)`. Times are Unix seconds. The security of accounts is in tables of
its own, never in new columns of `users`: `prepare()` only runs `CREATE … IF NOT EXISTS`.

The archives are named `packages/{name}/{name}-{version}-{16 hex of the checksum}.tar.gz`.
In the registry's bucket, it uploads them itself with a link it signs (AWS Signature Version 4)
and serves them by a `307` to a download link signed for ten minutes. Without a bucket, they are
Nuage Files: uploaded with the signed link of `POST /v1/files/<name>` (the token of Nuage is
never sent to the bucket), served by a `307` to the signed link of `GET /v1/files/<name>?link`.
An upload that loses a race to the same version is deleted.

## Development

```sh
cargo run                                   # http://localhost:3000, in memory
cargo test                                  # API, pages, login, WebAuthn, against the memory store
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

`tests/login.rs` goes through passkeys (with a software authenticator built in
`tests/common/authenticator.rs`), two-factor authentication, sessions, passwords and the
security activity; `tests/webauthn.rs` checks the WebAuthn verification with deterministic
test vectors (keys of the tests in P-256, RSA and Ed25519). `tests/nuage.rs` runs the same
journey against a real Nuage DB server when
`RYTHME_REGISTRY_TEST_NUAGE_URL` and `RYTHME_REGISTRY_TEST_NUAGE_TOKEN` are set (a throwaway
application: it writes to it); otherwise it does nothing.

| File | Role |
|---|---|
| `src/server.rs` | the app: shield, rate limits, routes, the store from the environment |
| `src/api.rs` | the JSON API and the rules of publishing |
| `src/archive.rs` | the checks of a `.tar.gz` and of its `rythme.toml` |
| `src/accounts.rs` | Argon2id, password rules, sessions, TOTP and recovery codes, API tokens |
| `src/webauthn.rs` | passkeys: CBOR, COSE keys, registration and authentication checks, challenges |
| `src/account.rs`, `assets/auth.js` | the pages of accounts (sign up, log in, the account) and their script |
| `src/pages.rs`, `src/i18n.rs`, `assets/` | the other pages, French and English, their styles |
| `src/markdown.rs` | README rendering without raw HTML |
| `src/store/` | the `Store` trait, `NuageStore`, `MemoryStore` |

## Run it on a server

The registry is one program that listens on `PORT`; from this folder:

```sh
cargo run --release
```

Create the Nuage application first (`nuage apps create rythme-paquets "Rythme packages"`)
and the R2 API token of the bucket, then set `NUAGE_URL`, `NUAGE_TOKEN`, the four `R2_*`,
`APP_KEY` and `SITE_URL`, and `BEHIND_PROXY=1` behind a proxy. A project uses it with
`registry = "https://..."` in its `rythme.toml`, or the variable `RYTHME_REGISTRY`.

---

## Français

Le registre des paquets de [Rythme](https://maxlestage.github.io/Rythme/) : publier, chercher
et télécharger des paquets Rythme. Une application [Paquets](https://github.com/maxlestage/Paquets),
en Rust uniquement ; ses données sont dans Nuage DB (des tables SQL pour les métadonnées,
Nuage Files pour les archives).

- **Pages** en français et en anglais (`/fr/…`, `/en/…` ; `/` suit la langue du navigateur) :
  accueil avec la recherche, page de chaque paquet (description, versions, `rythme add NOM`,
  son `README.md` rendu depuis le Markdown), comment publier, inscription, connexion, compte
  avec sa sécurité et ses jetons d'API.
- **Connexion** : d'abord par clé d'accès (passkey, WebAuthn : sans mot de passe et à l'abri
  de l'hameçonnage), ou par mot de passe avec une double authentification facultative
  (application d'authentification, codes de secours) ; les sessions listées et
  déconnectables depuis la page du compte ; une activité de sécurité récente.
- **API JSON v1** sous `/api/v1/packages` (voir le tableau des points d'accès plus haut).
- **Sécurité** : le bouclier de Paquets (WAF, CSRF, en-têtes, CSP stricte, limites de débit),
  mots de passe en Argon2id, sessions gardées et signées, jetons gardés seulement en SHA-256, archives lues en mémoire,
  jamais extraites ni exécutées, README rendu sans HTML brut.

**Un paquet** est un dossier avec son `rythme.toml` et ses fichiers `.ry`, lu exactement comme
Rythme le lit. Le registre demande aussi ce que demande `rythme publish` : une `description`
(une phrase, 200 caractères au plus), une `license`, au plus 5 mots-clés en minuscules, aucune
dépendance vers un dossier.

**Publier** : créez un compte, puis un jeton sur la page du compte (montré une seule fois), puis :

```sh
cd mathlib
tar -czf ../mathlib-1.2.0.tar.gz --exclude=.git .
curl --fail-with-body -X PUT -H "Authorization: Bearer $RYTHME_TOKEN" \
  --data-binary @../mathlib-1.2.0.tar.gz https://REGISTRE/api/v1/packages/mathlib/1.2.0
```

Le nom et la version de l'adresse doivent être ceux de `rythme.toml`, l'archive fait 10 Mo au
plus, `rythme.toml` est à sa racine, et une version publiée ne change plus jamais (409).
`POST …/yank` retire une version (elle reste téléchargeable pour les `rythme.lock` qui l'ont),
`POST …/unyank` la rétablit ; seuls les propriétaires du paquet le peuvent.

**Comptes et connexion** :

- **Clés d'accès** (passkeys, WebAuthn niveau 3), le moyen recommandé. Depuis la page du
  compte : en ajouter plusieurs, chacune avec un nom, sa date d'ajout et de dernier usage,
  et les supprimer (jamais le dernier moyen d'entrer). Connexion par le bouton « Se connecter
  avec une clé d'accès » ou directement depuis le remplissage automatique du champ e-mail
  quand le navigateur le propose. Un compte peut aussi être créé avec une clé d'accès
  seulement. Une connexion par clé d'accès ne demande pas de second facteur : elle en vaut
  déjà deux. Côté serveur (`src/webauthn.rs`) : défis aléatoires à usage unique gardés 5
  minutes en mémoire, rpId = l'hôte de `SITE_URL`, origine, type, drapeaux de présence et de
  vérification de l'utilisateur, compteur de signatures et identifiant d'utilisateur
  vérifiés ; signatures ES256, RS256 et EdDSA vérifiées avec les crates RustCrypto ;
  attestation `none`. Côté navigateur, un petit script sans étape de build
  (`assets/auth.js`).
- **Double authentification** par application (TOTP, RFC 6238 : SHA-1, 6 chiffres, 30
  secondes, un pas de décalage, chaque code une seule fois), activée avec un code QR dessiné
  sur le serveur ou la clé par groupes de 4 ; secret chiffré avec une clé dérivée
  d'`APP_KEY`. 10 codes de secours (60 bits, gardés en SHA-256, chacun une fois) montrés une
  seule fois. La connexion par mot de passe passe alors par une seconde étape liée à un
  cookie signé de 5 minutes ; les mauvais codes sont limités comme les mots de passe.
- **Sessions** : une ligne par connexion (navigateur et système en clair, début, dernière
  visite, méthode, adresse tronquée à son réseau) ; « Déconnecter » une session,
  « Déconnecter partout ailleurs » ; un nouveau mot de passe ferme toutes les autres.
- **Mots de passe** : 10 à 256 caractères, pas un des plus fréquents
  ([`assets/common-passwords.txt`](assets/common-passwords.txt) en plus de la liste de
  securite), sans le nom public ni l'adresse e-mail ; le changer demande l'actuel ; champs
  avec les bons `autocomplete`, bouton afficher/masquer ; une connexion refusée ne dit
  jamais si l'adresse a un compte.
- **Activité de sécurité récente** : les 20 derniers événements du compte.
- En production : définir `SITE_URL` (les clés d'accès sont liées à son hôte). Changer
  `APP_KEY` déconnecte tout le monde et rend illisibles les secrets TOTP (les comptes
  concernés entrent alors par clé d'accès ou code de secours). Les défis WebAuthn et les
  compteurs d'essais sont en mémoire : le registre tourne en un seul processus.

**Variables d'environnement** : `NUAGE_URL` (le serveur Nuage DB ; sans elle, tout est en
mémoire), `NUAGE_TOKEN` (un jeton lecture-écriture de l'application Nuage `rythme-paquets`),
`R2_BUCKET`, `R2_ENDPOINT`, `R2_ACCESS_KEY_ID` et `R2_SECRET_ACCESS_KEY` (le bucket R2 du
registre pour les archives, `rythme-paquets`, et les clés d'un jeton R2 « Object Read & Write »
limité à ce bucket ; sans elles, les archives vont dans Nuage Files), `APP_KEY` (le secret des sessions et des secrets TOTP, 32 octets ou plus),
`SITE_URL` (l'adresse publique, et le rpId des clés d'accès : à définir en production), `PORT` (3000 sinon), et `BEHIND_PROXY` : `1` quand le registre est
derrière un proxy (qui s'occupe en général du HTTPS). Il croit alors `X-Forwarded-Proto` et
`X-Forwarded-Host`, pour l'adresse publique quand `SITE_URL` n'est pas définie, et la dernière
adresse de `X-Forwarded-For`, que le proxy ajoute, pour les limites par visiteur et la liste des sessions. Ne la définissez jamais quand les visiteurs
joignent le registre directement : ils pourraient écrire eux-mêmes ces en-têtes.

**Développement** : `cargo run` (en mémoire, http://localhost:3000), `cargo test`,
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`.

**Sur un serveur** : le registre est un seul programme, qui écoute sur `PORT` ; depuis ce
dossier, `cargo run --release`. Créez d'abord l'application Nuage `rythme-paquets` et le jeton
R2 du bucket, puis définissez `NUAGE_URL`, `NUAGE_TOKEN`, les quatre `R2_*`, `APP_KEY` et
`SITE_URL`, et `BEHIND_PROXY=1` derrière un proxy. Un projet l'utilise avec
`registry = "https://..."` dans son `rythme.toml`, ou la variable `RYTHME_REGISTRY`.
