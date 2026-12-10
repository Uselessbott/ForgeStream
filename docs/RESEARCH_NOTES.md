# Research Notes (Phase 1)

## Stremio core observations
- `stremio-core` is a Rust engine with `types`, `models`, `runtime`, `addon_transport`, and `Env` abstraction.
- Design pattern: Elm-like unidirectional flow (`Action -> Msg -> Model update -> Effects -> Env -> Msg/Event`).
- Addon transport supports HTTP and legacy transport; manifests/resources are strongly typed.
- Resource model aligns with protocol: catalog/meta/stream/subtitles/addon_catalog.

## Stremio addon protocol observations
- Manifest is required and declares capabilities (`resources`, `types`, `catalogs`, `idPrefixes`, extras).
- Resource endpoints are deterministic and stateless.
- `catalog` supports extra args (`search`, `genre`, `skip`, etc.) encoded in path segment.
- Stream object may contain `url`, `ytId`, `infoHash`, `externalUrl`, subtitles, behavior hints.

## NuvioTV observations
- Android TV native app (Kotlin/Compose/Media3/Hilt/DataStore).
- Uses addon manifests and catalog/meta/stream fetch patterns similar to Stremio ecosystem.
- Playback is ExoPlayer/Media3-centric with subtitle/audio selection and TV-focused UI.
- Source/build indicates modern Android toolchain; not a Rust codebase.

## Implementation decisions for ForgeStream
- Keep Rust as primary app/core language.
- Use Slint for UI layer source (TV layout + focusable components).
- Use Android Media3 for actual playback (pragmatic and compatible on Android TV).
- Implement Stremio adapter first; keep Nuvio as separate future adapter (no unsafe JS execution).
- Use SQLite + JSON settings for local persistence and privacy.

## Risks / mitigations
- **Slint on NativeActivity integration complexity:** keep Media3/Leanback launcher shell and native activity entry; validate on CI APK/device.
- **Addon variability/malformed payloads:** tolerant serde models + explicit errors + no panics on fetch/parse.
- **Playback format/device variance:** delegate to Media3 (HLS/DASH/MP4/MKV support on device codecs).
- **Termux constraints:** no local Android build; CI-only packaging.
