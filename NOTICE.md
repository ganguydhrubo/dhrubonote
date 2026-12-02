# Notice

DhruboNote is a fork of **Anarlog** (https://github.com/fastrepl/anarlog), the open-source meeting notepad by Fastrepl, Inc., taken at commit `064831b2132440434c2dbc60260ae100a8d87d52` (2 December 2026).

The original work is licensed under the MIT License, and its copyright notice is kept unchanged in [LICENSE](LICENSE):

> Copyright (c) 2023-present Fastrepl, Inc.

DhruboNote is maintained by Dhrubo (https://github.com/ganguydhrubo). It is not affiliated with, sponsored by, or endorsed by Fastrepl, Inc. "Anarlog" and related names and logos belong to their owners and are not used to identify this product.

## What changed in the fork

- New name, logo, icons, installer art, color palette and documentation.
- The commercially licensed `enterprise/` directory and its license file were **not** included. No part of DhruboNote uses or depends on that code.
- The upstream company's hosted services are not used: no account sign-in, billing, cloud sync, sharing, teams, hosted transcription or hosted AI. Every feature that runs on the user's own computer is available without an account.
- On-device model downloads come from the original publishers on Hugging Face; updates come from this repository's GitHub Releases, signed with DhruboNote's own key.
- The web, mobile, watch, API and billing apps from the upstream monorepo were removed.

## Code ported from Char

Some crates contain code that Fastrepl, Inc. originally published in its earlier product, Char (GPL-3.0-or-later), and later authorized for distribution under the MIT license as part of Anarlog. The per-crate `PROVENANCE.md` files record the source revision and that authorization, and are kept unchanged.

## Third-party components

Third-party code and binaries keep their own licenses. Notable bundled components:

| Component | License | Where |
| --- | --- | --- |
| sqlite-sync (CloudSync extension), SQLite Cloud, Inc. | Apache-2.0 | `crates/cloudsync/vendor/cloudsync/` (license shipped as `sqlite-sync-LICENSE.txt`) |
| GPUI, Zed Industries | Apache-2.0 | Cargo dependency |
| Rust crates from crates.io | Their own licenses (mostly MIT/Apache-2.0) | `Cargo.lock`, `apps/desktop-gpui/Cargo.lock` |

Optional models that users choose to download (Whisper, Parakeet, Llama 3.2, Gemma 3 and others) are fetched from their publishers at run time and are covered by their publishers' licenses.
