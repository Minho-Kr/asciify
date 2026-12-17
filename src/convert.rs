//! Turning an RGB image into a grid of colored characters.

use crate::mapping::*;
use image::{imageops::FilterType, RgbImage, RgbaImage};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: [u8; 3],
    /// Background color (only used by the half-block mode).
    pub bg: Option<[u8; 3]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn row(&self, r: usize) -> &[Cell] {
        &self.cells[r * self.cols..(r + 1) * self.cols]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Mode {
    /// Characters from a brightness ramp
    Ascii,
    /// 2×4 braille dots per character, dithered
    Braille,
    /// Sobel edges drawn with / \ | -
    Edges,
    /// Upper-half blocks with foreground and background colors (2 pixels per cell)
    Half,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Dither {
    /// Floyd–Steinberg error diffusion (most detail)
    Fs,
    /// 4×4 Bayer pattern (stable between animation frames)
    Ordered,
    /// Plain threshold
    None,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub mode: Mode,
    pub ramp: Vec<char>,
    pub invert: bool,
    pub dither: Dither,
    pub threshold: f32,
    pub edge_threshold: f32,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            mode: Mode::Ascii,
            ramp: charset("standard").unwrap().chars().collect(),
            invert: false,
            dither: Dither::Fs,
            threshold: 128.0,
            edge_threshold: 0.25,
        }
    }
}

/// Samples per character cell (horizontal, vertical) for a mode.
pub fn samples_per_cell(mode: Mode) -> (u32, u32) {
    match mode {
        Mode::Ascii => (1, 1),
        Mode::Braille => (2, 4),
        Mode::Edges => (2, 2),
        Mode::Half => (1, 2),
    }
}

/// GIF frame delay as browsers play it: 0–10 ms means "as fast as allowed", shown as 100 ms.
pub fn normalize_delay(ms: u32) -> u32 {
    if ms <= 10 { 100 } else { ms }
}

/// Flatten transparency onto a background color.
pub fn flatten(img: &RgbaImage, bg: [u8; 3]) -> RgbImage {
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y).0;
        let a = p[3] as u32;
        let mix = |c: u8, b: u8| ((c as u32 * a + b as u32 * (255 - a)) / 255) as u8;
        image::Rgb([mix(p[0], bg[0]), mix(p[1], bg[1]), mix(p[2], bg[2])])
    })
}

fn avg(colors: &[[u8; 3]]) -> [u8; 3] {
    if colors.is_empty() {
        return [0, 0, 0];
    }
    let mut s = [0u32; 3];
    for c in colors {
        for i in 0..3 {
            s[i] += c[i] as u32;
        }
    }
    let n = colors.len() as u32;
    [(s[0] / n) as u8, (s[1] / n) as u8, (s[2] / n) as u8]
}

/// Convert an image to a `cols × rows` grid.
pub fn convert(img: &RgbImage, cols: u32, rows: u32, opt: &Options) -> Grid {
    let (sx, sy) = samples_per_cell(opt.mode);
    let (w, h) = (cols * sx, rows * sy);
    let small = image::imageops::resize(img, w, h, FilterType::Triangle);
    let px = |x: u32, y: u32| small.get_pixel(x, y).0;
    let (wu, hu) = (w as usize, h as usize);
    let gray: Vec<f32> = small
        .pixels()
        .map(|p| {
            let l = luminance(p.0) as f32;
            if opt.invert { 255.0 - l } else { l }
        })
        .collect();
    let mut cells = Vec::with_capacity((cols * rows) as usize);
    match opt.mode {
        Mode::Ascii => {
            for y in 0..rows {
                for x in 0..cols {
                    let c = px(x, y);
                    cells.push(Cell { ch: lum_to_char(luminance(c), &opt.ramp, opt.invert), fg: c, bg: None });
                }
            }
        }
        Mode::Half => {
            for y in 0..rows {
                for x in 0..cols {
                    cells.push(Cell { ch: '▀', fg: px(x, y * 2), bg: Some(px(x, y * 2 + 1)) });
                }
            }
        }
        Mode::Braille => {
            let bits = match opt.dither {
                Dither::Fs => floyd_steinberg(&gray, wu, hu, opt.threshold),
                Dither::Ordered => ordered_dither(&gray, wu, hu, opt.threshold),
                Dither::None => gray.iter().map(|&g| g >= opt.threshold).collect(),
            };
            for cy in 0..rows {
                for cx in 0..cols {
                    let mut dots = [[false; 2]; 4];
                    let mut lit = Vec::new();
                    let mut all = Vec::new();
                    for (dy, row) in dots.iter_mut().enumerate() {
                        for (dx, d) in row.iter_mut().enumerate() {
                            let (x, y) = (cx * 2 + dx as u32, cy * 4 + dy as u32);
                            *d = bits[y as usize * wu + x as usize];
                            all.push(px(x, y));
                            if *d {
                                lit.push(px(x, y));
                            }
                        }
                    }
                    let fg = if lit.is_empty() { avg(&all) } else { avg(&lit) };
                    cells.push(Cell { ch: braille_char(dots), fg, bg: None });
                }
            }
        }
        Mode::Edges => {
            let grad = sobel(&gray, wu, hu);
            let raw: Vec<f32> = grad.iter().map(|(gx, gy)| (gx * gx + gy * gy).sqrt()).collect();
            let mags = non_max_suppress(&raw, &grad, wu, hu);
            let max = mags.iter().cloned().fold(0.0f32, f32::max);
            let limit = (max * opt.edge_threshold).max(1.0);
            for cy in 0..rows {
                for cx in 0..cols {
                    let mut best = (0.0f32, (0.0f32, 0.0f32));
                    let mut all = Vec::new();
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let (x, y) = (cx * 2 + dx, cy * 2 + dy);
                            let i = y as usize * wu + x as usize;
                            all.push(px(x, y));
                            if mags[i] > best.0 {
                                best = (mags[i], grad[i]);
                            }
                        }
                    }
                    let ch = if best.0 >= limit { edge_char(best.1 .0, best.1 .1) } else { ' ' };
                    cells.push(Cell { ch, fg: avg(&all), bg: None });
                }
            }
        }
    }
    Grid { cols: cols as usize, rows: rows as usize, cells }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: u32, h: u32) -> RgbImage {
        RgbImage::from_fn(w, h, |x, _| {
            let v = (x * 255 / (w - 1)) as u8;
            image::Rgb([v, v, v])
        })
    }

    #[test]
    fn ascii_gradient_runs_dark_to_bright() {
        let g = convert(&gradient(100, 10), 10, 2, &Options::default());
        assert_eq!((g.cols, g.rows, g.cells.len()), (10, 2, 20));
        let line: String = g.row(0).iter().map(|c| c.ch).collect();
        assert!(line.starts_with(' '), "{line:?}");
        assert!(line.ends_with('@'), "{line:?}");
    }

    #[test]
    fn braille_and_half_modes() {
        let white = RgbImage::from_pixel(8, 8, image::Rgb([255, 255, 255]));
        let opt = Options { mode: Mode::Braille, ..Options::default() };
        let g = convert(&white, 4, 2, &opt);
        assert!(g.cells.iter().all(|c| c.ch == '⣿'));
        let inv = Options { invert: true, ..opt };
        assert!(convert(&white, 4, 2, &inv).cells.iter().all(|c| c.ch == '\u{2800}'));
        let half = convert(&white, 4, 2, &Options { mode: Mode::Half, ..Options::default() });
        assert!(half.cells.iter().all(|c| c.ch == '▀' && c.bg == Some([255, 255, 255])));
    }

    #[test]
    fn edges_outline_a_square() {
        let img = RgbImage::from_fn(64, 64, |x, y| {
            let inside = (16..48).contains(&x) && (16..48).contains(&y);
            image::Rgb(if inside { [255, 255, 255] } else { [0, 0, 0] })
        });
        let g = convert(&img, 16, 16, &Options { mode: Mode::Edges, ..Options::default() });
        let chars: String = g.cells.iter().map(|c| c.ch).collect();
        assert!(chars.contains('|') && chars.contains('-'), "{chars}");
        // The flat centre and the flat corner have no edges.
        assert_eq!(g.row(8)[8].ch, ' ');
        assert_eq!(g.row(0)[0].ch, ' ');
    }

    #[test]
    fn gif_delays_follow_browsers() {
        assert_eq!(normalize_delay(0), 100);
        assert_eq!(normalize_delay(10), 100);
        assert_eq!(normalize_delay(40), 40);
    }

    #[test]
    fn flatten_blends_alpha() {
        let img = RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 128]));
        let out = flatten(&img, [0, 0, 255]);
        assert_eq!(out.get_pixel(0, 0).0, [128, 0, 127]);
    }
}
