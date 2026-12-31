# Security & Code Signing Policy — VaalSight

## Supported Versions

| Version | Supported |
| :--- | :--- |
| `1.0.x` | Yes |
| `< 1.0.0` | No |

## Architectural Guarantees & GGG ToS Compliance
- **Zero external crates (`[dependencies]` empty)**: the entire Rust codebase is 100% auditable from source (`GPL-3.0-or-later`).
- **Zero memory reading or game client modification**: strict compliance with Grinding Gear Games Terms of Use (sections 7b, 7c, 7i) — no `ReadProcessMemory`, no DLL injection, no packet capture, and no click automation (`tos_automated_clicks = 0`).
- **1 keypress = 1 action**: chat helpers (`/hideout`, `/exit`) and on-demand `Ctrl+C` run strictly on manual player input while Path of Exile 2 (`POEWindowClass`) is focused.
- **No `POESESSID` and no embedded browser**: the overlay never requires session cookies and embeds no Electron, Chromium, or WebView2 (`0%` GPU/VRAM).
- **Cryptographic Verification (RFC 8032 Ed25519 + SHA-256 + Anti-Rollback/Anti-Freeze)**: hot-updatable data packs (`data/repoe2-data.json`) and self-updater flows support strict canonical Ed25519 signatures, constant-time SHA-256 checks, monotonic `sequence_number` rollback protection, and signed expiry timestamps.
- **Reproducible Builds, SBOM & SLSA Build Level 3 Provenance**: `.github/workflows/release.yml` builds with `SOURCE_DATE_EPOCH`, `--remap-path-prefix`, `/Brepro /OPT:REF /OPT:ICF /DEBUG:NONE /EMITVOLATILEMETADATA:NO` (Windows), unified `SHA256SUMS.txt`, CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`), and `actions/attest-build-provenance@v4`.

## Code Signing Policy (SignPath Foundation & Apple Notarization)
- **Windows Authenticode (SignPath Foundation)**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.*
  - **Team roles**: Maintainers / Authors, Reviewers, and Approvers are managed with MFA enforced on GitHub and SignPath; every signed release is built exclusively from public source on GitHub Actions CI with manual release approval.
  - **macOS Developer ID**: Optional `codesign` + `notarytool` pipeline is built into `.github/workflows/slsa-build-reusable.yml` and activates automatically when Apple Developer ID secrets are configured.
- **Privacy Policy**: *This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.* Optional live economy/price lookups (GGG CDN `web.poecdn.com`, `api.poe2scout.com`, `poe.ninja`, and `/api/trade2/`) transmit only the queried item/league data with no telemetry, analytics, or account credentials, and VaalSight operates 100% offline using its local RePoE2 database when offline mode is selected.

## Verifying Downloads
Download official binaries **only** from the [**GitHub Releases**](https://github.com/VaalSight/VaalSight/releases/latest) page and verify both `SHA256SUMS.txt` and GitHub SLSA L3 provenance before running:

```powershell
gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight
```

## Reporting a Vulnerability
Please report security vulnerabilities privately via [**GitHub Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) before disclosing details publicly. We aim to acknowledge reports within 72 hours.

## Legal Notice
*This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*
