# VaalSight v1.0.0 — Pure-Rust, 0% GPU/VRAM Overlay for Path of Exile 2

**Price-check drops, spot build upgrades, and catch lethal Waystones in Path of Exile 2 (1.0+) with zero FPS loss.**  
No Electron · No Overwolf · No `POESESSID` · No memory reading · `949.5 KB` Windows (`661.3 KB` Linux, `574.3 KB` macOS arm64).

VaalSight v1.0.0 is the first public release of a zero-dependency Rust (`0` external crates), CPU-rasterized overlay and Command Deck built for **Path of Exile 2 (1.0+)**.

## Highlights

- **0% Idle GPU / 0 MB VRAM**: Native CPU-rendered layered windows (`UpdateLayeredWindow` + GDI+ on Windows, X11/Wayland CPU BGRA on Linux, AppKit `NSPanel` preview on macOS). No DirectX hooks and no FreeSync/G-Sync hook stutter.
- **Live Trade2 Price Check (`F2` / `Ctrl+D`, pin with `Shift+F2` / `Ctrl+Alt+D`)**: Anti-price-fixer filtering, GGG rate-limit governance (`X-Rate-Limit-*`, `Retry-After`), `poe.ninja` / `poe2scout` fallback, and Merchant Tab Divine/Exalted anti-scam alerts.
- **Waystone BRICK Radar & Regex (`Ctrl+C` / `F11`)**: Build-aware lethal mod alerts and 1-click regex presets (`<= 50` chars for Vendor/NPC search; `<= 250` chars for PoE 2 0.5+/1.0+ Stash & Waystones).
- **PoE 2 1.0 Craft Oracle**: Fracturing Orb eligibility, Omen of Whittling target prediction, Sanctify vs. Vaal odds, Weapon Set I/II Spirit budget guard, and Pre-Craft delta simulation.
- **Campaign / Atlas Bar (`F7`) & Command Deck (`F9`)**: Automatic read-only `Client.txt` tailing for Act 1–6 permanent reward tracking, Atlas Personal Best deltas, and local net Div/hr session stats.
- **Controller & Accessibility**: XInput radial HUD (`LB+RB`), Okabe–Ito colorblind mode + geometric tags, live EN/PT-BR toggle (`F10`), and instant `Alt` peek-through.

## Downloads & Platform Status

| Platform | Status | Asset | Size | Quick Start |
| :--- | :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Stable** | `VaalSight.exe` | `949.5 KB` (`972,288 B`) | Portable — or run `VaalSight.exe --install` (`--uninstall` removes it) |
| **Linux / Steam Deck (x64)** | **Beta** | `VaalSight-Linux-x64` | `661.3 KB` (`677,160 B`) | `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` |
| **macOS 13+ (Apple Silicon)** | **Preview** | `VaalSight-macOS-arm64` | `574.3 KB` (`588,080 B`) | `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (cross-compiled `aarch64-apple-darwin` on `macos-26-intel`; native overlay rendering in progress) |
| **Verification & Data** | — | `SHA256SUMS.txt` · `vaalsight-sbom.cdx.json` · `repoe2-data.json` · `repoe2-data.json.sha256` | `12.9 KB` total | SHA-256 checksums, CycloneDX 1.5 SBOM, and signed RePoE2 data pack |

**Install via Scoop (Windows):**

```powershell
scoop bucket add vaalsight https://github.com/VaalSight/VaalSight
scoop install vaalsight/vaalsight
```

## Known Limitations

- **Display mode**: In-game overlays require Path of Exile 2 in *Windowed Fullscreen* or *Windowed* mode (not exclusive *Fullscreen*).
- **macOS arm64**: Ships as a **Preview** build — `NSPanel` window lifecycle, clipboard, Keychain, and `--companion --serve 127.0.0.1:47820` work, while native overlay rendering is still in progress.

## Verification (SLSA Build Level 3 & SHA-256)

Every official binary is built publicly on GitHub Actions with **SLSA Build Level 3** provenance, deterministic MSVC flags (`/Brepro /OPT:REF /OPT:ICF /DEBUG:NONE /EMITVOLATILEMETADATA:NO`), `SHA256SUMS.txt`, and a CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`):

```powershell
# Verify SLSA Build Level 3 provenance (GitHub CLI):
gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight
# Or verify SHA-256 directly on Windows / Linux:
Get-FileHash .\VaalSight.exe -Algorithm SHA256
```

> *Note on Windows SmartScreen*: `v1.0.0` is currently unsigned while our free SignPath Foundation code-signing application is pending approval, so Windows Defender SmartScreen may prompt on first launch. Verify the SHA-256 hash and SLSA L3 attestation above (attestation proves build origin and integrity, not absence of bugs), or compile from the 0-crate Rust source (`cd vaalsight-rs && cargo build --release --locked`).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*
