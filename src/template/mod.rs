//! Rendered file contents for a new Rune workspace.

mod android;
mod app;
mod desktop;
mod docs;
mod workspace;

pub use android::{android_manifest, android_res_files};
pub use app::{app_cargo_toml, app_lib_rs, app_view_rs};
pub use desktop::{desktop_main_rs, web_preview_main_rs};
pub use docs::{agents_md, gitignore, project_readme};
pub use workspace::{root_cargo_toml, rune_pin_json, rune_toml};

use crate::args::{Options, Platform, UiKind};
use crate::name::{display_title, lib_stem};
use crate::pins::{ResolvedPins, RuneSource};

#[derive(Debug, Clone)]
pub struct ProjectCtx<'a> {
    pub opts: &'a Options,
    pub pins: &'a ResolvedPins,
    pub title: String,
    pub lib_stem: String,
    pub has_desktop: bool,
    pub has_android: bool,
    pub has_web: bool,
    pub ui_anomaly: bool,
}

impl<'a> ProjectCtx<'a> {
    pub fn new(opts: &'a Options, pins: &'a ResolvedPins) -> Self {
        Self {
            opts,
            pins,
            title: display_title(&opts.name),
            lib_stem: lib_stem(&opts.name),
            has_desktop: opts.platforms.contains(&Platform::Desktop),
            has_android: opts.platforms.contains(&Platform::Android),
            has_web: opts.platforms.contains(&Platform::Web),
            ui_anomaly: opts.ui == UiKind::Anomaly,
        }
    }

    pub fn git_spec(&self) -> Option<(String, String)> {
        match &self.pins.source {
            RuneSource::Git { url, rev } => Some((url.clone(), rev.clone())),
            RuneSource::LocalPath(_) => None,
        }
    }

    pub fn path_root(&self) -> Option<String> {
        match &self.pins.source {
            RuneSource::LocalPath(p) => Some(p.to_string_lossy().replace('\\', "/")),
            RuneSource::Git { .. } => None,
        }
    }

    /// Directory that holds `lib.rs` / `view.rs` for this layout.
    pub fn app_src_dir(&self) -> &'static str {
        if self.has_desktop {
            "crates/app/src"
        } else {
            "src"
        }
    }

    /// wasm / Android hosts need a `cdylib`; desktop-only stays an `rlib`.
    pub fn needs_cdylib(&self) -> bool {
        self.has_android || self.has_web
    }

    /// Native preview binary when there is no desktop package.
    pub fn preview_bin_name(&self) -> &'static str {
        "app"
    }
}

/// WEB.md all-browser wasm `rune` features. Omits the default `jspi` feature.
pub const WASM_RUNE_WEB_FEATURES: &str = r#""a11y-tree", "cpu-boot", "embedded-fonts", "partial-damage", "retained-paint", "text-edit", "web-browser""#;

/// App-crate `rune` dependency. Web-capable apps disable default features so wasm stays off `jspi`.
pub fn app_rune_dep_line(ctx: &ProjectCtx<'_>) -> String {
    if ctx.has_web {
        format!(
            "rune = {{ workspace = true, default-features = false, features = [{WASM_RUNE_WEB_FEATURES}] }}\n"
        )
    } else {
        "rune = { workspace = true }\n".into()
    }
}

/// Native `rune` defaults plus wasm-only `wasm-bindgen` for web-capable app crates.
pub fn web_target_dep_tables(ctx: &ProjectCtx<'_>) -> String {
    if !ctx.has_web {
        return String::new();
    }
    "\n[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]\nrune = { workspace = true }\n\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\n".into()
}
