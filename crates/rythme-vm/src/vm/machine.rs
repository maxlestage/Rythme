//! What the loop of `run` asks of the machine code that Rust makes of it. It
//! changes no result: only its speed. Two empty pieces of assembly, which
//! hold no instruction (the machines without them, WebAssembly and Miri,
//! run the same code without this help).

#[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
use std::arch::asm;

/// `x`, of which the compiler knows nothing more: what it holds is read when
/// it is needed, not all at once before.
// (`nomem` with a pointer: true here, there is no instruction to use it.)
#[allow(clippy::pointers_in_nomem_asm_block)]
#[inline(always)]
pub fn unseen<T>(x: &T) -> &T {
    #[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
    {
        let mut p: *const T = x;
        // SAFETY: no instruction: `p` stays the address of `x`.
        unsafe {
            asm!("/* {0} */", inout(reg) p, options(nomem, nostack, preserves_flags));
            &*p
        }
    }
    #[cfg(not(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri))))]
    std::hint::black_box(x)
}

/// In the side of an `if` that jumps to another instruction of the program:
/// keeps it a jump of the machine, which guesses where it goes and starts
/// what follows. Without it, the compiler may compute the next instruction
/// from the two sides, and the machine waits for the comparison each time
/// (a loop of 10 million calls took 15 % longer).
#[inline(always)]
pub fn jumps() {
    #[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
    // SAFETY: no instruction.
    unsafe {
        asm!("", options(nomem, nostack, preserves_flags));
    }
}
