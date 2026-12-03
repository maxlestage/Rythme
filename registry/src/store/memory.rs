//! Everything in memory: the tests, and `cargo run` without `NUAGE_URL`. Emptied when
//! the server stops.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::{
    AccountSecurity, Archive, Fut, MAX_EVENTS, Owner, Package, Passkey, Release, SecurityEvent, Session, Store, StoreError, Texts, Token,
    User, counter_ok, matches, release_key,
};

#[derive(Default)]
struct Data {
    packages: BTreeMap<String, Package>,
    /// Package name → owners' ids, in the order they were added.
    owners: BTreeMap<String, Vec<i64>>,
    /// `release_key` → the version and its archive.
    releases: BTreeMap<String, (Release, Texts, Vec<u8>)>,
    users: BTreeMap<i64, User>,
    tokens: BTreeMap<String, Token>,
    sessions: BTreeMap<String, Session>,
    passkeys: BTreeMap<String, Passkey>,
    security: BTreeMap<i64, AccountSecurity>,
    /// `(user id, SHA-256 of the code)`.
    recovery: Vec<(i64, String)>,
    events: Vec<SecurityEvent>,
    next_user: i64,
}

/// The in-memory store.
#[derive(Default)]
pub struct MemoryStore {
    data: Mutex<Data>,
}

impl MemoryStore {
    pub fn new() -> Self {
        MemoryStore::default()
    }

    fn data(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A future that is already done: the memory never waits.
fn ready<'a, T: Send + 'a>(value: Result<T, StoreError>) -> Fut<'a, T> {
    Box::pin(std::future::ready(value))
}

impl Store for MemoryStore {
    fn describe(&self) -> String {
        "in memory (emptied when the server stops; set NUAGE_URL and NUAGE_TOKEN to keep the data)".into()
    }

    fn prepare(&self) -> Fut<'_, ()> {
        ready(Ok(()))
    }

    fn search<'a>(&'a self, words: &'a [String], limit: usize) -> Fut<'a, Vec<Package>> {
        let data = self.data();
        let mut found: Vec<Package> = data.packages.values().filter(|p| matches(p, words)).cloned().collect();
        found.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.name.cmp(&b.name)));
        found.truncate(limit);
        ready(Ok(found))
    }

    fn package<'a>(&'a self, name: &'a str) -> Fut<'a, Option<Package>> {
        ready(Ok(self.data().packages.get(name).cloned()))
    }

    fn create_package<'a>(&'a self, package: &'a Package, owner: i64) -> Fut<'a, bool> {
        let mut data = self.data();
        if data.packages.contains_key(&package.name) {
            return ready(Ok(false));
        }
        data.packages.insert(package.name.clone(), package.clone());
        data.owners.insert(package.name.clone(), vec![owner]);
        ready(Ok(true))
    }

    fn update_package<'a>(&'a self, package: &'a Package) -> Fut<'a, ()> {
        let mut data = self.data();
        if let Some(slot) = data.packages.get_mut(&package.name) {
            *slot = package.clone();
        }
        ready(Ok(()))
    }

    fn owners<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Owner>> {
        let data = self.data();
        let owners = data
            .owners
            .get(name)
            .into_iter()
            .flatten()
            .map(|id| Owner { user_id: *id, name: data.users.get(id).map(|u| u.name.clone()).unwrap_or_default() })
            .collect();
        ready(Ok(owners))
    }

    fn releases<'a>(&'a self, name: &'a str) -> Fut<'a, Vec<Release>> {
        let data = self.data();
        let releases = data.releases.values().filter(|(r, _, _)| r.package == name).map(|(r, _, _)| r.clone()).collect();
        ready(Ok(releases))
    }

    fn add_release<'a>(&'a self, release: &'a Release, texts: &'a Texts, archive: &'a [u8]) -> Fut<'a, ()> {
        let mut data = self.data();
        let key = release_key(&release.package, &release.version);
        if data.releases.contains_key(&key) {
            return ready(Err(StoreError::Conflict(format!("{key} is already there"))));
        }
        data.releases.insert(key, (release.clone(), texts.clone(), archive.to_vec()));
        ready(Ok(()))
    }

    fn set_yanked<'a>(&'a self, name: &'a str, version: &'a str, yanked: bool) -> Fut<'a, bool> {
        let mut data = self.data();
        let found = match data.releases.get_mut(&release_key(name, version)) {
            Some((release, _, _)) if release.version == version => {
                release.yanked = yanked;
                true
            }
            _ => false,
        };
        ready(Ok(found))
    }

    fn archive<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Archive>> {
        let data = self.data();
        let archive = data
            .releases
            .get(&release_key(name, version))
            .filter(|(r, _, _)| r.version == version)
            .map(|(_, _, bytes)| Archive::Bytes(bytes.clone()));
        ready(Ok(archive))
    }

    fn texts<'a>(&'a self, name: &'a str, version: &'a str) -> Fut<'a, Option<Texts>> {
        let data = self.data();
        let texts =
            data.releases.get(&release_key(name, version)).filter(|(r, _, _)| r.version == version).map(|(_, texts, _)| texts.clone());
        ready(Ok(texts))
    }

    fn create_user<'a>(&'a self, user: &'a User) -> Fut<'a, User> {
        let mut data = self.data();
        if data.users.values().any(|u| u.email == user.email || u.name == user.name) {
            return ready(Err(StoreError::Conflict("users: email or name".into())));
        }
        data.next_user += 1;
        let mut user = user.clone();
        user.id = data.next_user;
        data.users.insert(user.id, user.clone());
        ready(Ok(user))
    }

    fn user<'a>(&'a self, id: i64) -> Fut<'a, Option<User>> {
        ready(Ok(self.data().users.get(&id).cloned()))
    }

    fn user_by_email<'a>(&'a self, email: &'a str) -> Fut<'a, Option<User>> {
        let data = self.data();
        ready(Ok(data.users.values().find(|u| u.email == email).cloned()))
    }

    fn user_by_name<'a>(&'a self, name: &'a str) -> Fut<'a, Option<User>> {
        let data = self.data();
        ready(Ok(data.users.values().find(|u| u.name == name).cloned()))
    }

    fn create_token<'a>(&'a self, token: &'a Token) -> Fut<'a, ()> {
        let mut data = self.data();
        if data.tokens.contains_key(&token.id) {
            return ready(Err(StoreError::Conflict("api_tokens: id".into())));
        }
        data.tokens.insert(token.id.clone(), token.clone());
        ready(Ok(()))
    }

    fn token<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Token>> {
        ready(Ok(self.data().tokens.get(id).cloned()))
    }

    fn tokens<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Token>> {
        let data = self.data();
        let mut tokens: Vec<Token> = data.tokens.values().filter(|t| t.user_id == user_id).cloned().collect();
        tokens.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(a.id.cmp(&b.id)));
        ready(Ok(tokens))
    }

    fn delete_token<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let mut data = self.data();
        let mine = data.tokens.get(id).is_some_and(|t| t.user_id == user_id);
        if mine {
            data.tokens.remove(id);
        }
        ready(Ok(mine))
    }

    fn touch_token<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()> {
        if let Some(token) = self.data().tokens.get_mut(id) {
            token.last_used_at = Some(when);
        }
        ready(Ok(()))
    }

    fn set_password<'a>(&'a self, user_id: i64, hash: &'a str, session_version: i64) -> Fut<'a, ()> {
        if let Some(user) = self.data().users.get_mut(&user_id) {
            user.password_hash = hash.to_owned();
            user.session_version = session_version;
        }
        ready(Ok(()))
    }

    fn create_session<'a>(&'a self, session: &'a Session) -> Fut<'a, ()> {
        let mut data = self.data();
        if data.sessions.contains_key(&session.id) {
            return ready(Err(StoreError::Conflict("sessions: id".into())));
        }
        data.sessions.insert(session.id.clone(), session.clone());
        ready(Ok(()))
    }

    fn session<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Session>> {
        ready(Ok(self.data().sessions.get(id).cloned()))
    }

    fn sessions<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Session>> {
        let data = self.data();
        let mut sessions: Vec<Session> = data.sessions.values().filter(|s| s.user_id == user_id).cloned().collect();
        sessions.sort_by(|a, b| b.last_seen_at.cmp(&a.last_seen_at).then(a.id.cmp(&b.id)));
        ready(Ok(sessions))
    }

    fn touch_session<'a>(&'a self, id: &'a str, when: i64) -> Fut<'a, ()> {
        if let Some(session) = self.data().sessions.get_mut(id) {
            session.last_seen_at = when;
        }
        ready(Ok(()))
    }

    fn delete_session<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let mut data = self.data();
        let mine = data.sessions.get(id).is_some_and(|s| s.user_id == user_id);
        if mine {
            data.sessions.remove(id);
        }
        ready(Ok(mine))
    }

    fn delete_sessions<'a>(&'a self, user_id: i64, keep: Option<&'a str>) -> Fut<'a, usize> {
        let mut data = self.data();
        let before = data.sessions.len();
        data.sessions.retain(|id, s| s.user_id != user_id || Some(id.as_str()) == keep);
        ready(Ok(before - data.sessions.len()))
    }

    fn create_passkey<'a>(&'a self, passkey: &'a Passkey) -> Fut<'a, ()> {
        let mut data = self.data();
        if data.passkeys.contains_key(&passkey.id) {
            return ready(Err(StoreError::Conflict("passkeys: id".into())));
        }
        data.passkeys.insert(passkey.id.clone(), passkey.clone());
        ready(Ok(()))
    }

    fn passkey<'a>(&'a self, id: &'a str) -> Fut<'a, Option<Passkey>> {
        ready(Ok(self.data().passkeys.get(id).cloned()))
    }

    fn passkeys<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<Passkey>> {
        let data = self.data();
        let mut passkeys: Vec<Passkey> = data.passkeys.values().filter(|p| p.user_id == user_id).cloned().collect();
        passkeys.sort_by(|a, b| a.created_at.cmp(&b.created_at).then(a.id.cmp(&b.id)));
        ready(Ok(passkeys))
    }

    fn delete_passkey<'a>(&'a self, user_id: i64, id: &'a str) -> Fut<'a, bool> {
        let mut data = self.data();
        let mine = data.passkeys.get(id).is_some_and(|p| p.user_id == user_id);
        if mine {
            data.passkeys.remove(id);
        }
        ready(Ok(mine))
    }

    fn use_passkey<'a>(&'a self, id: &'a str, sign_count: i64, when: i64) -> Fut<'a, bool> {
        let mut data = self.data();
        let used = match data.passkeys.get_mut(id) {
            Some(passkey) if counter_ok(passkey.sign_count, sign_count) => {
                passkey.sign_count = sign_count;
                passkey.last_used_at = Some(when);
                true
            }
            _ => false,
        };
        ready(Ok(used))
    }

    fn security<'a>(&'a self, user_id: i64) -> Fut<'a, Option<AccountSecurity>> {
        ready(Ok(self.data().security.get(&user_id).cloned()))
    }

    fn put_security<'a>(&'a self, security: &'a AccountSecurity) -> Fut<'a, ()> {
        self.data().security.insert(security.user_id, security.clone());
        ready(Ok(()))
    }

    fn use_totp_step<'a>(&'a self, user_id: i64, step: i64) -> Fut<'a, bool> {
        let mut data = self.data();
        let used = match data.security.get_mut(&user_id) {
            Some(security) if security.totp_last_step.is_none_or(|last| last < step) => {
                security.totp_last_step = Some(step);
                true
            }
            _ => false,
        };
        ready(Ok(used))
    }

    fn set_recovery_codes<'a>(&'a self, user_id: i64, hashes: &'a [String]) -> Fut<'a, ()> {
        let mut data = self.data();
        data.recovery.retain(|(user, _)| *user != user_id);
        data.recovery.extend(hashes.iter().map(|h| (user_id, h.clone())));
        ready(Ok(()))
    }

    fn use_recovery_code<'a>(&'a self, user_id: i64, hash: &'a str) -> Fut<'a, bool> {
        let mut data = self.data();
        let found = data.recovery.iter().position(|(user, h)| *user == user_id && h == hash);
        if let Some(at) = found {
            data.recovery.remove(at);
        }
        ready(Ok(found.is_some()))
    }

    fn recovery_codes_left<'a>(&'a self, user_id: i64) -> Fut<'a, usize> {
        ready(Ok(self.data().recovery.iter().filter(|(user, _)| *user == user_id).count()))
    }

    fn add_event<'a>(&'a self, event: &'a SecurityEvent) -> Fut<'a, ()> {
        let mut data = self.data();
        data.events.push(event.clone());
        let mut mine: Vec<(i64, String)> =
            data.events.iter().filter(|e| e.user_id == event.user_id).map(|e| (e.at, e.id.clone())).collect();
        if mine.len() > MAX_EVENTS {
            mine.sort_by(|a, b| b.cmp(a));
            let old: Vec<String> = mine.split_off(MAX_EVENTS).into_iter().map(|(_, id)| id).collect();
            data.events.retain(|e| !old.contains(&e.id));
        }
        ready(Ok(()))
    }

    fn events<'a>(&'a self, user_id: i64) -> Fut<'a, Vec<SecurityEvent>> {
        let data = self.data();
        let mut events: Vec<SecurityEvent> = data.events.iter().filter(|e| e.user_id == user_id).cloned().collect();
        events.sort_by(|a, b| b.at.cmp(&a.at).then(b.id.cmp(&a.id)));
        events.truncate(MAX_EVENTS);
        ready(Ok(events))
    }
}
