//! Offline scaffold integration tests (no network, no full Rune compile).

use std::fs;
use std::path::PathBuf;

use create_rune_app::args::{Options, Platform, UiKind};
use create_rune_app::name::{default_identifier, validate_identifier, validate_package_name};
use create_rune_app::pins::{
    AnomalyUiPin, ResolvedPins, RuneSource, patches_from_manifest, rune_git_pin_from_manifest,
};
use create_rune_app::skills::SkillId;
use create_rune_app::template::{self, ProjectCtx};

const LEGACY_PATCHES: &[&str] = &[
    "naga",
    "parley_engine",
    "sctk-adwaita",
    "wgpu-hal",
    "winit",
];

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
        anomaly_ui: Some(AnomalyUiPin {
            url: "https://github.com/anomalyco/anomaly-rune-ui".into(),
            rev: "6a2a93f2678aad6aa69612ad16f8e03253068aed".into(),
        }),
    }
}

fn opts(platforms: Vec<Platform>, skills: Vec<SkillId>) -> Options {
    opts_ui(platforms, skills, UiKind::Kit)
}

fn opts_ui(platforms: Vec<Platform>, skills: Vec<SkillId>, ui: UiKind) -> Options {
    Options {
        target: PathBuf::from("demo-app"),
        name: "demo-app".into(),
        identifier: "com.example.demo_app".into(),
        platforms,
        ui,
        skills,
        git: None,
        rev: None,
        rune_path: None,
        force: false,
        no_git: true,
        no_lockfile: true,
    }
}

fn write_tree(root: &std::path::Path, ctx: &ProjectCtx<'_>) {
    fs::create_dir_all(root.join("crates/app/src")).unwrap();
    fs::write(root.join("Cargo.toml"), template::root_cargo_toml(ctx)).unwrap();
    fs::write(root.join("rune.toml"), template::rune_toml(ctx)).unwrap();
    fs::write(
        root.join("crates/app/Cargo.toml"),
        template::app_cargo_toml(ctx),
    )
    .unwrap();
    fs::write(root.join("crates/app/src/lib.rs"), template::app_lib_rs(ctx)).unwrap();
    fs::write(
        root.join("crates/app/src/view.rs"),
        template::app_view_rs(ctx),
    )
    .unwrap();
    fs::write(root.join("README.md"), template::project_readme(ctx)).unwrap();
    fs::write(root.join("AGENTS.md"), template::agents_md(ctx)).unwrap();

    if ctx.has_desktop {
        fs::create_dir_all(root.join("crates/desktop/src")).unwrap();
        fs::write(
            root.join("crates/desktop/Cargo.toml"),
            template::desktop_cargo_toml(ctx),
        )
        .unwrap();
        fs::write(
            root.join("crates/desktop/src/main.rs"),
            template::desktop_main_rs(ctx),
        )
        .unwrap();
    }
    if ctx.has_android {
        fs::create_dir_all(root.join("mobile/android")).unwrap();
        fs::create_dir_all(root.join("xtask/src")).unwrap();
        fs::create_dir_all(root.join(".cargo")).unwrap();
        fs::write(
            root.join("mobile/android/AndroidManifest.xml"),
            template::android_manifest(ctx),
        )
        .unwrap();
        for (rel, body) in template::android_res_files() {
            let path = root.join("mobile/android/res").join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            fs::write(path, body).unwrap();
        }
        fs::write(
            root.join("xtask/Cargo.toml"),
            template::xtask_cargo_toml(ctx),
        )
        .unwrap();
        fs::write(root.join("xtask/src/main.rs"), template::xtask_main_rs(ctx)).unwrap();
        fs::write(
            root.join(".cargo/config.toml"),
            "[alias]\nxtask = \"run --package xtask --\"\n",
        )
        .unwrap();
    }
    for skill in &ctx.opts.skills {
        let dir = root.join(".agents/skills").join(skill.as_str());
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("SKILL.md"), skill.markdown()).unwrap();
    }
}

#[test]
fn package_and_identifier_validation() {
    assert!(validate_package_name("demo-app").is_ok());
    assert!(validate_package_name("match").is_err());
    assert!(validate_identifier("com.example.demo_app").is_ok());
    assert_eq!(default_identifier("demo-app"), "com.example.demo_app");
}

#[test]
fn workspace_manifest_shares_one_rev() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let toml = template::root_cargo_toml(&ctx);
    assert!(toml.contains("rev = \"abcdef0123456789abcdef0123456789abcdef01\""));
    assert!(toml.contains("rune = { git"));
    assert!(toml.contains("rune-kit = { git"));
    assert!(toml.contains("rune-theme-opencode = { git"));
    assert!(!toml.contains("[patch.crates-io]"));
    assert!(toml.contains("[profile.rune-hot]"));
    assert!(!toml.contains("package.png"));
    assert!(!toml.contains("package.fdeflate"));
    let count = toml.matches("abcdef0123456789abcdef0123456789abcdef01").count();
    assert_eq!(count, 3);
}

#[test]
fn kit_view_matches_current_rune_el_api() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let view = template::app_view_rs(&ctx);
    assert!(view.contains("cx: &mut Cx<State>"));
    assert!(view.contains(".padding(8.0)"));
    assert!(view.contains(".padding(20.0)"));
    assert!(view.contains(".padding(16.0)"));
    assert!(view.contains(".grow(1.0)"));
    assert!(!view.contains(".grow()"));

    let desktop = template::desktop_main_rs(&ctx);
    assert!(desktop.contains("rune::run(demo_app::desktop_spec())"));
    assert!(!desktop.contains("rune::run(app::desktop_spec())"));
}

#[test]
fn android_manifest_theme_and_lib_name() {
    let pins = pins_fixture();
    let opts = opts(
        vec![Platform::Desktop, Platform::Android],
        vec![SkillId::RuneAndroid],
    );
    let ctx = ProjectCtx::new(&opts, &pins);
    let manifest = template::android_manifest(&ctx);
    assert!(manifest.contains(
        r#"android:theme="@android:style/Theme.DeviceDefault.NoActionBar""#
    ));
    assert!(manifest.contains(r#"android:windowSoftInputMode="adjustNothing""#));
    assert!(manifest.contains(r#"android:value="demo_app""#));
    assert!(manifest.contains("com.example.demo_app.rune.clipboard"));
    assert!(manifest.contains(r#"android:launchMode="singleTask""#));
    assert!(manifest.contains(r#"android:icon="@mipmap/ic_launcher""#));
    assert!(manifest.contains(r#"android:roundIcon="@mipmap/ic_launcher_round""#));
}

#[test]
fn android_xtask_packaging_helpers() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Android], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let xtask = template::xtask_main_rs(&ctx);
    assert!(xtask.contains("fn resolve_kotlinc"));
    assert!(xtask.contains("RUNE_KOTLINC"));
    assert!(xtask.contains("fn windows_runnable"));
    assert!(xtask.contains("fn cargo_target_dir"));
    assert!(xtask.contains("fn script_or_program"));
    assert!(xtask.contains("fn command_path"));
    assert!(xtask.contains("compiled-res"));
    assert!(xtask.contains(r#"arg("compile")"#));
    assert!(xtask.contains("CARGO_TARGET_DIR"));
    assert!(xtask.contains("@mipmap/"));
    assert!(xtask.contains("no .flat files"));
    assert!(xtask.contains("fn read_rune_pin"));
    assert!(xtask.contains("fn github_raw_url"));
    assert!(xtask.contains("enum RunePin"));
    assert!(xtask.contains("RunePin::Path"));
    assert!(xtask.contains("RunePin::Git"));
    assert!(xtask.contains("android/src/main/java/dev/rune"));
    assert!(!xtask.contains("anomalyco/rune/{rev}"));
    assert!(!xtask.contains("fn read_rune_rev"));

    let cargo = template::xtask_cargo_toml(&ctx);
    assert!(cargo.contains(&format!("name = \"{}-xtask\"", ctx.lib_stem)));
    assert!(!cargo.contains("name = \"xtask\"\npath"));
}

#[test]
fn android_xtask_follows_git_and_path_pins() {
    let opts = opts(vec![Platform::Android], vec![]);

    let custom_pins = ResolvedPins {
        source: RuneSource::Git {
            url: "https://github.com/example/rune-fork".into(),
            rev: "deadbeefdeadbeefdeadbeefdeadbeefdeadbeef".into(),
        },
        patches: vec![],
        anomaly_ui: None,
    };
    let custom_ctx = ProjectCtx::new(&opts, &custom_pins);
    let custom_root = template::root_cargo_toml(&custom_ctx);
    assert!(custom_root.contains("git = \"https://github.com/example/rune-fork\""));
    assert!(custom_root.contains("rev = \"deadbeefdeadbeefdeadbeefdeadbeefdeadbeef\""));
    let git_xtask = template::xtask_main_rs(&custom_ctx);
    assert!(git_xtask.contains(r#"extract_quoted(line, "git")"#));
    assert!(git_xtask.contains(r#"extract_quoted(line, "rev")"#));
    assert!(git_xtask.contains(r#"extract_quoted(line, "path")"#));
    assert!(git_xtask.contains("section != \"[workspace.dependencies]\""));
    assert!(git_xtask.contains("github_raw_url(url, rev, &rel)"));
    assert!(git_xtask.contains("raw.githubusercontent.com/{rest}/{rev}/{path}"));
    assert!(git_xtask.contains("fn fnv1a64"));
    assert!(git_xtask.contains("manifest_dir.join"));
    assert!(!git_xtask.contains("anomalyco/rune/{rev}"));

    let path_pins = ResolvedPins {
        source: RuneSource::LocalPath(PathBuf::from("/tmp/rune-checkout")),
        patches: vec![],
        anomaly_ui: None,
    };
    let path_ctx = ProjectCtx::new(&opts, &path_pins);
    let root = template::root_cargo_toml(&path_ctx);
    assert!(root.contains("rune = { path = \"/tmp/rune-checkout/crates/rune\" }"));
    assert!(!root.contains("rev = \""));
    assert!(!root.contains("[patch.crates-io]"));
    let path_xtask = template::xtask_main_rs(&path_ctx);
    let path_idx = path_xtask
        .find(r#"extract_quoted(line, "path")"#)
        .expect("path extract");
    let git_idx = path_xtask
        .find(r#"extract_quoted(line, "git")"#)
        .expect("git extract");
    assert!(path_idx < git_idx, "path pins must be preferred over git");
    assert!(path_xtask.contains(r#"rune_crate.join("android/src/main/java/dev/rune")"#));
    assert!(path_xtask.contains("Using Kotlin host from path pin"));
    assert!(path_xtask.contains("expected under the path-pinned rune crate"));
}

#[test]
fn desktop_only_omits_android_files() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop], vec![SkillId::RuneUi, SkillId::RuneCli]);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(dir.path().join("crates/desktop/src/main.rs").is_file());
    assert!(!dir.path().join("mobile/android/AndroidManifest.xml").exists());
    assert!(!dir.path().join("xtask/src/main.rs").exists());
    assert!(dir.path().join(".agents/skills/rune-ui/SKILL.md").is_file());
    assert!(dir.path().join(".agents/skills/rune-cli/SKILL.md").is_file());
    assert!(!dir.path().join(".agents/skills/rune-android").exists());
    assert!(!dir.path().join(".cursor/skills").exists());
    assert!(!dir.path().join(".opencode/skills").exists());
}

#[test]
fn desktop_android_writes_skills_only_under_agents() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(
        vec![Platform::Desktop, Platform::Android],
        vec![
            SkillId::RuneUi,
            SkillId::RuneCli,
            SkillId::RuneKit,
            SkillId::RuneAndroid,
        ],
    );
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(dir.path().join("mobile/android/AndroidManifest.xml").is_file());
    assert!(dir.path().join("xtask/src/main.rs").is_file());
    assert!(dir.path().join(".cargo/config.toml").is_file());
    assert!(dir.path().join("crates/app/src/lib.rs").is_file());
    for (rel, _) in template::android_res_files() {
        let path = dir.path().join("mobile/android/res").join(rel);
        assert!(path.is_file(), "missing {}", path.display());
    }
    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("android_main!"));
    let xtask = fs::read_to_string(dir.path().join("xtask/src/main.rs")).unwrap();
    assert!(xtask.contains("windows_runnable"));
    assert!(xtask.contains("cargo_target_dir"));
    assert!(xtask.contains("aapt2") || xtask.contains("compiled-res"));
    for skill in [
        SkillId::RuneUi,
        SkillId::RuneCli,
        SkillId::RuneKit,
        SkillId::RuneAndroid,
    ] {
        let path = dir
            .path()
            .join(".agents/skills")
            .join(skill.as_str())
            .join("SKILL.md");
        assert!(path.is_file(), "missing {}", path.display());
        let body = fs::read_to_string(path).unwrap();
        assert!(body.contains("name:"));
    }
    assert!(!dir.path().join(".agents/skills/anomaly-rune-ui").exists());
}

#[test]
fn patches_from_manifest_fixture() {
    let manifest = r#"
[patch.crates-io]
winit = { path = "vendor/winit" }
naga = { path = "vendor/naga" }
"#;
    assert_eq!(
        patches_from_manifest(manifest),
        vec!["naga".to_string(), "winit".to_string()]
    );
    assert!(patches_from_manifest("[workspace]\nmembers = []\n").is_empty());
}

#[test]
fn empty_patches_omit_patch_table() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let toml = template::root_cargo_toml(&ctx);
    assert!(!toml.contains("[patch.crates-io]"));
    let readme = template::project_readme(&ctx);
    assert!(!readme.contains("[patch.crates-io]"));
    let agents = template::agents_md(&ctx);
    assert!(!agents.contains("[patch.crates-io]"));

    let path_pins = ResolvedPins {
        source: RuneSource::LocalPath(PathBuf::from("/tmp/rune-checkout")),
        patches: vec![],
        anomaly_ui: None,
    };
    let path_ctx = ProjectCtx::new(&opts, &path_pins);
    let path_toml = template::root_cargo_toml(&path_ctx);
    assert!(!path_toml.contains("[patch.crates-io]"));
}

#[test]
fn legacy_patches_emit_patch_table() {
    let patches: Vec<String> = LEGACY_PATCHES.iter().map(|s| (*s).to_string()).collect();
    let opts = opts(vec![Platform::Desktop], vec![]);

    let git_pins = ResolvedPins {
        source: RuneSource::Git {
            url: "https://github.com/anomalyco/rune".into(),
            rev: "89d88abc837098700409a1cd22e58a345934b136".into(),
        },
        patches: patches.clone(),
        anomaly_ui: None,
    };
    let git_ctx = ProjectCtx::new(&opts, &git_pins);
    let git_toml = template::root_cargo_toml(&git_ctx);
    assert!(git_toml.contains("[patch.crates-io]"));
    for patch in LEGACY_PATCHES {
        assert!(
            git_toml.contains(&format!(
                "{patch} = {{ git = \"https://github.com/anomalyco/rune\", rev = \"89d88abc837098700409a1cd22e58a345934b136\" }}"
            )),
            "missing git patch {patch}"
        );
    }
    let git_readme = template::project_readme(&git_ctx);
    assert!(git_readme.contains("[patch.crates-io]"));
    let git_agents = template::agents_md(&git_ctx);
    assert!(git_agents.contains("[patch.crates-io]"));

    let path_pins = ResolvedPins {
        source: RuneSource::LocalPath(PathBuf::from("/tmp/rune-checkout")),
        patches,
        anomaly_ui: None,
    };
    let path_ctx = ProjectCtx::new(&opts, &path_pins);
    let path_toml = template::root_cargo_toml(&path_ctx);
    assert!(path_toml.contains("[patch.crates-io]"));
    for patch in LEGACY_PATCHES {
        assert!(
            path_toml.contains(&format!(
                "{patch} = {{ path = \"/tmp/rune-checkout/vendor/{patch}\" }}"
            )),
            "missing path patch {patch}"
        );
    }
}

#[test]
fn anomaly_ui_scaffold_wires_paint_and_pins() {
    let dir = tempfile::tempdir().unwrap();
    let pins = anomaly_pins_fixture();
    let opts = opts_ui(
        vec![Platform::Desktop],
        vec![SkillId::AnomalyRuneUi, SkillId::RuneCli],
        UiKind::Anomaly,
    );
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    let root = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(root.contains("anomaly-rune-ui = { git"));
    assert!(root.contains("rune-headless = { git"));
    assert!(root.contains("rev = \"38e0c245a4c475db2c136aa57733b259cca7cb53\""));
    assert!(root.contains("rev = \"6a2a93f2678aad6aa69612ad16f8e03253068aed\""));
    assert!(!root.contains("[patch.crates-io]"));

    let app_toml = fs::read_to_string(dir.path().join("crates/app/Cargo.toml")).unwrap();
    assert!(app_toml.contains("anomaly-rune-ui = { workspace = true }"));
    assert!(app_toml.contains("rune-headless = { workspace = true }"));

    let view = fs::read_to_string(dir.path().join("crates/app/src/view.rs")).unwrap();
    assert!(view.contains("Paint::from_cx"));
    assert!(view.contains("SettingsRow::new(\"login\""));
    assert!(!view.contains("rune_theme_opencode::kit"));

    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("launch_at_login"));
    assert!(lib.contains("settings_page_renders_login_row"));

    assert!(
        dir.path()
            .join(".agents/skills/anomaly-rune-ui/SKILL.md")
            .is_file()
    );
    assert!(!dir.path().join("mobile/android").exists());
}

#[test]
fn rune_git_pin_parser_reads_anomaly_style_manifest() {
    let manifest = r#"
[workspace.dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "38e0c245a4c475db2c136aa57733b259cca7cb53" }
"#;
    let (url, rev) = rune_git_pin_from_manifest(manifest).unwrap();
    assert_eq!(url, "https://github.com/anomalyco/rune");
    assert_eq!(rev, "38e0c245a4c475db2c136aa57733b259cca7cb53");
}

#[test]
fn cli_rejects_anomaly_with_android() {
    let argv = vec![
        "create-rune-app".into(),
        "demo".into(),
        "--platforms".into(),
        "desktop,android".into(),
        "--ui".into(),
        "anomaly".into(),
        "--yes".into(),
        "--no-skills".into(),
    ];
    let cli = create_rune_app::args::Cli::parse_from(&argv);
    let err = cli.into_options().unwrap_err().to_string();
    assert!(err.contains("desktop-only"), "{err}");
}
