# Voyager — Agent Rules

Tauri v2 + SolidJS + Rust desktop file explorer. Project rules first, general
behavioral defaults below. Bias toward caution over speed; on trivial tasks,
use judgment.

## Product character

Voyager is a lightweight desktop file explorer for people who want a modern filer
(tabs, keyboard shortcuts, drag & drop) that leaves no traces on the machine.
The UI is dense and neutral: 14px system font, light and dark themes following the OS,
thin borders, a single blue accent for selection and drop targets, fixed 28px rows, and
lucide icons.
It deliberately avoids previews, thumbnails, or any display of file contents, and
decorative styling or colors outside the `:root` palette in `src/App.css`.

## Product invariants

Voyager exists to be a lightweight file manager that leaves no traces. These
are permanent constraints, not current limitations:

- **No OS traces (portable).** Voyager behaves like a portable app, meaning
  three things: (1) it never alters OS state — no registry, OS settings,
  default-app, or file-association changes; (2) it never reads file contents,
  so it neither creates nor triggers content caches (once a file is handed to
  the OS default app via the opener, external caching is out of scope); (3) it
  never writes caches, history, or settings into OS locations (`~/Library`,
  AppData, XDG) — no localStorage/sessionStorage, no store plugins, and the
  webview runs with `incognito: true` so it leaves no WebKit/WebView2 data
  directories. App state is session-only by default and dies with the process;
  deliberate defaults (e.g. window size) replace remembered state. The only
  sanctioned persistence is an opt-in sidecar settings file next to the
  executable (next to the `.app` on macOS, never inside it), silently falling
  back to session mode when that location is unwritable — see the portability
  section of `spec/README.md`.
- **No OS clipboard.** File copy/cut/paste uses the in-app clipboard only.
- **No content display.** No previews or thumbnails; file-type icons only.
- **Lightweight.** No new runtime dependencies unless explicitly agreed
  for a feature.

Modern-filer UX (tabs, keyboard shortcuts, mouse, DnD) is in scope; the
feature roadmap was completed in 2026-07.

## Architecture

- Rust commands live in `src-tauri/src/commands.rs` and are registered in
  `generate_handler!` in `src-tauri/src/lib.rs`. Every command gets a typed
  wrapper in `src/lib/ipc.ts`.
- State lives in singleton stores in `src/store/` — `explorer.ts` is the main
  facade, with small satellites (`clipboard.ts`, `settings.ts`, `tree.ts`).
  Pure logic is extracted into separate tested modules (`src/lib/*`,
  `src/store/history.ts`, `src/store/tabs.ts`); reactive stores are not tested.
- Components are dumb (props only). Only `src/App.tsx` touches the stores.

## Repo invariants

- No new UI libraries (`@kobalte/core` only) and no new test frameworks.
- No DOM or E2E tests — Vitest covers pure logic modules only.
- `src-tauri/capabilities/` and `src-tauri/tauri.conf.json` define the app's
  permission surface — treat them as out of scope unless the agreed feature
  scope names them.
- Colors come only from `:root` custom properties in `src/App.css`; row height
  is fixed at 28px.

## Feature workflow

- `spec/README.md` is the only spec document: conventions, implementation
  history, and investigation notes for on-hold work (OS drop-in, drag-out).
- For a new feature, write Goal / Non-goals / file changes / acceptance
  criteria up front and get agreement before implementing. Non-goals are
  prohibitions; changes stay within the listed files.
- Exception to the Language rule below: `spec/README.md` prose is written in
  Japanese (code identifiers, types, and error messages stay English).

## Project facts

- Test: `pnpm test` (Vitest) and `cd src-tauri && cargo test`
- Typecheck: `pnpm exec tsc --noEmit` (Rust is type-checked by the clippy run below)
- Lint: `pnpm exec biome check .` and
  `cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings`
  (`pnpm check` runs biome and tsc together)
- Enforced by: lefthook pre-commit (biome with `--write`, rustfmt, and tsc on staged
  files); the CI workflow `.github/workflows/ci.yml` runs every check above on pushes to
  `main` and on PRs.
- Tests live in `src/lib/*.test.ts` and `src/store/*.test.ts` next to the module they
  test, and in the `#[cfg(test)]` module of `src-tauri/src/commands.rs` (using
  `tempfile`); new tests follow the neighbouring files.
- Risk areas: `src-tauri/src/commands.rs` — move/copy/rename/create/trash act on the
  user's real files, so a wrong containment check or overwrite means data loss;
  `src/lib/settingsFile.ts`, `src/store/settings.ts`, and the settings commands — the
  only sanctioned persistence, where a slip breaks the no-traces invariant;
  `src-tauri/tauri.conf.json` and `src-tauri/capabilities/` — the app's permission
  surface and the `incognito` webview.
- Conventions: this file's sections, the 実装規約 section of `spec/README.md` (the
  single source for error format, IPC, store, component, CSS, and test conventions;
  read it before modifying `src/` or `src-tauri/`, and don't restate it), `biome.json`,
  and rustfmt/clippy defaults.
- External APIs to look up rather than recall: Tauri v2 (`@tauri-apps/api`,
  `@tauri-apps/plugin-opener`, the `tauri` crate), SolidJS, `@kobalte/core`, the `trash`
  crate (versions pinned in `package.json` and `src-tauri/Cargo.toml`).
- Running the app: `pnpm tauri dev` opens the native window (Vite serves
  http://localhost:1420, but the page fails in a plain browser because it needs Tauri
  IPC); no seed data or login.

## Workflow

- Every behavior change starts with a test that fails without it; then implement until
  it passes. Before each commit, run the test, typecheck, and lint commands above in
  full, not just the tests near the change, and commit only when all pass. Fix the cause; never weaken a check or a test's
  intent.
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
- **Goal-driven.** Turn each task into a verifiable outcome ("fix the bug" → "write a
  failing test that reproduces it, then make it pass"). For multi-step work, state a brief
  plan before starting.

## Language

Write all durable artifacts in **English** — in-code comments, console output, error and
log messages, AI-readable instruction files, and docs meant for readers (README and the
like). The one exception is `spec/` prose (see Feature workflow).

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
