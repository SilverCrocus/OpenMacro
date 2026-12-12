# Contributing to OpenMacro

Thanks for helping! OpenMacro is a free nutrition coach built in the open, and contributions of every size are welcome: bug reports, ideas, food data fixes, docs, design and code.

## Ways to help

- **Use it and report what's wrong or missing.** [Open an issue](https://github.com/SilverCrocus/OpenMacro/issues/new/choose). Use synthetic examples. Keep diary files, personal data, location details and keys out of issues. [Report security problems privately](SECURITY.md).
- **Pick up an issue.** Ones labelled [`good first issue`](https://github.com/SilverCrocus/OpenMacro/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) are small and self-contained; [`help wanted`](https://github.com/SilverCrocus/OpenMacro/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) ones are bigger. Comment on an issue before starting, so two people don't build the same thing.
- **Build something from the [roadmap](docs/ROADMAP.md).** For anything large, open an issue first to agree on the approach.
- **Improve the docs or translations,** or add foods from your country's food composition database.

## Setting up

You need Rust (stable) and the Dioxus CLI 0.7 (`cargo install dioxus-cli --version 0.7.10`). Then:

```bash
git clone https://github.com/SilverCrocus/OpenMacro
cd OpenMacro
cargo test
dx serve --package openmacro-app --platform web
```

The web preview is the fastest way to work on the UI; tap **Explore with demo data** for a filled-in account. Reloading resets the diary. See [Development](docs/DEVELOPMENT.md) for Android and iPhone builds and [Architecture](docs/ARCHITECTURE.md) for the code layout.

## Making a change

1. Fork the repository and create a branch.
2. Keep the change focused: one fix or feature per pull request.
3. Add or update tests for logic changes. The maths in `openmacro-core` should always have tests.
4. Before pushing, run the same checks as CI:

   ```bash
   cargo fmt --all --check
   python3 -m unittest discover -s scripts
   cargo clippy --all-targets -- -D warnings
   cargo test
   cargo check -p openmacro-app --target wasm32-unknown-unknown
   ```

5. On a Mac with Xcode, also run the [iOS check](docs/DEVELOPMENT.md#build-and-test). CI runs it for every pull request.
6. Open a pull request saying what changed, why and what you tested. Use a [sample diary](docs/STORE_LISTING.md#repeat-the-shoot) for UI screenshots. Check light and dark appearances on a compact screen.

## Style

- Match the code around you: its naming, comment density and idioms.
- Comments explain *why*, not what.
- Write UI text in plain language a non-technical person understands, in sentence case.
- Algorithms are documented in [docs/ALGORITHMS.md](docs/ALGORITHMS.md). Update it when you change one.

## Clean-room rule

OpenMacro is an independent, clean-room project. **Never contribute code, assets, text or data copied from another app**, including decompiled or reverse-engineered code, icons, screenshots and proprietary food databases. Describe behaviour in your own words, build from public science and openly licensed data, and say where data comes from. Pull requests that don't follow this can't be accepted.

## Conduct

Be kind and constructive. This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Licence

OpenMacro's code is published under the [PolyForm Noncommercial License 1.0.0](LICENSE), and app store distribution is planned. So that your contribution can go into those releases, by contributing you license it to Hivin Diyagama under the [MIT License](https://opensource.org/license/mit), and agree that it may be published under OpenMacro's licence.
