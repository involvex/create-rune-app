---
name: rune-ui
description: >-
  Build Rune native UI views with El/col/row, safe-area padding, critically
  damped springs, and OpenCode shell chrome. Use when editing crates/app/src/view.rs,
  layout, hot-patchable UI, toolbar/sidebar shells, or headless Runtime tests in a
  create-rune-app project.
---

# Rune native UI

Views live in `crates/app/src/view.rs` (desktop scaffolds, including desktop + web) or `src/view.rs` (no desktop package: Android-only, web-only, or Android + web). Under `rune dev`, only function-body edits hot-patch; signature or `State` field changes restart the process. Web scaffolds export `start()` from `lib.rs` for the wasm entry.

## Layout rules

- Prefer `col` / `row` / `el` / `text` from `rune`.
- View signature is `fn view(s: &State, cx: &mut Cx<State>) -> El`.
- Pad uniformly with `.padding(..)`; grow with `.grow(1.0)`.
- Pad with `Cx::safe_area()` and `bottom.max(cx.keyboard_inset())` so Android and web insets work; desktop insets are zero.
- Use critically damped springs (`Spring::new(duration, 0.0)` / kit motion). Bounce stays at `0`.
- Shell chrome: ~28px title strip on macOS/Windows, 50px toolbar, ~200px sidebar, 1px hairlines, 12px Inter via the OpenCode kit.
- Do not copy Graft's git-specific panes; keep the shared shell generic.

## Hot patch

`rune.toml` watches the scaffolded `view.rs` (and `src/ui/**/*.rs` under the same app crate if present). Keep view logic in those paths.

`create-rune-app generate <recipe>` writes example recipes (`todo`, `chat`, `fetch`, `drop-files`) into that `ui/` tree. Insert the generated `view` into the shell; the generator does not rewrite `view.rs`.

## Verify

```sh
cargo test -p app
rune dev
```

Assert with headless `Runtime::new(...).frame(0.0)` and `rt.find("key")` for layout changes.
