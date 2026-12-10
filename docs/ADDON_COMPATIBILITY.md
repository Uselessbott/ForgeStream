# Addon Compatibility

## Supported now (Stremio protocol)

ForgeStream implements a native Rust Stremio-compatible adapter.

### Manifest
- Fetches `manifest.json` (or normalizes base URL to manifest URL)
- Validates required fields: `id`, `name`, `version`
- Reads: `resources`, `types`, `idPrefixes`, `catalogs`, `catalog extras`, `behaviorHints` (stored/preserved)

### Resources
- `catalog` (including `extra` args like `search`, `skip`, `genre` when provided by manifest)
- `meta`
- `stream`
- `subtitles`

### Request format
- Base URL normalized by trimming trailing `/manifest.json`
- Path format:
  - `/{resource}/{type}/{id}.json`
  - `/{resource}/{type}/{id}/{extra}.json` (when extras present)

### Stream handling
- Supports direct `url` and `externalUrl`
- Preserves metadata fields (`name`, `title`, `description`, `behaviorHints`, subtitles hints)
- `infoHash` / `ytId` are parsed in models but full specialized playback/resolution is not yet implemented

## Safety / validation
- HTTPS/HTTP supported (HTTP allowed because some local/LAN sources use it; user-controlled)
- Malformed JSON handled as errors (no crash)
- Non-success HTTP responses surfaced as status messages
- No arbitrary addon code execution

## Nuvio plugins
- NuvioTV uses addon-style remote sources and also has plugin/scraper ecosystems in related projects.
- ForgeStream does **not** execute Nuvio JS plugins.
- A dedicated `Nuvio adapter` can be added later if a stable, documented manifest/API contract is targeted.
- Until then, Nuvio compatibility is "not guaranteed" and intentionally unsupported for script execution.

## Future adapters (architecture-ready)
- Jellyfin / Emby / Plex (authenticated media server APIs)
- Custom JSON catalog APIs
- Nuvio adapter (sandboxed/limited, no untrusted code execution by default)
