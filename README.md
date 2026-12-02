<div align="center">

<img width="110" src=".github/assets/icon-256.png" alt="DhruboNote icon" />

<h1>DhruboNote</h1>

<p>
  <b>Private AI meeting notes. No bot joins your call.</b>
  <br />
  Local-first · Bring your own AI · Windows &amp; macOS · Open source (MIT)
</p>

<p>
  <a href="https://github.com/ganguydhrubo/dhrubonote/releases/latest"><b>Download</b></a>
  &nbsp;•&nbsp;
  <a href="docs/">Docs</a>
  &nbsp;•&nbsp;
  <a href="https://github.com/ganguydhrubo/dhrubonote/issues">Report a bug</a>
  &nbsp;•&nbsp;
  <a href="https://github.com/ganguydhrubo/dhrubonote/discussions">Discussions</a>
</p>

<p>
  <a href="https://github.com/ganguydhrubo/dhrubonote/actions/workflows/ci.yml"><img src="https://github.com/ganguydhrubo/dhrubonote/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/ganguydhrubo/dhrubonote/actions/workflows/security.yml"><img src="https://github.com/ganguydhrubo/dhrubonote/actions/workflows/security.yml/badge.svg" alt="Security" /></a>
  <a href="https://github.com/ganguydhrubo/dhrubonote/releases/latest"><img src="https://img.shields.io/github/v/release/ganguydhrubo/dhrubonote?color=1E2A6E" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-black" alt="MIT license" /></a>
</p>

<img width="100%" src=".github/assets/social-preview.png" alt="DhruboNote" />

</div>

## Why DhruboNote

Dhrubo (ধ্রুব) means the pole star: the one point in the night sky that stays still so you can find your way. DhruboNote does the same for meetings. It listens, writes things down, and keeps your notes in one steady place on your computer.

- **No bot joins your call.** DhruboNote records your device's audio directly. Nothing shows up in the participant list.
- **Your data stays on your computer.** Notes, transcripts and summaries live in a local SQLite database. Recordings and attachments are plain files. Export to Markdown any time.
- **Bring your own AI.** Use your own API key (OpenAI, Anthropic, Google Gemini, Groq, Deepgram, AssemblyAI, OpenRouter, Mistral and many more) or a local model server such as Ollama or LM Studio. On Apple Silicon Macs, transcription can run fully on-device.
- **Everything included, free.** Dictation, templates, automations, custom dictionary, AI summaries and chat. No account, no subscription, no trial.
- **Open source.** MIT licensed. Read it, fork it, build it yourself.

## Features

| | |
| --- | --- |
| 🎙️ **Meeting capture** | Records mic + system audio for Zoom, Google Meet, Teams, Slack huddles and more, with live transcription. |
| 📝 **Smart notes** | Type your own memo during the call; DhruboNote merges it with the transcript into a clean summary. |
| 🧩 **Templates** | Choose how summaries are written: stand-ups, sales calls, interviews, 1:1s, or your own. |
| 💬 **Chat with your meetings** | Ask questions across all your notes and transcripts. |
| ⚡ **Automations & webhooks** | Run actions when a meeting ends and send results to your own tools. |
| 🗣️ **Dictation** | Hold a shortcut and talk; text appears wherever your cursor is. |
| 📅 **Calendar** | Apple Calendar on macOS: upcoming meetings and one-click recording. |
| 🔌 **CLI & MCP** | A local command-line tool and MCP server so AI agents can read your notes. |
| 🔒 **Privacy controls** | App lock, local storage, and no analytics or crash reporting unless you build them in. |

## Install

Download the latest version from **[GitHub Releases](https://github.com/ganguydhrubo/dhrubonote/releases/latest)**.

| Platform | File |
| --- | --- |
| Windows 10/11 (64-bit) | `DhruboNote_<version>_x64-setup.exe` |
| macOS 15+ on Apple Silicon (M1–M4) | `DhruboNote_<version>_aarch64.dmg` |
| macOS 15+ on Intel | `DhruboNote_<version>_x64.dmg` |

> These builds are not code-signed yet.
> **Windows:** if SmartScreen appears, click **More info → Run anyway**.
> **macOS:** drag the app to Applications, then right-click it and choose **Open** the first time (or go to System Settings → Privacy & Security → **Open Anyway**).

DhruboNote updates itself from GitHub Releases.

## Get started

1. Install and open DhruboNote. On macOS, allow microphone and system-audio access when asked.
2. Open **Settings → Transcription** and choose a provider. Paste your API key, or on an Apple Silicon Mac pick an on-device model.
3. Open **Settings → Intelligence** and choose a model for summaries and chat: your own key, or a local server like Ollama.
4. Start a meeting, press **Record**, and take notes as usual. When the meeting ends, DhruboNote writes the summary.

More guides are in [`docs/`](docs/).

## Build from source

The desktop app is a native Rust app built with [GPUI](https://www.gpui.rs/). It has its own Cargo workspace and toolchain pin.

```sh
git clone https://github.com/ganguydhrubo/dhrubonote.git
cd dhrubonote/apps/desktop-gpui
cargo run --locked
```

Requirements: Rust (installed automatically from `rust-toolchain.toml` by rustup); on Windows, Visual Studio Build Tools with the C++ workload; on macOS, Xcode 26.

## Repository map

| Path | What it is |
| --- | --- |
| `apps/desktop-gpui/` | The DhruboNote desktop app (Rust + GPUI) and its packaging |
| `apps/cli/` | `dhrubonote` command-line tool and local MCP server |
| `crates/` | Shared Rust crates: audio, transcription, storage, export, updater… |
| `docs/` | User documentation |
| `.github/workflows/` | CI, security checks, and release automation |

## CI/CD

- **CI** (`ci.yml`): branding and license checks, packaging tests, shared-crate tests, and desktop builds on macOS (fmt, tests, clippy) and Windows (build, clippy).
- **Security** (`security.yml`): secret scanning (gitleaks), Rust dependency advisories (cargo-audit), and a workflow audit (zizmor). Also runs weekly.
- **Release** (`release.yml`): pushing a tag like `v1.0.0` builds the Windows installer and both macOS disk images, signs the update packages, and publishes a GitHub Release with an update manifest.

## License and credits

DhruboNote is released under the [MIT License](LICENSE).

DhruboNote is an independent fork of [Anarlog](https://github.com/fastrepl/anarlog), the MIT-licensed meeting notepad by Fastrepl, Inc. The original copyright notice is kept in [LICENSE](LICENSE), and [NOTICE.md](NOTICE.md) lists what changed and the third-party components. DhruboNote is not affiliated with or endorsed by Fastrepl.
