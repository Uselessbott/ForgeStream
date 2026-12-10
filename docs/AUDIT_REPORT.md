# ForgeStream Audit Report (source audit)

## Scope
Static code audit + fixes performed in Termux. No APK built locally. No Android SDK/NDK installed locally.

## Files inspected
- Total files: 55 (source/docs/config/assets; excludes `.git` if created later)
- Key areas: Rust workspace crates, Slint UI, Android manifest/activities/resources, GitHub Actions workflow, docs

## Issues found and fixed
1. **Broken desktop UI module structure**
   - `forge-ui/src/main.rs` embedded full app logic but `app.rs` was missing and not wired cleanly for platform reuse.
   - Fixed by creating `forge-ui/src/app.rs`, making `run_app()` reusable, and simplifying `main.rs`.
2. **Android native entry not wired to UI**
   - `forge-platform` only logged on `android_main`; it did not initialize Slint Android backend.
   - Fixed by adding `forge_ui::app::run_android(app)` and Android Slint backend feature (`backend-android-activity-06`).
3. **Unnecessary/fragile Android deps in Rust platform crate**
   - `ndk-context/jni/ndk` were unused and risky for CI.
   - Removed; kept minimal `android-activity`, `log`, `android_logger`.
4. **Potential build/workflow mismatch**
   - Workflow did not pass Android platform to `slint_build`/cargo-ndk context explicitly.
   - Fixed workflow env (`SLINT_BACKEND=android-activity-06`) and retained `cargo-ndk` packaging.
5. **D-pad focus visibility gaps in Slint UI**
   - Clickable components lacked explicit focus scopes/borders.
   - Added `FocusScope` + focus border/visual state for nav items, posters, action buttons; added root Escape/back handler.
6. **Manifest/launcher configuration hardening**
   - Added `android:banner` on MainActivity for Leanback compatibility.
7. **Dead test file outside Cargo test harness**
   - `tests/addon_protocol_tests.rs` referenced crate path not configured as integration test target.
   - Replaced with in-crate unit tests in `forge-addon/src/protocol.rs`.
8. **Docs overclaimed runtime verification**
   - Updated docs to distinguish implemented vs not runtime-tested.

## Features status (post-fix, static)
### Implemented (code present)
- Workspace/module structure, settings store, SQLite schema, addon protocol adapter (manifest/catalog/meta/stream/subtitles), search/details/streams orchestration, Slint UI screens/shell, Android Media3 player activity, Android launcher activity, CI workflow.

### Implemented but not runtime-tested
- Android NativeActivity + Slint UI rendering on device
- End-to-end addon install -> catalog -> details -> stream playback on Android TV
- D-pad behavior across all Slint focus nodes on actual TV hardware/emulator
- Media3 playback on real device codecs/streams

### Incomplete / planned
- Full image loading/rendering in Slint cards (currently placeholders)
- Downloads/offline
- TMDB/Trakt/AniList integrations (optional)
- Nuvio JS plugin execution (intentionally unsupported; adapter needed)
- Advanced player settings UI wiring (speed/subtitle/audio selection UI inside Rust UI)

## D-pad status
- Static/UI code: **partially implemented/improved** (focus scopes + visual focus + Enter/Space activation + Escape back handler)
- Runtime verification: **not tested** (no Android emulator/device in Termux)

## Android launch risk status
- Manifest/entry points/resources reviewed and corrected for obvious issues.
- Native library name matches (`libforge_platform.so` via `forge-platform` cdylib).
- CI workflow configured to build/package APK artifacts.
- Actual launch: **not verified**.

## Validation run
- `cargo fmt --all -- --check`: **not run** (Rust toolchain not installed in Termux)
- `cargo check`: **not run** (Rust toolchain not installed in Termux)
- `cargo clippy`: **not run** (Rust toolchain not installed in Termux)
- `cargo test`: **not run** (Rust toolchain not installed in Termux)
- Android Gradle build: **not run locally** (by instruction; GitHub Actions only)

## GitHub Actions
- Workflow syntax/paths reviewed and updated for current structure.
- Successful build: **unknown until Actions run**.
