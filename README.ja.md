[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# asciify — 画像やアニメーション GIF を ASCII・点字・ANSI アートに

asciify は PNG、JPEG、GIF、BMP、WebP をテキストアートに変換します。定番の ASCII、細部まで表現できる点字(ブライユ)、カラーのターミナル出力、エッジ検出による線画から選べます。アニメーション GIF は本来のフレーム間隔でターミナル上で再生でき、どの結果も共有や貼り付けに便利な単一の HTML ページや SVG として書き出せます。

## 目玉機能

- **点字モード** — 1 文字に 2×4 のドットが入るため、普通の ASCII の 8 倍の細かさをプレーンテキストで表現できます。Floyd–Steinberg ディザリングで陰影やグラデーションを保ち、組織的(Bayer)ディザリングや単純なしきい値も選べます(`--braille`、`--dither`、`--threshold`)。
- **アニメーション GIF** — 各フレーム固有の遅延時間どおりにターミナル上でその場再生し(`--loop`、`--speed`)、Ctrl-C で止めてもカーソルと色は必ず元に戻ります。アニメーション全体を、どのブラウザでも再生できる単一の HTML ファイルに書き出せます(`-o anim.html`)。クリックで一時停止します。
- **HTML・SVG・エッジアート** — すべてのモードを、色付きでコピー&ペーストできる HTML(「Copy text」ボタン付き)とくっきりした SVG で出力できます。`--edges` は Sobel エッジ検出と細線化を行い、`/ \ | -` で写真を線画スケッチにします。

## 機能

- 組み込みの文字ランプ(`standard`、`detailed`、`blocks`、`simple`、`binary`、`dots`)または独自の文字列(`--chars " .:oO@"`)によるグレースケール ASCII
- トゥルーカラーと 256 色の ANSI 出力(ターミナルでは自動検出、`--color none|256|truecolor`)
- ハーフブロックモード(`--half`): 1 文字のセルに色付きピクセル 2 つ
- アスペクト比を補正してターミナルに自動で合わせます(特殊なフォントには `--char-aspect`)。`--width` / `--height` で指定することもできます(枠いっぱいに広げるには `--stretch`)
- 明るい背景向けの `--invert`。透過画像は背景色の上に合成します
- 標準出力またはファイルへ出力。形式は拡張子(`.txt`、`.html`、`.svg`)か `--format` で決まります
- `--frame N` で GIF の 1 フレームだけを描画
- 純粋な Rust 製で、Windows、macOS、Linux で動作します

## インストール

```sh
cargo build --release
# 実行ファイル: target/release/asciify (Windows では asciify.exe)
```

## 使い方

```sh
asciify photo.jpg                          # ターミナルに合わせる、色は自動検出
asciify photo.jpg -w 100 --color none      # プレーンテキスト、100 桁
asciify photo.jpg --braille                # 高精細な点字
asciify photo.jpg --braille --dither none --threshold 60
asciify photo.jpg --edges -w 120           # 線画
asciify photo.jpg --half --color truecolor # カラーのハーフブロック
asciify photo.jpg --charset detailed --invert -o art.txt
asciify photo.jpg -w 160 -o art.html       # コピーできるカラー HTML
asciify photo.jpg --braille -o art.svg
asciify dance.gif --loop                   # ターミナルで再生、Ctrl-C で停止
asciify dance.gif --braille -w 80 -o dance.html --loop
asciify dance.gif --frame 12 -w 60
```

出力例(グラデーションで塗った円):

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

### ヒント

- ターミナルの色は `COLORTERM` から検出します。色がおかしい場合は `--color 256` か `--color truecolor` を指定してください。
- 絵がつぶれたり伸びたりして見える場合は、フォントのセル比が 2:1 ではありません。`--char-aspect 1.8` や `2.2` を試してください。
- アニメーションでは、既定の誤差拡散より `--dither ordered` のほうがちらつきが少なくなります。
- 点字やブロック文字には、それらを含むフォントが必要です(最近のターミナル用フォントの多くは対応しています)。

## ライセンス

[Apache License 2.0](LICENSE-APACHE) または [MIT License](LICENSE-MIT) のいずれかを選んで利用できます。
