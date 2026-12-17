use anyhow::{anyhow, bail, Context, Result};
use asciify::convert::{self, Dither, Grid, Mode, Options};
use asciify::export::{self, ColorMode, Style};
use asciify::mapping::{self, charset, CHARSET_NAMES};
use clap::{Parser, ValueEnum};
use image::codecs::gif::GifDecoder;
use image::{AnimationDecoder, ImageFormat, ImageReader, RgbImage};
use std::io::{BufReader, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    /// Plain text (or ANSI text when a color mode is chosen)
    Text,
    /// Self-contained HTML page (animated for GIFs)
    Html,
    /// SVG image
    Svg,
}

#[derive(Parser)]
#[command(name = "asciify", version, about = "Turn images and animated GIFs into ASCII, braille and ANSI art")]
struct Cli {
    /// Image file (PNG, JPEG, GIF, BMP, WebP)
    input: PathBuf,
    /// Width in characters (default: fit the terminal, or 100 when writing a file)
    #[arg(short, long)]
    width: Option<u32>,
    /// Height in characters
    #[arg(short = 'H', long)]
    height: Option<u32>,
    /// Rendering mode
    #[arg(short, long, value_enum, default_value = "ascii")]
    mode: Mode,
    /// Shortcut for --mode braille
    #[arg(long, conflicts_with_all = ["edges", "half"])]
    braille: bool,
    /// Shortcut for --mode edges
    #[arg(long, conflicts_with = "half")]
    edges: bool,
    /// Shortcut for --mode half
    #[arg(long)]
    half: bool,
    /// Character ramp: standard, detailed, blocks, simple, binary, dots
    #[arg(long, default_value = "standard")]
    charset: String,
    /// Custom ramp from dark to bright, e.g. " .:oO@"
    #[arg(long, conflicts_with = "charset")]
    chars: Option<String>,
    /// Color output: none, 256, truecolor (default: detect for terminals, none for text files)
    #[arg(short, long, value_enum)]
    color: Option<ColorMode>,
    /// Invert brightness (for light backgrounds)
    #[arg(short, long)]
    invert: bool,
    /// Dithering for braille mode
    #[arg(long, value_enum, default_value = "fs")]
    dither: Dither,
    /// Brightness threshold for braille dots (0-255)
    #[arg(long, default_value_t = 128.0)]
    threshold: f32,
    /// Edge sensitivity: fraction of the strongest edge to draw (lower = more lines)
    #[arg(long, default_value_t = 0.25)]
    edge_threshold: f32,
    /// Character cell height / width of your font
    #[arg(long, default_value_t = 2.0)]
    char_aspect: f32,
    /// With both --width and --height, fill the box exactly instead of keeping the aspect ratio
    #[arg(long)]
    stretch: bool,
    /// Write to a file; .html, .svg and .txt are detected from the extension
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Output format (overrides the extension)
    #[arg(long, value_enum)]
    format: Option<Format>,
    /// HTML/SVG without colors
    #[arg(long)]
    mono: bool,
    /// Font size in pixels for HTML/SVG
    #[arg(long, default_value_t = 10.0)]
    font_size: f32,
    /// Animated GIFs: keep playing until Ctrl-C (also loops the HTML export)
    #[arg(long = "loop")]
    looping: bool,
    /// Animated GIFs: playback speed multiplier
    #[arg(long, default_value_t = 1.0)]
    speed: f32,
    /// Animated GIFs: render only this frame (1-based) as a still
    #[arg(long)]
    frame: Option<usize>,
}

struct Frames {
    images: Vec<RgbImage>,
    delays_ms: Vec<u32>,
}

fn load(path: &Path, bg: [u8; 3]) -> Result<Frames> {
    let reader = ImageReader::open(path)
        .with_context(|| format!("opening {}", path.display()))?
        .with_guessed_format()?;
    if reader.format() == Some(ImageFormat::Gif) {
        let file = std::fs::File::open(path)?;
        let frames = GifDecoder::new(BufReader::new(file))?
            .into_frames()
            .collect_frames()
            .with_context(|| format!("decoding {}", path.display()))?;
        if frames.is_empty() {
            bail!("{} has no frames", path.display());
        }
        let delays_ms = frames
            .iter()
            .map(|f| {
                let (n, d) = f.delay().numer_denom_ms();
                convert::normalize_delay(n / d.max(1))
            })
            .collect();
        let images = frames.iter().map(|f| convert::flatten(f.buffer(), bg)).collect();
        return Ok(Frames { images, delays_ms });
    }
    let img = reader.decode().with_context(|| format!("decoding {}", path.display()))?;
    Ok(Frames { images: vec![convert::flatten(&img.to_rgba8(), bg)], delays_ms: vec![0] })
}

fn detect_color() -> ColorMode {
    let ct = std::env::var("COLORTERM").unwrap_or_default().to_ascii_lowercase();
    if ct.contains("truecolor") || ct.contains("24bit") || std::env::var_os("WT_SESSION").is_some() {
        ColorMode::Truecolor
    } else {
        ColorMode::Ansi256
    }
}

fn main() {
    if let Err(e) = run(Cli::parse()) {
        eprintln!("asciify: {e:#}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    let mode = if cli.braille {
        Mode::Braille
    } else if cli.edges {
        Mode::Edges
    } else if cli.half {
        Mode::Half
    } else {
        cli.mode
    };
    let ramp: Vec<char> = match &cli.chars {
        Some(c) if c.chars().count() >= 2 => c.chars().collect(),
        Some(_) => bail!("--chars needs at least two characters"),
        None => charset(&cli.charset)
            .ok_or_else(|| anyhow!("unknown charset '{}'; choose one of {}", cli.charset, CHARSET_NAMES.join(", ")))?
            .chars()
            .collect(),
    };
    if cli.speed.is_nan() || cli.speed <= 0.0 {
        bail!("--speed must be above 0");
    }
    if !(0.5..=4.0).contains(&cli.char_aspect) {
        bail!("--char-aspect should be between 0.5 and 4");
    }
    let format = cli.format.unwrap_or_else(|| {
        match cli.output.as_ref().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_ascii_lowercase()) {
            Some(e) if e == "html" || e == "htm" => Format::Html,
            Some(e) if e == "svg" => Format::Svg,
            _ => Format::Text,
        }
    });
    let to_terminal = cli.output.is_none() && std::io::stdout().is_terminal();
    let mut color = match cli.color {
        Some(c) => c,
        None if to_terminal => detect_color(),
        None => ColorMode::None,
    };
    if mode == Mode::Half && color == ColorMode::None && format == Format::Text {
        if cli.color.is_some() {
            bail!("half mode draws with colors; use --color 256 or truecolor");
        }
        color = ColorMode::Truecolor;
    }

    let light = cli.invert;
    let background = if light { [255, 255, 255] } else { [0, 0, 0] };
    let foreground = if light { [0, 0, 0] } else { [204, 204, 204] };
    let frames = load(&cli.input, background)?;
    let (img_w, img_h) = frames.images[0].dimensions();

    let fallback = if to_terminal {
        let (c, r) = crossterm::terminal::size().unwrap_or((80, 24));
        (c.saturating_sub(1).max(10) as u32, r.saturating_sub(1).max(5) as u32)
    } else {
        (100, 10_000)
    };
    let (cols, rows) = mapping::fit_size(img_w, img_h, cli.width, cli.height, fallback, cli.char_aspect, cli.stretch);
    let opt = Options {
        mode,
        ramp,
        invert: cli.invert,
        dither: cli.dither,
        threshold: cli.threshold,
        edge_threshold: cli.edge_threshold,
    };
    let style = Style {
        font_px: cli.font_size,
        cell_aspect: cli.char_aspect,
        background,
        foreground,
        color: !cli.mono,
        title: cli.input.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
    };

    let animated = frames.images.len() > 1 && cli.frame.is_none();
    let still_index = match cli.frame {
        Some(0) => bail!("--frame counts from 1"),
        Some(n) if n > frames.images.len() => bail!("the GIF has only {} frames", frames.images.len()),
        Some(n) => n - 1,
        None => 0,
    };

    if animated && format == Format::Html {
        let grids: Vec<Grid> = frames.images.iter().map(|im| convert::convert(im, cols, rows, &opt)).collect();
        let delays: Vec<u32> = frames.delays_ms.iter().map(|d| (*d as f32 / cli.speed) as u32).collect();
        let html = export::to_html_animated(&grids, &delays, cli.looping, &style);
        return write_out(cli.output.as_deref(), &html, &format!("{} frames, {cols}x{rows}", grids.len()));
    }
    if animated && to_terminal {
        let rendered: Vec<String> = frames
            .images
            .iter()
            .map(|im| export::to_ansi(&convert::convert(im, cols, rows, &opt), color, true))
            .collect();
        return play(&rendered, &frames.delays_ms, rows, cli.looping, cli.speed);
    }
    if animated {
        eprintln!(
            "note: animated GIF with {} frames; writing frame 1 (use an .html output for the animation, or --frame N)",
            frames.images.len()
        );
    }
    let grid = convert::convert(&frames.images[still_index], cols, rows, &opt);
    let text = match format {
        Format::Text => export::to_ansi(&grid, color, false),
        Format::Html => export::to_html(&grid, &style),
        Format::Svg => export::to_svg(&grid, &style),
    };
    write_out(cli.output.as_deref(), &text, &format!("{cols}x{rows}"))
}

fn write_out(path: Option<&Path>, text: &str, what: &str) -> Result<()> {
    match path {
        Some(p) => {
            std::fs::write(p, text).with_context(|| format!("writing {}", p.display()))?;
            eprintln!("✔ wrote {} ({what}, {} bytes)", p.display(), text.len());
        }
        None => {
            let mut out = std::io::stdout().lock();
            if let Err(e) = out.write_all(text.as_bytes()).and_then(|_| out.flush()) {
                if e.kind() != std::io::ErrorKind::BrokenPipe {
                    return Err(e.into());
                }
            }
        }
    }
    Ok(())
}

/// Play pre-rendered frames in place. Ctrl-C stops playback and restores the cursor.
fn play(frames: &[String], delays_ms: &[u32], rows: u32, looping: bool, speed: f32) -> Result<()> {
    use crossterm::{cursor, execute};
    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = stop.clone();
        ctrlc::set_handler(move || stop.store(true, Ordering::SeqCst)).context("installing Ctrl-C handler")?;
    }
    let mut out = std::io::stdout().lock();
    execute!(out, cursor::Hide)?;
    let mut deadline = Instant::now();
    let mut first = true;
    let result = (|| -> Result<()> {
        'outer: loop {
            for (frame, delay) in frames.iter().zip(delays_ms) {
                if stop.load(Ordering::SeqCst) {
                    break 'outer;
                }
                if !first {
                    execute!(out, cursor::MoveUp(rows as u16), cursor::MoveToColumn(0))?;
                }
                first = false;
                out.write_all(frame.as_bytes())?;
                out.flush()?;
                deadline += Duration::from_secs_f32(*delay as f32 / 1000.0 / speed);
                while Instant::now() < deadline {
                    if stop.load(Ordering::SeqCst) {
                        break 'outer;
                    }
                    std::thread::sleep((deadline - Instant::now()).min(Duration::from_millis(10)));
                }
            }
            if !looping {
                break;
            }
        }
        Ok(())
    })();
    write!(out, "\x1b[0m")?;
    execute!(out, cursor::Show)?;
    out.flush()?;
    result
}
