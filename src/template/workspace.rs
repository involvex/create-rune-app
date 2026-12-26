use super::ProjectCtx;
use crate::pins::{self, RuneSource};

pub fn root_cargo_toml(ctx: &ProjectCtx<'_>) -> String {
    let mut out = String::new();

    if ctx.has_desktop {
        out.push_str(
            r#"[package]
name = "desktop"
version = "0.1.0"
edition.workspace = true
license.workspace = true
publish = false

[[bin]]
name = "desktop"
path = "src/main.rs"

[features]
hot = ["app/hot"]

[dependencies]
app = { path = "crates/app" }
rune = { workspace = true }

"#,
        );
        out.push_str("[workspace]\n");
        out.push_str("resolver = \"3\"\n");
        out.push_str("members = [\n");
        out.push_str("    \"crates/app\",\n");
        out.push_str("]\n\n");
    } else {
        // No desktop package: the root crate is the app so `rune android` / `rune check` / `rune dev` work from the project root.
        out.push_str(&format!(
            r#"[package]
name = "app"
version = "0.1.0"
edition.workspace = true
license.workspace = true
publish = false

[lib]
name = "{lib}"
crate-type = ["cdylib", "rlib"]
"#,
            lib = ctx.lib_stem
        ));
        if ctx.has_web {
            out.push_str(&format!(
                r#"
[[bin]]
name = "{bin}"
path = "src/main.rs"
"#,
                bin = ctx.preview_bin_name()
            ));
        }
        out.push_str(
            r#"
[features]
hot = ["rune/hot"]

[dependencies]
"#,
        );
        out.push_str(&app_dependency_lines(ctx));
        if ctx.has_web {
            out.push_str(
                "\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\n",
            );
        }
        out.push('\n');
        out.push_str("[workspace]\n");
        out.push_str("resolver = \"3\"\n\n");
    }

    out.push_str("[workspace.package]\n");
    out.push_str("edition = \"2024\"\n");
    out.push_str("license = \"MIT\"\n\n");

    out.push_str("[workspace.dependencies]\n");
    append_workspace_pins(&mut out, ctx);

    out.push_str("\n[profile.rune-hot]\ninherits = \"dev\"\ndebug = 0\nincremental = true\n");
    out
}

fn app_dependency_lines(ctx: &ProjectCtx<'_>) -> String {
    let mut deps = String::from(
        "rune = { workspace = true }\nrune-kit = { workspace = true }\nrune-theme-opencode = { workspace = true }\n",
    );
    if ctx.ui_anomaly {
        deps.push_str("rune-headless = { workspace = true }\n");
        deps.push_str("anomaly-rune-ui = { workspace = true }\n");
    }
    deps
}

fn append_workspace_pins(out: &mut String, ctx: &ProjectCtx<'_>) {
    match &ctx.pins.source {
        RuneSource::Git { url, rev } => {
            let spec = format!("{{ git = \"{url}\", rev = \"{rev}\" }}");
            out.push_str(&format!("rune = {spec}\n"));
            out.push_str(&format!("rune-kit = {spec}\n"));
            out.push_str(&format!("rune-theme-opencode = {spec}\n"));
            if ctx.ui_anomaly {
                out.push_str(&format!("rune-headless = {spec}\n"));
                if let Some(ui) = &ctx.pins.anomaly_ui {
                    out.push_str(&format!(
                        "anomaly-rune-ui = {{ git = \"{}\", rev = \"{}\" }}\n",
                        ui.url, ui.rev
                    ));
                }
            }
            if !ctx.pins.patches.is_empty() {
                out.push('\n');
                out.push_str(
                    "# Cargo does not inherit [patch.crates-io] from dependencies; keep these on the same URL and rev as `rune`.\n",
                );
                out.push_str("[patch.crates-io]\n");
                for patch in &ctx.pins.patches {
                    out.push_str(&format!("{patch} = {spec}\n"));
                }
            }
        }
        RuneSource::LocalPath(root) => {
            let root = root.to_string_lossy().replace('\\', "/");
            out.push_str(&format!("rune = {{ path = \"{root}/crates/rune\" }}\n"));
            out.push_str(&format!(
                "rune-kit = {{ path = \"{root}/crates/rune-kit\" }}\n"
            ));
            out.push_str(&format!(
                "rune-theme-opencode = {{ path = \"{root}/themes/opencode\" }}\n"
            ));
            if !ctx.pins.patches.is_empty() {
                out.push('\n');
                out.push_str(
                    "# Cargo does not inherit [patch.crates-io] from dependencies; match Rune's root Cargo.toml.\n",
                );
                out.push_str("[patch.crates-io]\n");
                for patch in &ctx.pins.patches {
                    out.push_str(&format!(
                        "{patch} = {{ path = \"{root}/vendor/{patch}\" }}\n"
                    ));
                }
            }
        }
    }
}

pub fn rune_toml(ctx: &ProjectCtx<'_>) -> String {
    let mut out = String::new();
    if ctx.has_desktop {
        out.push_str(
            "[dev]\npatch = [\"crates/app/src/view.rs\", \"crates/app/src/ui/**/*.rs\"]\nfeatures = []\nbin = \"desktop\"\n",
        );
    } else if ctx.has_web {
        out.push_str(&format!(
            "[dev]\npatch = [\"src/view.rs\", \"src/ui/**/*.rs\"]\nfeatures = []\nbin = \"{}\"\n",
            ctx.preview_bin_name()
        ));
    } else {
        out.push_str("[dev]\npatch = [\"src/view.rs\", \"src/ui/**/*.rs\"]\nfeatures = []\n");
    }
    if ctx.has_android {
        out.push_str(
            "\n[android]\npackage = \"app\"\nmanifest = \"mobile/android/AndroidManifest.xml\"\nres = \"mobile/android/res\"\n",
        );
    }
    out
}

/// Offline pin file for `rune check --pins-only`. Only upstream git pins qualify.
pub fn rune_pin_json(ctx: &ProjectCtx<'_>) -> Option<String> {
    let RuneSource::Git { url, rev } = &ctx.pins.source else {
        return None;
    };
    if !pins::is_upstream_rune_url(url) {
        return None;
    }
    if rev.len() != 40 || !rev.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut patches = ctx.pins.patches.clone();
    patches.sort();
    patches.dedup();

    let mut out = String::new();
    out.push_str("{\n");
    out.push_str(&format!("  \"repo\": \"{}\",\n", pins::DEFAULT_REPO_URL));
    out.push_str(&format!("  \"rev\": \"{rev}\",\n"));
    out.push_str("  \"required_patches\": [");
    if patches.is_empty() {
        out.push_str("]\n}\n");
        return Some(out);
    }
    out.push('\n');
    for (index, name) in patches.iter().enumerate() {
        out.push_str(&format!("    \"{name}\""));
        if index + 1 < patches.len() {
            out.push(',');
        }
        out.push('\n');
    }
    out.push_str("  ]\n}\n");
    Some(out)
}
