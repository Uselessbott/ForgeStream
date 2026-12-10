# ForgeStream Architecture

## Goals
- Rust-first core for performance, memory safety, and portability.
- TV-first Slint UI (focus/remote friendly, landscape, 10-foot layout).
- Modular addon ecosystem with protocol adapters (Stremio first).
- Real playback on Android TV via Media3/ExoPlayer bridge (no fake player).
- GitHub Actions builds APKs (no local Android build required).

## Reference study (summary)

### Stremio (`stremio-core`, addon SDK/protocol)
- Core is a Rust state engine with models/runtime/effects and platform `Env` abstraction.
- Addon system is manifest-driven (`manifest.json`) with resource endpoints:
  - `/catalog/{type}/{id}/{extra}.json`
  - `/meta/{type}/{id}.json`
  - `/stream/{type}/{id}.json`
  - `/subtitles/{type}/{id}.json`
- Manifests declare `resources`, `types`, `idPrefixes`, `catalogs`, and `extra` filters.
- Transport is usually HTTPS + JSON; CORS expected for web clients (not required for native).

**Adopted in ForgeStream:** manifest/resource model, URL builder, adapter trait boundary, catalog/meta/stream/subtitle fetch flow, addon persistence and enable/disable.

### NuvioTV
- Android TV app (Kotlin + Compose TV + Media3) with addon-based catalog/stream loading.
- Strong TV UX patterns: side navigation, rails, detail screen, stream selection, player controls.
- Uses DataStore-style local persistence and repository layering.

**Adopted as patterns (not code):** TV navigation structure, rail-based home, detail->streams->player flow, playback controls expectations.  
**Not copied:** Kotlin UI architecture; ForgeStream keeps Rust/Slint core.

## Workspace modules

- `forge-core`: app orchestration/state/bootstrap, use-cases (install addon, load home/search/details/streams)
- `forge-addon`: addon protocol models + Stremio adapter + URL normalization/validation
- `forge-metadata`: normalized domain models (preview/detail/stream/subtitle/catalog)
- `forge-network`: reqwest client config (timeouts, UA, compression)
- `forge-storage`: SQLite persistence (addons/library/progress/settings KV)
- `forge-player`: playback abstraction + Android bridge contract + desktop fallback
- `forge-images`: disk image cache (bounded size, hash-based filenames)
- `forge-settings`: JSON settings store and privacy-safe defaults
- `forge-ui`: Slint UI model/bridge and desktop runner
- `forge-platform`: Android-facing cdylib/entrypoint bootstrap

## Runtime flow

1. `ForgeApp::bootstrap()` loads settings + DB + addon list + image cache.
2. UI requests home/search/details through `UiBridge`.
3. `forge-core` queries enabled addons via `forge-addon` adapter.
4. Results normalized into `forge-metadata` models for UI.
5. User selects stream -> Android `PlayerActivity` (Media3) plays URL.
6. Progress/history persisted in SQLite.

## Android integration strategy

- Rust builds `libforge_platform.so` via `cargo-ndk` for `arm64-v8a`, `armeabi-v7a`, `x86_64`.
- Android app includes:
  - Leanback launcher `MainActivity` (TV shell/entry)
  - `PlayerActivity` (Media3 ExoPlayer; real playback)
  - `android.app.NativeActivity` entry mapped to `forge_platform` for native UI bootstrap
- Gradle packages JNI libs from `android/app/src/main/jniLibs`.

## Performance choices

- Async reqwest + tokio for network calls.
- SQLite WAL mode + indexed tables.
- Bounded disk image cache with pruning.
- Catalog item caps and dedupe for search.
- No analytics/ads SDKs, no background polling services.

## Known limitations / next integration steps
- Slint NativeActivity rendering hookup on Android needs device validation in CI-produced APK (shell/player path is functional now).
- Stream resolver currently prefers direct URL/external URL; torrent/infoHash/debrid resolution is adapter-dependent and not fully implemented.
- Nuvio plugin runtime compatibility requires a separate sandboxed adapter (not raw JS execution in core).
- TMDB/Trakt/AniList are optional future adapters; no keys embedded.
