---
name: anomaly-rune-ui
description: >-
  Build desktop Rune UI with Anomaly Paint, density profiles, SettingsRow /
  SettingsSection, and related anomaly-rune-ui components. Use when editing
  crates/app/src/view.rs in a create-rune-app project scaffolded with
  --ui anomaly.
---

# anomaly-rune-ui (opt-in)

This project pins `anomaly-rune-ui` and every Rune crate (`rune`, `rune-kit`,
`rune-theme-opencode`, `rune-headless`, and `[patch.crates-io]`) to the **same
Rune rev that anomaly-rune-ui declares**. Do not bump Rune independently.

## Entry point

```rust
use anomaly_rune_ui::{DensityProfile, Paint, SettingsRow, SettingsSection, page};

let p = Paint::from_cx(cx, None, DensityProfile::Utility); // or Some(true/false)
let section = SettingsSection::new("startup", "Startup").row(
    SettingsRow::new("login", "Launch at login")
        .description("Start when you log in.")
        .switch(s.launch_at_login, |s: &mut State, on| s.launch_at_login = on)
        .build(p),
);
page(p, "general", [section.build(p)])
```

## Rules

- Prefer `Paint` / `p.text()` / `p.muted()` / `p.tone(...)` over raw kit hex.
- Density: `Utility`, `Vault`, or `Workspace` — pick one profile per window.
- Desktop only: this skill is not for Android scaffolds.
- When bumping: move the `anomaly-rune-ui` git `rev`, then copy that rev's Rune
  URL + rev + patch table into the workspace `Cargo.toml`, then `rune check`.

## Verify

```sh
cargo test -p app
rune dev
```
