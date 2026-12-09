# Voyager

A portable, zero-footprint desktop file explorer: a single Rust binary built on
[egui](https://github.com/emilk/egui), with no webview.

The project is being rewritten from Tauri + SolidJS to egui and is currently a
proof of concept. The earlier Tauri version lives in the git history and on the
[Releases](https://github.com/axunion/voyager/releases) page.

## Features

- Directory listing with sizes, symlink markers, and a virtualized list
- Filesystem roots (drives / volumes) in a side panel
- Editable path field, up button, and a name filter

## Design principles

- **Zero persistence by default.** No caches, history, or settings are written
  to OS locations; all state lives in memory and dies with the process. The only
  sanctioned exception is an opt-in settings file next to the executable
  (planned, not yet implemented in the egui version).
- **No OS clipboard.** File operations never touch the system clipboard.
- **No content display.** File-type icons only — no previews or thumbnails.

## Development

Requires [Rust](https://www.rust-lang.org/tools/install).

```sh
cargo run               # run the app
cargo build --release   # build the release binary
```

Quality checks:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

CI builds a Windows `voyager.exe` on every push and uploads it as a workflow
artifact.

Conventions and design records live in [`spec/README.md`](spec/README.md)
(Japanese). Rules for AI coding agents are in [`CLAUDE.md`](CLAUDE.md).
