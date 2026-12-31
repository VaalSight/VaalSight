# Changelog

All notable changes to **VaalSight** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Root Scoop bucket manifest (`bucket/vaalsight.json`) enabling `scoop bucket add vaalsight https://github.com/VaalSight/VaalSight`.
- Automated Docs-as-Code integrity workflow (`.github/workflows/docs-integrity.yml`) checking `llms.txt` parity, JSON-LD validity, `vaalsight.js` syntax, and stale binary-size drift.
- Consolidated `docs/llms-full.txt` dossier for AI coding assistants and research agents.

### Security
- **Fail-closed hot-data verification (`hot_data.rs`)**: enforces RFC 8032 Ed25519 + real wall-clock (`SystemTime::now()`) anti-freeze expiry whenever `.sig.json` is present, removing silent fallback to SHA-256-only when `VAALSIGHT_ED25519_PUBKEY` is unset.
- **Constant-time Ed25519 final checks (`crypto_ed25519.rs`)**: uses `ct_eq_32` for small-order torsion and final `R` point equality.
- **Companion server hardening (`companion.rs`, `main.rs`)**: defaults `--companion --serve` to `127.0.0.1:47820`, adds `Host` DNS-rebinding guard, `Origin`/`Sec-Fetch-Site` CSRF guard on `POST`, bounded 64 KB `Content-Length` reads, 16-worker concurrency cap (anti-Slowloris), `Content-Security-Policy`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, newline-stripped SSE `event_type`, and `GET /api/health`.
- **Windows & Cross-Platform hardening (`xinput.rs`, `installer.rs`, `updater.rs`, `winhttp.rs`, `backend_linux.rs`, `backend_macos.rs`)**: `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)`, zero `cmd.exe` shell interpolation on `--uninstall`, Unicode quote escaping, scoped legacy Python cleanup, strict repo-only release URL origin, `OpenOptions::create_new(true)` anti-TOCTOU staging, CRLF header stripping + exact 1 MiB response cap, and `--proto =https` / `--proto-redir =https` on Linux/macOS `curl`.
- **CI/CD supply chain**: pinned 18/18 external GitHub Actions across all 6 workflows to immutable 40-char commit SHAs, added `timeout-minutes` on all jobs, exported numeric `artifact_id` for SignPath, added post-signing SLSA L3 re-attestation on `VaalSight.exe` + `SHA256SUMS.txt`, removed `GEMINI_CLI_TRUST_WORKSPACE`, restricted Gemini Co-Maintainer to `OWNER`/`MEMBER`, and added weekly `.github/dependabot.yml`.

### Changed
- Gated `--visual-test` behind optional Cargo feature `visual-audit` (`Cargo.toml`, `main.rs`, `visual-screenshots.yml`) to reclaim release binary headroom below the 950 KB CI cap while compiling `--features visual-audit` in CI.
- Migrated macOS CI and SLSA L3 release builds to `macos-26-intel` with native macOS unit/smoke tests plus `aarch64-apple-darwin` cross-compilation and parallel per-OS release jobs.
- Synchronized all documentation, release notes, and static website metrics to the exact published `v1.0.0` binary sizes (`949.5 KB` Windows / `661.3 KB` Linux / `574.3 KB` macOS arm64).
- Upgraded static site (`docs/`): reconciled `ingame.html` hotkeys with `hud.rs`, replaced 1.17 MB PNG navbar icon with 499 B `vaalsight-mark.svg`, upgraded `--crimson` to `#e26b6b` (WCAG AA), added `aria-expanded` drawer sync, `@media print`, `content-visibility: auto`, `robots.txt`, `sitemap.xml`, `manifest.webmanifest`, and `<meta name="color-scheme" content="dark">`.

### Fixed
- Fixed UTF-8 multi-byte char-boundary slicing panic in `pob2.rs` (`parse_pob2_stat_value`) with regression test.
- Hardened `openHashDetails()` in `docs/vaalsight.js` against malformed URL hashes.

## [1.0.0] - 2026-12-31

### Added
- **Pure-Rust Core Overlay & PoE 2 (1.0+) Engine (`0` external crates, `0%` idle GPU/VRAM, `949.5 KB` Windows / `661.3 KB` Linux / `574.3 KB` macOS arm64)**:
  - CPU-rasterized GDI+ AntiAlias 4 rendering on Windows (`UpdateLayeredWindow`, `WS_EX_NOACTIVATE`), collision-free tooltip placement (`16:9` to `32:9`, `100%–200%` DPI), and instant `Alt` peek-through.
  - Persistent Campaign & Atlas bar (`F7`) driven by read-only `Client.txt` tailing (Acts 1–6 permanent rewards, resistance penalties, Atlas maps/deaths, and Personal Best map deltas).
  - Auto-detection and hot-reload of PoE 2 1.0 `BuildPlanner/*.build` profiles, dual-ring gear persistence (`equipped_gear.json`), and PoE 2 1.0+ mechanics (`Exceptional`, `Sanctified`, `Double Corrupted`, `Mutated`, `Parry` vs. `Raise Shield`, and *Omen of Whittling* target prediction).
- **Native 6-Tab Command Deck (`F9`) & Trade2 Economy**:
  - Tabs for Home, Trade 2, Session, Regex (`<= 50` chars Vendor/NPC and `<= 250` chars Stash/Waystone), Acts 1–6, and Setup with WCAG AAA contrast and Okabe–Ito colorblind mode.
  - Live Trade2 price check (`F2` / `Ctrl+D`, pin via `Shift+F2` / `Ctrl+Alt+D`) with anti-price-fixer filtering, `X-Rate-Limit-*` / `Retry-After` governance, `poe2scout` / `poe.ninja` + offline estimator fallback, and Merchant Tab Divine/Exalted anti-scam alerts.
- **Multi-OS Backends & Local Companion Server**:
  - Linux / Steam Deck (`VaalSight-Linux-x64`, **Beta**): X11/Wayland CPU BGRA overlay, Hyprland/Sway/KDE/Gamescope detection, Wine/Proton `Client.txt` path support, and `libsecret` integration.
  - macOS Apple Silicon (`VaalSight-macOS-arm64`, **Preview**): AppKit `NSPanel` window lifecycle, `NSPasteboard`, Keychain via `/usr/bin/security -i`, and `curl` rate-limit header parsing (native overlay rendering in progress).
  - Opt-in companion web UI (`--companion --serve 127.0.0.1:47820`) with pure-Rust QR code and SSE (`/api/events`) for SteamOS Game Mode, consoles, and GeForce NOW.
- **Supply-Chain Security & Distribution**:
  - RFC 8032 canonical Ed25519 + constant-time SHA-256 + anti-rollback/anti-freeze (`expires > 0`) verification for signed updates and data packs.
  - Deterministic MSVC builds (`/Brepro /OPT:REF /OPT:ICF /DEBUG:NONE /EMITVOLATILEMETADATA:NO`), **SLSA Build Level 3** provenance via reusable workflows, unified `SHA256SUMS.txt`, CycloneDX 1.5 SBOM, and Scoop/WinGet/Homebrew/Linux `.desktop` manifests.
