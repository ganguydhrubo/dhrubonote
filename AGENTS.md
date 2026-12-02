# Overview

DhruboNote is a local-first AI meeting notepad for Windows and macOS. Read the nearest `AGENTS.md` before changing a component.

- `apps/desktop-gpui/`: native Rust desktop app on GPUI, with its own Cargo workspace, lockfile, `rust-toolchain.toml`, locales (`locales/*/messages.po`) and packaging (`packaging/`).
- `apps/cli/`: Rust CLI/TUI and local MCP server (`dhrubonote-cli` package, `dhrubonote` binary), bundled inside the desktop app.
- `crates/`: shared Rust crates. `crates/db-app` owns the SQLite schema and migrations.
- `docs/`: user documentation.

The product has no hosted backend: no sign-in, billing, CloudSync, sharing or hosted AI. Cloud code paths left in the source stay inactive because no cloud configuration is compiled in; do not re-enable them. `account::is_pro` is always true so every local feature is unlocked; hosted paths check `is_paid`, which stays false.

## Checks

- Desktop app (`apps/desktop-gpui`): `cargo fmt --check`, `cargo test --locked --workspace`, `cargo clippy --locked --workspace --all-targets --no-deps -- -D warnings`.
- Shared crates (root): `cargo fmt --all --check`, `cargo test --locked -p <crate>`.
- Repository: `python3 scripts/check-branding.py`, `python3 -m unittest discover -s apps/desktop-gpui/packaging`.

`.github/workflows/` is the source of truth for CI, security and release commands.

## Rules

- Keep the MIT `LICENSE` copyright notice, `NOTICE.md`, and every `PROVENANCE.md` unchanged in meaning. Never add the upstream `enterprise/` code or other commercially licensed code.
- Upstream brand names must only appear in license, notice and provenance files (`scripts/check-branding.py` enforces this).
- New SQLite migrations must be additive and downgrade-safe.
- Do not write comments unless the code is non-obvious; explain why, not what.
