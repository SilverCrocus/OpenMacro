# Contributing to OpenMacro

OpenMacro’s diary and core tracking are free. This repository builds the independent app. The [store editions](docs/RELEASE.md#australian-store-submissions) share the tracker and have different AI and subscription features. Tell us which edition you used when reporting a problem.

## Ways to help

- **Use it and report what's wrong or missing.** [Open an issue](https://github.com/SilverCrocus/OpenMacro/issues/new/choose). Include the version from **More → About**, how you installed it and steps using sample data. Keep diary files, location, health data, receipts, email codes and keys out of issues. [Report security problems privately](SECURITY.md).
- **Pick up an issue.** Ones labelled [`good first issue`](https://github.com/SilverCrocus/OpenMacro/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22) are small and self-contained; [`help wanted`](https://github.com/SilverCrocus/OpenMacro/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) ones are bigger. Comment on an issue before starting, so two people don't build the same thing.
- **Build something from the [roadmap](docs/ROADMAP.md).** For anything large, open an issue first to agree on the approach.
- **Improve the docs or translations,** or add foods from your country's food composition database.

## Setting up

Install stable Rust and the Dioxus CLI as described in [Development](docs/DEVELOPMENT.md#build-and-test). Run the web preview from your clone.

```bash
git clone https://github.com/SilverCrocus/OpenMacro
cd OpenMacro
rustup target add wasm32-unknown-unknown
dx serve --package openmacro-app --platform web --port 8133 --addr 127.0.0.1 --open false
```

Wait for the build to finish. At `http://127.0.0.1:8133/`, choose **Explore with demo data** for a temporary example diary. Reload to reset it. See [Architecture](docs/ARCHITECTURE.md) for the code layout and [browser checks](docs/DEVELOPMENT.md#browser-checks) for interactive tests.

## Making a change

1. Fork the repository and create a branch.
2. Keep the change focused: one fix or feature per pull request.
3. Add or update tests for logic changes. The maths in `openmacro-core` should always have tests.
4. Run the [local checks](docs/DEVELOPMENT.md#local-checks) that correspond to [CI](.github/workflows/ci.yml). Include the iOS check if you have Xcode. Note anything you could not run.
5. For UI changes, use a [sample diary](docs/STORE_LISTING.md#repeat-the-shoot). Check light and dark appearances on a compact screen. Only attach screenshots that are free of personal information.
6. Open a pull request describing what changed, why, which edition it affects and what you tested.

### Documentation changes

- Add user steps to the [feature guide](docs/FEATURES.md), then link the relevant section from the [guide index](docs/README.md). Use the actual button text and identify the edition when behaviour varies.
- Test commands in a fresh checkout of the branch that readers will have. Link only to files in that branch. Keep account dashboards, signed store packages, local paths and private reviewer instructions out of examples.
- Record submissions and verified availability separately in [Mobile releases](docs/RELEASE.md). Keep earlier release notes tied to their original tag. Preview Markdown, check links and run `git diff --check` before submitting.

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

OpenMacro's code is published under the [PolyForm Noncommercial License 1.0.0](LICENSE). The publisher also prepares app store releases. So that your contribution can go into those releases, by contributing you license it to Hivin Diyagama under the [MIT License](https://opensource.org/license/mit), and agree that it may be published under OpenMacro's licence.
