# Building Redline

Redline is a plain Cargo project. You need **Rust 1.95 or newer**. Get it from
[rustup.rs](https://rustup.rs).

```sh
git clone https://github.com/ThomasConway01/redline
cd redline
cargo run --release
```

The binary ends up in `target/release/` as `redline.exe` on Windows and `redline` elsewhere.

## Windows

- Install the **Visual Studio Build Tools** with the *Desktop development with C++* workload. rustup offers to do this for you.
- `cargo build --release` builds a GUI app with no console window and with the icon and version info embedded (see `build.rs`).
- ARM64: `rustup target add aarch64-pc-windows-msvc`, then `cargo build --release --target aarch64-pc-windows-msvc`.

## macOS

- Install the Xcode command-line tools: `xcode-select --install`.
- `cargo build --release` builds for your Mac's architecture.
- To make a double-clickable app:

  ```sh
  ./scripts/bundle-macos.sh             # → target/Redline.app
  open target/Redline.app
  ```

- Universal (Apple Silicon + Intel) build, as CI does it:

  ```sh
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release --target aarch64-apple-darwin
  cargo build --release --target x86_64-apple-darwin
  ./scripts/bundle-macos.sh universal
  ```

The bundle is ad-hoc signed. To distribute it to other people without the
Gatekeeper prompt you need an Apple Developer ID and notarization, which is not
set up in CI yet.

## Linux

Install the windowing and TLS headers first:

```sh
# Debian / Ubuntu
sudo apt install build-essential pkg-config libssl-dev libxkbcommon-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
# Fedora
sudo dnf install gcc pkg-config openssl-devel libxkbcommon-devel libxcb-devel
```

Both X11 and Wayland work.

## Useful flags while developing

```sh
cargo run -- --demo                       # fake data, no accounts needed
cargo run -- --demo --theme nord          # try a theme
cargo run -- --demo --page history        # jump to a page
cargo run -- --demo --screenshot out.png  # render one frame to a PNG and exit
```

`python scripts/screenshots.py` regenerates every image in `docs/images`
(pages, theme gallery, theme GIF and the social preview card) from `--demo`
data with an empty temporary config. It needs Pillow.
`python scripts/make_icon.py` re-renders the app icon and the Stream Deck images.

Set `REDLINE_CONFIG_DIR=/some/folder` to run with a separate config (handy for
testing custom themes without touching your own settings).

## Stream Deck plugin

```sh
python scripts/pack_streamdeck.py      # writes target/Redline.streamDeckPlugin
```

See [integrations/streamdeck](../integrations/streamdeck) for linking the
plugin folder during development.

## Releasing

1. Bump `version` in `Cargo.toml` and add a section to `CHANGELOG.md`.
2. Commit, then tag and push: `git tag v0.2.0 && git push origin v0.2.0`.
3. The **Release** workflow builds Windows (x64, ARM64), macOS (universal `.dmg`), Linux and the Stream Deck plugin, writes `SHA256SUMS.txt`, and publishes a GitHub Release with that changelog section as the notes.

If GitHub-hosted runners aren't available, **Release (self-hosted Windows)** (`release-selfhosted.yml`) builds,
tests and attaches the Windows builds and the Stream Deck plugin to an existing release from a maintainer's
Windows machine. It runs only when started by hand. Register an ephemeral runner with the label `redline-local`
(GitHub → Settings → Actions → Runners → New self-hosted runner, adding `--labels redline-local --ephemeral` to
`config.cmd`), start it with `run.cmd`, then run
`gh workflow run release-selfhosted.yml -f tag=vX.Y.Z`. The runner takes that one job and removes itself.
