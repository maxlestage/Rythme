//! The memory of the program: small pieces, asked for and given back all the
//! time, are kept for the next ones of the same size; the others come from the
//! system. A program holds, for each size, the most it has needed at once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ptr::null_mut;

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
    // (One per thread: a piece may go to the pieces of another one.)
    static KEPT: UnsafeCell<Kept> = const { UnsafeCell::new(Kept { free: [null_mut(); SIZES], from: null_mut(), left: 0 }) };
}

/// The number of its size; `None`: the system takes care of it.
fn size(layout: Layout) -> Option<usize> {
    (layout.size() <= LARGEST && layout.align() <= 16 && layout.size() > 0).then(|| (layout.size() - 1) / 16)
}

impl Kept {
    #[cold]
    fn cut(&mut self, size: usize) -> *mut u8 {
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
