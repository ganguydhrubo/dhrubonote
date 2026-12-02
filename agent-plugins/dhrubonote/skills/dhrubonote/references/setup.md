# Setup

## Choose local or Cloud access

On the user's computer, prefer the local CLI or local MCP. Local access works without Cloud login, a Pro subscription, or completed Cloud Sync. On a remote agent without that database, connect Cloud MCP through OAuth.

Cloud Sync is encrypted. **Cloud API & Connectors** separately uploads readable snapshots after explicit opt-in. Its upload state is independent of Cloud Sync; OAuth does not decrypt synced data.

## Cloud MCP

The DhruboNote plugin connects to the hosted server:

```text
https://api.dhrubonote.invalid/mcp
```

Cloud access needs Pro access through a personal plan or an eligible paid Pro workspace membership. In the desktop app, open **Settings → Developers → Cloud API & Connectors**, review the disclosure, and enable it. Wait for meeting snapshots to upload. Use the host's connection control to sign in and approve OAuth; some MCP hosts prompt on first cloud tool use. No cloud API key or local CLI is required for Cloud reads. Installing the skill alone does not create an account connection.

## Local CLI

Prefer the local CLI with `--json` when its database is available, including when Cloud MCP is connected. Run `dhrubonote --json doctor` to check readiness, then `dhrubonote --json meetings --source local list`.

Open **DhruboNote → Settings → Developers** and select **Install**. Direct-download builds install:

- macOS and Linux (DEB / AppImage): `~/.local/bin/dhrubonote`
- Windows: `%LOCALAPPDATA%\DhruboNote\bin\dhrubonote.exe`

The Mac App Store build does not bundle CLI installation. Build from source instead.

To build from source instead:

```bash
git clone https://github.com/ganguydhrubo/dhrubonote.git
cd dhrubonote
cargo install --locked --path apps/cli
dhrubonote --version
```

Run the DhruboNote desktop app once so its local database exists. The CLI works while the app is closed after that.

Cloud sign-in does not require a graphical session on the DhruboNote machine. Run `dhrubonote auth login`, open the printed URL in any browser, and paste the copied callback URL into the CLI prompt. Confirm the session with `dhrubonote auth status`. With `--json`, the login URL is printed to stderr and the callback is read from stdin.

After login, `dhrubonote --json meetings --source cloud list` reads the same hosted snapshots as Cloud MCP. `--source auto` uses the local database when it exists and Cloud only when it does not. It does not fall back for an empty search or a database error, and does not check sync or snapshot freshness. Use an explicit `--source local` or `--source cloud` to keep related reads on the same source.

On Flatpak, the host command is `dhrubonote-cli`. On DEB, AppImage, macOS, Windows, and Settings-installed builds, the command is `dhrubonote`.

Homebrew, standalone release binaries, and Windows package-manager distribution are not yet available.

Use `--db-path FILE` or `DHRUBONOTE_DB_PATH` only when the database is outside DhruboNote's default application-data location.

## Optional local MCP

For an agent with local MCP support, start the stdio server yourself:

```bash
dhrubonote mcp
```

A generic client configuration is:

```json
{
  "mcpServers": {
    "dhrubonote": {
      "command": "dhrubonote",
      "args": ["mcp"]
    }
  }
}
```

Restart the client after changing its MCP configuration. The marketplace plugin does not start this server.
