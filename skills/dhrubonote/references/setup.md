# Setup

## Local access only

DhruboNote has no account, hosted API, or remote MCP server. Agents read meetings through the local CLI or local MCP server on the computer that holds the DhruboNote database. Local access works offline.

## Local CLI

Use the local CLI with `--json`. Run `dhrubonote --json doctor` to check readiness, then `dhrubonote --json meetings list`.

Open **DhruboNote → Settings → Developers** and select **Install**. Desktop builds from GitHub Releases install:

- macOS: `~/.local/bin/dhrubonote`
- Windows: `%LOCALAPPDATA%\DhruboNote\bin\dhrubonote.exe`

To build from source instead:

```bash
git clone https://github.com/ganguydhrubo/dhrubonote.git
cd dhrubonote
cargo install --locked --path apps/cli
dhrubonote --version
```

Run the DhruboNote desktop app once so its local database exists. The CLI works while the app is closed after that.

Meeting commands read the local database. The CLI still parses `auth` commands and a `--source cloud|auto` option inherited from upstream code, but DhruboNote has no hosted service for them to reach. Leave `--source` at its default, `local`.

Package-manager distribution and standalone release binaries are not available.

Use `--db-path FILE` or `DHRUBONOTE_DB_PATH` only when the database is outside DhruboNote's default application-data location.

## Local MCP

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
