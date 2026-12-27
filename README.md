# puwpet

<img src="assets/icon.ico" width="96" alt="puwpet icon">

**English** · [Tiếng Việt](README.vi.md)

A small pet that chases your mouse around the Windows desktop. There are four cats and two dogs.

![The pets and their moves](thiet-ke/thu-cung.png)

## Install

You need Windows 10 or 11.

1. Download the `puwpet-setup` file from [Releases](../../releases) and open it.
2. Pick your language in the top right corner.
3. Choose the folder, the shortcuts and whether puwpet starts with Windows.
4. Click "Install", then "Finish".

Installing a newer version over an old one keeps the pet and size you picked.

To remove it, open the apps list in Windows Settings and choose puwpet.

The installer is not digitally signed, so Windows may ask you to confirm before opening it.

## Settings

You start with a medium Siamese cat. To change it, click the cat icon near the clock. Your pet changes as soon as you pick something.

![Settings window](thiet-ke/cai-dat-en.png)

- Pick a Siamese, black, orange tabby or tuxedo cat, a Corgi or a Husky. The dogs stick their tongues out.
- Pick small, medium or large. Large still sits neatly beside the pointer.
- Use Vietnamese, English, Simplified Chinese, Korean, Japanese or Thai.
- "Turn the pointer into a dot" is on by default, so the white arrow becomes a small black dot with a white ring. Turn it off or quit puwpet to get the arrow back.
- Turn on "Flat shading" if you like your pet to look like a flat drawing. The pictures in the window change too, so you can see it first.
- Turn on "Start with Windows" if you want your pet there every time you log in.

## What the cat does

| When you | The cat |
|---|---|
| Move the mouse | Walks or runs after it, then stops beside it |
| Scroll | Curls up and rolls the way you scroll |
| Circle the mouse a few times, or shake it hard | Gets dizzy and falls over |
| Shake the mouse gently | Squints happily and turns around once |
| Click left, right or middle | Puts a paw on the dot, and a few little lines fly out |
| Hold left and drag | Pounces on the pointer like prey, then holds it with its front paws while its back legs run |
| Leave the mouse still | Sits, stretches, then falls asleep with z's floating up |
| Wait for a busy computer | Sits and sways with you |

When a game, video or slideshow fills the screen, the cat hides and your normal pointer returns. The cat comes back when you leave full screen.

Your pet sways its tail when it stops. Once it sits, a cat tucks its tail in and a dog keeps wagging. After sitting for a while it meows or barks in writing, spelled the way your chosen language spells it.

The cat never blocks your clicks. Anything under it still works.

Right-click the cat icon near the clock to open the settings or quit.

## Build it yourself

You need Rust. This puts the installer in `dist`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

To try puwpet without installing it, use `cargo run --release`.

## License

puwpet is free under the [MIT License](LICENSE). The libraries it uses are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).

## Credits

The idea of a pet that follows the mouse, and many of its moves, came from [PetCursor](https://github.com/DivXPro/PetCursor) and [cat-cursor](https://github.com/brocketdesign/cat-cursor). puwpet has its own drawings and its own code. Neither project is affiliated with puwpet.
