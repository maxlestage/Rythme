//! The package registry of Rythme: a Paquets app that publishes, searches and serves
//! Rythme packages, with its data in Nuage DB.
//!
//! - `store`: where the data lives (Nuage DB, or memory);
//! - `archive`: the checks of an uploaded `.tar.gz`;
//! - `accounts`: passwords, sessions, second factors and API tokens;
//! - `webauthn`: passkeys, checked on the server;
//! - `api`: the JSON API, `/api/v1/…`;
//! - `pages`: the pages, in French and English, and `account` those of accounts;
//! - `pwa`: the installable app (manifest, icons, service worker) and the share images;
//! - `server`: the application, its shield and its routes.

pub mod account;
pub mod accounts;
pub mod api;
pub mod archive;
pub mod i18n;
pub mod markdown;
pub mod pages;
pub mod pwa;
pub mod server;
pub mod store;
pub mod time;
pub mod webauthn;
