# Security & Code Signing Policy — VaalSight

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `1.0.x` | Yes |
| `< 1.0.0` | No |

## Architectural Guarantees & GGG ToS Posture
- **Zero external crates (`[dependencies]` empty)**: the entire Rust codebase is auditable from source (`GPL-3.0-or-later`).
- **Zero memory reading or game client modification**: built for Grinding Gear Games Terms of Use compliance (sections 7b, 7c, 7i) — no `ReadProcessMemory`, no DLL injection, no packet capture, and no click automation (`tos_automated_clicks = 0`). Grinding Gear Games does not officially pre-approve or endorse individual third-party tools.
- **1 keypress = 1 action**: chat helpers (`Alt+H` `/hideout`, `F4` `/exit`) and on-demand price checks run strictly on manual player input while Path of Exile 2 (`POEWindowClass`) is focused.
- **No `POESESSID` and no embedded browser**: the overlay never requests session cookies and embeds no Electron, Chromium, or WebView2 (`0%` idle GPU/VRAM).
- **Local-only Companion Server by default**: `--companion --serve` defaults to loopback (`127.0.0.1:47820`) so it is not exposed to your LAN unless you explicitly bind another interface.
- **Cryptographic Verification (RFC 8032 Ed25519 + SHA-256 + Anti-Rollback/Anti-Freeze)**: hot-updatable data packs (`data/repoe2-data.json`) and self-updater flows enforce strict canonical Ed25519 signatures, constant-time SHA-256 checks, monotonic `sequence_number` rollback protection, and mandatory non-zero signed expiry timestamps.
- **Reproducible Builds, SBOM & SLSA Build Level 3 Provenance**: `.github/workflows/release.yml` and `.github/workflows/slsa-build-reusable.yml` build in isolated parallel runners (`windows-latest`, `ubuntu-latest`, and `macos-26-intel` cross-compiling `aarch64-apple-darwin`) with `SOURCE_DATE_EPOCH`, `--remap-path-prefix`, `/Brepro /OPT:REF /OPT:ICF /DEBUG:NONE /EMITVOLATILEMETADATA:NO` (Windows), unified `SHA256SUMS.txt`, CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`), and `actions/attest-build-provenance@v4`. Note that SLSA provenance establishes build origin and integrity; it does not by itself guarantee software is vulnerability-free.

## Code Signing Policy (SignPath Foundation & Apple Notarization)
- **Windows Authenticode (SignPath Foundation — Application Pending)**: `v1.0.0` is currently unsigned while our open-source certificate application is being reviewed. *Once approved, free code signing will be provided by SignPath.io, certificate by SignPath Foundation.*
  - **Team roles**: Maintainers / Authors, Reviewers, and Approvers are managed with MFA enforced on GitHub and SignPath; every signed release is built exclusively from public source on GitHub Actions CI with manual release approval.
  - **macOS Developer ID**: Optional `codesign` + `notarytool` pipeline is built into `.github/workflows/slsa-build-reusable.yml` and activates automatically when Apple Developer ID secrets are configured.
- **Privacy Policy**: *This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.* Optional live economy/price lookups (GGG CDN `web.poecdn.com`, `api.poe2scout.com`, `poe.ninja`, and `/api/trade2/`) transmit only the queried item/league data with no telemetry, analytics, or account credentials, and VaalSight operates 100% offline using its local RePoE2 database when offline mode is selected.

## Verifying Downloads
Download official binaries **only** from the [**GitHub Releases**](https://github.com/VaalSight/VaalSight/releases/latest) page (never from third-party mirrors or password-protected archives) and verify both `SHA256SUMS.txt` and GitHub SLSA Build Level 3 provenance before running:

```powershell
# 1. Verify SLSA Build Level 3 provenance (GitHub CLI):
gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight

# 2. Verify SHA-256 checksums without GitHub CLI (Windows PowerShell):
Get-FileHash .\VaalSight.exe -Algorithm SHA256
# Or on Linux / macOS:
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Reporting a Vulnerability
Please report **security vulnerabilities** privately via [**GitHub Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) before disclosing details publicly. We aim to acknowledge reports within 72 hours. For non-security community conduct reports, follow [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).

## Legal Notice
*This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*

## Defense-in-Depth Hardening (v1.0.x Security Baseline)
- **Fail-Closed Hot-Data Verification (`hot_data.rs`)**: whenever a detached `.sig.json` exists alongside `repoe2-data.json`, VaalSight enforces RFC 8032 Ed25519 verification with real wall-clock (`SystemTime::now()`) anti-freeze expiration and refuses to fall back to SHA-256-only if `VAALSIGHT_ED25519_PUBKEY` is unset.
- **Constant-Time Ed25519 Verification (`crypto_ed25519.rs`)**: strict canonical scalar bounds (`s < L`), small-order torsion rejection, and constant-time 32-byte point equality (`ct_eq_32`).
- **Companion Server Isolation (`companion.rs`)**: loopback-only by default (`127.0.0.1:47820`), `Host` validation against DNS rebinding, `Origin`/`Sec-Fetch-Site` CSRF rejection on `POST`, bounded 64 KB `Content-Length` reads, 16-worker concurrency cap (anti-Slowloris), `Content-Security-Policy`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, and newline-stripped SSE event framing.
- **Windows Native Safety (`xinput.rs`, `installer.rs`, `updater.rs`, `winhttp.rs`)**: `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)` blocks DLL hijacking; `--uninstall` uses PowerShell `-LiteralPath` via environment variable with zero `cmd.exe` shell interpolation; self-update rejects shared CDN hosts and stages atomically via `OpenOptions::create_new(true)`; HTTP headers reject CRLF/NUL injection and cap responses at 1 MiB.
- **CI/CD Supply Chain (`.github/workflows/`, `.github/dependabot.yml`)**: 100% of third-party GitHub Actions pinned to immutable 40-character commit SHAs, explicit `timeout-minutes` on every job, post-signing SLSA Build Level 3 provenance attestation on `VaalSight.exe` + `SHA256SUMS.txt`, and weekly Dependabot SHA refresh PRs.
