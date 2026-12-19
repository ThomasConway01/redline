# Security policy

Redline runs on machines that hold credentials for AI services, so we take
security seriously.

## What Redline does with credentials

- **Claude:** reads the OAuth access token that Claude Code stores on disk (or in the macOS Keychain) at request time, and sends it only to `api.anthropic.com`. It is never written, logged or cached by Redline.
- **Codex** and **Antigravity:** Redline never reads their tokens. It asks their official CLIs for usage.
- **Sign-in:** handled entirely by the vendors' CLIs in a visible terminal.
- **Network:** the only hosts contacted are `api.anthropic.com` and whatever the vendor CLIs contact themselves. There is no telemetry.

## Supported versions

Security fixes go into the latest release.

## Reporting a vulnerability

Please **do not open a public issue**. Report it privately through
[GitHub Security Advisories](https://github.com/ThomasConway01/redline/security/advisories/new).

Include steps to reproduce and the impact. You can expect an acknowledgement
within a few days. Once a fix ships we'll credit you, unless you'd rather stay
anonymous.
