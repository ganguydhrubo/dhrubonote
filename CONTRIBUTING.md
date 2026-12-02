# Contributing to DhruboNote

Thanks for helping out! Bug reports, ideas and pull requests are all welcome.

## Reporting bugs and ideas

- Bugs: [open an issue](https://github.com/ganguydhrubo/dhrubonote/issues/new) with your DhruboNote version (Settings → General), platform, and steps to reproduce.
- Ideas and questions: [Discussions](https://github.com/ganguydhrubo/dhrubonote/discussions).
- Security problems: see [SECURITY.md](SECURITY.md).

## Development setup

```sh
git clone https://github.com/ganguydhrubo/dhrubonote.git
cd dhrubonote/apps/desktop-gpui
cargo run --locked
```

- Rust toolchains are pinned in `rust-toolchain.toml` (shared crates) and `apps/desktop-gpui/rust-toolchain.toml` (desktop app); rustup installs them automatically.
- Windows needs Visual Studio Build Tools with the C++ workload. macOS needs Xcode 26.
- Debug builds keep their data in `~/.dhrubonote-gpui-sandbox` (Windows: `%USERPROFILE%\.dhrubonote-gpui-sandbox`), separate from an installed copy.

## Before you open a pull request

From `apps/desktop-gpui`:

```sh
cargo fmt --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets --no-deps -- -D warnings
```

From the repository root:

```sh
python3 scripts/check-branding.py
python3 -m unittest discover -s apps/desktop-gpui/packaging
```

CI runs the same checks. Keep pull requests focused, describe what changed and why, and add a test for behavior you fix.

## Releasing (maintainers)

1. Bump `release-version.json` and add `packages/changelog/content/desktop/<version>.md`.
2. Merge to `main`, then tag: `git tag v<version> && git push origin v<version>`.
3. The **Release** workflow builds, signs the update packages and publishes the GitHub Release.

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE). See [LICENSING.md](LICENSING.md).
