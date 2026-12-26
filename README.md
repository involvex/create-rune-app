# create-rune-app

Scaffold a standalone [Rune](https://github.com/anomalyco/rune) workspace for **desktop, Android, and web**, with an OpenCode / Graft-style shell (`rune-kit` + `rune-theme-opencode`), matching Rune pins, and optional project agent skills under `.agents/skills`. Current Rune (`dev` after 16 Dec 2026) and `anomaly-rune-ui` have no `[patch.crates-io]` table; the scaffolder emits one only when the pinned root `Cargo.toml` still declares patches.

Upstream `rune new` writes a one-crate switch demo (and still emits retired `png` / `fdeflate` hot profiles). This CLI stays the kit / anomaly / skills scaffolder for desktop, Android, and web workspaces.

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

Prompts for project name, Android identifier, platforms (desktop / android / web), and which agent skills to install. Interactive defaults keep desktop + Android selected and leave web off.

Non-interactive:

```sh
cargo create-rune-app my-app \
  --identifier com.example.my_app \
  --platforms desktop,android \
  --skills rune-ui,rune-cli,rune-kit,rune-android \
  --yes
```

`--yes` without `--platforms` still means `desktop,android`. Pass `web` explicitly to scaffold the wasm target:

```sh
cargo create-rune-app my-web \
  --platforms desktop,android,web \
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

### Generate kit components and recipes

From an existing kit app root (or with `--path`):

```sh
create-rune-app generate --list
create-rune-app generate button
create-rune-app generate todo
cargo create-rune-app generate dialog --force
```

`generate` writes a self-contained usage module under the watched `ui/` tree (`crates/app/src/ui` on desktop layouts, otherwise `src/ui`), keeps `ui/mod.rs` in sync, and inserts `mod ui;` in `lib.rs`. It prints a wiring snippet; it does not rewrite `view.rs` or `State`. Overlay components (`dialog`, `select`, …) take a `layer` and need `rune_kit::root(body, layer)`.

`--list` prints catalog ids. `--force` overwrites an existing generated file. `--path DIR` sets the project root (default: walk up for `rune.toml`). Kit generation needs `rune-kit` and refuses `anomaly-rune-ui` apps. `drop-files` needs a desktop package. `fetch` adds `rune-json` on the same Rune pin. On web projects it also adds wasm `js-sys` / `web-sys` and uses `spawn_local`.

### Flags

| Flag | Meaning |
| --- | --- |
| `--name` | Cargo package name (default: directory name) |
| `--identifier` | Android application id |
| `--platforms` | `desktop`, `android`, `web` (comma-separated) |
| `--ui` | `kit` (default OpenCode shell) or `anomaly` (desktop-only) |
| `--skills` | `rune-ui`, `rune-cli`, `rune-kit`, `rune-android`, `rune-web`, `anomaly-rune-ui` |
| `--no-skills` | Do not copy skills |
| `--rev` / `--git` / `--path` | Pin or override the Rune source (not with `--ui anomaly`) |
| `--force` | Allow a non-empty destination |
| `--no-git` | Skip `git init` |
| `--no-lockfile` | Skip `cargo generate-lockfile` |
| `--yes` | Accept defaults without prompts |

## Generated layout

Desktop (with or without Android / web): the root package is the thin `desktop` binary so `rune dev` / `rune bundle` work from the project root. Shared UI lives in `crates/app`.

```text
my-app/
  Cargo.toml              # root desktop package + workspace pins (patches if the pin still has them)
  rune.toml               # [dev] bin = desktop; [android] paths when Android is enabled
  .rune-pin.json          # upstream git pins only (offline rune check --pins-only)
  src/main.rs             # thin rune::run binary
  crates/app/             # shared UI (cdylib when Android or web is enabled)
  mobile/android/         # AndroidManifest.xml + adaptive icon res/ (Android)
  .agents/skills/         # optional project skills
  AGENTS.md
```

Scaffolds without desktop use a root `app` package (`src/lib.rs` + `src/view.rs`) instead of `crates/app`. Web and Android+web also write `src/main.rs` as a native preview binary (`rune.toml` `[dev] bin = "app"`).

Desktop:

```sh
cd my-app
rune dev
rune bundle
```

Android (build only; you run adb):

```sh
# Prefer a shared cargo target store; do not set [build] target-dir in .cargo/config.toml
# export CARGO_TARGET_DIR=/path/to/shared-target   # Unix
# $env:CARGO_TARGET_DIR='I:\dev\cargo-target'      # Windows PowerShell
rune android build --abi arm64-v8a
```

`rune.toml` `[android]` points at `mobile/android/AndroidManifest.xml` and `mobile/android/res`. The official packager compiles every `dev.rune` Kotlin host file from the pinned Rune crate.

Web (from a Rune checkout that matches the pin; do not vendor `web-build.sh`):

```sh
rustup target add wasm32-unknown-unknown
# cargo install wasm-bindgen-cli --version <Cargo.lock wasm-bindgen> --locked
path/to/rune/scripts/web-build.sh app --out target/web
python3 -m http.server 8000 -d target/web
```

On Windows, run `web-build.sh` from Git Bash. The UI crate is a `cdylib` with a wasm `start()` entry. Web scaffolds pin wasm `rune` with `default-features = false` and the WEB.md browser features (no default `jspi`) so Safari, Firefox, and Chromium before 137 can load the module; native builds keep default `rune` features.

## Agent skills

When enabled, skills are copied only to `.agents/skills/<name>/SKILL.md`:

- **rune-ui** — views, safe area, springs, shell chrome
- **rune-cli** — `rune dev` / `check` / `bundle` / `android` and pin rules
- **rune-kit** — components + OpenCode theme
- **rune-android** — cdylib, manifest, `rune android build`
- **rune-web** — cdylib, wasm `start`, wasm `rune` features, `web-build.sh`
- **anomaly-rune-ui** — Paint / SettingsRow (installed with `--ui anomaly`)

## Cursor plugin (team marketplace)

This repo is also a Cursor plugin marketplace. The same `skills/` tree is discovered by Cursor when you import the GitHub repo.

1. Push this repository to GitHub (Cursor indexes the default branch).
2. Install the Cursor GitHub App on the repo (or org) with read access so import and push refresh work.
3. In the Cursor Dashboard go to **Settings → Plugins → Import** under Team Marketplaces.
4. Paste `https://github.com/involvex/create-rune-app`, review the `create-rune-app` plugin, then save.
5. Mark the plugin **Required** for your team if cloud agents should receive the skills automatically; otherwise install it from the Marketplace panel.

Shipped skills: `rune-ui`, `rune-cli`, `rune-kit`, `rune-android`, `rune-web`, `anomaly-rune-ui`.

## Develop this repo

```sh
cargo test
cargo run --bin create-rune-app -- my-demo --platforms desktop --no-skills --yes --no-lockfile
```
