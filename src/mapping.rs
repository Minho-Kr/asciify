//! Pure mapping functions: luminance → character, RGB → ANSI 256, braille dots,
//! dithering, Sobel edge directions and output sizing.

/// Built-in character ramps, ordered from sparse (dark) to dense (bright).
pub fn charset(name: &str) -> Option<&'static str> {
    Some(match name {
        "standard" => " .:-=+*#%@",
        "detailed" => " .'`^\",:;Il!i><~+_-?][}{1)(|\\/tfjrxnuvczXYUJCLQ0OZmwqpdbkhao*#MW&8%B@$",
        "blocks" => " ░▒▓█",
        "simple" => " .oO@",
        "binary" => " #",
        "dots" => " ·•●",
        _ => return None,
    })
}

pub const CHARSET_NAMES: [&str; 6] = ["standard", "detailed", "blocks", "simple", "binary", "dots"];

/// Perceived brightness (Rec. 709 weights) in 0..=255.
pub fn luminance(rgb: [u8; 3]) -> u8 {
    let l = 0.2126 * rgb[0] as f32 + 0.7152 * rgb[1] as f32 + 0.0722 * rgb[2] as f32;
    l.round().clamp(0.0, 255.0) as u8
}

/// Pick the ramp character for a brightness. With `invert`, dark pixels get dense characters
/// (for light backgrounds).
pub fn lum_to_char(lum: u8, ramp: &[char], invert: bool) -> char {
    if ramp.is_empty() {
        return ' ';
    }
    let l = if invert { 255 - lum } else { lum } as usize;
    let idx = (l * ramp.len()) / 256;
    ramp[idx.min(ramp.len() - 1)]
}

const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

fn nearest_cube(v: u8) -> usize {
    CUBE.iter()
        .enumerate()
        .min_by_key(|(_, &c)| (c as i32 - v as i32).abs())
        .map(|(i, _)| i)
        .unwrap()
}

fn dist2(a: [u8; 3], b: [u8; 3]) -> i32 {
    (0..3).map(|i| (a[i] as i32 - b[i] as i32).pow(2)).sum()
}

/// Closest xterm-256 color index (6×6×6 cube 16..231 or gray ramp 232..255).
pub fn rgb_to_ansi256(rgb: [u8; 3]) -> u8 {
    let (r, g, b) = (nearest_cube(rgb[0]), nearest_cube(rgb[1]), nearest_cube(rgb[2]));
    let cube_rgb = [CUBE[r], CUBE[g], CUBE[b]];
    let cube_idx = 16 + 36 * r + 6 * g + b;
    let avg = (rgb[0] as i32 + rgb[1] as i32 + rgb[2] as i32) / 3;
    let gi = ((avg - 8).max(0) / 10).min(23);
    let gv = (8 + 10 * gi) as u8;
    if dist2(rgb, [gv, gv, gv]) < dist2(rgb, cube_rgb) {
        (232 + gi) as u8
    } else {
        cube_idx as u8
    }
}

/// Braille cell from 2×4 dots; `dots[y][x]` with x in 0..2, y in 0..4.
pub fn braille_char(dots: [[bool; 2]; 4]) -> char {
    const BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    let mut code = 0x2800;
    for (y, row) in dots.iter().enumerate() {
        for (x, &on) in row.iter().enumerate() {
            if on {
                code |= BITS[y][x];
            }
        }
    }
    char::from_u32(code).unwrap_or(' ')
}

/// Floyd–Steinberg error diffusion of a grayscale buffer (0..=255) to on/off pixels.
pub fn floyd_steinberg(gray: &[f32], w: usize, h: usize, threshold: f32) -> Vec<bool> {
    let mut buf = gray.to_vec();
    let mut out = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let old = buf[i];
            let on = old >= threshold;
            out[i] = on;
            let err = old - if on { 255.0 } else { 0.0 };
            let mut spread = |dx: isize, dy: usize, f: f32| {
                let nx = x as isize + dx;
                let ny = y + dy;
                if nx >= 0 && (nx as usize) < w && ny < h {
                    buf[ny * w + nx as usize] += err * f;
                }
            };
            spread(1, 0, 7.0 / 16.0);
            spread(-1, 1, 3.0 / 16.0);
            spread(0, 1, 5.0 / 16.0);
            spread(1, 1, 1.0 / 16.0);
        }
    }
    out
}

/// Ordered (4×4 Bayer) dithering: a regular pattern that stays stable between animation frames.
pub fn ordered_dither(gray: &[f32], w: usize, h: usize, threshold: f32) -> Vec<bool> {
    const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    let shift = threshold - 128.0;
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let t = (BAYER[y % 4][x % 4] + 0.5) / 16.0 * 255.0 + shift;
            gray[i] >= t
        })
        .collect()
}

/// Sobel gradient (gx, gy) at every pixel of a grayscale buffer (edges clamped).
pub fn sobel(gray: &[f32], w: usize, h: usize) -> Vec<(f32, f32)> {
    let px = |x: isize, y: isize| {
        let cx = x.clamp(0, w as isize - 1) as usize;
        let cy = y.clamp(0, h as isize - 1) as usize;
        gray[cy * w + cx]
    };
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h as isize {
        for x in 0..w as isize {
            let gx = (px(x + 1, y - 1) + 2.0 * px(x + 1, y) + px(x + 1, y + 1))
                - (px(x - 1, y - 1) + 2.0 * px(x - 1, y) + px(x - 1, y + 1));
            let gy = (px(x - 1, y + 1) + 2.0 * px(x, y + 1) + px(x + 1, y + 1))
                - (px(x - 1, y - 1) + 2.0 * px(x, y - 1) + px(x + 1, y - 1));
            out.push((gx, gy));
        }
    }
    out
}

/// Thin edges: keep a gradient magnitude only where it is a local maximum across the edge
/// (compared with the two neighbours along the gradient direction).
pub fn non_max_suppress(mags: &[f32], grad: &[(f32, f32)], w: usize, h: usize) -> Vec<f32> {
    let at = |x: isize, y: isize| {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize { 0.0 } else { mags[y as usize * w + x as usize] }
    };
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            let (gx, gy) = grad[i];
            let mut deg = gy.atan2(gx).to_degrees();
            if deg < 0.0 {
                deg += 180.0;
            }
            let (dx, dy) = match deg {
                d if !(22.5..157.5).contains(&d) => (1, 0),
                d if d < 67.5 => (1, 1),
                d if d < 112.5 => (0, 1),
                _ => (-1, 1),
            };
            let m = mags[i];
            if m >= at(x + dx, y + dy) && m >= at(x - dx, y - dy) { m } else { 0.0 }
        })
        .collect()
}

/// Line character for an edge, from the gradient (image y axis points down).
/// The edge runs perpendicular to the gradient.
pub fn edge_char(gx: f32, gy: f32) -> char {
    let mut deg = gy.atan2(gx).to_degrees();
    if deg < 0.0 {
        deg += 180.0;
    }
    match deg {
        d if !(22.5..157.5).contains(&d) => '|',
        d if d < 67.5 => '/',
        d if d < 112.5 => '-',
        _ => '\\',
    }
}

/// Output grid size in character cells.
///
/// `cell_aspect` is a character cell's height divided by its width (about 2 in most terminals).
/// With only a width or a height the other side follows the image's aspect ratio; with both,
/// the image is fitted inside that box unless `stretch` is set. `fallback` is used when
/// neither is given (normally the terminal size).
pub fn fit_size(
    img_w: u32,
    img_h: u32,
    width: Option<u32>,
    height: Option<u32>,
    fallback: (u32, u32),
    cell_aspect: f32,
    stretch: bool,
) -> (u32, u32) {
    let ratio = img_h as f32 / img_w.max(1) as f32 / cell_aspect;
    let rows_for = |cols: u32| ((cols as f32 * ratio).round() as u32).max(1);
    let cols_for = |rows: u32| ((rows as f32 / ratio).round() as u32).max(1);
    let fit_box = |bw: u32, bh: u32| {
        let r = rows_for(bw);
        if r <= bh { (bw, r) } else { (cols_for(bh).min(bw), bh) }
    };
    match (width, height) {
        (Some(w), None) => (w.max(1), rows_for(w.max(1))),
        (None, Some(h)) => (cols_for(h.max(1)), h.max(1)),
        (Some(w), Some(h)) if stretch => (w.max(1), h.max(1)),
        (Some(w), Some(h)) => fit_box(w.max(1), h.max(1)),
        (None, None) => fit_box(fallback.0.max(1), fallback.1.max(1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luminance_and_ramp() {
        assert_eq!(luminance([0, 0, 0]), 0);
        assert_eq!(luminance([255, 255, 255]), 255);
        assert!(luminance([0, 255, 0]) > luminance([255, 0, 0]));
        let ramp: Vec<char> = charset("standard").unwrap().chars().collect();
        assert_eq!(lum_to_char(0, &ramp, false), ' ');
        assert_eq!(lum_to_char(255, &ramp, false), '@');
        assert_eq!(lum_to_char(0, &ramp, true), '@');
        assert_eq!(lum_to_char(128, &ramp, false), ramp[5]);
        assert!(charset("nope").is_none());
    }

    #[test]
    fn ansi256_mapping() {
        assert_eq!(rgb_to_ansi256([255, 0, 0]), 196);
        assert_eq!(rgb_to_ansi256([0, 0, 255]), 21);
        assert_eq!(rgb_to_ansi256([255, 255, 255]), 231);
        assert_eq!(rgb_to_ansi256([0, 0, 0]), 16);
        // Mid gray lands on the gray ramp, not the cube.
        assert_eq!(rgb_to_ansi256([128, 128, 128]), 244);
    }

    #[test]
    fn braille_bits() {
        assert_eq!(braille_char([[false; 2]; 4]), '\u{2800}');
        assert_eq!(braille_char([[true; 2]; 4]), '⣿');
        let mut d = [[false; 2]; 4];
        d[0][0] = true; // dot 1
        assert_eq!(braille_char(d), '⠁');
        d = [[false; 2]; 4];
        d[3][1] = true; // dot 8
        assert_eq!(braille_char(d), '\u{2880}');
    }

    #[test]
    fn dithering_preserves_average_brightness() {
        let (w, h) = (32, 32);
        let gray = vec![64.0; w * h]; // 25% gray
        let fs = floyd_steinberg(&gray, w, h, 128.0);
        let on = fs.iter().filter(|b| **b).count() as f32 / (w * h) as f32;
        assert!((on - 0.25).abs() < 0.03, "fs {on}");
        let od = ordered_dither(&gray, w, h, 128.0);
        let on = od.iter().filter(|b| **b).count() as f32 / (w * h) as f32;
        assert!((on - 0.25).abs() < 0.03, "ordered {on}");
        assert!(floyd_steinberg(&[0.0; 16], 4, 4, 128.0).iter().all(|b| !b));
        assert!(floyd_steinberg(&[255.0; 16], 4, 4, 128.0).iter().all(|b| *b));
    }

    #[test]
    fn edge_directions() {
        assert_eq!(edge_char(1.0, 0.0), '|'); // left-right gradient → vertical edge
        assert_eq!(edge_char(-1.0, 0.0), '|');
        assert_eq!(edge_char(0.0, 1.0), '-'); // top-bottom gradient → horizontal edge
        assert_eq!(edge_char(1.0, 1.0), '/');
        assert_eq!(edge_char(-1.0, -1.0), '/');
        assert_eq!(edge_char(1.0, -1.0), '\\');
    }

    #[test]
    fn sobel_finds_vertical_edge() {
        // Left half black, right half white.
        let (w, h) = (6, 4);
        let gray: Vec<f32> = (0..w * h).map(|i| if i % w >= 3 { 255.0 } else { 0.0 }).collect();
        let g = sobel(&gray, w, h);
        let (gx, gy) = g[w + 2];
        assert!(gx > 500.0 && gy.abs() < 1e-3, "{gx} {gy}");
        assert_eq!(edge_char(gx, gy), '|');
        assert_eq!(g[w], (0.0, 0.0));
        // The step produces two strong columns; thinning keeps one per row.
        let mags: Vec<f32> = g.iter().map(|(a, b)| (a * a + b * b).sqrt()).collect();
        let thin = non_max_suppress(&mags, &g, w, h);
        assert_eq!(mags[w..2 * w].iter().filter(|m| **m > 0.0).count(), 2);
        assert_eq!(thin[w..2 * w].iter().filter(|m| **m > 0.0).count(), 2, "ties are both kept");
        let ramp: Vec<f32> = (0..w * h).map(|i| [0.0, 0.0, 100.0, 255.0, 255.0, 255.0][i % w]).collect();
        let g = sobel(&ramp, w, h);
        let mags: Vec<f32> = g.iter().map(|(a, b)| (a * a + b * b).sqrt()).collect();
        let thin = non_max_suppress(&mags, &g, w, h);
        assert_eq!(thin[w..2 * w].iter().filter(|m| **m > 0.0).count(), 1);
    }

    #[test]
    fn sizing_keeps_aspect() {
        // 200x100 image, cells twice as tall as wide.
        assert_eq!(fit_size(200, 100, Some(80), None, (0, 0), 2.0, false), (80, 20));
        assert_eq!(fit_size(200, 100, None, Some(10), (0, 0), 2.0, false), (40, 10));
        // Box fitting: limited by height.
        assert_eq!(fit_size(100, 100, Some(100), Some(20), (0, 0), 2.0, false), (40, 20));
        assert_eq!(fit_size(100, 100, Some(100), Some(20), (0, 0), 2.0, true), (100, 20));
        // Terminal fallback 120x30 for a wide image is width-limited.
        assert_eq!(fit_size(400, 100, None, None, (120, 30), 2.0, false), (120, 15));
    }
}
