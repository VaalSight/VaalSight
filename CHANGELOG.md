# Changelog — VaalSight

## v1.0.0 (2026-12-30) — First Public Release
- **Core Overlay & PoE 2 1.0.1 Engine (`0% GPU/VRAM`, `0` crates externas, `949,5 KB`)**:
  - Renderização GDI+ AntiAlias 4 com texturas procedurais Dark Fantasy PoE 2, posicionamento sem colisão (`16:9` a `32:9`), `Alt` peek-through e zero roubo de foco (`WS_EX_NOACTIVATE`).
  - Barra persistente de guia de zona (`F7`) no centro-inferior com modo **Campanha (Atos 1–6 + recompensas permanentes)** e modo **Atlas/Endgame (Mapas, Mortes, Waystone e Personal Best Delta ao vivo)** via `Client.txt`.
  - Auto-detecção e hot-reload de `BuildPlanner/*.build` do PoE 2 1.0 (Windows + OneDrive, macOS e Linux/Proton), suporte completo a **2 anéis** (`ring_1` e `ring_2`) persistidos em `equipped_gear.json` e selo de craftabilidade (`⚒ CRAFT` / `🔒 CORRUPTED`) em campanha e endgame.
  - Suporte PoE 2 1.0.1 completo: `Exceptional`, `Sanctified`, `Double Corrupted`, `Mutated`, divisão `Parry` vs `Raise Shield` e alvo real do *Omen of Whittling*.
- **Command Deck Nativo (6 Abas) & Economia Trade2**:
  - Dropdowns Win32 reais na aba `HOME` + ícone oficial VaalSight; abas `INÍCIO`, `TRADE 2`, `SESSÃO`, `REGEX`, `ATOS 1–6` e `SETUP` validadas em `100%–200%` DPI com contraste WCAG AAA (`9.2:1–10.0:1`) e `0 px` clipping.
  - Trade2 ao vivo (`F2`/`Ctrl+D`) com anti-price-fixer, quick-sell, guarda anti-stale de clipboard (`GetClipboardSequenceNumber` + teto 16 KB), fallback `poe2scout` + estimador offline de raros e alerta anti-scam Divine/Exalted na Merchant Tab.
- **Multi-OS & Companion LAN**:
  - `backend_macos.rs`: janela nativa AppKit `NSPanel` + CoreText/CGImage CPU BGRA, `NSPasteboard` changeCount, Keychain e `curl -i` com extração de headers `X-Rate-Limit-*`/`Retry-After`.
  - `backend_linux.rs`: overlay X11 (`libX11.so.6` via `dlopen`) + detecção Hyprland/Sway/KDE/Gamescope, sanitizador Wine 11/Proton 2694490, `libsecret` e `curl -i` com rate-limit headers.
  - `companion.rs`: servidor LAN opt-in (`--companion --serve`) com QR Code puro em Rust e SSE (`/api/events`) para PS5, Xbox Series X|S, SteamOS Game Mode e GeForce NOW.
- **Segurança, QA Autônomo & Distribuição**:
  - Verificador **Ed25519 (RFC 8032)** + SHA-256 + anti-rollback/anti-freeze (`expires_unix_ts`), build reproduzível (`/Brepro`), workflow SLSA Level 3, manifests Scoop, WinGet, Homebrew Cask e Linux `.desktop`.
  - Suíte autônoma de QA pixel/contraste/DPI/ultrawide dentro de `#[cfg(test)]` (`186+` testes passando, `--self-test` e `--visual-test` 19/19 BMPs).
