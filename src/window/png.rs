//! Writing a drawing as a PNG file, with the standard library only: the
//! pixels are compressed by a small deflate (the fixed codes of the format,
//! and repeats of the pixel on the left or above), which makes the flat
//! colors of drawings and windows small.

use super::raster::Canvas;

/// The PNG file of a drawing (8-bit RGB).
pub fn encode(canvas: &Canvas) -> Vec<u8> {
    let (w, h) = (canvas.width as usize, canvas.height as usize);
    // Each line starts with its filter: 0, none.
    let mut raw = Vec::with_capacity(h * (1 + 3 * w));
    for row in canvas.pixels.chunks(w.max(1)).take(h) {
        raw.push(0);
        for p in row {
            raw.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]);
        }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&canvas.width.to_be_bytes());
    header.extend_from_slice(&canvas.height.to_be_bytes());
    // 8 bits per channel, RGB, deflate, no filter method, not interlaced.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &zlib(&raw, 1 + 3 * w));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn crc32(bytes: &[u8]) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (n, entry) in t.iter_mut().enumerate() {
            let mut c = n as u32;
            for _ in 0..8 {
                c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            *entry = c;
        }
        t
    });
    !bytes.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8))
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in bytes.chunks(5552) {
        for &x in chunk {
            a += x as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    b << 16 | a
}

/// Bits written from the lowest, as deflate reads them.
struct Bits {
    out: Vec<u8>,
    acc: u64,
    n: u32,
}

impl Bits {
    fn put(&mut self, value: u32, count: u32) {
        self.acc |= (value as u64) << self.n;
        self.n += count;
        while self.n >= 8 {
            self.out.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }

    /// A Huffman code, whose bits are written from the highest.
    fn code(&mut self, code: u32, len: u32) {
        self.put(code.reverse_bits() >> (32 - len), len);
    }

    fn literal(&mut self, v: u32) {
        match v {
            0..=143 => self.code(0x30 + v, 8),
            144..=255 => self.code(0x190 + v - 144, 9),
            256..=279 => self.code(v - 256, 7),
            _ => self.code(0xC0 + v - 280, 8),
        }
    }
}

const LENGTH_BASE: [u16; 29] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LENGTH_EXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DIST_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385,
    24577,
];
const DIST_EXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

/// The zlib stream of `data`: one deflate block with the fixed codes, where
/// a run of bytes equal to those of the pixel on the left (3 bytes before),
/// of the line above (`stride` before) or of the last place with the same
/// three bytes is written as a repeat.
fn zlib(data: &[u8], stride: usize) -> Vec<u8> {
    let mut bits = Bits { out: vec![0x78, 0x01], acc: 0, n: 0 };
    // The last block (1), with the fixed codes (01).
    bits.put(1, 1);
    bits.put(1, 2);
    const HASH: usize = 1 << 15;
    let mut last = vec![usize::MAX; HASH];
    let hash = |i: usize| (u32::from_le_bytes([data[i], data[i + 1], data[i + 2], 0]).wrapping_mul(2_654_435_761) >> 17) as usize % HASH;
    let mut i = 0;
    while i < data.len() {
        let mut best = (0, 0);
        if i + 3 <= data.len() {
            let h = hash(i);
            let candidates = [3, stride, i.wrapping_sub(last[h])];
            last[h] = i;
            for d in candidates {
                if d == 0 || d > i || d > 32768 {
                    continue;
                }
                let max = (data.len() - i).min(258);
                let len = (0..max).take_while(|&k| data[i + k] == data[i + k - d]).count();
                if len > best.0 {
                    best = (len, d);
                }
            }
        }
        let (len, dist) = best;
        if len >= 3 {
            let code = LENGTH_BASE.iter().rposition(|&b| b as usize <= len).unwrap();
            bits.literal(257 + code as u32);
            bits.put((len - LENGTH_BASE[code] as usize) as u32, LENGTH_EXTRA[code] as u32);
            let dcode = DIST_BASE.iter().rposition(|&b| b as usize <= dist).unwrap();
            bits.code(dcode as u32, 5);
            bits.put((dist - DIST_BASE[dcode] as usize) as u32, DIST_EXTRA[dcode] as u32);
            // Remember the places inside the repeat too, a few of them.
            for k in (1..len).step_by(4) {
                if i + k + 3 <= data.len() {
                    last[hash(i + k)] = i + k;
                }
            }
            i += len;
        } else {
            bits.literal(data[i] as u32);
            i += 1;
        }
    }
    bits.literal(256);
    if bits.n > 0 {
        bits.put(0, 8 - bits.n);
    }
    let mut out = bits.out;
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}

/// A small inflate (the fixed codes, all that `zlib` writes): the bytes again.
fn inflate(data: &[u8]) -> Vec<u8> {
    let mut pos = 0usize; // in bits
    let bit = |pos: &mut usize| {
        let b = (data[*pos / 8] >> (*pos % 8)) & 1;
        *pos += 1;
        b as u32
    };
    let bits = |pos: &mut usize, n: u32| (0..n).fold(0u32, |acc, k| acc | bit(pos) << k);
    let mut out = Vec::new();
    loop {
        let last = bits(&mut pos, 1);
        let kind = bits(&mut pos, 2);
        assert_eq!(kind, 1, "only fixed codes are written");
        loop {
            let mut code = 0;
            for _ in 0..7 {
                code = code << 1 | bit(&mut pos);
            }
            let sym = if code <= 23 {
                256 + code
            } else {
                code = code << 1 | bit(&mut pos);
                if (48..=191).contains(&code) {
                    code - 48
                } else if (192..=199).contains(&code) {
                    280 + code - 192
                } else {
                    code = code << 1 | bit(&mut pos);
                    144 + code - 400
                }
            };
            match sym {
                0..=255 => out.push(sym as u8),
                256 => break,
                _ => {
                    let c = (sym - 257) as usize;
                    let len = LENGTH_BASE[c] as usize + bits(&mut pos, LENGTH_EXTRA[c] as u32) as usize;
                    let mut d = 0;
                    for _ in 0..5 {
                        d = d << 1 | bit(&mut pos);
                    }
                    let dist = DIST_BASE[d as usize] as usize + bits(&mut pos, DIST_EXTRA[d as usize] as u32) as usize;
                    for _ in 0..len {
                        out.push(out[out.len() - dist]);
                    }
                }
            }
        }
        if last == 1 {
            return out;
        }
    }
}

/// The pixels of a PNG written by [`encode`], checked on the way (it panics on
/// anything else): for the tests, which compare the frames that
/// `RYTHME_SCREENSHOT` writes.
#[doc(hidden)]
pub fn decode(png: &[u8]) -> Canvas {
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    let mut at = 8;
    let (mut width, mut height, mut idat) = (0, 0, Vec::new());
    while at < png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().unwrap()) as usize;
        let kind = &png[at + 4..at + 8];
        let data = &png[at + 8..at + 8 + len];
        let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().unwrap());
        assert_eq!(crc, crc32(&png[at + 4..at + 8 + len]), "CRC of {:?}", kind);
        match kind {
            b"IHDR" => {
                width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                assert_eq!(&data[8..], &[8, 2, 0, 0, 0]);
            }
            b"IDAT" => idat.extend_from_slice(data),
            _ => {}
        }
        at += 12 + len;
    }
    assert_eq!(&idat[..2], &[0x78, 0x01]);
    let raw = inflate(&idat[2..idat.len() - 4]);
    assert_eq!(u32::from_be_bytes(idat[idat.len() - 4..].try_into().unwrap()), adler32(&raw));
    let stride = 1 + 3 * width as usize;
    assert_eq!(raw.len(), stride * height as usize);
    let mut pixels = Vec::new();
    for row in raw.chunks(stride) {
        assert_eq!(row[0], 0);
        pixels.extend(row[1..].chunks(3).map(|p| (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32));
    }
    Canvas { width, height, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::window::raster::{Color, Shape};

    #[test]
    fn known_checksums() {
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn pixels_come_back_the_same() {
        let mut c = Canvas::new(61, 40, Color::rgb(250, 250, 250));
        c.draw(&Shape::Circle { x: 20.0, y: 20.0, r: 15.0, color: Color::rgb(255, 136, 0), fill: true, thickness: 1.0 });
        c.draw(&Shape::Text { x: 30.0, y: 5.0, text: "Rythme".into(), color: Color::rgb(0, 0, 0), size: 8 });
        // A few pixels of every color: no repeat to find.
        for (i, p) in c.pixels.iter_mut().take(300).enumerate() {
            *p = (i as u32).wrapping_mul(2_654_435_761) & 0xFFFFFF;
        }
        let png = encode(&c);
        assert_eq!(decode(&png), c);
        // Flat colors are much smaller than their pixels.
        let flat = Canvas::new(640, 480, Color::rgb(255, 255, 255));
        let png = encode(&flat);
        assert!(png.len() < 20_000, "{}", png.len());
        assert_eq!(decode(&png), flat);
        let empty = Canvas::new(0, 0, Color::rgb(0, 0, 0));
        assert_eq!(decode(&encode(&empty)), empty);
    }
}
