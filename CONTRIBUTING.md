# Contributing to Redline

Thanks for helping! Redline is small on purpose: one crate, no async runtime,
no codegen. Most changes touch one or two files.

## Quick start

```sh
git clone https://github.com/ThomasConway01/redline && cd redline
cargo run -- --demo
```

`--demo` gives you realistic fake data, so you can work on the UI without any
accounts. [docs/HOW_IT_WORKS.md](docs/HOW_IT_WORKS.md) has a map of the code.

## Good first contributions

- **A theme.** Add a `Palette` to `THEMES` in `src/theme.rs`. Check it with `cargo run -- --demo --theme your-id`, in both the overview and history pages.
- **A provider.** Follow [docs/ADDING_A_PROVIDER.md](docs/ADDING_A_PROVIDER.md).
- **Model prices.** Keep `src/pricing.rs` in sync with the public price list, and add a test for each new model.
- **Platform polish.** Linux terminals, macOS details, HiDPI quirks.

## Before you open a PR

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same checks on Windows, macOS and Linux.

## Guidelines

- **Privacy first.** Never log, print or persist tokens, emails or prompts. Screenshots in PRs and docs must use `--demo` or privacy mode.
- **Official sources only.** Use documented APIs, supported CLI commands or local logs. No scraping, no password prompts, nothing that breaks a vendor's terms.
- **Keep the UI thread free.** Network calls and process spawns belong on a background thread. See how `app.rs` spawns fetches.
- **Small dependencies.** Every crate adds compile time and attack surface. Mention new dependencies in the PR description.
- **Tests for parsers.** Every `parse_*` function should have a test with a trimmed, anonymised real response.

## Commit messages

Use the imperative mood with a short summary line, like `Add Cursor provider` or
`Fix weekly reset time in Codex`. Reference issues with `Closes #123`.

## Code of conduct

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
