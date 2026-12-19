# Copilot instructions for Redline

Read [AGENTS.md](../AGENTS.md) first: it has the code map, commands and rules. The essentials:

- Rust 2024, MSRV 1.95, egui/eframe 0.38. One crate, no async runtime. `cargo fmt` uses `max_width = 140`.
- Before finishing: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- See UI changes with `cargo run -- --demo` (simulated data, no accounts).
- Never log or expose tokens, e-mails, organisation names or home paths. Use demo data in tests, screenshots and docs.
- Network, process and disk work runs on background threads, never the UI thread.
- Per-provider data is `[T; PROVIDERS]` indexed by `ProviderId::index()`.
- The local API (`src/api.rs`) is versioned under `/v1/`: add fields, don't rename or remove. Keep `docs/API.md` and `docs/openapi.yaml` in sync.
- UI text: plain British English, no emoji.
