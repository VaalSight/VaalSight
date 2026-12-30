<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

# VaalSight

**Overlay nativo em Rust puro, 0% GPU/VRAM e 100% open-source (GPL-3.0-or-later) para Path of Exile 2 (1.0+) — v1.0.0.**  
Zero Electron · Zero WebView/Edge · Zero Overwolf · Zero `POESESSID` · Zero leitura de memória · Binário portátil único **`< 950 KB`** (`949,5 KB`).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*  
> *Este produto não é afiliado nem endossado pela Grinding Gear Games de nenhuma forma.*

## Download & Instalação (`v1.0.0`)

Todos os binários oficiais, hashes `SHA256SUMS.txt` e o SBOM CycloneDX são publicados automaticamente na aba [**Releases**](../../releases/latest):

| Plataforma | Arquivo Oficial | Como usar |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | [**`VaalSight.exe`**](../../releases/latest/download/VaalSight.exe) (`< 950 KB`) | Portátil: basta abrir com PoE 2 em *Windowed Fullscreen*. Para instalar no Menu Iniciar/Área de Trabalho com desinstalador: `VaalSight.exe --install` (remove com `--uninstall`). |
| **macOS 13+ (Apple Silicon)** | [**`VaalSight-macOS-arm64`**](../../releases/latest/download/VaalSight-macOS-arm64) | No Terminal: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (ou `--companion --serve 0.0.0.0:47820`). |
| **Linux / Steam Deck (x64)** | [**`VaalSight-Linux-x64`**](../../releases/latest/download/VaalSight-Linux-x64) | No Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (ou `--companion --serve 0.0.0.0:47820` no Game Mode). |
| **Verificação & SBOM** | [**`SHA256SUMS.txt`**](../../releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](../../releases/latest/download/vaalsight-sbom.cdx.json) | Confira o SHA-256 ou rode `gh attestation verify VaalSight.exe --repo VaalSight/VaalSight`. |

## Preview Visual

| HUD de Upgrade + Craftabilidade | Alerta de Waystone BRICK |
| :---: | :---: |
| ![HUD Upgrade](assets/screenshots/hud_upgrade_craft.png) | ![HUD Waystone Brick](assets/screenshots/hud_waystone_brick.png) |

| Command Deck Nativo (`F9`) | Barra Persistente Campanha / Atlas (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Barra Atlas](assets/screenshots/zone_bar_atlas.png) |

## Destaques Técnicos

- **Motor Procedural Dark Fantasy PoE 2 (`0% GPU/VRAM`)**: renderização 100% em CPU (`UpdateLayeredWindow` + GDI+ AntiAlias 4 no Windows; AppKit `NSPanel`/CoreText no macOS; X11/Wayland CPU BGRA no Linux) — imune a stutter de FreeSync/G-Sync e sem queda de FPS.
- **Zero-Setup & Auto-Detecção PoE 2 1.0**:
  - Lê `Client.txt` automaticamente (classe, nível, área, penalidade de resistência, guia de Atos 1–6, recompensas permanentes, modo **Atlas/Endgame** e **Personal Best Delta** por mapa).
  - Hot-reload automático de `BuildPlanner/*.build` do PoE 2 1.0 (Windows + OneDrive, macOS e Linux/Proton).
  - Persistência de equipamento real em `equipped_gear.json` com suporte completo a **2 anéis** (`ring_1` e `ring_2`).
- **Posicionamento Sem Colisão + `Alt` Peek-Through**: limpa o tooltip nativo do PoE 2 em monitores `16:9`, `21:9` e `32:9` (`1920×1080` até `5120×1440`) e `100%–200%` DPI; segurar `Alt` oculta instantaneamente o overlay.
- **Economia Trade2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: governança de rate-limit (`X-Rate-Limit-*`, `Retry-After`, guarda Cloudflare), guardrails `Corrupted`/`Fractured`/`Exceptional`, fallback `poe2scout` + estimador offline e alerta Divine/Exalted na Merchant Tab.
- **Segurança Auditável**: `0` crates externas (`Cargo.toml` vazio), build reproduzível (`/Brepro`), verificador **Ed25519 (RFC 8032)** + SHA-256 + anti-rollback/anti-freeze e `100%` conformidade ToS GGG.
- **Acessibilidade & Controle**: modo daltônico **Okabe–Ito** + tags geométricas, bilíngue ao vivo **PT-BR / EN-US (`F10`)**, grade Dump-Tab 12×12 / 24×24 e HUD Radial XInput.

## Suporte por Sistema Operacional

| Sistema | Status em `v1.0.0` | Como rodar |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Overlay Nativo Completo + Command Deck** | Baixe `VaalSight.exe` ou instale via Scoop / WinGet |
| **macOS 13+ (Apple Silicon Metal)** | **Overlay AppKit/CoreText + Companion LAN** | Compile nativamente (`cargo build --release`) ou use `--companion --serve` |
| **Linux / Steam Deck (Proton 2694490)** | **Overlay X11 CPU BGRA + Companion LAN** | Compile nativamente no Desktop Mode ou use `--companion --serve` no Game Mode |
| **PS5 / Xbox Series X\|S / GeForce NOW** | **Companion LAN Somente Leitura** | Execute `VaalSight --companion --serve 0.0.0.0:47820` em um PC/notebook na rede |

## Atalhos no Jogo

| Tecla / Controle | Ação |
| :--- | :--- |
| `Ctrl+C` | Analisa o item sob o cursor (Upgrade, Craftabilidade, Whittling, Waystone BRICK) |
| `F2` / `Ctrl+D` | Consulta preço ao vivo no Trade2 (com Anti-Price-Fixer e quick-sell) |
| `Shift+F2` | Fixa (Pin) o card de preço na tela |
| `Segurar Alt` | *Peek-through* instantâneo (esconde o overlay enquanto `Alt` está pressionado) |
| `F5` | *Pin-to-Replace*: fixa o último item para comparar diretamente com o próximo |
| `F6` / `LB+D-Pad Esq.` | Alterna **Weapon Set I ↔ Weapon Set II** |
| `F7` | Mostra/oculta o HUD e a barra persistente de Campanha / Atlas |
| `F8` | Equipa o último item copiado (salvo em `equipped_gear.json`, com suporte a 2 anéis) |
| `F9` | Abre/fecha o Command Deck nativo (6 abas: Início, Trade 2, Sessão, Regex, Atos 1–6, Setup) |
| `F10` | Alterna o idioma ao vivo (**PT-BR ↔ EN-US**) |
| `F11` | Copia o próximo Regex seguro (50 caracteres) para o clipboard |
| `LB+RB` / `LB+Y` | Abre o HUD Radial de controle / executa Price Check |

## Compilação Local & QA Autônomo (Rust puro, 0 crates)

```bash
cd vaalsight-rs
cargo test --locked
RUSTFLAGS="-D warnings -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/PDBALTPATH:VaalSight.pdb" cargo build --release --locked
```

## Assinatura de Confiança & Proveniência
- **SLSA Build Level 3 & SBOM**: todo release oficial gera `SHA256SUMS.txt`, SBOM CycloneDX 1.5 (`vaalsight-sbom.cdx.json`) e atestados `actions/attest-build-provenance@v4` verificáveis com `gh attestation verify VaalSight.exe`.
- **Code Signing Policy**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.* Consulte a política completa e privacidade em [`SECURITY.md`](SECURITY.md).

## Bugs & Sugestões (GitHub Issues)
Encontrou um bug no overlay, parser ou suporte multi-OS, ou quer sugerir uma melhoria? Abra uma issue usando os formulários guiados (**Bug Report** ou **Feature Request**) na aba **Issues** deste repositório. Para questões de segurança, use **Security Advisories** conforme [`SECURITY.md`](SECURITY.md).

## Licença
Distribuído sob **GNU GPL-3.0-or-later** — consulte [`LICENSE`](LICENSE) e [`SECURITY.md`](SECURITY.md).
