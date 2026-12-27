//! Projects and packages: `rythme new`, `rythme.toml`, `rythme install` with
//! dependencies from local git repositories and folders, `rythme.lock`,
//! `use package/file`, and the commands without a file at the root of a
//! project.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Run {
    stdout: String,
    stderr: String,
    code: i32,
}

/// A folder removed at the end of the test.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("rythme-projects-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Temp(dir.canonicalize().unwrap())
    }

    fn path(&self, p: &str) -> PathBuf {
        self.0.join(p)
    }

    fn write(&self, files: &[(&str, &str)]) {
        for (p, text) in files {
            let path = self.path(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    fn read(&self, p: &str) -> String {
        std::fs::read_to_string(self.path(p)).unwrap()
    }

    /// The folder where `rythme install` keeps the packages of this test.
    fn home(&self) -> PathBuf {
        self.path("home")
    }

    /// Runs `rythme` in the folder `dir`, with its own `RYTHME_HOME`.
    fn rythme(&self, lang: &str, dir: &str, args: &[&str]) -> Run {
        let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(args)
            .current_dir(self.path(dir))
            .env("RYTHME_LANG", lang)
            .env("NO_COLOR", "1")
            .env("RYTHME_HOME", self.home())
            .output()
            .expect("run rythme");
        // Paths are shown with `\` on Windows; the tests compare them with `/`.
        let text = |bytes: &[u8]| {
            let s = String::from_utf8_lossy(bytes).replace("\r\n", "\n");
            if cfg!(windows) {
                s.replace('\\', "/")
            } else {
                s
            }
        };
        Run { stdout: text(&out.stdout), stderr: text(&out.stderr), code: out.status.code().unwrap_or(-1) }
    }

    /// A git repository in `dir` with these files, committed.
    fn repo(&self, dir: &str, files: &[(&str, &str)]) -> String {
        std::fs::create_dir_all(self.path(dir)).unwrap();
        git(&self.path(dir), &["init", "--quiet"]);
        self.commit(dir, files)
    }

    /// Writes these files in the repository `dir` and commits them; gives the commit.
    fn commit(&self, dir: &str, files: &[(&str, &str)]) -> String {
        let files: Vec<(String, &str)> = files.iter().map(|(p, t)| (format!("{dir}/{p}"), *t)).collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
        self.write(&files);
        let repo = self.path(dir);
        git(&repo, &["add", "--all"]);
        git(&repo, &["commit", "--quiet", "--message", "work"]);
        git(&repo, &["rev-parse", "HEAD"])
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        if std::fs::remove_dir_all(&self.0).is_err() {
            // git marks some of its files read-only on Windows.
            make_writable(&self.0);
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn make_writable(p: &Path) {
    if let Ok(meta) = std::fs::symlink_metadata(p) {
        let mut perms = meta.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        let _ = std::fs::set_permissions(p, perms);
        if meta.is_dir() {
            for e in std::fs::read_dir(p).into_iter().flatten().flatten() {
                make_writable(&e.path());
            }
        }
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "init.defaultBranch=main", "-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git is needed by these tests");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A path written in `rythme.toml`, with `/` on every system.
fn toml_path(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

#[track_caller]
fn ok(r: &Run) {
    assert_eq!(r.code, 0, "stdout:\n{}\nstderr:\n{}", r.stdout, r.stderr);
}

#[test]
fn a_new_project_runs_tests_checks_formats_and_documents_itself() {
    for lang in ["en", "fr", "es", "de", "pt", "zh", "it", "ja"] {
        let t = Temp::new(&format!("new-{lang}"));
        let r = t.rythme(lang, "", &["new", "hello"]);
        ok(&r);
        let (lib, test) = match lang {
            "fr" => ("src/salutation.ry", "tests/salutation_test.ry"),
            "es" => ("src/saludo.ry", "tests/saludo_test.ry"),
            "de" => ("src/gruss.ry", "tests/gruss_test.ry"),
            "pt" => ("src/saudacao.ry", "tests/saudacao_test.ry"),
            _ => ("src/greeting.ry", "tests/greeting_test.ry"),
        };
        for f in ["rythme.toml", "src/main.ry", lib, test, "README.md", ".gitignore", "AGENTS.md"] {
            assert!(t.path("hello").join(f).is_file(), "{lang}: {f} is missing");
            assert!(r.stdout.contains(&format!("hello/{f}")), "{lang}: {}", r.stdout);
        }
        assert!(t.read("hello/rythme.toml").contains("name = \"hello\"\nversion = \"0.1.0\"\nentry = \"src/main.ry\""));
        let r = t.rythme(lang, "hello", &["run"]);
        ok(&r);
        let greeting = match lang {
            "fr" => "Bonjour, le monde !\n",
            "es" => "¡Hola, mundo!\n",
            "de" => "Hallo, Welt!\n",
            "pt" => "Olá, mundo!\n",
            "zh" => "你好，世界！\n",
            "it" => "Ciao, mondo!\n",
            "ja" => "こんにちは、世界！\n",
            _ => "Hello, World!\n",
        };
        assert_eq!(r.stdout, greeting);
        let r = t.rythme(lang, "hello", &["test"]);
        ok(&r);
        let summary = match lang {
            "fr" => "1 réussi(s), 0 échoué(s)",
            "es" => "1 pasada(s), 0 fallida(s)",
            "de" => "1 bestanden, 0 fehlgeschlagen",
            "pt" => "1 passaram, 0 falharam",
            "zh" => "1 个通过，0 个失败",
            "it" => "1 superati, 0 falliti",
            "ja" => "成功 1、失敗 0",
            _ => "1 passed, 0 failed",
        };
        assert!(r.stdout.contains(summary), "{}", r.stdout);
        let r = t.rythme(lang, "hello", &["check"]);
        ok(&r);
        assert_eq!(r.stdout.lines().count(), 3, "{}", r.stdout);
        assert!(r.stderr.is_empty(), "no warning in a new project: {}", r.stderr);
        ok(&t.rythme(lang, "hello", &["fmt", "--check"]));
        let r = t.rythme(lang, "hello", &["doc"]);
        ok(&r);
        assert!(r.stdout.contains(&format!("## {lib}")), "{}", r.stdout);
        // From a folder of the project, too.
        let r = t.rythme(lang, "hello/tests", &["run"]);
        ok(&r);
        let r = t.rythme(lang, "hello/tests", &["test"]);
        ok(&r);
        // No dependencies yet.
        let r = t.rythme(lang, "hello", &["install"]);
        ok(&r);
        assert!(!t.path("hello/rythme.lock").exists());
        // The loop that AGENTS.md teaches AI agents works in the project, without a file name.
        let agents = t.read("hello/AGENTS.md");
        assert!(agents.contains("This is **hello**") && agents.contains("rythme check --format json"), "{agents}");
        for args in [&["check", "--format", "json"][..], &["test", "--format", "json"], &["run", "--format", "json"]] {
            let r = t.rythme(lang, "hello", args);
            ok(&r);
            assert!(r.stdout.starts_with("{\"version\":1,") && r.stdout.contains("\"ok\":true"), "{args:?}: {}", r.stdout);
        }
        let r = t.rythme(lang, "hello", &["fix"]);
        ok(&r);
        assert_eq!(r.stdout.lines().count(), 3, "nothing to fix in each file: {}", r.stdout);
    }
}

#[test]
fn new_refuses_bad_names_and_existing_folders() {
    let t = Temp::new("new-bad");
    let r = t.rythme("en", "", &["new", "My-App"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("error[E025]") && r.stderr.contains("try `rythme new my_app`"), "{}", r.stderr);
    let r = t.rythme("fr", "", &["new"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("quel nom ?"), "{}", r.stderr);
    ok(&t.rythme("en", "", &["new", "app"]));
    let before = t.read("app/src/main.ry");
    t.write(&[("app/src/main.ry", "print(1)\n")]);
    let r = t.rythme("en", "", &["new", "app"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("`app` already exists"), "{}", r.stderr);
    assert_eq!(t.read("app/src/main.ry"), "print(1)\n", "never replaces a file");
    assert_ne!(before, "print(1)\n");
}

const MATHLIB_TOML: &str = "name = \"mathlib\"\nversion = \"1.0.0\"\nentry = \"src/mathlib.ry\"\n";

#[test]
fn dependencies_from_git_are_installed_locked_and_used() {
    let t = Temp::new("git");
    let first = t.repo(
        "mathlib",
        &[
            ("rythme.toml", MATHLIB_TOML),
            ("src/mathlib.ry", "## The version.\nversion = \"one\"\n"),
            ("src/vectors.ry", "## Adds two vectors.\nfn add(a b) = {x: a.x + b.x, y: a.y + b.y}\nfn _hidden(x) = x\n"),
        ],
    );
    git(&t.path("mathlib"), &["tag", "v1.0.0"]);
    let url = toml_path(&t.path("mathlib"));
    t.write(&[
        (
            "app/rythme.toml",
            &format!("name = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nmathlib = {{ git = \"{url}\", tag = \"v1.0.0\" }}\n"),
        ),
        ("app/src/main.ry", "use mathlib/vectors\nuse mathlib\nprint(vectors.add({x: 1 y: 2} {x: 3 y: 4}) mathlib.version)\n"),
    ]);
    // Not installed yet.
    let r = t.rythme("en", "app", &["run"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("error[E025]: the package `mathlib` is not installed"), "{}", r.stderr);
    assert!(r.stderr.contains("src/main.ry:1:5") && r.stderr.contains("run `rythme install`"), "{}", r.stderr);
    let r = t.rythme("fr", "app", &["run"]);
    assert!(r.stderr.contains("le paquet `mathlib` n'est pas installé"), "{}", r.stderr);

    let r = t.rythme("en", "app", &["install"]);
    ok(&r);
    let short = &first[..7];
    assert!(r.stdout.contains(&format!("✓ mathlib 1.0.0: tag v1.0.0, commit {short} (downloaded)")), "{}", r.stdout);
    let lock = t.read("app/rythme.lock");
    assert!(
        lock.contains(&format!("[[package]]\nname = \"mathlib\"\ngit = \"{url}\"\ntag = \"v1.0.0\"\ncommit = \"{first}\"\n")),
        "{lock}"
    );
    let r = t.rythme("en", "app", &["run"]);
    ok(&r);
    assert_eq!(r.stdout, "{x: 4 y: 6} one\n");
    let r = t.rythme("en", "app", &["check"]);
    ok(&r);
    // A second install finds it there.
    let r = t.rythme("fr", "app", &["install"]);
    ok(&r);
    assert!(r.stdout.contains("(déjà là)"), "{}", r.stdout);
    assert_eq!(t.read("app/rythme.lock"), lock);

    // A private name stays private, and a missing file gets a suggestion.
    t.write(&[("app/src/main.ry", "use mathlib/vectors\nprint(vectors._hidden(1))\n")]);
    let r = t.rythme("en", "app", &["run"]);
    assert!(r.stderr.contains("error[E003]") && r.stderr.contains("private"), "{}", r.stderr);
    t.write(&[("app/src/main.ry", "use mathlib/vector\nprint(vector.add)\n")]);
    let r = t.rythme("en", "app", &["run"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("error[E017]: the package `mathlib` has no file `vector`"), "{}", r.stderr);
    assert!(r.stderr.contains("did you mean `use mathlib/vectors`?"), "{}", r.stderr);

    // The lock keeps the commit, even when the tag moves.
    let second = t.commit("mathlib", &[("src/mathlib.ry", "version = \"two\"\n")]);
    git(&t.path("mathlib"), &["tag", "--force", "v1.0.0"]);
    let _ = std::fs::remove_dir_all(t.home());
    let r = t.rythme("en", "app", &["install"]);
    ok(&r);
    assert!(r.stdout.contains(short), "{}", r.stdout);
    t.write(&[("app/src/main.ry", "use mathlib\nprint(mathlib.version)\n")]);
    assert_eq!(t.rythme("en", "app", &["run"]).stdout, "one\n");
    // Without the lock, the tag gives the new commit.
    std::fs::remove_file(t.path("app/rythme.lock")).unwrap();
    let _ = std::fs::remove_dir_all(t.home());
    ok(&t.rythme("en", "app", &["install"]));
    assert!(t.read("app/rythme.lock").contains(&second));
    assert_eq!(t.rythme("en", "app", &["run"]).stdout, "two\n");
}

#[test]
fn dependencies_of_dependencies_by_commit_and_from_folders() {
    let t = Temp::new("deep");
    let tools = t.repo(
        "tools",
        &[("rythme.toml", "name = \"tools\"\nversion = \"0.2.0\"\n"), ("src/text/shout.ry", "fn shout(s) = upper(s) + \"!\"\n")],
    );
    let tools_url = toml_path(&t.path("tools"));
    t.repo(
        "mathlib",
        &[
            (
                "rythme.toml",
                &format!("{MATHLIB_TOML}\n[dependencies]\ntools = {{ git = \"{tools_url}\", commit = \"{}\" }}\n", &tools[..10]),
            ),
            ("src/mathlib.ry", "use tools/text/shout\nuse mathlib/inner\nfn loud(n) = shout.shout(text(inner.twice(n)))\n"),
            ("src/inner.ry", "fn twice(n) = 2 * n\n"),
        ],
    );
    git(&t.path("mathlib"), &["tag", "v1.0.0"]);
    let url = toml_path(&t.path("mathlib"));
    t.write(&[
        ("local/rythme.toml", "name = \"local\"\nversion = \"0.1.0\"\n"),
        ("local/src/hello.ry", "fn hi() = \"hi\"\n"),
        (
            "app/rythme.toml",
            &format!(
                "# My app\nname = \"app\"   # its name\nversion = \"0.1.0\"\n\n[dependencies]\nmathlib = {{ git = \"{url}\", tag = \"v1.0.0\" }}\nlocal = {{ path = \"../local\" }}\n"
            ),
        ),
        ("app/src/main.ry", "use mathlib\nuse local/hello\nprint(mathlib.loud(21) hello.hi())\n"),
    ]);
    let r = t.rythme("en", "app", &["install"]);
    ok(&r);
    assert!(r.stdout.contains("✓ mathlib 1.0.0: tag v1.0.0"), "{}", r.stdout);
    assert!(r.stdout.contains(&format!("✓ tools 0.2.0: commit {}, commit {}", &tools[..10], &tools[..7])), "{}", r.stdout);
    assert!(r.stdout.contains("✓ local 0.1.0: folder ../local"), "{}", r.stdout);
    assert!(r.stdout.contains("3 package(s) ready (1 needed by the other ones)"), "{}", r.stdout);
    let lock = t.read("app/rythme.lock");
    assert!(
        lock.contains(&format!("name = \"tools\"\ngit = \"{tools_url}\"\nasked = \"{}\"\ncommit = \"{tools}\"", &tools[..10])),
        "{lock}"
    );
    assert!(!lock.contains("local"), "{lock}");
    let r = t.rythme("en", "app", &["run"]);
    ok(&r);
    assert_eq!(r.stdout, "42! hi\n");
}

#[test]
fn install_explains_what_goes_wrong() {
    let t = Temp::new("errors");
    t.repo("lib", &[("rythme.toml", "name = \"lib\"\nversion = \"1.0.0\"\n"), ("src/a.ry", "x = 1\n")]);
    git(&t.path("lib"), &["tag", "v1.0.0"]);
    git(&t.path("lib"), &["tag", "v1.1.0"]);
    let url = toml_path(&t.path("lib"));
    let project = |deps: &str| t.write(&[("app/rythme.toml", &format!("name = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\n{deps}\n"))]);

    project(&format!("lib = {{ git = \"{url}\", tag = \"v1.0.1\" }}"));
    let r = t.rythme("en", "app", &["install"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("error[E025]: the tag `v1.0.1` of `lib` does not exist in"), "{}", r.stderr);
    assert!(r.stderr.contains("--> rythme.toml:5:1") && r.stderr.contains("did you mean `tag = \"v1.0.0\"`?"), "{}", r.stderr);

    project(&format!("lib = {{ git = \"{url}/nothing\", tag = \"v1.0.0\" }}"));
    let r = t.rythme("fr", "app", &["install"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("impossible de télécharger `lib`") && r.stderr.contains("git dit :"), "{}", r.stderr);

    // Without git.
    project(&format!("lib = {{ git = \"{url}\", tag = \"v1.0.0\" }}"));
    let empty = t.path("no-programs");
    std::fs::create_dir_all(&empty).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .arg("install")
        .current_dir(t.path("app"))
        .env("PATH", &empty)
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .env("RYTHME_HOME", t.home())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr.contains("error[E025]: the program `git` was not found") && stderr.contains("https://git-scm.com"), "{stderr}");

    // A repository that is not a package.
    t.repo("plain", &[("a.ry", "x = 1\n")]);
    git(&t.path("plain"), &["tag", "v1"]);
    project(&format!("plain = {{ git = \"{}\", tag = \"v1\" }}", toml_path(&t.path("plain"))));
    let r = t.rythme("en", "app", &["install"]);
    assert!(r.stderr.contains("`plain` is not a Rythme package"), "{}", r.stderr);

    // A folder that does not exist.
    project("near = { path = \"../near\" }");
    let r = t.rythme("en", "app", &["install"]);
    assert!(r.stderr.contains("the folder `../near` of the package `near` does not exist"), "{}", r.stderr);

    // Outside of a project.
    let r = t.rythme("en", "", &["install"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("no `rythme.toml` in this folder or above it") && r.stderr.contains("rythme new NAME"), "{}", r.stderr);
    let r = t.rythme("en", "app", &["install", "lib"]);
    assert_eq!(r.code, 2);
}

#[test]
fn mistakes_in_rythme_toml_are_shown_where_they_are() {
    let t = Temp::new("toml");
    let cases: &[(&str, &[&str])] = &[
        ("nmae = \"app\"\nversion = \"0.1.0\"\n", &["unknown key `nmae`", "rythme.toml:1:1", "did you mean `name`?"]),
        ("name = app\nversion = \"0.1.0\"\n", &["a value is a text, written in quotes", "write `\"app\"`"]),
        ("name = \"app\nversion = \"0.1.0\"\n", &["this text is not closed", "rythme.toml:1:8"]),
        ("[package]\nname = \"app\"\nversion = \"0.1.0\"\n", &["unknown section `package`", "at the top of the file, without a section"]),
        ("name = \"app\"\nversion = \"1.0\"\n", &["`1.0` is not a version", "three numbers"]),
        ("name = \"My App\"\nversion = \"0.1.0\"\n", &["cannot be the name of a package", "write `name = \"my_app\"`"]),
        ("version = \"0.1.0\"\n", &["has no `name`"]),
        ("name = \"app\"\nname = \"other\"\nversion = \"0.1.0\"\n", &["`name` is written twice", "first written here"]),
        ("name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nlib = { git = \"x\" }\n", &["needs a fixed version: a `tag` or a `commit`"]),
        ("name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nlib = \"1.0\"\n", &["is written as a table", "lib = { git = "]),
        (
            "name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nlib = { path = \"../lib\", tag = \"v1\" }\n",
            &["`tag` and `commit` are for a dependency from git"],
        ),
        ("name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\napp = { path = \".\" }\n", &["cannot depend on itself"]),
        (
            "name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nlib = { gti = \"x\", tag = \"v1\" }\n",
            &["unknown key `gti`", "did you mean `git`?"],
        ),
        // A section, or a table and a key, written twice: not silently merged.
        (
            "name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\na = { path = \"../a\" }\n\n[dependencies]\nb = { path = \"../b\" }\n",
            &["the section `[dependencies]` is written twice", "rythme.toml:6:1", "3 | [dependencies]", "first written here", "under one"],
        ),
        (
            "name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\n[[dependencies]]\n",
            &["`dependencies` is written both as `[dependencies]` and as `[[dependencies]]`", "rythme.toml:4:1"],
        ),
        (
            "name = \"app\"\nversion = \"0.1.0\"\ndependencies = \"x\"\n[dependencies]\n",
            &["`dependencies` is written twice", "rythme.toml:4:1"],
        ),
        (
            "name = \"app\"\nversion = \"0.1.0\"\n[dependencies]\na = { path = \"../a\" }\na = { path = \"../b\" }\n",
            &["`a` is written twice", "rythme.toml:5:1"],
        ),
    ];
    for (toml, wanted) in cases {
        t.write(&[("app/rythme.toml", toml), ("app/src/main.ry", "print(1)\n")]);
        let r = t.rythme("en", "app", &["run"]);
        assert_eq!(r.code, 1, "{toml}\n{}", r.stderr);
        assert!(r.stderr.contains("error[E025]"), "{toml}\n{}", r.stderr);
        for w in *wanted {
            assert!(r.stderr.contains(w), "{toml}: expected `{w}` in\n{}", r.stderr);
        }
    }
    // In French too.
    t.write(&[("app/rythme.toml", "nom = \"app\"\n")]);
    let r = t.rythme("fr", "app", &["run"]);
    assert!(r.stderr.contains("erreur[E025]: clé inconnue `nom`"), "{}", r.stderr);
    // A file given by name does not need the project.
    let r = t.rythme("en", "app", &["run", "src/main.ry"]);
    ok(&r);
    // A broken lock file.
    t.write(&[("app/rythme.toml", "name = \"app\"\nversion = \"0.1.0\"\n"), ("app/rythme.lock", "[[package]]\nname = \"x\"\n")]);
    let r = t.rythme("en", "app", &["install"]);
    assert!(r.stderr.contains("this entry of `rythme.lock` is not complete") && r.stderr.contains("delete it"), "{}", r.stderr);
}

/// `rythme = "4.1"`: the oldest Rythme that can run the project.
#[test]
fn a_project_says_which_rythme_it_needs() {
    let t = Temp::new("needed");
    let run = |lang: &str, wanted: &str, more: &str| {
        let toml = format!("name = \"app\"\nversion = \"0.1.0\"\nrythme = \"{wanted}\"\n{more}");
        t.write(&[("app/rythme.toml", &toml), ("app/src/main.ry", "print(1)\n")]);
        t.rythme(lang, "app", &["run"])
    };
    let this = rythme::VERSION;
    for good in ["4", "4.0", "3.9.9", this] {
        ok(&run("en", good, ""));
    }
    // A newer version may have keys that this one does not know.
    for more in ["", "speed = \"native\"\n", "[native]\n"] {
        let r = run("en", "99.1", more);
        assert_eq!((r.code, r.stdout.as_str()), (1, ""), "{}", r.stderr);
        for w in [
            &format!("error[E025]: this project needs Rythme 99.1 or newer, and this is Rythme {this}\n --> rythme.toml:3:1\n"),
            "`rythme upgrade` says how",
        ] {
            assert!(r.stderr.contains(w), "{w}: {}", r.stderr);
        }
    }
    let r = run("fr", "99", "");
    assert!(r.stderr.contains("ce projet a besoin de Rythme 99 ou plus récent"), "{}", r.stderr);
    for bad in ["", "new", ">=4.1", "4.1.0.0", "4..1", "v4"] {
        let r = run("en", bad, "");
        assert!(
            r.code == 1 && r.stderr.contains("is not a version of Rythme") && r.stderr.contains("rythme = \"4.1\""),
            "{bad}: {}",
            r.stderr
        );
    }
}

#[test]
fn test_at_the_root_runs_every_file_with_tests() {
    let t = Temp::new("tests");
    t.write(&[
        ("p/rythme.toml", "name = \"p\"\nversion = \"0.1.0\"\n"),
        ("p/src/main.ry", "use p/maths\nprint(maths.double(2))\n"),
        ("p/src/maths.ry", "fn double(x) = 2 * x\ntest \"inside\" = assert_eq(double(1) 2)\n"),
        ("p/tests/a_test.ry", "use p/maths\ntest \"a\" = assert_eq(maths.double(2) 4)\n"),
        ("p/tests/more/b_test.ry", "use p/maths\ntest \"b\" = assert_eq(maths.double(3) 5)\n"),
        ("p/tests/helper.ry", "fn nothing() = 0\n"),
    ]);
    let r = t.rythme("en", "p", &["test"]);
    assert_eq!(r.code, 1, "{}", r.stdout);
    // The runner of `rythme test FOLDER`: each file, then one summary.
    let headers: Vec<&str> = r.stdout.lines().filter_map(|l| l.strip_prefix("Running ")?.split(" of ").nth(1)).collect();
    assert_eq!(headers, ["src/maths.ry", "tests/a_test.ry", "tests/more/b_test.ry"], "{}", r.stdout);
    assert!(r.stdout.contains("3 file(s), 3 test(s): 2 passed, 1 failed"), "{}", r.stdout);
    assert!(r.stderr.contains("error[E015]"), "{}", r.stderr);
    // Its options work at the root too.
    let r = t.rythme("en", "p", &["test", "--filter", "inside"]);
    ok(&r);
    assert!(r.stdout.contains("1 test(s): 1 passed, 0 failed, 2 left out by the filter"), "{}", r.stdout);
    // `rythme check` checks them all, the program first.
    let r = t.rythme("en", "p", &["check"]);
    ok(&r);
    let first: Vec<&str> = r.stdout.lines().map(|l| l.split(':').next().unwrap()).collect();
    assert_eq!(first, ["✓ src/main.ry", "✓ src/maths.ry", "✓ tests/a_test.ry", "✓ tests/helper.ry", "✓ tests/more/b_test.ry"]);
    // Outside of a project, a file is still needed.
    let r = t.rythme("en", "", &["test"]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.contains("which file or folder?"), "{}", r.stderr);
}

#[test]
fn rythme_toml_is_found_by_the_language_server() {
    // `use package/file` through the language server: no problem reported,
    // and completion offers the packages.
    let t = Temp::new("lsp");
    t.write(&[
        ("p/rythme.toml", "name = \"p\"\nversion = \"0.1.0\"\n\n[dependencies]\nlocal = { path = \"../local\" }\n"),
        ("local/rythme.toml", "name = \"local\"\nversion = \"0.1.0\"\n"),
        ("local/src/hello.ry", "fn hi() = \"hi\"\n"),
        ("p/src/main.ry", "use local/hello\nprint(hello.hi())\n"),
    ]);
    let main = t.path("p/src/main.ry");
    let uri = rythme::lsp::text::path_to_uri(&main);
    let text = "use local/hello\nprint(hello.hi())\nuse \n";
    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#.to_string(),
        format!(
            r#"{{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{{"textDocument":{{"uri":{},"languageId":"rythme","version":1,"text":{}}}}}}}"#,
            rythme::lsp::json::Json::Str(uri.clone()),
            rythme::lsp::json::Json::Str(text.to_string())
        ),
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"textDocument/completion","params":{{"textDocument":{{"uri":{}}},"position":{{"line":2,"character":4}}}}}}"#,
            rythme::lsp::json::Json::Str(uri.clone())
        ),
        r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"exit"}"#.to_string(),
    ];
    let mut input = String::new();
    for m in &messages {
        input.push_str(&format!("Content-Length: {}\r\n\r\n{m}", m.len()));
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .arg("lsp")
        .env("RYTHME_LANG", "en")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    let out = String::from_utf8_lossy(&out.stdout);
    let diags: Vec<&str> = out.split("Content-Length").filter(|m| m.contains("publishDiagnostics")).collect();
    assert!(!diags.is_empty(), "{out}");
    let last = diags.last().unwrap();
    assert!(!last.contains("E017") && !last.contains("E025"), "{last}");
    let completion = out.split("Content-Length").find(|m| m.contains("\"id\":2")).unwrap_or("");
    assert!(completion.contains("\"label\":\"local/\"") && completion.contains("\"label\":\"p/\""), "{completion}");
}

/// The lines of the messages that start with `= help:`.
fn helps(r: &Run) -> Vec<&str> {
    r.stderr.lines().filter_map(|l| l.trim_start().strip_prefix("= help: ")).collect()
}

const APP_TOML: &str = "name = \"app\"\nversion = \"0.1.0\"\n";

#[test]
fn run_gives_arguments_to_the_program_of_the_project() {
    let t = Temp::new("args");
    t.write(&[("app/rythme.toml", APP_TOML), ("app/src/main.ry", "print(args())\n"), ("app/other.ry", "print(\"other\" args())\n")]);
    let r = t.rythme("en", "app", &["run", "--", "remove", "A1", "--lang", "fr"]);
    assert_eq!(r.stdout, "[\"remove\" \"A1\" \"--lang\" \"fr\"]\n", "{}", r.stderr);
    assert_eq!(t.rythme("en", "app", &["run", "--seed", "1", "--"]).stdout, "[]\n");
    let r = t.rythme("en", "app", &["run", "remove", "A1", "two words"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.starts_with("error[E017]: file `remove` not found\n"), "{}", r.stderr);
    assert_eq!(helps(&r), ["to give arguments to the program of the project: `rythme run -- remove A1 \"two words\"`"]);
    // A file stays a file, and a mistake in its name keeps its own help.
    assert_eq!(t.rythme("en", "app", &["run", "other", "a"]).stdout, "other [\"a\"]\n");
    assert_eq!(helps(&t.rythme("en", "app", &["run", "othr.ry"])), ["did you mean `./other.ry`?"]);
    assert_eq!(helps(&t.rythme("en", "app", &["check", "remove"])), [""; 0]);
    // Outside of a project, as before.
    let r = t.rythme("en", "", &["run", "remove", "A1"]);
    assert!(r.stderr.starts_with("error[E017]: file `remove` not found\n") && helps(&r).is_empty(), "{}", r.stderr);
    let r = t.rythme("en", "", &["run", "--", "a"]);
    let says = "no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two\n";
    assert_eq!((r.code, r.stderr.as_str()), (2, says));
    t.write(&[("--.ry", "print(\"dashes\" args())\n")]);
    assert_eq!(t.rythme("en", "", &["run", "--", "a"]).stdout, "dashes [\"a\"]\n");
}

#[test]
fn a_problem_shown_before_is_not_counted_again() {
    let t = Temp::new("shown");
    t.write(&[
        ("bad.ry", "fn b() = zork\n"),
        ("a1.ry", "use bad\nprint(bad.b())\n"),
        ("a2.ry", "use bad\nprint(bad.b())\n"),
        ("a3.ry", "use bad\nprint(zut)\n"),
        ("ww.ry", "fn w(x)\n y=1\n x\nend\n"),
        ("w1.ry", "use ww\nprint(ww.w(1))\n"),
        ("w2.ry", "use ww\nprint(ww.w(1))\n"),
    ]);
    // The file that has the problem is not in the command: the next line names it.
    let r = t.rythme("en", "", &["check", "a1.ry", "a2.ry"]);
    assert_eq!(r.stdout, "✗ a1.ry: 1 error(s)\n✗ a2.ry: uses bad.ry, which has errors\n");
    assert_eq!((r.code, r.stderr.matches("error[E003]").count()), (1, 1), "{}", r.stderr);
    // Checked alone, as before.
    assert_eq!(t.rythme("en", "", &["check", "a2.ry"]).stdout, "✗ a2.ry: 1 error(s)\n");
    // Warnings, also after a file that does not exist.
    let warned = "✓ w1.ry: no errors, 1 warning(s)\n✓ w2.ry: no problems found\n";
    for files in [&["check", "w1.ry", "w2.ry"][..], &["check", "w1.ry", "nofile", "w2.ry"], &["check", "nofile", "w1.ry", "w2.ry"]] {
        let r = t.rythme("en", "", files);
        assert_eq!((r.stdout.as_str(), r.stderr.matches("warning[W001]").count()), (warned, 1), "{}", r.stderr);
        assert_eq!(r.stderr.matches("file `nofile` not found").count(), files.len() - 3, "{}", r.stderr);
    }
}

/// The command given by the help, typed in a terminal, gives the same words.
#[cfg(unix)]
#[test]
fn the_words_of_a_command_are_those_that_were_typed() {
    let t = Temp::new("quotes");
    t.write(&[("app/rythme.toml", APP_TOML), ("app/src/main.ry", "print(args())\n")]);
    let words = ["cost $5", "$HOME", "he \"hi\"", "`id`", "it's $1", "a\\b", "hey!", "it's", "~", "", "a*", "x=1", "100%"];
    for word in words {
        let r = t.rythme("en", "app", &["run", "say", word]);
        let help = helps(&r);
        let command = help[0].rsplit_once(": `").unwrap().1.strip_suffix('`').unwrap();
        let sh = std::process::Command::new("sh")
            .args(["-c", &format!("rythme() {{ \"$RYTHME\" \"$@\"; }}; {command}")])
            .env("RYTHME", env!("CARGO_BIN_EXE_rythme"))
            .current_dir(t.path("app"))
            .output()
            .unwrap();
        let direct = t.rythme("en", "app", &["run", "--", "say", word]);
        assert_eq!(String::from_utf8_lossy(&sh.stdout), direct.stdout, "{command}");
        assert!(direct.stdout.starts_with("[\"say\" "), "{}", direct.stdout);
    }
    assert_eq!(helps(&t.rythme("en", "app", &["run", "say", "cost $5"]))[0].rsplit_once("-- ").unwrap().1, "say 'cost $5'`");
}

#[test]
fn a_missing_program_is_shown_in_rythme_toml() {
    let t = Temp::new("entry");
    let toml = format!("{APP_TOML}entry = \"src/app.ry\"\n");
    t.write(&[("app/rythme.toml", &toml), ("app/src/main.ry", "print(1)\n"), ("app/src/calc.ry", "fn f(x) = x\n")]);
    for args in [&["run"][..], &["build"], &["check"]] {
        let r = t.rythme("en", "app", args);
        assert_eq!(r.code, 1);
        assert!(r.stderr.starts_with("error[E025]: file `src/app.ry` not found\n --> rythme.toml:3:1\n"), "{}", r.stderr);
        assert_eq!(helps(&r), ["did you mean `entry = \"src/main.ry\"`?"]);
    }
    // `rythme check` still checks the other files.
    assert_eq!(t.rythme("en", "app", &["check"]).stdout.lines().count(), 2);
    t.write(&[("lib/rythme.toml", APP_TOML), ("lib/src/calc.ry", "fn f(x) = x\n")]);
    let r = t.rythme("en", "lib", &["run"]);
    assert_eq!(
        helps(&r),
        ["it is the program of the project: write this file, or name another one in rythme.toml, like `entry = \"src/calc.ry\"`"]
    );
    // Another file is not the program.
    let r = t.rythme("en", "app", &["run", "src/clc.ry"]);
    assert!(r.stderr.starts_with("error[E017]: file `src/clc.ry` not found\n"), "{}", r.stderr);
}

#[test]
fn the_folder_of_a_project_says_how_to_run_it() {
    let t = Temp::new("folder");
    t.write(&[("app/rythme.toml", APP_TOML), ("app/src/main.ry", "print(1)\n"), ("plain/x.ry", "print(1)\n")]);
    let expected = ["it is a project: `cd app`, then `rythme run` (or `rythme test`, `rythme build`)"];
    assert_eq!(helps(&t.rythme("en", "", &["run", "app"])), expected);
    assert_eq!(helps(&t.rythme("en", "", &["build", "app"])), expected);
    let here = ["it is the project of the current folder: `rythme run` runs it, without a name"];
    assert_eq!(helps(&t.rythme("en", "app", &["run", "."])), here);
    assert_eq!(helps(&t.rythme("en", "", &["run", "plain"])), ["give a file inside it, like `plain/x.ry`"]);
}

#[test]
fn check_shows_a_problem_of_a_used_file_once() {
    let t = Temp::new("once");
    let loader = "fn f(rows) = nope(rows)\n";
    t.write(&[
        ("app/rythme.toml", APP_TOML),
        ("app/src/main.ry", "use io/loader\nprint(loader.f(1))\n"),
        ("app/src/io/loader.ry", loader),
        ("app/tests/a_test.ry", "use app/io/loader\ntest \"f\" = assert_eq(loader.f(1) 1)\n"),
    ]);
    let r = t.rythme("en", "app", &["check"]);
    assert_eq!(r.code, 1);
    assert_eq!(r.stderr.matches("error[E003]").count(), 1, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "✗ src/main.ry: uses src/io/loader.ry, which has errors\n✗ src/io/loader.ry: 1 error(s)\n✗ tests/a_test.ry: uses src/io/loader.ry, which has errors\n"
    );
    // Alone, the file has the count of everything that is shown, as before.
    let r = t.rythme("en", "app", &["check", "src/main.ry"]);
    assert_eq!((r.stderr.matches("error[E003]").count(), r.stdout.as_str()), (1, "✗ src/main.ry: 1 error(s)\n"));
    // Warnings too.
    t.write(&[("app/src/io/loader.ry", "fn f(rows)\n  z = 1\n  rows\nend\n")]);
    let r = t.rythme("en", "app", &["check"]);
    ok(&r);
    assert_eq!(r.stderr.matches("warning[W001]").count(), 1, "{}", r.stderr);
    assert_eq!(
        r.stdout,
        "✓ src/main.ry: no problems found\n✓ src/io/loader.ry: no errors, 1 warning(s)\n✓ tests/a_test.ry: no problems found\n"
    );
    // The same mistake in two files is two problems.
    t.write(&[("app/src/io/loader.ry", loader), ("app/src/main.ry", loader)]);
    assert_eq!(t.rythme("en", "app", &["check"]).stderr.matches("error[E003]").count(), 2);
}

#[test]
fn new_explains_a_folder_that_exists() {
    let t = Temp::new("new-here");
    t.write(&[("My Game/game.ry", "print(1)\n"), ("app/rythme.toml", APP_TOML)]);
    let r = t.rythme("en", "My Game", &["new", "."]);
    assert_eq!(r.code, 2);
    assert!(r.stderr.starts_with("error[E025]: `rythme new` creates the folder of the project: give its name\n"), "{}", r.stderr);
    assert_eq!(helps(&r)[0], "like `rythme new hello`");
    // What it says to write makes a project.
    let toml: Vec<&str> = r.stderr.lines().map(str::trim).filter(|l| l.contains(" = \"")).collect();
    assert_eq!(toml, ["name = \"my_game\"", "version = \"0.1.0\"", "entry = \"game.ry\""]);
    t.write(&[("My Game/rythme.toml", &toml.join("\n"))]);
    assert_eq!(t.rythme("en", "My Game", &["run"]).stdout, "1\n");
    let r = t.rythme("en", "app", &["new", "."]);
    assert!(r.stderr.contains("this folder is already a project"), "{}", r.stderr);
}

#[test]
fn a_package_missing_from_rythme_toml_is_named() {
    let t = Temp::new("package-help");
    let help = "if `mathlib` is a package, add it to [dependencies] of rythme.toml: `rythme add mathlib`";
    t.write(&[("app/rythme.toml", APP_TOML), ("app/src/main.ry", "use mathlib/calc\n"), ("alone.ry", "use mathlib/calc\n")]);
    assert_eq!(helps(&t.rythme("en", "app", &["run"])).last(), Some(&help));
    // Outside of a project, for a folder that exists, or a name close to a package: not said.
    assert!(!t.rythme("en", "", &["run", "alone.ry"]).stderr.contains("is a package"));
    t.write(&[("app/src/mathlib/other.ry", "x = 1\n")]);
    assert!(!t.rythme("en", "app", &["run"]).stderr.contains("is a package"));
    t.write(&[("app/src/main.ry", "use ap/calc\n")]);
    assert_eq!(helps(&t.rythme("en", "app", &["run"])).last(), Some(&"did you mean `use app/calc`?"));
}

#[test]
fn git_ignores_the_built_program_but_not_a_folder_of_its_name() {
    let t = Temp::new("ignore");
    ok(&t.rythme("fr", "", &["new", "stock"]));
    git(&t.path("stock"), &["init", "--quiet"]);
    t.write(&[("stock/stock.exe", "x"), ("stock/stock", "x"), ("stock/src/stock", "x")]);
    let untracked = |t: &Temp| git(&t.path("stock"), &["status", "--porcelain", "--untracked-files=all"]).replace("?? ", "");
    let files = untracked(&t);
    assert!(!files.lines().any(|f| f == "stock" || f == "stock.exe") && files.lines().any(|f| f == "src/stock"), "{files}");
    std::fs::remove_file(t.path("stock/stock")).unwrap();
    t.write(&[("stock/stock/data.csv", "a\n")]);
    assert!(untracked(&t).lines().any(|f| f == "stock/data.csv"), "{}", untracked(&t));
    // A project named `src` keeps its code.
    ok(&t.rythme("en", "", &["new", "src"]));
    assert!(!t.read("src/.gitignore").contains("/src"));
}
