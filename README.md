<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="https://vaalsight.github.io/VaalSight/">🌐 Landing Page</a>
</p>

<p align="center">
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/release.svg" alt="Release v1.0.0" /></a>
  <a href="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml"><img src="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml/badge.svg" alt="Multi-OS CI" /></a>
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/size.svg" alt="Binary under 950 KB" /></a>
  <a href="vaalsight-rs/Cargo.toml"><img src="assets/badges/crates.svg" alt="0 External Crates" /></a>
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="GPL-3.0-or-later" /></a>
</p>

# VaalSight

**Pure-Rust, 0% GPU/VRAM, 100% open-source (GPL-3.0-or-later) overlay & Command Deck for Path of Exile 2 (1.0+) — `v1.0.0`.**  
No Electron · No Chromium/WebView2 · No Overwolf · No `POESESSID` · No memory reading · Single portable binary **`< 950 KB`**.

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*

## Download & Quick Start (`v1.0.0`)

Official binaries, `SHA256SUMS.txt`, and CycloneDX SBOM are published automatically in [**Releases**](https://github.com/VaalSight/VaalSight/releases/latest):

| Platform | Official Binary | Quick Start |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | [**`VaalSight.exe`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight.exe) (`< 950 KB`) | Portable: launch with PoE 2 in *Windowed Fullscreen*. Optional Start Menu/Desktop install with uninstaller: `VaalSight.exe --install` (remove with `--uninstall`). |
| **macOS 13+ (Apple Silicon)** | [**`VaalSight-macOS-arm64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-macOS-arm64) | Terminal: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (or local companion: `--companion --serve 127.0.0.1:47820`). |
| **Linux / Steam Deck (x64)** | [**`VaalSight-Linux-x64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-Linux-x64) | Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (or local companion in Game Mode: `--companion --serve 127.0.0.1:47820`). |
| **Verification & SBOM** | [**`SHA256SUMS.txt`**](https://github.com/VaalSight/VaalSight/releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/vaalsight-sbom.cdx.json) | Verify SHA-256 or run `gh attestation verify <binary> --repo VaalSight/VaalSight`. |

## Why VaalSight? (Honest Comparison)

| Metric | VaalSight v1.0.0 | Typical Electron Overlays | Overwolf-Based Overlays |
| :--- | :--- | :--- | :--- |
| **Download / Install Size** | **`< 950 KB`** (1 portable binary) | 120–250 MB | 300+ MB + Overwolf runtime |
| **GPU / VRAM Usage** | **`0%` GPU · `0 MB` VRAM** | Chromium GPU process (100–400 MB) | GPU hook + ad renderer |
| **External Dependencies** | **`0` crates** (pure Rust `std`) | 1,000+ npm packages | Closed-source proprietary SDK |
| **FreeSync / G-Sync (VRR)** | **Zero stutter** (CPU layered window) | Occasional VRR flicker | Frequent VRR / hook conflicts |
| **Ads / Telemetry / Login** | **None** (no `POESESSID`, no ads) | Usually none | Ads + telemetry |

## Visual Preview

| Upgrade HUD + Craftability | Waystone BRICK Alert |
| :---: | :---: |
| ![Upgrade HUD](assets/screenshots/hud_upgrade_craft.png) | ![Waystone Brick HUD](assets/screenshots/hud_waystone_brick.png) |

| Native Command Deck (`F9`) | Persistent Campaign / Atlas Bar (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Atlas Zone Bar](assets/screenshots/zone_bar_atlas.png) |

## Key Features

- **0% GPU/VRAM PoE 2 Dark-Fantasy Renderer**: 100% CPU-rasterized (`UpdateLayeredWindow` + GDI+ AntiAlias 4 on Windows; AppKit `NSPanel` on macOS; X11/Wayland CPU BGRA on Linux) — zero DirectX hooks, immune to FreeSync/G-Sync stutter.
- **Zero-Setup PoE 2 1.0 Auto-Detection**:
  - Tails `Client.txt` automatically (class, level, zone, elemental resistance penalty, Act 1–6 zone guide, permanent passive/Spirit/resistance reward tracker, **Atlas/Endgame** mode, and **Personal Best Delta** per map).
  - Hot-reloads PoE 2 1.0 `BuildPlanner/*.build` profiles (Windows + OneDrive, macOS, and Linux/Proton).
  - Persists equipped gear in `equipped_gear.json` with full **2-ring** support (`ring_1` and `ring_2`).
- **Collision-Free Positioning + `Alt` Peek-Through**: Clears the native PoE 2 tooltip across `16:9`, `21:9`, and `32:9` displays (`1920×1080` to `5120×1440`) and `100%–200%` DPI; holding `Alt` instantly hides the overlay.
- **Trade2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: Rate-limit governance (`X-Rate-Limit-*`, `Retry-After`, Cloudflare guard), `Corrupted`/`Fractured`/`Exceptional` guardrails, `poe2scout` + offline fallback, and Merchant Tab Divine/Exalted anti-scam alert.
- **PoE 2 1.0 Craft Oracle**: Fracturing Orb eligibility, Omen of Whittling target prediction, Sanctify vs. Vaal odds, Weapon Set I/II Spirit budget guard, and Pre-Craft value delta.
- **Accessibility & Controller**: **Okabe–Ito** colorblind palette + geometric rarity tags, live **EN-US / PT-BR (`F10`)** toggle, 12×12 / 24×24 Dump-Tab grid, and XInput Radial HUD (`LB+RB`).

## In-Game Hotkeys

| Key / Controller | Action |
| :--- | :--- |
| `Ctrl+C` | Analyze item under cursor (Upgrade, Craftability, Whittling, Waystone BRICK) |
| `F2` / `Ctrl+D` | Live Trade2 price check (Anti-Price-Fixer + quick-sell range) |
| `Shift+F2` | Pin the price card on screen |
| `Hold Alt` | Instant *peek-through* (hides overlay while `Alt` is held) |
| `F5` | *Pin-to-Replace*: pin the last item to compare directly against the next |
| `F6` / `LB+D-Pad Left` | Switch **Weapon Set I ↔ Weapon Set II** |
| `F7` | Toggle HUD and persistent Campaign / Atlas bar |
| `F8` | Equip last copied item (saved to `equipped_gear.json`, 2-ring aware) |
| `F9` | Open/close native Command Deck (6 tabs: Home, Trade 2, Session, Regex, Acts 1–6, Setup) |
| `F10` | Live language switch (**EN-US ↔ PT-BR**) |
| `F11` | Copy next safe Waystone Regex (50/250-char cap) to clipboard |
| `LB+RB` / `LB+Y` | Open Controller Radial HUD / run Price Check |

## Security, SmartScreen & GGG ToS Trust

- **100% GGG ToS Compliant**: Zero memory reading, zero DLL injection, zero macro automation (strictly 1 keypress = 1 action), zero `POESESSID` or login tokens.
- **Why Windows SmartScreen may appear on v1.0.0**: VaalSight v1.0.0 is a new open-source release while our free open-source signing certificate via SignPath Foundation is being finalized. Every official binary is built publicly on GitHub Actions with **SLSA Build Level 3** provenance, reproducible builds (`/Brepro`), `SHA256SUMS.txt`, and a CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`).
- **Verify or Build Yourself in ~15s**:
  ```powershell
  gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
  gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
  gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight
  # Or build from auditable 0-crate Rust source:
  cd vaalsight-rs && cargo build --release
  ```
- **Code Signing Policy**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.* Full security & privacy policy in [`SECURITY.md`](SECURITY.md).

## Bugs, Ideas & Community

Found a bug or have a feature idea? Open a guided issue in [**Issues**](https://github.com/VaalSight/VaalSight/issues/new/choose) or join [**GitHub Discussions**](https://github.com/VaalSight/VaalSight/discussions). For security reports, use [**Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) per [`SECURITY.md`](SECURITY.md).

## License

Distributed under **GNU GPL-3.0-or-later** — see [`LICENSE`](LICENSE) and [`SECURITY.md`](SECURITY.md).
