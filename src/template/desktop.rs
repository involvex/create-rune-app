use super::ProjectCtx;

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

/// Native preview binary for web-only / android+web scaffolds (`src/main.rs`).
pub fn web_preview_main_rs(ctx: &ProjectCtx<'_>) -> String {
    format!(
        r#"#![forbid(unsafe_code)]

fn main() {{
    {lib}::start();
}}
"#,
        lib = ctx.lib_stem
    )
}
