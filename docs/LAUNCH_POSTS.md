# VaalSight v1.0.0 — Ready-to-Post Launch Announcements

## 1. Reddit (`r/PathOfExile2`) & Official PoE 2 Forum (English)

**Title:**
`I built VaalSight v1.0.0 — a < 950 KB, 0% GPU/VRAM, zero-dependency pure-Rust overlay for Path of Exile 2 (100% open-source & GGG ToS compliant)`

**Body:**
Hey Exiles,

I just released **VaalSight v1.0.0**, a lightweight, native Rust overlay and companion deck for **Path of Exile 2 (1.0+)** built from scratch with **zero external crates**, **zero Electron/WebView/Overwolf**, and **0% GPU/VRAM overhead**.

**Why I built it:**
- **Zero FPS drop / zero G-Sync & FreeSync stutter**: renders 100% on CPU (`UpdateLayeredWindow` + GDI+ on Windows, AppKit `NSPanel` on macOS Apple Silicon, X11/Wayland CPU BGRA on Linux).
- **Single portable `< 950 KB` binary (`949.5 KB`)**: no installer required (optional `--install` / `--uninstall`), no `POESESSID` required.
- **100% GGG ToS compliant & auditable**: zero memory reading, zero DLL injection, `1 keypress = 1 server action`, `GPL-3.0-or-later`, reproducible builds (`/Brepro`), SLSA Level 3 provenance, and CycloneDX SBOM.

**What it does in-game:**
- **`Ctrl+C` Instant Item Card**: upgrade delta against your equipped gear (persisted in `equipped_gear.json` with dual-ring support), craftability/corrupted seal, native in-game mod order, and Waystone BRICK alerts.
- **`F2` / `Ctrl+D` Live Trade 2 Price Check**: anti-price-fixer guardrails, `web.poecdn.com` / `poe2scout` / `poe.ninja` cascade + offline estimator, and Divine/Exalted Merchant Tab scam alerts.
- **`F7` Persistent Campaign & Atlas Bar**: auto-tails `Client.txt` for Acts 1–6 resistance penalties, permanent rewards, Atlas mode, and Personal Best (PB) map split deltas.
- **Zero-setup `BuildPlanner/*.build` hot-reload**, non-colliding ultrawide (`16:9` / `21:9` / `32:9`) placement, **`Alt` peek-through**, **`F9` 6-tab Command Deck**, Okabe–Ito colorblind mode, live **EN / PT-BR (`F10`)**, and XInput controller Radial HUD.

**Looking for testers & contributors!**
- GitHub Repository & Downloads (Windows, macOS ARM64, Linux/Steam Deck): search `VaalSight/VaalSight` on GitHub (add your full repo link here when posting)
- Especially looking for feedback on **macOS (Apple Silicon Metal)**, **Linux / Steam Deck (Proton)**, **ultrawide / high-DPI** setups, and **additional language translations** (check our `good first issue` tickets on GitHub!).

*(This product isn't affiliated with or endorsed by Grinding Gear Games in any way.)*

## 2. Comunidades BR / Discord (Português)

Fala pessoal! Acabei de lançar o **VaalSight v1.0.0**, um overlay nativo em Rust puro para **Path of Exile 2 (1.0+)** feito do zero com **`0%` de uso de GPU/VRAM**, **`< 950 KB`** (sem Electron, sem Overwolf, sem `POESESSID`) e **`100%` dentro dos Termos de Uso da GGG**.

- `Ctrl+C`: avalia upgrade comparando com seu equipamento real (inclusive os 2 anéis), selo de craftabilidade e alerta de Waystone BRICK.
- `F2` / `Ctrl+D`: consulta Trade 2 ao vivo com anti-price-fixer e alerta de golpe Divine/Exalted.
- `F7`: barra persistente de Campanha (Atos 1–6) e Atlas com Personal Best por mapa via `Client.txt`.
- `Alt`: esconde instantaneamente enquanto segura · `F9`: Command Deck nativo · `F10`: alterna PT-BR / EN ao vivo.

Quem quiser testar no **Windows**, **macOS** ou **Linux / Steam Deck** e mandar feedback ou sugestões de melhoria, está tudo aberto no GitHub em **`VaalSight/VaalSight`** (aba **Releases** e **Issues**)!
