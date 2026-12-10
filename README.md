# ForgeStream (Forge Media)

ForgeStream is a Rust-first, Android TV / Google TV streaming client for user-installed addons and authorized media sources.

- **Platform:** Android TV / Google TV (Leanback)
- **Core language:** Rust
- **UI:** Slint (Rust)
- **Playback:** Android Media3 (ExoPlayer) bridge for real HLS/DASH/MP4/MKV playback
- **Build:** GitHub Actions (no local APK build required)

> ForgeStream does **not** host or bundle copyrighted content. It is a client for user-installed addons, user media servers, and authorized sources.

## Current status (source audit)
- Source code and Android/CI config are present and were statically audited.
- Rust toolchain/Android SDK are **not** installed in Termux, so local compile/tests were not executed.
- APK build success is only verifiable via GitHub Actions.

## Implemented (code present)
- Modular Cargo workspace (`forge-core`, `forge-addon`, `forge-ui`, `forge-player`, etc.)
- Stremio-compatible addon protocol adapter (manifest/catalog/meta/stream/subtitles)
- Addon manager data model (install by URL, enable/disable, remove, persist in SQLite)
- TV-oriented Slint UI shell (sidebar, hero, rails, search, addons, details, settings)
- Local persistence (SQLite): addons, library, watch progress/history
- Privacy-first defaults: no ads, no analytics, no tracking, no account required
- Android TV manifest + Leanback launcher + banner
- Media3 player Activity for real stream playback (HLS/DASH/MP4/MKV)
- GitHub Actions workflow to build debug/release APKs and upload artifacts

## Not runtime-verified yet
- NativeActivity + Slint UI on real Android TV device/emulator
- End-to-end D-pad behavior on device
- End-to-end addon -> details -> Media3 playback on device
- GitHub Actions APK build completion

## Repository layout
- `crates/` Rust workspace crates
- `ui/` Slint UI (`app.slint`, theme/components)
- `android/` Android TV wrapper app (Gradle + Media3 + NativeActivity entry)
- `.github/workflows/android.yml` CI build
- `docs/` architecture, addon compatibility, build/verification notes, audit report

## Build (GitHub Actions only)
1. Push to GitHub (`main`/`master`) or run workflow manually.
2. Workflow builds Rust `forge-platform` shared libs for Android ABIs via `cargo-ndk`.
3. Workflow assembles Android APK with Gradle.
4. Download APK artifacts from the Actions run.

## Addon protocol support (current)
Supported (Stremio-compatible): manifest fetch/validation, catalog/meta/stream/subtitles, basic extra args.
Not fully implemented: `infoHash`/torrent resolution, `ytId` native playback handling, Nuvio JS plugin execution.

## Privacy
- No ads SDKs
- No analytics SDKs
- No telemetry
- No required sign-in
- External requests only for user-configured addons/actions

## License
MIT (see `LICENSE`).
