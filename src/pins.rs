//! Resolve the Rune git revision and required `[patch.crates-io]` crate names.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

pub const DEFAULT_REPO_URL: &str = "https://github.com/anomalyco/rune";

/// Known patch crate names from Rune `dev` when the manifest cannot be fetched.
pub const FALLBACK_PATCHES: &[&str] = &[
    "wgpu-hal",
    "naga",
    "winit",
    "sctk-adwaita",
    "parley_engine",
    "accesskit_windows",
    "accesskit_atspi_common",
    "accesskit_unix",
    "accesskit_macos",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuneSource {
    Git { url: String, rev: String },
    LocalPath(PathBuf),
}

#[derive(Debug, Clone)]
pub struct ResolvedPins {
    pub source: RuneSource,
    pub patches: Vec<String>,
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

/// Resolve pins from CLI options (git remote tip, explicit rev, or local checkout).
pub fn resolve(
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
        });
    }

    let url = git.unwrap_or(DEFAULT_REPO_URL).to_string();
    let rev = match rev {
        Some(r) => r.to_string(),
        None => resolve_remote_dev_rev(&url)?,
    };
    let patches = fetch_patches_for_rev(&url, &rev).unwrap_or_else(|_| {
        FALLBACK_PATCHES
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    });
    Ok(ResolvedPins {
        source: RuneSource::Git { url, rev },
        patches,
    })
}

pub fn resolve_remote_dev_rev(url: &str) -> Result<String> {
    let output = Command::new("git")
        .args(["ls-remote", url, "refs/heads/dev"])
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
        .ok_or_else(|| anyhow::anyhow!("git ls-remote returned no SHA for {url} refs/heads/dev"))?;
    Ok(sha.to_string())
}

fn fetch_patches_for_rev(url: &str, rev: &str) -> Result<Vec<String>> {
    let raw_url = github_raw_url(url, rev, "Cargo.toml")
        .ok_or_else(|| anyhow::anyhow!("cannot derive raw URL for {url}"))?;
    let body = ureq::get(&raw_url)
        .call()
        .with_context(|| format!("GET {raw_url}"))?
        .into_string()
        .context("read Cargo.toml body")?;
    Ok(patches_from_manifest(&body))
}

fn github_raw_url(git_url: &str, rev: &str, path: &str) -> Option<String> {
    let stripped = git_url
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let rest = stripped.strip_prefix("https://github.com/")?;
    Some(format!(
        "https://raw.githubusercontent.com/{rest}/{rev}/{path}"
    ))
}

pub fn patches_from_manifest(manifest: &str) -> Vec<String> {
    let Ok(parsed) = toml::from_str::<ManifestPatches>(manifest) else {
        return FALLBACK_PATCHES.iter().map(|s| (*s).to_string()).collect();
    };
    let mut names: Vec<String> = parsed.patch.crates_io.keys().cloned().collect();
    if names.is_empty() {
        return FALLBACK_PATCHES.iter().map(|s| (*s).to_string()).collect();
    }
    names.sort();
    names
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
    fn fallback_when_missing_patch() {
        let patches = patches_from_manifest("[package]\nname = \"x\"\n");
        assert!(patches.contains(&"winit".to_string()));
        assert_eq!(patches.len(), FALLBACK_PATCHES.len());
    }

    #[test]
    fn raw_url() {
        assert_eq!(
            github_raw_url(DEFAULT_REPO_URL, "abc123", "Cargo.toml").as_deref(),
            Some("https://raw.githubusercontent.com/anomalyco/rune/abc123/Cargo.toml")
        );
    }
}
