//! Embedded agent skills copied into `.agents/skills`.

use anyhow::{Result, bail};

use crate::args::{Platform, UiKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkillId {
    RuneUi,
    RuneCli,
    RuneKit,
    RuneAndroid,
    RuneWeb,
    AnomalyRuneUi,
}

impl SkillId {
    pub const ALL: [SkillId; 6] = [
        SkillId::RuneUi,
        SkillId::RuneCli,
        SkillId::RuneKit,
        SkillId::RuneAndroid,
        SkillId::RuneWeb,
        SkillId::AnomalyRuneUi,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::RuneUi => "rune-ui",
            Self::RuneCli => "rune-cli",
            Self::RuneKit => "rune-kit",
            Self::RuneAndroid => "rune-android",
            Self::RuneWeb => "rune-web",
            Self::AnomalyRuneUi => "anomaly-rune-ui",
        }
    }

    pub fn prompt_hint(self) -> &'static str {
        match self {
            Self::RuneUi => "views, safe area, springs, shell chrome",
            Self::RuneCli => "rune dev / check / doctor / android and pin rules",
            Self::RuneKit => "rune-kit + OpenCode theme tokens",
            Self::RuneAndroid => "cdylib, manifest, rune android build",
            Self::RuneWeb => "cdylib, wasm start, web-build.sh",
            Self::AnomalyRuneUi => "Paint, SettingsRow, anomaly pin lock",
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
                "rune-web" => Self::RuneWeb,
                "anomaly-rune-ui" => Self::AnomalyRuneUi,
                other => bail!(
                    "unknown skill '{other}' (expected rune-ui, rune-cli, rune-kit, rune-android, rune-web, anomaly-rune-ui)"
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
            Self::RuneWeb => include_str!("../skills/rune-web/SKILL.md"),
            Self::AnomalyRuneUi => include_str!("../skills/anomaly-rune-ui/SKILL.md"),
        }
    }
}

/// Default skill set: kit UI for the OpenCode shell; anomaly skill when `--ui anomaly`.
pub fn default_skills_for(platforms: &[Platform], ui: UiKind) -> Vec<SkillId> {
    let mut skills = match ui {
        UiKind::Kit => vec![SkillId::RuneUi, SkillId::RuneCli, SkillId::RuneKit],
        UiKind::Anomaly => vec![SkillId::AnomalyRuneUi, SkillId::RuneUi, SkillId::RuneCli],
    };
    if platforms.contains(&Platform::Android) {
        skills.push(SkillId::RuneAndroid);
    }
    if platforms.contains(&Platform::Web) {
        skills.push(SkillId::RuneWeb);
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
        let desktop = default_skills_for(&[Platform::Desktop], UiKind::Kit);
        assert!(!desktop.contains(&SkillId::RuneAndroid));
        assert!(!desktop.contains(&SkillId::AnomalyRuneUi));
        let both = default_skills_for(&[Platform::Desktop, Platform::Android], UiKind::Kit);
        assert!(both.contains(&SkillId::RuneAndroid));
        assert!(!both.contains(&SkillId::RuneWeb));
        let web = default_skills_for(&[Platform::Web], UiKind::Kit);
        assert!(web.contains(&SkillId::RuneWeb));
        assert!(!web.contains(&SkillId::RuneAndroid));
        let anomaly = default_skills_for(&[Platform::Desktop], UiKind::Anomaly);
        assert!(anomaly.contains(&SkillId::AnomalyRuneUi));
        assert!(!anomaly.contains(&SkillId::RuneKit));
        assert!(!anomaly.contains(&SkillId::RuneAndroid));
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
