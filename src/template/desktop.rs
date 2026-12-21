use super::ProjectCtx;

pub fn desktop_cargo_toml(_ctx: &ProjectCtx<'_>) -> String {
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
app = { path = "../app" }
rune = { workspace = true }
"#
    .to_string()
}

pub fn desktop_main_rs(ctx: &ProjectCtx<'_>) -> String {
    format!(
        r#"#![forbid(unsafe_code)]

fn main() {{
    // Package is `app`; the lib stem is `{lib}` for Android `dev.rune.lib_name`.
    rune::run({lib}::desktop_spec());
}}
"#,
        lib = ctx.lib_stem
    )
}
