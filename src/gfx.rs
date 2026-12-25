//! A tiny software canvas: 32-bit pixels, rectangles, sprites and a 5x7 font.

pub const W: i32 = 480;
pub const H: i32 = 270;

pub struct Canvas {
    pub px: Vec<u32>,
    /// Added to every x coordinate: the camera.
    pub ox: i32,
}

impl Default for Canvas {
    fn default() -> Self {
        Canvas { px: vec![0; (W * H) as usize], ox: 0 }
    }
}

impl Canvas {
    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        let x = x + self.ox;
        if x >= 0 && y >= 0 && x < W && y < H {
            self.px[(y * W + x) as usize] = c;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let x = x + self.ox;
        let (x0, x1) = (x.clamp(0, W), (x + w).clamp(0, W));
        for row in y.clamp(0, H)..(y + h).clamp(0, H) {
            let start = (row * W) as usize;
            self.px[start + x0 as usize..start + x1 as usize].fill(c);
        }
    }

    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }

    /// Halve the brightness of everything, for overlays.
    pub fn dim(&mut self) {
        for p in &mut self.px {
            *p = (*p >> 1) & 0x007f_7f7f;
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            self.put(x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps, c);
        }
    }

    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y <= r * r {
                    self.put(cx + x, cy + y, c);
                }
            }
        }
    }

    /// Draw a text-art sprite. `.` and space are transparent.
    pub fn sprite(&mut self, rows: &[&str], x: i32, y: i32, flip: bool, palette: impl Fn(u8) -> u32) {
        for (dy, row) in rows.iter().enumerate() {
            let w = row.len() as i32;
            for (dx, ch) in row.bytes().enumerate() {
                if ch != b'.' && ch != b' ' {
                    let dx = if flip { w - 1 - dx as i32 } else { dx as i32 };
                    self.put(x + dx, y + dy as i32, palette(ch));
                }
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, s: &str, c: u32) {
        self.text_scaled(x, y, s, c, 1);
    }

    pub fn text_scaled(&mut self, x: i32, y: i32, s: &str, c: u32, scale: i32) {
        for (i, ch) in s.chars().enumerate() {
            let g = glyph(ch.to_ascii_uppercase());
            let gx = x + i as i32 * 6 * scale;
            for (row, bits) in g.iter().enumerate() {
                for col in 0..5 {
                    if bits & (0x10 >> col) != 0 {
                        self.rect(gx + col * scale, y + row as i32 * scale, scale, scale, c);
                    }
                }
            }
        }
    }

    pub fn text_centred(&mut self, cx: i32, y: i32, s: &str, c: u32, scale: i32) {
        self.text_scaled(cx - text_width(s, scale) / 2, y, s, c, scale);
    }
}

pub fn text_width(s: &str, scale: i32) -> i32 {
    (s.chars().count() as i32 * 6 - 1) * scale
}

pub fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [31, 2, 4, 2, 1, 17, 14],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 30, 1, 1, 17, 14],
        '6' => [6, 8, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 2, 12],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 4, 4],
        ',' => [0, 0, 0, 0, 4, 4, 8],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '$' => [4, 15, 20, 14, 5, 30, 4],
        '\'' => [4, 4, 0, 0, 0, 0, 0],
        _ => [0; 7],
    }
}
