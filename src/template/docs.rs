use super::ProjectCtx;
use crate::pins::RuneSource;

pub fn gitignore() -> String {
    "/target\n/.idea\n*.iml\n.DS_Store\n".into()
}

pub fn project_readme(ctx: &ProjectCtx<'_>) -> String {
    let mut out = format!("# {}\n\n", ctx.opts.name);
    let platforms = platform_label(ctx);
    out.push_str(&format!(
        "A Rune app scaffolded by `create-rune-app` ({platforms})"
    ));
    if ctx.ui_anomaly {
        out.push_str(" using `anomaly-rune-ui` (Paint + settings chrome).\n\n");
    } else {
        out.push_str(" using `rune-kit` and the OpenCode theme.\n\n");
    }

    let view_path = if ctx.has_desktop {
        "crates/app/src/view.rs"
    } else {
        "src/view.rs"
    };

    if ctx.has_desktop {
        out.push_str("## Develop (desktop)\n\n```sh\nrune dev\nrune bundle\n```\n\n");
        out.push_str(&format!(
            "Edit `{view_path}` for live updates. Struct/state or signature changes rebuild and relaunch.\n\n"
        ));
    }

    if ctx.has_android {
        out.push_str("## Android\n\nPrerequisites:\n\n");
        out.push_str("- `ANDROID_HOME` with platforms + build-tools (`aapt2`, `d8`, `zipalign`, `apksigner`)\n");
        out.push_str("- Android NDK (`ANDROID_NDK_LATEST_HOME` or `$ANDROID_HOME/ndk/*`)\n");
        out.push_str("- `kotlinc` and `keytool` on `PATH`\n");
        out.push_str("- `rustup target add aarch64-linux-android x86_64-linux-android`\n");
        out.push_str("- Prefer a shared `CARGO_TARGET_DIR` env var; do not set `[build] target-dir` in `.cargo/config.toml`\n\n");
        out.push_str("Build a debug APK (does not install):\n\n```sh\n");
        out.push_str("rune android build --abi arm64-v8a\n");
        out.push_str("# or: rune android build --abi x86_64\n```\n\n");
        out.push_str("`rune.toml` `[android]` points at `mobile/android/AndroidManifest.xml` and `mobile/android/res`.\n\n");
        out.push_str("The Kotlin host (`dev.rune.*`) comes from the same Rune pin as the workspace `Cargo.toml` via `cargo metadata`. Do not vendor `.kt` files into the app.\n\n");
        out.push_str("Then run the printed `adb install` / `am start` commands yourself.\n\n");
        if !ctx.has_desktop {
            out.push_str(&format!("Edit `{view_path}` for the shared UI.\n\n"));
        }
    }

    if ctx.has_web {
        out.push_str("## Web\n\nPrerequisites:\n\n");
        out.push_str("- `rustup target add wasm32-unknown-unknown`\n");
        out.push_str("- `wasm-bindgen-cli` matching the `wasm-bindgen` version in `Cargo.lock`\n");
        out.push_str("- Python 3.11+\n");
        out.push_str("- A Rune checkout at the same pin (`scripts/web-build.sh` lives there; do not vendor it)\n");
        out.push_str("- On Windows, run `web-build.sh` from Git Bash\n\n");
        out.push_str("Build a static folder:\n\n```sh\n");
        out.push_str("path/to/rune/scripts/web-build.sh app --out target/web\n");
        out.push_str("python3 -m http.server 8000 -d target/web\n```\n\n");
        out.push_str("The UI crate is a `cdylib` with a wasm `start()` entry (`wasm-bindgen`). Wasm `rune` uses `default-features = false` and the WEB.md browser features so Safari, Firefox, and Chromium before 137 can load the module; native preview keeps default `rune` features and uses `rune dev`.\n\n");
        out.push_str("`generate fetch` adds `js-sys` on wasm and uses `spawn_local` plus the browser `fetch` API.\n\n");
        if !ctx.has_desktop && !ctx.has_android {
            out.push_str(&format!("Edit `{view_path}` for the shared UI.\n\n"));
        }
    }

    out.push_str("## Verify\n\n```sh\nrune check\ncargo test -p app\n```\n\n");

    out.push_str("## Rune pin\n\n");
    match &ctx.pins.source {
        RuneSource::Git { url, rev } => {
            let short = &rev[..rev.len().min(12)];
            let patch_note = if ctx.pins.patches.is_empty() {
                String::new()
            } else {
                ", and every `[patch.crates-io]` entry".into()
            };
            if ctx.ui_anomaly {
                out.push_str(&format!(
                    "Pinned to the Rune revision `{short}` declared by `anomaly-rune-ui`. Keep `anomaly-rune-ui`, `rune`, `rune-kit`, `rune-theme-opencode`, `rune-headless`{patch_note} on matching revs, then run `rune check --pins-only`.\n"
                ));
            } else {
                out.push_str(&format!(
                    "Pinned to Rune `dev` revision `{short}`. Update `rune`, `rune-kit`, `rune-theme-opencode`{patch_note} together, then run `rune pins sync` and `rune check --pins-only`.\n"
                ));
            }
            if crate::pins::is_upstream_rune_url(url) {
                out.push_str("`.rune-pin.json` records the upstream commit so `rune check --pins-only` can run offline.\n");
            }
        }
        RuneSource::LocalPath(_) => {
            out.push_str("Configured against a local Rune checkout via `path` dependencies.\n");
            if !ctx.pins.patches.is_empty() {
                out.push_str("Match `[patch.crates-io]` to that checkout's root `Cargo.toml`.\n");
            }
        }
    }

    if !ctx.opts.skills.is_empty() {
        out.push_str("\n## Agent skills\n\nInstalled under `.agents/skills/`:\n\n");
        for skill in &ctx.opts.skills {
            out.push_str(&format!("- `{}`\n", skill.as_str()));
        }
    }

    out
}

pub fn agents_md(ctx: &ProjectCtx<'_>) -> String {
    let mut out = String::from("# AGENTS.md\n\n");
    out.push_str("## Commands\n\n");
    if ctx.has_desktop {
        out.push_str("- `rune dev` — desktop hot reload / watch-and-restart\n");
        out.push_str("- `rune bundle` — desktop release bundle\n");
    } else if ctx.has_web {
        out.push_str("- `rune dev` — native preview of the shared view\n");
    }
    out.push_str("- `rune check` — verify pins and `cargo check`\n");
    out.push_str(
        "- `rune check --pins-only` — offline pin check (uses `.rune-pin.json` when present)\n",
    );
    out.push_str("- `cargo test -p app` — headless shell tests\n");
    if ctx.has_android {
        out.push_str("- `rune android build --abi arm64-v8a` — build APK (no adb)\n");
    }
    if ctx.has_web {
        out.push_str(
            "- `scripts/web-build.sh app --out target/web` — wasm build from a matching Rune checkout\n",
        );
    }
    out.push('\n');

    out.push_str("## Layout\n\n");
    if ctx.has_desktop {
        out.push_str("- `src/main.rs` — thin native desktop binary (`desktop` package)\n");
        out.push_str("- `crates/app` — shared UI (`view.rs` is hot-patchable)\n");
    } else if ctx.has_web {
        out.push_str("- `src/` — root `app` crate (`view.rs` is hot-patchable; `main.rs` is native preview)\n");
    } else {
        out.push_str("- `src/` — Android app crate (`view.rs` is hot-patchable)\n");
    }
    if ctx.has_android {
        out.push_str("- `mobile/android` — AndroidManifest.xml + adaptive icon `res/`\n");
        out.push_str("- `rune.toml` `[android]` — packager paths for `rune android build`\n");
    }
    if ctx.has_web {
        out.push_str(
            "- wasm `cdylib` + `start()` — browser entry; `web-build.sh` is not vendored\n",
        );
    }
    if !ctx.opts.skills.is_empty() {
        out.push_str("- `.agents/skills` — project agent skills\n");
    }
    out.push('\n');

    out.push_str("## Conventions\n\n");
    if ctx.pins.patches.is_empty() {
        out.push_str("- Keep `rune`, `rune-kit`, and `rune-theme-opencode` on one URL + rev.\n");
    } else {
        out.push_str("- Keep `rune`, `rune-kit`, `rune-theme-opencode`, and every `[patch.crates-io]` entry on one URL + rev.\n");
    }
    if ctx.ui_anomaly {
        out.push_str("- Prefer `Paint` / anomaly-rune-ui components; lock Rune to the anomaly-rune-ui declared rev.\n");
    } else {
        out.push_str("- Prefer `rune_theme_opencode::kit` semantic colors over raw hex.\n");
    }
    out.push_str("- Pad with `Cx::safe_area()` and `Cx::keyboard_inset()`.\n");
    out.push('\n');

    out.push_str("## Gotchas\n\n");
    out.push_str("- Do not vendor Rune Kotlin sources; `rune android` loads them from the workspace Rune pin via `cargo metadata`.\n");
    if ctx.has_web {
        out.push_str("- Do not vendor `scripts/web-build.sh`; run it from a Rune checkout that matches the pin.\n");
        out.push_str("- Keep wasm `rune` on `default-features = false` without `jspi`; native targets keep default features.\n");
    }
    out.push_str(
        "- Do not run `adb install` / `am start` from agents; print the commands instead.\n",
    );
    out.push_str(
        "- Prefer shared `CARGO_TARGET_DIR`; avoid `[build] target-dir` in `.cargo/config.toml`.\n",
    );
    out.push_str("- Project skill `rune-ui` is the native UI skill; it is not the personal OpenCode ui-outline skill.\n");
    out.push('\n');

    out.push_str("## Current work\n\n");
    out.push_str("- Fresh scaffold from create-rune-app.\n\n");

    if !ctx.opts.skills.is_empty() {
        out.push_str("## Skills\n\n");
        for skill in &ctx.opts.skills {
            out.push_str(&format!("- `.agents/skills/{}/SKILL.md`\n", skill.as_str()));
        }
        out.push('\n');
    }

    out.push_str("## Learned preferences\n\n");
    out.push_str("## Learned workspace facts\n");
    out
}

fn platform_label(ctx: &ProjectCtx<'_>) -> String {
    let mut parts = Vec::new();
    if ctx.has_desktop {
        parts.push("desktop");
    }
    if ctx.has_android {
        parts.push("Android");
    }
    if ctx.has_web {
        parts.push("web");
    }
    match parts.as_slice() {
        [] => "desktop".into(),
        [one] => (*one).into(),
        [a, b] => format!("{a} + {b}"),
        [a, b, c] => format!("{a}, {b}, and {c}"),
        _ => parts.join(", "),
    }
}
