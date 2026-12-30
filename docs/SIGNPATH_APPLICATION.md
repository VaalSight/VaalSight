# SignPath Foundation — Open-Source Code Signing Application (VaalSight)

Use this pre-filled checklist to apply for free Windows Authenticode code signing with the **SignPath Foundation** (`signpath.org`, see terms at `https://signpath.org/terms.html`):

## 1. Project Details
- **Project Name**: `VaalSight`
- **GitHub Repository**: `VaalSight/VaalSight`
- **License**: `GNU General Public License v3.0 or later (GPL-3.0-or-later)` — OSI-approved, no commercial dual-licensing.
- **Project Description**: Native zero-dependency Rust overlay (`0%` GPU/VRAM, `< 950 KB`, `0` external crates) for Path of Exile 2 (1.0+). Strictly compliant with Grinding Gear Games Terms of Use (zero memory reading, zero DLL injection, zero multi-action automation).
- **Code Signing Policy File**: `SECURITY.md` (section *Code Signing Policy — SignPath Foundation & Apple Notarization*) + `README.md`.
- **Public Releases**: GitHub Releases tab of `VaalSight/VaalSight` (starting at `v1.0.0`).

## 2. Build & Governance Controls (Already Implemented)
- **Automated CI Build**: `.github/workflows/release.yml` + `.github/workflows/slsa-build-reusable.yml`
- **Deterministic MSVC Flags**: `-D warnings --remap-path-prefix=$PWD=/build/vaalsight -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/PDBALTPATH:VaalSight.pdb`
- **Supply-Chain Provenance**: GitHub Artifact Attestations (`actions/attest-build-provenance@v4`), unified `SHA256SUMS.txt`, and CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`).
- **Uninstallation Support**: Native `--uninstall` flag + Windows Add/Remove Programs (`HKCU\...\Uninstall\VaalSight`) registration.
- **Privacy Policy**: Published in `SECURITY.md` (zero telemetry, zero analytics, zero credentials transmitted; optional live economy queries only when requested by the user).

## 3. Activation Steps After SignPath Approval
1. Enable MFA on both your GitHub account (`Drescch`) and SignPath account.
2. In your SignPath project (`vaalsight`), create the `release-signing` policy linked to `.github/workflows/release.yml` with manual approval enabled.
3. Add two GitHub Repository Secrets in **Settings → Secrets and variables → Actions** of `VaalSight/VaalSight`:
   - `SIGNPATH_API_TOKEN`
   - `SIGNPATH_ORGANIZATION_ID`
4. Push the next release tag (e.g., `v1.0.1`) — the Authenticode signing step in `.github/workflows/release.yml` activates automatically.

## 4. Optional: Apple Developer ID Notarization (macOS)
If you enroll in the Apple Developer Program later, add these 6 repository secrets and `.github/workflows/slsa-build-reusable.yml` will automatically `codesign` and `notarytool` notarize `VaalSight-macOS-arm64`:
- `APPLE_CERTIFICATE` (base64 `.p12`)
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_SIGNING_IDENTITY`
- `APPLE_ID`
- `APPLE_APP_PASSWORD`
- `APPLE_TEAM_ID`
