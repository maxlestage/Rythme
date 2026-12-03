//! The pages of accounts, in French and English: sign up (with a password or a passkey),
//! log in (with a passkey, or a password and, when it is on, a code of an authenticator
//! app or a recovery code), and the account page: passkeys, two-factor authentication,
//! the password, the sessions, the recent security activity and the API tokens.
//!
//! Everything works without JavaScript but passkeys, which need the browser's WebAuthn:
//! `/auth.js` calls `navigator.credentials` and talks to the JSON endpoints here
//! (`…/passkey/options`, then the answer of the authenticator). Messages never say
//! whether an e-mail address has an account, except where sign-up must.

use paquets::prelude::*;
use paquets::vitesse::Cookie;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::accounts::{self, PENDING_COOKIE, SESSION_COOKIE};
use crate::i18n::Lang;
use crate::pages::{frame, lang_of, layout, not_found, p_text, respond, unavailable};
use crate::server::{Registry, client_ip, registry, secure};
use crate::store::{AccountSecurity, Passkey, SecurityEvent, Session, StoreError, Token, User};
use crate::time;
use crate::webauthn::{self, Ceremony, Expected};

/// The most tokens an account may hold.
const MAX_TOKENS: usize = 20;
/// The most passkeys an account may hold.
const MAX_PASSKEYS: usize = 20;
/// A session is noted as seen again at most this often (seconds).
const SEEN_EVERY: i64 = 5 * 60;

// ----- who is there ------------------------------------------------------------------------

/// The account of a request and its session.
pub struct Current {
    pub user: User,
    pub session: Session,
}

/// The account of the session cookie, if the cookie is valid, its session still there
/// and young enough, and the password unchanged since.
pub async fn current(req: &Request) -> Option<Current> {
    let reg = registry(req);
    let claim = reg.accounts.session_claim(req.cookie(SESSION_COOKIE)?)?;
    let session = reg.store.session(&claim.session_id).await.ok()??;
    let now = time::now();
    if !accounts::session_matches(&claim, &session, now) {
        return None;
    }
    let user = reg.store.user(claim.user_id).await.ok()??;
    if user.session_version != claim.version {
        return None;
    }
    if now - session.last_seen_at >= SEEN_EVERY {
        let _ = reg.store.touch_session(&session.id, now).await;
    }
    Some(Current { user, session })
}

/// The account of the session cookie.
pub async fn current_user(req: &Request) -> Option<User> {
    current(req).await.map(|c| c.user)
}

/// The device and the (truncated) address of a request.
fn origin_of(req: &Request) -> (String, String) {
    (accounts::device_of(req.header("user-agent").unwrap_or("")), accounts::truncated_ip(client_ip(req)))
}

/// Starts a session of `user` (stored, then given as a cookie); sessions older than
/// their lifetime go at the same time.
async fn start_session(req: &Request, user: &User, method: &str) -> Result<Cookie, StoreError> {
    let reg = registry(req);
    let now = time::now();
    let ttl = i64::try_from(accounts::SESSION_TTL.as_secs()).unwrap_or(i64::MAX);
    for old in reg.store.sessions(user.id).await? {
        if now - old.created_at > ttl {
            reg.store.delete_session(user.id, &old.id).await?;
        }
    }
    let (device, ip) = origin_of(req);
    let (session, secret) = accounts::new_session(user.id, device, ip, method, now);
    reg.store.create_session(&session).await?;
    Ok(reg.accounts.session_cookie(user, &session, &secret, secure(req)))
}

/// Notes a security event of `user_id`: a failure is written in the logs, never shown.
async fn record(req: &Request, user_id: i64, kind: &str, detail: &str) {
    let (device, ip) = origin_of(req);
    let event =
        SecurityEvent { id: accounts::event_id(), user_id, kind: kind.to_owned(), detail: detail.to_owned(), at: time::now(), device, ip };
    if let Err(e) = registry(req).store.add_event(&event).await {
        eprintln!("rythme-registry: security event not saved: {e}");
    }
}

/// The security settings of an account; a new user handle for its passkeys when it has
/// none yet.
async fn security_of(reg: &Registry, user_id: i64) -> Result<AccountSecurity, StoreError> {
    if let Some(security) = reg.store.security(user_id).await? {
        return Ok(security);
    }
    let security = AccountSecurity { user_id, webauthn_handle: webauthn::random_b64(32), ..AccountSecurity::default() };
    reg.store.put_security(&security).await?;
    Ok(security)
}

// ----- small pieces of pages ---------------------------------------------------------------

#[derive(Deserialize, Default)]
#[serde(default)]
struct Fields {
    name: String,
    email: String,
    password: String,
    password_confirmation: String,
    current_password: String,
    next: String,
    code: String,
    recovery_code: String,
    setup: String,
}

/// A local page to go back to, never another site.
fn safe_next(next: &str, lang: Lang) -> String {
    // Browsers drop tabs and new lines from addresses: `/\t/evil.example` would become
    // `//evil.example`, another site.
    let local = next.starts_with('/') && !next.starts_with("//") && !next.contains('\\') && !next.chars().any(char::is_control);
    if local { next.to_owned() } else { format!("/{}/account", lang.code()) }
}

fn see_other(location: String) -> Response {
    Response::new().status(303).header("location", location)
}

fn to_login(lang: Lang) -> Response {
    see_other(format!("/{0}/login?next=/{0}/account", lang.code()))
}

fn to_account(lang: Lang, notice: &str) -> Response {
    see_other(format!("/{}/account?notice={notice}", lang.code()))
}

/// A field of a form, its label above it.
fn field(label_text: &str, name: &'static str, kind: &'static str, value: &str, autocomplete: &'static str) -> Element {
    let mut control =
        input().attr("type", kind).attr("name", name).attr("id", name).attr("required", "").attr("autocomplete", autocomplete);
    if kind == "email" {
        control = control.attr("spellcheck", "false").attr("autocapitalize", "off");
    }
    label().class("field").attr("for", name).child(span().text(label_text.to_owned())).child(control.attr("value", value.to_owned()))
}

/// A password field, with a button that shows what is typed (with `/auth.js`) and an
/// optional hint, tied to it for screen readers.
fn password_field(lang: Lang, label_text: &str, name: &'static str, autocomplete: &'static str, hint: Option<&str>) -> Element {
    let new = autocomplete == "new-password";
    let mut control = input()
        .attr("type", "password")
        .attr("name", name)
        .attr("id", name)
        .attr("required", "")
        .attr("autocomplete", autocomplete)
        .attr("maxlength", accounts::MAX_PASSWORD.to_string())
        .attr("spellcheck", "false")
        .attr("autocapitalize", "off");
    if new {
        control = control.attr("minlength", accounts::MIN_PASSWORD.to_string());
    }
    let hint_id = format!("{name}-hint");
    if hint.is_some() {
        control = control.attr("aria-describedby", hint_id.clone());
    }
    let mut out = div().class("field").child(label().attr("for", name).text(label_text.to_owned())).child(
        div().class("secret").child(control).child(
            // Shown by the script; without it, the field stays a plain password field.
            button()
                .class("secret__show")
                .attr("type", "button")
                .attr("hidden", "")
                .attr("data-reveal", name)
                .attr("aria-controls", name)
                .attr("aria-pressed", "false")
                .attr("data-show", lang.t("Show", "Afficher"))
                .attr("data-hide", lang.t("Hide", "Masquer"))
                .attr("aria-label", lang.t("Show the password", "Afficher le mot de passe"))
                .text(lang.t("Show", "Afficher")),
        ),
    );
    if let Some(hint) = hint {
        out = out.child(p().class("hint").id(hint_id).text(hint.to_owned()));
    }
    out
}

fn code_field(lang: Lang) -> Element {
    label()
        .class("field")
        .attr("for", "code")
        .child(span().text(lang.t("6-digit code of your authenticator app", "Code à 6 chiffres de votre application d'authentification")))
        .child(
            input()
                .class("code")
                .attr("type", "text")
                .attr("name", "code")
                .attr("id", "code")
                .attr("inputmode", "numeric")
                .attr("autocomplete", "one-time-code")
                .attr("pattern", "[0-9 ]{6,7}")
                .attr("maxlength", "7")
                .attr("spellcheck", "false")
                .attr("placeholder", "123456"),
        )
}

fn alert(message: &str) -> Element {
    p().class("alert").attr("role", "alert").text(message.to_owned())
}

fn notice(message: &str) -> Element {
    p().class("notice").attr("role", "status").text(message.to_owned())
}

fn submit(text: &str) -> Element {
    button().class("btn btn--primary").attr("type", "submit").text(text.to_owned())
}

fn post_form(action: String) -> Element {
    form().attr("method", "post").attr("action", action)
}

fn auth_page(req: &Request, lang: Lang, path: &str, title: &str, content: Vec<Element>, status: u16) -> Response {
    let main = html::main()
        .class("wrap narrow")
        .child(section().class("panel auth").child(h1().text(title.to_owned())).children(content))
        // The messages of the script, in the language of the page.
        .attr("data-msg-failed", lang.t("The passkey could not be used. Try again.", "La clé d'accès n'a pas pu servir. Réessayez."))
        .attr("data-msg-cancelled", lang.t("Cancelled: nothing was changed.", "Annulé : rien n'a été changé."))
        .attr("data-msg-wait", lang.t("Waiting for your passkey…", "En attente de votre clé d'accès…"));
    let mut f = frame(req, lang, path, format!("{title} · {}", lang.t("Rythme packages", "Paquets Rythme")), String::new());
    f.private = true;
    f.status = status;
    f.script = true;
    respond(layout(f, main), true)
}

/// A JSON answer of the passkey endpoints, never kept by a cache.
fn json_answer(status: u16, value: Value) -> Response {
    Response::new().status(status).header("cache-control", "no-store").json(value)
}

fn json_error(status: u16, message: &str) -> Response {
    json_answer(status, json!({ "error": message }))
}

fn json_unavailable(lang: Lang, e: StoreError) -> Response {
    eprintln!("rythme-registry: {e}");
    json_error(
        503,
        lang.t("The registry is not available: try again in a moment.", "Le registre n'est pas disponible : réessayez dans un moment."),
    )
}

fn too_many(lang: Lang, wait: std::time::Duration) -> String {
    let minutes = wait.as_secs().div_ceil(60).max(1);
    match lang {
        Lang::En => format!("Too many attempts: try again in {minutes} minute(s)."),
        Lang::Fr => format!("Trop d'essais : réessayez dans {minutes} minute(s)."),
    }
}

/// What the passkey endpoints of a page need: where to ask for options and where to send
/// the answer.
fn passkey_button(kind: &str, options: String, verify: String, text: &str) -> Element {
    button()
        .class("btn btn--passkey")
        .attr("type", "button")
        .attr("hidden", "")
        .attr(format!("data-passkey-{kind}"), "")
        .attr("data-options", options)
        .attr("data-verify", verify)
        .child(span().class("btn__icon").attr("aria-hidden", "true").html(PASSKEY_ICON))
        .child(span().text(text.to_owned()))
}

/// A key with a person: the usual sign of passkeys.
const PASSKEY_ICON: &str = r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="7" r="4"/><path d="M2 21v-1a6 6 0 0 1 9.5-4.9"/><circle cx="18" cy="13" r="2.5"/><path d="M18 15.5V21l1.5-1.5L18 18"/></svg>"#;

/// Where the script writes how a passkey ceremony goes.
fn passkey_status() -> Element {
    p().class("passkey-status").attr("data-passkey-status", "").attr("role", "status").attr("aria-live", "polite").attr("hidden", "")
}

// ----- log in ------------------------------------------------------------------------------

fn login_view(req: &Request, lang: Lang, fields: &Fields, error: Option<&str>, status: u16) -> Response {
    let code = lang.code();
    let mut content = Vec::new();
    if let Some(e) = error {
        content.push(alert(e));
    }
    content.push(
        div()
            .class("passkey-login")
            .child(passkey_button(
                "login",
                format!("/{code}/login/passkey/options"),
                format!("/{code}/login/passkey"),
                lang.t("Log in with a passkey", "Se connecter avec une clé d'accès"),
            ))
            .child(passkey_status())
            .child(
                p().class("or")
                    .attr("data-passkey-only", "")
                    .attr("hidden", "")
                    .child(span().text(lang.t("or with your password", "ou avec votre mot de passe"))),
            ),
    );
    content.push(
        post_form(format!("/{code}/login"))
            .class("form")
            .child(
                label().class("field").attr("for", "email").child(span().text(lang.t("E-mail", "Adresse e-mail"))).child(
                    input()
                        .attr("type", "email")
                        .attr("name", "email")
                        .attr("id", "email")
                        .attr("required", "")
                        .attr("value", fields.email.clone())
                        .attr("spellcheck", "false")
                        .attr("autocapitalize", "off")
                        // Passkeys are offered in the autofill of this field.
                        .attr("autocomplete", "username webauthn"),
                ),
            )
            .child(password_field(lang, lang.t("Password", "Mot de passe"), "password", "current-password", None))
            .child(input().attr("type", "hidden").attr("name", "next").attr("value", fields.next.clone()))
            .child(submit(lang.t("Log in", "Se connecter"))),
    );
    content.push(
        p().class("note")
            .child(a().href(format!("/{code}/signup")).text(lang.t("No account yet? Create one", "Pas encore de compte ? Créez-en un"))),
    );
    auth_page(req, lang, "/login", lang.t("Log in", "Connexion"), content, status)
}

/// `GET /{lang}/login`.
pub async fn login_page(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let fields = Fields { next: req.query("next").unwrap_or_default().into_owned(), ..Fields::default() };
    login_view(&req, lang, &fields, None, 200)
}

/// `POST /{lang}/login`: the password, then the second factor when it is on.
pub async fn login(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let email = fields.email.trim().to_lowercase();
    let key = paquets::auth::LoginThrottle::key(&email, client_ip(&req));
    if let Err(wait) = reg.accounts.throttle.check(&key) {
        return login_view(&req, lang, &fields, Some(&too_many(lang, wait)), 429).header("retry-after", wait.as_secs().max(1).to_string());
    }
    let user = match reg.store.user_by_email(&email).await {
        Ok(u) => u,
        Err(e) => return unavailable(&req, e),
    };
    let valid = reg.accounts.verify(&fields.password, user.as_ref().map(|u| u.password_hash.clone())).await;
    let Some(user) = user.filter(|_| valid) else {
        reg.accounts.throttle.hit(&key);
        // The same words whether the address has an account or not.
        let message = lang.t(
            "This e-mail address and this password do not match an account.",
            "Cette adresse e-mail et ce mot de passe ne correspondent à aucun compte.",
        );
        return login_view(&req, lang, &fields, Some(message), 422);
    };
    reg.accounts.throttle.clear(&key);
    let security = match reg.store.security(user.id).await {
        Ok(s) => s,
        Err(e) => return unavailable(&req, e),
    };
    let next = safe_next(&fields.next, lang);
    if security.is_some_and(|s| s.totp_secret.is_some()) {
        let to = format!("/{}/login/code?next={}", lang.code(), query_value(&next));
        return see_other(to).cookie(reg.accounts.pending_cookie(&user, secure(&req)));
    }
    match start_session(&req, &user, "password").await {
        Ok(cookie) => {
            record(&req, user.id, "login", "password").await;
            see_other(next).cookie(cookie)
        }
        Err(e) => unavailable(&req, e),
    }
}

/// A value for a query string: `%`-encoded but the characters of local paths.
fn query_value(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn code_view(req: &Request, lang: Lang, next: &str, error: Option<&str>, status: u16) -> Response {
    let code = lang.code();
    let mut content = vec![p().class("lead").text(lang.t(
        "Your account has two-factor authentication: enter the code your authenticator app shows now.",
        "Votre compte a la double authentification : entrez le code que montre maintenant votre application d'authentification.",
    ))];
    if let Some(e) = error {
        content.push(alert(e));
    }
    let hidden_next = || input().attr("type", "hidden").attr("name", "next").attr("value", next.to_owned());
    content.push(
        post_form(format!("/{code}/login/code"))
            .class("form")
            .child(code_field(lang).attr("autofocus", ""))
            .child(hidden_next())
            .child(submit(lang.t("Continue", "Continuer"))),
    );
    content.push(
        details().class("more").child(summary().text(lang.t("Use a recovery code instead", "Utiliser plutôt un code de secours"))).child(
            post_form(format!("/{code}/login/code"))
                .class("form")
                .child(p_text(
                    "note",
                    lang.t(
                        "One of the 10 codes saved when two-factor authentication was turned on. Each code works once.",
                        "Un des 10 codes gardés quand la double authentification a été activée. Chaque code ne sert qu'une fois.",
                    ),
                ))
                .child(
                    label()
                        .class("field")
                        .attr("for", "recovery_code")
                        .child(span().text(lang.t("Recovery code", "Code de secours")))
                        .child(
                            input()
                                .attr("type", "text")
                                .attr("name", "recovery_code")
                                .attr("id", "recovery_code")
                                .attr("required", "")
                                .attr("autocomplete", "off")
                                .attr("spellcheck", "false")
                                .attr("autocapitalize", "off")
                                .attr("maxlength", "20")
                                .attr("placeholder", "xxxx-xxxx-xxxx"),
                        ),
                )
                .child(hidden_next())
                .child(submit(lang.t("Use this recovery code", "Utiliser ce code de secours"))),
        ),
    );
    content
        .push(p().class("note").child(a().href(format!("/{code}/login")).text(lang.t("Back to the login page", "Retour à la connexion"))));
    auth_page(req, lang, "/login", lang.t("Two-factor authentication", "Double authentification"), content, status)
}

/// The account waiting for its second factor, if the cookie of that step is valid.
async fn pending_user(req: &Request) -> Result<Option<User>, StoreError> {
    let reg = registry(req);
    let Some((id, version)) = req.cookie(PENDING_COOKIE).and_then(|c| reg.accounts.pending_claim(c)) else {
        return Ok(None);
    };
    Ok(reg.store.user(id).await?.filter(|u| u.session_version == version))
}

/// `GET /{lang}/login/code`.
pub async fn code_page(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let next = safe_next(&req.query("next").unwrap_or_default(), lang);
    match pending_user(&req).await {
        Ok(Some(_)) => code_view(&req, lang, &next, None, 200),
        Ok(None) => see_other(format!("/{}/login?next={}", lang.code(), query_value(&next))),
        Err(e) => unavailable(&req, e),
    }
}

/// Checks a second factor of `user`: a TOTP code (each once) or a recovery code (each
/// once). `Some(method)` when it is right.
async fn second_factor(reg: &Registry, user: &User, code: &str, recovery: &str) -> Result<Option<&'static str>, StoreError> {
    let Some(sealed) = reg.store.security(user.id).await?.and_then(|s| s.totp_secret) else {
        return Ok(None);
    };
    if !code.trim().is_empty() {
        let Some(totp) = reg.accounts.open_totp(user.id, &sealed) else {
            eprintln!("rythme-registry: the TOTP secret of account {} does not open (was APP_KEY changed?)", user.id);
            return Ok(None);
        };
        return Ok(match accounts::totp_step(&totp, code, time::now()) {
            Some(step) if reg.store.use_totp_step(user.id, step).await? => Some("totp"),
            _ => None,
        });
    }
    if accounts::is_recovery_code(recovery) && reg.store.use_recovery_code(user.id, &accounts::hash_recovery_code(recovery)).await? {
        return Ok(Some("recovery"));
    }
    Ok(None)
}

/// The key of the throttle of second-factor codes.
fn code_key(req: &Request, user_id: i64) -> String {
    paquets::auth::LoginThrottle::key(&format!("second-factor:{user_id}"), client_ip(req))
}

/// `POST /{lang}/login/code`.
pub async fn login_code(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let next = safe_next(&fields.next, lang);
    let user = match pending_user(&req).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            let message = lang.t("This step took too long: log in again.", "Cette étape a pris trop de temps : connectez-vous à nouveau.");
            let fields = Fields { next, ..Fields::default() };
            return login_view(&req, lang, &fields, Some(message), 422);
        }
        Err(e) => return unavailable(&req, e),
    };
    let key = code_key(&req, user.id);
    if let Err(wait) = reg.accounts.throttle.check(&key) {
        return code_view(&req, lang, &next, Some(&too_many(lang, wait)), 429).header("retry-after", wait.as_secs().max(1).to_string());
    }
    let method = match second_factor(reg, &user, &fields.code, &fields.recovery_code).await {
        Ok(Some(method)) => method,
        Ok(None) => {
            reg.accounts.throttle.hit(&key);
            let message = lang.t(
                "This code is not right, or it was already used. Codes change every 30 seconds.",
                "Ce code n'est pas le bon, ou il a déjà servi. Les codes changent toutes les 30 secondes.",
            );
            return code_view(&req, lang, &next, Some(message), 422);
        }
        Err(e) => return unavailable(&req, e),
    };
    reg.accounts.throttle.clear(&key);
    let method = format!("password+{method}");
    match start_session(&req, &user, &method).await {
        Ok(cookie) => {
            record(&req, user.id, "login", &method).await;
            if method == "password+recovery" {
                record(&req, user.id, "recovery_code_used", "").await;
            }
            see_other(next).cookie(cookie).cookie(accounts::removal(PENDING_COOKIE, secure(&req)))
        }
        Err(e) => unavailable(&req, e),
    }
}

// ----- passkeys: logging in ------------------------------------------------------------------

/// What `/auth.js` sends back from `navigator.credentials`: the fields of a
/// `PublicKeyCredential`, binary ones in base64url.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Credential {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    response: CredentialResponse,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct CredentialResponse {
    #[serde(rename = "clientDataJSON")]
    client_data_json: String,
    authenticator_data: String,
    signature: String,
    user_handle: Option<String>,
    attestation_object: String,
    transports: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PasskeyForm {
    credential: Credential,
    name: String,
    email: String,
    next: String,
}

/// The origin and the rpId the ceremonies must match.
fn relying_party(req: &Request) -> (String, String) {
    let origin = registry(req).origin(req);
    let rp_id = webauthn::rp_id(&origin);
    (origin, rp_id)
}

/// `POST /{lang}/login/passkey/options`: a challenge for any passkey of the site.
pub async fn passkey_login_options(req: Request) -> Response {
    let Some(_) = lang_of(&req) else {
        return not_found(&req);
    };
    let (_, rp_id) = relying_party(&req);
    let challenge = registry(&req).accounts.challenges.issue(Ceremony::Login);
    json_answer(
        200,
        json!({
            "challenge": challenge,
            "rpId": rp_id,
            "timeout": webauthn::CHALLENGE_TTL.as_millis() as u64,
            "userVerification": "required",
        }),
    )
}

/// The binary parts of a credential.
struct Decoded {
    client_data: Vec<u8>,
    /// The authenticator data (logging in) or the attestation object (registering).
    data: Vec<u8>,
    signature: Vec<u8>,
    id: Vec<u8>,
}

/// The parts of a credential, decoded; `None` when one is not base64url.
fn decoded(credential: &Credential) -> Option<Decoded> {
    let r = &credential.response;
    let client_data = webauthn::unb64(&r.client_data_json)?;
    let data =
        if r.attestation_object.is_empty() { webauthn::unb64(&r.authenticator_data)? } else { webauthn::unb64(&r.attestation_object)? };
    let signature = if r.signature.is_empty() { Vec::new() } else { webauthn::unb64(&r.signature)? };
    let id = webauthn::unb64(&credential.id)?;
    (credential.kind == "public-key" && !id.is_empty()).then_some(Decoded { client_data, data, signature, id })
}

/// `POST /{lang}/login/passkey`: the assertion of a passkey; a session when it is right.
pub async fn passkey_login(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let failed = lang.t("This passkey could not be used to log in.", "Cette clé d'accès n'a pas permis de se connecter.");
    let form: PasskeyForm = match req.json().await {
        Ok(form) => form,
        Err(_) => return json_error(400, failed),
    };
    let Some(Decoded { client_data, data: auth_data, signature, id: raw_id }) = decoded(&form.credential) else {
        return json_error(400, failed);
    };
    // The challenge goes, whatever happens next: it serves once.
    let challenge = webauthn::challenge_of(&client_data).unwrap_or_default();
    if reg.accounts.challenges.take(&challenge) != Some(Ceremony::Login) {
        return json_error(400, lang.t("This request has expired: try again.", "Cette demande a expiré : réessayez."));
    }
    let id = webauthn::b64(&raw_id);
    let passkey = match reg.store.passkey(&id).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            // The browser may then forget it (Signal API).
            let message = lang.t(
                "This passkey is not known here (any more): it may belong to a deleted passkey.",
                "Cette clé d'accès n'est pas (ou plus) connue ici : elle a peut-être été supprimée.",
            );
            return json_answer(401, json!({ "error": message, "unknownCredential": id }));
        }
        Err(e) => return json_unavailable(lang, e),
    };
    let security = match reg.store.security(passkey.user_id).await {
        Ok(Some(s)) => s,
        Ok(None) => return json_error(401, failed),
        Err(e) => return json_unavailable(lang, e),
    };
    // Discoverable credentials carry the user handle: it must be the account's.
    let handle = form.credential.response.user_handle.as_deref().and_then(webauthn::unb64).map(|h| webauthn::b64(&h));
    if handle.as_deref() != Some(security.webauthn_handle.as_str()) {
        return json_error(401, failed);
    }
    let (origin, rp_id) = relying_party(&req);
    let Some(public_key) = webauthn::unb64(&passkey.public_key) else {
        return json_error(401, failed);
    };
    let expected = Expected { challenge: &challenge, origin: &origin, rp_id: &rp_id };
    let assertion = match webauthn::verify_assertion(&client_data, &auth_data, &signature, &public_key, passkey.sign_count, &expected) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("rythme-registry: passkey refused: {e}");
            return json_error(401, failed);
        }
    };
    match reg.store.use_passkey(&passkey.id, i64::from(assertion.sign_count), time::now()).await {
        Ok(true) => {}
        Ok(false) => {
            eprintln!("rythme-registry: passkey refused: {}", webauthn::Error::Counter);
            return json_error(401, failed);
        }
        Err(e) => return json_unavailable(lang, e),
    }
    let user = match reg.store.user(passkey.user_id).await {
        Ok(Some(u)) => u,
        Ok(None) => return json_error(401, failed),
        Err(e) => return json_unavailable(lang, e),
    };
    match start_session(&req, &user, "passkey").await {
        Ok(cookie) => {
            record(&req, user.id, "login", &format!("passkey:{}", passkey.name)).await;
            json_answer(200, json!({ "redirect": safe_next(&form.next, lang) })).cookie(cookie)
        }
        Err(e) => json_unavailable(lang, e),
    }
}

// ----- passkeys: registering ----------------------------------------------------------------

/// The options of `navigator.credentials.create()` for this account.
fn creation_options(req: &Request, challenge: &str, handle: &str, email: &str, name: &str, exclude: &[Passkey]) -> Value {
    let (_, rp_id) = relying_party(req);
    let lang = lang_of(req).unwrap_or(Lang::Fr);
    json!({
        "challenge": challenge,
        "rp": { "id": rp_id, "name": lang.t("Rythme packages", "Paquets Rythme") },
        "user": { "id": handle, "name": email, "displayName": name },
        "pubKeyCredParams": webauthn::ALGORITHMS.iter().map(|alg| json!({ "type": "public-key", "alg": alg })).collect::<Vec<_>>(),
        "timeout": webauthn::CHALLENGE_TTL.as_millis() as u64,
        "attestation": "none",
        "authenticatorSelection": { "residentKey": "required", "requireResidentKey": true, "userVerification": "required" },
        "excludeCredentials": exclude.iter().map(|p| {
            let transports: Vec<&str> = p.transports.split(',').filter(|t| !t.is_empty()).collect();
            json!({ "type": "public-key", "id": p.id, "transports": transports })
        }).collect::<Vec<_>>(),
        "hints": ["client-device"],
    })
}

/// The name of a new passkey: the one typed, else the device it is made on.
fn passkey_name(req: &Request, typed: &str, lang: Lang) -> String {
    let typed: String = typed.trim().chars().filter(|c| !c.is_control()).take(64).collect();
    if typed.is_empty() { accounts::device_text(&origin_of(req).0, lang) } else { typed }
}

/// Checks the answer of `navigator.credentials.create()` against `challenge`.
fn new_passkey(req: &Request, form: &PasskeyForm, challenge: &str, user_id: i64, lang: Lang) -> Result<Passkey, webauthn::Error> {
    let Decoded { client_data, data: attestation, id: raw_id, .. } = decoded(&form.credential).ok_or(webauthn::Error::Encoding)?;
    let (origin, rp_id) = relying_party(req);
    let expected = Expected { challenge, origin: &origin, rp_id: &rp_id };
    let credential = webauthn::verify_registration(&client_data, &attestation, &expected)?;
    if credential.id != raw_id {
        return Err(webauthn::Error::Credential);
    }
    let known = ["usb", "nfc", "ble", "smart-card", "hybrid", "internal"];
    let transports: Vec<&str> = form.credential.response.transports.iter().map(String::as_str).filter(|t| known.contains(t)).collect();
    Ok(Passkey {
        id: webauthn::b64(&credential.id),
        user_id,
        name: passkey_name(req, &form.name, lang),
        public_key: webauthn::b64(&credential.public_key),
        algorithm: credential.algorithm,
        sign_count: i64::from(credential.sign_count),
        transports: transports.join(","),
        backed_up: credential.backed_up,
        created_at: time::now(),
        last_used_at: None,
    })
}

/// `POST /{lang}/account/passkeys/options`: a challenge to add a passkey to this account.
pub async fn passkey_register_options(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return json_error(401, lang.t("Log in first.", "Connectez-vous d'abord."));
    };
    let reg = registry(&req);
    let (security, passkeys) = match (security_of(reg, user.id).await, reg.store.passkeys(user.id).await) {
        (Ok(s), Ok(p)) => (s, p),
        (Err(e), _) | (_, Err(e)) => return json_unavailable(lang, e),
    };
    if passkeys.len() >= MAX_PASSKEYS {
        return json_error(422, lang.t("20 passkeys at most: remove one first.", "20 clés d'accès au plus : supprimez-en une d'abord."));
    }
    let challenge = reg.accounts.challenges.issue(Ceremony::Register { user_id: user.id });
    json_answer(200, creation_options(&req, &challenge, &security.webauthn_handle, &user.email, &user.name, &passkeys))
}

/// `POST /{lang}/account/passkeys`: the new passkey of this account.
pub async fn passkey_register(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return json_error(401, lang.t("Log in first.", "Connectez-vous d'abord."));
    };
    let reg = registry(&req);
    let failed = lang.t("This passkey could not be added.", "Cette clé d'accès n'a pas pu être ajoutée.");
    let Ok(form) = req.json::<PasskeyForm>().await else {
        return json_error(400, failed);
    };
    let challenge = decoded(&form.credential).and_then(|d| webauthn::challenge_of(&d.client_data)).unwrap_or_default();
    if reg.accounts.challenges.take(&challenge) != Some(Ceremony::Register { user_id: user.id }) {
        return json_error(400, lang.t("This request has expired: try again.", "Cette demande a expiré : réessayez."));
    }
    let passkey = match new_passkey(&req, &form, &challenge, user.id, lang) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rythme-registry: passkey refused: {e}");
            return json_error(422, failed);
        }
    };
    match reg.store.create_passkey(&passkey).await {
        Ok(()) => {}
        Err(StoreError::Conflict(_)) => {
            return json_error(409, lang.t("This passkey is already registered.", "Cette clé d'accès est déjà enregistrée."));
        }
        Err(e) => return json_unavailable(lang, e),
    }
    record(&req, user.id, "passkey_added", &passkey.name).await;
    json_answer(200, json!({ "redirect": format!("/{}/account?notice=passkey_added#passkeys", lang.code()) }))
}

/// `POST /{lang}/account/passkeys/{id}/delete`.
pub async fn passkey_delete(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let id = req.param("id").unwrap_or("").to_owned();
    let passkeys = match reg.store.passkeys(user.id).await {
        Ok(p) => p,
        Err(e) => return unavailable(&req, e),
    };
    let Some(passkey) = passkeys.iter().find(|p| p.id == id) else {
        return to_account(lang, "nothing");
    };
    // Never the last way in.
    if user.password_hash.is_empty() && passkeys.len() == 1 {
        return to_account(lang, "last_passkey");
    }
    match reg.store.delete_passkey(user.id, &id).await {
        Ok(_) => {
            record(&req, user.id, "passkey_removed", &passkey.name).await;
            to_account(lang, "passkey_removed")
        }
        Err(e) => unavailable(&req, e),
    }
}

// ----- sign up -------------------------------------------------------------------------------

fn signup_view(req: &Request, lang: Lang, fields: &Fields, errors: &[String], status: u16) -> Response {
    let code = lang.code();
    let mut content: Vec<Element> = errors.iter().map(|e| alert(e)).collect();
    content.push(
        post_form(format!("/{code}/signup"))
            .class("form")
            .attr("data-signup", "")
            .child(field(
                lang.t("Public name (owner of your packages)", "Nom public (propriétaire de vos paquets)"),
                "name",
                "text",
                &fields.name,
                "nickname",
            ))
            .child(p_text("hint", lang.t("2 to 39 of a-z, 0-9, - and _.", "2 à 39 caractères parmi a-z, 0-9, - et _.")))
            .child(field(lang.t("E-mail (never shown)", "Adresse e-mail (jamais montrée)"), "email", "email", &fields.email, "username"))
            .child(
                div()
                    .class("passkey-signup")
                    .attr("data-passkey-only", "")
                    .attr("hidden", "")
                    .child(passkey_button(
                        "signup",
                        format!("/{code}/signup/passkey/options"),
                        format!("/{code}/signup/passkey"),
                        lang.t("Create my account with a passkey", "Créer mon compte avec une clé d'accès"),
                    ))
                    .child(p_text(
                        "hint",
                        lang.t(
                            "Recommended: no password to remember or to leak, your device unlocks it (fingerprint, face, PIN).",
                            "Recommandé : aucun mot de passe à retenir ni à se faire voler, votre appareil la déverrouille (empreinte, visage, code).",
                        ),
                    ))
                    .child(passkey_status())
                    .child(p().class("or").child(span().text(lang.t("or with a password", "ou avec un mot de passe")))),
            )
            .child(password_field(
                lang,
                lang.t("Password", "Mot de passe"),
                "password",
                "new-password",
                Some(lang.t(
                    "10 characters or more. A few words you will remember make a good password.",
                    "10 caractères ou plus. Quelques mots dont vous vous souviendrez font un bon mot de passe.",
                )),
            ))
            .child(password_field(lang, lang.t("The password again", "Le mot de passe à nouveau"), "password_confirmation", "new-password", None))
            .child(submit(lang.t("Create my account", "Créer mon compte"))),
    );
    content
        .push(p().class("note").child(a().href(format!("/{code}/login")).text(lang.t("I already have an account", "J'ai déjà un compte"))));
    auth_page(req, lang, "/signup", lang.t("Create an account", "Créer un compte"), content, status)
}

/// `GET /{lang}/signup`.
pub async fn signup_page(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    signup_view(&req, lang, &Fields::default(), &[], 200)
}

/// The problems of a name and an address for a new account (taken ones included), and
/// the address cleaned.
async fn check_new_account(reg: &Registry, lang: Lang, name: &str, email: &str) -> Result<(Vec<String>, Option<String>), StoreError> {
    let email = accounts::clean_email(email);
    let mut errors = Vec::new();
    if !accounts::is_user_name(name) {
        errors.push(
            lang.t(
                "The public name: 2 to 39 of a-z, 0-9, - and _, starting with a letter or a digit.",
                "Le nom public : 2 à 39 caractères parmi a-z, 0-9, - et _, commençant par une lettre ou un chiffre.",
            )
            .to_owned(),
        );
    }
    let Some(address) = &email else {
        errors.push(lang.t("This is not an e-mail address.", "Ce n'est pas une adresse e-mail.").to_owned());
        return Ok((errors, None));
    };
    if errors.is_empty() {
        if reg.store.user_by_email(address).await?.is_some() {
            errors.push(lang.t("This e-mail address already has an account.", "Cette adresse e-mail a déjà un compte.").to_owned());
        }
        if reg.store.user_by_name(name).await?.is_some() {
            errors.push(lang.t("This public name is taken.", "Ce nom public est déjà pris.").to_owned());
        }
    }
    Ok((errors, email))
}

fn taken(lang: Lang) -> String {
    lang.t(
        "This e-mail address already has an account, or this public name is taken.",
        "Cette adresse e-mail a déjà un compte, ou ce nom public est déjà pris.",
    )
    .to_owned()
}

/// `POST /{lang}/signup`.
pub async fn signup(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let name = fields.name.trim().to_owned();
    let (mut errors, email) = match check_new_account(reg, lang, &name, &fields.email).await {
        Ok(found) => found,
        Err(e) => return unavailable(&req, e),
    };
    let problems = accounts::password_problems(&fields.password, &name, email.as_deref().unwrap_or(&fields.email), lang);
    if !problems.is_empty() {
        errors.extend(problems);
    } else if fields.password != fields.password_confirmation {
        errors.push(lang.t("The two passwords are different.", "Les deux mots de passe sont différents.").to_owned());
    }
    let Some(email) = email.filter(|_| errors.is_empty()) else {
        return signup_view(&req, lang, &fields, &errors, 422);
    };
    let hash = match reg.accounts.hash(&fields.password).await {
        Ok(h) => h,
        Err(_) => {
            let e = lang.t("This password cannot be used.", "Ce mot de passe ne peut pas servir.");
            return signup_view(&req, lang, &fields, &[e.to_owned()], 422);
        }
    };
    let user = User { id: 0, email, name, password_hash: hash, session_version: 0, created_at: time::now() };
    let user = match reg.store.create_user(&user).await {
        Ok(u) => u,
        Err(StoreError::Conflict(_)) => return signup_view(&req, lang, &fields, &[taken(lang)], 422),
        Err(e) => return unavailable(&req, e),
    };
    match start_session(&req, &user, "signup").await {
        Ok(cookie) => {
            record(&req, user.id, "signup", "password").await;
            to_account(lang, "welcome").cookie(cookie)
        }
        Err(e) => unavailable(&req, e),
    }
}

/// `POST /{lang}/signup/passkey/options`: the name and the address of the new account,
/// checked; a challenge to create its passkey.
pub async fn passkey_signup_options(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let form: PasskeyForm = req.json().await.unwrap_or_default();
    let name = form.name.trim().to_owned();
    let (errors, email) = match check_new_account(reg, lang, &name, &form.email).await {
        Ok(found) => found,
        Err(e) => return json_unavailable(lang, e),
    };
    let Some(email) = email.filter(|_| errors.is_empty()) else {
        return json_error(422, &errors.join(" "));
    };
    let handle = webauthn::random_b64(32);
    let challenge = reg.accounts.challenges.issue(Ceremony::Signup { name: name.clone(), email: email.clone(), handle: handle.clone() });
    json_answer(200, creation_options(&req, &challenge, &handle, &email, &name, &[]))
}

/// `POST /{lang}/signup/passkey`: a new account whose only key is this passkey.
pub async fn passkey_signup(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let reg = registry(&req);
    let failed = lang.t("The account could not be created with this passkey.", "Le compte n'a pas pu être créé avec cette clé d'accès.");
    let Ok(form) = req.json::<PasskeyForm>().await else {
        return json_error(400, failed);
    };
    let challenge = decoded(&form.credential).and_then(|d| webauthn::challenge_of(&d.client_data)).unwrap_or_default();
    let Some(Ceremony::Signup { name, email, handle }) = reg.accounts.challenges.take(&challenge) else {
        return json_error(400, lang.t("This request has expired: try again.", "Cette demande a expiré : réessayez."));
    };
    let mut passkey = match new_passkey(&req, &form, &challenge, 0, lang) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("rythme-registry: passkey refused: {e}");
            return json_error(422, failed);
        }
    };
    match reg.store.passkey(&passkey.id).await {
        Ok(None) => {}
        Ok(Some(_)) => return json_error(409, lang.t("This passkey is already registered.", "Cette clé d'accès est déjà enregistrée.")),
        Err(e) => return json_unavailable(lang, e),
    }
    let user = User { id: 0, email, name, password_hash: String::new(), session_version: 0, created_at: time::now() };
    let user = match reg.store.create_user(&user).await {
        Ok(u) => u,
        Err(StoreError::Conflict(_)) => return json_error(422, &taken(lang)),
        Err(e) => return json_unavailable(lang, e),
    };
    passkey.user_id = user.id;
    let security = AccountSecurity { user_id: user.id, webauthn_handle: handle, ..AccountSecurity::default() };
    if let Err(e) = reg.store.put_security(&security).await {
        return json_unavailable(lang, e);
    }
    if let Err(e) = reg.store.create_passkey(&passkey).await {
        return json_unavailable(lang, e);
    }
    match start_session(&req, &user, "signup").await {
        Ok(cookie) => {
            record(&req, user.id, "signup", "passkey").await;
            record(&req, user.id, "passkey_added", &passkey.name).await;
            json_answer(200, json!({ "redirect": format!("/{}/account?notice=welcome", lang.code()) })).cookie(cookie)
        }
        Err(e) => json_unavailable(lang, e),
    }
}

/// `POST /{lang}/logout`: this session ends, in the store and in the browser.
pub async fn logout(req: Request) -> Response {
    let lang = lang_of(&req).unwrap_or(Lang::Fr);
    if let Some(Current { user, session }) = current(&req).await
        && let Err(e) = registry(&req).store.delete_session(user.id, &session.id).await
    {
        eprintln!("rythme-registry: {e}");
    }
    see_other(crate::server::home_path(lang)).cookie(accounts::removal(SESSION_COOKIE, secure(&req)))
}

// ----- the account page ------------------------------------------------------------------------

/// Everything the account page shows.
struct AccountData {
    user: User,
    session: Session,
    security: Option<AccountSecurity>,
    passkeys: Vec<Passkey>,
    recovery_left: usize,
    sessions: Vec<Session>,
    events: Vec<SecurityEvent>,
    tokens: Vec<Token>,
}

async fn load(reg: &Registry, current: Current) -> Result<AccountData, StoreError> {
    let id = current.user.id;
    Ok(AccountData {
        security: reg.store.security(id).await?,
        passkeys: reg.store.passkeys(id).await?,
        recovery_left: reg.store.recovery_codes_left(id).await?,
        sessions: reg.store.sessions(id).await?,
        events: reg.store.events(id).await?,
        tokens: reg.store.tokens(id).await?,
        user: current.user,
        session: current.session,
    })
}

/// What the account page says after an action.
#[derive(Default)]
struct Extra<'a> {
    notice: Option<String>,
    /// A refusal: the page answers 422 (429 when `throttled`).
    error: Option<String>,
    throttled: bool,
    /// A warning after a redirection: the page itself is fine.
    warning: Option<String>,
    new_token: Option<&'a str>,
}

/// The message of `?notice=`: a fixed list, never the text of the address.
fn notice_text(key: &str, lang: Lang) -> Option<(&'static str, bool)> {
    Some(match key {
        "welcome" => (lang.t("Welcome! Your account is ready.", "Bienvenue ! Votre compte est prêt."), true),
        "passkey_added" => {
            (lang.t("Passkey added: you can log in with it now.", "Clé d'accès ajoutée : vous pouvez vous connecter avec elle."), true)
        }
        "passkey_removed" => (lang.t("Passkey removed.", "Clé d'accès supprimée."), true),
        "last_passkey" => (
            lang.t(
                "This is the only way into your account: set a password or add another passkey first.",
                "C'est le seul moyen d'entrer dans votre compte : définissez un mot de passe ou ajoutez une autre clé d'accès d'abord.",
            ),
            false,
        ),
        "totp_disabled" => (lang.t("Two-factor authentication is off.", "La double authentification est désactivée."), true),
        "password" => (
            lang.t(
                "Password changed. Every other session was logged out.",
                "Mot de passe changé. Toutes les autres sessions ont été déconnectées.",
            ),
            true,
        ),
        "session" => (lang.t("That session is logged out.", "Cette session est déconnectée."), true),
        "sessions" => (lang.t("Every other session is logged out.", "Toutes les autres sessions sont déconnectées."), true),
        _ => return None,
    })
}

fn section_head(id: &str, title: &str, badge: Option<(&str, bool)>) -> Element {
    let mut heading = h2().id(id.to_owned()).text(title.to_owned());
    if let Some((text, good)) = badge {
        heading = heading.child(span().class(if good { "state state--on" } else { "state state--off" }).text(text.to_owned()));
    }
    heading
}

/// When something happened, to the minute (UTC).
fn when(secs: i64) -> Element {
    time().attr("datetime", time::rfc3339(secs)).text(time::minute(secs))
}

fn passkeys_section(lang: Lang, d: &AccountData) -> Vec<Element> {
    let code = lang.code();
    let mut out = vec![
        section_head(
            "passkeys",
            lang.t("Passkeys", "Clés d'accès"),
            Some(if d.passkeys.is_empty() { (lang.t("none yet", "aucune"), false) } else { (lang.t("on", "activées"), true) }),
        ),
        p_text(
            "note",
            lang.t(
                "The recommended way in: your device (fingerprint, face, PIN or a security key) proves it is you, and nothing can be phished or leaked. Passkeys are kept by your device or your password manager.",
                "Le moyen recommandé pour entrer : votre appareil (empreinte, visage, code ou clé de sécurité) prouve que c'est vous, et rien ne peut être volé par hameçonnage ou par une fuite. Les clés d'accès sont gardées par votre appareil ou votre gestionnaire de mots de passe.",
            ),
        ),
    ];
    if !d.passkeys.is_empty() {
        out.push(ul().class("tokens").children(d.passkeys.iter().map(|p| {
            let used = match p.last_used_at {
                Some(t) => format!("{} {}", lang.t("last used", "dernier usage le"), time::day(t)),
                None => lang.t("never used", "jamais utilisée").to_owned(),
            };
            let mut row = li().class("token").child(strong().text(p.name.clone()));
            if p.backed_up {
                row = row.child(span().class("chip").text(lang.t("synced", "synchronisée")));
            }
            row.child(span().class("token__meta").text(format!("{} {} · {used}", lang.t("added", "ajoutée le"), time::day(p.created_at))))
                .child(
                    post_form(format!("/{code}/account/passkeys/{}/delete", p.id)).child(
                        button()
                            .class("btn btn--sm btn--stop")
                            .attr("type", "submit")
                            .attr("aria-label", format!("{} {}", lang.t("Remove", "Supprimer"), p.name))
                            .text(lang.t("Remove", "Supprimer")),
                    ),
                )
        })));
    }
    out.push(
        form()
            .class("form form--inline")
            .attr("data-passkey-register", "")
            .attr("data-options", format!("/{code}/account/passkeys/options"))
            .attr("data-verify", format!("/{code}/account/passkeys"))
            .child(
                label()
                    .class("field")
                    .attr("for", "passkey-name")
                    .child(span().text(lang.t("Name of the new passkey (optional)", "Nom de la nouvelle clé d'accès (facultatif)")))
                    .child(
                        input()
                            .attr("type", "text")
                            .attr("id", "passkey-name")
                            .attr("name", "name")
                            .attr("maxlength", "64")
                            .attr("autocomplete", "off")
                            .attr("placeholder", lang.t("laptop, phone, security key…", "portable, téléphone, clé de sécurité…")),
                    ),
            )
            .child(
                button()
                    .class("btn btn--primary btn--passkey")
                    .attr("type", "submit")
                    .attr("data-passkey-only", "")
                    .attr("hidden", "")
                    .child(span().class("btn__icon").attr("aria-hidden", "true").html(PASSKEY_ICON))
                    .child(span().text(lang.t("Add a passkey", "Ajouter une clé d'accès"))),
            )
            .child(passkey_status())
            .child(p().class("note").attr("data-passkey-missing", "").text(lang.t(
                "Adding a passkey needs a browser with passkeys and JavaScript.",
                "Ajouter une clé d'accès demande un navigateur qui gère les clés d'accès, et JavaScript.",
            ))),
    );
    out
}

fn two_factor_section(lang: Lang, d: &AccountData) -> Vec<Element> {
    let code = lang.code();
    let on = d.security.as_ref().is_some_and(|s| s.totp_secret.is_some());
    let mut out = vec![section_head(
        "two-factor",
        lang.t("Two-factor authentication", "Double authentification"),
        Some(if on { (lang.t("on", "activée"), true) } else { (lang.t("off", "désactivée"), false) }),
    )];
    if !on {
        out.push(p_text(
            "note",
            lang.t(
                "With a password, also ask for a code of an authenticator app (1Password, Bitwarden, Google Authenticator, Aegis…). Logging in with a passkey needs no code: a passkey is two factors already.",
                "Avec un mot de passe, demander aussi un code d'une application d'authentification (1Password, Bitwarden, Google Authenticator, Aegis…). La connexion par clé d'accès n'en demande pas : une clé d'accès vaut déjà deux facteurs.",
            ),
        ));
        out.push(
            post_form(format!("/{code}/account/2fa/setup"))
                .child(submit(lang.t("Turn on two-factor authentication", "Activer la double authentification"))),
        );
        return out;
    }
    let since = d.security.as_ref().and_then(|s| s.totp_enabled_at).map(time::day).unwrap_or_default();
    out.push(p().class("note").text(match lang {
        Lang::En => format!(
            "On since {since}: logging in with your password also asks for a code of your authenticator app. {} recovery code(s) left.",
            d.recovery_left
        ),
        Lang::Fr => format!(
            "Activée depuis le {since} : la connexion par mot de passe demande aussi un code de votre application d'authentification. {} code(s) de secours restant(s).",
            d.recovery_left
        ),
    }));
    if d.recovery_left <= 3 {
        out.push(alert(lang.t(
            "Few recovery codes are left: make new ones below.",
            "Il reste peu de codes de secours : créez-en de nouveaux ci-dessous.",
        )));
    }
    let code_form = |action: &str, text: &str, danger: bool| {
        post_form(format!("/{code}/account/2fa/{action}"))
            .class("form form--inline form--row")
            .child(code_field(lang).attr("required", ""))
            .child(button().class(if danger { "btn btn--stop" } else { "btn" }).attr("type", "submit").text(text.to_owned()))
    };
    out.push(
        details()
            .class("more")
            .child(summary().text(lang.t("New recovery codes", "Nouveaux codes de secours")))
            .child(p_text(
                "note",
                lang.t(
                    "Makes 10 new codes; the old ones stop working. A current code of your app confirms it is you.",
                    "Crée 10 nouveaux codes ; les anciens ne servent plus. Un code actuel de votre application confirme que c'est vous.",
                ),
            ))
            .child(code_form("recovery", lang.t("Make new codes", "Créer de nouveaux codes"), false)),
    );
    out.push(
        details()
            .class("more")
            .child(summary().text(lang.t("Turn off two-factor authentication", "Désactiver la double authentification")))
            .child(p_text(
                "note",
                lang.t(
                    "A current code of your app (or a recovery code) confirms it is you.",
                    "Un code actuel de votre application (ou un code de secours) confirme que c'est vous.",
                ),
            ))
            .child(
                post_form(format!("/{code}/account/2fa/disable"))
                    .class("form form--inline form--row")
                    .child(
                        label().class("field").attr("for", "disable-code").child(span().text(lang.t("Code", "Code"))).child(
                            input()
                                .attr("type", "text")
                                .attr("name", "code")
                                .attr("id", "disable-code")
                                .attr("required", "")
                                .attr("autocomplete", "one-time-code")
                                .attr("spellcheck", "false")
                                .attr("maxlength", "20"),
                        ),
                    )
                    .child(button().class("btn btn--stop").attr("type", "submit").text(lang.t("Turn off", "Désactiver"))),
            ),
    );
    out
}

fn password_section(lang: Lang, d: &AccountData) -> Vec<Element> {
    let code = lang.code();
    let has = !d.user.password_hash.is_empty();
    let mut form = post_form(format!("/{code}/account/password")).class("form form--inline");
    // The address, for password managers: they save the new password for it.
    form = form.child(
        input()
            .attr("type", "email")
            .attr("name", "email")
            .attr("value", d.user.email.clone())
            .attr("autocomplete", "username")
            .attr("hidden", "")
            .attr("readonly", ""),
    );
    if has {
        form = form.child(password_field(
            lang,
            lang.t("Current password", "Mot de passe actuel"),
            "current_password",
            "current-password",
            None,
        ));
    }
    form = form
        .child(password_field(
            lang,
            lang.t("New password", "Nouveau mot de passe"),
            "password",
            "new-password",
            Some(lang.t("10 characters or more, not one of the most frequent ones.", "10 caractères ou plus, pas un des plus fréquents.")),
        ))
        .child(password_field(
            lang,
            lang.t("The new password again", "Le nouveau mot de passe à nouveau"),
            "password_confirmation",
            "new-password",
            None,
        ))
        .child(submit(if has {
            lang.t("Change the password", "Changer le mot de passe")
        } else {
            lang.t("Set a password", "Définir un mot de passe")
        }));
    vec![
        section_head("password", lang.t("Password", "Mot de passe"), (!has).then_some((lang.t("none", "aucun"), false))),
        p_text(
            "note",
            if has {
                lang.t("Changing it logs out every other session.", "Le changer déconnecte toutes les autres sessions.")
            } else {
                lang.t(
                    "Your account has passkeys only. A password is optional: it lets you log in where passkeys do not work.",
                    "Votre compte n'a que des clés d'accès. Un mot de passe est facultatif : il permet de se connecter là où les clés d'accès ne marchent pas.",
                )
            },
        ),
        form,
    ]
}

fn method_text(method: &str, lang: Lang) -> String {
    let (kind, name) = method.split_once(':').unwrap_or((method, ""));
    let text = match kind {
        "password" => lang.t("password", "mot de passe"),
        "password+totp" => lang.t("password and app code", "mot de passe et code de l'application"),
        "password+recovery" => lang.t("password and recovery code", "mot de passe et code de secours"),
        "passkey" => lang.t("passkey", "clé d'accès"),
        "signup" => lang.t("sign-up", "inscription"),
        _ => kind,
    };
    match (name, lang) {
        ("", _) => text.to_owned(),
        (name, Lang::En) => format!("{text} “{name}”"),
        (name, Lang::Fr) => format!("{text} « {name} »"),
    }
}

fn sessions_section(lang: Lang, d: &AccountData) -> Vec<Element> {
    let code = lang.code();
    let mut list = ul().class("tokens sessions");
    for s in &d.sessions {
        let this = s.id == d.session.id;
        let mut row = li().class("token").child(strong().text(accounts::device_text(&s.device, lang)));
        if this {
            row = row.child(span().class("chip chip--here").text(lang.t("this device", "cet appareil")));
        }
        let mut meta = format!(
            "{} {} · {} {} · {}",
            lang.t("since", "depuis le"),
            time::day(s.created_at),
            lang.t("seen", "vue le"),
            time::day(s.last_seen_at),
            method_text(&s.method, lang),
        );
        if !s.ip.is_empty() {
            meta.push_str(&format!(" · {}", s.ip));
        }
        row = row.child(span().class("token__meta").text(meta));
        if !this {
            row = row.child(
                post_form(format!("/{code}/account/sessions/{}/revoke", s.id))
                    .child(button().class("btn btn--sm btn--stop").attr("type", "submit").text(lang.t("Log out", "Déconnecter"))),
            );
        }
        list = list.child(row);
    }
    let mut out = vec![
        section_head("sessions", lang.t("Sessions", "Sessions"), None),
        p_text("note", lang.t("Where your account is logged in now.", "Là où votre compte est connecté en ce moment.")),
        list,
    ];
    if d.sessions.len() > 1 {
        out.push(
            post_form(format!("/{code}/account/sessions/revoke-others")).class("form--inline").child(
                button().class("btn").attr("type", "submit").text(lang.t("Log out everywhere else", "Déconnecter partout ailleurs")),
            ),
        );
    }
    out
}

fn event_text(e: &SecurityEvent, lang: Lang) -> String {
    let named = |en: &str, fr: &str| match lang {
        Lang::En => format!("{en} “{}”", e.detail),
        Lang::Fr => format!("{fr} « {} »", e.detail),
    };
    match e.kind.as_str() {
        "signup" => match e.detail.as_str() {
            "passkey" => lang.t("Account created with a passkey", "Compte créé avec une clé d'accès").to_owned(),
            _ => lang.t("Account created", "Compte créé").to_owned(),
        },
        "login" => format!("{} ({})", lang.t("Logged in", "Connexion"), method_text(&e.detail, lang)),
        "passkey_added" => named("Passkey added:", "Clé d'accès ajoutée :"),
        "passkey_removed" => named("Passkey removed:", "Clé d'accès supprimée :"),
        "totp_enabled" => lang.t("Two-factor authentication turned on", "Double authentification activée").to_owned(),
        "totp_disabled" => lang.t("Two-factor authentication turned off", "Double authentification désactivée").to_owned(),
        "recovery_codes" => lang.t("New recovery codes made", "Nouveaux codes de secours créés").to_owned(),
        "recovery_code_used" => lang.t("A recovery code was used", "Un code de secours a servi").to_owned(),
        "password_changed" => lang.t("Password changed", "Mot de passe changé").to_owned(),
        "password_set" => lang.t("Password set", "Mot de passe défini").to_owned(),
        "token_created" => named("API token created:", "Jeton d'API créé :"),
        "token_revoked" => named("API token revoked:", "Jeton d'API révoqué :"),
        "sessions_revoked" => lang.t("Other sessions logged out", "Autres sessions déconnectées").to_owned(),
        other => other.to_owned(),
    }
}

fn events_section(lang: Lang, d: &AccountData) -> Vec<Element> {
    let mut out = vec![
        section_head("activity", lang.t("Recent security activity", "Activité de sécurité récente"), None),
        p_text(
            "note",
            lang.t(
                "The last 20 events. Something you did not do? Change your password and log out everywhere else.",
                "Les 20 derniers événements. Quelque chose que vous n'avez pas fait ? Changez votre mot de passe et déconnectez partout ailleurs.",
            ),
        ),
    ];
    if d.events.is_empty() {
        out.push(p().class("empty").text(lang.t("Nothing yet.", "Rien pour l'instant.")));
        return out;
    }
    out.push(ol().class("events").children(d.events.iter().map(|e| {
        let mut meta = accounts::device_text(&e.device, lang);
        if !e.ip.is_empty() {
            meta.push_str(&format!(" · {}", e.ip));
        }
        li().class("event")
            .child(span().class("event__what").text(event_text(e, lang)))
            .child(span().class("event__meta").child(when(e.at)).child(span().text(format!(" · {meta}"))))
    })));
    out
}

fn tokens_section(lang: Lang, d: &AccountData, new_token: Option<&str>) -> Vec<Element> {
    let lc = lang.code();
    let mut out = vec![section_head("tokens", lang.t("API tokens", "Jetons d'API"), None)];
    if let Some(token) = new_token {
        out.push(
            div()
                .class("token-new")
                .attr("role", "status")
                .child(p().child(strong().text(lang.t(
                    "Your new token, shown only this once: copy it now.",
                    "Votre nouveau jeton, montré cette fois seulement : copiez-le maintenant.",
                ))))
                .child(pre().class("cmd").child(code().text(token.to_owned()))),
        );
    }
    out.push(p_text(
        "note",
        lang.t(
            "A token publishes and withdraws the versions of your packages: `Authorization: Bearer <token>`. Only its SHA-256 is kept.",
            "Un jeton publie et retire les versions de vos paquets : `Authorization: Bearer <jeton>`. Seul son SHA-256 est gardé.",
        ),
    ));
    if d.tokens.is_empty() {
        out.push(p().class("empty").text(lang.t("No token yet.", "Aucun jeton pour l'instant.")));
    } else {
        out.push(ul().class("tokens").children(d.tokens.iter().map(|t| {
            let used = match t.last_used_at {
                Some(when) => format!("{} {}", lang.t("last used", "dernier usage le"), time::day(when)),
                None => lang.t("never used", "jamais utilisé").to_owned(),
            };
            li().class("token")
                .child(strong().text(t.name.clone()))
                .child(code().text(format!("rythme_{}_…", t.id)))
                .child(span().class("token__meta").text(format!("{} {} · {used}", lang.t("created", "créé le"), time::day(t.created_at))))
                .child(
                    post_form(format!("/{lc}/account/tokens/{}/revoke", t.id))
                        .child(button().class("btn btn--sm btn--stop").attr("type", "submit").text(lang.t("Revoke", "Révoquer"))),
                )
        })));
    }
    out.push(
        post_form(format!("/{lc}/account/tokens"))
            .class("form form--inline")
            .child(field(lang.t("Name of a new token", "Nom d'un nouveau jeton"), "name", "text", "", "off"))
            .child(submit(lang.t("Create a token", "Créer un jeton"))),
    );
    out
}

fn account_view(req: &Request, lang: Lang, d: &AccountData, extra: Extra<'_>) -> Response {
    let mut content: Vec<Element> = vec![p().class("lead").text(match lang {
        Lang::En => format!("Logged in as {} ({}).", d.user.name, d.user.email),
        Lang::Fr => format!("Connecté en tant que {} ({}).", d.user.name, d.user.email),
    })];
    if let Some(e) = extra.error.as_ref().or(extra.warning.as_ref()) {
        content.push(alert(e));
    }
    if let Some(n) = &extra.notice {
        content.push(notice(n));
    }
    let toc = [
        ("passkeys", lang.t("Passkeys", "Clés d'accès")),
        ("two-factor", lang.t("Two-factor", "Double authentification")),
        ("password", lang.t("Password", "Mot de passe")),
        ("sessions", lang.t("Sessions", "Sessions")),
        ("activity", lang.t("Activity", "Activité")),
        ("tokens", lang.t("API tokens", "Jetons d'API")),
    ];
    content.push(
        nav()
            .class("toc")
            .attr("aria-label", lang.t("Sections of the account", "Parties du compte"))
            .child(ul().children(toc.iter().map(|(id, text)| li().child(a().href(format!("#{id}")).text(*text))))),
    );
    // What the browser's password manager may learn (Signal API): the passkeys this
    // account still has.
    let handle = d.security.as_ref().map(|s| s.webauthn_handle.clone()).unwrap_or_default();
    let ids: Vec<&str> = d.passkeys.iter().map(|p| p.id.as_str()).collect();
    let mut signal = div().attr("hidden", "").attr("data-passkey-signal", "");
    if !handle.is_empty() {
        let (_, rp_id) = relying_party(req);
        signal = signal
            .attr("data-rp-id", rp_id)
            .attr("data-user-id", handle)
            .attr("data-credentials", ids.join(","))
            .attr("data-name", d.user.email.clone())
            .attr("data-display-name", d.user.name.clone());
    }
    content.push(signal);
    let sections: [Vec<Element>; 6] = [
        passkeys_section(lang, d),
        two_factor_section(lang, d),
        password_section(lang, d),
        sessions_section(lang, d),
        events_section(lang, d),
        tokens_section(lang, d, extra.new_token),
    ];
    for section in sections {
        content.push(paquets::prelude::section().class("account__part").children(section));
    }
    content.push(
        post_form(format!("/{}/logout", lang.code()))
            .class("logout")
            .child(button().class("btn btn--ghost").attr("type", "submit").text(lang.t("Log out", "Se déconnecter"))),
    );
    let status = match (&extra.error, extra.throttled) {
        (None, _) => 200,
        (Some(_), false) => 422,
        (Some(_), true) => 429,
    };
    auth_page(req, lang, "/account", lang.t("Your account", "Votre compte"), content, status)
}

/// Loads the account page of `current` and shows it.
async fn show_account(req: &Request, lang: Lang, current: Current, extra: Extra<'_>) -> Response {
    match load(registry(req), current).await {
        Ok(d) => account_view(req, lang, &d, extra),
        Err(e) => unavailable(req, e),
    }
}

/// `GET /{lang}/account`.
pub async fn account(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(current) = current(&req).await else {
        return to_login(lang);
    };
    let (notice, warning) = match req.query("notice").as_deref().and_then(|k| notice_text(k, lang)) {
        Some((text, true)) => (Some(text.to_owned()), None),
        Some((text, false)) => (None, Some(text.to_owned())),
        None => (None, None),
    };
    show_account(&req, lang, current, Extra { notice, warning, ..Extra::default() }).await
}

/// `POST /{lang}/account/tokens`: a new token, shown once.
pub async fn create_token(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(current) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let user = current.user.clone();
    let fields: Fields = req.form().await.unwrap_or_default();
    let name = fields.name.trim().to_owned();
    let tokens = match reg.store.tokens(user.id).await {
        Ok(t) => t,
        Err(e) => return unavailable(&req, e),
    };
    let problem = if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        Some(lang.t(
            "Give the token a name of 1 to 64 characters, like “laptop” or “ci”.",
            "Donnez au jeton un nom de 1 à 64 caractères, comme « portable » ou « ci ».",
        ))
    } else if tokens.len() >= MAX_TOKENS {
        Some(lang.t("20 tokens at most: revoke one first.", "20 jetons au plus : révoquez-en un d'abord."))
    } else {
        None
    };
    if let Some(problem) = problem {
        return show_account(&req, lang, current, Extra { error: Some(problem.to_owned()), ..Extra::default() }).await;
    }
    let (id, token) = accounts::new_token();
    let stored = Token { id, user_id: user.id, name, hash: accounts::hash_token(&token), created_at: time::now(), last_used_at: None };
    if let Err(e) = reg.store.create_token(&stored).await {
        return unavailable(&req, e);
    }
    record(&req, user.id, "token_created", &stored.name).await;
    show_account(&req, lang, current, Extra { new_token: Some(&token), ..Extra::default() }).await
}

/// `POST /{lang}/account/tokens/{id}/revoke`.
pub async fn revoke_token(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let id = req.param("id").unwrap_or("").to_owned();
    let name = reg.store.token(&id).await.ok().flatten().filter(|t| t.user_id == user.id).map(|t| t.name);
    match reg.store.delete_token(user.id, &id).await {
        Ok(true) => record(&req, user.id, "token_revoked", &name.unwrap_or_default()).await,
        Ok(false) => {}
        Err(e) => return unavailable(&req, e),
    }
    see_other(format!("/{}/account#tokens", lang.code()))
}

// ----- sessions ------------------------------------------------------------------------------

/// `POST /{lang}/account/sessions/{id}/revoke`: logs out one session (this one too, if
/// it is this one).
pub async fn revoke_session(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, session }) = current(&req).await else {
        return to_login(lang);
    };
    let id = req.param("id").unwrap_or("").to_owned();
    match registry(&req).store.delete_session(user.id, &id).await {
        Ok(true) => record(&req, user.id, "sessions_revoked", "1").await,
        Ok(false) => {}
        Err(e) => return unavailable(&req, e),
    }
    if id == session.id {
        return see_other(format!("/{}/login", lang.code())).cookie(accounts::removal(SESSION_COOKIE, secure(&req)));
    }
    to_account(lang, "session")
}

/// `POST /{lang}/account/sessions/revoke-others`.
pub async fn revoke_other_sessions(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, session }) = current(&req).await else {
        return to_login(lang);
    };
    match registry(&req).store.delete_sessions(user.id, Some(&session.id)).await {
        Ok(n) => {
            if n > 0 {
                record(&req, user.id, "sessions_revoked", &n.to_string()).await;
            }
            to_account(lang, "sessions")
        }
        Err(e) => unavailable(&req, e),
    }
}

// ----- password ------------------------------------------------------------------------------

/// `POST /{lang}/account/password`: asks the current password (when there is one), and
/// ends every session; this browser gets a new one.
pub async fn change_password(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(current) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let user = current.user.clone();
    let fields: Fields = req.form().await.unwrap_or_default();
    let had = !user.password_hash.is_empty();
    let page = &req;
    let refuse = |current: Current, message: String| async move {
        show_account(page, lang, current, Extra { error: Some(message), ..Extra::default() }).await
    };
    if had {
        // A wrong current password counts as a failed login.
        let key = paquets::auth::LoginThrottle::key(&user.email, client_ip(&req));
        if let Err(wait) = reg.accounts.throttle.check(&key) {
            let extra = Extra { error: Some(too_many(lang, wait)), throttled: true, ..Extra::default() };
            return show_account(&req, lang, current, extra).await.header("retry-after", wait.as_secs().max(1).to_string());
        }
        if !reg.accounts.verify(&fields.current_password, Some(user.password_hash.clone())).await {
            reg.accounts.throttle.hit(&key);
            return refuse(current, lang.t("The current password is not right.", "Le mot de passe actuel n'est pas le bon.").to_owned())
                .await;
        }
        reg.accounts.throttle.clear(&key);
    }
    let mut problems = accounts::password_problems(&fields.password, &user.name, &user.email, lang);
    if problems.is_empty() && fields.password != fields.password_confirmation {
        problems.push(lang.t("The two new passwords are different.", "Les deux nouveaux mots de passe sont différents.").to_owned());
    }
    if !problems.is_empty() {
        return refuse(current, problems.join(" ")).await;
    }
    let hash = match reg.accounts.hash(&fields.password).await {
        Ok(h) => h,
        Err(_) => return refuse(current, lang.t("This password cannot be used.", "Ce mot de passe ne peut pas servir.").to_owned()).await,
    };
    let user = User { password_hash: hash, session_version: user.session_version + 1, ..user };
    if let Err(e) = reg.store.set_password(user.id, &user.password_hash, user.session_version).await {
        return unavailable(&req, e);
    }
    if let Err(e) = reg.store.delete_sessions(user.id, None).await {
        return unavailable(&req, e);
    }
    record(&req, user.id, if had { "password_changed" } else { "password_set" }, "").await;
    match start_session(&req, &user, &current.session.method).await {
        Ok(cookie) => to_account(lang, "password").cookie(cookie),
        Err(e) => unavailable(&req, e),
    }
}

// ----- two-factor authentication ----------------------------------------------------------------

/// The QR code of `text`, as an SVG drawing (black on white: every app reads it, in dark
/// mode too).
fn qr_svg(text: &str) -> Option<String> {
    use qrcode::render::svg;
    let code = qrcode::QrCode::with_error_correction_level(text.as_bytes(), qrcode::EcLevel::M).ok()?;
    let image = code
        .render::<svg::Color<'_>>()
        .min_dimensions(220, 220)
        .quiet_zone(true)
        .dark_color(svg::Color("#000"))
        .light_color(svg::Color("#fff"))
        .build();
    // Inline in the page: without the XML declaration.
    let start = image.find("<svg")?;
    Some(image[start..].to_owned())
}

fn setup_view(req: &Request, lang: Lang, user: &User, secret: &str, sealed: &str, error: Option<&str>) -> Response {
    let lc = lang.code();
    let uri = accounts::totp_uri(secret, &user.email).unwrap_or_default();
    let mut content = vec![p().class("lead").text(lang.t(
        "Scan this QR code with your authenticator app, then type the code it shows to finish.",
        "Scannez ce code QR avec votre application d'authentification, puis tapez le code qu'elle affiche pour terminer.",
    ))];
    if let Some(e) = error {
        content.push(alert(e));
    }
    let mut qr = figure().class("qr");
    if let Some(svg) = qr_svg(&uri) {
        qr = qr.child(
            div().class("qr__code").attr("role", "img").attr("aria-label", lang.t("QR code of the secret", "Code QR du secret")).html(svg),
        );
    }
    qr = qr.child(
        figcaption()
            .child(p().text(
                lang.t("Cannot scan it? Type this key in the app:", "Impossible de le scanner ? Tapez cette clé dans l'application :"),
            ))
            .child(code().class("secret-key").text(accounts::grouped(secret)))
            .child(
                p().class("hint").child(
                    a().href(uri.clone())
                        .text(lang.t("Or open it in an app of this device", "Ou l'ouvrir dans une application de cet appareil")),
                ),
            ),
    );
    content.push(qr);
    content.push(
        post_form(format!("/{lc}/account/2fa/enable"))
            .class("form")
            .child(input().attr("type", "hidden").attr("name", "setup").attr("value", sealed.to_owned()))
            .child(code_field(lang).attr("required", "").attr("autofocus", ""))
            .child(submit(lang.t("Turn on", "Activer"))),
    );
    content.push(p().class("note").child(a().href(format!("/{lc}/account#two-factor")).text(lang.t("Cancel", "Annuler"))));
    auth_page(
        req,
        lang,
        "/account",
        lang.t("Two-factor authentication", "Double authentification"),
        content,
        if error.is_some() { 422 } else { 200 },
    )
}

/// `POST /{lang}/account/2fa/setup`: a new secret, waiting for its first code.
pub async fn totp_setup(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    match reg.store.security(user.id).await {
        Ok(Some(s)) if s.totp_secret.is_some() => return see_other(format!("/{}/account#two-factor", lang.code())),
        Ok(_) => {}
        Err(e) => return unavailable(&req, e),
    }
    let secret = accounts::new_totp_secret();
    let sealed = reg.accounts.seal_setup(user.id, &secret);
    setup_view(&req, lang, &user, &secret, &sealed, None)
}

/// Makes new recovery codes for `user_id`: stored as SHA-256, shown once.
async fn new_codes(reg: &Registry, user_id: i64) -> Result<Vec<String>, StoreError> {
    let codes = accounts::new_recovery_codes();
    let hashes: Vec<String> = codes.iter().map(|c| accounts::hash_recovery_code(c)).collect();
    reg.store.set_recovery_codes(user_id, &hashes).await?;
    Ok(codes)
}

fn codes_view(req: &Request, lang: Lang, codes: &[String], first: bool) -> Response {
    let mut content = Vec::new();
    if first {
        content.push(notice(lang.t(
            "Two-factor authentication is on. Logging in with your password now also asks for a code of your app.",
            "La double authentification est activée. La connexion par mot de passe demande maintenant aussi un code de votre application.",
        )));
    }
    content.push(p().class("lead").text(lang.t(
        "Keep these recovery codes somewhere safe (a password manager, or on paper). Each one logs you in once if you lose your app. They are shown only this once.",
        "Gardez ces codes de secours en lieu sûr (un gestionnaire de mots de passe, ou sur papier). Chacun vous connecte une fois si vous perdez votre application. Ils ne sont montrés que cette fois.",
    )));
    content.push(ol().class("recovery").children(codes.iter().map(|c| li().child(code().text(c.clone())))));
    content.push(
        p().child(
            a().class("btn btn--primary")
                .href(format!("/{}/account#two-factor", lang.code()))
                .text(lang.t("I have saved them", "Je les ai gardés")),
        ),
    );
    auth_page(req, lang, "/account", lang.t("Recovery codes", "Codes de secours"), content, 200)
}

/// `POST /{lang}/account/2fa/enable`: the first code proves the app has the secret.
pub async fn totp_enable(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(Current { user, .. }) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let fields: Fields = req.form().await.unwrap_or_default();
    let Some(secret) = reg.accounts.open_setup(user.id, &fields.setup) else {
        let message = lang.t("This setup has expired: start again.", "Cette configuration a expiré : recommencez.");
        let secret = accounts::new_totp_secret();
        let sealed = reg.accounts.seal_setup(user.id, &secret);
        return setup_view(&req, lang, &user, &secret, &sealed, Some(message));
    };
    let step = paquets::auth::Totp::from_base32(&secret).ok().and_then(|totp| accounts::totp_step(&totp, &fields.code, time::now()));
    let Some(step) = step else {
        let message = lang.t(
            "This code is not right. Check that the clock of your device is right, and type the code shown now.",
            "Ce code n'est pas le bon. Vérifiez que l'heure de votre appareil est juste, et tapez le code affiché maintenant.",
        );
        return setup_view(&req, lang, &user, &secret, &fields.setup, Some(message));
    };
    let security = match security_of(reg, user.id).await {
        Ok(s) => s,
        Err(e) => return unavailable(&req, e),
    };
    if security.totp_secret.is_some() {
        return see_other(format!("/{}/account#two-factor", lang.code()));
    }
    let security = AccountSecurity {
        totp_secret: Some(reg.accounts.seal_totp(user.id, &secret)),
        totp_enabled_at: Some(time::now()),
        totp_last_step: Some(step),
        ..security
    };
    if let Err(e) = reg.store.put_security(&security).await {
        return unavailable(&req, e);
    }
    let codes = match new_codes(reg, user.id).await {
        Ok(c) => c,
        Err(e) => return unavailable(&req, e),
    };
    record(&req, user.id, "totp_enabled", "").await;
    codes_view(&req, lang, &codes, true)
}

/// Checks a second factor typed on the account page, throttled like the login: the
/// method when it is right, else the refusal to show.
async fn confirm_code(req: &Request, lang: Lang, user: &User, code: &str) -> Result<&'static str, Result<Extra<'static>, StoreError>> {
    let reg = registry(req);
    let key = code_key(req, user.id);
    if let Err(wait) = reg.accounts.throttle.check(&key) {
        return Err(Ok(Extra { error: Some(too_many(lang, wait)), throttled: true, ..Extra::default() }));
    }
    let (totp, recovery) = if accounts::is_recovery_code(code) { ("", code) } else { (code, "") };
    match second_factor(reg, user, totp, recovery).await {
        Ok(Some(method)) => {
            reg.accounts.throttle.clear(&key);
            Ok(method)
        }
        Ok(None) => {
            reg.accounts.throttle.hit(&key);
            Err(Ok(Extra { error: Some(wrong_code(lang)), ..Extra::default() }))
        }
        Err(e) => Err(Err(e)),
    }
}

fn wrong_code(lang: Lang) -> String {
    lang.t(
        "This code is not right, or it was already used. Codes change every 30 seconds.",
        "Ce code n'est pas le bon, ou il a déjà servi. Les codes changent toutes les 30 secondes.",
    )
    .to_owned()
}

/// `POST /{lang}/account/2fa/disable`.
pub async fn totp_disable(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(current) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let user = current.user.clone();
    let fields: Fields = req.form().await.unwrap_or_default();
    match confirm_code(&req, lang, &user, &fields.code).await {
        Ok(_) => {}
        Err(Ok(extra)) => return show_account(&req, lang, current, extra).await,
        Err(Err(e)) => return unavailable(&req, e),
    }
    let security = match reg.store.security(user.id).await {
        Ok(Some(s)) => s,
        Ok(None) => return to_account(lang, "totp_disabled"),
        Err(e) => return unavailable(&req, e),
    };
    let security = AccountSecurity { totp_secret: None, totp_enabled_at: None, totp_last_step: None, ..security };
    if let Err(e) = reg.store.put_security(&security).await {
        return unavailable(&req, e);
    }
    if let Err(e) = reg.store.set_recovery_codes(user.id, &[]).await {
        return unavailable(&req, e);
    }
    record(&req, user.id, "totp_disabled", "").await;
    to_account(lang, "totp_disabled")
}

/// `POST /{lang}/account/2fa/recovery`: 10 new recovery codes, the old ones gone.
pub async fn recovery_codes(req: Request) -> Response {
    let Some(lang) = lang_of(&req) else {
        return not_found(&req);
    };
    let Some(current) = current(&req).await else {
        return to_login(lang);
    };
    let reg = registry(&req);
    let user = current.user.clone();
    let fields: Fields = req.form().await.unwrap_or_default();
    // A code of the app: not a recovery code, which the new ones replace.
    if accounts::is_recovery_code(&fields.code) {
        return show_account(&req, lang, current, Extra { error: Some(wrong_code(lang)), ..Extra::default() }).await;
    }
    match confirm_code(&req, lang, &user, fields.code.trim()).await {
        Ok(_) => {}
        Err(Ok(extra)) => return show_account(&req, lang, current, extra).await,
        Err(Err(e)) => return unavailable(&req, e),
    }
    let codes = match new_codes(reg, user.id).await {
        Ok(c) => c,
        Err(e) => return unavailable(&req, e),
    };
    record(&req, user.id, "recovery_codes", "").await;
    codes_view(&req, lang, &codes, false)
}
