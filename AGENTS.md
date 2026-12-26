# AGENTS.md

## Commands

- `cargo test` — offline unit + scaffold + generate tests
- `cargo run --bin create-rune-app -- <args>` — run the scaffolder
- `cargo run --bin create-rune-app -- generate --list` — list kit components and recipes
- `cargo install --path .` — install `create-rune-app` / `cargo-create-rune-app`

## Layout

- `src/` — CLI, pin resolver, scaffold writer, template renderers, kit/recipe generator
- `skills/` — source-of-truth agent skills embedded into generated apps (also Cursor plugin skills)
- `.cursor-plugin/` — Cursor marketplace + plugin manifests for GitHub import
- `tests/scaffold.rs` — offline scaffold assertions
- `tests/generate.rs` — offline generate assertions

## Conventions

- Keep scaffolded `rune`, `rune-kit`, and `rune-theme-opencode` on one URL + rev. Emit `[patch.crates-io]` only when the pinned Rune (or anomaly-rune-ui) root manifest still declares patches, and keep those entries on the same URL + rev.
- Install project skills only under `.agents/skills` (never `.cursor/skills` or `.opencode/skills`).
- Do not vendor Rune Kotlin into app templates; `rune android` loads the host from the workspace Rune pin via `cargo metadata`.
- Do not run `adb install` / `am start` from agents.
- Desktop scaffolds are a root `desktop` package plus `crates/app`. Scaffolds without desktop (Android-only, web-only, Android+web) are a root `app` crate. Generated Android packaging uses `rune android build`. Web builds use a matching Rune checkout's `scripts/web-build.sh`; do not vendor that script.

## Gotchas

- `rune new` has no template flag; this tool replaces it for desktop + Android + web workspaces. `rune new --android` still emits a one-crate switch demo.
- Personal `~/.claude/skills/rune-ui` is the OpenCode ui-outline grammar; project `rune-ui` is the native UI skill.
- Prefer shared `CARGO_TARGET_DIR`; do not scaffold `[build] target-dir` into `.cargo/config.toml`.
- Default UI is the OpenCode / `rune-kit` shell. Opt into Anomaly's alpha UI with desktop-only `--ui anomaly` (refuses android, web, `--path`, and custom `--git`/`--rev`): the scaffolder pins `anomaly-rune-ui` to `main` tip and locks every Rune crate + `rune-headless` (plus any patches the UI crate's manifest still lists) to that crate's declared Rune rev.
- The app crate package stays `app`, but `[lib] name` is the project lib stem (`rune-browser` → `rune_browser`). Desktop `main.rs` must import that stem, not `app::`.
- Write `.rune-pin.json` only for upstream `https://github.com/anomalyco/rune` git pins (40-char rev). Skip it for `--path` and custom `--git`.
- `[android].package = "app"` is required on desktop+Android scaffolds because the root `[package]` is `desktop`.
- `--platforms web` emits a wasm `cdylib`, wasm-only `wasm-bindgen`, and `start()`. Wasm `rune` uses `default-features = false` and WEB.md browser features (no default `jspi`); native targets keep default `rune` features. `--yes` without `--platforms` stays `desktop,android`.
- `create-rune-app generate <id>` writes kit usage modules and recipes under the app `ui/` tree. `--list` / `--force` / `--path` apply to generate; scaffold `--path` remains the local Rune checkout.

## Current work

- Keep scaffolded layout, Android manifest, `rune.toml` `[android]` paths, web `start()` / `wasm-bindgen`, `.rune-pin.json`, and `generate` kit/recipe templates aligned with current Rune (`dev`), `rune android` / `rune bundle`, and `WEB.md`.

## Learned preferences

## Learned workspace facts

- Default scaffold stays on thin OpenCode shell + `rune-kit` / `rune-theme-opencode`; use `--ui anomaly` only when the app wants Anomaly settings chrome.
- Current Rune `dev` (after 16 Dec 2026) and `anomaly-rune-ui` `main` have no `[patch.crates-io]` section; older `--rev` pins and `--path` checkouts may still declare patches.
- Current Rune `El` uses `.padding` and `.grow(f32)`; views take `&mut Cx<State>`. Rune replaced `png`/`fdeflate` with first-party codecs, so `[profile.rune-hot]` has no package opt-level tables.
- `rune dev` / `rune doctor` require a root `[package]`; a virtual workspace is not enough. Official Android packaging is `rune android build`. Official web packaging is a matching Rune checkout's `scripts/web-build.sh`.
- Current `rune_theme_opencode::kit(dark)` returns `&'static Kit`; kit builders take `.build(k)`. Default wasm `rune` enables `jspi`, which fails `init()` on Safari, Firefox, and Chromium before 137.
