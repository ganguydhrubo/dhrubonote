# Licensing

All of DhruboNote is distributed under the [MIT License](LICENSE). The original copyright notice from the upstream project (Anarlog, by Fastrepl, Inc.) is kept in that file, as the MIT License requires. See [NOTICE.md](NOTICE.md) for attribution and what changed in the fork.

## Rules for contributions

- Contributions must be distributable under the MIT License.
- Do not add code from the upstream project's `enterprise/` directory or any other commercially licensed or source-available code. CI fails if an `enterprise/` directory or `LICENSE.enterprise` file appears.
- Do not add AGPL, GPL, SSPL or unknown-license material.
- When you copy third-party code or binaries, record the upstream repository, exact revision, license and copyright holder in a `PROVENANCE.md` next to it, and keep the original license and notices.
- Never commit credentials, signing keys or personal data. CI runs a secret scan on every push.

Third-party components keep their original licenses, listed in [NOTICE.md](NOTICE.md).
