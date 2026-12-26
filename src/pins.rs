//! Resolve the Rune git revision and any `[patch.crates-io]` crate names.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::args::UiKind;

pub const DEFAULT_REPO_URL: &str = "https://github.com/anomalyco/rune";
pub const ANOMALY_UI_REPO_URL: &str = "https://github.com/anomalyco/anomaly-rune-ui";

/// True when `url` is the canonical upstream Rune repository (`.rune-pin.json` only accepts this).
pub fn is_upstream_rune_url(url: &str) -> bool {
    let normalized = url.trim().trim_end_matches('/').trim_end_matches(".git");
    normalized == DEFAULT_REPO_URL
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuneSource {
    Git { url: String, rev: String },
    LocalPath(PathBuf),
}

/// Git pin for the anomaly-rune-ui crate (only when `--ui anomaly`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnomalyUiPin {
    pub url: String,
    pub rev: String,
}

#[derive(Debug, Clone)]
pub struct ResolvedPins {
    pub source: RuneSource,
    pub patches: Vec<String>,
    pub anomaly_ui: Option<AnomalyUiPin>,
}

#[derive(Debug, Deserialize)]
struct ManifestPatches {
    #[serde(rename = "patch", default)]
    patch: PatchTable,
}

#[derive(Debug, Deserialize, Default)]
struct PatchTable {
    #[serde(rename = "crates-io", default)]
    crates_io: toml::map::Map<String, toml::Value>,
}

#[derive(Debug, Deserialize)]
struct WorkspaceManifest {
    workspace: WorkspaceTable,
}

#[derive(Debug, Deserialize)]
struct WorkspaceTable {
    #[serde(default)]
    dependencies: toml::map::Map<String, toml::Value>,
}

/// Resolve pins from CLI options (git remote tip, explicit rev, or local checkout).
pub fn resolve(
    ui: UiKind,
    git: Option<&str>,
    rev: Option<&str>,
    rune_path: Option<&Path>,
    cwd: &Path,
) -> Result<ResolvedPins> {
    match ui {
        UiKind::Kit => resolve_kit(git, rev, rune_path, cwd),
        UiKind::Anomaly => resolve_anomaly(git, rev, rune_path),
    }
}

fn resolve_kit(
    git: Option<&str>,
    rev: Option<&str>,
    rune_path: Option<&Path>,
    cwd: &Path,
) -> Result<ResolvedPins> {
    if let Some(path) = rune_path {
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            cwd.join(path)
        };
        let resolved = canonical_or_self(&resolved)?;
        if !resolved.join("crates/rune/Cargo.toml").is_file() {
            bail!(
                "--path {} does not look like a Rune repository (missing crates/rune/Cargo.toml)",
                resolved.display()
            );
        }
        let root_manifest = std::fs::read_to_string(resolved.join("Cargo.toml"))
            .with_context(|| format!("read {}", resolved.join("Cargo.toml").display()))?;
        let patches = patches_from_manifest(&root_manifest);
        return Ok(ResolvedPins {
            source: RuneSource::LocalPath(resolved),
            patches,
            anomaly_ui: None,
        });
    }

    let url = git.unwrap_or(DEFAULT_REPO_URL).to_string();
    let rev = match rev {
        Some(r) => r.to_string(),
        None => resolve_remote_dev_rev(&url)?,
    };
    let patches = match fetch_patches_for_rev(&url, &rev) {
        Ok(patches) => patches,
        Err(err) => {
            eprintln!(
                "create-rune-app: note: could not read [patch.crates-io] from {url}@{rev} ({err}); scaffolding without patches"
            );
            Vec::new()
        }
    };
    Ok(ResolvedPins {
        source: RuneSource::Git { url, rev },
        patches,
        anomaly_ui: None,
    })
}

fn resolve_anomaly(
    git: Option<&str>,
    rev: Option<&str>,
    rune_path: Option<&Path>,
) -> Result<ResolvedPins> {
    if rune_path.is_some() {
        bail!(
            "--ui anomaly cannot be combined with --path (needs a git-pinned anomaly-rune-ui + matching Rune rev)"
        );
    }
    if git.is_some() || rev.is_some() {
        bail!("--ui anomaly locks Rune to the rev declared by anomaly-rune-ui; omit --git / --rev");
    }

    let ui_rev = resolve_remote_main_rev(ANOMALY_UI_REPO_URL)?;
    let manifest = fetch_manifest(ANOMALY_UI_REPO_URL, &ui_rev)?;
    let (rune_url, rune_rev) = rune_git_pin_from_manifest(&manifest)?;
    let patches = patches_from_manifest(&manifest);

    Ok(ResolvedPins {
        source: RuneSource::Git {
            url: rune_url,
            rev: rune_rev,
        },
        patches,
        anomaly_ui: Some(AnomalyUiPin {
            url: ANOMALY_UI_REPO_URL.to_string(),
            rev: ui_rev,
        }),
    })
}

pub fn resolve_remote_dev_rev(url: &str) -> Result<String> {
    resolve_remote_ref(url, "refs/heads/dev")
}

pub fn resolve_remote_main_rev(url: &str) -> Result<String> {
    resolve_remote_ref(url, "refs/heads/main")
}

fn resolve_remote_ref(url: &str, reference: &str) -> Result<String> {
    let output = Command::new("git")
        .args(["ls-remote", url, reference])
        .output()
        .context("failed to run git ls-remote (is git on PATH?)")?;
    if !output.status.success() {
        bail!(
            "git ls-remote failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let sha = stdout
        .split_whitespace()
        .next()
        .filter(|s| s.len() >= 7 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| anyhow::anyhow!("git ls-remote returned no SHA for {url} {reference}"))?;
    Ok(sha.to_string())
}

fn fetch_manifest(url: &str, rev: &str) -> Result<String> {
    let raw_url = github_raw_url(url, rev, "Cargo.toml")
        .ok_or_else(|| anyhow::anyhow!("cannot derive raw URL for {url}"))?;
    ureq::get(&raw_url)
        .call()
        .with_context(|| format!("GET {raw_url}"))?
        .into_string()
        .context("read Cargo.toml body")
}

fn fetch_patches_for_rev(url: &str, rev: &str) -> Result<Vec<String>> {
    Ok(patches_from_manifest(&fetch_manifest(url, rev)?))
}

fn github_raw_url(git_url: &str, rev: &str, path: &str) -> Option<String> {
    let stripped = git_url.trim_end_matches('/').trim_end_matches(".git");
    let rest = stripped.strip_prefix("https://github.com/")?;
    Some(format!(
        "https://raw.githubusercontent.com/{rest}/{rev}/{path}"
    ))
}

pub fn patches_from_manifest(manifest: &str) -> Vec<String> {
    let Ok(parsed) = toml::from_str::<ManifestPatches>(manifest) else {
        return Vec::new();
    };
    let mut names: Vec<String> = parsed.patch.crates_io.keys().cloned().collect();
    names.sort();
    names
}

/// Read `workspace.dependencies.rune` git + rev from an anomaly-rune-ui (or similar) root manifest.
pub fn rune_git_pin_from_manifest(manifest: &str) -> Result<(String, String)> {
    let parsed: WorkspaceManifest =
        toml::from_str(manifest).context("parse workspace Cargo.toml for Rune pin")?;
    let rune = parsed
        .workspace
        .dependencies
        .get("rune")
        .ok_or_else(|| anyhow::anyhow!("workspace.dependencies.rune missing"))?;
    let table = rune
        .as_table()
        .ok_or_else(|| anyhow::anyhow!("workspace.dependencies.rune must be a table"))?;
    let url = table
        .get("git")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("workspace.dependencies.rune.git missing"))?
        .to_string();
    let rev = table
        .get("rev")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("workspace.dependencies.rune.rev missing"))?
        .to_string();
    Ok((url, rev))
}

fn canonical_or_self(path: &Path) -> Result<PathBuf> {
    Ok(std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_patch_table() {
        let manifest = r#"
[patch.crates-io]
winit = { path = "vendor/winit" }
naga = { path = "vendor/naga" }
"#;
        let patches = patches_from_manifest(manifest);
        assert_eq!(patches, vec!["naga".to_string(), "winit".to_string()]);
    }

    #[test]
    fn empty_when_missing_patch() {
        let patches = patches_from_manifest("[package]\nname = \"x\"\n");
        assert!(patches.is_empty());
    }

    #[test]
    fn empty_when_manifest_unparseable() {
        let patches = patches_from_manifest("this is not toml [[[");
        assert!(patches.is_empty());
    }

    #[test]
    fn raw_url() {
        assert_eq!(
            github_raw_url(DEFAULT_REPO_URL, "abc123", "Cargo.toml").as_deref(),
            Some("https://raw.githubusercontent.com/anomalyco/rune/abc123/Cargo.toml")
        );
    }

    #[test]
    fn upstream_url_normalizes_git_suffix() {
        assert!(is_upstream_rune_url(DEFAULT_REPO_URL));
        assert!(is_upstream_rune_url(
            "https://github.com/anomalyco/rune.git"
        ));
        assert!(is_upstream_rune_url("https://github.com/anomalyco/rune/"));
        assert!(!is_upstream_rune_url(
            "https://github.com/example/rune-fork"
        ));
    }

    #[test]
    fn parses_rune_git_pin_from_anomaly_manifest() {
        let manifest = r#"
[workspace.dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "38e0c245a4c475db2c136aa57733b259cca7cb53", default-features = false }
rune-kit = { git = "https://github.com/anomalyco/rune", rev = "38e0c245a4c475db2c136aa57733b259cca7cb53" }

[patch.crates-io]
winit = { git = "https://github.com/anomalyco/rune", rev = "38e0c245a4c475db2c136aa57733b259cca7cb53" }
"#;
        let (url, rev) = rune_git_pin_from_manifest(manifest).unwrap();
        assert_eq!(url, "https://github.com/anomalyco/rune");
        assert_eq!(rev, "38e0c245a4c475db2c136aa57733b259cca7cb53");
        assert_eq!(patches_from_manifest(manifest), vec!["winit".to_string()]);
    }
}
