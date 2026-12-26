---
name: rune-android
description: >-
  Build and package Rune Android apps with cdylib, rune::android_main!, the
  RuneActivity manifest, and rune android build. Use when editing Android
  entry points, AndroidManifest.xml, or APK packaging in a create-rune-app project.
---

# Rune Android

## Rust

- The app crate is `cdylib` + `rlib` (`crates/app` when desktop is also scaffolded; the root package when Android-only).
- Export `rune::android_main!(start)` behind `cfg(target_os = "android")`.
- Pad with `Cx::safe_area()` and `Cx::keyboard_inset()`.

## Manifest

`mobile/android/AndroidManifest.xml` must keep:

- `Theme.DeviceDefault.NoActionBar`
- `android:windowSoftInputMode="adjustNothing"`
- `android:hardwareAccelerated="false"` on `RuneActivity` (not on `<application>`)
- `android:icon` / `android:roundIcon` pointing at `@mipmap/ic_launcher` (+ round)
- `dev.rune.RuneActivity` (prefer `launchMode="singleTask"` for deep links)
- `android:configChanges` including `fontScale|locale|layoutDirection`
- `meta-data android:name="dev.rune.lib_name"` matching the underscored crate name
- `ACCESS_NETWORK_STATE` for `Cx::network_status()`
- `RuneClipboardProvider` authority `<package>.rune.clipboard`
- `RuneShareProvider` authority `<package>.rune.share`

Adaptive icons live under `mobile/android/res/` (`values/`, `drawable/`, `mipmap-anydpi-v26/`).

`rune.toml` `[android]` points the packager at those files (`package = "app"`).

## Package

```sh
rune android build --abi arm64-v8a
# or --abi x86_64
```

Prefer a shared `CARGO_TARGET_DIR` env var. Do not set `[build] target-dir` in `.cargo/config.toml`.

`rune android` loads the Kotlin host (`dev.rune.*`) from the same Rune pin as workspace `Cargo.toml` via `cargo metadata`. Do not vendor `.kt` files into the app.

Prints `adb install` / `am start` lines. Do **not** run adb install or launch — the developer runs those on their device.
