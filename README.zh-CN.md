[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# asciify — 把图片和动图变成 ASCII、盲文点阵和 ANSI 字符画

asciify 能把 PNG、JPEG、GIF、BMP、WebP 图片转换成文字艺术:经典 ASCII、细节丰富的盲文点阵、彩色终端输出,或者通过边缘检测生成的线稿。动态 GIF 可以按原始帧间隔直接在终端里播放;所有结果都能导出为便于分享和粘贴的独立 HTML 页面或 SVG。

## 杀手级功能

- **盲文点阵模式** — 每个字符包含 2×4 个点,用普通文本就能表现比 ASCII 精细八倍的画面。默认使用 Floyd–Steinberg 抖动保留明暗和渐变,也可以选择有序(Bayer)抖动或简单阈值(`--braille`、`--dither`、`--threshold`)。
- **动态 GIF** — 按每一帧自己的延迟在终端原地播放(`--loop`、`--speed`),按 Ctrl-C 停止时一定会恢复光标和颜色。还可以把整段动画导出成一个独立 HTML 文件(`-o anim.html`),任何浏览器都能播放,点击即可暂停。
- **HTML、SVG 与边缘线稿** — 每种模式都能输出可复制粘贴的彩色 HTML(带 "Copy text" 按钮)和清晰的 SVG。`--edges` 使用 Sobel 边缘检测并细化边缘,用 `/ \ | -` 把照片画成线条素描。

## 功能

- 灰度 ASCII,内置字符梯度(`standard`、`detailed`、`blocks`、`simple`、`binary`、`dots`)或自定义(`--chars " .:oO@"`)
- 真彩色和 256 色 ANSI 输出(在终端中自动检测,`--color none|256|truecolor`)
- 半块模式(`--half`):每个字符格显示两个彩色像素
- 自动适配终端大小并校正宽高比(特殊字体可用 `--char-aspect`),也可以用 `--width` / `--height` 指定(`--stretch` 填满整个区域)
- `--invert` 适用于浅色背景;透明图片会合成到背景色上
- 输出到标准输出或文件;格式由扩展名(`.txt`、`.html`、`.svg`)或 `--format` 决定
- `--frame N` 只渲染 GIF 的某一帧
- 纯 Rust 实现,支持 Windows、macOS 和 Linux

## 安装

```sh
cargo build --release
# 可执行文件:target/release/asciify(Windows 上为 asciify.exe)
```

## 用法

```sh
asciify photo.jpg                          # 适配终端,自动检测颜色
asciify photo.jpg -w 100 --color none      # 纯文本,100 列
asciify photo.jpg --braille                # 高细节盲文点阵
asciify photo.jpg --braille --dither none --threshold 60
asciify photo.jpg --edges -w 120           # 线稿
asciify photo.jpg --half --color truecolor # 彩色半块
asciify photo.jpg --charset detailed --invert -o art.txt
asciify photo.jpg -w 160 -o art.html       # 可复制的彩色 HTML
asciify photo.jpg --braille -o art.svg
asciify dance.gif --loop                   # 在终端播放,Ctrl-C 停止
asciify dance.gif --braille -w 80 -o dance.html --loop
asciify dance.gif --frame 12 -w 60
```

输出示例(渐变填充的圆):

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

$ asciify dance.gif --braille -w 60 -o dance.html --loop
✔ wrote dance.html (20 frames, 60x23, 809394 bytes)
```

### 提示

- 终端颜色通过 `COLORTERM` 检测;如果颜色不对,请指定 `--color 256` 或 `--color truecolor`。
- 如果画面看起来被压扁或拉长,说明字体的字符格不是 2:1,可以试试 `--char-aspect 1.8` 或 `2.2`。
- 播放动画时,`--dither ordered` 比默认的误差扩散闪烁更少。
- 盲文和方块字符需要字体支持(大多数现代终端字体都支持)。

## 许可证

可任选 [Apache License 2.0](LICENSE-APACHE) 或 [MIT License](LICENSE-MIT) 使用。
