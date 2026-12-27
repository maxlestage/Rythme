//! Files, folders and the system: folders are listed, created and never
//! deleted, file information, the lines of the standard input, paths of
//! Linux, macOS and Windows, the options of the command line, exit codes.
//! Every function that touches the system gives a Result with a clear error.

mod common;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use common::{fails, ok, rythme, Run};

/// A new empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rythme-system-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `code` in the folder `dir`, with `words` after it and `input` on the standard input.
fn run_in(dir: &Path, lang: &str, code: &str, words: &[&str], input: &str) -> Run {
    std::fs::write(dir.join("prog.ry"), code).unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .arg("prog.ry")
        .args(words)
        .current_dir(dir)
        .env("RYTHME_LANG", lang)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run rythme");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    Run {
        stdout: String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n"),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        code: out.status.code().unwrap_or(-1),
    }
}

#[track_caller]
fn prints(dir: &Path, code: &str, expected: &str) {
    let r = run_in(dir, "en", code, &[], "");
    assert_eq!(r.code, 0, "code:\n{code}\nstderr:\n{}", r.stderr);
    assert_eq!(r.stdout.trim_end(), expected, "code:\n{code}");
}

#[test]
fn folders_are_created_listed_and_never_deleted() {
    let dir = folder("folders");
    prints(
        &dir,
        r#"print(create_folder("a/b/c") create_folder("a/b") list_folder("a") list_folder("a/b/c"))"#,
        r#"Ok(()) Ok(()) Ok(["b"]) Ok([])"#,
    );
    assert!(dir.join("a/b/c").is_dir());
    std::fs::write(dir.join("a/z.txt"), "z").unwrap();
    std::fs::write(dir.join("a/B.txt"), "b").unwrap();
    std::fs::write(dir.join("a/é.txt"), "e").unwrap();
    // In order, with the files and the folders, but not what is inside the folders.
    prints(&dir, r#"print(list_folder("a"))"#, r#"Ok(["B.txt" "b" "z.txt" "é.txt"])"#);
    prints(&dir, r#"print(list_folder("."))"#, r#"Ok(["a" "prog.ry"])"#);
    prints(
        &dir,
        r#"print(list_folder("missing") list_folder("a/z.txt") list_folder(""))"#,
        r#"Err("folder not found: missing") Err("a/z.txt is a file, not a folder: `read_file` reads a file") Err("the path is empty: write \".\" for the current folder")"#,
    );
    prints(&dir, r#"print(create_folder("a/z.txt"))"#, r#"Err("a/z.txt already exists, and it is a file, not a folder")"#);
    // `delete_file` deletes one file, never a folder, even an empty one.
    prints(
        &dir,
        r#"print(delete_file("a/z.txt") delete_file("a/z.txt") delete_file("a/b/c") delete_file("a") delete_file(""))"#,
        r#"Ok(()) Err("file not found: a/z.txt") Err("a/b/c is a folder: `delete_file` deletes only files, never folders") Err("a is a folder: `delete_file` deletes only files, never folders") Err("the path is empty: write \".\" for the current folder")"#,
    );
    assert!(!dir.join("a/z.txt").exists() && dir.join("a/b/c").is_dir() && dir.join("a/B.txt").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn deleting_a_link_keeps_what_it_points_to() {
    let dir = folder("links");
    std::fs::create_dir(dir.join("kept")).unwrap();
    std::fs::write(dir.join("kept/data.txt"), "data").unwrap();
    std::os::unix::fs::symlink(dir.join("kept/data.txt"), dir.join("file-link")).unwrap();
    std::os::unix::fs::symlink(dir.join("kept"), dir.join("folder-link")).unwrap();
    prints(&dir, r#"print(delete_file("file-link") delete_file("folder-link"))"#, "Ok(()) Ok(())");
    assert!(dir.join("kept/data.txt").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_are_copied_and_moved_without_losing_any() {
    let dir = folder("copy");
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| format!("{:?}", e.kind()));
    write("a.txt", "A");
    write("b.txt", "a longer text");
    std::fs::create_dir_all(dir.join("d/e/empty")).unwrap();
    write("d/e/x.txt", "X");
    // Onto a file: its content is replaced, as `write_file` does.
    prints(&dir, r#"print(copy_file("a.txt" "new.txt") copy_file("a.txt" "b.txt"))"#, "Ok(()) Ok(())");
    assert_eq!((read("a.txt"), read("b.txt"), read("new.txt")), ("A".into(), "A".into(), "A".into()));
    // Onto itself, written in two ways: nothing is lost.
    prints(
        &dir,
        r#"print(copy_file("a.txt" "a.txt") copy_file("a.txt" "d/../a.txt") move_file("a.txt" "./a.txt"))"#,
        "Ok(()) Ok(()) Ok(())",
    );
    assert_eq!(read("a.txt"), "A");
    // Folders, with all that they hold, and only to a new place.
    prints(
        &dir,
        r#"print(copy_file("d" "d2") file_info("d2/e/empty") |> map(fn(i) = i.is_folder))
print(copy_file("d" "d2"))
print(copy_file("d" "d/e/inside") move_file("d" "d/e/inside") move_file("d" "d"))
print(copy_file("a.txt" "d") move_file("a.txt" "d"))
print(copy_file("d" "a.txt") move_file("d" "a.txt"))
print(move_file("d2" "d"))"#,
        r#"Ok(()) Ok(true)
Err("the folder d2 already exists: give the name of a new folder")
Err("d/e/inside is inside the folder d: a folder cannot go into itself") Err("d/e/inside is inside the folder d: a folder cannot go into itself") Ok(())
Err("d is a folder: write d/a.txt") Err("d is a folder: write d/a.txt")
Err("a.txt already exists, and it is a file, not a folder") Err("a.txt already exists, and it is a file, not a folder")
Err("the folder d already exists: give the name of a new folder")"#,
    );
    assert_eq!((read("a.txt"), read("d/e/x.txt"), read("d2/e/x.txt")), ("A".into(), "X".into(), "X".into()));
    // Moved: gone from the old place.
    write("c.txt", "C");
    prints(&dir, r#"print(move_file("c.txt" "a.txt") move_file("d2" "d3") move_file("d3/e/x.txt" "y.txt"))"#, "Ok(()) Ok(()) Ok(())");
    assert_eq!((read("a.txt"), read("c.txt"), read("y.txt")), ("C".into(), "NotFound".into(), "X".into()));
    assert!(dir.join("d3/e/empty").is_dir() && !dir.join("d2").exists());
    // When it fails, the source is still there.
    prints(
        &dir,
        r#"print(copy_file("no.txt" "b.txt") move_file("no.txt" "b.txt") move_file("a.txt" "no/b.txt") copy_file("" "b") move_file("a.txt" ""))"#,
        r#"Err("file not found: no.txt") Err("file not found: no.txt") Err("folder not found: no") Err("the path is empty: write \".\" for the current folder") Err("the path is empty: write \".\" for the current folder")"#,
    );
    assert_eq!((read("a.txt"), read("b.txt")), ("C".into(), "A".into()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A pipe is written into, and stays a pipe: only a real file is replaced.
#[cfg(unix)]
#[test]
fn a_pipe_is_never_replaced_by_a_file() {
    use std::io::Read;
    use std::os::unix::fs::FileTypeExt;
    let dir = folder("pipe");
    std::fs::write(dir.join("a.txt"), "A").unwrap();
    assert!(Command::new("mkfifo").arg(dir.join("pipe")).status().unwrap().success());
    // Open on both sides, so that nobody waits.
    let mut pipe = std::fs::OpenOptions::new().read(true).write(true).open(dir.join("pipe")).unwrap();
    let mut received = |code: &str, expected: &str| {
        prints(&dir, code, "Ok(())");
        assert!(std::fs::symlink_metadata(dir.join("pipe")).unwrap().file_type().is_fifo(), "{code}");
        let mut got = vec![0; expected.len()];
        pipe.read_exact(&mut got).unwrap();
        assert_eq!(String::from_utf8_lossy(&got), expected, "{code}");
    };
    received(r#"print(write_file("pipe" "one"))"#, "one");
    received(r#"print(append_file("pipe" "two"))"#, "two");
    received(r#"print(write_bytes("pipe" [65 66]))"#, "AB");
    prints(&dir, r#"print(save_png(render(2 2 []) "pipe"))"#, "Ok(())");
    if cfg!(target_os = "linux") {
        // (The rest of the image is still in the pipe.)
        prints(&dir, r#"print(copy_file("a.txt" "pipe"))"#, "Ok(())");
    }
    // A move puts one thing in the place of another: it is refused there.
    prints(&dir, r#"print(move_file("a.txt" "pipe"))"#, r#"Err("pipe is neither a file nor a folder")"#);
    assert!(std::fs::symlink_metadata(dir.join("pipe")).unwrap().file_type().is_fifo());
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "A");
    std::fs::write(dir.join("lib.ry"), "# Twice x.\nfn twice(x) = x * 2\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rythme")).args(["doc", "lib.ry", "-o", "pipe"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(std::fs::symlink_metadata(dir.join("pipe")).unwrap().file_type().is_fifo());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn links_are_not_followed_too_far() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = folder("copy-links");
    std::fs::create_dir(dir.join("d")).unwrap();
    std::fs::write(dir.join("a.txt"), "A").unwrap();
    std::fs::write(dir.join("d/run.sh"), "x").unwrap();
    std::fs::set_permissions(dir.join("d/run.sh"), std::fs::Permissions::from_mode(0o750)).unwrap();
    symlink("../a.txt", dir.join("d/link")).unwrap();
    symlink("..", dir.join("d/loop")).unwrap();
    std::fs::hard_link(dir.join("a.txt"), dir.join("hard")).unwrap();
    // A link in a folder is copied as a link: no endless copy.
    prints(&dir, r#"print(copy_file("d" "d2") find_files("d2" "*"))"#, r#"Ok(()) Ok(["d2/link" "d2/run.sh"])"#);
    assert_eq!(std::fs::read_link(dir.join("d2/link")).unwrap(), Path::new("../a.txt"));
    assert_eq!(std::fs::metadata(dir.join("d2/run.sh")).unwrap().permissions().mode() & 0o777, 0o750);
    // The link given is what it points to for a copy, itself for a move.
    prints(
        &dir,
        r#"print(copy_file("d/link" "copy.txt") copy_file("d/link" "a.txt") copy_file("a.txt" "hard") move_file("d/link" "a.txt") move_file("a.txt" "hard"))"#,
        r#"Ok(()) Ok(()) Ok(()) Err("d/link and a.txt are the same file: nothing was moved") Err("a.txt and hard are the same file: nothing was moved")"#,
    );
    assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "A");
    assert!(!std::fs::symlink_metadata(dir.join("copy.txt")).unwrap().is_symlink());
    prints(&dir, r#"print(move_file("d/link" "e") read_file("a.txt"))"#, r#"Ok(()) Ok("A")"#);
    assert_eq!(std::fs::read_link(dir.join("e")).unwrap(), Path::new("../a.txt"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A copy belongs to the one who makes it: no rights of another user, and a
/// file that exists keeps its own.
#[cfg(unix)]
#[test]
fn the_rights_of_a_copy() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("rights");
    let mode = |name: &str| std::fs::metadata(dir.join(name)).unwrap().permissions().mode() & 0o7777;
    let set = |name: &str, mode: u32| std::fs::set_permissions(dir.join(name), std::fs::Permissions::from_mode(mode)).unwrap();
    for name in ["tool", "secret"] {
        std::fs::write(dir.join(name), name).unwrap();
    }
    std::fs::create_dir(dir.join("d")).unwrap();
    std::fs::write(dir.join("d/x"), "x").unwrap();
    set("tool", 0o4755);
    set("secret", 0o600);
    set("d", 0o555);
    prints(
        &dir,
        r#"print(copy_file("tool" "tool2") copy_file("tool" "secret") copy_file("d" "d2") read_file("secret") read_file("d2/x"))"#,
        r#"Ok(()) Ok(()) Ok(()) Ok("tool") Ok("x")"#,
    );
    assert_eq!((mode("tool2"), mode("secret"), mode("d2")), (0o755, 0o600, 0o555));
    set("d", 0o755);
    set("d2", 0o755);
    let _ = std::fs::remove_dir_all(&dir);
}

/// From one disk to another, where this computer has two.
#[cfg(target_os = "linux")]
#[test]
fn files_move_from_one_disk_to_another() {
    use std::os::unix::fs::MetadataExt;
    let dir = folder("disks");
    let disk = |p: &Path| std::fs::metadata(p).map(|m| m.dev()).ok();
    let shm = Path::new("/dev/shm");
    if disk(shm).is_none() || disk(shm) == disk(&dir) {
        eprintln!("one disk only: not tested");
        return;
    }
    let other = shm.join(format!("rythme-system-{}-disks", std::process::id()));
    std::fs::create_dir(&other).unwrap();
    std::fs::create_dir_all(dir.join("d/e")).unwrap();
    std::fs::write(dir.join("d/e/x.txt"), "X").unwrap();
    std::fs::write(dir.join("a.txt"), "A").unwrap();
    std::fs::write(other.join("a.txt"), "old").unwrap();
    std::os::unix::fs::symlink("nowhere", dir.join("d/link")).unwrap();
    // A folder where nothing can be written.
    let mode = |mode: u32| std::os::unix::fs::PermissionsExt::from_mode(mode);
    std::fs::set_permissions(dir.join("d/e"), mode(0o555)).unwrap();
    let to = other.to_string_lossy();
    prints(
        &dir,
        &format!(
            "print(move_file(\"d\" \"{to}/d\") move_file(\"a.txt\" \"{to}/a.txt\") file_exists(\"d\") file_exists(\"a.txt\"))\n\
             print(list_folder(\"{to}\") read_file(\"{to}/a.txt\") read_file(\"{to}/d/e/x.txt\"))\n\
             print(move_file(\"{to}/d\" \"missing/d\") move_file(\"{to}/d\" \"back\") list_folder(\"back\") list_folder(\"{to}\"))"
        ),
        "Ok(()) Ok(()) false false\nOk([\"a.txt\" \"d\"]) Ok(\"A\") Ok(\"X\")\n\
         Err(\"folder not found: missing\") Ok(()) Ok([\"e\" \"link\"]) Ok([\"a.txt\"])",
    );
    assert_eq!(std::fs::metadata(dir.join("back/e")).unwrap().mode() & 0o777, 0o555);
    std::fs::set_permissions(dir.join("back/e"), mode(0o755)).unwrap();
    let _ = std::fs::remove_dir_all(&other);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_are_found_by_their_names() {
    let dir = folder("find");
    for file in ["b.txt", "a.md", "x/c.txt", "x/y/d.txt", "x/y/été.md", ".hidden/e.txt"] {
        std::fs::create_dir_all(dir.join(file).parent().unwrap()).unwrap();
        std::fs::write(dir.join(file), "").unwrap();
    }
    for (folder, pattern, expected) in [
        (".", "*.txt", r#"[".hidden/e.txt" "b.txt" "x/c.txt" "x/y/d.txt"]"#),
        ("x", "*.txt", r#"["x/c.txt" "x/y/d.txt"]"#),
        ("x/", "?.txt", r#"["x/c.txt" "x/y/d.txt"]"#),
        (".", "x/*.txt", r#"["x/c.txt"]"#),
        (".", "x/**/*.txt", r#"["x/c.txt" "x/y/d.txt"]"#),
        (".", "**/y/*", r#"["x/y/d.txt" "x/y/été.md"]"#),
        (".", "???.md", r#"["x/y/été.md"]"#),
        (".", "*.png", "[]"),
    ] {
        let code = format!("print(find_files(\"{folder}\" \"{pattern}\") |> map(fn(all) = map(all fn(f) = replace(f \"\\\\\" \"/\"))))");
        prints(&dir, &code, &format!("Ok({expected})"));
    }
    prints(
        &dir,
        r#"print(find_files("no" "*") find_files("b.txt" "*"))"#,
        r#"Err("folder not found: no") Err("b.txt is a file, not a folder")"#,
    );
    // The files of a folder whose name is not UTF-8 are found too.
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = dir.join(std::ffi::OsStr::from_bytes(b"caf\xe9"));
        std::fs::create_dir(&odd).unwrap();
        std::fs::write(odd.join("in.png"), "").unwrap();
        prints(&dir, r#"print(find_files("." "*.png"))"#, "Ok([\"caf\u{fffd}/in.png\"])");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn bytes_of_files_and_folders_of_the_program() {
    let dir = folder("bytes");
    prints(
        &dir,
        r#"print(write_bytes("b.bin" [0 255 10 13]) read_bytes("b.bin") write_bytes("e.bin" []) read_bytes("e.bin"))
print(write_bytes("t.txt" bytes("é")) read_file("t.txt") read_bytes("no.bin") is_err(read_bytes(".")))"#,
        "Ok(()) Ok([0 255 10 13]) Ok(()) Ok([])\nOk(()) Ok(\"é\") Err(\"file not found: no.bin\") true",
    );
    assert_eq!(std::fs::read(dir.join("b.bin")).unwrap(), [0, 255, 10, 13]);
    // A wrong byte: nothing is written.
    for list in ["[1 256]", "[-1]", "[1.0]", "[\"a\"]"] {
        let r = run_in(&dir, "en", &format!("print(write_bytes(\"b.bin\" {list}))"), &[], "");
        assert!(r.code == 1 && r.stderr.contains("whole numbers from 0 to 255"), "{list}: {}", r.stderr);
    }
    assert_eq!(std::fs::read(dir.join("b.bin")).unwrap(), [0, 255, 10, 13]);

    let r = run_in(&dir, "en", "print(unwrap(current_folder()))\nfor _ in 1..2 do print(unwrap(temp_folder()))", &[], "");
    let lines: Vec<&str> = r.stdout.lines().collect();
    assert_eq!(Path::new(lines[0]).canonicalize().unwrap(), dir.canonicalize().unwrap(), "{}", r.stderr);
    assert_ne!(lines[1], lines[2]);
    for made in &lines[1..] {
        assert_eq!(std::fs::read_dir(made).unwrap().count(), 0, "a new folder is empty");
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::MetadataExt::mode(&std::fs::metadata(made).unwrap()) & 0o777, 0o700);
        std::fs::remove_dir(made).unwrap();
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn file_info_tells_what_a_path_is() {
    let dir = folder("info");
    std::fs::write(dir.join("notes.txt"), "hello world").unwrap();
    std::fs::write(dir.join("empty.txt"), "").unwrap();
    std::fs::create_dir(dir.join("photos")).unwrap();
    prints(
        &dir,
        r#"print(file_info("notes.txt") file_info("empty.txt") file_info("photos") file_info("photos/"))"#,
        "Ok({is_folder: false size: 11}) Ok({is_folder: false size: 0}) Ok({is_folder: true size: 0}) Ok({is_folder: true size: 0})",
    );
    prints(
        &dir,
        r#"print(file_info("nope.txt") file_info(""))"#,
        r#"Err("file not found: nope.txt") Err("the path is empty: write \".\" for the current folder")"#,
    );
    prints(&dir, r#"print(file_exists("photos") file_exists("notes.txt") file_exists("nope"))"#, "true true false");
    // The checker knows the fields: a mistake is found before running.
    let r = run_in(&dir, "en", "info = unwrap(file_info(\"notes.txt\"))\nprint(info.size - \"bytes\")\n", &[], "");
    assert_eq!(r.code, 1, "{}", r.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn errors_are_written_in_the_language_of_the_messages() {
    let dir = folder("french");
    std::fs::create_dir(dir.join("d")).unwrap();
    let code = r#"print(list_folder("x") file_info("x") delete_file("d") create_folder("prog.ry") options(["--a" "--a"]))"#;
    let r = run_in(&dir, "fr", code, &[], "");
    assert_eq!(
        r.stdout.trim_end(),
        r#"Err("dossier introuvable : x") Err("fichier introuvable : x") Err("d est un dossier : `delete_file` supprime seulement des fichiers, jamais des dossiers") Err("prog.ry existe déjà, et c'est un fichier, pas un dossier") Err("l'option `a` est donnée deux fois")"#
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn input_lines_reads_until_the_end() {
    let dir = folder("input");
    let code = "print(input_lines())\n";
    for (input, expected) in [
        ("Ada\nAlan\n", r#"Ok(["Ada" "Alan"])"#),
        ("Ada\nAlan", r#"Ok(["Ada" "Alan"])"#),
        ("one\r\ntwo\r\n", r#"Ok(["one" "two"])"#),
        ("\n\nx\n", r#"Ok(["" "" "x"])"#),
        ("", "Ok([])"),
        ("é ü\n", r#"Ok(["é ü"])"#),
    ] {
        let r = run_in(&dir, "en", code, &[], input);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert_eq!(r.stdout.trim_end(), expected, "input {input:?}");
    }
    // After `input`, the lines that are left.
    let r = run_in(&dir, "en", "name = input()\nprint(name input_lines())\n", &[], "Ada\nb\nc\n");
    assert_eq!(r.stdout.trim_end(), r#"Ada Ok(["b" "c"])"#);
    // Then nothing more: `input` stops, `input_lines` gives no lines.
    let r = run_in(&dir, "en", "print(input_lines() input_lines())\ninput()\n", &[], "a\n");
    assert_eq!(r.stdout.trim_end(), r#"Ok(["a"]) Ok([])"#);
    assert!(r.stderr.contains("E017"), "{}", r.stderr);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn paths_of_linux_and_macos() {
    ok(
        r#"print(join_path(["data" "2024" "notes.txt"]) join_path(["/" "home" "ada"]) join_path(["/home/" "ada/" "x"]))"#,
        "data/2024/notes.txt /home/ada /home/ada/x",
    );
    ok(r#"print(join_path(["" "a" "" "b"]) join_path([]) join_path(["a"]) join_path(["/"]) join_path([".." "." "x"]))"#, "a/b  a / .././x");
    ok(
        r#"print(split_path("/home/ada/notes.txt") split_path("a//b/") split_path("") split_path("/") split_path("../x"))"#,
        r#"["/" "home" "ada" "notes.txt"] ["a" "b"] [] ["/"] [".." "x"]"#,
    );
    ok(
        r#"print(split_path("photos/cat.jpg") |> last split_path("/Users/ada/Documents") |> join_path)"#,
        r#"Some("cat.jpg") /Users/ada/Documents"#,
    );
    ok(
        r#"print(join_path(["dossier" "été" "photo 1.jpg"]) split_path("dossier/été/photo 1.jpg"))"#,
        r#"dossier/été/photo 1.jpg ["dossier" "été" "photo 1.jpg"]"#,
    );
}

#[test]
fn paths_of_windows() {
    ok(
        r#"print(join_path(["C:\\Users" "ada" "notes.txt"]) join_path(["C:\\" "Users"]) join_path(["C:/" "Users"]))"#,
        r"C:\Users\ada\notes.txt C:\Users C:/Users",
    );
    // With both separators, `/`: Windows understands it too.
    ok(r#"print(join_path(["C:\\Users" "ada/notes.txt"]) join_path(["photos" "2024"]))"#, r"C:\Users/ada/notes.txt photos/2024");
    ok(
        r#"print(split_path("C:\\Users\\ada\\notes.txt") split_path("C:/Users/ada") split_path("D:notes.txt"))"#,
        r#"["C:\\" "Users" "ada" "notes.txt"] ["C:/" "Users" "ada"] ["D:" "notes.txt"]"#,
    );
    ok(
        r#"print(split_path("\\\\server\\share\\x.txt") split_path("\\\\server\\share\\x.txt") |> join_path)"#,
        r#"["\\\\" "server" "share" "x.txt"] \\server\share\x.txt"#,
    );
    ok(r#"print(split_path("C:\\Users\\ada\\") |> join_path split_path("a\\b/c"))"#, r#"C:\Users\ada ["a" "b" "c"]"#);
}

#[test]
fn a_path_never_leaves_its_folder_by_surprise() {
    for code in [
        r#"join_path(["data" "/etc/passwd"])"#,
        r#"join_path(["data" "\\Windows"])"#,
        r#"join_path(["data" "C:\\Windows"])"#,
        r#"join_path(["data" "c:"])"#,
    ] {
        let r = fails(code, "E023");
        assert!(r.stderr.contains("only the first part of a path can start at a root"), "{}", r.stderr);
    }
    let r = fails(r#"join_path(["photos" 2024])"#, "E023");
    assert!(
        r.stderr.contains("`join_path` needs a list of texts, but it contains Int 2024") && r.stderr.contains("text(value)"),
        "{}",
        r.stderr
    );
    fails(r#"join_path("a/b")"#, "E005");
    fails("split_path(1)", "E005");
}

#[test]
fn options_are_read_into_a_record() {
    ok(
        r#"print(options(["--dry-run" "--name=Ada" "notes.txt" "-v" "more.txt"]))"#,
        r#"Ok({args: ["notes.txt" "more.txt"] dry_run: true name: "Ada" v: true})"#,
    );
    ok(
        r#"print(options([]) options(["-"]) options(["-5" "-0.5"]) options(["--n="]) options(["--sep=a=b"]))"#,
        r#"Ok({args: []}) Ok({args: ["-"]}) Ok({args: ["-5" "-0.5"]}) Ok({args: [] n: ""}) Ok({args: [] sep: "a=b"})"#,
    );
    ok(r#"print(options(["--" "--x" "-v"]) options(["--été" "-é"]))"#, r#"Ok({args: ["--x" "-v"]}) Ok({args: [] été: true é: true})"#);
    for (words, error) in [
        (r#"["--a" "--a=1"]"#, "the option `a` is given twice"),
        (r#"["--dry-run" "--dry_run"]"#, "the option `dry_run` is given twice"),
        (
            r#"["-abc"]"#,
            "`-abc` is not an option that Rythme understands: write `--abc` for a long name, or `-a -b` for several one-letter options",
        ),
        (r#"["--1x"]"#, "`--1x` is not a valid option"),
        (r#"["--=x"]"#, "`--=x` is not a valid option"),
        (r#"["-?"]"#, "`-?` is not a valid option"),
        (r#"["--a b"]"#, "`--a b` is not a valid option"),
        (r#"["--args"]"#, "`--args` cannot be an option: the field `args` holds the words that are not options"),
    ] {
        let r = rythme(&["-e", &format!("print(options({words}))")]);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert!(r.stdout.starts_with("Err(\"") && r.stdout.contains(error), "{words}: {}", r.stdout);
    }
    let r = fails(r#"options(["a" 1])"#, "E023");
    assert!(r.stderr.contains("`options` needs a list of texts"), "{}", r.stderr);
    fails(r#"options("--verbose")"#, "E005");
}

#[test]
fn options_come_from_the_command_line() {
    let dir = folder("options");
    let code = r#"opts = unwrap(options())
name = unwrap_or(get(opts "name") "World")
print("Hello, {name}!" opts.args contains(opts "loud") args())
"#;
    let r = run_in(&dir, "en", code, &["--name=Ada", "notes.txt", "--loud"], "");
    assert_eq!(r.stdout.trim_end(), r#"Hello, Ada! ["notes.txt"] true ["--name=Ada" "notes.txt" "--loud"]"#, "{}", r.stderr);
    let r = run_in(&dir, "en", code, &[], "");
    assert_eq!(r.stdout.trim_end(), "Hello, World! [] false []", "{}", r.stderr);
    // A mistake on the command line is an `Err`: the program explains it and chooses its exit code.
    let code =
        "match options()\n  Ok(o) -> print(o)\n  Err(e) -> do\n    print(\"usage: prog.ry [--name=NAME]: {e}\")\n    exit(2)\n  end\nend\n";
    let r = run_in(&dir, "en", code, &["-xyz"], "");
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stdout.starts_with("usage: prog.ry [--name=NAME]: `-xyz` is not an option"), "{}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exit_codes_are_the_documented_ones() {
    let dir = folder("exit");
    assert_eq!(run_in(&dir, "en", "print(1)\n", &[], "").code, 0);
    assert_eq!(run_in(&dir, "en", "print(1 / 0)\n", &[], "").code, 1);
    assert_eq!(run_in(&dir, "en", "print(\n", &[], "").code, 1);
    assert_eq!(run_in(&dir, "en", "exit(3)\n", &[], "").code, 3);
    assert_eq!(run_in(&dir, "en", "exit()\n", &[], "").code, 0);
    assert_eq!(run_in(&dir, "en", "exit(256)\n", &[], "").code, 1);
    assert_eq!(rythme(&["frobnicate"]).code, 2);
    // `rythme help system` explains them.
    let r = rythme(&["help", "system"]);
    assert!(r.stdout.contains("Exit codes") && r.stdout.contains("101") && r.stdout.contains("list_folder"), "{}", r.stdout);
    let r = common::rythme_lang("fr", &["help", "dossiers"]);
    assert!(r.stdout.contains("Codes de sortie"), "{}", r.stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn names_of_other_languages_point_to_these_functions() {
    for (name, rythme_name) in [
        ("listdir", "list_folder"),
        ("mkdir", "create_folder"),
        ("makedirs", "create_folder"),
        ("unlink", "delete_file"),
        ("stat", "file_info"),
        ("path_join", "join_path"),
        ("argparse", "options"),
        ("stdin_lines", "input_lines"),
        ("copyfile", "copy_file"),
        ("rename", "move_file"),
        ("rglob", "find_files"),
        ("getcwd", "current_folder"),
        ("mkdtemp", "temp_folder"),
        ("popen", "run"),
    ] {
        let r = rythme(&["-e", &format!("{name}(\"x\")")]);
        assert!(r.stderr.contains(&format!("in Rythme, this is called `{rythme_name}`")), "{name}: {}", r.stderr);
    }
}

#[test]
fn the_checker_knows_what_these_functions_give() {
    let dir = folder("check");
    for (code, error) in [
        ("x = list_folder(\".\") + 1\n", "E005"),
        ("n = len(split_path(5))\n", "E005"),
        ("x = join_path(\"a\")\n", "E005"),
        ("x = len(file_info(\"a\"))\n", "E005"),
        ("x = find_files(\".\") + 1\n", "E004"),
        ("x = sum(read_bytes(\"a\"))\n", "E005"),
        ("x = write_bytes(\"a\" \"b\")\n", "E005"),
        ("x = run(\"a\") + \"b\"\n", "E005"),
        ("x = run(\"a\" {second: 5})\n", "E023"),
        ("x = http_request(\"PUT\" \"http://a\" {header: {a: \"b\"}})\n", "E023"),
    ] {
        std::fs::write(dir.join("prog.ry"), code).unwrap();
        let r = Command::new(env!("CARGO_BIN_EXE_rythme"))
            .args(["check", "prog.ry"])
            .current_dir(&dir)
            .env("RYTHME_LANG", "en")
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&r.stderr);
        assert!(stderr.contains(error), "{code}: {stderr}");
    }
    // A correct program is never rejected.
    std::fs::write(
        dir.join("prog.ry"),
        "o = unwrap(options())\nprint(o.args get(o \"x\") contains(o \"verbose\"))\ninfo = file_info(\"prog.ry\")\nprint(map(info fn(i) = i.size + 1) join_path(split_path(\"a/b\")))\nprint(map(input_lines() len) map(list_folder(\".\") fn(names) = len(names)))\n",
    )
    .unwrap();
    let r = Command::new(env!("CARGO_BIN_EXE_rythme"))
        .args(["check", "prog.ry"])
        .current_dir(&dir)
        .env("RYTHME_LANG", "en")
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(r.status.success() && String::from_utf8_lossy(&r.stderr).is_empty(), "{}", String::from_utf8_lossy(&r.stderr));
    let _ = std::fs::remove_dir_all(&dir);
}
