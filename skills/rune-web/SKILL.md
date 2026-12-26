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
- Wasm `rune` uses `default-features = false` and the WEB.md browser features (`a11y-tree`, `cpu-boot`, `embedded-fonts`, `partial-damage`, `retained-paint`, `text-edit`, `web-browser`). Native targets keep default `rune` features via `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`.
- Leave default `jspi` off for wasm. Default `jspi` makes `init()` fail on Safari, Firefox, and Chromium before 137 (`WebAssembly.Suspending` / `exnref`). Keep `[workspace] resolver = "3"` so native default features do not unify into the wasm build.
- Depend on `wasm-bindgen = "0.2"` only under `[target.'cfg(target_arch = "wasm32")'.dependencies]`. Fetch recipes also add `js-sys = "0.3"` there (`rune` does not re-export it) and use `js_sys::futures::spawn_local` as in Rune `examples/fetch`.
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
