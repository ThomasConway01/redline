# Redline for AI agents (MCP)

Your coding agent burns through the same limits you do. With Redline's **MCP server**, Claude Code, Codex, Cursor,
VS Code, Claude Desktop and any other [Model Context Protocol](https://modelcontextprotocol.io) client can check
how much headroom is left **before** starting a long task, and tell you when a limit resets.

```
You:    Refactor the payments module and update all the tests.
Agent:  (calls get_usage_limits) Your Claude 5-hour session is at 91% and resets in 36 min.
        This refactor is large; want me to plan it now and start after the reset?
```

- No API key, no account, no network server: it runs as `redline mcp` over stdio.
- It doesn't need the Redline window open or the local API on.
- Read-only. No e-mails, tokens or organisation names are ever returned.

---

## Setup

You need Redline installed (see the [README](../README.md#get-started-in-60-seconds)). In the commands below, replace
`redline` with the full path to the binary if it isn't on your `PATH`:

| OS | Typical path |
|---|---|
| Windows | `C:\Tools\Redline\Redline.exe` (wherever you unzipped it). In JSON files, double each backslash. |
| macOS | `/Applications/Redline.app/Contents/MacOS/redline` |
| Linux | `~/.local/bin/redline` or wherever you extracted it |

### Claude Code

```sh
claude mcp add redline -- redline mcp
```

Add `--scope user` to make it available in every project.

### OpenAI Codex CLI

```sh
codex mcp add redline -- redline mcp
```

or in `~/.codex/config.toml`:

```toml
[mcp_servers.redline]
command = "redline"
args = ["mcp"]
```

### Cursor

`~/.cursor/mcp.json` (all projects) or `.cursor/mcp.json` (one project):

```json
{
  "mcpServers": {
    "redline": { "command": "redline", "args": ["mcp"] }
  }
}
```

### VS Code (GitHub Copilot agent mode)

`.vscode/mcp.json`:

```json
{
  "servers": {
    "redline": { "type": "stdio", "command": "redline", "args": ["mcp"] }
  }
}
```

### Claude Desktop

Settings → Developer → Edit Config, then add:

```json
{
  "mcpServers": {
    "redline": { "command": "redline", "args": ["mcp"] }
  }
}
```

### Windsurf, Gemini CLI, Zed, Cline and others

They all use the same shape: command `redline`, arguments `["mcp"]`, transport stdio.
Windsurf: `~/.codeium/windsurf/mcp_config.json`. Gemini CLI: `~/.gemini/settings.json` (`mcpServers`).

### Try it without an account

`redline mcp --demo` serves simulated data, which is handy for testing a client config.

---

## Tools

### `get_usage_limits`

Live rate-limit usage for every tool: percent used, percent left and reset time for each 5-hour, weekly and per-model window.

| Argument | Type | Description |
|---|---|---|
| `provider` | `"claude"` \| `"codex"` \| `"antigravity"` | Optional. Only this tool. |

Returns a readable summary for the model plus the same JSON as the [`/v1/usage` API](API.md#response-format) in `structuredContent`:

```
- Claude (Max 20x): Session 68% used, resets in 1h 41m; Weekly · all models 41% used, resets in 4d 4h; Weekly · Opus 57% used, resets in 4d 4h
- Codex (Pro): Session 34% used, resets in 2h 10m; Weekly 22% used, resets in 2d 9h
- Antigravity (Ultra): Gemini · Session 91% used, resets in 36m; Gemini · Weekly 47% used, resets in 1d 4h; Claude & GPT · Session 12% used, …
```

### `get_usage_history`

Token usage from the local Claude Code and Codex logs: totals, tokens per day, top models and the estimated cost at public API prices.

| Argument | Type | Description |
|---|---|---|
| `days` | integer, 1–365 | Optional. Days back including today. Default 7. |

Results are cached briefly (30 s for limits, 60 s for history), so agents can call them freely.

---

## Teach your agent when to use it

Add a line like this to your `CLAUDE.md`, `AGENTS.md` or Cursor rules:

```markdown
Before starting a task that will take many steps, call the redline `get_usage_limits` tool.
If any limit is above 85%, tell me the reset time and suggest a smaller first step.
```

---

## Troubleshooting

| Problem | Fix |
|---|---|
| The client says the server failed to start | Use the full path to the binary. On Windows, double backslashes in JSON: `"C:\\Tools\\Redline\\Redline.exe"`. |
| A tool shows `signed out` | Sign in once with that tool's CLI (`claude`, `codex login`, `agy login`) or through the Redline app. |
| Want to see what it sends | Run `redline mcp` in a terminal and paste `{"jsonrpc":"2.0","id":1,"method":"tools/list"}`. Logs go to stderr; stdout is pure JSON-RPC. |

Protocol details: JSON-RPC 2.0 over newline-delimited stdio; protocol versions `2025-11-25`, `2025-06-18`, `2025-03-26` and `2024-11-05`;
capabilities: `tools`. Source: [`src/headless.rs`](../src/headless.rs).

Questions or a client that doesn't work? Ask in [Discord](https://discord.gg/R6eGdTGpnB).
