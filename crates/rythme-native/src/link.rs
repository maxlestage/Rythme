//! From the object file to the program: the code put together, after the
//! runtime, and where the program is written.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use object::{elf, Architecture, Object, ObjectSection, ObjectSymbol, RelocationFlags, RelocationTarget, SectionKind, SymbolIndex};

use rythme::t;

use crate::abi::{Assembled, Pack, MACHINE};

/// The runtime, built by `build.rs`.
const RUNTIME: &[u8] = include_bytes!(env!("RYTHME_RUNTIME"));
/// The one of the programs with tasks, or a window (see `build.rs`).
const TASKS: &[u8] = include_bytes!(env!("RYTHME_RUNTIME_TASKS"));

/// Can the output be written there? `sources`: the files of the program.
pub fn output(path: &Path, sources: &[PathBuf]) -> Result<(), String> {
    let shown = path.display();
    if path.file_name().is_none() {
        return Err(format!("`{shown}` is not the name of a file: give one, like `-o program`"));
    }
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(t!("cannot write `{shown}`: {e}", "impossible d'écrire `{shown}` : {e}")),
        Ok(m) if m.is_dir() => return Err(format!("`{shown}` is a folder: give the name of the file to write, like `-o {shown}/program`")),
        Ok(m) if !m.is_file() => return Err(format!("`{shown}` exists and is not a usual file: choose another name with `-o`")),
        Ok(_) => {}
    }
    let same = |a: &Path| a.canonicalize().is_ok_and(|a| path.canonicalize().is_ok_and(|b| a == b));
    if sources.iter().any(|s| same(s)) {
        return Err(t!(
            "`{shown}` is a file of the program: choose another name with `-o`",
            "`{shown}` est un fichier du programme : choisissez un autre nom avec `-o`"
        ));
    }
    if std::env::current_exe().is_ok_and(|exe| same(&exe)) {
        return Err(format!("`{shown}` is this command itself: choose another name with `-o`"));
    }
    Ok(())
}

/// Writes a file at once: whole, or not at all.
pub fn write(path: &Path, bytes: &[u8], program: bool) -> Result<(), String> {
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    // (Not made from the name of the file, which may be as long as names can be.)
    let staged = dir.join(format!(".rythme-native-{}.new", std::process::id()));
    let written = (|| {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, if program { 0o777 } else { 0o666 });
        #[cfg(not(unix))]
        let _ = program;
        let mut file = options.open(&staged)?;
        let done = file.write_all(bytes).and_then(|()| file.sync_all()).and_then(|()| std::fs::rename(&staged, path));
        done.inspect_err(|_| drop(std::fs::remove_file(&staged)))
    })();
    let shown = path.display();
    written.map_err(|e| t!("cannot write `{shown}`: {e}", "impossible d'écrire `{shown}` : {e}"))
}

/// Makes the program `path` from the object file `object`: the runtime, then
/// the code. No linker of the system, which a beginner may not have.
pub fn program(object: &[u8], stops: bool, path: &Path) -> Result<(), String> {
    let assembled = assemble(object)?;
    let runtime = if stops { TASKS } else { RUNTIME };
    let mut program = runtime.to_vec();
    assembled.put(&mut program);
    let len = (program.len() - runtime.len()) as u64;
    program.extend(len.to_le_bytes());
    program.extend(MACHINE);
    write(path, &program, true)
}

/// Where a symbol of the object file is.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Target {
    /// This many bytes after the start of a part: the code, the constants, the data.
    Here(usize, u64),
    Outside(String),
}

/// Puts the sections of an ELF object file of `cranelift` one after the other,
/// with the addresses that are known, and says where the others go.
pub fn assemble(object: &[u8]) -> Result<Assembled, String> {
    let file = object::File::parse(object).map_err(|e| format!("cannot read the machine code: {e}"))?;
    let mut parts: [Vec<u8>; 3] = Default::default();
    let mut zeros = 0;
    // For each section, its part and where it starts there.
    let mut starts = HashMap::new();
    // (What starts at 0 comes last.)
    let sorted = |empty: bool| file.sections().filter(move |s| (s.kind() == SectionKind::UninitializedData) == empty);
    for s in sorted(false).chain(sorted(true)) {
        let part = match s.kind() {
            SectionKind::Text => 0,
            _ if s.name().is_ok_and(|n| n.starts_with(".data.rel.ro")) => 1,
            SectionKind::ReadOnlyData | SectionKind::ReadOnlyDataWithRel | SectionKind::ReadOnlyString => 1,
            SectionKind::Data | SectionKind::UninitializedData => 2,
            _ => continue,
        };
        let start = (parts[part].len() + zeros).next_multiple_of(s.align().max(1) as usize);
        starts.insert(s.index(), (part, start as u64));
        if s.kind() == SectionKind::UninitializedData {
            zeros = start + s.size() as usize - parts[part].len();
        } else {
            parts[part].resize(start, 0);
            parts[part].extend(s.data().map_err(|e| format!("cannot read the machine code: {e}"))?);
        }
    }
    let target = |i: SymbolIndex| -> Target {
        let s = file.symbol_by_index(i).expect("a symbol of the file");
        match s.section_index() {
            Some(section) => {
                let (part, start) = starts[&section];
                Target::Here(part, start + s.address())
            }
            None => Target::Outside(s.name().expect("a name").to_string()),
        }
    };
    let table = file.symbols().find(|s| s.name() == Ok("rythme_program")).expect("the first table");
    let table = target(table.index());
    // Each address that the code reads in a cell of its own, at the end of the constants.
    let mut fixes = Vec::new();
    let mut cells: HashMap<Target, u64> = HashMap::new();
    parts[1].resize(parts[1].len().next_multiple_of(8), 0);
    let first = parts[1].len() as u64;
    for s in file.sections() {
        let Some((part, start)) = starts.get(&s.index()).copied() else { continue };
        for (at, r) in s.relocations() {
            let RelocationTarget::Symbol(symbol) = r.target() else { return Err("an address of the machine code without a name".into()) };
            let RelocationFlags::Elf { r_type } = r.flags() else { return Err("not the machine code of an ELF file".into()) };
            let to = target(symbol);
            let mut fix = Fix { part, at: start + at, r_type, add: r.addend(), to };
            // `mov` from the cell of an address of the program: `lea`, which reads nothing.
            if r_type == elf::R_X86_64_GOTPCREL && matches!(fix.to, Target::Here(..)) && parts[part][fix.at as usize - 2] == 0x8B {
                parts[part][fix.at as usize - 2] = 0x8D;
                fix.r_type = elf::R_X86_64_PC32;
            }
            if matches!(fix.r_type, elf::R_X86_64_GOTPCREL | elf::R_AARCH64_ADR_GOT_PAGE | elf::R_AARCH64_LD64_GOT_LO12_NC) {
                let next = first + 8 * cells.len() as u64;
                let cell = *cells.entry(fix.to).or_insert(next);
                fix.to = Target::Here(1, cell);
            }
            fixes.push(fix);
        }
    }
    parts[1].resize((first + 8 * cells.len() as u64) as usize, 0);
    let [code, constants, data] = parts;
    let mut out = Assembled { code, constants, data, zeros: zeros as u32, ..Assembled::default() };
    let [second, third] = out.parts();
    let place = |part: usize, at: u64| [0, second as u64, third as u64][part] + at;
    let Target::Here(part, at) = table else { unreachable!("the first table is in the file") };
    out.table = place(part, at) as u32;
    let x86 = file.architecture() == Architecture::X86_64;
    let whole = if x86 { elf::R_X86_64_64 } else { elf::R_AARCH64_ABS64 };
    fixes.extend(cells.into_iter().map(|(to, at)| Fix { part: 1, at, r_type: whole, add: 0, to }));
    fixes.sort_by_key(|f| (f.part, f.at));
    for f in fixes {
        let from = place(f.part, f.at);
        let to = match f.to {
            Target::Here(part, at) => place(part, at).wrapping_add_signed(f.add),
            Target::Outside(name) if f.r_type == whole && f.add == 0 => {
                out.outside.push((from as u32, name));
                continue;
            }
            Target::Outside(name) => return Err(format!("the machine code goes straight to `{name}`")),
        };
        let bytes = &mut [&mut out.code, &mut out.constants, &mut out.data][f.part][f.at as usize..];
        if f.r_type == whole {
            bytes[..8].copy_from_slice(&to.to_le_bytes());
            out.own.push(from as u32);
        } else if x86 {
            // (`from` is where the four bytes are: `add` counts them.)
            if !matches!(f.r_type, elf::R_X86_64_PC32 | elf::R_X86_64_PLT32 | elf::R_X86_64_GOTPCREL) {
                return Err(unknown(f.r_type));
            }
            let far = i32::try_from(to as i64 - from as i64).map_err(|_| too_large())?;
            bytes[..4].copy_from_slice(&far.to_le_bytes());
        } else {
            let word = u32::from_le_bytes(bytes[..4].try_into().expect("4 bytes"));
            let word = arm64(f.r_type, word, from, to)?;
            bytes[..4].copy_from_slice(&word.to_le_bytes());
        }
    }
    Ok(out)
}

/// A place of a part that holds the address `to`, or how far it is.
struct Fix {
    part: usize,
    at: u64,
    r_type: elf::RelocationType,
    add: i64,
    to: Target,
}

/// The instruction `word`, at `from`, with the address `to`. (The code goes in
/// memory at the start of a page: these addresses end as the true ones.)
fn arm64(r_type: elf::RelocationType, word: u32, from: u64, to: u64) -> Result<u32, String> {
    let far = to as i64 - from as i64;
    let pages = (to >> 12) as i64 - (from >> 12) as i64;
    let low = (to & 0xFFF) as u32;
    if far.unsigned_abs() >= 1 << 27 {
        return Err(too_large());
    }
    Ok(match r_type {
        elf::R_AARCH64_CALL26 | elf::R_AARCH64_JUMP26 => word | ((far >> 2) as u32 & 0x3FF_FFFF),
        elf::R_AARCH64_ADR_PREL_PG_HI21 | elf::R_AARCH64_ADR_GOT_PAGE => {
            word | (pages as u32 & 3) << 29 | ((pages >> 2) as u32 & 0x7_FFFF) << 5
        }
        elf::R_AARCH64_ADD_ABS_LO12_NC => word | low << 10,
        elf::R_AARCH64_LD64_GOT_LO12_NC => word | (low >> 3) << 10,
        other => return Err(unknown(other)),
    })
}

fn too_large() -> String {
    t!("the program is too large", "le programme est trop grand")
}

fn unknown(r_type: elf::RelocationType) -> String {
    format!("an address of the machine code of an unknown kind: {r_type:?}")
}
