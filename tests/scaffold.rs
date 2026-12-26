//! Offline scaffold integration tests (no network, no full Rune compile).

use std::fs;
use std::path::PathBuf;

use create_rune_app::args::{Options, Platform, UiKind};
use create_rune_app::name::{default_identifier, validate_identifier, validate_package_name};
use create_rune_app::pins::{
    AnomalyUiPin, ResolvedPins, RuneSource, is_upstream_rune_url, patches_from_manifest,
    rune_git_pin_from_manifest,
};
use create_rune_app::skills::SkillId;
use create_rune_app::template::{self, ProjectCtx};

const LEGACY_PATCHES: &[&str] = &["naga", "parley_engine", "sctk-adwaita", "wgpu-hal", "winit"];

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
    let app_src = root.join(ctx.app_src_dir());
    fs::create_dir_all(&app_src).unwrap();
    fs::write(root.join("Cargo.toml"), template::root_cargo_toml(ctx)).unwrap();
    fs::write(root.join("rune.toml"), template::rune_toml(ctx)).unwrap();
    if let Some(pin) = template::rune_pin_json(ctx) {
        fs::write(root.join(".rune-pin.json"), pin).unwrap();
    }
    fs::write(root.join("README.md"), template::project_readme(ctx)).unwrap();
    fs::write(root.join("AGENTS.md"), template::agents_md(ctx)).unwrap();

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

    if ctx.has_android {
        fs::create_dir_all(root.join("mobile/android")).unwrap();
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
    assert!(toml.contains("[package]"));
    assert!(toml.contains("name = \"desktop\""));
    assert!(toml.contains("\"crates/app\""));
    assert!(!toml.contains("crates/desktop"));
    assert!(!toml.contains("\"xtask\""));
    assert!(toml.contains("rev = \"abcdef0123456789abcdef0123456789abcdef01\""));
    assert!(toml.contains("rune = { git"));
    assert!(toml.contains("rune-kit = { git"));
    assert!(toml.contains("rune-theme-opencode = { git"));
    assert!(!toml.contains("[patch.crates-io]"));
    assert!(toml.contains("[profile.rune-hot]"));
    assert!(!toml.contains("package.png"));
    assert!(!toml.contains("package.fdeflate"));
    let count = toml
        .matches("abcdef0123456789abcdef0123456789abcdef01")
        .count();
    assert_eq!(count, 3);

    let rune = template::rune_toml(&ctx);
    assert!(rune.contains("bin = \"desktop\""));
    assert!(rune.contains("crates/app/src/view.rs"));
    assert!(!rune.contains("[android]"));
}

#[test]
fn android_only_root_is_app_crate() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Android], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let toml = template::root_cargo_toml(&ctx);
    assert!(toml.contains("name = \"app\""));
    assert!(toml.contains("name = \"demo_app\""));
    assert!(toml.contains("crate-type = [\"cdylib\", \"rlib\"]"));
    assert!(!toml.contains("crates/app"));
    assert!(!toml.contains("name = \"desktop\""));

    let rune = template::rune_toml(&ctx);
    assert!(rune.contains("src/view.rs"));
    assert!(!rune.contains("bin = "));
    assert!(rune.contains("[android]"));
    assert!(rune.contains("package = \"app\""));
    assert!(rune.contains("manifest = \"mobile/android/AndroidManifest.xml\""));
    assert!(rune.contains("res = \"mobile/android/res\""));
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
    assert!(view.contains(".build(k)"));
    assert!(!view.contains(".build(&k)"));
    assert!(view.contains("nav_item(k,"));

    let lib = template::app_lib_rs(&ctx);
    assert!(lib.contains("scenes: &[(\"on\", |s| s.on = true)]"));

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
    assert!(manifest.contains(r#"android:theme="@android:style/Theme.DeviceDefault.NoActionBar""#));
    assert!(manifest.contains(r#"android:windowSoftInputMode="adjustNothing""#));
    assert!(manifest.contains(r#"android:value="demo_app""#));
    assert!(manifest.contains("com.example.demo_app.rune.clipboard"));
    assert!(manifest.contains("com.example.demo_app.rune.share"));
    assert!(manifest.contains("dev.rune.RuneShareProvider"));
    assert!(manifest.contains("android.permission.ACCESS_NETWORK_STATE"));
    assert!(manifest.contains(r#"android:hardwareAccelerated="false""#));
    assert!(manifest.contains("fontScale|locale|layoutDirection"));
    assert!(manifest.contains(r#"android:launchMode="singleTask""#));
    assert!(manifest.contains(r#"android:icon="@mipmap/ic_launcher""#));
    assert!(manifest.contains(r#"android:roundIcon="@mipmap/ic_launcher_round""#));

    let rune = template::rune_toml(&ctx);
    assert!(rune.contains("bin = \"desktop\""));
    assert!(rune.contains("[android]"));
    assert!(rune.contains("package = \"app\""));
}

#[test]
fn git_and_path_pins_land_in_workspace_manifest() {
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
    assert!(template::rune_pin_json(&custom_ctx).is_none());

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
    assert!(template::rune_pin_json(&path_ctx).is_none());
}

#[test]
fn upstream_git_pin_writes_rune_pin_json() {
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    let pin = template::rune_pin_json(&ctx).expect("upstream pin file");
    assert!(pin.contains("\"repo\": \"https://github.com/anomalyco/rune\""));
    assert!(pin.contains("\"rev\": \"abcdef0123456789abcdef0123456789abcdef01\""));
    assert!(pin.contains("\"required_patches\": []"));
    assert!(is_upstream_rune_url(
        "https://github.com/anomalyco/rune.git"
    ));
    assert!(!is_upstream_rune_url(
        "https://github.com/example/rune-fork"
    ));

    let patched = ResolvedPins {
        source: RuneSource::Git {
            url: "https://github.com/anomalyco/rune".into(),
            rev: "89d88abc837098700409a1cd22e58a345934b136".into(),
        },
        patches: vec!["winit".into(), "naga".into()],
        anomaly_ui: None,
    };
    let patched_ctx = ProjectCtx::new(&opts, &patched);
    let patched_pin = template::rune_pin_json(&patched_ctx).expect("patched pin file");
    assert!(patched_pin.contains("\"naga\""));
    assert!(patched_pin.contains("\"winit\""));
    let naga = patched_pin.find("\"naga\"").unwrap();
    let winit = patched_pin.find("\"winit\"").unwrap();
    assert!(naga < winit, "required_patches must be sorted");
}

#[test]
fn desktop_only_omits_android_files() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(
        vec![Platform::Desktop],
        vec![SkillId::RuneUi, SkillId::RuneCli],
    );
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(dir.path().join("src/main.rs").is_file());
    assert!(dir.path().join("crates/app/src/lib.rs").is_file());
    assert!(!dir.path().join("crates/desktop").exists());
    assert!(
        !dir.path()
            .join("mobile/android/AndroidManifest.xml")
            .exists()
    );
    assert!(!dir.path().join("xtask").exists());
    assert!(dir.path().join(".rune-pin.json").is_file());
    assert!(dir.path().join(".agents/skills/rune-ui/SKILL.md").is_file());
    assert!(
        dir.path()
            .join(".agents/skills/rune-cli/SKILL.md")
            .is_file()
    );
    assert!(!dir.path().join(".agents/skills/rune-android").exists());
    assert!(!dir.path().join(".agents/skills/rune-web").exists());
    assert!(!dir.path().join(".cursor/skills").exists());
    assert!(!dir.path().join(".opencode/skills").exists());
    let app_toml = fs::read_to_string(dir.path().join("crates/app/Cargo.toml")).unwrap();
    assert!(!app_toml.contains("wasm-bindgen"));
    assert!(!app_toml.contains("default-features = false"));
    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(!lib.contains("wasm_bindgen"));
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

    assert!(dir.path().join("src/main.rs").is_file());
    assert!(
        dir.path()
            .join("mobile/android/AndroidManifest.xml")
            .is_file()
    );
    assert!(!dir.path().join("xtask").exists());
    assert!(!dir.path().join(".cargo/config.toml").exists());
    assert!(dir.path().join("crates/app/src/lib.rs").is_file());
    for (rel, _) in template::android_res_files() {
        let path = dir.path().join("mobile/android/res").join(rel);
        assert!(path.is_file(), "missing {}", path.display());
    }
    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("android_main!"));
    let rune = fs::read_to_string(dir.path().join("rune.toml")).unwrap();
    assert!(rune.contains("mobile/android/AndroidManifest.xml"));
    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    assert!(readme.contains("rune android build --abi arm64-v8a"));
    assert!(!readme.contains("cargo xtask"));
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
        assert!(!body.contains("cargo xtask"));
    }
    assert!(!dir.path().join(".agents/skills/anomaly-rune-ui").exists());
}

#[test]
fn android_only_writes_root_sources() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Android], vec![SkillId::RuneAndroid]);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(dir.path().join("src/lib.rs").is_file());
    assert!(dir.path().join("src/view.rs").is_file());
    assert!(!dir.path().join("src/main.rs").exists());
    assert!(!dir.path().join("crates/app").exists());
    assert!(
        dir.path()
            .join("mobile/android/AndroidManifest.xml")
            .is_file()
    );
    let lib = fs::read_to_string(dir.path().join("src/lib.rs")).unwrap();
    assert!(lib.contains("android_main!"));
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
    assert!(root.contains("name = \"desktop\""));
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
    assert!(dir.path().join(".rune-pin.json").is_file());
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

#[test]
fn parse_web_platform() {
    assert_eq!(Platform::parse_list("web").unwrap(), vec![Platform::Web]);
    assert_eq!(
        Platform::parse_list("desktop,web").unwrap(),
        vec![Platform::Desktop, Platform::Web]
    );
    assert_eq!(
        Platform::parse_list("desktop,android,web").unwrap(),
        vec![Platform::Desktop, Platform::Android, Platform::Web]
    );
}

#[test]
fn web_only_root_is_app_crate() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Web], vec![SkillId::RuneWeb]);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(dir.path().join("src/lib.rs").is_file());
    assert!(dir.path().join("src/view.rs").is_file());
    assert!(dir.path().join("src/main.rs").is_file());
    assert!(!dir.path().join("crates/app").exists());
    assert!(!dir.path().join("mobile/android").exists());

    let toml = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(toml.contains("name = \"app\""));
    assert!(toml.contains("crate-type = [\"cdylib\", \"rlib\"]"));
    assert_wasm_rune_features(&toml);
    assert!(toml.contains("wasm-bindgen = \"0.2\""));
    assert!(toml.contains("[[bin]]"));
    assert!(toml.contains("name = \"app\""));

    let rune = fs::read_to_string(dir.path().join("rune.toml")).unwrap();
    assert!(rune.contains("src/view.rs"));
    assert!(rune.contains("bin = \"app\""));
    assert!(!rune.contains("[android]"));
    let agents = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
    assert!(agents.contains("rune dev"));
    assert!(agents.contains("web-build.sh app"));

    let lib = fs::read_to_string(dir.path().join("src/lib.rs")).unwrap();
    assert!(lib.contains("wasm_bindgen"));
    assert!(lib.contains("pub fn start()"));
    assert!(!lib.contains("android_main!"));

    let main = fs::read_to_string(dir.path().join("src/main.rs")).unwrap();
    assert!(main.contains("demo_app::start()"));

    let readme = fs::read_to_string(dir.path().join("README.md")).unwrap();
    assert!(readme.contains("web-build.sh app"));
    assert!(
        dir.path()
            .join(".agents/skills/rune-web/SKILL.md")
            .is_file()
    );
}

#[test]
fn desktop_web_uses_app_cdylib() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(vec![Platform::Desktop, Platform::Web], vec![]);
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    let app_toml = fs::read_to_string(dir.path().join("crates/app/Cargo.toml")).unwrap();
    assert!(app_toml.contains("crate-type = [\"cdylib\", \"rlib\"]"));
    assert_wasm_rune_features(&app_toml);
    assert!(app_toml.contains("wasm-bindgen = \"0.2\""));
    let root = fs::read_to_string(dir.path().join("Cargo.toml")).unwrap();
    assert!(root.contains("resolver = \"3\""));
    assert!(!root.contains("default-features = false"));

    let main = fs::read_to_string(dir.path().join("src/main.rs")).unwrap();
    assert!(main.contains("rune::run(demo_app::desktop_spec())"));
    assert!(!main.contains("demo_app::start()"));

    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("pub fn start()"));
    assert!(lib.contains("wasm_bindgen"));
}

#[test]
fn desktop_android_web_keeps_android_and_web_entries() {
    let dir = tempfile::tempdir().unwrap();
    let pins = pins_fixture();
    let opts = opts(
        vec![Platform::Desktop, Platform::Android, Platform::Web],
        vec![],
    );
    let ctx = ProjectCtx::new(&opts, &pins);
    write_tree(dir.path(), &ctx);

    assert!(
        dir.path()
            .join("mobile/android/AndroidManifest.xml")
            .is_file()
    );
    let lib = fs::read_to_string(dir.path().join("crates/app/src/lib.rs")).unwrap();
    assert!(lib.contains("android_main!"));
    assert!(lib.contains("wasm_bindgen"));
    assert!(lib.contains("#[cfg(not(target_os = \"android\"))]"));
    let app_toml = fs::read_to_string(dir.path().join("crates/app/Cargo.toml")).unwrap();
    assert_wasm_rune_features(&app_toml);
}

fn assert_wasm_rune_features(toml: &str) {
    assert!(toml.contains("default-features = false"));
    assert!(toml.contains("\"a11y-tree\""));
    assert!(toml.contains("\"cpu-boot\""));
    assert!(toml.contains("\"embedded-fonts\""));
    assert!(toml.contains("\"partial-damage\""));
    assert!(toml.contains("\"retained-paint\""));
    assert!(toml.contains("\"text-edit\""));
    assert!(toml.contains("\"web-browser\""));
    assert!(!toml.contains("\"jspi\""));
    assert!(toml.contains("[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]"));
    assert!(toml.contains("[target.'cfg(target_arch = \"wasm32\")'.dependencies]"));
}

#[test]
fn cli_rejects_anomaly_with_web() {
    let argv = vec![
        "create-rune-app".into(),
        "demo".into(),
        "--platforms".into(),
        "desktop,web".into(),
        "--ui".into(),
        "anomaly".into(),
        "--yes".into(),
        "--no-skills".into(),
    ];
    let cli = create_rune_app::args::Cli::parse_from(&argv);
    let err = cli.into_options().unwrap_err().to_string();
    assert!(err.contains("desktop-only"), "{err}");
}
