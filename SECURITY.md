# Security policy

## Reporting a vulnerability

Please report security issues privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. Do not open a public issue for a vulnerability.

Include the affected version, your platform (Windows or macOS), steps to reproduce, and the impact you expect. You should get a reply within a few days.

## Supported versions

Only the latest release on [GitHub Releases](https://github.com/ganguydhrubo/dhrubonote/releases/latest) receives security fixes. The app updates itself from there.

## How DhruboNote handles your data

- Notes, transcripts, summaries, recordings and attachments are stored on your computer.
- Audio and text are sent only to the AI providers you configure, using your own API keys. With on-device models or a local server, nothing leaves your computer.
- API keys are kept in the operating system's secure store (Windows Credential Manager / DPAPI, macOS Keychain).
- Release builds include no analytics or crash reporting.
- Update packages are signed and verified against DhruboNote's public key before they install.
