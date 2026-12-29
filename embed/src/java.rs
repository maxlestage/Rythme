//! The same for Java and Kotlin: the `native` methods of `android/.../Rythme.java`.
//!
//! Their texts travel as bytes in UTF-8. (The texts of Java have another form
//! of UTF-8, which changes the characters outside of the 16 first bits.)

use std::ffi::c_void;
use std::ptr::null_mut;

use crate::{refused, Options, Program};

/// `JNIEnv *`: the address of the address of a table of functions, whose
/// places never change (Java Native Interface Specification, chapter 4).
type Env = *mut *const *const c_void;
type Object = *mut c_void;

const GET_ARRAY_LENGTH: usize = 171;
const NEW_BYTE_ARRAY: usize = 176;
const GET_BYTE_ARRAY_REGION: usize = 200;
const SET_BYTE_ARRAY_REGION: usize = 208;

/// The function at this place of the table, of the type `F`.
///
/// # Safety
/// `env` is the one that Java gave to this call; `F` is the type of the function there.
unsafe fn at<F: Copy>(env: Env, place: usize) -> F {
    const { assert!(size_of::<F>() == size_of::<*const c_void>()) };
    // SAFETY: said by the caller.
    unsafe { std::mem::transmute_copy(&*(*env).add(place)) }
}

/// The text of a `byte[]`; `None` for `null`.
///
/// # Safety
/// `env` and `bytes` come from Java, for this call.
unsafe fn read(env: Env, bytes: Object) -> Option<String> {
    if bytes.is_null() {
        return None;
    }
    // SAFETY: the types that the specification gives; the region is the whole array.
    let copy = unsafe {
        let len = at::<extern "system" fn(Env, Object) -> i32>(env, GET_ARRAY_LENGTH)(env, bytes);
        let mut copy = vec![0u8; len.max(0) as usize];
        let region = at::<extern "system" fn(Env, Object, i32, i32, *mut u8)>(env, GET_BYTE_ARRAY_REGION);
        region(env, bytes, 0, len, copy.as_mut_ptr());
        copy
    };
    Some(String::from_utf8_lossy(&copy).into_owned())
}

/// A new `byte[]`; `null` when there is no memory left (Java then says so).
///
/// # Safety
/// `env` comes from Java, for this call.
unsafe fn give(env: Env, text: &str) -> Object {
    let len = i32::try_from(text.len()).unwrap_or(-1);
    if len < 0 {
        // SAFETY: said by the caller.
        return unsafe { give(env, &refused("the answer is larger than 2 GB")) };
    }
    // SAFETY: the types that the specification gives; the region is the whole array.
    unsafe {
        let array = at::<extern "system" fn(Env, i32) -> Object>(env, NEW_BYTE_ARRAY)(env, len);
        if !array.is_null() {
            let region = at::<extern "system" fn(Env, Object, i32, i32, *const u8)>(env, SET_BYTE_ARRAY_REGION);
            region(env, array, 0, len, text.as_ptr());
        }
        array
    }
}

/// `static native long open(byte[] source, byte[] options)`: never 0; `opened` gives the answer.
///
/// # Safety
/// Called by Java.
#[no_mangle]
pub unsafe extern "system" fn Java_dev_rythme_Rythme_open(env: Env, _: Object, source: Object, options: Object) -> i64 {
    // SAFETY: called by Java.
    let (source, options) = unsafe { (read(env, source).unwrap_or_default(), read(env, options)) };
    let opened = match options.map_or(Ok(Options::default()), |o| Options::read(&o)) {
        Ok(options) => Program::open(&source, options),
        Err(why) => (None, refused(&why)),
    };
    Box::into_raw(Box::new(Opened { program: opened.0, answer: opened.1 })) as i64
}

pub struct Opened {
    program: Option<Program>,
    answer: String,
}

/// `static native byte[] opened(long program)`: the answer of `open`.
///
/// # Safety
/// Called by Java, with what `open` gave.
#[no_mangle]
pub unsafe extern "system" fn Java_dev_rythme_Rythme_opened(env: Env, _: Object, program: i64) -> Object {
    // SAFETY: made by `open`, and closed once, after.
    unsafe { give(env, &(*(program as *const Opened)).answer) }
}

/// `static native byte[] call(long program, byte[] function, byte[] arguments)`.
///
/// # Safety
/// Called by Java, with what `open` gave.
#[no_mangle]
pub unsafe extern "system" fn Java_dev_rythme_Rythme_call(env: Env, _: Object, program: i64, f: Object, arguments: Object) -> Object {
    // SAFETY: made by `open`, and closed once, after.
    let Some(program) = (unsafe { &(*(program as *const Opened)).program }) else { return null_mut() };
    // SAFETY: called by Java.
    unsafe {
        let (f, arguments) = (read(env, f).unwrap_or_default(), read(env, arguments).unwrap_or_default());
        give(env, &program.call(&f, &arguments))
    }
}

/// `static native void close(long program)`.
///
/// # Safety
/// Called by Java, once, with what `open` gave.
#[no_mangle]
pub unsafe extern "system" fn Java_dev_rythme_Rythme_close(_: Env, _: Object, program: i64) {
    // SAFETY: made by `Box::into_raw`, and given back once.
    drop(unsafe { Box::from_raw(program as *mut Opened) });
}
