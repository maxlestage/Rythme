//! Copying, moving and finding files, the bytes of a file, and the folders
//! of the running program. Nothing here can lose the source of a copy or of
//! a move: it is deleted only once everything is at its new place, file by
//! file, and never when it is the target itself.

use std::fs::{self, Metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use super::system::{done, is_sep, root};
use super::*;

pub(super) fn copy_file(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    two_paths(it, a, "copy_file", span, copy)
}

pub(super) fn move_file(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    two_paths(it, a, "move_file", span, move_to)
}

fn two_paths(it: &mut Interp, a: &[Value], f: &str, span: Span, act: fn(&str, &str) -> Result<(), String>) -> Fallible<Value> {
    let (from, to) = (text(a, 0, f, span)?, text(a, 1, f, span)?);
    if let Some(e) = in_browser(it, f, false) {
        return Ok(e);
    }
    let acted = act(from, to).map(|()| Value::Unit);
    Ok(done(it, acted))
}

/// Are these two the same file or folder, by another name or a link?
fn same(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        matches!((fs::metadata(a), fs::metadata(b)), (Ok(a), Ok(b)) if a.dev() == b.dev() && a.ino() == b.ino())
    }
    #[cfg(not(unix))]
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// The error when `to` cannot be written: its folder is missing, or the system says why.
fn cannot_write(e: &io::Error, to: &str) -> String {
    let parent = Path::new(to).parent().filter(|p| !p.as_os_str().is_empty() && !p.exists());
    match parent.filter(|_| e.kind() == io::ErrorKind::NotFound) {
        Some(p) => io_message(e, &p.to_string_lossy(), true),
        None => io_message(e, to, false),
    }
}

/// Checks that `from` (its description: `source`) can go to `to`.
fn can_go(source: &Metadata, from: &str, to: &str) -> Result<(), String> {
    if to.is_empty() {
        return Err(io_message(&io::ErrorKind::NotFound.into(), to, false));
    }
    let Ok(target) = fs::metadata(to) else { return Ok(()) };
    if target.is_dir() {
        if source.is_dir() {
            return Err(t!(
                "the folder {to} already exists: give the name of a new folder",
                "le dossier {to} existe déjà : donnez le nom d'un nouveau dossier"
            ));
        }
        let name = Path::new(from).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let inside = format!("{}/{name}", to.trim_end_matches(['/', '\\']));
        return Err(t!("{to} is a folder: write {inside}", "{to} est un dossier : écrivez {inside}"));
    }
    if source.is_dir() {
        return Err(t!("{to} already exists, and it is a file, not a folder", "{to} existe déjà, et c'est un fichier, pas un dossier"));
    }
    Ok(())
}

/// The error for a device, a pipe or a socket.
fn neither(shown: &str) -> String {
    t!("{shown} is neither a file nor a folder", "{shown} n'est ni un fichier ni un dossier")
}

/// Is `to`, which does not exist, inside the folder `from`?
fn inside(from: &Path, to: &Path) -> bool {
    let Ok(from) = from.canonicalize() else { return false };
    let Ok(to) = std::path::absolute(to) else { return false };
    to.ancestors().skip(1).find_map(|p| p.canonicalize().ok()).is_some_and(|p| p.starts_with(&from))
}

fn into_itself(from: &str, to: &str) -> String {
    t!(
        "{to} is inside the folder {from}: a folder cannot go into itself",
        "{to} est dans le dossier {from} : un dossier ne peut pas aller dans lui-même"
    )
}

fn copy(from: &str, to: &str) -> Result<(), String> {
    let source = fs::metadata(from).map_err(|e| io_message(&e, from, false))?;
    if !source.is_dir() && same(Path::new(from), Path::new(to)) {
        return Ok(());
    }
    can_go(&source, from, to)?;
    copy_all(from, &source, to, false).map(|made| folder_rights(&made, false))
}

/// What was made at the new place, and from what: `(source, copy)`, each
/// folder before what it holds.
type Made = Vec<(PathBuf, PathBuf)>;

/// Copies everything; the folders made stay private (see `folder_rights`).
/// `moving`: the files keep their owner when the system accepts it.
fn copy_all(from: &str, source: &Metadata, to: &str, moving: bool) -> Result<Made, String> {
    if source.is_dir() && inside(Path::new(from), Path::new(to)) {
        return Err(into_itself(from, to));
    }
    let mut made = Made::new();
    let existed = Path::new(to).exists();
    let mut todo = vec![(PathBuf::from(from), PathBuf::from(to))];
    while let Some((from, to)) = todo.pop() {
        // (The path given may be a link: what it points to is copied.)
        let kind = if made.is_empty() { Ok(source.file_type()) } else { fs::symlink_metadata(&from).map(|m| m.file_type()) };
        let step = kind.map_err(|e| io_message(&e, &from.to_string_lossy(), false)).and_then(|kind| {
            if kind.is_dir() {
                let entries: io::Result<Vec<_>> = fs::read_dir(&from).and_then(|all| all.collect());
                let entries = entries.map_err(|e| io_message(&e, &from.to_string_lossy(), true))?;
                private_dir(&to).map_err(|e| cannot_write(&e, &to.to_string_lossy()))?;
                todo.extend(entries.iter().map(|e| (e.path(), to.join(e.file_name()))));
            } else {
                copy_one(&from, &to, kind, moving)?;
            }
            Ok(())
        });
        if let Err(e) = step {
            if !existed {
                forget(made.iter().map(|(_, copy)| copy));
            }
            return Err(e);
        }
        made.push((from, to));
    }
    Ok(made)
}

/// The folders made open as the first ones, now that they are full.
fn folder_rights(made: &Made, moving: bool) {
    for (from, to) in made.iter().rev().filter(|(_, to)| fs::symlink_metadata(to).is_ok_and(|m| m.is_dir())) {
        let _ = fs::metadata(from).map(|m| give_rights(&m, to, moving));
    }
}

/// Gives the copy `to` the rights of its source. Those that make a program
/// run as its owner (setuid, setgid) would give away the rights of whoever
/// copies it: they stay only on a file moved, with its owner.
fn give_rights(source: &Metadata, to: &Path, moving: bool) {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut rights = source.permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{lchown, MetadataExt, PermissionsExt};
        if !(moving && lchown(to, Some(source.uid()), Some(source.gid())).is_ok()) {
            rights.set_mode(rights.mode() & 0o777);
        }
    }
    #[cfg(not(unix))]
    let _ = moving;
    let _ = fs::set_permissions(to, rights);
}

/// Copies one file, with its rights when it is a new one, or a link found in
/// a folder.
fn copy_one(from: &Path, to: &Path, kind: fs::FileType, moving: bool) -> Result<(), String> {
    let (shown, new) = (from.to_string_lossy(), to.to_string_lossy());
    if kind.is_symlink() {
        let target = fs::read_link(from).map_err(|e| io_message(&e, &shown, false))?;
        #[cfg(unix)]
        let linked = std::os::unix::fs::symlink(target, to);
        #[cfg(windows)]
        let linked =
            if from.is_dir() { std::os::windows::fs::symlink_dir(target, to) } else { std::os::windows::fs::symlink_file(target, to) };
        #[cfg(not(any(unix, windows)))]
        let linked = Err::<(), io::Error>(io::Error::other(target.to_string_lossy().into_owned()));
        return linked.map_err(|e| cannot_write(&e, &new));
    }
    if !kind.is_file() {
        return Err(neither(&shown));
    }
    let opened = fs::File::open(from).and_then(|f| f.metadata().map(|m| (f, m)));
    let (mut source, meta) = opened.map_err(|e| io_message(&e, &shown, false))?;
    let new_file = fs::symlink_metadata(to).is_err();
    // A file already there keeps its rights, as with `write_file`.
    let keeps = fs::metadata(to).is_ok();
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut copy = options.open(to).map_err(|e| cannot_write(&e, &new))?;
    if let Err(e) = io::copy(&mut source, &mut copy) {
        if new_file {
            // Only half of it is there (the disk is full...).
            let _ = fs::remove_file(to);
        }
        return Err(cannot_write(&e, &new));
    }
    if !keeps {
        give_rights(&meta, to, moving);
    }
    Ok(())
}

/// Deletes these files, links and folders, from the last one to the first:
/// a folder only when nothing else is inside.
fn forget<'a>(paths: impl DoubleEndedIterator<Item = &'a PathBuf> + Clone) -> bool {
    // Nothing is deleted from a folder that its owner cannot write.
    #[cfg(unix)]
    for p in paths.clone() {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::symlink_metadata(p).ok().filter(|m| m.is_dir()).map(|m| m.permissions().mode() & 0o7777);
        if let Some(mode) = mode.filter(|mode| mode & 0o700 != 0o700) {
            let _ = fs::set_permissions(p, fs::Permissions::from_mode(mode | 0o700));
        }
    }
    let mut all = true;
    for p in paths.rev() {
        let folder = fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
        // (On Windows, a link to a folder is deleted as a folder is.)
        all &= if folder { fs::remove_dir(p) } else { fs::remove_file(p).or_else(|e| fs::remove_dir(p).map_err(|_| e)) }.is_ok();
    }
    all
}

fn move_to(from: &str, to: &str) -> Result<(), String> {
    let (source, target) = (Path::new(from), Path::new(to));
    // A link is moved itself, never what it points to.
    let what = fs::symlink_metadata(source).map_err(|e| io_message(&e, from, false))?;
    if same(source, target) {
        // The same place written in two ways, or in other letters (`A.txt`,
        // `a.txt`) where the system does not see the difference.
        let place = |p: &Path| {
            let folder = p.parent().filter(|f| !f.as_os_str().is_empty()).unwrap_or(Path::new("."));
            Some((folder.canonicalize().ok()?, p.file_name()?.to_os_string()))
        };
        let (a, b) = (place(source), place(target));
        if a.is_some() && a == b {
            return Ok(());
        }
        // A link that goes over the file it points to would lose it; another
        // name of the same file (a hard link) is not moved by the system.
        let is_link = |p: &Path| fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
        let lower = |n: &std::ffi::OsString| n.to_string_lossy().to_lowercase();
        let other_letters = matches!((&a, &b), (Some(a), Some(b)) if a.0 == b.0 && lower(&a.1) == lower(&b.1));
        if is_link(source) || !is_link(target) && !other_letters {
            return Err(t!(
                "{from} and {to} are the same file: nothing was moved",
                "{from} et {to} sont le même fichier : rien n'a été déplacé"
            ));
        }
    } else {
        can_go(&what, from, to)?;
        // (A device or a pipe would be replaced, not written.)
        if fs::metadata(target).is_ok_and(|m| !m.is_file() && !m.is_dir()) {
            return Err(neither(to));
        }
    }
    if what.is_dir() && inside(source, target) {
        return Err(into_itself(from, to));
    }
    match fs::rename(source, target) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => across_disks(from, &what, to),
        // (The folder of one or of the other: the system does not say.)
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => Err(io_message(&e, &format!("{from} -> {to}"), false)),
        Err(e) => Err(cannot_write(&e, to)),
    }
}

/// To another disk: copied beside its new place, put there, then deleted
/// from the old one, only what was copied.
fn across_disks(from: &str, what: &Metadata, to: &str) -> Result<(), String> {
    let folder = Path::new(to).parent().filter(|f| !f.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let aside = private_folder(folder).map_err(|e| cannot_write(&e, to))?;
    let new = aside.join("moved");
    let new_text = new.to_string_lossy();
    let moved = if what.file_type().is_symlink() {
        copy_one(Path::new(from), &new, what.file_type(), true).map(|()| vec![(PathBuf::from(from), new.clone())])
    } else {
        copy_all(from, what, &new_text, true)
    };
    let placed = moved.and_then(|made| match fs::rename(&new, to) {
        Ok(()) => {
            // (Last: a folder that cannot be written could not be moved.)
            let there = |copy: &Path| match copy.strip_prefix(&new) {
                Ok(rest) if !rest.as_os_str().is_empty() => Path::new(to).join(rest),
                _ => PathBuf::from(to),
            };
            folder_rights(&made.iter().map(|(source, copy)| (source.clone(), there(copy))).collect(), true);
            Ok(made)
        }
        Err(e) => {
            forget(made.iter().map(|(_, copy)| copy));
            Err(cannot_write(&e, to))
        }
    });
    let _ = fs::remove_dir(&aside);
    if forget(placed?.iter().map(|(source, _)| source)) {
        return Ok(());
    }
    Err(t!(
        "{from} was copied to {to}, but the old one could not be deleted",
        "{from} a été copié vers {to}, mais l'ancien n'a pas pu être supprimé"
    ))
}

// ----- finding files ----------------------------------------------------------------

pub(super) fn find_files(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let (folder, pattern) = (text(a, 0, "find_files", span)?, text(a, 1, "find_files", span)?);
    if let Some(e) = in_browser(it, "find_files", false) {
        return Ok(e);
    }
    let found = walk(folder, pattern);
    if found.as_ref().is_ok_and(|f| f.len() > MAX_LIST) {
        return Err(too_big(true, span));
    }
    Ok(done(it, found.map(|f| Value::list(f.into_iter().map(text_value).collect()))))
}

/// The files below `folder` whose path inside it fits `pattern`, in order.
fn walk(folder: &str, pattern: &str) -> Result<Vec<String>, String> {
    let meta = fs::metadata(folder).map_err(|e| io_message(&e, folder, true))?;
    if !meta.is_dir() {
        return Err(t!("{folder} is a file, not a folder", "{folder} est un fichier, pas un dossier"));
    }
    let windows = cfg!(windows);
    let parts: Vec<Vec<char>> =
        pattern.split(|c| c == '/' || windows && c == '\\').filter(|p| !p.is_empty() && *p != ".").map(|p| p.chars().collect()).collect();
    // A pattern without `/` is about the name of the file, at every level.
    let anywhere = parts.len() == 1 && !pattern.contains('/');
    let start = match folder.trim_end_matches(is_sep) {
        "." => String::new(),
        _ if folder.ends_with(is_sep) || root(folder) == folder => folder.to_string(),
        _ => format!("{folder}/"),
    };
    let mut found = Vec::new();
    // The folders to read: their paths, and the names from `folder` down to
    // them as they are shown (a name that is not text in UTF-8 is changed there).
    let mut todo: Vec<(PathBuf, Vec<String>)> = vec![(PathBuf::from(folder), Vec::new())];
    while let Some((path, names)) = todo.pop() {
        let shown = format!("{start}{}", names.join("/"));
        let read = |e: io::Error| io_message(&e, if names.is_empty() { folder } else { &shown }, true);
        for entry in fs::read_dir(&path).map_err(read)? {
            let entry = entry.map_err(read)?;
            let kind = entry.file_type().map_err(read)?;
            let mut inside = names.clone();
            inside.push(entry.file_name().to_string_lossy().into_owned());
            if kind.is_dir() {
                todo.push((entry.path(), inside));
                continue;
            }
            // A link to a file is a file; one to a folder is not followed.
            if kind.is_symlink() && !fs::metadata(entry.path()).is_ok_and(|m| m.is_file()) || !kind.is_symlink() && !kind.is_file() {
                continue;
            }
            let last = [inside[inside.len() - 1].chars().collect::<Vec<char>>()];
            let fits = if anywhere {
                fits_path(&last, &parts)
            } else {
                fits_path(&inside.iter().map(|n| n.chars().collect()).collect::<Vec<_>>(), &parts)
            };
            if fits {
                found.push(format!("{start}{}", inside.join("/")));
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Does `items` fit `pattern`, where the items for which `many` is true stand
/// for any number of items? Going back to the last one is enough: no pattern
/// is slow.
fn fits<T, P>(items: &[T], pattern: &[P], many: impl Fn(&P) -> bool, one: impl Fn(&T, &P) -> bool) -> bool {
    let (mut i, mut p) = (0, 0);
    let mut back: Option<(usize, usize)> = None;
    while i < items.len() {
        if p < pattern.len() && many(&pattern[p]) {
            back = Some((i, p));
            p += 1;
        } else if p < pattern.len() && one(&items[i], &pattern[p]) {
            (i, p) = (i + 1, p + 1);
        } else if let Some((from, star)) = back {
            back = Some((from + 1, star));
            (i, p) = (from + 1, star + 1);
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(many)
}

/// `*` any characters and `?` one character of a name; `**` any folders.
fn fits_path(names: &[Vec<char>], pattern: &[Vec<char>]) -> bool {
    let name = |n: &Vec<char>, p: &Vec<char>| fits(n, p, |c| *c == '*', |a, b| *b == '?' || a == b);
    fits(names, pattern, |p| p == &['*', '*'], name)
}

// ----- bytes ---------------------------------------------------------------------------

pub(super) fn read_bytes(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let path = text(a, 0, "read_bytes", span)?;
    if let Some(e) = in_browser(it, "read_bytes", false) {
        return Ok(e);
    }
    let mut bytes = Vec::new();
    let read = fs::File::open(path).and_then(|f| f.take(MAX_LIST as u64 + 1).read_to_end(&mut bytes));
    if bytes.len() > MAX_LIST {
        return Err(too_big(true, span));
    }
    let read = read.map(|_| Value::list(bytes.into_iter().map(|b| Value::Int(b.into())).collect()));
    Ok(done(it, read.map_err(|e| io_message(&e, path, false))))
}

pub(super) fn write_bytes(it: &mut Interp, a: &[Value], span: Span) -> Fallible<Value> {
    let path = text(a, 0, "write_bytes", span)?;
    let mut bytes = Vec::new();
    for v in list(a, 1, "write_bytes", span)?.iter() {
        match v {
            Value::Int(n @ 0..=255) => bytes.push(*n as u8),
            v => {
                return Err(invalid(
                    t!(
                        "`write_bytes` needs a list of bytes, whole numbers from 0 to 255, but it holds {}",
                        "`write_bytes` a besoin d'une liste d'octets, des nombres entiers de 0 à 255, mais elle contient {}",
                        v.describe()
                    ),
                    span,
                ))
            }
        }
    }
    if let Some(e) = in_browser(it, "write_bytes", false) {
        return Ok(e);
    }
    let written = fs::write(path, bytes).map(|()| Value::Unit).map_err(|e| io_message(&e, path, false));
    Ok(done(it, written))
}

// ----- folders of the program ----------------------------------------------------------------

pub(super) fn current_folder(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    if let Some(e) = in_browser(it, "current_folder", false) {
        return Ok(e);
    }
    let folder = std::env::current_dir().map(|p| text_value(p.to_string_lossy())).map_err(|e| io_message(&e, ".", true));
    Ok(done(it, folder))
}

pub(super) fn temp_folder(it: &mut Interp, _: &[Value], _: Span) -> Fallible<Value> {
    if let Some(e) = in_browser(it, "temp_folder", false) {
        return Ok(e);
    }
    let base = std::env::temp_dir();
    let made = private_folder(&base).map(|p| text_value(p.to_string_lossy()));
    Ok(done(it, made.map_err(|e| io_message(&e, &base.to_string_lossy(), true))))
}

/// Creates a folder that only this user can open.
fn private_dir(path: &Path) -> io::Result<()> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

/// The folder `path` of the cache of this user, made when it is missing.
/// What is there is run later: no other user can write in it.
pub(crate) fn own_folder(path: &Path) -> io::Result<()> {
    match private_dir(path) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        made => return made,
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        extern "C" {
            fn geteuid() -> u32;
        }
        let meta = fs::metadata(path)?;
        // SAFETY: it only gives the number of the user.
        if !meta.is_dir() || meta.uid() != unsafe { geteuid() } {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, t!("another user made it", "un autre utilisateur l'a fait")));
        }
        if meta.mode() & 0o022 != 0 {
            fs::set_permissions(path, fs::Permissions::from_mode(meta.mode() & 0o7755))?;
        }
    }
    Ok(())
}

/// A new empty folder in `base`, that only this user can open, with a name
/// that nobody can guess.
pub(crate) fn private_folder(base: &Path) -> io::Result<PathBuf> {
    use std::hash::{BuildHasher, Hasher};
    for _ in 0..100 {
        // (The keys of the hash tables come from the chance of the system.)
        let mut h = std::hash::RandomState::new().build_hasher();
        h.write_u32(std::process::id());
        let path = base.join(format!("rythme-{:016x}", h.finish()));
        match private_dir(&path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            made => return made.map(|()| path),
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fits_text(path: &str, pattern: &str) -> bool {
        let cut = |s: &str| s.split('/').map(|p| p.chars().collect()).collect::<Vec<Vec<char>>>();
        fits_path(&cut(path), &cut(pattern))
    }

    #[test]
    fn patterns_of_files() {
        for (path, pattern, wanted) in [
            ("notes.txt", "*.txt", true),
            ("notes.txt", "*.tx", false),
            ("notes.txt", "note?.txt", true),
            ("note.txt", "note?.txt", false),
            ("été.txt", "?t?.txt", true),
            ("a/b/c.txt", "**/c.txt", true),
            ("c.txt", "**/c.txt", true),
            ("a/b/c.txt", "a/**", true),
            ("a/b/c.txt", "a/*", false),
            ("a/b/c.txt", "a/*/c.*", true),
            ("a/x/b/y/b/c", "a/**/b/c", true),
            ("a/x/b/y/b/d", "a/**/b/c", false),
            ("a*b", "a*b", true),
            ("[x]", "[x]", true),
        ] {
            assert_eq!(fits_text(path, pattern), wanted, "{path} {pattern}");
        }
        // Many stars are not slow.
        assert!(!fits_text(&"a".repeat(5000), &format!("{}b", "a*".repeat(500))));
    }
}
