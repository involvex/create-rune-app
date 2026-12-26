//! CLI flags and interactive prompts.

use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use dialoguer::{Confirm, Input, MultiSelect, Select};

use crate::name::{default_identifier, validate_identifier, validate_package_name};
use crate::skills::{SkillId, default_skills_for};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiKind {
    /// Thin OpenCode / rune-kit shell (default).
    Kit,
    /// anomaly-rune-ui Paint + settings chrome (desktop only).
    Anomaly,
}

impl UiKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kit => "kit",
            Self::Anomaly => "anomaly",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "kit" => Ok(Self::Kit),
            "anomaly" => Ok(Self::Anomaly),
            other => bail!("unknown --ui '{other}' (expected kit or anomaly)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Desktop,
    Android,
    Web,
}

impl Platform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Android => "android",
            Self::Web => "web",
        }
    }

    pub fn parse_list(raw: &str) -> Result<Vec<Self>> {
        let mut out = Vec::new();
        for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let platform = match part {
                "desktop" => Self::Desktop,
                "android" => Self::Android,
                "web" => Self::Web,
                other => bail!("unknown platform '{other}' (expected desktop, android, or web)"),
            };
            if !out.contains(&platform) {
                out.push(platform);
            }
        }
        if out.is_empty() {
            bail!("at least one platform is required");
        }
        Ok(out)
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub target: PathBuf,
    pub name: String,
    pub identifier: String,
    pub platforms: Vec<Platform>,
    pub ui: UiKind,
    pub skills: Vec<SkillId>,
    pub git: Option<String>,
    pub rev: Option<String>,
    pub rune_path: Option<PathBuf>,
    pub force: bool,
    pub no_git: bool,
    pub no_lockfile: bool,
}

#[derive(Debug, Parser)]
#[command(
    name = "create-rune-app",
    about = "Scaffold a cross-platform Rune app (desktop, Android, and web)",
    disable_help_subcommand = true,
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Directory (and default package name) for the new app
    #[arg(value_name = "PATH")]
    pub target: Option<PathBuf>,

    /// Cargo package name (defaults to the directory name)
    #[arg(long)]
    pub name: Option<String>,

    /// Android application id (reverse DNS)
    #[arg(long)]
    pub identifier: Option<String>,

    /// Platforms to enable: desktop, android, web
    #[arg(long, value_name = "LIST")]
    pub platforms: Option<String>,

    /// UI layer: kit (default OpenCode shell) or anomaly (desktop-only anomaly-rune-ui)
    #[arg(long, value_name = "KIND")]
    pub ui: Option<String>,

    /// Agent skills to install under .agents/skills
    #[arg(long, value_name = "LIST")]
    pub skills: Option<String>,

    /// Skip installing agent skills
    #[arg(long)]
    pub no_skills: bool,

    /// Rune git URL (default https://github.com/anomalyco/rune)
    #[arg(long)]
    pub git: Option<String>,

    /// Pin a specific Rune revision
    #[arg(long)]
    pub rev: Option<String>,

    /// Use a local Rune checkout instead of git
    #[arg(long = "path", value_name = "DIR")]
    pub rune_path: Option<PathBuf>,

    /// Overwrite a non-empty destination
    #[arg(long)]
    pub force: bool,

    /// Do not run git init
    #[arg(long)]
    pub no_git: bool,

    /// Skip cargo generate-lockfile
    #[arg(long)]
    pub no_lockfile: bool,

    /// Answer every prompt with defaults (non-interactive)
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Add a kit component or example recipe to an existing Rune app
    Generate(GenerateArgs),
}

#[derive(Debug, Clone, Parser)]
pub struct GenerateArgs {
    /// Catalog id (`button`, `dialog`, `todo`, …)
    pub name: Option<String>,

    /// List available components and recipes
    #[arg(long)]
    pub list: bool,

    /// Overwrite an existing generated file
    #[arg(long)]
    pub force: bool,

    /// Project root (defaults to walking up for `rune.toml`)
    #[arg(long = "path", value_name = "DIR")]
    pub path: Option<PathBuf>,
}

impl Cli {
    pub fn parse_from(argv: &[String]) -> Self {
        <Self as Parser>::parse_from(argv)
    }

    /// Resolve interactive prompts and flags into concrete scaffold options.
    pub fn into_options(self) -> Result<Options> {
        if self.command.is_some() {
            bail!("scaffold options are not valid with a subcommand");
        }
        let interactive = atty_stdin() && !self.yes && missing_required(&self);

        let target = if let Some(t) = self.target {
            t
        } else if interactive {
            let raw: String = Input::new()
                .with_prompt("Project name")
                .default("my-rune-app".into())
                .interact_text()?;
            PathBuf::from(raw)
        } else {
            bail!("missing project path; pass PATH or run in a TTY");
        };

        let name = match self.name {
            Some(n) => n,
            None => target
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow::anyhow!("could not infer package name; pass --name"))?
                .to_string(),
        };
        validate_package_name(&name).map_err(anyhow::Error::msg)?;

        let identifier = if let Some(id) = self.identifier {
            id
        } else if interactive {
            let def = default_identifier(&name);
            Input::new()
                .with_prompt("Identifier (Android package)")
                .default(def)
                .interact_text()?
        } else {
            default_identifier(&name)
        };
        validate_identifier(&identifier).map_err(anyhow::Error::msg)?;

        let platforms = if let Some(raw) = self.platforms {
            Platform::parse_list(&raw)?
        } else if interactive {
            let items = &["desktop", "android", "web"];
            let defaults = &[true, true, false];
            let chosen = MultiSelect::new()
                .with_prompt("Platforms (space to toggle, enter to confirm)")
                .items(items)
                .defaults(defaults)
                .interact()?;
            if chosen.is_empty() {
                bail!("select at least one platform");
            }
            chosen
                .into_iter()
                .map(|i| match i {
                    0 => Platform::Desktop,
                    1 => Platform::Android,
                    _ => Platform::Web,
                })
                .collect()
        } else {
            vec![Platform::Desktop, Platform::Android]
        };

        let ui = if let Some(raw) = self.ui.as_deref() {
            UiKind::parse(raw)?
        } else if interactive {
            let items = &[
                "kit — OpenCode / rune-kit shell (default)",
                "anomaly — anomaly-rune-ui Paint + settings (desktop only)",
            ];
            match Select::new()
                .with_prompt("UI layer")
                .items(items)
                .default(0)
                .interact()?
            {
                1 => UiKind::Anomaly,
                _ => UiKind::Kit,
            }
        } else {
            UiKind::Kit
        };

        if ui == UiKind::Anomaly {
            if platforms.contains(&Platform::Android) || platforms.contains(&Platform::Web) {
                bail!("--ui anomaly is desktop-only; omit android and web from --platforms");
            }
            if !platforms.contains(&Platform::Desktop) {
                bail!("--ui anomaly requires the desktop platform");
            }
        }

        let skills = if self.no_skills {
            Vec::new()
        } else if let Some(raw) = self.skills {
            SkillId::parse_list(&raw)?
        } else if interactive {
            let available = SkillId::ALL;
            let defaults: Vec<bool> = available
                .iter()
                .map(|s| default_skills_for(&platforms, ui).contains(s))
                .collect();
            let labels: Vec<String> = available
                .iter()
                .map(|s| format!("{} — {}", s.as_str(), s.prompt_hint()))
                .collect();
            let chosen = MultiSelect::new()
                .with_prompt("Install agent skills into .agents/skills?")
                .items(&labels)
                .defaults(&defaults)
                .interact()?;
            chosen.into_iter().map(|i| available[i]).collect()
        } else {
            default_skills_for(&platforms, ui)
        };

        if interactive {
            let summary = format!(
                "Create `{}` at {} (ui: {}; platforms: {}; skills: {})?",
                name,
                target.display(),
                ui.as_str(),
                platforms
                    .iter()
                    .map(|p| p.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
                if skills.is_empty() {
                    "none".into()
                } else {
                    skills
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                }
            );
            if !Confirm::new()
                .with_prompt(summary)
                .default(true)
                .interact()?
            {
                bail!("cancelled");
            }
        }

        Ok(Options {
            target,
            name,
            identifier,
            platforms,
            ui,
            skills,
            git: self.git,
            rev: self.rev,
            rune_path: self.rune_path,
            force: self.force,
            no_git: self.no_git,
            no_lockfile: self.no_lockfile,
        })
    }
}

fn missing_required(cli: &Cli) -> bool {
    cli.target.is_none() || cli.platforms.is_none() || (cli.skills.is_none() && !cli.no_skills)
}

fn atty_stdin() -> bool {
    std::io::IsTerminal::is_terminal(&std::io::stdin())
}
