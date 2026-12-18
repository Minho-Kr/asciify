[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

# asciify — 이미지와 움짤(GIF)을 ASCII·점자·ANSI 아트로

asciify는 PNG, JPEG, GIF, BMP, WebP 이미지를 텍스트 아트로 바꿔 줘요. 전통적인 ASCII, 디테일이 살아 있는 점자(braille), 컬러 터미널 출력, 윤곽선 검출로 만든 선화까지 고를 수 있어요. 움직이는 GIF는 원래 프레임 속도 그대로 터미널에서 재생되고, 모든 결과는 공유하거나 붙여 넣기 좋은 단일 HTML 페이지나 SVG로 내보낼 수 있어요.

## 핵심 기능

- **점자 모드** — 글자 하나에 2×4 점이 들어가서 일반 ASCII보다 8배 세밀한 그림을 평범한 텍스트로 표현해요. Floyd–Steinberg 디더링으로 명암과 그라데이션을 살리고, 순서형(Bayer) 디더링이나 단순 임계값도 쓸 수 있어요(`--braille`, `--dither`, `--threshold`).
- **움직이는 GIF** — 프레임마다 정해진 지연 시간대로 터미널에서 제자리 재생하고(`--loop`, `--speed`), Ctrl-C를 눌러도 커서와 색이 항상 원래대로 돌아와요. 애니메이션 전체를 브라우저에서 재생되는 단일 HTML 파일로 내보낼 수 있어요(`-o anim.html`). 클릭하면 일시 정지돼요.
- **HTML·SVG·윤곽선 아트** — 모든 모드를 컬러로 복사해 붙여 넣을 수 있는 HTML("Copy text" 버튼 포함)과 선명한 SVG로 내보내요. `--edges`는 Sobel 윤곽선 검출과 윤곽 세선화를 거쳐 `/ \ | -` 문자로 사진을 선 스케치처럼 그려 줘요.

## 기능

- 내장 문자 램프(`standard`, `detailed`, `blocks`, `simple`, `binary`, `dots`) 또는 직접 정한 문자(`--chars " .:oO@"`)로 흑백 ASCII
- 트루컬러와 256색 ANSI 출력(터미널에서 자동 감지, `--color none|256|truecolor`)
- 하프 블록 모드(`--half`): 글자 칸 하나에 색 픽셀 두 개
- 화면 비율을 보정해 터미널 크기에 자동으로 맞추고(특이한 글꼴은 `--char-aspect`), `--width` / `--height`로 직접 지정할 수도 있어요(상자를 꽉 채우려면 `--stretch`)
- 밝은 배경용 `--invert`, 투명한 이미지는 배경색 위에 합성해요
- 표준 출력 또는 파일로 저장. 형식은 확장자(`.txt`, `.html`, `.svg`)나 `--format`으로 정해요
- `--frame N`으로 GIF의 한 프레임만 그릴 수 있어요
- 순수 Rust로 Windows, macOS, Linux에서 동작해요

## 설치

```sh
cargo build --release
# 실행 파일: target/release/asciify  (Windows는 asciify.exe)
```

## 사용법

```sh
asciify photo.jpg                          # 터미널에 맞춤, 색은 자동 감지
asciify photo.jpg -w 100 --color none      # 일반 텍스트, 100칸
asciify photo.jpg --braille                # 세밀한 점자
asciify photo.jpg --braille --dither none --threshold 60
asciify photo.jpg --edges -w 120           # 선화
asciify photo.jpg --half --color truecolor # 컬러 하프 블록
asciify photo.jpg --charset detailed --invert -o art.txt
asciify photo.jpg -w 160 -o art.html       # 복사 가능한 컬러 HTML
asciify photo.jpg --braille -o art.svg
asciify dance.gif --loop                   # 터미널에서 재생, Ctrl-C로 정지
asciify dance.gif --braille -w 80 -o dance.html --loop
asciify dance.gif --frame 12 -w 60
```

출력 예시(그라데이션으로 채운 원):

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

### 팁

- 터미널 색은 `COLORTERM`으로 감지해요. 색이 이상하면 `--color 256`이나 `--color truecolor`를 지정하세요.
- 그림이 눌리거나 늘어나 보이면 글꼴의 칸 비율이 2:1이 아닌 거예요. `--char-aspect 1.8`이나 `2.2`를 써 보세요.
- 애니메이션에는 기본 오차 확산보다 `--dither ordered`가 덜 깜빡여요.
- 점자와 블록 문자는 해당 글자를 포함한 글꼴이 필요해요(요즘 터미널 글꼴은 대부분 지원해요).

## 라이선스

[Apache License 2.0](LICENSE-APACHE)과 [MIT 라이선스](LICENSE-MIT) 중 원하는 쪽을 골라 쓸 수 있어요.
