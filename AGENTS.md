# AGENTS.md

## Commands

- `cargo test` — offline unit + scaffold tests
- `cargo run --bin create-rune-app -- <args>` — run the scaffolder
- `cargo install --path .` — install `create-rune-app` / `cargo-create-rune-app`

## Layout

- `src/` — CLI, pin resolver, scaffold writer, template renderers
- `skills/` — source-of-truth agent skills embedded into generated apps (also Cursor plugin skills)
- `.cursor-plugin/` — Cursor marketplace + plugin manifests for GitHub import
- `tests/scaffold.rs` — offline scaffold assertions

## Conventions

- Keep scaffolded `rune`, `rune-kit`, and `rune-theme-opencode` on one URL + rev. Emit `[patch.crates-io]` only when the pinned Rune (or anomaly-rune-ui) root manifest still declares patches, and keep those entries on the same URL + rev.
- Install project skills only under `.agents/skills` (never `.cursor/skills` or `.opencode/skills`).
- Do not vendor Rune Kotlin into app templates; xtask loads the host from the workspace Rune pin (git URL+rev fetch, or local path crate).
- Do not run `adb install` / `am start` from agents.

## Gotchas

- `rune new` has no template flag; this tool replaces it for desktop + Android workspaces.
- Personal `~/.claude/skills/rune-ui` is the OpenCode ui-outline grammar; project `rune-ui` is the native UI skill.
- Generated xtask uses `env::set_var` (edition 2024 unsafe) only before spawning cargo.
- Generated xtask honors `CARGO_TARGET_DIR`, spawns Windows `.bat`/`.cmd` via `cmd /C`, and `aapt2 compile`s `mobile/android/res` before link.
- Prefer shared `CARGO_TARGET_DIR`; do not scaffold `[build] target-dir` into `.cargo/config.toml`.
- Default UI is the OpenCode / `rune-kit` shell. Opt into Anomaly's alpha UI with desktop-only `--ui anomaly` (refuses android, `--path`, and custom `--git`/`--rev`): the scaffolder pins `anomaly-rune-ui` to `main` tip and locks every Rune crate + `rune-headless` (plus any patches the UI crate's manifest still lists) to that crate's declared Rune rev.
- Scaffolded Android xtask bin is `{lib_stem}-xtask` so shared targets cannot clobber another app’s packager.
- xtask resolves `kotlinc` from PATH, `RUNE_KOTLINC`, or `%LOCALAPPDATA%\\kotlin\\kotlinc\\bin`.
- The app crate package stays `app`, but `[lib] name` is the project lib stem (`rune-browser` → `rune_browser`). Desktop `main.rs` must import that stem, not `app::`.

## Current work

- Sync scaffolded kit `view.rs`, desktop lib import, and `[profile.rune-hot]` with current Rune (`Cx<State>`, `.padding`, `.grow(1.0)`, lib stem, no `png`/`fdeflate` package profiles).

## Learned preferences

## Learned workspace facts

- Default scaffold stays on thin OpenCode shell + `rune-kit` / `rune-theme-opencode`; use `--ui anomaly` only when the app wants Anomaly settings chrome.
- Current Rune `dev` (after 16 Dec 2026) and `anomaly-rune-ui` `main` have no `[patch.crates-io]` section; older `--rev` pins and `--path` checkouts may still declare patches.
- Current Rune `El` uses `.padding` and `.grow(f32)`; views take `&mut Cx<State>`. Rune replaced `png`/`fdeflate` with first-party codecs, so `[profile.rune-hot]` has no package opt-level tables.
