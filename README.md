<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="https://vaalsight.github.io/VaalSight/">🌐 Website</a>
</p>

<p align="center">
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/release.svg" alt="Release v1.0.1" /></a>
  <a href="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml"><img src="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml/badge.svg" alt="Multi-OS CI" /></a>
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/size.svg" alt="Binary under 950 KB" /></a>
  <a href="vaalsight-rs/Cargo.toml"><img src="assets/badges/crates.svg" alt="0 External Crates" /></a>
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="GPL-3.0-or-later" /></a>
</p>

# VaalSight

**Price-check drops, spot build upgrades, catch lethal Waystones, and track Campaign/Atlas progress in Path of Exile 2 (1.0+) — without losing a single frame.**  
Built in pure Rust (`0` external crates, `0%` idle GPU/VRAM, `GPL-3.0-or-later`). No Electron · No Overwolf · No `POESESSID` · No memory reading · `933.5 KB` portable Windows binary (`667.4 KB` Linux, `574.3 KB` macOS arm64, strict `< 950 KB` CI cap).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*

## Download & Quick Start (`v1.0.1`)

Download official binaries **only** from [**GitHub Releases**](https://github.com/VaalSight/VaalSight/releases/latest) (every release includes `SHA256SUMS.txt`, a CycloneDX 1.5 SBOM, and SLSA Build Level 3 provenance):

| Platform | Status | Official Binary | Quick Start |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Stable** | [**`VaalSight.exe`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight.exe) (`933.5 KB`) | Portable: launch with PoE 2 in *Windowed Fullscreen*. Optional Start Menu/Desktop install with uninstaller: `VaalSight.exe --install` (`--uninstall` removes it). |
| **Linux / Steam Deck (x64)** | **Beta** | [**`VaalSight-Linux-x64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-Linux-x64) (`667.4 KB`) | Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (or local companion in Game Mode: `--companion --serve 127.0.0.1:47820`). |
| **macOS 13+ (Apple Silicon)** | **Preview** | [**`VaalSight-macOS-arm64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-macOS-arm64) (`574.3 KB`) | AppKit `NSPanel` lifecycle + CLI/companion ready; native overlay rendering in progress. Run: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (or `--companion --serve 127.0.0.1:47820`). |
| **Verification, SBOM & Data** | — | [**`SHA256SUMS.txt`**](https://github.com/VaalSight/VaalSight/releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/vaalsight-sbom.cdx.json) · [**`repoe2-data.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/repoe2-data.json) ([`.sha256`](https://github.com/VaalSight/VaalSight/releases/latest/download/repoe2-data.json.sha256)) | Verify SHA-256 and SLSA Build Level 3 provenance: `gh attestation verify <binary> --repo VaalSight/VaalSight`. |

**Install via Scoop (Windows):**

```powershell
scoop bucket add vaalsight https://github.com/VaalSight/VaalSight
scoop install vaalsight/vaalsight
```

## Why VaalSight? (Honest Comparison)

| Metric | VaalSight v1.0.1 | Typical Electron Overlays | Overwolf-Based Overlays |
| :--- | :--- | :--- | :--- |
| **Binary / Install Size** | **`933.5 KB`** Win · **`667.4 KB`** Linux · **`574.3 KB`** macOS | 120–250 MB | 300+ MB + Overwolf runtime |
| **Idle GPU / VRAM Usage** | **`0%` GPU · `0 MB` VRAM** (CPU-rendered) | Chromium GPU process (100–400 MB) | GPU hook + ad renderer |
| **External Dependencies** | **`0` crates** (pure Rust `std`) | Hundreds of npm packages | Closed-source proprietary SDK |
| **FreeSync / G-Sync (VRR)** | **No GPU hook** (CPU layered window) | Occasional VRR flicker | Frequent VRR / hook conflicts |
| **Ads / Telemetry / Login** | **None** (`GPL-3.0-or-later`, no `POESESSID`) | Usually none | Ads + telemetry |

**When not to use VaalSight:** If you want embedded video build guides, ad-supported plugin stores, exclusive *Fullscreen* support (Windows overlays require *Windowed Fullscreen* or *Windowed*), or a finished macOS graphical overlay today (macOS native overlay rendering is still in Preview), another tool may fit better.

## Visual Preview

| Upgrade HUD + Craftability | Waystone BRICK Alert |
| :---: | :---: |
| ![Upgrade HUD](assets/screenshots/hud_upgrade_craft.png) | ![Waystone Brick HUD](assets/screenshots/hud_waystone_brick.png) |

| Native Command Deck (`F9`) | Persistent Campaign / Atlas Bar (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Atlas Zone Bar](assets/screenshots/zone_bar_atlas.png) |

## Key Features

- **CPU-Rasterized PoE 2 Overlay (`0%` idle GPU/VRAM)**: `UpdateLayeredWindow` + GDI+ AntiAlias 4 on Windows, X11/Wayland CPU BGRA on Linux, and AppKit `NSPanel` preview on macOS — no DirectX hooks and no Chromium runtime.
- **Zero-Setup PoE 2 1.0 Auto-Detection**:
  - Tails local `Client.txt` read-only (class, level, zone, elemental resistance penalty, Act 1–6 zone guide, permanent passive/Spirit/resistance reward tracker, **Atlas/Endgame** mode, and **Personal Best Delta** per map).
  - Hot-reloads PoE 2 1.0 `BuildPlanner/*.build` profiles (Windows + OneDrive, macOS, and Linux/Proton).
  - Persists equipped gear in `equipped_gear.json` with full **2-ring** support (`ring_1` and `ring_2`).
- **Collision-Free Positioning + `Alt` Peek-Through**: Clears the native PoE 2 tooltip across `16:9`, `21:9`, and `32:9` displays (`1920×1080` to `5120×1440`) at `100%–200%` DPI; holding `Alt` hides the overlay immediately.
- **Trade2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: Rate-limit governance (`X-Rate-Limit-*`, `Retry-After`, Cloudflare guard), `Corrupted`/`Fractured`/`Exceptional` guardrails, `poe2scout` + offline fallback, and Merchant Tab Divine/Exalted anti-scam alert.
- **PoE 2 1.0 Craft Oracle**: Fracturing Orb eligibility, Omen of Whittling target prediction, Sanctify vs. Vaal odds, Weapon Set I/II Spirit budget guard, and Pre-Craft value delta.
- **Accessibility & Controller**: **Okabe–Ito** colorblind palette + geometric rarity tags, live **EN-US / PT-BR (`F10`)** toggle, 12×12 / 24×24 Dump-Tab grid, and XInput Radial HUD (`LB+RB`).

## In-Game Hotkeys

| Key / Controller | Action |
| :--- | :--- |
| `Ctrl+C` | Analyze item under cursor via passive clipboard listener (Upgrade, Craftability, Whittling, Waystone BRICK) |
| `F2` / `Ctrl+D` | Live Trade2 price check at cursor (Anti-Price-Fixer + quick-sell range) |
| `Shift+F2` / `Ctrl+Alt+D` | Pin the live price card on screen |
| `Hold Alt` | Instant *peek-through* (hides overlay while `Alt` is held) |
| `F4` | Send `/exit` chat helper when PoE 2 is focused (1 keypress = 1 action) |
| `F5` | *Pin-to-Replace*: pin the last evaluated item to compare against the next `Ctrl+C` |
| `F6` / `LB+D-Pad Left` | Switch **Weapon Set I ↔ Weapon Set II** |
| `F7` | Toggle HUD and persistent Campaign / Atlas bar |
| `F8` | Equip last evaluated item (saved to `equipped_gear.json`, 2-ring aware) |
| `F9` | Open/focus native Command Deck (6 tabs: Home, Trade 2, Session, Regex, Acts 1–6, Setup) |
| `F10` | Live language switch (**EN-US ↔ PT-BR**) |
| `F11` | Copy active regex preset to clipboard (`<= 50` chars for Vendor/NPC; `<= 250` chars for PoE 2 0.5+/1.0+ Stash & Waystones) |
| `Alt+H` | Send `/hideout` chat helper when PoE 2 is focused (1 keypress = 1 action) |
| `LB+RB` / `LB+Y` | Open Controller Radial HUD / run Price Check |

## Security, SmartScreen & GGG ToS Posture

- **Built for GGG Terms of Use Compliance**: Zero memory reading, zero DLL injection, zero client file modification, zero `POESESSID` or OAuth tokens, and strict `1 manual keypress = 1 server action` behavior. (Grinding Gear Games does not officially pre-approve or endorse individual third-party tools.)
- **Windows SmartScreen on v1.0.1**: `v1.0.1` is currently unsigned while our free open-source certificate application with SignPath Foundation is pending approval, so Windows Defender SmartScreen may warn on first launch. Every official binary is built publicly on GitHub Actions with **SLSA Build Level 3** provenance, deterministic MSVC flags (`/Brepro`), `SHA256SUMS.txt`, and a CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`). SLSA attestation proves build origin and integrity; it does not by itself prove software is bug-free.
- **Verify or Build From Source**:
  ```powershell
  # Verify SLSA Build Level 3 provenance (GitHub CLI):
  gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
  # Or verify SHA-256 directly without GitHub CLI:
  Get-FileHash .\VaalSight.exe -Algorithm SHA256
  # Or compile offline from auditable 0-crate Rust source:
  cd vaalsight-rs && cargo build --release --locked
  ```
- **Code Signing Policy (Application Pending)**: *Once approved, free code signing will be provided by SignPath.io, certificate by SignPath Foundation.* Full security & privacy details in [`SECURITY.md`](SECURITY.md).

## Bugs, Ideas & Community

Found a bug or have a feature idea? Open a guided issue in [**Issues**](https://github.com/VaalSight/VaalSight/issues/new/choose), join [**GitHub Discussions**](https://github.com/VaalSight/VaalSight/discussions), or read [`CONTRIBUTING.md`](CONTRIBUTING.md). Report security vulnerabilities privately via [**Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) per [`SECURITY.md`](SECURITY.md).

## License

Distributed under **GNU GPL-3.0-or-later** — see [`LICENSE`](LICENSE) and [`SECURITY.md`](SECURITY.md).
