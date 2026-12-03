# Rythme packages: the registry

The package registry of [Rythme](https://maxlestage.github.io/Rythme/): publish, search and
download Rythme packages. A [Paquets](https://github.com/maxlestage/Paquets) app, in Rust only;
its data lives in Nuage DB (SQL tables for the metadata) and its archives in its own bucket on
Cloudflare R2 (`rythme-paquets`, its own keys; Nuage Files when it has none).

- **Pages** in French and English (`/fr/…`, `/en/…`; `/` follows the browser's language):
  home with the search, the page of each package (description, versions, `rythme add NAME`,
  its `README.md` rendered from Markdown), how to publish, sign up, log in, the account
  with its API tokens. Server-rendered, no script, mobile first.
- **JSON API v1** under `/api/v1/packages`.
- **Security**: Paquets' shield (WAF, CSRF by Fetch Metadata, security headers, bot blocker,
  rate limits) with the registry's limits; passwords hashed with Argon2id; signed session
  cookies; tokens kept only as SHA-256; archives parsed in memory, never extracted, never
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
`/{lang}/signup`, `/{lang}/login`, `/{lang}/logout` (POST), `/{lang}/account`,
`/{lang}/account/tokens` (POST), `/{lang}/account/tokens/{id}/revoke` (POST), with `{lang}`
`fr` or `en`.

Rate limits (per address): 20 requests a second (bursts of 100) everywhere, 10 a second on
`/api/`, 30 a minute for `PUT`/`POST` on `/api/v1/packages`, 20 a minute for the forms
(sign up, log in, tokens); 5 failed logins per account and address, then 15 minutes.

## Environment variables

| Variable | Meaning |
|---|---|
| `NUAGE_URL` | the Nuage DB server (`https://…`). Without it, everything is kept in memory (development, tests). |
| `NUAGE_TOKEN` | a read-and-write token of the Nuage application `paquets-rythme`. |
| `R2_BUCKET`, `R2_ENDPOINT` | the registry's own bucket for the archives: `rythme-paquets`, `https://<account id>.r2.cloudflarestorage.com`. Without the four `R2_*`, the archives go to Nuage Files (the Nuage server must then keep files, `NUAGE_FILES_S3_*`). |
| `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` | the keys of an R2 API token with **Object Read & Write** on that bucket only (Cloudflare → R2 → Manage API tokens). They never leave the server: clients get links signed for ten minutes. |
| `APP_KEY` | the secret that signs sessions, 32 bytes or more (`openssl rand -base64 48`). Without it, a random one: sessions end at each restart. |
| `SITE_URL` | the public address, for absolute links (optional: taken from each request). |
| `PORT` | the port (Heroku sets it), 3000 otherwise. |
| `REPOS_TOKEN` | build only, optional: a GitHub token if some git dependencies are private. |

## The tables in Nuage DB

Created at startup (`CREATE TABLE IF NOT EXISTS`, `src/store/nuage.rs`):

| Table | Columns |
|---|---|
| `users` | `id SERIAL PRIMARY KEY`, `email TEXT UNIQUE`, `name TEXT UNIQUE`, `password_hash TEXT` (Argon2id), `session_version INTEGER`, `created_at BIGINT` |
| `api_tokens` | `id TEXT PRIMARY KEY` (the public part of the token), `user_id BIGINT`, `name TEXT`, `hash TEXT` (SHA-256 of the token), `created_at BIGINT`, `last_used_at BIGINT` |
| `packages` | `name TEXT PRIMARY KEY`, `description`, `license`, `repository`, `keywords` (JSON), `authors` (JSON), `latest`, `created_at`, `updated_at` |
| `package_owners` | `id TEXT PRIMARY KEY` (`name:user_id`), `package TEXT`, `user_id BIGINT`, `added_at BIGINT` |
| `versions` | `id TEXT PRIMARY KEY` (`name@version` without build metadata: a version is published once), `package`, `version`, `checksum`, `size`, `published_at`, `published_by`, `yanked INTEGER`, `archive` (the file in Nuage Files), `manifest` (`rythme.toml`), `readme` |

Indexes: `api_tokens (user_id)`, `packages (updated_at)`, `package_owners (package)`,
`versions (package)`. Times are Unix seconds.

The archives are named `packages/{name}/{name}-{version}-{16 hex of the checksum}.tar.gz`.
In the registry's bucket, it uploads them itself with a link it signs (AWS Signature Version 4)
and serves them by a `307` to a download link signed for ten minutes. Without a bucket, they are
Nuage Files: uploaded with the signed link of `POST /v1/files/<name>` (the token of Nuage is
never sent to the bucket), served by a `307` to the signed link of `GET /v1/files/<name>?link`.
An upload that loses a race to the same version is deleted.

## Development

```sh
cargo run                                   # http://localhost:3000, in memory
cargo test                                  # API, pages, refusals, against the memory store
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

`tests/nuage.rs` runs the same journey against a real Nuage DB server when
`RYTHME_REGISTRY_TEST_NUAGE_URL` and `RYTHME_REGISTRY_TEST_NUAGE_TOKEN` are set (a throwaway
application: it writes to it); otherwise it does nothing.

| File | Role |
|---|---|
| `src/server.rs` | the app: shield, rate limits, routes, the store from the environment |
| `src/api.rs` | the JSON API and the rules of publishing |
| `src/archive.rs` | the checks of a `.tar.gz` and of its `rythme.toml` |
| `src/accounts.rs` | Argon2id, sessions, API tokens |
| `src/pages.rs`, `src/i18n.rs`, `assets/` | the pages, French and English, their styles |
| `src/markdown.rs` | README rendering without raw HTML |
| `src/store/` | the `Store` trait, `NuageStore`, `MemoryStore` |

## Deploy on Heroku

Like the website of Rythme: the `heroku-26` stack and the `emk/rust` buildpack
([`app.json`](app.json), [`RustConfig`](RustConfig), [`heroku-build.sh`](heroku-build.sh),
[`Procfile`](Procfile)). Create the Nuage application first
(`nuage apps create paquets-rythme "Rythme packages"`) and the R2 API token of the bucket,
then set `NUAGE_URL`, `NUAGE_TOKEN`, the four `R2_*` and `APP_KEY` in the Config Vars of the
Heroku app.

---

## Français

Le registre des paquets de [Rythme](https://maxlestage.github.io/Rythme/) : publier, chercher
et télécharger des paquets Rythme. Une application [Paquets](https://github.com/maxlestage/Paquets),
en Rust uniquement ; ses données sont dans Nuage DB (des tables SQL pour les métadonnées,
Nuage Files pour les archives).

- **Pages** en français et en anglais (`/fr/…`, `/en/…` ; `/` suit la langue du navigateur) :
  accueil avec la recherche, page de chaque paquet (description, versions, `rythme add NOM`,
  son `README.md` rendu depuis le Markdown), comment publier, inscription, connexion, compte
  avec ses jetons d'API.
- **API JSON v1** sous `/api/v1/packages` (voir le tableau des points d'accès plus haut).
- **Sécurité** : le bouclier de Paquets (WAF, CSRF, en-têtes, limites de débit), mots de passe
  en Argon2id, sessions signées, jetons gardés seulement en SHA-256, archives lues en mémoire,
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

**Variables d'environnement** : `NUAGE_URL` (le serveur Nuage DB ; sans elle, tout est en
mémoire), `NUAGE_TOKEN` (un jeton lecture-écriture de l'application Nuage `paquets-rythme`,
), `R2_BUCKET`, `R2_ENDPOINT`, `R2_ACCESS_KEY_ID` et `R2_SECRET_ACCESS_KEY` (le bucket R2 du
registre pour les archives, `rythme-paquets`, et les clés d'un jeton R2 « Object Read & Write »
limité à ce bucket ; sans elles, les archives vont dans Nuage Files), `APP_KEY` (le secret des sessions, 32 octets ou plus),
`SITE_URL` (facultative), `PORT`, et `REPOS_TOKEN` au build seulement, si des dépendances git
sont privées.

**Développement** : `cargo run` (en mémoire, http://localhost:3000), `cargo test`,
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`.

**Heroku** : comme le site de Rythme, pile `heroku-26` et buildpack `emk/rust` (`app.json`,
`RustConfig`, `heroku-build.sh`, `Procfile`). Créez d'abord l'application Nuage
`paquets-rythme` et le jeton R2 du bucket, puis renseignez `NUAGE_URL`, `NUAGE_TOKEN`, les
quatre `R2_*` et `APP_KEY` dans les Config Vars.
