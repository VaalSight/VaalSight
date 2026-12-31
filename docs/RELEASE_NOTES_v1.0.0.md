# VaalSight v1.0.0 — 0% GPU/VRAM Native Rust Overlay for Path of Exile 2

**No Electron. No Overwolf. No `POESESSID`. No memory reading. One `< 950 KB` portable binary.**

VaalSight v1.0.0 is the first stable release of a pure-Rust (`0` external crates), CPU-rasterized overlay and Command Deck built specifically for **Path of Exile 2 (1.0+)** on **Windows, Linux / Steam Deck, and macOS**.

## Highlights

- **0% GPU / 0 MB VRAM**: Native CPU-rendered layered windows (`UpdateLayeredWindow` + GDI+ on Windows, AppKit `NSPanel` on macOS, X11/Wayland on Linux). Zero DirectX hooks and zero FreeSync/G-Sync stutter.
- **Live Trade2 Price Check (`Ctrl+D` / `F2`)**: Stale price-fixer filtering, GGG rate-limit governance, `poe.ninja` / `poe2scout` fallback, and Merchant Tab Divine/Exalted anti-scam alerts.
- **Waystone BRICK Radar & Regex (`Ctrl+C` / `F11`)**: Build-aware lethal mod alerts and 1-click 50/250-char stash search regex presets.
- **PoE 2 1.0 Craft Oracle**: Fracturing Orb eligibility, Omen of Whittling target prediction, Sanctify vs. Vaal odds, Weapon Set I/II Spirit budget guard, and Pre-Craft delta simulation.
- **Statlas Zero-OCR & Campaign/Atlas Bar (`F7`)**: Automatic `Client.txt` tailing for Act 1–6 permanent reward tracking, Atlas Personal Best deltas, and local net Div/hr session stats.
- **Controller & Accessibility**: XInput radial HUD (`LB+RB`), Okabe–Ito colorblind mode + geometric tags, live EN/PT-BR toggle (`F10`), and instant `Alt` peek-through.

## Downloads & Verification

| Platform | Binary |
| :--- | :--- |
| **Windows 10 / 11 (x64)** | `VaalSight.exe` (`< 950 KB`, portable — or run `VaalSight.exe --install`) |
| **Linux / Steam Deck (x64)** | `VaalSight-Linux-x64` (`chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64`) |
| **macOS 13+ (Apple Silicon)** | `VaalSight-macOS-arm64` (`chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64`) |

Every binary is built publicly on GitHub Actions with **SLSA Build Level 3** provenance, reproducible builds (`/Brepro`), `SHA256SUMS.txt`, and a CycloneDX 1.5 SBOM (`vaalsight-sbom.cdx.json`):

```powershell
gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight
```

> *Note on Windows SmartScreen*: Because v1.0.0 is a brand-new open-source release while our free SignPath Foundation code-signing certificate is being finalized, Windows Defender SmartScreen may prompt on first run. You can verify the SLSA L3 attestation above or compile from the 0-crate Rust source in ~15 seconds (`cd vaalsight-rs && cargo build --release`).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*
