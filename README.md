<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet icon">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>A small pet that chases your mouse on Windows.</b></p>

<p align="center">
  Four cats and two dogs that run, roll, pounce, sit and nap beside your pointer.<br>
  Free, open source, written in Rust. The installer is about 1 MB.
</p>

<p align="center"><b>English</b> · <a href="README.vi.md">Tiếng Việt</a> · <a href="README.zh.md">简体中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.th.md">ไทย</a> · <a href="https://github.com/erikpuw/puwpet/releases/latest"><img src="https://img.shields.io/github/v/release/erikpuw/puwpet?label=Latest" alt="Latest release" valign="middle"></a></p>

<p align="center"><img src="assets/readme/tour.webp" width="100%" alt="A Siamese cat and a Husky chase the pointer, roll, pounce on it, fall over dizzy, then sit and fall asleep"></p>

<p align="center"><sub>The Siamese on the left and the Husky on the right, both following the same mouse.</sub></p>

> **Download only from the author.** puwpet is released only at [github.com/erikpuw/puwpet](https://github.com/erikpuw/puwpet). Copies from other sites may have been modified.

[Install](#install) · [Pets](#pets) · [What it does](#what-it-does) · [Settings](#settings) · [Good to know](#good-to-know) · [Build](#build)

## Install

1. Get `puwpet-setup-v*-x64.exe` from [Latest Release](https://github.com/erikpuw/puwpet/releases/latest) and open it.
2. Pick your language in the top right corner.
3. Choose the folder, the shortcuts and whether puwpet starts with Windows.
4. Click **Install**, then **Finish**.

You need 64-bit Windows 10 or 11. A new version installs over the old one and keeps your settings. To remove puwpet, open the apps list in Windows Settings.

<details>
<summary>Windows shows a warning?</summary>

The installer is not digitally signed, so Windows may ask before opening it. If you see "Windows protected your PC", click **More info**, then **Run anyway**.

</details>

## Pets

<p align="center"><img src="assets/readme/pets.png" width="720" alt="The six pets, each standing, running, sitting, sleeping, pouncing, rolling and dizzy"></p>

Pick a Siamese, black, orange tabby or tuxedo cat, a Corgi or a Husky. They all know the same moves. The dogs stick their tongues out.

## What it does

| When you | Your pet |
|---|---|
| **Move the mouse** | Walks or runs after it, then stops beside it |
| **Scroll** | Curls up and rolls the way you scroll |
| **Circle the mouse a few times, or shake it hard** | Gets dizzy and falls over |
| **Shake the mouse gently** | Squints happily and turns around once |
| **Click** | Puts a paw on the dot, and a few little lines fly out |
| **Hold left and drag** | Pounces on the pointer, then holds it with its front paws while its back legs run |
| **Leave the mouse still** | Sits, stretches, then falls asleep |
| **Wait for a busy computer** | Sits and waits with you |

When your pet stops, it sways its tail. Once it sits, a cat tucks its tail in and a dog keeps wagging. After a while it meows or barks in writing, spelled the way your language spells it.

## Settings

Click the cat icon near the clock to open the settings. Your pet changes as soon as you pick something.

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="The puwpet settings window"></p>

- **Pet and size:** six pets in small, medium or large.
- **Language:** Vietnamese, English, Simplified Chinese, Korean, Japanese or Thai.
- **Turn the pointer into a dot:** on by default. The white arrow becomes a small black dot. Turn it off or quit puwpet to get the arrow back.
- **Flat shading:** makes your pet look like a flat drawing.
- **Start with Windows:** your pet is there every time you log in.

## Good to know

- Your pet never blocks your clicks. Anything under it still works.
- When a game, video or slideshow fills the screen, your pet hides and your normal pointer returns.
- Right-click the cat icon near the clock to quit.
- puwpet does not use the internet.

## Build

You need [Rust](https://rustup.rs). This puts the installer in `dist`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

To try puwpet without installing it, run `cargo run --release`.

## License

[MIT](LICENSE). The libraries it uses are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Credits

The idea of a pet that follows the mouse, and many of its moves, came from [PetCursor](https://github.com/DivXPro/PetCursor) and [cat-cursor](https://github.com/brocketdesign/cat-cursor). puwpet has its own drawings and its own code. Neither project is affiliated with puwpet.
