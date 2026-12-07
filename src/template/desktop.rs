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

pub fn desktop_main_rs(_ctx: &ProjectCtx<'_>) -> String {
    r#"#![forbid(unsafe_code)]

fn main() {
    rune::run(app::desktop_spec());
}
"#
    .to_string()
}
