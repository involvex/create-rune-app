---
name: rune-kit
description: >-
  Use rune-kit components with the OpenCode theme (rune-theme-opencode) for
  Rune native UI. Use when adding buttons, switches, selects, overlays, or
  semantic color tokens in a create-rune-app project.
---

# rune-kit + OpenCode theme

```rust
let k = rune_theme_opencode::kit(cx.system_dark());
let mut layer = Vec::new();
let body = col()
    .child(Button::new("Save").on_press(|s: &mut State| s.save()).build(k))
    .child(Switch::new(s.on).label("Enabled").on_toggle(|s: &mut State| s.on = !s.on).build(k));
rune_kit::root(body, layer)
```

## Rules

- Prefer semantic kit colors (`k.c.*`) over raw hex.
- `rune_theme_opencode::kit(dark)` returns `&'static Kit`. Pass that reference to builders.
- Non-overlay builders end in `.build(k)`.
- Overlays take `.build(k, &mut layer)` and return their trigger; wrap with `rune_kit::root(body, layer)`.
- Match the scaffold shell: Inter / IBM Plex Mono, flat hairlines, critically damped springs.
- `Kit::neutral(dark)` is fine for labs; shipping apps use `rune_theme_opencode::kit`.

## Generate

From the app root:

```sh
create-rune-app generate --list
create-rune-app generate button
create-rune-app generate dialog
```

This writes `ui/<module>.rs` (desktop: `crates/app/src/ui`) with a `Demo` and `view(...)` helper. Wire that into `State` and `view.rs` yourself. Overlay ids take `layer` and still need `rune_kit::root(body, layer)`. `--force` overwrites; `--path DIR` sets the project root.
