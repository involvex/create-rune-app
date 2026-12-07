//! Embedded agent skills copied into `.agents/skills`.

use anyhow::{Result, bail};

use crate::args::Platform;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillId {
    RuneUi,
    RuneCli,
    RuneKit,
    RuneAndroid,
}

impl SkillId {
    pub const ALL: [SkillId; 4] = [
        SkillId::RuneUi,
        SkillId::RuneCli,
        SkillId::RuneKit,
        SkillId::RuneAndroid,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::RuneUi => "rune-ui",
            Self::RuneCli => "rune-cli",
            Self::RuneKit => "rune-kit",
            Self::RuneAndroid => "rune-android",
        }
    }

    pub fn prompt_hint(self) -> &'static str {
        match self {
            Self::RuneUi => "views, safe area, springs, shell chrome",
            Self::RuneCli => "rune dev / check / doctor and pin rules",
            Self::RuneKit => "rune-kit + OpenCode theme tokens",
            Self::RuneAndroid => "cdylib, manifest, cargo xtask android",
        }
    }

    pub fn parse_list(raw: &str) -> Result<Vec<Self>> {
        let mut out = Vec::new();
        for part in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let skill = match part {
                "rune-ui" => Self::RuneUi,
                "rune-cli" => Self::RuneCli,
                "rune-kit" => Self::RuneKit,
                "rune-android" => Self::RuneAndroid,
                other => bail!(
                    "unknown skill '{other}' (expected rune-ui, rune-cli, rune-kit, rune-android)"
                ),
            };
            if !out.contains(&skill) {
                out.push(skill);
            }
        }
        Ok(out)
    }

    pub fn markdown(self) -> &'static str {
        match self {
            Self::RuneUi => include_str!("../skills/rune-ui/SKILL.md"),
            Self::RuneCli => include_str!("../skills/rune-cli/SKILL.md"),
            Self::RuneKit => include_str!("../skills/rune-kit/SKILL.md"),
            Self::RuneAndroid => include_str!("../skills/rune-android/SKILL.md"),
        }
    }
}

/// Default skill set: always include ui/cli/kit; android only when that platform is selected.
pub fn default_skills_for(platforms: &[Platform]) -> Vec<SkillId> {
    let mut skills = vec![SkillId::RuneUi, SkillId::RuneCli, SkillId::RuneKit];
    if platforms.contains(&Platform::Android) {
        skills.push(SkillId::RuneAndroid);
    }
    skills
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_defaults() {
        assert_eq!(
            SkillId::parse_list("rune-ui,rune-cli").unwrap(),
            vec![SkillId::RuneUi, SkillId::RuneCli]
        );
        let desktop = default_skills_for(&[Platform::Desktop]);
        assert!(!desktop.contains(&SkillId::RuneAndroid));
        let both = default_skills_for(&[Platform::Desktop, Platform::Android]);
        assert!(both.contains(&SkillId::RuneAndroid));
    }

    #[test]
    fn skill_bodies_are_nonempty() {
        for skill in SkillId::ALL {
            assert!(
                skill.markdown().contains("---"),
                "{} missing frontmatter",
                skill.as_str()
            );
        }
    }
}
