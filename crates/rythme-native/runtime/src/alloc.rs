//! The memory of the program: small pieces, asked for and given back all the
//! time, are kept for the next ones of the same size; the others come from the
//! system. A program holds, for each size, the most it has needed at once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, UnsafeCell};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

/// The sizes: 16, 32... up to this many bytes.
const LARGEST: usize = 512;
const SIZES: usize = LARGEST / 16;
/// How many bytes are asked from the system at once.
const PIECE: usize = 1 << 16;

struct Kept {
    /// For each size, the pieces given back: each one starts with the address
    /// of the next one.
    free: [*mut u8; SIZES],
    /// What is left of the last bytes asked from the system.
    from: *mut u8,
    left: usize,
}

pub struct Memory;

thread_local! {
    // (One per thread: a piece may go to the pieces of another one, see `share`.)
    static KEPT: UnsafeCell<Kept> = const { UnsafeCell::new(Kept { free: [null_mut(); SIZES], from: null_mut(), left: 0 }) };
}

/// The number of its size; `None`: the system takes care of it.
fn size(layout: Layout) -> Option<usize> {
    (layout.size() <= LARGEST && layout.align() <= 16 && layout.size() > 0).then(|| (layout.size() - 1) / 16)
}

/// For each size, the pieces that a thread gave to the others: the first of
/// some that follow each other, whose second word is the first of the next ones.
static SHARED: [AtomicPtr<u8>; SIZES] = [const { AtomicPtr::new(null_mut()) }; SIZES];
/// A thread changes `SHARED`.
static BUSY: AtomicBool = AtomicBool::new(false);

/// Runs `f`, which is a few instructions, while no other thread does.
fn alone<T>(f: impl FnOnce() -> T) -> T {
    while BUSY.swap(true, Ordering::Acquire) {
        std::thread::yield_now();
    }
    let r = f();
    BUSY.store(false, Ordering::Release);
    r
}

/// Gives what this thread keeps to those that need it: a program whose tasks
/// free what another thread made would grow for ever.
pub fn share() {
    KEPT.with(|k| {
        // SAFETY: as in `Memory`.
        let k = unsafe { &mut *k.get() };
        if k.free.iter().all(|p| p.is_null()) {
            return;
        }
        alone(|| {
            for (mine, shared) in k.free.iter_mut().zip(&SHARED) {
                let first = std::mem::replace(mine, null_mut());
                if !first.is_null() {
                    // SAFETY: a piece that nothing uses, of 16 bytes at least.
                    unsafe { first.cast::<*mut u8>().add(1).write(shared.load(Ordering::Relaxed)) };
                    shared.store(first, Ordering::Relaxed);
                }
            }
        });
    });
}

/// The same, now and then: a value went from a thread to another one.
pub fn sent() {
    thread_local! {
        static TIMES: Cell<u8> = const { Cell::new(0) };
    }
    TIMES.set(TIMES.get().wrapping_add(1));
    if TIMES.get() == 0 {
        share();
    }
}

/// Some pieces of this size that another thread gave.
fn given(size: usize) -> *mut u8 {
    if SHARED[size].load(Ordering::Relaxed).is_null() {
        return null_mut();
    }
    alone(|| {
        let first = SHARED[size].load(Ordering::Relaxed);
        if !first.is_null() {
            // SAFETY: `share` wrote it.
            SHARED[size].store(unsafe { first.cast::<*mut u8>().add(1).read() }, Ordering::Relaxed);
        }
        first
    })
}

impl Kept {
    #[cold]
    fn cut(&mut self, size: usize) -> *mut u8 {
        let first = given(size);
        if !first.is_null() {
            // SAFETY: the address of the next piece, as in `free`.
            self.free[size] = unsafe { first.cast::<*mut u8>().read() };
            return first;
        }
        let bytes = (size + 1) * 16;
        if self.left < bytes {
            // (The end of the last ones is lost: less than `LARGEST`.)
            // SAFETY: the layout has a size.
            let from = unsafe { System.alloc(Layout::from_size_align_unchecked(PIECE, 16)) };
            if from.is_null() {
                return from;
            }
            (self.from, self.left) = (from, PIECE);
        }
        let new = self.from;
        // SAFETY: `left` bytes are there, at least as many as asked for.
        self.from = unsafe { new.add(bytes) };
        self.left -= bytes;
        new
    }
}

// SAFETY: a piece is given to one owner at a time: it leaves the list `free`
// of its size, or was never given; it has `size` rounded up to 16 bytes, at an
// address that is a multiple of 16. `KEPT` has nothing to drop, so it is there
// for the whole life of a thread, and nothing calls these functions from
// inside of them.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let Some(size) = size(layout) else { return System.alloc(layout) };
        KEPT.with(|k| {
            let k = &mut *k.get();
            let first = k.free[size];
            if first.is_null() {
                return k.cut(size);
            }
            k.free[size] = first.cast::<*mut u8>().read();
            first
        })
    }

    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        let Some(size) = size(layout) else { return System.dealloc(p, layout) };
        KEPT.with(|k| {
            let k = &mut *k.get();
            p.cast::<*mut u8>().write(k.free[size]);
            k.free[size] = p;
        });
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if size(layout).is_none() {
            return System.alloc_zeroed(layout);
        }
        let p = self.alloc(layout);
        if !p.is_null() {
            p.write_bytes(0, layout.size());
        }
        p
    }

    unsafe fn realloc(&self, p: *mut u8, old: Layout, bytes: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(bytes, old.align());
        match (size(old), size(new)) {
            (None, None) => return System.realloc(p, old, bytes),
            (Some(a), Some(b)) if a == b => return p,
            _ => {}
        }
        let to = self.alloc(new);
        if !to.is_null() {
            to.copy_from_nonoverlapping(p, old.size().min(bytes));
            self.dealloc(p, old);
        }
        to
    }
}
