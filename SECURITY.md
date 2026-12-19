# Security policy

Redline runs on machines that hold credentials for AI services, so we take
security seriously.

## What Redline does with credentials

- **Claude:** reads the OAuth access token that Claude Code stores on disk (or in the macOS Keychain) at request time, and sends it only to `api.anthropic.com`. It is never written, logged or cached by Redline.
- **Codex** and **Antigravity:** Redline never reads their tokens. It asks their official CLIs for usage.
- **Sign-in:** handled entirely by the vendors' CLIs in a visible terminal.
- **Network:** the only hosts contacted are `api.anthropic.com` and whatever the vendor CLIs contact themselves. There is no telemetry.

## Local API and MCP server

- The **local API** is off by default. When on, it binds `127.0.0.1` only, is read-only (apart from a rate-limited refresh), never returns tokens, e-mail addresses or organisation names, rejects requests whose `Host` header isn't a loopback name (DNS-rebinding protection), and sends no CORS headers.
- The **MCP server** (`redline mcp`) talks only over stdin/stdout to the program that started it, and returns the same privacy-safe data.
- Anything that could expose more than that, or let a web page or another user on the machine trigger actions, is in scope for a report.

## Supported versions

Security fixes go into the latest release.

## Reporting a vulnerability

Please **do not open a public issue** or post it in the community Discord. Report it privately through
[GitHub Security Advisories](https://github.com/ThomasConway01/redline/security/advisories/new).

Include steps to reproduce and the impact. You can expect an acknowledgement
within a few days. Once a fix ships we'll credit you, unless you'd rather stay
anonymous.
