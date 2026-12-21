//! Write a new Rune workspace to disk.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::args::{Cli, Platform};
use crate::pins::{self, ResolvedPins};
use crate::skills::SkillId;
use crate::template::{self, ProjectCtx};

pub fn run(cli: Cli) -> Result<()> {
    let opts = cli.into_options()?;
    let cwd = std::env::current_dir().context("cannot read current directory")?;
    let target_dir = if opts.target.is_absolute() {
        opts.target.clone()
    } else {
        cwd.join(&opts.target)
    };

    if target_dir.exists() && !opts.force {
        if target_dir.is_file() {
            bail!("destination {} is a file", target_dir.display());
        }
        let mut entries = fs::read_dir(&target_dir)
            .with_context(|| format!("inspect {}", target_dir.display()))?;
        if entries.next().is_some() {
            bail!(
                "destination {} already exists and is not empty (pass --force to overwrite)",
                target_dir.display()
            );
        }
    }

    println!("Resolving Rune pins...");
    let pins = pins::resolve(
        opts.ui,
        opts.git.as_deref(),
        opts.rev.as_deref(),
        opts.rune_path.as_deref(),
        &cwd,
    )?;
    print_pins(&pins);

    let ctx = ProjectCtx::new(&opts, &pins);
    write_project(&target_dir, &ctx)?;

    if !opts.no_git && !inside_git_repo(&target_dir) {
        let _ = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&target_dir)
            .status();
    }

    if !opts.no_lockfile {
        println!("Generating Cargo.lock...");
        if let Err(err) = generate_lockfile(&target_dir.join("Cargo.toml")) {
            eprintln!(
                "create-rune-app: note: could not generate Cargo.lock ({err}); the first build will resolve dependencies instead"
            );
        }
    }

    println!(
        "Created Rune app `{}` in {}",
        opts.name,
        opts.target.display()
    );
    println!();
    println!("Next steps:");
    println!("  cd {}", opts.target.display());
    if ctx.has_desktop {
        println!("  rune dev");
    }
    if ctx.has_android {
        println!("  cargo xtask android --abi arm64-v8a");
    }
    if !opts.skills.is_empty() {
        println!(
            "  # agent skills: {}",
            opts.skills
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    Ok(())
}

fn print_pins(pins: &ResolvedPins) {
    match &pins.source {
        pins::RuneSource::Git { url, rev } => {
            let short = &rev[..rev.len().min(12)];
            println!("  source: {url}@{short}");
        }
        pins::RuneSource::LocalPath(path) => {
            println!("  source: path {}", path.display());
        }
    }
    if let Some(ui) = &pins.anomaly_ui {
        let short = &ui.rev[..ui.rev.len().min(12)];
        println!("  anomaly-ui: {}@{short}", ui.url);
    }
    if pins.patches.is_empty() {
        println!("  patches: none");
    } else {
        println!("  patches: {}", pins.patches.join(", "));
    }
}

fn write_project(root: &Path, ctx: &ProjectCtx<'_>) -> Result<()> {
    fs::create_dir_all(root.join("crates/app/src"))
        .with_context(|| format!("create {}", root.display()))?;

    write(root.join("Cargo.toml"), template::root_cargo_toml(ctx))?;
    write(root.join("rune.toml"), template::rune_toml(ctx))?;
    write(root.join(".gitignore"), template::gitignore())?;
    write(root.join("README.md"), template::project_readme(ctx))?;
    write(root.join("AGENTS.md"), template::agents_md(ctx))?;
    if ctx.has_android {
        fs::create_dir_all(root.join(".cargo"))?;
        write(
            root.join(".cargo/config.toml"),
            "[alias]\nxtask = \"run --package xtask --\"\n".into(),
        )?;
    }

    write(
        root.join("crates/app/Cargo.toml"),
        template::app_cargo_toml(ctx),
    )?;
    write(root.join("crates/app/src/lib.rs"), template::app_lib_rs(ctx))?;
    write(
        root.join("crates/app/src/view.rs"),
        template::app_view_rs(ctx),
    )?;

    if ctx.has_desktop {
        fs::create_dir_all(root.join("crates/desktop/src"))?;
        write(
            root.join("crates/desktop/Cargo.toml"),
            template::desktop_cargo_toml(ctx),
        )?;
        write(
            root.join("crates/desktop/src/main.rs"),
            template::desktop_main_rs(ctx),
        )?;
    }

    if ctx.has_android {
        fs::create_dir_all(root.join("mobile/android"))?;
        fs::create_dir_all(root.join("xtask/src"))?;
        write(
            root.join("mobile/android/AndroidManifest.xml"),
            template::android_manifest(ctx),
        )?;
        for (rel, body) in template::android_res_files() {
            write(
                root.join("mobile/android/res").join(rel),
                body.to_string(),
            )?;
        }
        write(
            root.join("xtask/Cargo.toml"),
            template::xtask_cargo_toml(ctx),
        )?;
        write(root.join("xtask/src/main.rs"), template::xtask_main_rs(ctx))?;
    }

    for skill in &ctx.opts.skills {
        write_skill(root, *skill)?;
    }

    // Ensure desktop is always present if platforms empty somehow — already validated.
    let _ = Platform::Desktop;
    Ok(())
}

fn write_skill(root: &Path, skill: SkillId) -> Result<()> {
    let dir = root.join(".agents/skills").join(skill.as_str());
    fs::create_dir_all(&dir)?;
    write(dir.join("SKILL.md"), skill.markdown().to_string())
}

fn write(path: PathBuf, content: String) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, content).with_context(|| format!("write {}", path.display()))
}

fn inside_git_repo(dir: &Path) -> bool {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.join(".git").exists() {
            return true;
        }
        cur = d.parent();
    }
    false
}

fn generate_lockfile(manifest_path: &Path) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.arg("generate-lockfile")
        .arg("--manifest-path")
        .arg(manifest_path);
    if let Some(dir) = manifest_path.parent() {
        cmd.current_dir(dir);
    }
    let status = cmd
        .status()
        .map_err(|err| format!("failed to invoke cargo: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "cargo generate-lockfile exited with status {}",
            status.code().unwrap_or(1)
        ))
    }
}
