//! The functions of `include/rythme.h`.

use std::ffi::{c_char, CStr, CString};
use std::ptr::null_mut;

use crate::{refused, Options, Program};

/// The text at this address; `None`: there is none.
///
/// # Safety
/// `text` is null, or the address of a text that ends with a zero.
unsafe fn read(text: *const c_char) -> Option<String> {
    // SAFETY: said by the caller.
    (!text.is_null()).then(|| unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned())
}

/// (JSON has no zero in it.)
fn give(answer: String) -> *mut c_char {
    CString::new(answer).unwrap_or_default().into_raw()
}

/// # Safety
/// `source` and `options` are null or texts that end with a zero; `answer` is null or a place to write.
#[no_mangle]
pub unsafe extern "C" fn rythme_open(source: *const c_char, options: *const c_char, answer: *mut *mut c_char) -> *mut Program {
    // SAFETY: said by the caller.
    let (source, options) = unsafe { (read(source).unwrap_or_default(), read(options)) };
    let (program, said) = match options.map_or(Ok(Options::default()), |o| Options::read(&o)) {
        Ok(options) => Program::open(&source, options),
        Err(why) => (None, refused(&why)),
    };
    if !answer.is_null() {
        // SAFETY: said by the caller.
        unsafe { answer.write(give(said)) };
    }
    program.map_or(null_mut(), |p| Box::into_raw(Box::new(p)))
}

/// # Safety
/// `program` comes from `rythme_open` and is not closed; the texts end with a zero, `arguments` may be null.
#[no_mangle]
pub unsafe extern "C" fn rythme_call(program: *mut Program, function: *const c_char, arguments: *const c_char) -> *mut c_char {
    // SAFETY: said by the caller; a `Program` may be used by several threads.
    let Some(program) = (unsafe { program.as_ref() }) else { return give(refused("no program: rythme_open gave NULL")) };
    // SAFETY: said by the caller.
    let (function, arguments) = unsafe { (read(function).unwrap_or_default(), read(arguments).unwrap_or_default()) };
    give(program.call(&function, &arguments))
}

/// # Safety
/// `program` is null, or comes from `rythme_open`, and nothing uses it after.
#[no_mangle]
pub unsafe extern "C" fn rythme_close(program: *mut Program) {
    if !program.is_null() {
        // SAFETY: made by `Box::into_raw`, and given back once.
        drop(unsafe { Box::from_raw(program) });
    }
}

/// # Safety
/// `answer` is null, or an answer of these functions, and nothing reads it after.
#[no_mangle]
pub unsafe extern "C" fn rythme_free(answer: *mut c_char) {
    if !answer.is_null() {
        // SAFETY: made by `CString::into_raw`, and given back once.
        drop(unsafe { CString::from_raw(answer) });
    }
}

#[no_mangle]
pub extern "C" fn rythme_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}
