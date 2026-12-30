//! HTTP requests: `http_get(url, headers)`, `http_post(url, body, headers)`
//! and `http_request(method, url, options)` for the other methods, to fetch a
//! page or call a web service (a language model, for example). Like `read_file`, they give `Ok(text)` or `Err(message)`: a
//! request that fails (no network, a wrong address, a server that answers
//! 404, a timeout) is a value to handle, never a crash.
//!
//! The request is made by the program `curl`, which comes with Windows 10
//! and later, macOS and most Linux systems, as `git` does the downloads of
//! `rythme install`: Rythme keeps no dependency for HTTPS, and curl brings
//! the system's certificates, proxies and TLS. The address, the headers and
//! the body are given to curl on its standard input (`--config -`), never
//! on its command line, so that an API key in a header does not show in the
//! list of processes (a body too long for a line of its configuration goes
//! through a private file); `~/.curlrc` is ignored (`--disable`). Only `http://`
//! and `https://` are allowed, redirections included; a request takes at
//! most 30 seconds (10 to connect). The playground runs in a browser, which
//! has no curl: there, they give an `Err` that says so.

use super::programs::{Failure as Stop, Job};
use super::*;

/// The longest part of the answer of a server shown in an `Err`, in characters.
const SHOWN: usize = 2000;

/// The longest body written in the configuration of curl, which limits its
/// lines (to 100 kB before curl 7.88).
const IN_CONFIG: usize = 90_000;

pub(super) fn http_get(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    get(it, "http_get", a, span)
}

/// For `http_get` and `read` (`f`, named in the errors).
pub(super) fn get(it: &mut Interp, f: &str, a: &[Value], span: Span) -> Fallible<Value> {
    let url = text(a, 0, f, span)?;
    let headers = if a.len() > 1 { headers(a, 1, f, span)? } else { Vec::new() };
    let answer = request(it, f, None, url, None, &headers);
    crate::tasks::go_on(span)?;
    Ok(answer)
}

pub(super) fn http_post(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let url = text(a, 0, "http_post", span)?;
    let body = text(a, 1, "http_post", span)?;
    let headers = if a.len() > 2 { headers(a, 2, "http_post", span)? } else { Vec::new() };
    let answer = request(it, "http_post", None, url, Some(body), &headers);
    crate::tasks::go_on(span)?;
    Ok(answer)
}

/// `http_request(method, url, {headers body})`.
pub(super) fn http_request(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let f = "http_request";
    let (method, url) = (text(a, 0, f, span)?.to_ascii_uppercase(), text(a, 1, f, span)?);
    if method.is_empty() || !method.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(invalid(
            t!(
                "`{f}` needs a method, like \"PUT\", \"PATCH\" or \"DELETE\", not \"{method}\"",
                "`{f}` a besoin d'une méthode, comme \"PUT\", \"PATCH\" ou \"DELETE\", pas \"{method}\""
            ),
            span,
        ));
    }
    let (mut sent, mut body) = (Vec::new(), None);
    let known = super::programs::options(f).unwrap_or_default().1;
    if a.len() > 2 {
        for (name, v) in record(a, 2, f, span)?.iter() {
            match &**name {
                "headers" => sent = headers_of(v, f, span)?.ok_or_else(|| bad_header(f, &v.describe(), span))?,
                "body" => match v {
                    Value::Text(t) => body = Some(t.to_string()),
                    v => {
                        let got = v.describe();
                        return Err(Diagnostic::error(
                            "E005",
                            t!("`{f}`: the option `body` is a text, not {got}", "`{f}` : l'option `body` est un texte, pas {got}"),
                        )
                        .at(span)
                        .help(t!(
                            "to send a value as JSON: `body: to_json(value)`",
                            "pour envoyer une valeur en JSON : `body: to_json(valeur)`"
                        ))
                        .boxed());
                    }
                },
                other => return Err(super::programs::unknown_option(f, other, known, span)),
            }
        }
    }
    if method == "HEAD" && body.is_some() {
        return Err(invalid(
            t!(
                "`{f}`: a HEAD request has no body: remove the option `body`, or use another method",
                "`{f}` : une requête HEAD n'a pas de corps : enlevez l'option `body`, ou utilisez une autre méthode"
            ),
            span,
        ));
    }
    let answer = request(it, f, Some(&method), url, body.as_deref(), &sent);
    crate::tasks::go_on(span)?;
    Ok(answer)
}

/// The headers given as argument `i`: a record or a dict of texts.
pub(super) fn headers(a: &[Value], i: usize, f: &str, span: Span) -> Fallible<Vec<(String, String)>> {
    headers_of(&a[i], f, span)?.ok_or_else(|| wrong(f, i, Expected::RecordOrDict, &a[i], span))
}

/// The names and the values of headers; `None` when `v` is neither a record nor a dict.
fn headers_of(v: &Value, f: &str, span: Span) -> Fallible<Option<Vec<(String, String)>>> {
    let pairs: Vec<(String, Value)> = match v {
        Value::Record(r) => r.iter().map(|(k, v)| (k.to_string(), v.clone())).collect(),
        Value::Dict(m) => {
            let mut out = Vec::new();
            for (k, v) in m.iter() {
                let Value::Text(k) = k else {
                    return Err(bad_header(f, &k.describe(), span));
                };
                out.push((k.to_string(), v.clone()));
            }
            out
        }
        _ => return Ok(None),
    };
    let mut out = Vec::new();
    for (name, value) in pairs {
        let value = match value {
            Value::Text(t) => t.to_string(),
            v @ (Value::Int(_) | Value::Big(_) | Value::Float(_)) => v.display(),
            v => return Err(bad_header(f, &v.describe(), span)),
        };
        out.push((name, value));
    }
    Ok(Some(out))
}

fn bad_header(f: &str, got: &str, span: Span) -> Box<Diagnostic> {
    Diagnostic::error(
        "E005",
        t!(
            "`{f}`: the names and the values of the headers are texts, not {got}",
            "`{f}` : les noms et les valeurs des en-têtes sont des textes, pas {got}"
        ),
    )
    .at(span)
    .help(t!(
        "for example: {{\"content-type\": \"application/json\" \"x-api-key\": key}}",
        "par exemple : {{\"content-type\": \"application/json\" \"x-api-key\": cle}}"
    ))
    .boxed()
}

/// A text written between quotes in a configuration file of curl.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The part of a URL that names the server: `api.example.com`.
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    authority.rsplit_once('@').map_or(authority, |(_, h)| h)
}

/// `method`: the one of `http_request`; otherwise GET, or POST with a body.
fn request(it: &mut Interp, f: &str, method: Option<&str>, url: &str, body: Option<&str>, headers: &[(String, String)]) -> Value {
    crate::io::show_held();
    let err = |it: &mut Interp, msg: String| it.err(text_value(msg));
    if cfg!(target_os = "wasi") {
        return err(it, super::terminal::wasi(f));
    }
    if cfg!(target_arch = "wasm32") {
        return err(
            it,
            t!(
                "`{f}` is not available in the browser: the playground cannot make requests. Run the program on your computer: rythme file.ry",
                "`{f}` n'est pas disponible dans le navigateur : le playground ne peut pas faire de requêtes. Lancez le programme sur votre ordinateur : rythme fichier.ry"
            ),
        );
    }
    if it.sandboxed {
        return err(it, super::terminal::sandbox(f));
    }
    let lower = url.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) || host(url).is_empty() {
        return err(
            it,
            t!(
                "a web address starts with http:// or https://, not \"{url}\"",
                "une adresse web commence par http:// ou https://, pas \"{url}\""
            ),
        );
    }
    if url.chars().any(char::is_control)
        || headers.iter().any(|(k, v)| k.is_empty() || k.contains([':', ' ']) || (k.clone() + v).chars().any(char::is_control))
    {
        return err(
            it,
            t!(
                "an address or a header cannot hold a line break or a control character, and a header name is a word without `:` or space",
                "une adresse ou un en-tête ne peut pas contenir de retour à la ligne ni de caractère de contrôle, et un nom d'en-tête est un mot sans `:` ni espace"
            ),
        );
    }
    let mut config = format!("url = {}\n", quoted(url));
    for (name, value) in headers {
        // (`Name:` alone would remove the header; `Name;` sends it empty.)
        let line = if value.trim().is_empty() { format!("{name};") } else { format!("{name}: {value}") };
        config.push_str(&format!("header = {}\n", quoted(&line)));
    }
    // (A POST always has a body, even an empty one.)
    let body = body.or((method == Some("POST")).then_some(""));
    let mut aside = None;
    if let Some(body) = body {
        let line = quoted(body);
        if line.len() <= IN_CONFIG && !body.contains('\0') {
            // Not `data-binary`, where a body that starts with `@` names a file to send.
            config.push_str(&format!("data-raw = {line}\n"));
        } else {
            match BodyFile::new(body) {
                Ok(file) => config.push_str(&format!("data-binary = {}\n", quoted(&format!("@{}", aside.insert(file).path.display())))),
                Err(e) => {
                    let temp = crate::io::temp_dir();
                    return err(it, t!("cannot write in `{}`: {e}", "impossible d'écrire dans `{}` : {e}", temp.display()));
                }
            }
        }
    }
    // (curl knows by itself how these two follow a redirection.)
    let usual = method.is_none_or(|m| m == if body.is_some() { "POST" } else { "GET" });
    match method {
        Some("HEAD") => config.push_str("head\n"),
        Some(m) if !usual => config.push_str(&format!("request = {}\n", quoted(m))),
        _ => {}
    }
    // Followed with another method, a redirection would repeat it at an
    // address that the program did not give.
    if usual || method == Some("HEAD") {
        config.push_str("location\n");
    }
    let answer = run_curl(&config);
    std::mem::drop(aside);
    match answer {
        Ok((code, answer)) if (200..300).contains(&code) => it.ok(text_value(answer)),
        Ok((code, answer)) => {
            let shown: String = answer.chars().take(SHOWN).collect();
            let more = if shown.len() < answer.len() { "..." } else { "" };
            err(it, t!("the server answered {code}: {shown}{more}", "le serveur a répondu {code} : {shown}{more}"))
        }
        Err(Failure::NoCurl) => err(
            it,
            t!(
                "`{f}` needs the program `curl`, which comes with Windows 10, macOS and most Linux systems: install it (on Debian or Ubuntu: sudo apt install curl)",
                "`{f}` a besoin du programme `curl`, fourni avec Windows 10, macOS et la plupart des systèmes Linux : installez-le (sur Debian ou Ubuntu : sudo apt install curl)"
            ),
        ),
        Err(Failure::Curl(code, said)) => {
            let host = host(url);
            let msg = match code {
                6 => t!(
                    "server not found: {host} (no connection to the Internet, or a mistake in the address?)",
                    "serveur introuvable : {host} (pas de connexion à Internet, ou une erreur dans l'adresse ?)"
                ),
                7 => t!("could not connect to {host}: {said}", "impossible de se connecter à {host} : {said}"),
                28 => t!("no answer from {host} in time (30 seconds)", "pas de réponse de {host} à temps (30 secondes)"),
                35 | 51 | 53 | 54 | 58 | 59 | 60 | 66 | 77 | 80 | 82 | 83 | 90 | 91 => {
                    t!("the secure connection (TLS) to {host} failed: {said}", "la connexion sécurisée (TLS) à {host} a échoué : {said}")
                }
                _ => t!("the request to {host} failed: {said}", "la requête à {host} a échoué : {said}"),
            };
            err(it, msg)
        }
    }
}

/// A body in a file that only this user can read, deleted when dropped.
struct BodyFile {
    path: std::path::PathBuf,
}

impl BodyFile {
    fn new(body: &str) -> std::io::Result<BodyFile> {
        let file = BodyFile { path: super::files::private_folder(&crate::io::temp_dir())?.join("body") };
        std::fs::write(&file.path, body)?;
        Ok(file)
    }
}

impl Drop for BodyFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = self.path.parent().map(std::fs::remove_dir);
    }
}

enum Failure {
    /// curl is not installed.
    NoCurl,
    /// curl stopped with this exit code and this message.
    Curl(i32, String),
}

/// Runs curl with this configuration: the status code of the answer and its body.
fn run_curl(config: &str) -> Result<(u16, String), Failure> {
    let args = [
        "--disable",
        // An address is taken as it is: `[1-3]` and `{a,b}` would make several requests.
        "--globoff",
        "--silent",
        "--show-error",
        "--max-redirs",
        "5",
        "--proto",
        "=http,https",
        "--proto-redir",
        "=http,https",
        "--connect-timeout",
        "10",
        "--max-time",
        "30",
        "--write-out",
        "\n%{http_code}",
        "--config",
        "-",
    ];
    let args = args.map(String::from).to_vec();
    // A curl that stops early closes its input: its exit code says why.
    let job = Job { program: "curl".into(), args, folder: None, env: &[], input: config.as_bytes(), deadline: None };
    let out = match job.run(false) {
        Ok(out) => out,
        Err(Stop::Start(e)) if e.kind() == std::io::ErrorKind::NotFound => return Err(Failure::NoCurl),
        Err(Stop::Start(e)) => return Err(Failure::Curl(-1, e.to_string())),
        Err(Stop::TooLong) => {
            let mb = crate::interp::MAX_TEXT / 1_000_000;
            return Err(Failure::Curl(-1, t!("the answer is longer than {mb} MB", "la réponse fait plus de {mb} Mo")));
        }
        // (The task that asked must stop: it does not see this.)
        Err(_) => return Err(Failure::Curl(-1, String::new())),
    };
    let said = String::from_utf8_lossy(&out.err).trim().trim_start_matches("curl: ").to_string();
    let stdout = String::from_utf8_lossy(&out.out);
    if !out.status.success() {
        return Err(Failure::Curl(out.status.code().unwrap_or(-1), said));
    }
    let (body, code) = stdout.rsplit_once('\n').unwrap_or(("", &stdout));
    match code.trim().parse::<u16>() {
        Ok(code) => Ok((code, body.to_string())),
        Err(_) => Err(Failure::Curl(-1, said)),
    }
}
