use super::ProjectCtx;
use crate::pins::RuneSource;

pub fn gitignore() -> String {
    "/target\n/.idea\n*.iml\n.DS_Store\n".into()
}

pub fn project_readme(ctx: &ProjectCtx<'_>) -> String {
    let mut out = format!("# {}\n\n", ctx.opts.name);
    out.push_str("A Rune app scaffolded by `create-rune-app` (desktop");
    if ctx.has_android {
        out.push_str(" + Android");
    }
    if ctx.ui_anomaly {
        out.push_str(") using `anomaly-rune-ui` (Paint + settings chrome).\n\n");
    } else {
        out.push_str(") using `rune-kit` and the OpenCode theme.\n\n");
    }

    out.push_str("## Develop (desktop)\n\n```sh\nrune dev\n```\n\n");
    out.push_str("Edit `crates/app/src/view.rs` for live updates. Struct/state or signature changes rebuild and relaunch.\n\n");

    if ctx.has_android {
        out.push_str("## Android\n\nPrerequisites:\n\n");
        out.push_str("- `ANDROID_HOME` with platforms + build-tools (`aapt2`, `d8`, `zipalign`, `apksigner`)\n");
        out.push_str("- Android NDK (`ANDROID_NDK_LATEST_HOME` or `$ANDROID_HOME/ndk/*`)\n");
        out.push_str("- `kotlinc` and `keytool` on `PATH` (Windows: use the `.bat`/`.cmd` siblings; xtask spawns them via `cmd /C`)\n");
        out.push_str("- `rustup target add aarch64-linux-android x86_64-linux-android`\n");
        out.push_str("- Prefer a shared `CARGO_TARGET_DIR` env var; do not set `[build] target-dir` in `.cargo/config.toml`\n\n");
        out.push_str("Build a debug APK (does not install):\n\n```sh\n");
        out.push_str("cargo xtask android --abi arm64-v8a\n");
        out.push_str("# or: cargo xtask android --abi x86_64\n```\n\n");
        out.push_str("The packager compiles `mobile/android/res` with `aapt2 compile`, then links the `.flat` files.\n\n");
        out.push_str("Kotlin host (`dev.rune.*`) comes from the same Rune pin as the workspace `Cargo.toml`:\n\n");
        out.push_str("- git pin — fetch `crates/rune/android/...` from that GitHub URL + rev (non-GitHub git pins need `--path`)\n");
        out.push_str("- path pin — compile from `{rune-crate}/android/src/main/java/dev/rune/` (do not vendor `.kt` into the app)\n\n");
        out.push_str("Then run the printed `adb install` / `am start` commands yourself.\n\n");
    }

    out.push_str("## Verify\n\n```sh\nrune check\ncargo test -p app\n```\n\n");

    out.push_str("## Rune pin\n\n");
    match &ctx.pins.source {
        RuneSource::Git { rev, .. } => {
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
                    "Pinned to Rune `dev` revision `{short}`. Update `rune`, `rune-kit`, `rune-theme-opencode`{patch_note} together, then run `rune check --pins-only`.\n"
                ));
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
    out.push_str("- `rune dev` — desktop hot reload / watch-and-restart\n");
    out.push_str("- `rune check` — verify pins and `cargo check`\n");
    out.push_str("- `cargo test -p app` — headless shell tests\n");
    if ctx.has_android {
        out.push_str("- `cargo xtask android --abi arm64-v8a` — build APK (no adb)\n");
    }
    out.push('\n');

    out.push_str("## Layout\n\n");
    out.push_str("- `crates/app` — shared UI (`view.rs` is hot-patchable)\n");
    if ctx.has_desktop {
        out.push_str("- `crates/desktop` — thin native binary\n");
    }
    if ctx.has_android {
        out.push_str("- `mobile/android` — AndroidManifest.xml + adaptive icon `res/`\n");
        out.push_str("- `xtask` — cross-platform APK packager\n");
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
    out.push_str("- Do not vendor Rune Kotlin sources; xtask loads them from the workspace Rune pin (git URL+rev or path).\n");
    out.push_str("- Do not run `adb install` / `am start` from agents; print the commands instead.\n");
    out.push_str("- Prefer shared `CARGO_TARGET_DIR`; avoid `[build] target-dir` in `.cargo/config.toml`.\n");
    out.push_str("- Project skill `rune-ui` is the native UI skill; it is not the personal OpenCode ui-outline skill.\n");
    out.push('\n');

    out.push_str("## Current work\n\n");
    out.push_str("- Fresh scaffold from create-rune-app.\n\n");

    if !ctx.opts.skills.is_empty() {
        out.push_str("## Skills\n\n");
        for skill in &ctx.opts.skills {
            out.push_str(&format!(
                "- `.agents/skills/{}/SKILL.md`\n",
                skill.as_str()
            ));
        }
        out.push('\n');
    }

    out.push_str("## Learned preferences\n\n");
    out.push_str("## Learned workspace facts\n");
    out
}
