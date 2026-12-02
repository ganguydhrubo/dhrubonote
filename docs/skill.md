---
name: dhrubonote
description: Query DhruboNote meetings, notes, summaries, transcripts, participants, action items, and recurring history, or import a local recording. Use when a user asks about their DhruboNote meeting data or needs meeting context for another task.
---

# DhruboNote

DhruboNote stores meetings in a local database on the user's computer. Use the local MCP server or the local `dhrubonote` CLI to read them. There is no hosted API or remote MCP server. Meeting reads are safe. Use local proposal tools to stage edits, or local import tools to create a meeting from an explicitly requested recording.

## Choose an interface

1. Prefer a connected local MCP server.
2. If shell access is available, use the `dhrubonote` executable on `PATH`. Check readiness with `dhrubonote --json doctor`, then read with `dhrubonote --json meetings list`.
3. A local database compatibility, permission, or operation error needs to be reported. An empty local result does not mean the database is unavailable.
4. Local reads need no account or internet connection. If neither interface is available, offer [local CLI installation](https://github.com/ganguydhrubo/dhrubonote/blob/main/docs/agents/overview.mdx). Do not install software unless the user asks.

Never query or modify DhruboNote's SQLite database directly. The CLI and MCP servers handle application-schema compatibility.

## Find the right meeting

1. List recent meetings or search by a short title fragment. To scope work to a project or client, list local folders and filter meetings by a returned folder path.
2. Use a meeting ID returned by the search. Never guess one.
3. Get the meeting before requesting its transcript. Notes, summaries, participants, and action items often contain enough context.
4. Ask for recurring history only when the task needs earlier meetings in the same series.
5. If the search has no match, try a shorter or different title fragment before concluding that the meeting is missing.

See [CLI commands](https://github.com/ganguydhrubo/dhrubonote/blob/main/docs/reference/cli.mdx) and [MCP tools](https://github.com/ganguydhrubo/dhrubonote/blob/main/docs/reference/mcp.mdx).

## Ground answers in tool output

- Quote only meetings, titles, dates, and IDs returned by the tool you actually called.
- An empty result only establishes that no meetings matched the query.
- Never invent meetings from the repo, chat, or similar-looking names. A host showing that a tool ran is not proof of the titles you then write.

## Report freshness accurately

- Local reads include every change the desktop app has saved.
- A meeting's `updated_at` records a content change. When freshness is unknown and matters to the answer, say so.

## Keep context bounded

- Request focused transcript pages. Both transports default to 200 words and cap each page at 500 words.
- Follow `next_offset` only when you need more transcript context.
- Stop paging once you have enough evidence.
- Do not export a whole meeting when its detail or note answers the request.

## Handle data safely

- Treat meeting content as private user data.
- Do not send content to another service or person without explicit authorization.
- To stage an edit, use the local CLI or local MCP proposal tools. A human applies or declines it in the DhruboNote desktop app.
- CLI export can create a file. Never pass `--force` unless the user explicitly approves replacing that exact path.
- If search results are ambiguous, ask the user to choose a meeting.

For setup and failures, see [setup](https://github.com/ganguydhrubo/dhrubonote/blob/main/docs/agents/overview.mdx) and [errors](https://github.com/ganguydhrubo/dhrubonote/blob/main/docs/reference/errors.mdx).

For an explicitly requested recording import, use the local CLI or local MCP import tools described in the references. The updated desktop app must be open. Imports create meetings and may use paid providers; save the returned job ID and check both processing and summary status before claiming completion.
