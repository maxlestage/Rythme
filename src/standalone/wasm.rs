//! `rythme build --for wasm`: a program inside a copy of `rythme.wasm`.
//!
//! A WebAssembly module cannot read its own file, so the payload is not after
//! it, as elsewhere, but in its memory: beyond everything it had at the start,
//! where nothing else is ever put. [`SLOT`] then says where, and how long it is.

/// What marks the place of the slot in the file; its address and its length, all ones, say that
/// there is no program.
pub const MARKER: &[u8; 16] = b"%RYTHME-PAYLOAD%";
const PAGE: usize = 65_536;

#[cfg(target_os = "wasi")]
#[repr(C)]
struct Slot {
    marker: [u8; 16],
    at: u32,
    len: u32,
}

#[cfg(target_os = "wasi")]
static SLOT: Slot = Slot { marker: *MARKER, at: u32::MAX, len: u32::MAX };

/// The payload of this module, when it is a program made by `rythme build`.
#[cfg(target_os = "wasi")]
pub fn find() -> Option<Vec<u8>> {
    // SAFETY: a valid reference. What the file says of the slot was written after the
    // compilation: the compiler must not use the values above.
    let slot = unsafe { std::ptr::read_volatile(&SLOT) };
    if slot.at == u32::MAX || slot.marker != *MARKER {
        return None;
    }
    // SAFETY: `with_program` put `len` bytes there, in pages that the memory has from the start
    // and that the allocator does not know.
    Some(unsafe { std::slice::from_raw_parts(slot.at as usize as *const u8, slot.len as usize) }.to_vec())
}

/// The module `rythme.wasm` with this program inside; `None` when it is not one that knows how.
pub fn with_program(module: &[u8], payload: &[u8]) -> Option<Vec<u8>> {
    let mut slot = MARKER.to_vec();
    slot.extend([0xff; 8]);
    let place = module.windows(slot.len()).position(|w| w == slot)? + MARKER.len();
    let mut out = module.get(..8).filter(|h| h.starts_with(b"\0asm"))?.to_vec();
    let mut from = 8;
    let mut at = None;
    while from < module.len() {
        let id = module[from];
        let mut body = from + 1;
        let size = number(module, &mut body)? as usize;
        let mut section = module.get(body..body.checked_add(size)?)?.to_vec();
        match id {
            // The memory: more pages from the start.
            5 => {
                let mut i = 0;
                let (count, flags) = (number(&section, &mut i)?, number(&section, &mut i)?);
                let min = number(&section, &mut i)? as usize;
                if (count, flags) != (1, 0) {
                    return None;
                }
                at = Some(min * PAGE);
                section = vec![1, 0];
                write(&mut section, u32::try_from(min + payload.len().div_ceil(PAGE)).ok()?);
            }
            // How many pieces of data there are.
            12 => {
                let count = number(&section, &mut 0)?;
                section.clear();
                write(&mut section, count + 1);
            }
            // The data: the payload is one more piece, and the slot says where it is.
            11 => {
                let address = u32::try_from(at?).ok()?;
                let length = u32::try_from(payload.len()).ok()?;
                let slot = section.get_mut(place.checked_sub(body)?..)?.get_mut(..8)?;
                slot[..4].copy_from_slice(&address.to_le_bytes());
                slot[4..].copy_from_slice(&length.to_le_bytes());
                let mut i = 0;
                let count = number(&section, &mut i)?;
                let mut all = Vec::with_capacity(section.len() + payload.len() + 32);
                write(&mut all, count + 1);
                all.extend_from_slice(&section[i..]);
                // In the memory 0, at the address (i32.const ADDRESS, end).
                all.extend([0, 0x41]);
                write_signed(&mut all, i64::from(address));
                all.push(0x0b);
                write(&mut all, length);
                all.extend_from_slice(payload);
                section = all;
            }
            _ => {}
        }
        out.push(id);
        write(&mut out, u32::try_from(section.len()).ok()?);
        out.extend_from_slice(&section);
        from = body + size;
    }
    Some(out)
}

/// The number written at `*i` (LEB128), which goes past it.
fn number(bytes: &[u8], i: &mut usize) -> Option<u32> {
    let mut n = 0u64;
    for shift in (0..35).step_by(7) {
        let b = *bytes.get(*i)?;
        *i += 1;
        n |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return u32::try_from(n).ok();
        }
    }
    None
}

fn write(out: &mut Vec<u8>, mut n: u32) {
    while n >= 0x80 {
        out.push((n as u8 & 0x7f) | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// A signed number: its last byte also says its sign.
fn write_signed(out: &mut Vec<u8>, mut n: i64) {
    while !(-64..64).contains(&n) {
        out.push((n as u8 & 0x7f) | 0x80);
        n >>= 7;
    }
    out.push(n as u8 & 0x7f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module with a memory of two pages, and the slot in its data.
    fn module() -> Vec<u8> {
        let mut data = vec![1, 0, 0x41, 8, 0x0b, 24];
        data.extend(MARKER);
        data.extend([0xff; 8]);
        let mut m = b"\0asm\x01\0\0\0".to_vec();
        m.extend([5, 3, 1, 0, 2, 12, 1, 1, 11, data.len() as u8]);
        m.extend(data);
        m
    }

    #[test]
    fn a_program_goes_after_the_memory_of_the_module() {
        let made = with_program(&module(), b"hello").unwrap();
        let mut data = vec![2, 0, 0x41, 8, 0x0b, 24];
        data.extend(MARKER);
        data.extend((2 * PAGE as u32).to_le_bytes());
        data.extend(5u32.to_le_bytes());
        // 131072, as a signed LEB128.
        data.extend([0, 0x41, 0x80, 0x80, 0x08, 0x0b, 5]);
        data.extend(b"hello");
        let mut expected = b"\0asm\x01\0\0\0".to_vec();
        expected.extend([5, 3, 1, 0, 3, 12, 1, 2, 11, data.len() as u8]);
        expected.extend(data);
        assert_eq!(made, expected);
    }

    #[test]
    fn what_is_not_rythme_wasm_is_refused() {
        assert_eq!(with_program(b"", b"x"), None);
        assert_eq!(with_program(b"\0asm\x01\0\0\0", b"x"), None);
        let made = with_program(&module(), b"x").unwrap();
        assert_eq!(with_program(&made, b"x"), None, "a program already inside");
        for cut in 9..module().len() {
            assert_eq!(with_program(&module()[..cut], b"x"), None, "cut at {cut}");
        }
    }

    #[test]
    fn numbers_are_read_as_they_are_written() {
        for n in [0, 1, 63, 64, 127, 128, 16_383, 16_384, u32::MAX] {
            let mut out = Vec::new();
            write(&mut out, n);
            assert_eq!(number(&out, &mut 0), Some(n));
        }
    }
}
