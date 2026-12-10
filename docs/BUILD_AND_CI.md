# Build and CI (GitHub Actions)

## Policy
- Do **not** build APKs locally in Termux.
- GitHub Actions builds Android artifacts.

## Workflow
`/.github/workflows/android.yml`

### Jobs
- `build-debug`
  - Installs JDK 17, Android SDK/NDK, Rust targets, cargo-ndk
  - Builds `forge-platform` (`cdylib`) for Android ABIs
  - Runs `gradle :app:assembleDebug`
  - Uploads debug APK artifact

- `build-release`
  - Same toolchain
  - Runs `gradle :app:assembleRelease`
  - Uploads release APK artifact
  - Attaches APK to GitHub Release when triggered by release event

## Android packaging notes
- Rust shared libs are output to `android/app/src/main/jniLibs/<abi>/`
- `AndroidManifest.xml` declares:
  - Leanback launcher (`LEANBACK_LAUNCHER`)
  - TV banner
  - NativeActivity (`android.app.lib_name = forge_platform`)
  - Media3 `PlayerActivity`

## Verification checklist (CI/manual on device)
- App appears in Android TV launcher
- D-pad navigation works on launcher shell and player
- Addon manifest URL installs (valid URL)
- Invalid addon URL shows error (no crash)
- Catalogs load and render
- Detail screen loads metadata and streams
- Media3 plays HLS/MP4 sample URLs
- Resume/progress stored locally
- No telemetry/ads SDKs present
