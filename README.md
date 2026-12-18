[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# asciify — images and animated GIFs as ASCII, braille and ANSI art

asciify turns any PNG, JPEG, GIF, BMP or WebP into text art: classic ASCII ramps, high-detail braille, colored terminal output, or clean line drawings from edge detection. Animated GIFs play right in your terminal at their real frame timing, and everything can be exported as a self-contained HTML page or an SVG you can share or paste anywhere.

## Killer features

- **Braille mode** — every character holds a 2×4 grid of dots, so you get eight times the detail of plain ASCII in ordinary text. Floyd–Steinberg dithering keeps shading and gradients; ordered (Bayer) dithering or a plain threshold are available too (`--braille`, `--dither`, `--threshold`).
- **Animated GIFs** — plays in the terminal with each frame's own delay (`--loop`, `--speed`), redraws in place, and Ctrl-C always restores the cursor and colors. Export the whole animation to one self-contained HTML file (`-o anim.html`) that plays in any browser; click it to pause.
- **HTML, SVG and edge art** — colored, copy-pasteable HTML (with a "Copy text" button) and crisp SVG output for every mode, plus `--edges`: Sobel edge detection with edge thinning, drawn with `/ \ | -` so photos become line sketches.

## Features

- Grayscale ASCII with built-in ramps (`standard`, `detailed`, `blocks`, `simple`, `binary`, `dots`) or your own (`--chars " .:oO@"`)
- Truecolor and 256-color ANSI output (auto-detected in terminals, `--color none|256|truecolor`)
- Half-block mode (`--half`): two colored pixels per character cell
- Fits the terminal automatically with aspect correction (`--char-aspect` for unusual fonts), or set `--width` / `--height` (`--stretch` to fill a box exactly)
- `--invert` for light backgrounds; transparent images are flattened onto the background
- Output to stdout or a file; the format follows the extension (`.txt`, `.html`, `.svg`) or `--format`
- `--frame N` renders a single frame of a GIF
- Pure Rust, works on Windows, macOS and Linux

## Install

```sh
cargo build --release
# binary: target/release/asciify  (asciify.exe on Windows)
```

## Usage

```sh
asciify photo.jpg                          # fit the terminal, colors auto-detected
asciify photo.jpg -w 100 --color none      # plain text, 100 columns
asciify photo.jpg --braille                # high-detail braille
asciify photo.jpg --braille --dither none --threshold 60
asciify photo.jpg --edges -w 120           # line drawing
asciify photo.jpg --half --color truecolor # colored half-blocks
asciify photo.jpg --charset detailed --invert -o art.txt
asciify photo.jpg -w 160 -o art.html       # colored, copy-pasteable HTML
asciify photo.jpg --braille -o art.svg
asciify dance.gif --loop                   # play in the terminal, Ctrl-C to stop
asciify dance.gif --braille -w 80 -o dance.html --loop
asciify dance.gif --frame 12 -w 60
```

Sample output (a gradient-filled circle):

```text
$ asciify circle.png -w 32 --color none
             ......
         .:-=========-:.
      .:-==========++++=-.
     :-===========++++++++-
    :=============+++++++++-
   .-============+++++++++++:
   :============++++++++++++=
   :============++++++++++++=
   .===========+++++++++++++:
    :=========+++++++++++++=
     :========++++++++++++-
      .-=====+++++++++++=:
        .:-===++++++==-.
            ..::::..

$ asciify circle.png -w 16 --braille --dither none --threshold 40
⠀⠀⠀⠀⠀⠀⢀⣀⣀⡀⠀⠀⠀⠀⠀⠀
⠀⠀⠀⣠⣴⣿⣿⣿⣿⣿⣿⣶⣄⠀⠀⠀
⠀⠀⣴⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣧⠀⠀
⠀⢰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⠀
⠀⠸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡇⠀
⠀⠀⢻⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠀⠀
⠀⠀⠀⠙⠿⣿⣿⣿⣿⣿⣿⠿⠋⠀⠀⠀
⠀⠀⠀⠀⠀⠀⠉⠉⠉⠉⠀⠀⠀⠀⠀⠀

$ asciify circle.png -w 32 --edges --color none
            --------
        ----        ----
      /-                -\
    ///                  \\\
   //                      \\
   /                        \
   |                        |
   |                        |
   \                        /
   \\                      //
    \\\                   //
      \\                -//
        ----        ----
           ----------

$ asciify dance.gif --braille -w 60 -o dance.html --loop
✔ wrote dance.html (20 frames, 60x23, 809394 bytes)
```

### Tips

- Terminal colors are detected from `COLORTERM`; if colors look wrong, pick `--color 256` or `--color truecolor`.
- If the art looks squashed or stretched, your font's cells are not 2:1 — try `--char-aspect 1.8` or `2.2`.
- For animations, `--dither ordered` flickers less than the default error diffusion.
- Braille and block characters need a font that includes them (most modern terminal fonts do).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option. Unless you explicitly state otherwise, any contribution you submit for inclusion in this project, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
