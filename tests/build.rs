//! `rythme build`: one executable that runs a program without Rythme. The
//! programs built here run from another folder, with arguments that look
//! like the options of rythme; `--for` is tried against a fake release
//! served by a local HTTP server.

#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(unix)]
use rythme::standalone::{payload_of, Payload};

fn temp_dir(name: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("rythme-build-{name}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(dir: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

/// Runs a command: its exit code, its output and its error output.
fn run(cmd: &mut Command) -> (i32, String, String) {
    let out = cmd.env("RYTHME_LANG", "en").env("NO_COLOR", "1").output().expect("run");
    (out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// `rythme ARGS` in the folder `dir`.
fn rythme(dir: &Path, args: &[&str]) -> (i32, String, String) {
    run(Command::new(env!("CARGO_BIN_EXE_rythme")).args(args).current_dir(dir))
}

/// A built program, started in the folder `dir`, with its cache folder in `cache`.
fn start(program: &Path, dir: &Path, cache: &Path, args: &[&str]) -> (i32, String, String) {
    run(Command::new(program).args(args).current_dir(dir).env("XDG_CACHE_HOME", cache).env("LOCALAPPDATA", cache).env("HOME", cache))
}

fn exe(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

#[test]
fn a_built_program_runs_from_anywhere_with_its_arguments() {
    let work = temp_dir("args");
    write(
        &work,
        &[
            ("code/lib/greet.ry", "## A greeting.\nfn hello(name) = \"Hello, {name}!\"\n"),
            ("code/app.ry", "use lib/greet\n\nprint(greet.hello(\"world\"))\nprint(args())\nprint(options())\nexit(len(args()))\n"),
        ],
    );
    let out = work.join("bin").join(exe("app"));
    let (code, stdout, stderr) = rythme(&work.join("code"), &["build", "app.ry", "-o", out.to_str().unwrap()]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("2 Rythme file(s)"), "{stdout}");
    // From another folder, without the files of the program, with words
    // that rythme would read as its own options or commands.
    std::fs::remove_dir_all(work.join("code")).unwrap();
    let elsewhere = work.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let cache = work.join("cache");
    let words = ["a", "--lang", "fr", "-o", "x", "run", "--help", "check"];
    let (code, stdout, stderr) = start(&out, &elsewhere, &cache, &words);
    assert_eq!(code, 8, "{stdout}{stderr}");
    assert_eq!(
        stdout,
        "Hello, world!\n[\"a\" \"--lang\" \"fr\" \"-o\" \"x\" \"run\" \"--help\" \"check\"]\nOk({args: [\"a\" \"fr\" \"x\" \"run\" \"check\"] lang: true o: true help: true})\n"
    );
    assert_eq!(stderr, "");
    // The same output as `rythme app.ry ...` would give, and nothing is
    // written on the disk, where someone else could change it.
    let (code, again, _) = start(&out, &elsewhere, &cache, &[]);
    assert_eq!((code, again.as_str()), (0, "Hello, world!\n[]\nOk({args: []})\n"));
    let temp = work.join("temp");
    std::fs::create_dir_all(&temp).unwrap();
    let mut alone = Command::new(&out);
    alone.current_dir(&elsewhere).env_remove("HOME").env_remove("XDG_CACHE_HOME").env_remove("LOCALAPPDATA");
    let (code, again, _) = run(alone.env("TMPDIR", &temp).env("TMP", &temp).env("TEMP", &temp));
    assert_eq!((code, again.as_str()), (0, "Hello, world!\n[]\nOk({args: []})\n"));
    assert!(!cache.exists() && std::fs::read_dir(&temp).unwrap().next().is_none());
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn an_error_while_running_is_shown_as_rythme_run_shows_it() {
    let work = temp_dir("crash");
    write(&work, &[("crash.ry", "fn f(x) = x / 0\nprint(\"before\")\nprint(f(len(args())))\n")]);
    let (code, stdout, stderr) = rythme(&work, &["build", "crash.ry"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    let (code, stdout, stderr) = start(&work.join(exe("crash")), &work, &work.join("cache"), &["1"]);
    assert_eq!(code, 1);
    assert_eq!(stdout, "before\n");
    assert!(stderr.contains("error[E008]") && stderr.contains("--> crash.ry:1:13"), "{stderr}");
    let (_, _, expected) = rythme(&work, &["crash.ry", "1"]);
    assert_eq!(stderr, expected);
    let _ = std::fs::remove_dir_all(&work);
}

/// Each system that `rythme targets` shows is one that `--for` knows, and each one is there.
#[test]
fn targets_says_what_to_write_for_each_system() {
    let work = temp_dir("targets");
    let (code, stdout, stderr) = rythme(&work, &["targets"]);
    assert_eq!(code, 0, "{stderr}");
    let host = rythme::standalone::host_system();
    assert!(stdout.starts_with(&format!("  {host:<16}this computer: rythme build\n")), "{stdout}");
    for (system, _) in rythme::standalone::SYSTEMS {
        assert_eq!(stdout.contains(&format!("  {system:<16}rythme build --for {system}\n")), *system != host, "{system}: {stdout}");
    }
    assert_eq!(stdout.contains("--native"), rythme::native::SYSTEMS.iter().any(|s| s.0 == host), "{stdout}");
    assert_eq!(rythme(&work, &["targets", "all"]).0, 2);
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn a_program_with_errors_is_not_built() {
    let work = temp_dir("errors");
    write(&work, &[("bad.ry", "print(undefined_name + 1)\n")]);
    let (code, _, stderr) = rythme(&work, &["build", "bad.ry"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("error[E003]") && stderr.contains("✗ bad.ry: 1 error(s), nothing was built"), "{stderr}");
    assert!(!work.join(exe("bad")).exists());
    // Options it does not know, and a system it does not know.
    let (code, _, stderr) = rythme(&work, &["build", "bad.ry", "--fast"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("unknown option `--fast`"), "{stderr}");
    let (code, _, stderr) = rythme(&work, &["build", "bad.ry", "--for", "amiga"]);
    assert_eq!(code, 2);
    assert!(stderr.contains("unknown system `amiga`") && stderr.contains("windows-x86_64"), "{stderr}");
    let (code, stdout, _) = rythme(&work, &["build", "--help"]);
    assert_eq!(code, 0);
    assert!(stdout.starts_with("rythme build [FILE.ry] [-o OUTPUT] [--native] [--for SYSTEM]"), "{stdout}");
    let _ = std::fs::remove_dir_all(&work);
}

/// A pipe or a folder keeps its place: `-o` writes a program only at a new
/// path or over an ordinary file.
#[cfg(unix)]
#[test]
fn only_an_ordinary_file_is_replaced() {
    use std::os::unix::fs::FileTypeExt;
    let work = temp_dir("special");
    write(&work, &[("hello.ry", "print(\"hello\")\n"), ("old", "an old program")]);
    std::fs::create_dir(work.join("folder")).unwrap();
    assert!(Command::new("mkfifo").arg(work.join("pipe")).status().unwrap().success());
    let socket = std::os::unix::net::UnixListener::bind(work.join("socket")).unwrap();
    std::os::unix::fs::symlink("pipe", work.join("link")).unwrap();
    for path in ["pipe", "socket", "link"] {
        let (code, stdout, stderr) = rythme(&work, &["build", "hello.ry", "-o", path]);
        assert_eq!((code, stdout.as_str()), (1, ""), "{path}: {stderr}");
        assert!(stderr.contains(&format!("`{path}` is not an ordinary file (it is a device, a pipe or a socket)")), "{stderr}");
    }
    let (code, _, stderr) = rythme(&work, &["build", "hello.ry", "-o", "folder"]);
    assert!(code == 1 && stderr.contains("`folder` is a folder"), "{stderr}");
    for lang in ["fr", "es", "de", "pt", "zh", "it", "ja"] {
        let out = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(["build", "hello.ry", "-o", "pipe"])
            .current_dir(&work)
            .env("RYTHME_LANG", lang)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && said.contains("`pipe`") && !said.contains("ordinary file"), "{lang}: {said}");
    }
    let kind = |p: &str| std::fs::symlink_metadata(work.join(p)).unwrap().file_type();
    assert!(kind("pipe").is_fifo() && kind("socket").is_socket() && kind("link").is_symlink() && kind("folder").is_dir());
    assert!(!work.join(".pipe.new").exists());
    drop(socket);
    // An ordinary file is replaced, as before.
    let (code, _, stderr) = rythme(&work, &["build", "hello.ry", "-o", "old"]);
    assert_eq!(code, 0, "{stderr}");
    assert_eq!(start(&work.join("old"), &work, &work.join("cache"), &[]).1, "hello\n");
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn a_project_is_built_with_its_packages() {
    let work = temp_dir("project");
    write(
        &work,
        &[
            ("app/rythme.toml", "name = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\ntools = { path = \"../tools\" }\n"),
            (
                "app/src/main.ry",
                "use greeting\nuse tools\nuse tools/more\n\nprint(greeting.hello(\"World\"))\nprint(tools.twice(more.three()))\n",
            ),
            ("app/src/greeting.ry", "fn hello(name) = \"Hello, {name}!\"\n"),
            ("tools/rythme.toml", "name = \"tools\"\nversion = \"0.1.0\"\nentry = \"src/lib.ry\"\n"),
            ("tools/src/lib.ry", "fn twice(x) = x * 2\n"),
            ("tools/src/more.ry", "fn three() = 3\n"),
        ],
    );
    let app = work.join("app");
    let (code, stdout, stderr) = rythme(&app, &["install"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    // Without a file, at the root of the project: its program, named after it.
    let (code, stdout, stderr) = rythme(&app, &["build"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stdout.contains("4 Rythme file(s)"), "{stdout}");
    let program = work.join(exe("app-moved"));
    std::fs::rename(app.join(exe("app")), &program).unwrap();
    // The packages are inside: the folders can go.
    std::fs::remove_dir_all(&app).unwrap();
    std::fs::remove_dir_all(work.join("tools")).unwrap();
    let (code, stdout, stderr) = start(&program, &work, &work.join("cache"), &[]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(stdout, "Hello, World!\n6\n");
    let _ = std::fs::remove_dir_all(&work);
}

/// The program is written aside under a name that nobody can guess: a link
/// already there is not followed, and nothing is left beside the program.
#[cfg(unix)]
#[test]
fn a_link_beside_the_output_is_not_followed() {
    let work = temp_dir("link");
    write(&work, &[("p.ry", "print(1)\n"), ("kept.txt", "kept")]);
    std::os::unix::fs::symlink("kept.txt", work.join(".pp.new")).unwrap();
    let (code, stdout, stderr) = rythme(&work, &["build", "p.ry", "-o", "pp"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert_eq!(std::fs::read_to_string(work.join("kept.txt")).unwrap(), "kept");
    assert!(std::fs::symlink_metadata(work.join("pp")).unwrap().is_file());
    assert_eq!(std::fs::read_dir(&work).unwrap().count(), 4);
    assert_eq!(start(&work.join("pp"), &work, &work.join("cache"), &[]).1, "1\n");
    let _ = std::fs::remove_dir_all(&work);
}

// ---------------------------------------------------------------------------
// --for: the rythme of another system, from a fake release folder.

/// Serves the files under `dir` and returns the base URL.
#[cfg(unix)]
fn serve(dir: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(&stream);
            let mut request = String::new();
            if reader.read_line(&mut request).is_err() {
                continue;
            }
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
            }
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_string();
            let mut out = &stream;
            match std::fs::read(dir.join(path.trim_start_matches('/'))) {
                Ok(body) if !path.contains("..") => {
                    let _ = write!(
                        out,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = out.write_all(&body);
                }
                _ => {
                    let _ = write!(out, "HTTP/1.1 404 Not Found\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot found");
                }
            }
            let _ = out.flush();
        }
    });
    format!("http://{addr}")
}

#[cfg(unix)]
#[test]
fn builds_for_another_system_after_checking_the_checksum() {
    let work = temp_dir("for");
    write(&work, &[("hello.ry", "print(\"Hello from {args()}\")\n")]);
    // A fake rythme for Linux on arm64, as the release workflow packs it.
    // It knows built programs: it holds their marker.
    let fake = "#!/bin/sh\necho fake rythme\nexit 0\n# %RYTHME-PROGRAM%\n";
    write(&work, &[("stage/rythme", fake)]);
    let archive = work.join("rythme-linux-arm64.tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(work.join("stage")).arg("rythme").status().unwrap().success());
    let body = std::fs::read(&archive).unwrap();
    let tag = format!("v{}", env!("CARGO_PKG_VERSION"));
    let good = work.join("good").join(&tag);
    let bad = work.join("bad").join(&tag);
    for (dir, sum) in [(&good, rythme::sha256::hex(&body)), (&bad, rythme::sha256::hex(b"something else"))] {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("rythme-linux-arm64.tar.gz"), &body).unwrap();
        std::fs::write(dir.join("SHA256SUMS"), format!("{sum}  rythme-linux-arm64.tar.gz\n")).unwrap();
    }
    let base = serve(work.clone());
    let build = |site: &str, out: &str| {
        run(Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(["build", "hello.ry", "--for", "linux-arm64", "-o", out])
            .current_dir(&work)
            .env("RYTHME_DOWNLOAD_URL", format!("{base}/{site}")))
    };
    let (code, stdout, stderr) = build("good", "hello-arm64");
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stderr.contains("Downloading rythme-linux-arm64.tar.gz") && stderr.contains("Checksum verified (SHA-256)."), "{stderr}");
    assert!(stdout.contains("Built hello-arm64 for linux-arm64"), "{stdout}");
    // The rythme of that system, then the program.
    let built = std::fs::read(work.join("hello-arm64")).unwrap();
    assert!(built.starts_with(fake.as_bytes()));
    let payload = Payload::decode(payload_of(&built).expect("a trailer")).expect("a payload");
    assert_eq!(payload.main, "hello.ry");
    assert_eq!(payload.files, vec![("hello.ry".to_string(), "print(\"Hello from {args()}\")\n".to_string())]);
    let ran = Command::new(work.join("hello-arm64")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "fake rythme\n");
    // A wrong checksum: nothing is written.
    let (code, _, stderr) = build("bad", "hello-bad");
    assert_eq!(code, 1);
    assert!(stderr.contains("checksum") && stderr.contains("nothing was built"), "{stderr}");
    assert!(!work.join("hello-bad").exists());
    // A rythme made before `rythme build`: refused.
    let old = work.join("old").join(&tag);
    write(&work, &[("stage/rythme", "#!/bin/sh\necho old rythme\n")]);
    let archive = work.join("old.tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(work.join("stage")).arg("rythme").status().unwrap().success());
    let body = std::fs::read(&archive).unwrap();
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("rythme-linux-arm64.tar.gz"), &body).unwrap();
    std::fs::write(old.join("SHA256SUMS"), format!("{}  rythme-linux-arm64.tar.gz\n", rythme::sha256::hex(&body))).unwrap();
    let (code, _, stderr) = build("old", "hello-old");
    assert_eq!(code, 1);
    assert!(stderr.contains("cannot run programs made by `rythme build`"), "{stderr}");
    assert!(!work.join("hello-old").exists());
    // A version that is not there.
    let (code, _, stderr) = build("nowhere", "hello-none");
    assert_eq!(code, 1);
    assert!(stderr.contains("could not download"), "{stderr}");
    let _ = std::fs::remove_dir_all(&work);
}

/// A `rythme-native` that is a script: it writes a program, or refuses.
#[cfg(unix)]
const COMPILER: &str = "#!/bin/sh
[ \"$1 $2 $3\" = 'build --quiet -o' ] || exit 9
if grep -q help \"$5\"; then echo \"refused ($RYTHME_LANG)\" >&2; exit 1; fi
printf '#!/bin/sh\\necho machine code: $1\\n' > \"$4\"
chmod +x \"$4\"
";

#[cfg(unix)]
#[test]
fn builds_machine_code_with_a_compiler_downloaded_once() {
    let work = temp_dir("native");
    write(&work, &[("hello.ry", "print(\"Hello\")\n"), ("help.ry", "help(len)\n"), ("bad.ry", "print(x)\n")]);
    write(&work, &[("stage/rythme-native", COMPILER)]);
    let program = work.join("stage/rythme-native");
    std::fs::set_permissions(&program, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let system = rythme::standalone::host_system();
    let asset = rythme::native::SYSTEMS.iter().find(|s| s.0 == system).expect("a system of the tests").1;
    let archive = work.join(asset);
    assert!(Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(work.join("stage"))
        .arg("rythme-native")
        .status()
        .unwrap()
        .success());
    let body = std::fs::read(&archive).unwrap();
    for (site, sum) in [("good", rythme::sha256::hex(&body)), ("bad", rythme::sha256::hex(b"something else"))] {
        let dir = work.join(site).join(format!("v{}", env!("CARGO_PKG_VERSION")));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(asset), &body).unwrap();
        std::fs::write(dir.join("SHA256SUMS"), format!("{sum}  {asset}\n")).unwrap();
    }
    let base = serve(work.clone());
    let build = |site: &str, args: &[&str]| {
        run(Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(["build", "--native"])
            .args(args)
            .current_dir(&work)
            .env_remove("RYTHME_NATIVE")
            .env("RYTHME_HOME", work.join("home"))
            .env("RYTHME_DOWNLOAD_URL", format!("{base}/{site}")))
    };
    // A wrong checksum: nothing is kept, nothing is built.
    let (code, _, stderr) = build("bad", &["hello.ry"]);
    assert!(code == 1 && stderr.contains("checksum") && stderr.contains("nothing was built"), "{stderr}");
    assert!(!work.join("hello").exists() && std::fs::read_dir(work.join("home/native")).unwrap().next().is_none());
    // The first time, it comes from the releases; then it is there.
    let (code, stdout, stderr) = build("good", &["hello.ry", "-o", "out/hello"]);
    assert_eq!(code, 0, "{stdout}{stderr}");
    assert!(stderr.contains(&format!("Downloading {asset}")) && stderr.contains("Checksum verified (SHA-256)."), "{stderr}");
    assert!(stderr.contains("for the next times"), "{stderr}");
    assert!(stdout.contains(&format!("Built out/hello for {system} (machine code): 1 Rythme file(s)")), "{stdout}");
    let ran = Command::new(work.join("out/hello")).arg("Ada").output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "machine code: Ada\n");
    let (code, stdout, stderr) = build("nowhere", &["hello.ry", "--for", &system]);
    assert!(code == 0 && stderr.is_empty() && stdout.contains("Built hello for"), "{stdout}{stderr}");
    // What it refuses, it says itself.
    let (code, stdout, stderr) = build("nowhere", &["help.ry"]);
    assert_eq!((code, stdout.as_str(), stderr.trim()), (1, "", "refused (en)"));
    assert!(!work.join("help").exists());
    // The errors of the program are those of `rythme check`, before anything else.
    let (code, _, stderr) = build("nowhere", &["bad.ry"]);
    assert!(code == 1 && stderr.contains("E003") && stderr.contains("nothing was built"), "{stderr}");
    // For another system, or a compiler that is not there.
    let other = if system == "linux-arm64" { "linux-x86_64" } else { "linux-arm64" };
    let (code, _, stderr) = build("nowhere", &["hello.ry", "--for", other]);
    assert!(code == 2 && stderr.contains("for this computer only"), "{stderr}");
    let (code, _, stderr) = run(Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(["build", "--native", "hello.ry"])
        .current_dir(&work)
        .env("RYTHME_NATIVE", work.join("not-there")));
    assert!(code == 1 && stderr.contains("cannot run"), "{stderr}");
    let _ = std::fs::remove_dir_all(&work);
}
