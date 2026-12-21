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
`rune-theme-opencode`, `rune-headless`) to the **same Rune rev that
anomaly-rune-ui declares**. Do not bump Rune independently. Current
`anomaly-rune-ui` `main` and the Rune rev it pins have no `[patch.crates-io]`
table. If the workspace still has one, keep those entries on that same Rune rev.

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
  URL + rev into the workspace `Cargo.toml`. Copy a `[patch.crates-io]` table
  only if that crate's manifest still declares one. Then `rune check`.

## Verify

```sh
cargo test -p app
rune dev
```
