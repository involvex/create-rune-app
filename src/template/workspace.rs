use super::ProjectCtx;
use crate::pins::RuneSource;

pub fn root_cargo_toml(ctx: &ProjectCtx<'_>) -> String {
    let mut members = vec![r#"    "crates/app","#.to_string()];
    if ctx.has_desktop {
        members.push(r#"    "crates/desktop","#.to_string());
    }
    if ctx.has_android {
        members.push(r#"    "xtask","#.to_string());
    }

    let mut out = String::new();
    out.push_str("[workspace]\n");
    out.push_str("resolver = \"3\"\n");
    out.push_str("members = [\n");
    out.push_str(&members.join("\n"));
    out.push_str("\n]\n\n");

    out.push_str("[workspace.package]\n");
    out.push_str("edition = \"2024\"\n");
    out.push_str("license = \"MIT\"\n\n");

    out.push_str("[workspace.dependencies]\n");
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
            out.push_str(&format!("rune-kit = {{ path = \"{root}/crates/rune-kit\" }}\n"));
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

    out.push_str(
        "\n[profile.rune-hot]\ninherits = \"dev\"\ndebug = 0\nincremental = true\n\n[profile.rune-hot.package.png]\nopt-level = 3\n\n[profile.rune-hot.package.fdeflate]\nopt-level = 3\n",
    );
    out
}

pub fn rune_toml(ctx: &ProjectCtx<'_>) -> String {
    let bin = if ctx.has_desktop {
        "desktop"
    } else {
        &ctx.opts.name
    };
    format!(
        "[dev]\npatch = [\"crates/app/src/view.rs\", \"crates/app/src/ui/**/*.rs\"]\nfeatures = []\nbin = \"{bin}\"\n"
    )
}
