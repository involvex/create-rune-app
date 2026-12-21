# create-rune-app

Scaffold a standalone [Rune](https://github.com/anomalyco/rune) workspace for **desktop + Android**, with an OpenCode / Graft-style shell (`rune-kit` + `rune-theme-opencode`), matching Rune pins, and optional project agent skills under `.agents/skills`. Current Rune (`dev` after 16 Dec 2026) and `anomaly-rune-ui` have no `[patch.crates-io]` table; the scaffolder emits one only when the pinned root `Cargo.toml` still declares patches.

Upstream `rune new` only writes a minimal desktop switch app and has no custom-template flag. This CLI fills that gap.

## Install

```sh
cargo install --path .
```

Or from git once published:

```sh
cargo install --git https://github.com/involvex/create-rune-app
```

## Usage

Interactive (TTY):

```sh
cargo create-rune-app
# or
create-rune-app
```

Prompts for project name, Android identifier, platforms (desktop / android), and which agent skills to install.

Non-interactive:

```sh
cargo create-rune-app my-app \
  --identifier com.example.my_app \
  --platforms desktop,android \
  --skills rune-ui,rune-cli,rune-kit,rune-android \
  --yes
```

Desktop-only Anomaly UI (locks Rune to the rev declared by [`anomaly-rune-ui`](https://github.com/anomalyco/anomaly-rune-ui)):

```sh
cargo create-rune-app my-settings \
  --platforms desktop \
  --ui anomaly \
  --yes
```

Skip skills with `--no-skills`.

### Flags

| Flag | Meaning |
| --- | --- |
| `--name` | Cargo package name (default: directory name) |
| `--identifier` | Android application id |
| `--platforms` | `desktop`, `android` (comma-separated) |
| `--ui` | `kit` (default OpenCode shell) or `anomaly` (desktop-only) |
| `--skills` | `rune-ui`, `rune-cli`, `rune-kit`, `rune-android`, `anomaly-rune-ui` |
| `--no-skills` | Do not copy skills |
| `--rev` / `--git` / `--path` | Pin or override the Rune source (not with `--ui anomaly`) |
| `--force` | Allow a non-empty destination |
| `--no-git` | Skip `git init` |
| `--no-lockfile` | Skip `cargo generate-lockfile` |
| `--yes` | Accept defaults without prompts |

## Generated layout

```text
my-app/
  Cargo.toml              # workspace + identical Rune rev on rune / kit / theme (patches if the pin still has them)
  rune.toml
  crates/app/             # shared UI (cdylib when Android is enabled)
  crates/desktop/         # thin rune::run binary
  mobile/android/         # AndroidManifest.xml + adaptive icon res/
  xtask/                  # cross-platform APK packager (honors CARGO_TARGET_DIR)
  .agents/skills/         # optional project skills
  AGENTS.md
```

Desktop:

```sh
cd my-app
rune dev
```

Android (build only; you run adb):

```sh
# Prefer a shared cargo target store; do not set [build] target-dir in .cargo/config.toml
# export CARGO_TARGET_DIR=/path/to/shared-target   # Unix
# $env:CARGO_TARGET_DIR='I:\dev\cargo-target'      # Windows PowerShell
cargo xtask android --abi arm64-v8a
```

On Windows the generated xtask spawns `kotlinc` / `d8` / `apksigner` / `zip` via `cmd /C` when they resolve to `.bat`/`.cmd`. Packaging runs `aapt2 compile` on `mobile/android/res` before `aapt2 link`.

## Agent skills

When enabled, skills are copied only to `.agents/skills/<name>/SKILL.md`:

- **rune-ui** — views, safe area, springs, shell chrome
- **rune-cli** — `rune dev` / `check` / doctor and pin rules
- **rune-kit** — components + OpenCode theme
- **rune-android** — cdylib, manifest, `cargo xtask android`
- **anomaly-rune-ui** — Paint / SettingsRow (installed with `--ui anomaly`)

## Cursor plugin (team marketplace)

This repo is also a Cursor plugin marketplace. The same `skills/` tree is discovered by Cursor when you import the GitHub repo.

1. Push this repository to GitHub (Cursor indexes the default branch).
2. Install the Cursor GitHub App on the repo (or org) with read access so import and push refresh work.
3. In the Cursor Dashboard go to **Settings → Plugins → Import** under Team Marketplaces.
4. Paste `https://github.com/involvex/create-rune-app`, review the `create-rune-app` plugin, then save.
5. Mark the plugin **Required** for your team if cloud agents should receive the skills automatically; otherwise install it from the Marketplace panel.

Shipped skills: `rune-ui`, `rune-cli`, `rune-kit`, `rune-android`, `anomaly-rune-ui`.

## Develop this repo

```sh
cargo test
cargo run --bin create-rune-app -- my-demo --platforms desktop --no-skills --yes --no-lockfile
```
