---
name: rune-web
description: >-
  Build Rune web apps as a wasm32 cdylib with wasm-bindgen start, then package
  with a matching Rune checkout's scripts/web-build.sh. Use when editing web
  entry points, wasm Cargo.toml targets, or serving target/web in a
  create-rune-app project.
---

# Rune web

## Rust

- The app crate is `cdylib` + `rlib` (`crates/app` when desktop is also scaffolded; the root package when there is no desktop platform).
- Depend on `wasm-bindgen = "0.2"` only under `[target.'cfg(target_arch = "wasm32")'.dependencies]`.
- Export `start()` with `#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]`. Native preview calls the same `start()` when there is no desktop binary.
- Pad with `Cx::safe_area()` and `Cx::keyboard_inset()`.

## Build

Do **not** vendor `scripts/web-build.sh`. Run it from a Rune checkout that matches the workspace pin.

```sh
rustup target add wasm32-unknown-unknown
# cargo install wasm-bindgen-cli --version <Cargo.lock wasm-bindgen> --locked
path/to/rune/scripts/web-build.sh app --out target/web
python3 -m http.server 8000 -d target/web
```

On Windows, run `web-build.sh` from Git Bash. Serve the whole `target/web` folder, including `snippets/`. Host `.wasm` as `application/wasm`. Localhost HTTP is enough for development; other hosts need HTTPS.

`web-build.sh app` selects the `app` package cdylib (`crates/app` or the root crate).
