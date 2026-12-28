<p align="center">
  <img src="assets/icon.svg" width="96" alt="puwpet icon">
</p>

<h1 align="center">puwpet</h1>

<p align="center"><b>A small 3D pet that chases your mouse on Windows.</b></p>

<p align="center">
  Four cats and two dogs run, roll, pounce and nap beside your pointer.<br>
  Free and open source. The installer is about 1 MB.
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

We drew every pet in 3D, so it turns to face wherever your mouse goes. Pick a Siamese, black, orange tabby or tuxedo cat, a Corgi or a Husky. The dogs stick their tongues out when they sit, and every pet opens its mouth to meow or bark.

## What it does

| When you | Your pet |
|---|---|
| Move the mouse | Walks or runs after it, then stops beside it |
| Scroll | Curls up and rolls the way you scroll |
| Circle the mouse a few times, or shake it hard | Gets dizzy and falls over, with stars circling its head |
| Shake the mouse gently | Squints happily and turns around once |
| Click | Puts a paw on the dot, and a few little lines fly out |
| Hold left and drag | Pounces on the pointer, then holds it with its front paws while its back legs run |
| Type on the keyboard | Sits down with a tiny keyboard and types along |
| Hold Ctrl | Stays put so you can pet it |
| Hold Ctrl and stroke it with the mouse | Leans in and hearts float up. Keep going and it rolls over for a belly rub |
| Leave the mouse still | Sits, stretches, then falls asleep |

When it stops, your pet sways its tail. Leave it sitting for a while and it meows or barks in a small speech bubble, in your language.

## Settings

Click the cat icon near the clock. Your pet changes as soon as you pick something.

<p align="center"><img src="assets/readme/settings-en.png" width="420" alt="The puwpet settings window"></p>

Pets come in three sizes, and puwpet speaks Vietnamese, English, Simplified Chinese, Korean, Japanese and Thai.

Your pointer becomes a small black dot. To keep the white arrow, turn off "Turn the pointer into a dot". "Flat shading" gives your pet a flatter, cartoon look.

"About" at the bottom shows the version and has a button that opens the GitHub page.

## Good to know

- You can still click anything under your pet.
- Your pet hides during fullscreen games and videos, and your normal pointer comes back.
- To quit, right-click the cat icon near the clock.
- puwpet does not use the internet.
- When you type, your pet only knows that a key was pressed. It never knows which one.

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
