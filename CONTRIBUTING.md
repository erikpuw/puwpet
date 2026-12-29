# Contributing to puwpet

Bug reports, translation fixes and small pull requests are welcome. New here? Look for issues labelled [good first issue](https://github.com/erikpuw/puwpet/labels/good%20first%20issue).

puwpet is a free, open-source project under the MIT License. All contributions are voluntary and unpaid.

Please open an issue before you add a new pet or change how an existing pet looks or moves. The six current pets and their designs are settled, and puwpet is kept small and light on purpose.

For a security problem, follow [SECURITY.md](SECURITY.md) and do not open a public issue.

## Build

puwpet only builds on Windows. You need:

- [Rust](https://rustup.rs) stable with the MSVC toolchain (`x86_64-pc-windows-msvc`)
- Visual Studio Build Tools with the "Desktop development with C++" workload

```powershell
git clone https://github.com/erikpuw/puwpet.git
cd puwpet
cargo build --release
target\release\puwpet.exe
```

Quit any running copy from the tray icon first. Windows cannot replace an exe that is in use.

To build the installer into `dist\`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/package.ps1
```

## Test

Run this before you open a pull request:

```powershell
cargo test --workspace --locked
```

`--workspace` matters: plain `cargo test` skips the installer's tests.

GitHub Actions runs the tests and builds the installer for every pull request.

## Code

- Add a test when you fix a bug or change behaviour.
- Keep graphics and memory use low. Avoid extra GPU passes, redundant `SetWindowPos` calls or resources kept alive while idle.
- User-facing text supports six languages (English, Vietnamese, Simplified Chinese, Japanese, Korean and Thai) in `src/words.rs` and `installer/src/words.rs`. Say in the pull request if you need help with a language.
- Remove unused code and helper functions before opening a pull request.

## Pull requests

1. Fork the repository and branch from `main`.
2. Keep each pull request to one change.
3. Describe what changed and how you tested it. Add screenshots or a short clip for visual changes, and note memory or GPU numbers for performance changes.
4. Leave the version number alone. It is raised at release time.

Contributions are released under the [MIT License](LICENSE).
