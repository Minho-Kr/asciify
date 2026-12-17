//! Writers: plain text, ANSI (256 / truecolor), HTML, SVG and animated HTML.

use crate::convert::{Cell, Grid};
use crate::mapping::rgb_to_ansi256;
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ColorMode {
    /// Plain text, no escape codes
    None,
    /// xterm 256-color palette
    #[value(name = "256")]
    Ansi256,
    /// 24-bit color
    Truecolor,
}

fn color_code(mode: ColorMode, c: [u8; 3], layer: u8) -> String {
    match mode {
        ColorMode::Truecolor => format!("\x1b[{layer}8;2;{};{};{}m", c[0], c[1], c[2]),
        ColorMode::Ansi256 => format!("\x1b[{layer}8;5;{}m", rgb_to_ansi256(c)),
        ColorMode::None => String::new(),
    }
}

fn blank(c: char) -> bool {
    c == ' ' || c == '\u{2800}'
}

/// Render to text lines. Colors are emitted only when they change; every line ends with a reset.
/// Without color, trailing blanks are trimmed unless `keep_width` (needed for animation).
pub fn to_ansi(grid: &Grid, mode: ColorMode, keep_width: bool) -> String {
    let mut out = String::new();
    for r in 0..grid.rows {
        let row = grid.row(r);
        if mode == ColorMode::None {
            let line: String = row.iter().map(|c| c.ch).collect();
            out.push_str(if keep_width { &line } else { line.trim_end() });
            out.push('\n');
            continue;
        }
        // Remember the last escape codes so 256-color output doesn't repeat equal indexes.
        let mut last_fg = String::new();
        let mut last_bg = String::new();
        for cell in row {
            if let Some(bg) = cell.bg {
                let code = color_code(mode, bg, 4);
                if code != last_bg {
                    out.push_str(&code);
                    last_bg = code;
                }
            }
            if cell.bg.is_some() || !blank(cell.ch) {
                let code = color_code(mode, cell.fg, 3);
                if code != last_fg {
                    out.push_str(&code);
                    last_fg = code;
                }
            }
            out.push(cell.ch);
        }
        out.push_str("\x1b[0m\n");
    }
    out
}

/// Look of the HTML/SVG exports.
#[derive(Debug, Clone)]
pub struct Style {
    pub font_px: f32,
    /// Character cell height / width.
    pub cell_aspect: f32,
    pub background: [u8; 3],
    /// Single text color used when `color` is false.
    pub foreground: [u8; 3],
    pub color: bool,
    pub title: String,
}

impl Style {
    fn cell_w(&self) -> f32 {
        self.font_px * 0.6
    }
    fn cell_h(&self) -> f32 {
        self.cell_w() * self.cell_aspect
    }
}

pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

fn escape_xml(c: char, out: &mut String) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        _ => out.push(c),
    }
}

/// Group a row into runs of equal color: (color, text).
fn runs(row: &[Cell], color: bool) -> Vec<(Option<[u8; 3]>, String)> {
    let mut out: Vec<(Option<[u8; 3]>, String)> = Vec::new();
    for cell in row {
        let want = if color && !blank(cell.ch) { Some(cell.fg) } else { None };
        match out.last_mut() {
            // Blanks join whatever run is open: their color doesn't show.
            Some((c, s)) if *c == want || want.is_none() => s.push(cell.ch),
            _ => out.push((want, cell.ch.to_string())),
        }
    }
    out
}

fn pre_markup(grid: &Grid, st: &Style) -> String {
    let mut out = String::from("<pre class=\"art\">");
    for r in 0..grid.rows {
        for (color, text) in runs(grid.row(r), st.color) {
            let mut t = String::new();
            text.chars().for_each(|c| escape_xml(c, &mut t));
            match color {
                Some(c) => write!(out, "<span style=\"color:{}\">{t}</span>", hex(c)).unwrap(),
                None => out.push_str(&t),
            }
        }
        out.push('\n');
    }
    out.push_str("</pre>");
    out
}

/// Standalone SVG. Text modes use one `<text>` per row (stretched to the exact grid width);
/// the half-block mode is drawn as colored rectangles.
pub fn to_svg(grid: &Grid, st: &Style) -> String {
    let (cw, ch) = (st.cell_w(), st.cell_h());
    let is_half = grid.cells.first().is_some_and(|c| c.bg.is_some());
    let (w, h) = if is_half {
        (grid.cols as f32 * cw, grid.rows as f32 * cw * 2.0)
    } else {
        (grid.cols as f32 * cw, grid.rows as f32 * ch)
    };
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.1} {h:.1}\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
        hex(st.background)
    );
    if is_half {
        // Each cell is two square pixels; merge horizontal runs of one color.
        out.push_str("<g shape-rendering=\"crispEdges\">\n");
        for r in 0..grid.rows {
            for half in 0..2 {
                let row = grid.row(r);
                let color_of = |c: &Cell| if half == 0 { c.fg } else { c.bg.unwrap_or(c.fg) };
                let mut x = 0;
                while x < row.len() {
                    let c = color_of(&row[x]);
                    let mut n = 1;
                    while x + n < row.len() && color_of(&row[x + n]) == c {
                        n += 1;
                    }
                    writeln!(
                        out,
                        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\"/>",
                        x as f32 * cw,
                        (r * 2 + half) as f32 * cw,
                        n as f32 * cw,
                        cw,
                        hex(c)
                    )
                    .unwrap();
                    x += n;
                }
            }
        }
        out.push_str("</g>\n</svg>\n");
        return out;
    }
    writeln!(
        out,
        "<g font-family=\"DejaVu Sans Mono, Menlo, Consolas, monospace\" font-size=\"{}\" fill=\"{}\" style=\"white-space:pre\" xml:space=\"preserve\">",
        st.font_px,
        hex(st.foreground)
    )
    .unwrap();
    for r in 0..grid.rows {
        let row = grid.row(r);
        if row.iter().all(|c| blank(c.ch)) {
            continue;
        }
        write!(
            out,
            "<text x=\"0\" y=\"{:.1}\" textLength=\"{:.1}\" lengthAdjust=\"spacingAndGlyphs\">",
            r as f32 * ch + ch * 0.8,
            w
        )
        .unwrap();
        for (color, text) in runs(row, st.color) {
            let mut t = String::new();
            text.chars().for_each(|c| escape_xml(c, &mut t));
            match color {
                Some(c) => write!(out, "<tspan fill=\"{}\">{t}</tspan>", hex(c)).unwrap(),
                None => write!(out, "<tspan>{t}</tspan>").unwrap(),
            }
        }
        out.push_str("</text>\n");
    }
    out.push_str("</g>\n</svg>\n");
    out
}

/// Markup for one frame: `<pre>` for text modes, inline SVG for the half-block mode.
pub fn frame_markup(grid: &Grid, st: &Style) -> String {
    if grid.cells.first().is_some_and(|c| c.bg.is_some()) {
        to_svg(grid, st)
    } else {
        pre_markup(grid, st)
    }
}

fn page(st: &Style, body: &str, script: &str) -> String {
    let mut title = String::new();
    st.title.chars().for_each(|c| escape_xml(c, &mut title));
    format!(
        "<!DOCTYPE html>\n<html><head><meta charset=\"utf-8\"><title>{title}</title>\n<style>\
body{{margin:0;background:{bg};color:{fg};display:flex;flex-direction:column;align-items:center;padding:16px}}\
pre.art{{font-family:\"DejaVu Sans Mono\",Menlo,Consolas,monospace;font-size:{fs}px;line-height:{lh:.3};margin:0;letter-spacing:0}}\
button{{margin-top:12px;font:14px sans-serif;cursor:pointer}}\
</style></head>\n<body>\n{body}\n{script}</body></html>\n",
        bg = hex(st.background),
        fg = hex(st.foreground),
        fs = st.font_px,
        lh = st.cell_aspect * 0.6,
    )
}

/// Standalone HTML page; text modes include a button that copies the plain text.
pub fn to_html(grid: &Grid, st: &Style) -> String {
    let markup = frame_markup(grid, st);
    if markup.starts_with("<svg") {
        return page(st, &markup, "");
    }
    let body = format!("<div id=\"art\">{markup}</div>\n<button id=\"copy\">Copy text</button>");
    let script = "<script>document.getElementById('copy').onclick=function(){\
navigator.clipboard.writeText(document.querySelector('pre.art').innerText).then(()=>{this.textContent='Copied'})};</script>\n";
    page(st, &body, script)
}

/// Escape text as a JavaScript string literal (safe inside a `<script>` element).
pub fn js_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Self-contained animated HTML: all frames inline, played with their own delays.
/// Click the animation to pause or resume.
pub fn to_html_animated(frames: &[Grid], delays_ms: &[u32], looping: bool, st: &Style) -> String {
    let list: Vec<String> = frames.iter().map(|g| js_string(&frame_markup(g, st))).collect();
    let delays: Vec<String> = delays_ms.iter().map(|d| d.to_string()).collect();
    let body = format!(
        "<div id=\"art\" title=\"click to pause\" style=\"cursor:pointer\"></div>\n<div style=\"font:12px sans-serif;opacity:.6;margin-top:8px\">{} frames · click to pause</div>",
        frames.len()
    );
    let script = format!(
        "<script>\nconst F=[\n{}\n];\nconst D=[{}];\nconst LOOP={};\n\
let i=0,t=null,paused=false;const el=document.getElementById('art');\n\
function step(){{el.innerHTML=F[i];if(paused)return;let n=i+1;if(n>=F.length){{if(!LOOP)return;n=0;}}\
t=setTimeout(function(){{i=n;step();}},Math.max(D[i],20));}}\n\
el.onclick=function(){{paused=!paused;clearTimeout(t);if(!paused)step();}};\nstep();\n</script>\n",
        list.join(",\n"),
        delays.join(","),
        looping
    );
    page(st, &body, &script)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        let red = [255, 0, 0];
        let blue = [0, 0, 255];
        let cells = vec![
            Cell { ch: '@', fg: red, bg: None },
            Cell { ch: '@', fg: red, bg: None },
            Cell { ch: ' ', fg: blue, bg: None },
            Cell { ch: '<', fg: blue, bg: None },
        ];
        Grid { cols: 4, rows: 1, cells }
    }

    fn style() -> Style {
        Style {
            font_px: 10.0,
            cell_aspect: 2.0,
            background: [0, 0, 0],
            foreground: [204, 204, 204],
            color: true,
            title: "t".into(),
        }
    }

    #[test]
    fn ansi_output_only_changes_color_when_needed() {
        let s = to_ansi(&grid(), ColorMode::Truecolor, false);
        assert_eq!(s, "\x1b[38;2;255;0;0m@@ \x1b[38;2;0;0;255m<\x1b[0m\n");
        let s = to_ansi(&grid(), ColorMode::Ansi256, false);
        assert_eq!(s, "\x1b[38;5;196m@@ \x1b[38;5;21m<\x1b[0m\n");
        // Two close colors that map to the same palette entry produce one escape.
        let mut g = grid();
        g.cells[1].fg = [250, 2, 1];
        assert_eq!(to_ansi(&g, ColorMode::Ansi256, false).matches("196m").count(), 1);
        assert_eq!(to_ansi(&grid(), ColorMode::None, false), "@@ <\n");
    }

    #[test]
    fn html_merges_runs_and_escapes() {
        let html = to_html(&grid(), &style());
        assert!(html.contains("<span style=\"color:#ff0000\">@@ </span><span style=\"color:#0000ff\">&lt;</span>"), "{html}");
        assert!(html.starts_with("<!DOCTYPE html>"));
        let mono = to_html(&grid(), &Style { color: false, ..style() });
        assert!(mono.contains("<pre class=\"art\">@@ &lt;\n</pre>"));
    }

    #[test]
    fn svg_and_animation() {
        let svg = to_svg(&grid(), &style());
        assert!(svg.starts_with("<svg") && svg.contains("textLength=\"24.0\""), "{svg}");
        let half = Grid { cols: 1, rows: 1, cells: vec![Cell { ch: '▀', fg: [1, 2, 3], bg: Some([4, 5, 6]) }] };
        let svg = to_svg(&half, &style());
        assert!(svg.contains("fill=\"#010203\"") && svg.contains("fill=\"#040506\""));
        let anim = to_html_animated(&[grid(), grid()], &[100, 50], true, &style());
        assert!(anim.contains("const D=[100,50];") && anim.contains("const LOOP=true;"));
        assert!(!anim.contains("</pre>\""), "frames must be JS-escaped");
        assert_eq!(js_string("a\"</script>\n"), "\"a\\\"\\u003c/script\\u003e\\n\"");
    }
}
