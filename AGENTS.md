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

- Keep scaffolded `rune`, `rune-kit`, `rune-theme-opencode`, and every `[patch.crates-io]` entry on one URL + rev.
- Install project skills only under `.agents/skills` (never `.cursor/skills` or `.opencode/skills`).
- Do not vendor Rune Kotlin into app templates; xtask loads the host from the workspace Rune pin (git URL+rev fetch, or local path crate).
- Do not run `adb install` / `am start` from agents.

## Gotchas

- `rune new` has no template flag; this tool replaces it for desktop + Android workspaces.
- Personal `~/.claude/skills/rune-ui` is the OpenCode ui-outline grammar; project `rune-ui` is the native UI skill.
- Generated xtask uses `env::set_var` (edition 2024 unsafe) only before spawning cargo.
- Generated xtask honors `CARGO_TARGET_DIR`, spawns Windows `.bat`/`.cmd` via `cmd /C`, and `aapt2 compile`s `mobile/android/res` before link.
- Prefer shared `CARGO_TARGET_DIR`; do not scaffold `[build] target-dir` into `.cargo/config.toml`.

## Current work

- Initial create-rune-app CLI per plan (desktop + Android + `.agents/skills`).

## Learned preferences

## Learned workspace facts
