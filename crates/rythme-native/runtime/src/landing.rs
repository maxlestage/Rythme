//! Leaving the machine code before it returns. An error in a task stops the
//! task, not the program: it goes through the functions of the runtime as a
//! panic without a message, and over the machine code, which knows nothing of
//! them, with a jump back to the call that entered it ([`call`]).

use std::arch::asm;
use std::cell::Cell;

use crate::Raw;

/// How the machine code runs a function for the runtime (`Image::backs`).
pub type Back = extern "C" fn(*mut Raw, usize, i64, *const Raw, i64);

thread_local! {
    /// The stack of the last call in progress: at this address, where to go on.
    static LAST: Cell<usize> = const { Cell::new(0) };
}

/// Runs this code; `false` when it did not return ([`leave`]).
#[inline(never)]
pub fn call(back: Back, out: *mut Raw, code: usize, row: i64, args: *const Raw, left: i64) -> bool {
    let before = LAST.get();
    let failed = enter(back, out, code, row, args, left);
    LAST.set(before);
    !failed
}

/// (`enter` tells the address of its stack, which it only knows inside.)
extern "C" fn here(at: usize) {
    LAST.set(at);
}

/// Goes back to the last [`call`], which says that it failed.
///
/// # Safety
/// Nothing of the frames between it and this one is left to free, and they are
/// all of machine code but this one.
pub unsafe fn leave() -> ! {
    let to = LAST.get();
    #[cfg(target_arch = "x86_64")]
    asm!("mov rsp, {to}", "jmp [rsp]", to = in(reg) to, options(noreturn));
    #[cfg(target_arch = "aarch64")]
    asm!("mov sp, {to}", "ldr x9, [sp]", "br x9", to = in(reg) to, options(noreturn));
}

/// Calls `back` after it kept, on the stack, where to go on and the registers
/// that a function must give back and that Rust does not let us name.
#[cfg(all(target_arch = "x86_64", not(windows)))]
fn enter(back: Back, out: *mut Raw, code: usize, row: i64, args: *const Raw, left: i64) -> bool {
    let failed: u64;
    let words = [out as usize, code, row as usize, args as usize, left as usize, back as usize];
    // SAFETY: the stack is as it was after it, in both ways; every register is
    // said to change, or put back.
    unsafe {
        asm!(
            "push rbp",
            "push rbx",
            "push r12",
            "lea rax, [rip + 2f]",
            "push rax",
            // (After four words, the stack is still on 16 bytes.)
            "mov rbx, rdi",
            "mov rdi, rsp",
            "call {here}",
            "mov rdi, [rbx]",
            "mov rsi, [rbx + 8]",
            "mov rdx, [rbx + 16]",
            "mov rcx, [rbx + 24]",
            "mov r8, [rbx + 32]",
            "call [rbx + 40]",
            "xor eax, eax",
            "jmp 3f",
            "2:",
            "mov eax, 1",
            "3:",
            "add rsp, 8",
            "pop r12",
            "pop rbx",
            "pop rbp",
            here = sym here,
            inout("rdi") words.as_ptr() => _,
            out("rax") failed,
            out("r13") _, out("r14") _, out("r15") _,
            clobber_abi("sysv64"),
        );
    }
    failed != 0
}

#[cfg(all(target_arch = "x86_64", windows))]
fn enter(back: Back, out: *mut Raw, code: usize, row: i64, args: *const Raw, left: i64) -> bool {
    let failed: u64;
    let words = [out as usize, code, row as usize, args as usize, left as usize, back as usize];
    // SAFETY: as the other one. (A function finds 32 bytes for itself above
    // the address where it returns, then its fifth argument.)
    unsafe {
        asm!(
            "push rbp",
            "push rbx",
            "push r12",
            "lea rax, [rip + 2f]",
            "push rax",
            "mov rbx, rcx",
            "mov rcx, rsp",
            "sub rsp, 48",
            "call {here}",
            "mov rcx, [rbx]",
            "mov rdx, [rbx + 8]",
            "mov r8, [rbx + 16]",
            "mov r9, [rbx + 24]",
            "mov rax, [rbx + 32]",
            "mov [rsp + 32], rax",
            "call [rbx + 40]",
            "add rsp, 48",
            "xor eax, eax",
            "jmp 3f",
            "2:",
            "mov eax, 1",
            "3:",
            "add rsp, 8",
            "pop r12",
            "pop rbx",
            "pop rbp",
            here = sym here,
            inout("rcx") words.as_ptr() => _,
            out("rax") failed,
            out("rdi") _, out("rsi") _, out("r13") _, out("r14") _, out("r15") _,
            out("xmm6") _, out("xmm7") _, out("xmm8") _, out("xmm9") _, out("xmm10") _,
            out("xmm11") _, out("xmm12") _, out("xmm13") _, out("xmm14") _, out("xmm15") _,
            clobber_abi("win64"),
        );
    }
    failed != 0
}

#[cfg(target_arch = "aarch64")]
fn enter(back: Back, out: *mut Raw, code: usize, row: i64, args: *const Raw, left: i64) -> bool {
    let failed: u64;
    let words = [out as usize, code, row as usize, args as usize, left as usize, back as usize];
    // SAFETY: as the other one.
    unsafe {
        asm!(
            "sub sp, sp, #32",
            "adr x9, 2f",
            "str x9, [sp]",
            "stp x19, x29, [sp, #16]",
            "mov x19, x0",
            "mov x0, sp",
            "bl {here}",
            "ldp x0, x1, [x19]",
            "ldp x2, x3, [x19, #16]",
            "ldp x4, x9, [x19, #32]",
            "blr x9",
            "mov x0, #0",
            "b 3f",
            "2:",
            "mov x0, #1",
            "3:",
            "ldp x19, x29, [sp, #16]",
            "add sp, sp, #32",
            here = sym here,
            inout("x0") words.as_ptr() => failed,
            out("x20") _, out("x21") _, out("x22") _, out("x23") _, out("x24") _,
            out("x25") _, out("x26") _, out("x27") _, out("x28") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            clobber_abi("C"),
        );
    }
    failed != 0
}
