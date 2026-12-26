//! Offline generate assertions (no network, no full Rune compile).

use std::fs;
use std::path::{Path, PathBuf};

use create_rune_app::args::{GenerateArgs, Options, Platform, UiKind};
use create_rune_app::pins::{ResolvedPins, RuneSource};
use create_rune_app::skills::SkillId;
use create_rune_app::template::{self, ProjectCtx};

fn pins_fixture() -> ResolvedPins {
    ResolvedPins {
        source: RuneSource::Git {
            url: "https://github.com/anomalyco/rune".into(),
            rev: "abcdef0123456789abcdef0123456789abcdef01".into(),
        },
        patches: vec![],
        anomaly_ui: None,
    }
}

fn anomaly_pins_fixture() -> ResolvedPins {
    ResolvedPins {
        source: RuneSource::Git {
            url: "https://github.com/anomalyco/rune".into(),
            rev: "38e0c245a4c475db2c136aa57733b259cca7cb53".into(),
        },
        patches: vec![],
        anomaly_ui: Some(create_rune_app::pins::AnomalyUiPin {
            url: "https://github.com/anomalyco/anomaly-rune-ui".into(),
            rev: "6a2a93f2678aad6aa69612ad16f8e03253068aed".into(),
        }),
    }
}

fn opts(platforms: Vec<Platform>, ui: UiKind) -> Options {
    Options {
        target: PathBuf::from("demo-app"),
        name: "demo-app".into(),
        identifier: "com.example.demo_app".into(),
        platforms,
        ui,
        skills: vec![SkillId::RuneKit],
        git: None,
        rev: None,
        rune_path: None,
        force: false,
        no_git: true,
        no_lockfile: true,
    }
}

fn write_tree(root: &Path, ctx: &ProjectCtx<'_>) {
    let app_src = root.join(ctx.app_src_dir());
    fs::create_dir_all(&app_src).unwrap();
    fs::write(root.join("Cargo.toml"), template::root_cargo_toml(ctx)).unwrap();
    fs::write(root.join("rune.toml"), template::rune_toml(ctx)).unwrap();
    if ctx.has_desktop {
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), template::desktop_main_rs(ctx)).unwrap();
        fs::write(
            root.join("crates/app/Cargo.toml"),
            template::app_cargo_toml(ctx),
        )
        .unwrap();
    } else if ctx.has_web {
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), template::web_preview_main_rs(ctx)).unwrap();
    }
    fs::write(app_src.join("lib.rs"), template::app_lib_rs(ctx)).unwrap();
    fs::write(app_src.join("view.rs"), template::app_view_rs(ctx)).unwrap();
}

fn kit_app(platforms: Vec<Platform>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(platforms, UiKind::Kit);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);
    dir
}

fn run_generate(root: &Path, name: Option<&str>, list: bool, force: bool) -> anyhow::Result<()> {
    create_rune_app::generate::run(GenerateArgs {
        name: name.map(str::to_string),
        list,
        force,
        path: Some(root.to_path_buf()),
    })
}

#[test]
fn generate_button_and_todo_write_ui_modules() {
    let dir = kit_app(vec![Platform::Desktop, Platform::Android]);
    let root = dir.path();
    run_generate(root, Some("button"), false, false).unwrap();
    run_generate(root, Some("todo"), false, false).unwrap();

    let button = fs::read_to_string(root.join("crates/app/src/ui/button.rs")).unwrap();
    assert!(button.contains("Button::new"));
    let todo = fs::read_to_string(root.join("crates/app/src/ui/todo.rs")).unwrap();
    assert!(todo.contains("Add a todo"));

    let ui_mod = fs::read_to_string(root.join("crates/app/src/ui/mod.rs")).unwrap();
    assert!(ui_mod.contains("pub mod button;"));
    assert!(ui_mod.contains("pub mod todo;"));

    let lib = fs::read_to_string(root.join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("mod ui;"));
}

#[test]
fn generate_list_includes_components_and_recipes() {
    let text = {
        // `--list` does not need a project root.
        create_rune_app::generate::run(GenerateArgs {
            name: None,
            list: true,
            force: false,
            path: None,
        })
        .unwrap();
        create_rune_app::generate::catalog_list_for_tests()
    };
    assert!(text.contains("button"));
    assert!(text.contains("component"));
    assert!(text.contains("todo"));
    assert!(text.contains("recipe"));
}

#[test]
fn unknown_name_fails() {
    let dir = kit_app(vec![Platform::Desktop]);
    let err = run_generate(dir.path(), Some("not-a-widget"), false, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("unknown generate target"), "{err}");
}

#[test]
fn missing_rune_toml_fails() {
    let dir = tempfile::tempdir().unwrap();
    let err = run_generate(dir.path(), Some("button"), false, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("rune.toml"), "{err}");
}

#[test]
fn existing_file_without_force_fails() {
    let dir = kit_app(vec![Platform::Desktop]);
    run_generate(dir.path(), Some("button"), false, false).unwrap();
    let err = run_generate(dir.path(), Some("button"), false, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("--force"), "{err}");
    run_generate(dir.path(), Some("button"), false, true).unwrap();
}

#[test]
fn drop_files_refuses_web_only() {
    let dir = kit_app(vec![Platform::Web]);
    let err = run_generate(dir.path(), Some("drop-files"), false, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("desktop"), "{err}");
}

#[test]
fn generate_fetch_inserts_rune_json_on_the_same_pin() {
    let dir = kit_app(vec![Platform::Desktop, Platform::Web]);
    run_generate(dir.path(), Some("fetch"), false, false).unwrap();
    let root = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(root.contains("rune-json"));
    assert!(root.contains("abcdef0123456789abcdef0123456789abcdef01"));
    let app = fs::read_to_string(dir.path().join("crates/app/Cargo.toml")).unwrap();
    assert!(app.contains("rune-json = { workspace = true }"));
    assert!(app.contains("js-sys"));
    assert!(app.contains("web-sys"));
    assert!(app.contains("default-features = false"));
    assert!(!app.contains("\"jspi\""));
    let fetch = fs::read_to_string(dir.path().join("crates/app/src/ui/fetch.rs")).unwrap();
    assert!(fetch.contains("js_sys::futures::spawn_local"));
    assert!(fetch.contains("js_sys::futures::JsFuture"));
}

#[test]
fn generate_hover_card_table_tree_markdown_keep_current_kit_calls() {
    let dir = kit_app(vec![Platform::Desktop]);
    let root = dir.path();
    run_generate(root, Some("hover-card"), false, false).unwrap();
    run_generate(root, Some("table"), false, false).unwrap();
    run_generate(root, Some("tree"), false, false).unwrap();
    run_generate(root, Some("markdown"), false, false).unwrap();

    let hover = fs::read_to_string(root.join("crates/app/src/ui/hover_card.rs")).unwrap();
    assert!(hover.contains("HoverCard::new"));
    assert!(hover.contains(".build(k, layer)"));

    let table = fs::read_to_string(root.join("crates/app/src/ui/table.rs")).unwrap();
    assert!(table.contains("Table::new"));
    assert!(table.contains(".build(s, k)"));

    let tree = fs::read_to_string(root.join("crates/app/src/ui/tree.rs")).unwrap();
    assert!(tree.contains("FileTree::new().build_paths"));
    assert!(tree.contains(".build(s, k)"));

    let markdown = fs::read_to_string(root.join("crates/app/src/ui/markdown.rs")).unwrap();
    assert!(markdown.contains("Markdown::new(SOURCE).build(k)"));
    let app = fs::read_to_string(root.join("crates/app/Cargo.toml")).unwrap();
    assert!(app.contains("markdown"));
}

#[test]
fn generate_refuses_anomaly_apps() {
    let dir = tempfile::tempdir().unwrap();
    let pins = anomaly_pins_fixture();
    let opts = opts(vec![Platform::Desktop], UiKind::Anomaly);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);
    let err = run_generate(dir.path(), Some("button"), false, false)
        .unwrap_err()
        .to_string();
    assert!(err.contains("anomaly-rune-ui"), "{err}");
}

#[test]
fn scaffold_cli_still_defaults_to_path() {
    let argv = vec![
        "create-rune-app".into(),
        "my-app".into(),
        "--yes".into(),
        "--no-skills".into(),
        "--platforms".into(),
        "desktop".into(),
    ];
    let cli = create_rune_app::args::Cli::parse_from(&argv);
    assert!(cli.command.is_none());
    let opts = cli.into_options().unwrap();
    assert_eq!(opts.target, PathBuf::from("my-app"));
}

#[test]
fn cargo_argv_generate_is_a_subcommand() {
    let argv = create_rune_app::normalize_argv(vec![
        "cargo-create-rune-app".into(),
        "create-rune-app".into(),
        "generate".into(),
        "button".into(),
    ]);
    let cli = create_rune_app::args::Cli::parse_from(&argv);
    match cli.command {
        Some(create_rune_app::args::Command::Generate(args)) => {
            assert_eq!(args.name.as_deref(), Some("button"));
        }
        other => panic!("expected generate subcommand, got {other:?}"),
    }
}
