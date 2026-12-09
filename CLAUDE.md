# Voyager — Agent Rules

Portable, zero-footprint desktop file manager: a single Rust binary built on egui
(eframe), with no webview. Project rules first, general behavioral defaults below. Bias
toward caution over speed; on trivial tasks, use judgment.

## Product character

A file manager run from wherever its binary sits, for people who want a modern filer
without traces on the machine. It is currently an egui proof of concept: a toolbar (up
button, path field, filter), a side panel of filesystem roots, a virtualized list with
fixed 28px rows, and a status bar, all in egui's default visuals with emoji file-type
icons.

## Product invariants

Voyager exists to be a lightweight file manager that leaves no traces. These
are permanent constraints, not current limitations:

- **No OS traces (portable).** Voyager behaves like a portable app, meaning
  three things: (1) it never alters OS state — no registry, OS settings,
  default-app, or file-association changes; (2) it never reads file contents,
  so it neither creates nor triggers content caches (once a file is handed to
  the OS default app, external caching is out of scope); (3) it never writes
  caches, history, or settings into OS locations (`~/Library`, AppData, XDG).
  App state is session-only by default and dies with the process; deliberate
  defaults (e.g. window size) replace remembered state. The only sanctioned
  persistence is an opt-in sidecar settings file next to the executable,
  silently falling back to session mode when that location is unwritable — see
  the settings policy in `spec/README.md`.
- **No OS clipboard.** File copy/cut/paste uses an in-app clipboard only.
- **No content display.** No previews or thumbnails; file-type icons only.
- **Lightweight.** No new dependencies unless explicitly agreed for a feature.

## Architecture

- One binary crate. `src/main.rs` opens the eframe window; `src/core/` holds UI-free
  filesystem logic (`fs.rs`: `Entry`, `read_directory`, `list_roots`); `src/ui/mod.rs`
  holds the egui `App`.
- Blocking filesystem work runs on a spawned thread that sends its result over an mpsc
  channel and calls `request_repaint`; the UI never blocks a frame on the filesystem.
  Only the newest directory load commits (`load_seq`), and a failed load leaves the
  current directory in place.

## Repo invariants

- eframe is built with `default-features = false`; never enable `persistence` (writes
  app state to AppData), `links` (opens URLs through the OS shell), or `clipboard`
  (OS clipboard).
- No new test frameworks. Unit tests cover UI-free logic; UI behavior is checked by
  hand.
- List rows are fixed at 28px (`ROW_HEIGHT`), which the virtualized list relies on.

## Feature workflow

For a new feature, write Goal / Non-goals / file changes / acceptance criteria up front
and get agreement before implementing. Non-goals are prohibitions; changes stay within
the listed files.

## Project facts

- Test: `cargo test`
- Lint: `cargo fmt --check && cargo clippy --all-targets -- -D warnings`
- Enforced by: the CI workflow `.github/workflows/ci.yml` on `windows-latest` runs fmt,
  clippy, test, and a release build on pushes to `main` and on PRs, and uploads
  `voyager.exe` as an artifact. No git hook runs the checks.
- Releases: none for the egui version yet. `.github/workflows/release.yml` still builds
  the removed Tauri app, so don't push `v*` tags.
- Tests live in a `#[cfg(test)] mod tests` at the bottom of the module they test
  (currently `src/core/fs.rs`), using `tempfile` for a real filesystem; new tests follow
  the neighbouring ones.
- Risk areas: `src/core/fs.rs` — it touches the user's real filesystem and has
  per-OS root listing, so a subtle bug hides on the platforms not at hand;
  `Cargo.toml` and `src/main.rs` — eframe features and window options decide whether
  the app writes to OS locations or touches the OS clipboard.
- Conventions: this file's sections, `spec/README.md` (conventions and design records;
  read it before modifying `src/`, and don't restate it), and rustfmt/clippy defaults.
- External APIs to look up rather than recall: eframe/egui, whose API changes between
  minor versions (version pinned in `Cargo.toml`).
- Running the app: `cargo run` opens the native window at the home directory; no seed
  data or login.

## Workflow

- Every behavior change starts with a test that fails without it; then implement until
  it passes. Before each commit, run the test and lint commands above in full, not just
  the tests near the change, and commit only when all pass. Fix the cause; never weaken
  a check or a test's intent.
- Before committing anything beyond a trivial change, run the `reviewer` agent without
  asking, telling it the task and, when `/brief` set them, the current milestone's
  done-conditions. Trivial means a typo, a config tweak, or a few lines outside the risk
  areas that change no public interface or rendered screen; when in doubt, it isn't.
  Resolve every blocking finding and re-run reviewer until none remain; answer a finding
  you judge wrong with the reason instead of a change. Weigh non-blocking findings
  yourself.
- When the change touches rendered UI, check it with `/run` while implementing; before
  review, save screenshots of the screens, states, and viewports its visual criteria
  name (agreed in `/brief`, or with the user otherwise), outside the repository, and
  give reviewer the criteria and the paths.
- Long or multi-step tasks: propose `/brief`, which agrees the goal and done-conditions
  and produces a `/goal` condition that runs this loop for each milestone.
- Implementation always stays in this conversation. Use the built-in `Explore` agent for
  codebase search and `researcher` for the external APIs listed above.

## Approach

- **Think before coding.** State assumptions. Make routine judgment calls yourself and
  note them; ask only when different interpretations would lead to materially different
  work. If a simpler path exists, say so and push back when warranted.
- **Simplest thing that works.** Write the minimum code that solves the stated problem —
  nothing speculative. No unasked-for abstractions, flexibility, or error handling for
  impossible cases. If 200 lines could be 50, rewrite it.
- **Surgical changes.** Every changed line should trace to the request. Don't refactor,
  reformat, or "improve" adjacent code that isn't broken; match the surrounding style.
  Remove only the imports and symbols your change orphaned; leave unrelated dead code alone
  and mention it.

## Language

Write all durable artifacts in **English** — in-code comments, console output, error and
log messages, AI-readable instruction files, and docs meant for readers (README and the
like). The one exception is `spec/README.md`, whose prose is Japanese (code
identifiers, types, and error messages stay English).

Everything else follows the user's language: chat replies, and any document that only
exists during development (scratch notes, planning notes, temporary docs not meant to
ship).

## Code Structure

- Name variables, functions, and files to communicate intent.
- One concern per file; split new code when a file exceeds ~300 lines. Don't split
  existing files unless asked.
- Extract a helper only when used in 3+ places; otherwise inline it.
- Delete dead code you create rather than commenting it out.

## Testing

- Test observable outcomes and edge cases, not implementation details.
- Each test is fully self-contained; no shared mutable state between tests.

## Commits

Format — plain prose, no prefixes or labels (`feat:`, `fix:`, and the like):

```
<summary: imperative mood, ≤70 chars, no trailing period>

<motivation: one sentence, only when not evident from the diff>

- <change bullets: only for 2+ distinct changes>
```

- Never commit secrets (`*.key`, `*.pem`, `credentials*`).
- Never use `--no-verify`. Use `--amend` only when explicitly asked; default to a new
  commit.
