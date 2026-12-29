//! The start: this program carries the machine code of a Rythme program after
//! its own (`abi::Assembled`), puts it in memory and runs it.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicPtr, Ordering::Relaxed};

use crate::abi::{Assembled, Pack, MACHINE};
use crate::given::rythme_after;
use crate::*;

/// The table of the program, once its code is in memory.
static IMAGE: AtomicPtr<Image> = AtomicPtr::new(std::ptr::null_mut());

#[inline(always)]
pub fn image() -> &'static Image {
    // SAFETY: set before anything of the program runs, for its whole life.
    unsafe { &*IMAGE.load(Relaxed) }
}

/// The functions that the machine code calls.
macro_rules! functions {
    ($($name:ident)*) => {
        fn address(name: &str) -> Option<usize> {
            match name {
                $(stringify!($name) => Some($name as *const () as usize),)*
                _ => None,
            }
        }
    };
}
functions! {
    rythme_dup rythme_drop rythme_list rythme_append rythme_extend rythme_spread rythme_sized rythme_index
    rythme_items rythme_record rythme_with rythme_merge rythme_variant rythme_find rythme_function rythme_call
    rythme_rest rythme_after rythme_change rythme_numbers rythme_wrong rythme_binary rythme_unary rythme_matches rythme_range
    rythme_text rythme_native rythme_condition rythme_too_deep rythme_unknown rythme_fail
}

/// The code that this program carries.
fn carried() -> std::io::Result<Option<Assembled>> {
    // (This program, even when its file has another name now.)
    #[cfg(target_os = "linux")]
    let own = File::open("/proc/self/exe");
    #[cfg(not(target_os = "linux"))]
    let own = Err(std::io::ErrorKind::NotFound);
    let mut file = own.or_else(|_| File::open(std::env::current_exe()?))?;
    let end = (MACHINE.len() + 8) as u64;
    let size = file.seek(SeekFrom::End(0))?;
    let mut bytes = vec![0; end as usize];
    file.seek(SeekFrom::Start(size.saturating_sub(end)))?;
    file.read_exact(&mut bytes)?;
    let (len, mark) = bytes.split_at(8);
    let len = u64::from_le_bytes(len.try_into().expect("8 bytes"));
    if mark != MACHINE || len > size - end {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(size - end - len))?;
    let mut bytes = vec![0; len as usize];
    file.read_exact(&mut bytes)?;
    Ok(Some(Assembled::take(&mut &bytes[..])))
}

/// The memory of the system: some that can be written, then no more.
#[cfg(unix)]
mod memory {
    use std::io::{Error, Result};

    const READ: i32 = 1;
    const WRITE: i32 = 2;
    const EXECUTE: i32 = 4;

    extern "C" {
        fn mmap(at: *mut u8, len: usize, may: i32, flags: i32, file: i32, offset: i64) -> *mut u8;
        fn mprotect(at: *mut u8, len: usize, may: i32) -> i32;
        #[cfg(all(target_arch = "aarch64", not(target_os = "macos")))]
        fn __clear_cache(from: *mut u8, to: *mut u8);
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        fn sys_icache_invalidate(from: *mut u8, len: usize);
    }

    pub fn new(len: usize) -> Result<*mut u8> {
        // MAP_PRIVATE and MAP_ANONYMOUS.
        let flags = if cfg!(target_os = "macos") { 0x1002 } else { 0x22 };
        // SAFETY: new memory, whose address nothing else has.
        let base = unsafe { mmap(std::ptr::null_mut(), len, READ | WRITE, flags, -1, 0) };
        if base as isize == -1 {
            return Err(Error::last_os_error());
        }
        Ok(base)
    }

    /// # Safety
    /// `len` bytes of `new`, from the start of a page.
    pub unsafe fn keep(at: *mut u8, len: usize, code: bool) -> Result<()> {
        // (These processors do not see new instructions by themselves.)
        #[cfg(all(target_arch = "aarch64", not(target_os = "macos")))]
        if code {
            __clear_cache(at, at.add(len));
        }
        #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
        if code {
            sys_icache_invalidate(at, len);
        }
        if len > 0 && mprotect(at, len, if code { READ | EXECUTE } else { READ }) != 0 {
            return Err(Error::last_os_error());
        }
        Ok(())
    }
}

#[cfg(windows)]
mod memory {
    use std::io::{Error, Result};

    // MEM_RESERVE and MEM_COMMIT.
    const NEW: u32 = 0x3000;
    const READ: u32 = 2;
    const READ_WRITE: u32 = 4;
    const READ_EXECUTE: u32 = 0x20;

    #[link(name = "kernel32")]
    extern "system" {
        fn VirtualAlloc(at: *mut u8, len: usize, kind: u32, may: u32) -> *mut u8;
        fn VirtualProtect(at: *mut u8, len: usize, may: u32, before: *mut u32) -> i32;
        fn GetCurrentProcess() -> isize;
        fn FlushInstructionCache(process: isize, at: *const u8, len: usize) -> i32;
    }

    pub fn new(len: usize) -> Result<*mut u8> {
        // SAFETY: new memory, whose address nothing else has.
        let base = unsafe { VirtualAlloc(std::ptr::null_mut(), len, NEW, READ_WRITE) };
        if base.is_null() {
            return Err(Error::last_os_error());
        }
        Ok(base)
    }

    /// # Safety
    /// `len` bytes of `new`, from the start of a page.
    pub unsafe fn keep(at: *mut u8, len: usize, code: bool) -> Result<()> {
        let mut before = 0;
        if len > 0 && VirtualProtect(at, len, if code { READ_EXECUTE } else { READ }, &mut before) == 0 {
            return Err(Error::last_os_error());
        }
        if code && FlushInstructionCache(GetCurrentProcess(), at, len) == 0 {
            return Err(Error::last_os_error());
        }
        Ok(())
    }
}

/// Puts the code in memory. Nothing there is ever both written and executed.
fn put(p: &Assembled) -> std::io::Result<()> {
    let [constants, data] = p.parts();
    let whole = data + p.data.len() + p.zeros as usize;
    // (Its start is on a page.)
    let base = memory::new(whole.max(1))?;
    // SAFETY: the compiler made these places, all of them in the `whole` bytes.
    unsafe {
        for (at, bytes) in [(0, &p.code), (constants, &p.constants), (data, &p.data)] {
            base.add(at).copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        }
        let word = |at: u32| base.add(at as usize).cast::<usize>();
        for at in &p.own {
            word(*at).write_unaligned(word(*at).read_unaligned() + base as usize);
        }
        for (at, name) in &p.outside {
            word(*at).write_unaligned(address(name).expect("a function of the runtime"));
        }
        memory::keep(base, constants, true)?;
        memory::keep(base.add(constants), data - constants, false)?;
        IMAGE.store(base.add(p.table as usize).cast(), Relaxed);
    }
    Ok(())
}

pub fn load() -> Result<(), String> {
    match carried() {
        Ok(Some(p)) => put(&p).map_err(|e| format!("no memory for the machine code of the program: {e}")),
        Ok(None) => Err("this file carries no program: `rythme build --native` makes one from it".into()),
        Err(e) => Err(format!("the program cannot read its own file: {e}")),
    }
}
