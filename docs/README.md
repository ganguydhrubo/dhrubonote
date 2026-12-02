# DhruboNote documentation

This Mintlify project lives in [`docs/`](https://github.com/ganguydhrubo/dhrubonote/tree/main/docs) of the DhruboNote repository. There is no hosted docs site; read the pages on GitHub or preview them locally.

## Local preview

Install the Mintlify CLI, then run it from this directory:

```bash
npm install --global mint
cd docs
mint dev
```

Update `docs.json` whenever a page is added, moved, or removed. Keep CLI and MCP reference content aligned with `apps/cli/src/cli.rs` and `apps/cli/src/mcp.rs`. Mintlify publishes the custom agent skill from `skill.md`; keep it aligned with `../skills/dhrubonote/`.

Before deploying, run:

```bash
mint validate
mint broken-links --check-anchors --check-redirects
```
