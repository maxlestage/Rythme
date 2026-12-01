//! Rythme's own drawing: rectangles, circles, lines, polygons and texts,
//! filled or outlined, written pixel by pixel into a frame of `0x00RRGGBB`
//! numbers (what a window shows, and what `render` and `save_png` give).
//! A pixel is painted when its center is inside the shape: no smoothing,
//! so that the same shapes always give the same pixels, on every system.

use super::font;

/// A color with its opacity (`a`: 255 is opaque, 0 invisible).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color { r, g, b, a: 255 }
    }

    /// The color of a pixel of the frame.
    pub fn from_pixel(p: u32) -> Color {
        Color::rgb((p >> 16) as u8, (p >> 8) as u8, p as u8)
    }

    pub fn pixel(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// `#rrggbb`, as `pixel` gives it.
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// A color by its name (`red`, `light_blue`...), the names of `rythme help window`.
    pub fn named(name: &str) -> Option<Color> {
        let (r, g, b) = match name {
            "black" => (0, 0, 0),
            "white" => (255, 255, 255),
            "gray" | "grey" => (128, 128, 128),
            "light_gray" | "light_grey" => (211, 211, 211),
            "dark_gray" | "dark_grey" => (64, 64, 64),
            "red" => (230, 41, 55),
            "dark_red" => (139, 0, 0),
            "green" => (0, 158, 47),
            "light_green" => (144, 238, 144),
            "dark_green" => (0, 100, 0),
            "blue" => (0, 121, 241),
            "light_blue" => (135, 206, 250),
            "dark_blue" => (0, 0, 139),
            "navy" => (0, 0, 128),
            "yellow" => (253, 216, 53),
            "orange" => (255, 136, 0),
            "purple" => (128, 0, 128),
            "violet" => (135, 60, 190),
            "pink" => (255, 109, 194),
            "brown" => (127, 106, 79),
            "cyan" => (0, 188, 212),
            "magenta" => (255, 0, 255),
            "teal" => (0, 128, 128),
            "gold" => (255, 203, 0),
            "beige" => (211, 176, 131),
            "sky" => (102, 191, 255),
            "lime" => (0, 255, 0),
            "maroon" => (128, 0, 0),
            "olive" => (128, 128, 0),
            "transparent" => return Some(Color { r: 0, g: 0, b: 0, a: 0 }),
            _ => return None,
        };
        Some(Color::rgb(r, g, b))
    }

    /// Every name of [`Color::named`], for the messages and the help.
    pub const NAMES: &'static [&'static str] = &[
        "black",
        "white",
        "gray",
        "light_gray",
        "dark_gray",
        "red",
        "dark_red",
        "green",
        "light_green",
        "dark_green",
        "blue",
        "light_blue",
        "dark_blue",
        "navy",
        "yellow",
        "orange",
        "purple",
        "violet",
        "pink",
        "brown",
        "cyan",
        "magenta",
        "teal",
        "gold",
        "beige",
        "sky",
        "lime",
        "maroon",
        "olive",
        "transparent",
    ];

    /// `#rgb`, `#rrggbb` or `#rrggbbaa`.
    pub fn parse_hex(s: &str) -> Option<Color> {
        let digits = s.strip_prefix('#')?;
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let n = |i: usize, len: usize| u8::from_str_radix(&digits[i..i + len], 16).ok();
        match digits.len() {
            3 => Some(Color::rgb(n(0, 1)? * 17, n(1, 1)? * 17, n(2, 1)? * 17)),
            6 => Some(Color::rgb(n(0, 2)?, n(2, 2)?, n(4, 2)?)),
            8 => Some(Color { r: n(0, 2)?, g: n(2, 2)?, b: n(4, 2)?, a: n(6, 2)? }),
            _ => None,
        }
    }

    /// This color painted over `under`, by its opacity.
    fn over(self, under: u32) -> u32 {
        match self.a {
            255 => self.pixel(),
            0 => under,
            a => {
                let a = a as u32;
                let mix = |top: u8, shift: u32| ((top as u32 * a + ((under >> shift) & 0xFF) * (255 - a) + 127) / 255) << shift;
                mix(self.r, 16) | mix(self.g, 8) | mix(self.b, 0)
            }
        }
    }
}

/// What can be drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// The top-left corner, the size.
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        color: Color,
        fill: bool,
        thickness: f64,
    },
    /// The center, the radius.
    Circle {
        x: f64,
        y: f64,
        r: f64,
        color: Color,
        fill: bool,
        thickness: f64,
    },
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: Color,
        thickness: f64,
    },
    Polygon {
        points: Vec<(f64, f64)>,
        color: Color,
        fill: bool,
        thickness: f64,
    },
    /// The top-left corner of the first character; `size` is the height in pixels.
    Text {
        x: f64,
        y: f64,
        text: String,
        color: Color,
        size: u32,
    },
}

/// The pixels of a drawing: `width` × `height` numbers `0x00RRGGBB`, line after line.
#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

/// The largest side of a drawing, in pixels.
pub const MAX_SIDE: u32 = 4096;

impl Canvas {
    pub fn new(width: u32, height: u32, background: Color) -> Canvas {
        let background = background.over(0xFFFFFF);
        Canvas { width, height, pixels: vec![background; width as usize * height as usize] }
    }

    pub fn get(&self, x: i64, y: i64) -> Option<Color> {
        if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
            return None;
        }
        Some(Color::from_pixel(self.pixels[y as usize * self.width as usize + x as usize]))
    }

    /// Paints the pixels `x0..x1` of the line `y` (clipped to the frame).
    fn span(&mut self, y: i64, x0: i64, x1: i64, c: Color) {
        if y < 0 || y >= self.height as i64 {
            return;
        }
        let (x0, x1) = (x0.max(0), x1.min(self.width as i64));
        if x0 >= x1 {
            return;
        }
        let row = y as usize * self.width as usize;
        for p in &mut self.pixels[row + x0 as usize..row + x1 as usize] {
            *p = c.over(*p);
        }
    }

    fn dot(&mut self, x: i64, y: i64, c: Color) {
        self.span(y, x, x + 1, c);
    }

    /// The pixels whose centers are in `[x, x + w) × [y, y + h)`.
    pub fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, c: Color) {
        let (x0, x1) = (edge(x), edge(x + w));
        for row in edge(y)..edge(y + h) {
            self.span(row, x0, x1, c);
        }
    }

    pub fn draw(&mut self, shape: &Shape) {
        match shape {
            Shape::Rect { x, y, w, h, color, fill, thickness } => {
                let (x, y, w, h) = (x.min(x + w), y.min(y + h), w.abs(), h.abs());
                let t = thickness.max(1.0).min(w / 2.0).min(h / 2.0);
                if *fill || t * 2.0 >= w.min(h) {
                    self.fill_rect(x, y, w, h, *color);
                } else {
                    self.fill_rect(x, y, w, t, *color);
                    self.fill_rect(x, y + h - t, w, t, *color);
                    self.fill_rect(x, y + t, t, h - 2.0 * t, *color);
                    self.fill_rect(x + w - t, y + t, t, h - 2.0 * t, *color);
                }
            }
            Shape::Circle { x, y, r, color, fill, thickness } => {
                let r = r.abs();
                let inner = if *fill { -1.0 } else { r - thickness.max(1.0) };
                self.ring(*x, *y, r, inner, *color);
            }
            Shape::Line { x1, y1, x2, y2, color, thickness } => self.line(*x1, *y1, *x2, *y2, *thickness, *color),
            Shape::Polygon { points, color, fill, thickness } => {
                if *fill {
                    self.fill_polygon(points, *color);
                } else {
                    for (i, &(x1, y1)) in points.iter().enumerate() {
                        let (x2, y2) = points[(i + 1) % points.len()];
                        self.line(x1, y1, x2, y2, *thickness, *color);
                    }
                }
            }
            Shape::Text { x, y, text, color, size } => self.text(*x, *y, text, *size, *color),
        }
    }

    /// The pixels between the circles of radius `inner` and `outer` around (`cx`, `cy`).
    fn ring(&mut self, cx: f64, cy: f64, outer: f64, inner: f64, c: Color) {
        let (o2, i2) = (outer * outer, if inner > 0.0 { inner * inner } else { -1.0 });
        for y in edge(cy - outer)..edge(cy + outer) {
            let dy = y as f64 + 0.5 - cy;
            let half = (o2 - dy * dy).max(0.0).sqrt();
            let (x0, x1) = (edge(cx - half), edge(cx + half));
            if i2 <= dy * dy {
                self.span(y, x0, x1, c);
            } else {
                let hole = (i2 - dy * dy).sqrt();
                self.span(y, x0, edge(cx - hole), c);
                self.span(y, edge(cx + hole), x1, c);
            }
        }
    }

    /// A line `thickness` pixels wide: the pixels of Bresenham's line when 1,
    /// otherwise a filled rectangle turned along the line, with round ends.
    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, thickness: f64, c: Color) {
        if thickness <= 1.0 {
            let (mut x, mut y) = (x1.floor() as i64, y1.floor() as i64);
            let (xe, ye) = (x2.floor() as i64, y2.floor() as i64);
            let (dx, dy) = ((xe - x).abs(), -(ye - y).abs());
            let (sx, sy) = (if x < xe { 1 } else { -1 }, if y < ye { 1 } else { -1 });
            let mut err = dx + dy;
            // At most as many steps as the frame has pixels along the line.
            for _ in 0..=(dx.max(-dy)).min(4 * MAX_SIDE as i64) {
                self.dot(x, y, c);
                if x == xe && y == ye {
                    break;
                }
                let e2 = 2 * err;
                if e2 >= dy {
                    err += dy;
                    x += sx;
                }
                if e2 <= dx {
                    err += dx;
                    y += sy;
                }
            }
            return;
        }
        let (dx, dy) = (x2 - x1, y2 - y1);
        let len = (dx * dx + dy * dy).sqrt();
        let half = thickness / 2.0;
        if len > 0.0 {
            let (nx, ny) = (-dy / len * half, dx / len * half);
            self.fill_polygon(&[(x1 + nx, y1 + ny), (x2 + nx, y2 + ny), (x2 - nx, y2 - ny), (x1 - nx, y1 - ny)], c);
        }
        // Round ends: the joints of the sides of a polygon meet without a notch.
        if c.a == 255 {
            self.ring(x1, y1, half, -1.0, c);
            self.ring(x2, y2, half, -1.0, c);
        }
    }

    /// The pixels whose centers are inside the polygon (even-odd rule: a
    /// star drawn in one stroke keeps its hole).
    fn fill_polygon(&mut self, points: &[(f64, f64)], c: Color) {
        if points.len() < 3 {
            return;
        }
        let top = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
        let bottom = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
        let (first, last) = (edge(top).max(0), edge(bottom).min(self.height as i64));
        let mut crossings = Vec::new();
        for y in first..last {
            let cy = y as f64 + 0.5;
            crossings.clear();
            for (i, &(xa, ya)) in points.iter().enumerate() {
                let (xb, yb) = points[(i + 1) % points.len()];
                if (ya <= cy) != (yb <= cy) {
                    crossings.push(xa + (cy - ya) / (yb - ya) * (xb - xa));
                }
            }
            crossings.sort_by(f64::total_cmp);
            for [from, to] in crossings.as_chunks::<2>().0 {
                self.span(y, edge(*from), edge(*to), c);
            }
        }
    }

    /// A text with its top-left corner at (`x`, `y`), `size` pixels high
    /// (a multiple of 8: each pixel of the font becomes a square).
    pub fn text(&mut self, x: f64, y: f64, text: &str, size: u32, c: Color) {
        let scale = scale_of(size);
        let (x0, mut y0) = (x.round() as i64, y.round() as i64);
        let mut cx = x0;
        for ch in text.chars() {
            if ch == '\n' {
                cx = x0;
                y0 += (font::SIZE * scale + scale * 2) as i64;
                continue;
            }
            if cx >= self.width as i64 {
                continue;
            }
            let rows = font::glyph(ch);
            for gy in 0..font::SIZE {
                for gx in 0..font::SIZE {
                    if font::is_set(&rows, gx, gy) {
                        let (px, py) = (cx + (gx * scale) as i64, y0 + (gy * scale) as i64);
                        for sy in 0..scale as i64 {
                            self.span(py + sy, px, px + scale as i64, c);
                        }
                    }
                }
            }
            cx += (font::SIZE * scale) as i64;
        }
    }

    /// The RGB bytes of the pixels, line after line (for a PNG or a checksum).
    pub fn rgb_bytes(&self) -> Vec<u8> {
        self.pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect()
    }
}

/// The first pixel whose center is at or after `v`.
fn edge(v: f64) -> i64 {
    if v.is_nan() {
        return 0;
    }
    (v - 0.5).ceil().clamp(-4.0 * MAX_SIDE as f64, 4.0 * MAX_SIDE as f64) as i64
}

/// How many pixels of the frame each pixel of the font takes, for a text `size` pixels high.
pub fn scale_of(size: u32) -> u32 {
    ((size + font::SIZE / 2) / font::SIZE).clamp(1, 32)
}

/// The width and height of a text drawn `size` pixels high (its longest line).
pub fn text_size(text: &str, size: u32) -> (u32, u32) {
    let scale = scale_of(size);
    let lines: Vec<&str> = text.split('\n').collect();
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u32;
    let height = lines.len() as u32 * font::SIZE * scale + (lines.len() as u32 - 1) * scale * 2;
    (longest * font::SIZE * scale, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Color = Color::rgb(255, 0, 0);
    const W: Color = Color::rgb(255, 255, 255);

    fn count(c: &Canvas, color: Color) -> usize {
        c.pixels.iter().filter(|&&p| p == color.pixel()).count()
    }

    #[test]
    fn colors() {
        assert_eq!(Color::parse_hex("#ff8800"), Some(Color::rgb(255, 136, 0)));
        assert_eq!(Color::parse_hex("#f80"), Some(Color::rgb(255, 136, 0)));
        assert_eq!(Color::parse_hex("#ff880080").map(|c| c.a), Some(128));
        assert_eq!(Color::parse_hex("ff8800"), None);
        assert_eq!(Color::parse_hex("#ff88zz"), None);
        assert_eq!(Color::rgb(1, 2, 255).hex(), "#0102ff");
        assert!(Color::NAMES.iter().all(|n| Color::named(n).is_some()));
        // Half red over white is pink.
        assert_eq!(Color { a: 128, ..RED }.over(0xFFFFFF), 0xFF7F7F);
    }

    #[test]
    fn rectangles() {
        let mut c = Canvas::new(10, 10, W);
        c.draw(&Shape::Rect { x: 2.0, y: 3.0, w: 4.0, h: 2.0, color: RED, fill: true, thickness: 1.0 });
        assert_eq!(count(&c, RED), 8);
        assert_eq!(c.get(2, 3), Some(RED));
        assert_eq!(c.get(5, 4), Some(RED));
        assert_eq!(c.get(6, 4), Some(W));
        assert_eq!(c.get(2, 5), Some(W));
        // An outline 1 pixel thick around a 4 × 4 square: 12 pixels, its middle empty.
        let mut c = Canvas::new(10, 10, W);
        c.draw(&Shape::Rect { x: 1.0, y: 1.0, w: 4.0, h: 4.0, color: RED, fill: false, thickness: 1.0 });
        assert_eq!(count(&c, RED), 12);
        assert_eq!(c.get(2, 2), Some(W));
        // Outside of the frame: clipped, never a panic.
        c.draw(&Shape::Rect { x: -5.0, y: 8.0, w: 100.0, h: 100.0, color: RED, fill: true, thickness: 1.0 });
        assert_eq!(c.get(0, 9), Some(RED));
        c.draw(&Shape::Rect { x: f64::NAN, y: 1e300, w: f64::INFINITY, h: -1e300, color: RED, fill: true, thickness: 1.0 });
    }

    #[test]
    fn circles() {
        let mut c = Canvas::new(21, 21, W);
        c.draw(&Shape::Circle { x: 10.5, y: 10.5, r: 5.0, color: RED, fill: true, thickness: 1.0 });
        // About π r², symmetric, the center and the ends of the axes painted.
        let n = count(&c, RED);
        assert!((70..=90).contains(&n), "{n}");
        assert_eq!(c.get(10, 10), Some(RED));
        assert_eq!(c.get(10, 6), Some(RED));
        assert_eq!(c.get(10, 4), Some(W));
        assert_eq!(c.get(6, 10), Some(RED));
        assert_eq!(c.get(14, 10), Some(RED));
        assert_eq!(c.get(15, 15), Some(W));
        let mut ring = Canvas::new(21, 21, W);
        ring.draw(&Shape::Circle { x: 10.5, y: 10.5, r: 5.0, color: RED, fill: false, thickness: 1.0 });
        assert_eq!(ring.get(10, 10), Some(W));
        assert_eq!(ring.get(10, 6), Some(RED));
        assert!(count(&ring, RED) < n / 2);
    }

    #[test]
    fn lines() {
        let mut c = Canvas::new(10, 10, W);
        c.draw(&Shape::Line { x1: 0.0, y1: 0.0, x2: 9.0, y2: 9.0, color: RED, thickness: 1.0 });
        assert_eq!(count(&c, RED), 10);
        assert!((0..10).all(|i| c.get(i, i) == Some(RED)));
        let mut c = Canvas::new(10, 10, W);
        c.draw(&Shape::Line { x1: 1.0, y1: 5.0, x2: 8.0, y2: 5.0, color: RED, thickness: 3.0 });
        // The pixels whose centers are within 1.5 of y = 5: the lines 3, 4 and 5.
        assert_eq!(c.get(4, 3), Some(RED));
        assert_eq!(c.get(4, 5), Some(RED));
        assert_eq!(c.get(4, 2), Some(W));
        assert_eq!(c.get(4, 6), Some(W));
    }

    #[test]
    fn polygons() {
        // A right triangle: half of the 10 × 10 square, its diagonal shared.
        let mut c = Canvas::new(10, 10, W);
        c.draw(&Shape::Polygon { points: vec![(0.0, 0.0), (10.0, 0.0), (0.0, 10.0)], color: RED, fill: true, thickness: 1.0 });
        assert_eq!(count(&c, RED), 45);
        assert_eq!(c.get(0, 8), Some(RED));
        assert_eq!(c.get(9, 9), Some(W));
        // Fewer than three points draw nothing.
        c.draw(&Shape::Polygon { points: vec![(0.0, 0.0), (10.0, 10.0)], color: W, fill: true, thickness: 1.0 });
        assert_eq!(count(&c, RED), 45);
    }

    #[test]
    fn texts() {
        let mut c = Canvas::new(40, 10, W);
        c.draw(&Shape::Text { x: 0.0, y: 0.0, text: "Hi".into(), color: RED, size: 8 });
        // `H` and `i` of the font, pixel for pixel.
        let painted = |gx: u32, gy: u32| c.get(gx as i64, gy as i64) == Some(RED);
        for (ch, left) in [('H', 0), ('i', 8)] {
            let rows = font::glyph(ch);
            for y in 0..8 {
                for x in 0..8 {
                    assert_eq!(painted(left + x, y), font::is_set(&rows, x, y), "{ch} at {x} {y}");
                }
            }
        }
        // Twice as high: each pixel of the font is a square of 2 × 2.
        let mut big = Canvas::new(40, 20, W);
        big.draw(&Shape::Text { x: 0.0, y: 0.0, text: "Hi".into(), color: RED, size: 16 });
        assert_eq!(count(&big, RED), 4 * count(&c, RED));
        assert_eq!(text_size("Hi", 16), (32, 16));
        assert_eq!(text_size("a\nbcd", 8), (24, 18));
    }
}
