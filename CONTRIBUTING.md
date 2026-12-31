# Contributing to puwpet

Bug reports, translation fixes and small pull requests are welcome. New here? Look for issues labelled [good first issue](https://github.com/erikpuw/puwpet/labels/good%20first%20issue).

puwpet is free. The code in this repository is under the MIT License, and puw3D-engine is not part of it. All contributions are voluntary and unpaid.

Please open an issue before you add a new pet or change how an existing pet looks or moves. The six current pets and their designs are settled, and puwpet is kept small and light on purpose.

For a security problem, follow [SECURITY.md](SECURITY.md) and do not open a public issue.

## Build

The code here does not build on its own. puwpet draws with puw3D-engine, which is private, so we build and test every change ourselves before we merge it.

## Code

- Add a test when you fix a bug or change behaviour.
- Keep graphics and memory use low. Avoid extra GPU passes, redundant `SetWindowPos` calls or resources kept alive while idle.
- User-facing text supports six languages (English, Vietnamese, Simplified Chinese, Japanese, Korean and Thai) in `src/words.rs` and `installer/src/words.rs`. Say in the pull request if you need help with a language.
- Remove unused code and helper functions before opening a pull request.

## Pull requests

1. Fork the repository and branch from `main`.
2. Keep each pull request to one change.
3. Describe what changed and why.
4. Leave the version number alone. It is raised at release time.

Contributions are released under the [MIT License](LICENSE).
