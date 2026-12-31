# SignPath Foundation — Open-Source Code Signing Summary (VaalSight)

Public reference summarizing VaalSight's project metadata and build governance controls for free Windows Authenticode code signing through the **SignPath Foundation** (`https://signpath.org`). For the full public Code Signing Policy, team roles, and Privacy Policy, see [`SECURITY.md`](../SECURITY.md).

## 1. Project Details
- **Project Name**: `VaalSight`
- **GitHub Repository**: `https://github.com/VaalSight/VaalSight`
- **License**: `GNU General Public License v3.0 or later (GPL-3.0-or-later)` — OSI-approved, no commercial dual-licensing.
- **Project Description**: Native zero-dependency Rust overlay (`0%` idle GPU/VRAM, `949.5 KB` / `972,288` bytes on `v1.0.0`, `< 950 KB` CI cap, `0` external crates) for Path of Exile 2 (1.0+). Built for Grinding Gear Games Terms of Use compliance (zero memory reading, zero DLL injection, zero multi-action automation).
- **Code Signing Policy**: [`SECURITY.md`](../SECURITY.md) (section *Code Signing Policy*) and [`README.md`](../README.md).
- **Public Releases**: GitHub Releases of `VaalSight/VaalSight` (starting at `v1.0.0`).

## 2. Build & Governance Controls
- **Automated CI Build**: `.github/workflows/release.yml` and `.github/workflows/slsa-build-reusable.yml`.
- **Deterministic MSVC Flags**: `-D warnings --remap-path-prefix=$PWD=/build/vaalsight -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/DEBUG:NONE -Clink-arg=/EMITVOLATILEMETADATA:NO`
- **Supply-Chain Provenance**: GitHub Artifact Attestations (`actions/attest-build-provenance@v4`), unified `SHA256SUMS.txt`, and CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`).
- **Uninstallation Support**: Native `--uninstall` flag + Windows Add/Remove Programs (`HKCU\...\Uninstall\VaalSight`) registration.
- **Privacy Policy**: Published in [`SECURITY.md`](../SECURITY.md) (zero telemetry, zero analytics, zero credentials transmitted; optional live economy queries only when requested by the user).
