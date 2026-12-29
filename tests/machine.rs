//! `--format json` and `rythme fix`: every document printed matches
//! `docs/rythme-output.schema.json` (and the schema describes every field
//! printed), and what tools rely on stays true: stable codes, ranges,
//! fixes that correct the code, exit codes.

use std::path::{Path, PathBuf};
use std::process::Command;

use rythme::lsp::json::Json;

/// A folder of its own for each test, with files in it.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rythme-machine-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (f, text) in files {
        std::fs::write(dir.join(f), text).unwrap();
    }
    dir
}

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn rythme_in(dir: &Path, lang: &str, args: &[&str]) -> Out {
    rythme_in_env(dir, lang, args, &[])
}

fn rythme_in_env(dir: &Path, lang: &str, args: &[&str], envs: &[(&str, &Path)]) -> Out {
    let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(args)
        .current_dir(dir)
        .env("RYTHME_LANG", lang)
        .env("NO_COLOR", "1")
        .envs(envs.iter().copied())
        .output()
        .expect("run rythme");
    Out {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// Runs a command that prints one JSON document, checks it against the
/// schema definition `def`, and returns it with the exit code.
#[track_caller]
fn json(dir: &Path, lang: &str, args: &[&str], def: &str) -> (Json, i32) {
    json_env(dir, lang, args, def, &[])
}

/// [`json`], with environment variables.
#[track_caller]
fn json_env(dir: &Path, lang: &str, args: &[&str], def: &str, envs: &[(&str, &Path)]) -> (Json, i32) {
    let out = rythme_in_env(dir, lang, args, envs);
    assert_eq!(out.stdout.lines().count(), 1, "one line of JSON for {args:?}:\n{}\nstderr:\n{}", out.stdout, out.stderr);
    let doc = Json::parse(&out.stdout).unwrap_or_else(|e| panic!("{args:?} printed no JSON ({e}):\n{}", out.stdout));
    let schema = schema();
    let node = schema.get("$defs").get(def);
    assert!(!node.is_null(), "no definition `{def}` in the schema");
    if let Err(e) = validate(&doc, node, &schema, "$") {
        panic!("{args:?}: the document does not match `{def}` of the schema: {e}\n{}", out.stdout);
    }
    assert_eq!(doc.get("version").as_u64(), Some(1));
    assert_eq!(doc.get("exit_code").as_i64().unwrap_or(i64::from(out.code)), i64::from(out.code), "exit_code of {args:?}");
    (doc, out.code)
}

fn schema() -> Json {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/rythme-output.schema.json")).unwrap();
    Json::parse(&text).expect("the schema is JSON")
}

// ----- a small validator for the part of JSON Schema the schema uses --------------

fn resolve<'a>(node: &'a Json, root: &'a Json) -> &'a Json {
    match node.get("$ref").as_str() {
        Some(r) => {
            let name = r.strip_prefix("#/$defs/").unwrap_or_else(|| panic!("unsupported $ref {r}"));
            let target = root.get("$defs").get(name);
            assert!(!target.is_null(), "unknown $ref {r}");
            resolve(target, root)
        }
        None => node,
    }
}

fn type_name(v: &Json) -> &'static str {
    match v {
        Json::Null => "null",
        Json::Bool(_) => "boolean",
        Json::Num(n) if n.fract() == 0.0 => "integer",
        Json::Num(_) => "number",
        Json::Str(_) => "string",
        Json::Arr(_) => "array",
        Json::Obj(_) => "object",
    }
}

/// The properties a node describes, with those of its `allOf`.
fn known_properties<'a>(node: &'a Json, root: &'a Json, out: &mut Vec<&'a str>) {
    let node = resolve(node, root);
    if let Json::Obj(props) = node.get("properties") {
        out.extend(props.iter().map(|(k, _)| k.as_str()));
    }
    for part in node.get("allOf").as_array() {
        known_properties(part, root, out);
    }
}

/// `strict`: every field of an object must be described (not for the parts of an `allOf`,
/// which describe only some of them).
fn validate(v: &Json, node: &Json, root: &Json, at: &str) -> Result<(), String> {
    validate_in(v, node, root, at, true)
}

fn validate_in(v: &Json, node: &Json, root: &Json, at: &str, strict: bool) -> Result<(), String> {
    let node = resolve(node, root);
    for part in node.get("allOf").as_array() {
        validate_in(v, part, root, at, false)?;
    }
    if let [_, ..] = node.get("anyOf").as_array() {
        let errors: Vec<String> = node.get("anyOf").as_array().iter().filter_map(|n| validate(v, n, root, at).err()).collect();
        if errors.len() == node.get("anyOf").as_array().len() {
            return Err(format!("{at}: matches none of anyOf: {}", errors.join(" | ")));
        }
    }
    if let Some(c) = node.get("const").as_f64().map(Json::Num).or_else(|| node.get("const").as_str().map(|s| Json::Str(s.into()))) {
        if *v != c {
            return Err(format!("{at}: expected {c}, got {v}"));
        }
    }
    if let [_, ..] = node.get("enum").as_array() {
        if !node.get("enum").as_array().contains(v) {
            return Err(format!("{at}: {v} is not one of {}", node.get("enum")));
        }
    }
    let types: Vec<&str> = match node.get("type") {
        Json::Str(t) => vec![t.as_str()],
        Json::Arr(ts) => ts.iter().filter_map(Json::as_str).collect(),
        _ => Vec::new(),
    };
    let t = type_name(v);
    if !types.is_empty() && !types.iter().any(|&w| w == t || (w == "number" && t == "integer")) {
        return Err(format!("{at}: expected {types:?}, got {t} {v}"));
    }
    if let (Some(min), Some(n)) = (node.get("minimum").as_f64(), v.as_f64()) {
        if n < min {
            return Err(format!("{at}: {n} < {min}"));
        }
    }
    if let (Some(max), Some(n)) = (node.get("maximum").as_f64(), v.as_f64()) {
        if n > max {
            return Err(format!("{at}: {n} > {max}"));
        }
    }
    if let (Some(p), Some(s)) = (node.get("pattern").as_str(), v.as_str()) {
        assert_eq!(p, "^[EW][0-9]{3}$", "the validator knows only this pattern");
        let ok = s.len() == 4 && s.starts_with(['E', 'W']) && s[1..].chars().all(|c| c.is_ascii_digit());
        if !ok {
            return Err(format!("{at}: `{s}` is not a code"));
        }
    }
    if let Json::Obj(fields) = v {
        for r in node.get("required").as_array() {
            let r = r.as_str().unwrap();
            if !fields.iter().any(|(k, _)| k == r) {
                return Err(format!("{at}: missing field `{r}`"));
            }
        }
        let mut known = Vec::new();
        known_properties(node, root, &mut known);
        for (k, value) in fields {
            // Every field printed is described (only in object nodes that list properties).
            if strict && !known.is_empty() && !known.contains(&k.as_str()) {
                return Err(format!("{at}: the field `{k}` is not in the schema"));
            }
            let prop = node.get("properties").get(k);
            if !prop.is_null() {
                validate(value, prop, root, &format!("{at}.{k}"))?;
            }
        }
    }
    if let Json::Arr(items) = v {
        let schema = node.get("items");
        if !schema.is_null() {
            for (i, item) in items.iter().enumerate() {
                validate(item, schema, root, &format!("{at}[{i}]"))?;
            }
        }
    }
    Ok(())
}

// ----- check -------------------------------------------------------------------------

fn diagnostics(doc: &Json) -> &[Json] {
    doc.get("diagnostics").as_array()
}

#[test]
fn verify_gives_each_promise_with_its_word() {
    let half = "fn half(n: Int) -> Int\n  requires n % 2 == 0\n  ensures result * 2 == n\n  n // 2\nend\n";
    let dir = folder(
        "verify",
        &[
            ("half.ry", &format!("{half}print(half(4))\nprint(half(int(input())))\n")),
            ("broken.ry", &format!("{half}print(half(3))\n")),
            ("tried.ry", "fn f(n: Int) -> Int\n  ensures result != 7\n  n * n * n * n\nend\n"),
        ],
    );
    let (doc, code) = json(&dir, "en", &["verify", "--format", "json", "half.ry"], "verify");
    assert_eq!((code, doc.get("overall").as_str()), (0, Some("NOT FULLY VERIFIED")));
    let words: Vec<&str> = doc.get("promises").as_array().iter().filter_map(|p| p.get("status").as_str()).collect();
    assert_eq!(words, ["PROVED", "PROVED", "PROVED", "PROVED", "CHECKED"]);
    let (doc, code) = json(&dir, "fr", &["prouver", "broken.ry", "tried.ry", "--format=json"], "verify");
    assert_eq!((code, doc.get("overall").as_str()), (1, Some("BROKEN")));
    assert_eq!(doc.get("files").as_array().len(), 2);
    let broken = doc.get("promises").as_array().iter().find(|p| p.get("status").as_str() == Some("BROKEN")).unwrap();
    assert_eq!(broken.get("values").as_str(), Some("n = 3"));
}

#[test]
fn check_gives_codes_places_and_fixes() {
    let dir = folder(
        "check",
        &[
            ("bad.ry", "x = 3\nprint(pritn)\ny = x > 2 ? \"a\" : \"b\"\n"),
            ("typo.ry", "fn total(xs) = sum(xs)\nprint(totl([1, 2]))\n"),
            ("fine.ry", "print(1 + 2)\n"),
            ("warn.ry", "xs = [1]\nxs.push(2)\nprint(xs)\n"),
        ],
    );
    let (doc, code) = json(&dir, "en", &["check", "--format", "json", "typo.ry", "fine.ry", "warn.ry"], "check");
    assert_eq!(code, 1);
    assert_eq!(doc.get("ok"), &Json::Bool(false));
    let files = doc.get("files").as_array();
    assert_eq!(files.len(), 3);
    assert_eq!(files[1].get("ok"), &Json::Bool(true));
    assert_eq!(files[2].get("warnings").as_u64(), Some(1));
    let d = &diagnostics(&doc)[0];
    assert_eq!(d.get("code").as_str(), Some("E003"));
    assert_eq!(d.get("severity").as_str(), Some("error"));
    assert_eq!(d.get("file").as_str(), Some("typo.ry"));
    assert_eq!(d.get_path(&["range", "start", "line"]).as_u64(), Some(2));
    assert_eq!(d.get_path(&["range", "start", "column"]).as_u64(), Some(7));
    assert_eq!(d.get_path(&["range", "end", "column"]).as_u64(), Some(11));
    let fix = &d.get("fixes").as_array()[0];
    assert_eq!(fix.get("safe"), &Json::Bool(false), "a misspelt name is a guess");
    assert_eq!(fix.get("edits").as_array()[0].get("new_text").as_str(), Some("total"));
    let w = &diagnostics(&doc)[1];
    assert_eq!((w.get("code").as_str(), w.get("severity").as_str()), (Some("W008"), Some("warning")));

    // A syntax error: the parser stops at the first one, with its fix.
    let (doc, code) = json(&dir, "en", &["check", "bad.ry", "--format=json"], "check");
    assert_eq!(code, 1);
    let fix = &diagnostics(&doc)[0].get("fixes").as_array()[0];
    assert_eq!(fix.get("safe"), &Json::Bool(true));
    assert_eq!(fix.get("edits").as_array()[0].get("new_text").as_str(), Some("if x > 2 then \"a\" else \"b\""));
    assert_eq!(doc.get_path(&["summary", "fixable"]).as_u64(), Some(1));

    // Without errors: exit code 0, even with warnings.
    let (doc, code) = json(&dir, "en", &["check", "--format", "json", "fine.ry", "warn.ry"], "check");
    assert_eq!((code, doc.get("ok")), (0, &Json::Bool(true)));

    // A missing file is a diagnostic too, without a place.
    let (doc, code) = json(&dir, "en", &["check", "--format", "json", "nothing.ry"], "check");
    assert_eq!(code, 1);
    assert_eq!(diagnostics(&doc)[0].get("code").as_str(), Some("E017"));
    assert!(diagnostics(&doc)[0].get("range").is_null());
}

#[test]
fn messages_follow_the_language_and_codes_do_not() {
    let dir = folder("lang", &[("a.ry", "print(nme)\n")]);
    let (en, _) = json(&dir, "en", &["check", "--format", "json", "a.ry"], "check");
    let (fr, _) = json(&dir, "fr", &["check", "--format", "json", "a.ry"], "check");
    let (zh, _) = json(&dir, "zh", &["--lang", "zh", "check", "--format", "json", "a.ry"], "check");
    assert_eq!(en.get("language").as_str(), Some("en"));
    assert_eq!(fr.get("language").as_str(), Some("fr"));
    assert_eq!(zh.get("language").as_str(), Some("zh"));
    for doc in [&en, &fr, &zh] {
        assert_eq!(diagnostics(doc)[0].get("code").as_str(), Some("E003"));
        assert_eq!(diagnostics(doc)[0].get("severity").as_str(), Some("error"));
    }
    assert_eq!(diagnostics(&en)[0].get("message").as_str(), Some("unknown name `nme`"));
    assert_eq!(diagnostics(&fr)[0].get("message").as_str(), Some("nom inconnu `nme`"));
}

#[test]
fn a_wrong_format_is_a_usage_error() {
    let dir = folder("usage", &[("a.ry", "print(1)\n")]);
    let out = rythme_in(&dir, "en", &["check", "--format", "xml", "a.ry"]);
    assert_eq!(out.code, 2);
    assert!(out.stderr.contains("`--format` takes `json` or `text`"), "{}", out.stderr);
    assert!(out.stdout.is_empty());
    // Without `--format`, nothing changes: the messages for people.
    let out = rythme_in(&dir, "en", &["check", "a.ry"]);
    assert_eq!((out.code, out.stdout.trim()), (0, "✓ a.ry: no problems found"));
    let out = rythme_in(&dir, "en", &["check", "--format", "text", "a.ry"]);
    assert_eq!((out.code, out.stdout.trim()), (0, "✓ a.ry: no problems found"));
}

// ----- run ----------------------------------------------------------------------------

#[test]
fn run_keeps_the_output_and_the_errors_apart() {
    let dir = folder(
        "run",
        &[
            ("ok.ry", "print(\"hello\")\ndebug(2)\n"),
            ("crash.ry", "fn inv(n) = 1 / n\nprint(\"before\")\nprint(inv(0))\n"),
            ("stop.ry", "print(\"bye\")\nexit(3)\n"),
            ("args.ry", "print(args())\n"),
            ("files.ry", "print(read_file(\"ok.ry\"))\nprint(file_exists(\"ok.ry\"))\n"),
            ("broken.ry", "print(1 +)\n"),
        ],
    );
    let (doc, code) = json(&dir, "en", &["run", "--format", "json", "ok.ry"], "run");
    assert_eq!(code, 0);
    assert_eq!(doc.get("stdout").as_str(), Some("hello\n"));
    assert_eq!(doc.get("stderr").as_str(), Some("[debug ok.ry:2:1] 2\n"));
    assert!(diagnostics(&doc).is_empty());

    let (doc, code) = json(&dir, "en", &["run", "--format", "json", "crash.ry"], "run");
    assert_eq!(code, 1);
    assert_eq!(doc.get("stdout").as_str(), Some("before\n"));
    let d = &diagnostics(&doc)[0];
    assert_eq!(d.get("code").as_str(), Some("E008"));
    assert_eq!(d.get("trace").as_array()[0].get("function").as_str(), Some("inv"));

    let (doc, code) = json(&dir, "en", &["run", "--format", "json", "stop.ry"], "run");
    assert_eq!((code, doc.get("stdout").as_str()), (3, Some("bye\n")));

    let (doc, _) = json(&dir, "en", &["run", "--seed", "4", "--format", "json", "args.ry", "a", "--format"], "run");
    assert_eq!(doc.get("stdout").as_str(), Some("[\"a\" \"--format\"]\n"));

    let (doc, code) = json(&dir, "en", &["run", "--format", "json", "broken.ry"], "run");
    assert_eq!((code, diagnostics(&doc)[0].get("code").as_str()), (1, Some("E001")));

    // In the sandbox, a program cannot see the files.
    let (doc, code) = json(&dir, "en", &["run", "--sandbox", "--format", "json", "files.ry"], "run");
    assert_eq!(code, 0);
    let out = doc.get("stdout").as_str().unwrap();
    assert!(out.starts_with("Err(\"`read_file` is not available in the sandbox"), "{out}");
    assert!(out.ends_with("\nfalse\n"), "{out}");
    let out = rythme_in(&dir, "en", &["run", "--sandbox", "files.ry"]);
    assert!(out.stdout.contains("not available in the sandbox"), "{}", out.stdout);
    let out = rythme_in(&dir, "en", &["run", "files.ry"]);
    assert!(out.stdout.starts_with("Ok(\"print"), "{}", out.stdout);
}

// ----- test ---------------------------------------------------------------------------

#[test]
fn test_reports_each_test() {
    let dir = folder(
        "test",
        &[
            ("math_test.ry", "fn add(a, b) = a + b\ntest \"adds\" = assert_eq(add(1, 2), 3)\ntest \"wrong\" = assert_eq(add(1, 2), 4)\n"),
            ("good_test.ry", "test \"fine\" = assert(true)\n"),
            ("broken_test.ry", "test \"x\" = assert_eq(1, \n"),
        ],
    );
    let (doc, code) = json(&dir, "en", &["test", "--format", "json", "math_test.ry"], "test");
    assert_eq!(code, 1);
    assert_eq!(doc.get_path(&["summary", "tests"]).as_u64(), Some(2));
    assert_eq!(doc.get_path(&["summary", "failed"]).as_u64(), Some(1));
    let tests = doc.get("tests").as_array();
    assert_eq!(tests[0].get("passed"), &Json::Bool(true));
    assert!(tests[0].get("failure").is_null());
    assert_eq!(tests[1].get("name").as_str(), Some("wrong"));
    assert_eq!(tests[1].get_path(&["failure", "code"]).as_str(), Some("E015"));
    assert_eq!(tests[1].get_path(&["failure", "notes"]).as_array()[0].as_str(), Some("got:      3\nexpected: 4"));

    let (doc, code) = json(&dir, "en", &["test", "good_test.ry", "--format", "json", "--filter", "fine"], "test");
    assert_eq!((code, doc.get("ok")), (0, &Json::Bool(true)));

    let (doc, code) = json(&dir, "en", &["test", "--format", "json", "."], "test");
    assert_eq!(code, 1);
    assert_eq!(doc.get_path(&["summary", "files"]).as_u64(), Some(3));
    assert_eq!(doc.get_path(&["summary", "broken_files"]).as_u64(), Some(1));
    assert!(diagnostics(&doc).iter().any(|d| d.get("code").as_str() == Some("E001")));

    let out = rythme_in(&dir, "en", &["test", "--format", "json", "--watch", "good_test.ry"]);
    assert_eq!(out.code, 2);
}

// ----- explain and help -------------------------------------------------------------

#[test]
fn explain_and_help_describe_everything() {
    let dir = folder("help", &[]);
    let (doc, code) = json(&dir, "en", &["explain", "E005", "--format", "json"], "explain_one");
    assert_eq!(code, 0);
    assert_eq!(doc.get("title").as_str(), Some("Wrong kind of value"));
    assert!(doc.get("explanation").as_str().unwrap().starts_with("E005 — Wrong kind of value"));
    let (doc, _) = json(&dir, "fr", &["explain", "--format", "json", "w001"], "explain_one");
    assert_eq!(doc.get("code").as_str(), Some("W001"));
    assert_eq!(doc.get("severity").as_str(), Some("warning"));
    let (doc, _) = json(&dir, "en", &["explain", "--format", "json"], "explain_all");
    assert_eq!(doc.get("codes").as_array().len(), rythme::help::CODES.len());
    assert_eq!(rythme_in(&dir, "en", &["explain", "--format", "json", "E999"]).code, 2);

    let (doc, _) = json(&dir, "en", &["help", "--format", "json"], "help_all");
    let names: Vec<&str> = doc.get("builtins").as_array().iter().filter_map(|b| b.get("name").as_str()).collect();
    let all: Vec<&str> = rythme::builtins::BUILTINS.iter().map(|b| b.name).collect();
    assert_eq!(names, all, "every built-in function, in order");
    assert!(doc.get("keywords").as_array().iter().any(|k| k.get("word").as_str() == Some("match")));

    let (doc, _) = json(&dir, "en", &["help", "upper", "--format", "json"], "help_one");
    assert_eq!(doc.get("kind").as_str(), Some("builtin"));
    assert_eq!(doc.get_path(&["builtin", "name"]).as_str(), Some("upper"));
    // Each function has one name since Rythme 2.0: the field stays, empty.
    assert!(doc.get_path(&["builtin", "aliases"]).as_array().is_empty());
    let (doc, _) = json(&dir, "en", &["help", "--format", "json", "print"], "help_one");
    assert!(doc.get_path(&["builtin", "max_args"]).is_null());
    let (doc, _) = json(&dir, "en", &["help", "--format", "json", "fn"], "help_one");
    assert_eq!(doc.get("kind").as_str(), Some("keyword"));
    let (doc, _) = json(&dir, "en", &["help", "--format", "json", "E003"], "help_one");
    assert_eq!(doc.get("kind").as_str(), Some("code"));
    let (doc, _) = json(&dir, "en", &["help", "--format", "json", "lists"], "help_one");
    assert_eq!(doc.get("kind").as_str(), Some("topic"));
    let (doc, code) = json(&dir, "en", &["help", "--format", "json", "lenght"], "help_one");
    assert_eq!((code, doc.get("kind").as_str()), (2, Some("unknown")));
    assert!(doc.get("message").as_str().unwrap().contains("`len`"));
}

#[test]
fn the_schema_knows_every_code_and_language() {
    let schema = schema();
    let langs = schema.get_path(&["$defs", "head", "properties", "language", "enum"]).as_array();
    let codes: Vec<&str> = rythme::lang::LANGUAGES.iter().map(|l| l.code).collect();
    assert_eq!(langs.iter().filter_map(Json::as_str).collect::<Vec<_>>(), codes);
    // Every definition is reachable from the top.
    let tops: Vec<&str> = schema.get("anyOf").as_array().iter().filter_map(|r| r.get("$ref").as_str()).collect();
    for name in ["check", "verify", "run", "test", "fix_report", "explain_one", "explain_all", "help_all", "help_one", "search", "info"] {
        assert!(tops.contains(&format!("#/$defs/{name}").as_str()), "{name}");
    }
}

// ----- search and info ----------------------------------------------------------------

#[test]
fn search_and_info_describe_the_packages_of_the_index() {
    let entry = |name: &str, description: &str, more: &str| {
        format!(
            "name = \"{name}\"\ndescription = \"{description}\"\nrepository = \"https://example.com/{name}\"\nlicense = \"MIT\"\nkeywords = [\"math\"]\n\n[[version]]\nversion = \"1.0.0\"\ntag = \"v1.0.0\"\ncommit = \"{}\"\nchecksum = \"sha256:{}\"\n{more}",
            "a".repeat(40),
            "b".repeat(64)
        )
    };
    let dir = folder("index", &[]);
    std::fs::create_dir_all(dir.join("packages")).unwrap();
    let yanked = "\n[[version]]\nversion = \"1.1.0\"\ntag = \"v1.1.0\"\ncommit = \"".to_string()
        + &"c".repeat(40)
        + "\"\nchecksum = \"sha256:"
        + &"d".repeat(64)
        + "\"\nyanked = \"a bug\"\n";
    std::fs::write(dir.join("packages/mathlib.toml"), entry("mathlib", "Vectors and numbers", &yanked)).unwrap();
    std::fs::write(dir.join("packages/geometry.toml"), entry("geometry", "Shapes", "")).unwrap();
    std::fs::write(dir.join("packages/broken.toml"), "name = \n").unwrap();
    let index = dir.join("packages").parent().unwrap().to_path_buf();
    let envs: &[(&str, &Path)] = &[("RYTHME_INDEX", &index)];

    let (doc, code) = json_env(&dir, "en", &["search", "vectors", "--format", "json"], "search", envs);
    assert_eq!(code, 0);
    assert_eq!(doc.get("command").as_str(), Some("search"));
    assert_eq!(doc.get_path(&["index", "updated"]), &Json::Null, "a folder has no copy");
    let packages = doc.get("packages").as_array();
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].get("name").as_str(), Some("mathlib"));
    assert_eq!(packages[0].get("version").as_str(), Some("1.0.0"), "1.1.0 is withdrawn");
    // One file of the index could not be read: a warning, not an error.
    assert_eq!(doc.get("diagnostics").as_array().len(), 1);
    assert_eq!(doc.get("diagnostics").as_array()[0].get("severity").as_str(), Some("warning"));
    let (doc, _) = json_env(&dir, "fr", &["search", "--format", "json"], "search", envs);
    assert_eq!(doc.get("packages").as_array().len(), 2);
    assert_eq!(doc.get("query").as_array().len(), 0);

    let (doc, code) = json_env(&dir, "en", &["info", "mathlib", "--format", "json"], "info", envs);
    assert_eq!(code, 0);
    let versions = doc.get_path(&["package", "versions"]).as_array();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0].get("version").as_str(), Some("1.1.0"));
    assert_eq!(versions[0].get("yanked").as_str(), Some("a bug"));
    assert_eq!(versions[1].get("yanked"), &Json::Null);
    let (doc, code) = json_env(&dir, "en", &["info", "mathlab", "--format", "json"], "info", envs);
    assert_eq!(code, 1);
    assert_eq!(doc.get("package"), &Json::Null);
    let d = &doc.get("diagnostics").as_array()[0];
    assert_eq!(d.get("code").as_str(), Some("E025"));
    assert_eq!(d.get("help").as_array()[0].as_str(), Some("did you mean `mathlib`?"));
    // No index at all: still one document.
    let nowhere = dir.join("nowhere");
    let (doc, code) = json_env(&dir, "en", &["search", "--format", "json"], "search", &[("RYTHME_INDEX", &nowhere)]);
    assert_eq!(code, 1);
    assert_eq!(doc.get("index"), &Json::Null);
    assert!(doc.get("diagnostics").as_array()[0].get("message").as_str().unwrap().contains("is not a package index"));
}

// ----- fix ----------------------------------------------------------------------------

/// Code with habits from other languages, and the code `rythme fix` makes of it.
const FIXED: &[(&str, &str)] = &[
    ("print(true && false)\n", "print(true and false)\n"),
    ("print(true || not false)\n", "print(true or not false)\n"),
    ("print(!true)\n", "print(not true)\n"),
    ("print(1 === 1)\n", "print(1 == 1)\n"),
    ("print(1 <> 2)\n", "print(1 != 2)\n"),
    ("let x = 1\nvar y = 2\nconst z = 3\nprint(x + y + z)\n", "x = 1\ny = 2\nz = 3\nprint(x + y + z)\n"),
    ("def double(x)\n  x * 2\nend\nprint(double(2))\n", "fn double(x)\n  x * 2\nend\nprint(double(2))\n"),
    ("x = 3\nprint(x > 2 ? \"big\" : \"small\")\n", "x = 3\nprint(if x > 2 then \"big\" else \"small\")\n"),
    (
        "x = 3\ny = if x > 2 then 1 elif x > 1 then 2 else 3\nprint(y)\n",
        "x = 3\ny = if x > 2 then 1 else if x > 1 then 2 else 3\nprint(y)\n",
    ),
    ("n = true\nprint(\"n = \" + n)\n", "n = true\nprint(\"n = {n}\")\n"),
    ("n = true\nprint(n + \" items\")\n", "n = true\nprint(\"{n} items\")\n"),
    ("name = \"Ada\"\nprint(f\"hi {name}\")\n", "name = \"Ada\"\nprint(\"hi {name}\")\n"),
    ("name = \"Ada\"\nprint(\"hi %s\" % name)\n", "name = \"Ada\"\nprint(\"hi {name}\")\n"),
    ("f = x => x + 1\nprint(f(2))\n", "f = fn(x) = x + 1\nprint(f(2))\n"),
    ("add = (a, b) => a + b\nprint(add(1, 2))\n", "add = fn(a b) = a + b\nprint(add(1, 2))\n"),
    ("f = lambda x: x * 2\nprint(f(2))\n", "f = fn(x) = x * 2\nprint(f(2))\n"),
    ("print(True, False)\n", "print(true, false)\n"),
    ("print(str(3))\n", "print(text(3))\n"),
    ("xs = [1]\nprint(xs.append(2))\n", "xs = [1]\nprint(xs.push(2))\n"),
    ("console.log(\"hi\")\n", "print(\"hi\")\n"),
    ("x = 1\nif x > 0:\n  print(x)\nelse\n  print(0)\n", "x = 1\nif x > 0 then\n  print(x)\nelse\n  print(0)\n"),
    ("fn area(r: float) = r * r\nprint(area(2.0))\n", "fn area(r: Float) = r * r\nprint(area(2.0))\n"),
    ("double = (x) -> x * 2\nprint(double(2))\n", "double = fn(x) = x * 2\nprint(double(2))\n"),
    ("print([1, 2].map(|x| x * 2))\n", "print([1, 2].map(fn(x) = x * 2))\n"),
    ("print([1, 2].map { x -> x * 2 })\n", "print([1, 2].map(fn(x) = x * 2))\n"),
    ("x = 3.14159\nprint(f\"{x:.2f}\")\n", "x = 3.14159\nprint(\"{text(x 2)}\")\n"),
    ("print(Math.sqrt(4), math.abs(-1))\n", "print(sqrt(4), abs(-1))\n"),
    (
        "xs = [1, 2, 3]\nprint(xs[1:], xs[:2], xs[0:1], xs[-2:])\n",
        "xs = [1, 2, 3]\nprint(drop(xs 1), take(xs 2), slice(xs 0 1), slice(xs -2))\n",
    ),
    ("print(1 ~= 2)\n", "print(1 != 2)\n"),
    ("p = {name = \"Ada\", age = 36}\nprint(p)\n", "p = {name: \"Ada\", age: 36}\nprint(p)\n"),
    ("print([1, 2].reduce(:+))\n", "print([1, 2].sum)\n"),
];

/// Habits from other languages that have no exact fix: the message says what to write.
const HINTS: &[(&str, &str)] = &[
    ("print(\"a\", end=\"\")\n", "`print` always goes to the next line: build the whole line first"),
    ("print(round(2.5, digits=1))\n", "Rythme has no named arguments (`name=value`)"),
    ("n = 0\nfn up()\n  n = n + 1\nend\nup()\n", "make the new value the last line of `up`, and keep it where you call it"),
    ("xs = [1]\nlen(xs)[0] = 2\n", "a call or a value written in the code is not changed"),
    ("each([1] fn(x)\n  break\nend)\n", "use a loop, which `break` leaves"),
    ("for x in [1] do\n  break if x > 1\nend\n", "write the condition first: `if x > 1 then break`"),
    ("print(yield)\n", "Rythme has no generators"),
    ("x = 1\ncase x\nwhen 1 then 2\nend\n", "use `match`"),
    ("print(\"%d items\" % 3)\n", "to put values in a text, use braces"),
    ("if x > 2\n  1\nelse\n  2\nend\n", "on several lines, `if` is written:"),
];

#[test]
fn messages_say_what_to_write_instead() {
    let dir = folder("hints", &[]);
    for (code, help) in HINTS {
        std::fs::write(dir.join("a.ry"), code).unwrap();
        let out = rythme_in(&dir, "en", &["check", "a.ry"]);
        assert_eq!(out.code, 1, "{code}");
        assert!(out.stderr.contains(help), "for:\n{code}\nexpected the help {help:?} in:\n{}", out.stderr);
    }
    // The misleading help about `==` is gone where `=` names an argument or a field.
    std::fs::write(dir.join("a.ry"), "p = {name = 1}\n").unwrap();
    let out = rythme_in(&dir, "en", &["check", "a.ry"]);
    assert!(!out.stderr.contains("`==`") && out.stderr.contains("written with `:`"), "{}", out.stderr);
}

#[test]
fn fix_corrects_the_habits_of_other_languages() {
    for (i, (before, after)) in FIXED.iter().enumerate() {
        let dir = folder(&format!("fix{i}"), &[("a.ry", before)]);
        let out = rythme_in(&dir, "en", &["fix", "a.ry"]);
        let fixed = std::fs::read_to_string(dir.join("a.ry")).unwrap();
        assert_eq!(fixed, *after, "fixing:\n{before}\nstdout:\n{}\nstderr:\n{}", out.stdout, out.stderr);
        assert_eq!(out.code, 0, "fixing:\n{before}\n{}{}", out.stdout, out.stderr);
        // The fixed code runs, and fixing again changes nothing.
        let run = rythme_in(&dir, "en", &["a.ry"]);
        assert_eq!(run.code, 0, "{after}\n{}", run.stderr);
        let again = rythme_in(&dir, "en", &["fix", "a.ry"]);
        assert_eq!(again.stdout.trim(), "a.ry: nothing to fix");
        assert_eq!(std::fs::read_to_string(dir.join("a.ry")).unwrap(), *after);
    }
}

#[test]
fn fix_applies_guesses_only_when_asked() {
    let dir = folder("guess", &[("a.ry", "print(pritn)\nx = null\nprint(x)\n")]);
    let out = rythme_in(&dir, "en", &["fix", "a.ry"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stdout.contains("a.ry: nothing to fix; 1 error(s) and 0 warning(s) left"), "{}", out.stdout);
    let (doc, code) = json(&dir, "en", &["fix", "--all", "--dry-run", "--format", "json", "a.ry"], "fix_report");
    assert_eq!(code, 1, "with --dry-run, a change to make is exit code 1");
    let file = &doc.get("files").as_array()[0];
    assert_eq!(file.get("changed"), &Json::Bool(true));
    assert_eq!(file.get("written"), &Json::Bool(false));
    assert_eq!(
        file.get("diff").as_str(),
        Some("--- a.ry\n+++ a.ry\n@@ -1,3 +1,3 @@\n-print(pritn)\n-x = null\n+print(print)\n+x = None\n print(x)\n")
    );
    assert_eq!(std::fs::read_to_string(dir.join("a.ry")).unwrap(), "print(pritn)\nx = null\nprint(x)\n", "--dry-run writes nothing");
    let out = rythme_in(&dir, "en", &["fix", "--dry-run", "--all", "a.ry"]);
    assert!(out.stdout.starts_with("--- a.ry\n+++ a.ry\n@@ -1,3 +1,3 @@\n-print(pritn)\n"), "{}", out.stdout);
    assert!(out.stdout.contains("\na.ry: 2 fix(es) to apply; 0 error(s) and 1 warning(s) left"), "{}", out.stdout);

    let (doc, code) = json(&dir, "en", &["fix", "--all", "--format", "json", "a.ry"], "fix_report");
    assert_eq!(code, 0);
    assert_eq!(doc.get("files").as_array()[0].get("applied").as_array().len(), 2);
    assert_eq!(std::fs::read_to_string(dir.join("a.ry")).unwrap(), "print(print)\nx = None\nprint(x)\n");
}

#[test]
fn fix_adds_a_missing_use() {
    let dir = folder("use", &[("geometry.ry", "fn area(r) = r * r\n"), ("main.ry", "# Areas.\nprint(area(2))\n")]);
    let out = rythme_in(&dir, "en", &["fix", "main.ry"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(std::fs::read_to_string(dir.join("main.ry")).unwrap(), "use geometry\n# Areas.\nprint(geometry.area(2))\n");
    assert_eq!(rythme_in(&dir, "en", &["main.ry"]).stdout, "4\n");
}

#[test]
fn fix_needs_a_file() {
    let dir = folder("fixusage", &[]);
    assert_eq!(rythme_in(&dir, "en", &["fix"]).code, 2);
    assert_eq!(rythme_in(&dir, "en", &["fix", "--bad", "a.ry"]).code, 2);
    let out = rythme_in(&dir, "en", &["fix", "missing.ry"]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains("error[E017]"), "{}", out.stderr);
}

/// A problem of a file that others use is given once in the document.
#[test]
fn a_problem_of_a_used_file_is_given_once() {
    let dir = folder(
        "once",
        &[("lib.ry", "center = 1\n"), ("a.ry", "use lib\nprint(lib.center)\n"), ("b.ry", "use lib\nprint(lib.center)\nprint(nope)\n")],
    );
    let (doc, code) = json(&dir, "en", &["check", "--format", "json", "."], "check");
    assert_eq!(code, 1);
    let codes: Vec<&str> = doc.get("diagnostics").as_array().iter().filter_map(|d| d.get("code").as_str()).collect();
    assert_eq!(codes, ["W003", "E003"], "{doc}");
    assert_eq!(doc.get_path(&["summary", "warnings"]).as_u64(), Some(1));
    // Each file still says what is found when it is checked.
    let warnings: Vec<_> = doc.get("files").as_array().iter().map(|f| f.get("warnings").as_u64().unwrap()).collect();
    assert_eq!(warnings, [1, 1, 1], "{doc}");
    let _ = std::fs::remove_dir_all(&dir);
}

// ----- rythme profile --------------------------------------------------------------

/// The profile of a program as JSON: `(document, exit code)`.
#[track_caller]
fn profile(name: &str, code: &str, args: &[&str]) -> (Json, i32) {
    let dir = folder(&format!("profile-{name}"), &[("p.ry", code)]);
    let mut all = vec!["profile", "--format", "json", "p.ry"];
    all.extend(args);
    let (doc, code) = json(&dir, "en", &all, "profile");
    let seconds = |v: &Json, key: &str| v.get(key).as_f64().expect(key);
    let whole = seconds(&doc, "measured_seconds");
    let funcs = doc.get("functions").as_array();
    // The time of the program is shared between its functions, and nothing takes more than all of it.
    let own: f64 = funcs.iter().map(|f| seconds(f, "own_seconds")).sum();
    assert!((own - whole).abs() < 1e-4, "{own} is not {whole}:\n{doc}");
    for f in funcs {
        assert!(seconds(f, "own_seconds") <= seconds(f, "seconds") + 2e-6 && seconds(f, "seconds") <= whole + 2e-6, "{f}\n{doc}");
    }
    for l in doc.get("lines").as_array() {
        assert!(seconds(l, "seconds") <= whole + 2e-6, "{l}\n{doc}");
    }
    (doc, code)
}

/// How many times the function was called, and how many calls start on the line.
#[track_caller]
fn calls(doc: &Json, name: &str) -> u64 {
    let found = doc.get("functions").as_array().iter().find(|f| f.get("name").as_str() == Some(name));
    found.unwrap_or_else(|| panic!("no function {name}:\n{doc}")).get("calls").as_u64().expect("a number")
}

#[track_caller]
fn from_line(doc: &Json, line: u64) -> u64 {
    let found = doc.get("lines").as_array().iter().find(|l| l.get("line").as_u64() == Some(line));
    found.unwrap_or_else(|| panic!("no line {line}:\n{doc}")).get("calls").as_u64().expect("a number")
}

#[test]
fn profile_counts_every_call() {
    let (doc, code) = profile("fib", "fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)\nprint(fib(10))\n", &[]);
    assert_eq!((code, doc.get("stdout").as_str()), (0, Some("55\n")));
    assert_eq!((calls(&doc, "fib"), calls(&doc, "print"), from_line(&doc, 1), from_line(&doc, 2)), (177, 1, 176, 2));
    // A call in tail position takes the place of its caller; a value built is not a call.
    let program = "type T = N | T(l r)\n\nfn count(0 acc) = acc\nfn count(n acc) = count(n - 1 acc + 1)\nfn even(n) = if n == 0 then true else odd(n - 1)\n\
                   fn odd(n) = if n == 0 then false else even(n - 1)\nfn tree(0) = N\nfn tree(n) = T(tree(n - 1) tree(n - 1))\n\
                   xs = [count(5000 0) even(1001)]\ntree(6)\nys = map(1..30 fn(x) = xs)\n";
    let (doc, code) = profile("tail", program, &[]);
    assert_eq!(code, 0, "{doc}");
    let found = ["count", "even", "odd", "tree", "map"].map(|f| calls(&doc, f));
    assert_eq!(found, [5001, 501, 501, 127, 1], "{doc}");
    assert_eq!((from_line(&doc, 4), from_line(&doc, 9), from_line(&doc, 11)), (5000, 2, 31), "{doc}");
    let nameless = doc.get("functions").as_array().iter().find(|f| f.get("name").is_null() && f.get("kind").as_str() == Some("function"));
    assert_eq!(nameless.expect("fn(x) = xs").get("calls").as_u64(), Some(30));
}

#[test]
fn profile_keeps_the_exit_code_and_the_error() {
    let (doc, code) = profile("error", "fn f(n) = if n == 0 then 1 / 0 else 1 + f(n - 1)\nprint(\"a\")\nf(3)\n", &[]);
    assert_eq!((code, calls(&doc, "f"), doc.get("stdout").as_str()), (1, 4, Some("a\n")));
    assert_eq!(doc.get("diagnostics").as_array()[0].get("code").as_str(), Some("E008"));
    let (doc, code) = profile("exit", "fn f(n) = if n == 0 then exit(7) else f(n - 1) + 0\nf(3)\n", &[]);
    assert_eq!((code, calls(&doc, "f"), calls(&doc, "exit")), (7, 4, 1));
    let (doc, code) = profile("args", "print(args())\n", &["--seed", "x"]);
    assert_eq!((code, doc.get("stdout").as_str()), (0, Some("[\"--seed\" \"x\"]\n")));
    // The program does not run: its errors are in the document.
    let (doc, code) = profile("broken", "print(nothing_here)\n", &[]);
    assert_eq!((code, doc.get("functions").as_array().len(), doc.get("diagnostics").as_array().len()), (1, 1, 1));
}

/// The lists and the dicts change where they are under `profile` too, so
/// that it shows the time of the program and not another one.
#[test]
fn profile_does_not_change_how_a_program_runs() {
    let program = "n = 40000\nxs = map(1..n fn(_) = 0)\nfor i in 0..n - 1 do xs = set_at(xs i i)\nd = dict()\nfor i in 1..n do d = put(d i i)\n\
                   fn f(n)\n  ys = map(1..n fn(_) = 0)\n  for i in 0..n - 1 do ys = ys.set_at(i i)\n  for i in 0..n - 1 do ys[i] += 1\n  sum(ys)\nend\nprint(sum(xs) len(d) f(n))\n";
    let start = std::time::Instant::now();
    let (doc, code) = profile("in-place", program, &[]);
    assert_eq!((code, doc.get("stdout").as_str()), (0, Some("799980000 40000 800020000\n")));
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

/// The examples print the same with `rythme profile` as with `rythme run`.
#[test]
fn profile_runs_the_examples_as_run_does() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let names = [
        "fibonacci.ry",
        "loops.ry",
        "library.ry",
        "genetic.ry",
        "pathfinding.ry",
        "tictactoe.ry",
        "tree.ry",
        "results.ry",
        "kmeans.ry",
        "report.ry",
    ];
    for name in names {
        let expected = std::fs::read_to_string(dir.join(name).with_extension("out")).unwrap();
        let r = rythme_in(&dir, "en", &["profile", name]);
        assert_eq!((r.code, r.stdout.replace("\r\n", "\n")), (0, expected.replace("\r\n", "\n")), "{name}: {}", r.stderr);
    }
}

#[test]
fn profile_shows_a_report_for_people() {
    let program = "fn slow(n)\n  total = 0\n  for i in 1..n do\n    total += i % 7\n  end\n  total\nend\n\nprint(slow(200000))\n";
    let dir = folder("profile-text", &[("p.ry", program)]);
    let r = rythme_in(&dir, "en", &["profile", "p.ry"]);
    assert_eq!((r.code, r.stdout.as_str()), (0, "599997\n"), "{}", r.stderr);
    let lines: Vec<&str> = r.stderr.lines().collect();
    assert!(lines[1].starts_with("Time of the program: ") && lines[1].ends_with(" ms"), "{}", r.stderr);
    assert!(lines[3].starts_with("  function"), "{}", r.stderr);
    assert!(lines[4].starts_with("  slow") && lines[4].ends_with("p.ry:1"), "{}", r.stderr);
    assert!(r.stderr.contains("p.ry:3") && r.stderr.contains("for i in 1..n do"), "{}", r.stderr);
    let r = rythme_in(&dir, "fr", &["profiler", "p.ry"]);
    assert!(r.stderr.contains("Temps du programme : ") && r.stderr.contains("temps propre"), "{}", r.stderr);
    assert_eq!(rythme_in(&dir, "en", &["profile", "nowhere.ry"]).code, 1);
    let r = rythme_in(&dir, "en", &["profile", "--watch", "p.ry"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("it has no `--watch`"), "{}", r.stderr);
}

#[test]
fn bench_measures_and_compares_programs() {
    let slow = "total = 0\nfor i in 1..400000 do total += i end\nprint(total)\n";
    let dir = folder(
        "bench",
        &[
            ("slow.ry", slow),
            ("fast.ry", "print(sum(1..400000))\n"),
            ("words.ry", "print(args())\nexit(if len(args()) == 0 then 3 else 0)\n"),
            ("broken.ry", "print(nothing_here)\n"),
            ("large.ry", "for i in 1..40000 do\n  print(i)\n  debug(i)\nend\n"),
            ("not.json", "{\"command\":\"run\"}"),
        ],
    );
    let (doc, code) = json(&dir, "en", &["bench", "--format", "json", "--runs", "7", "slow.ry", "fast.ry"], "bench");
    let rows = doc.get("programs").as_array();
    assert_eq!((code, rows.len()), (0, 2), "{doc}");
    for r in rows {
        let [low, median, high] = ["low_seconds", "median_seconds", "high_seconds"].map(|k| r.get(k).as_f64().expect(k));
        assert!(0.0 < low && low <= median && median <= high, "{r}");
        assert_eq!((r.get("runs").as_array().len(), r.get("same_output").as_bool()), (7, Some(true)), "{r}");
        assert!(r.get("median_seconds_before").is_null() && r.get("native").as_bool() == Some(false), "{r}");
    }

    // Compared with a report kept before, where they took no time, then a very long one.
    let kept = |name: &str, seconds: f64| {
        let row = format!(
            "{{\"file\":\"fast.ry\",\"native\":false,\"median_seconds\":{seconds},\"low_seconds\":{seconds},\"high_seconds\":{seconds}}}"
        );
        std::fs::write(dir.join(name), format!("{{\"command\":\"bench\",\"programs\":[{row}]}}")).unwrap();
    };
    kept("short.json", 0.000001);
    kept("long.json", 1000.0);
    let r = rythme_in(&dir, "en", &["bench", "--runs=2", "--against", "short.json", "fast.ry"]);
    assert!(r.code == 1 && r.stdout.contains(" times slower (before: "), "{}{}", r.stdout, r.stderr);
    let r = rythme_in(&dir, "fr", &["mesurer", "--runs=2", "--against=long.json", "fast.ry", "slow.ry"]);
    assert!(r.code == 0 && r.stdout.contains(" fois plus rapide (avant : ") && r.stdout.contains("pas mesuré avant"), "{}", r.stdout);

    // The words after `--` go to the program; what it prints is not shown, nor in the way.
    let r = rythme_in(&dir, "en", &["bench", "--runs", "1", "words.ry", "large.ry", "--", "--runs", "x"]);
    assert_eq!((r.code, r.stderr.as_str()), (0, ""), "{}", r.stdout);
    assert!(r.stdout.contains("\nOne run of each"), "{}", r.stdout);
    assert!(r.stdout.ends_with("These programs do not print the same thing.\n"), "{}", r.stdout);

    // Nothing to measure.
    let r = rythme_in(&dir, "en", &["bench", "words.ry"]);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.contains("`words.ry` stops with an error"), "{}", r.stderr);
    let r = rythme_in(&dir, "en", &["bench", "slow.ry", "broken.ry"]);
    assert!(r.code == 1 && r.stdout.is_empty() && r.stderr.matches("error[E").count() == 1, "{}", r.stderr);
    assert_eq!(rythme_in(&dir, "en", &["bench", "nowhere.ry"]).code, 1);
    for wrong in [
        &["bench"][..],
        &["bench", "--runs", "0", "slow.ry"],
        &["bench", "--faster", "slow.ry"],
        &["bench", "--against", "not.json", "slow.ry"],
    ] {
        let r = rythme_in(&dir, "en", wrong);
        assert!(r.code == 2 && r.stdout.is_empty() && !r.stderr.is_empty(), "{wrong:?}: {} {}", r.code, r.stderr);
    }
}
