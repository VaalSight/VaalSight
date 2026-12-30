<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a>
</p>

<p align="center">
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/release.svg" alt="Release v1.0.0" /></a>
  <a href="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml"><img src="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml/badge.svg" alt="Multi-OS CI" /></a>
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/size.svg" alt="Binary under 950 KB" /></a>
  <a href="vaalsight-rs/Cargo.toml"><img src="assets/badges/crates.svg" alt="0 External Crates" /></a>
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="GPL-3.0-or-later" /></a>
</p>

# VaalSight

**Native pure-Rust, 0% GPU/VRAM, 100% open-source (`GPL-3.0-or-later`) overlay and companion deck for Path of Exile 2 (1.0+) — `v1.0.0`.**  
Zero Electron · Zero WebView/Edge · Zero Overwolf · Zero `POESESSID` · Zero memory reading · Single portable binary **`< 950 KB`** (`949.5 KB`).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*

## Download & Installation (`v1.0.0`)

All official binaries, `SHA256SUMS.txt`, and the CycloneDX 1.5 SBOM are published automatically on the [**Releases**](https://github.com/VaalSight/VaalSight/releases/latest) page:

| Platform | Official Binary | How to Run |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | [**`VaalSight.exe`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight.exe) (`< 950 KB`) | Portable: run directly with PoE 2 in *Windowed Fullscreen*. Optional Start Menu / Desktop install with uninstaller: `VaalSight.exe --install` (remove with `--uninstall`). |
| **macOS 13+ (Apple Silicon)** | [**`VaalSight-macOS-arm64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-macOS-arm64) | Terminal: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (or `--companion --serve 0.0.0.0:47820`). |
| **Linux / Steam Deck (x64)** | [**`VaalSight-Linux-x64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-Linux-x64) | Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (or `--companion --serve 0.0.0.0:47820` in Game Mode). |
| **Verification & SBOM** | [**`SHA256SUMS.txt`**](https://github.com/VaalSight/VaalSight/releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/vaalsight-sbom.cdx.json) | Verify SHA-256 or run `gh attestation verify VaalSight.exe --repo VaalSight/VaalSight`. |

## Visual Preview

| Upgrade HUD + Craftability Seal | Waystone BRICK Alert |
| :---: | :---: |
| ![Upgrade HUD](assets/screenshots/hud_upgrade_craft.png) | ![Waystone Brick HUD](assets/screenshots/hud_waystone_brick.png) |

| Native Command Deck (`F9`) | Persistent Campaign / Atlas Zone Bar (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Atlas Zone Bar](assets/screenshots/zone_bar_atlas.png) |

## Technical Highlights

- **Procedural Dark Fantasy Engine (`0% GPU/VRAM`)**: 100% CPU-rendered (`UpdateLayeredWindow` + GDI+ AntiAlias 4 on Windows; AppKit `NSPanel` on macOS; X11/Wayland CPU BGRA on Linux) — zero FreeSync/G-Sync stutter and zero FPS drop.
- **Zero-Setup PoE 2 1.0+ Auto-Detection**:
  - Tails `Client.txt` automatically (class, level, zone, Act 1–6 resistance penalties, permanent campaign rewards, **Atlas/Endgame mode**, and **Personal Best (PB) Delta** per map).
  - Live hot-reload for PoE 2 1.0 `BuildPlanner/*.build` files across Windows (including OneDrive), macOS, and Linux/Proton.
  - Persistent gear tracking in `equipped_gear.json` with full **dual-ring** support (`ring_1` & `ring_2`).
- **Non-Colliding Placement + `Alt` Peek-Through**: Clears native PoE 2 item tooltips across `16:9`, `21:9`, and `32:9` displays (`1920×1080` to `5120×1440`) and `100%–200%` DPI; holding `Alt` hides the overlay instantly.
- **Trade 2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: Strict rate-limit header compliance (`X-Rate-Limit-*`, `Retry-After`, Cloudflare guard), `Corrupted`/`Fractured`/`Exceptional` craftability seals, `web.poecdn.com` / `api.poe2scout.com` / `poe.ninja` cascade + offline estimator, and Divine/Exalted Merchant Tab scam alerts.
- **Auditable Security & GGG ToS Compliance**: `0` external Rust crates (`[dependencies]` empty), bit-for-bit reproducible builds (`/Brepro`), pure-Rust **Ed25519 (RFC 8032)** + SHA-256 + anti-rollback verification, zero memory reading, zero DLL injection, and strict `1 keypress = 1 server action`.
- **Accessibility & Controller**: **Okabe–Ito** colorblind palette + geometric rarity tags, live **EN-US / PT-BR (`F10`)** toggle, 12×12 / 24×24 Dump-Tab grid, and XInput Radial HUD.

## OS Support Matrix

| Operating System | `v1.0.0` Status | How to Use |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Full Native Overlay + Command Deck** | Download `VaalSight.exe` or install via Scoop / WinGet |
| **macOS 13+ (Apple Silicon Metal)** | **AppKit `NSPanel` Overlay + Companion LAN** | Download `VaalSight-macOS-arm64` or run `--companion --serve` |
| **Linux / Steam Deck (Proton 2694490)** | **X11/Wayland CPU BGRA + Companion LAN** | Run `VaalSight-Linux-x64` in Desktop Mode or `--companion --serve` in Game Mode |
| **PS5 / Xbox Series X\|S / GeForce NOW** | **Read-Only Companion LAN** | Run `VaalSight --companion --serve 0.0.0.0:47820` on a PC/laptop on your LAN |

## In-Game Hotkeys

| Key / Controller | Action |
| :--- | :--- |
| `Ctrl+C` | Evaluate item under cursor (Upgrade delta, Craftability, Whittling, Waystone BRICK) |
| `F2` / `Ctrl+D` | Live Trade 2 price check (Anti-Price-Fixer & quick-sell) |
| `Shift+F2` | Pin price card on screen |
| `Hold Alt` | Instant *peek-through* (hides overlay while `Alt` is held) |
| `F5` | *Pin-to-Replace*: pin last item to compare directly against the next |
| `F6` / `LB+D-Pad Left` | Toggle **Weapon Set I ↔ Weapon Set II** |
| `F7` | Toggle HUD and persistent Campaign / Atlas Zone Guide Bar |
| `F8` | Equip last copied item (persisted in `equipped_gear.json`, dual-ring support) |
| `F9` | Toggle native Command Deck (6 tabs: Home, Trade 2, Session, Regex, Acts 1–6, Setup) |
| `F10` | Live language switch (**EN-US ↔ PT-BR**) |
| `F11` | Copy next safe 50-char Waystone/Vendor Regex to clipboard |
| `LB+RB` / `LB+Y` | Open controller Radial HUD / trigger Price Check |

## Build From Source & Autonomous QA (Pure Rust, 0 Crates)

```bash
cd vaalsight-rs
cargo test --locked
RUSTFLAGS="-D warnings -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/PDBALTPATH:VaalSight.pdb" cargo build --release --locked
```

## Code Signing, Provenance & Supply-Chain Trust
- **SLSA Build Level 3 & SBOM**: Every official release ships with `SHA256SUMS.txt`, CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`), and `actions/attest-build-provenance@v4` attestations verifiable via `gh attestation verify VaalSight.exe --repo VaalSight/VaalSight`.
- **Code Signing Policy**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.* See the full policy and privacy statement in [`SECURITY.md`](SECURITY.md).

## Bugs, Feedback & Contributing
Found a bug or want to suggest an improvement? Open a guided [**Bug Report or Feature Request**](https://github.com/VaalSight/VaalSight/issues/new/choose) on GitHub Issues, join [**GitHub Discussions**](https://github.com/VaalSight/VaalSight/discussions) for OS/build feedback, or check [`CONTRIBUTING.md`](CONTRIBUTING.md) and our `good first issue` tickets. For security vulnerabilities, use [**Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) as described in [`SECURITY.md`](SECURITY.md).

## License
Distributed under **GNU GPL-3.0-or-later** — see [`LICENSE`](LICENSE) and [`SECURITY.md`](SECURITY.md).
