use super::ProjectCtx;

pub fn app_cargo_toml(ctx: &ProjectCtx<'_>) -> String {
    let crate_types = if ctx.needs_cdylib() {
        r#"crate-type = ["cdylib", "rlib"]"#
    } else {
        r#"crate-type = ["rlib"]"#
    };
    let mut deps = String::from(
        "rune = { workspace = true }\nrune-kit = { workspace = true }\nrune-theme-opencode = { workspace = true }\n",
    );
    if ctx.ui_anomaly {
        deps.push_str("rune-headless = { workspace = true }\n");
        deps.push_str("anomaly-rune-ui = { workspace = true }\n");
    }
    let wasm_deps = if ctx.has_web {
        "\n[target.'cfg(target_arch = \"wasm32\")'.dependencies]\nwasm-bindgen = \"0.2\"\n"
    } else {
        ""
    };
    format!(
        r#"[package]
name = "app"
version = "0.1.0"
edition.workspace = true
license.workspace = true
publish = false

[lib]
name = "{lib}"
{crate_types}

[features]
hot = ["rune/hot"]

[dependencies]
{deps}{wasm_deps}"#,
        lib = ctx.lib_stem,
        crate_types = crate_types,
        deps = deps,
        wasm_deps = wasm_deps
    )
}

pub fn app_lib_rs(ctx: &ProjectCtx<'_>) -> String {
    if ctx.ui_anomaly {
        return anomaly_lib_rs(ctx);
    }

    let android_block = if ctx.has_android {
        r#"

#[cfg(target_os = "android")]
pub fn start() {
    rune::App::new(AppSpec::<State> {
        scenes: &[("on", |s| s.on = true)],
        ..AppSpec::new(
            TITLE,
            (390.0, 844.0),
            State::default,
            view::view,
        )
    })
    .run();
}

#[cfg(target_os = "android")]
rune::android_main!(start);
"#
    } else {
        ""
    };

    let web_block = web_start_block(ctx);

    format!(
        r#"#![forbid(unsafe_code)]

mod view;

use rune::AppSpec;

pub use view::view;

pub const TITLE: &str = "{title}";

#[derive(Default)]
pub struct State {{
    pub on: bool,
    pub nav: usize,
}}

pub fn desktop_spec() -> AppSpec<State> {{
    AppSpec::<State> {{
        scenes: &[("on", |s| s.on = true)],
        ..AppSpec::new(TITLE, (960.0, 640.0), State::default, view::view)
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;
    use rune::{{Env, Runtime}};

    #[test]
    fn shell_renders_toolbar_sidebar_and_switch() {{
        let mut rt = Runtime::new(State::default(), view::view, (960.0, 640.0), Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("toolbar").is_some());
        assert!(rt.find("sidebar").is_some());
        assert!(rt.find("switch").is_some());
        assert!(rt.find("content").is_some());
    }}

    #[test]
    fn tapping_the_switch_toggles_state() {{
        let mut rt = Runtime::new(State::default(), view::view, (960.0, 640.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("switch").expect("switch");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.on);
    }}
}}
{android_block}{web_block}"#,
        title = ctx.title,
        android_block = android_block,
        web_block = web_block
    )
}

/// wasm `start` (and native preview when there is no desktop package).
fn web_start_block(ctx: &ProjectCtx<'_>) -> String {
    if !ctx.has_web {
        return String::new();
    }
    let cfg = if ctx.has_android {
        "#[cfg(not(target_os = \"android\"))]\n"
    } else {
        ""
    };
    format!(
        r#"
{cfg}#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {{
    rune::run(desktop_spec());
}}
"#
    )
}

fn anomaly_lib_rs(ctx: &ProjectCtx<'_>) -> String {
    format!(
        r#"#![forbid(unsafe_code)]

mod view;

use rune::AppSpec;

pub use view::view;

pub const TITLE: &str = "{title}";

#[derive(Default)]
pub struct State {{
    pub dark: bool,
    pub launch_at_login: bool,
}}

pub fn desktop_spec() -> AppSpec<State> {{
    AppSpec::new(TITLE, (960.0, 640.0), State::default, view::view)
}}

#[cfg(test)]
mod tests {{
    use super::*;
    use rune::{{Env, Runtime}};

    #[test]
    fn settings_page_renders_login_row() {{
        let mut rt = Runtime::new(State::default(), view::view, (960.0, 640.0), Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("login").is_some());
        assert!(rt.find("general").is_some());
    }}

    #[test]
    fn tapping_login_switch_toggles_state() {{
        let mut rt = Runtime::new(State::default(), view::view, (960.0, 640.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("login").expect("login");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.launch_at_login);
    }}
}}
"#,
        title = ctx.title
    )
}

pub fn app_view_rs(ctx: &ProjectCtx<'_>) -> String {
    if ctx.ui_anomaly {
        return anomaly_view_rs();
    }
    kit_view_rs()
}

fn anomaly_view_rs() -> String {
    r#"//! Hot-patchable anomaly-rune-ui settings page. Prefer editing function bodies under `rune dev`.

use anomaly_rune_ui::{DensityProfile, Paint, SettingsRow, SettingsSection, page};
use rune::{Cx, El};

use crate::State;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    // `None` follows the system appearance; `Some(bool)` forces light/dark.
    let appearance = if s.dark { Some(true) } else { None };
    let p = Paint::from_cx(cx, appearance, DensityProfile::Utility);
    let startup = SettingsSection::new("startup", "Startup").row(
        SettingsRow::new("login", "Launch at login")
            .description("Start when you log in.")
            .switch(s.launch_at_login, |s: &mut State, on| s.launch_at_login = on)
            .build(p),
    );
    page(p, "general", [startup.build(p)])
}
"#
    .to_string()
}

fn kit_view_rs() -> String {
    r#"//! Hot-patchable shell. Prefer editing function bodies under `rune dev`.

use rune::{Cx, El, Spring, TextStyle, col, el, row, spacer, text};
use rune_kit::{Button, Kit, Switch};

use crate::State;

const TITLEBAR_H: f32 = 28.0;
const TOOLBAR_H: f32 = 50.0;
const SIDEBAR_W: f32 = 220.0;
const RADIUS: f32 = 6.0;
const SPRING: Spring = Spring::new(0.28, 0.0);

const FONT_UI: TextStyle = TextStyle::new(12.0, 440.0).lh(16.0);
const FONT_UI_SEMIBOLD: TextStyle = TextStyle::new(12.0, 600.0).lh(16.0);
const FONT_MD: TextStyle = TextStyle::new(14.0, 600.0).lh(19.0).tracking(-0.05);

fn titlebar_h() -> f32 {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        TITLEBAR_H
    } else {
        0.0
    }
}

fn nav_item(k: &Kit, label: &str, key: &str, selected: bool, index: usize) -> El {
    let bg = if selected {
        k.c.layer_01
    } else {
        k.c.bg_base.alpha(0.0)
    };
    row()
        .key(key)
        .w_full()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .center_y()
        .radius(RADIUS)
        .fill(bg)
        .motion(SPRING)
        .on_press(move |s: &mut State| s.nav = index)
        .child(
            el()
                .size(8.0, 8.0)
                .radius(4.0)
                .fill(if selected {
                    k.c.bg_accent
                } else {
                    k.c.border_base
                }),
        )
        .child(
            text(label)
                .font(if selected { FONT_UI_SEMIBOLD } else { FONT_UI })
                .color(if selected {
                    k.c.text_base
                } else {
                    k.c.text_muted
                }),
        )
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let k = rune_theme_opencode::kit(dark);
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_pad = bottom.max(cx.keyboard_inset());

    let title_strip = el()
        .key("titlebar")
        .w_full()
        .h(titlebar_h())
        .fill(k.c.bg_deep);

    let toolbar = row()
        .key("toolbar")
        .w_full()
        .h(TOOLBAR_H)
        .px(12.0)
        .gap(8.0)
        .center_y()
        .fill(k.c.bg_deep)
        .child(text(crate::TITLE).font(FONT_MD).color(k.c.text_base))
        .child(spacer())
        .child(
            Button::new(if s.on { "Lights on" } else { "Lights off" })
                .on_press(|s: &mut State| s.on = !s.on)
                .build(&k)
                .key("toolbar-toggle"),
        );

    let hairline = el().w_full().h(1.0).fill(k.c.border_muted);

    let sidebar = col()
        .key("sidebar")
        .w(SIDEBAR_W)
        .h_full()
        .padding(8.0)
        .gap(4.0)
        .fill(k.c.bg_base)
        .child(nav_item(&k, "Home", "nav-home", s.nav == 0, 0))
        .child(nav_item(&k, "Settings", "nav-settings", s.nav == 1, 1))
        .child(nav_item(&k, "About", "nav-about", s.nav == 2, 2));

    let body_copy = match s.nav {
        1 => "Settings — tweak switches and keep edits in view.rs for hot patch.",
        2 => "About — a create-rune-app shell using rune-kit and the OpenCode theme.",
        _ => "Home — desktop and Android share this view. Safe-area padding keeps content clear of system chrome.",
    };

    let content = col()
        .key("content")
        .w_full()
        .h_full()
        .padding(20.0)
        .gap(16.0)
        .fill(k.c.layer_01)
        .child(text(body_copy).font(FONT_UI).color(k.c.text_muted))
        .child(
            col()
                .key("card")
                .w(320.0)
                .padding(16.0)
                .gap(12.0)
                .radius(RADIUS)
                .fill(k.c.bg_base)
                .border(1.0, k.c.border_muted)
                .child(text("Quick toggle").font(FONT_UI_SEMIBOLD).color(k.c.text_base))
                .child(
                    Switch::new(s.on)
                        .label("Enable feature")
                        .on_toggle(|s: &mut State| s.on = !s.on)
                        .build(&k)
                        .key("switch"),
                ),
        );

    let body = row()
        .key("body")
        .w_full()
        .grow(1.0)
        .child(sidebar)
        .child(el().w(1.0).h_full().fill(k.c.border_muted))
        .child(content);

    col()
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom_pad)
        .pl(left)
        .fill(k.c.bg_base)
        .child(title_strip)
        .child(toolbar)
        .child(hairline)
        .child(body)
}
"#
    .to_string()
}
