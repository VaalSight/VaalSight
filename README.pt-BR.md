<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="https://vaalsight.github.io/VaalSight/">🌐 Landing Page</a>
</p>

<p align="center">
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/release.svg" alt="Release v1.0.0" /></a>
  <a href="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml"><img src="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml/badge.svg" alt="Multi-OS CI" /></a>
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/size.svg" alt="Binário abaixo de 950 KB" /></a>
  <a href="vaalsight-rs/Cargo.toml"><img src="assets/badges/crates.svg" alt="0 Crates Externas" /></a>
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="GPL-3.0-or-later" /></a>
</p>

# VaalSight

**Overlay nativo em Rust puro, 0% GPU/VRAM e 100% open-source (GPL-3.0-or-later) para Path of Exile 2 (1.0+) — `v1.0.0`.**  
Zero Electron · Zero Chromium/WebView2 · Zero Overwolf · Zero `POESESSID` · Zero leitura de memória · Binário portátil único **`< 950 KB`**.

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*  
> *Este produto não é afiliado nem endossado pela Grinding Gear Games de nenhuma forma.*

## Download & Início Rápido (`v1.0.0`)

Todos os binários oficiais, hashes `SHA256SUMS.txt` e o SBOM CycloneDX são publicados automaticamente em [**Releases**](https://github.com/VaalSight/VaalSight/releases/latest):

| Plataforma | Arquivo Oficial | Como usar |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | [**`VaalSight.exe`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight.exe) (`< 950 KB`) | Portátil: basta abrir com o PoE 2 em *Windowed Fullscreen*. Para instalar no Menu Iniciar/Área de Trabalho com desinstalador: `VaalSight.exe --install` (remove com `--uninstall`). |
| **macOS 13+ (Apple Silicon)** | [**`VaalSight-macOS-arm64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-macOS-arm64) | No Terminal: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (ou modo companion local: `--companion --serve 127.0.0.1:47820`). |
| **Linux / Steam Deck (x64)** | [**`VaalSight-Linux-x64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-Linux-x64) | No Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (ou companion local no Game Mode: `--companion --serve 127.0.0.1:47820`). |
| **Verificação & SBOM** | [**`SHA256SUMS.txt`**](https://github.com/VaalSight/VaalSight/releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/vaalsight-sbom.cdx.json) | Confira o SHA-256 ou rode `gh attestation verify <binário> --repo VaalSight/VaalSight`. |

## Por que o VaalSight? (Comparativo Honesto)

| Métrica | VaalSight v1.0.0 | Overlays Electron comuns | Overlays baseados em Overwolf |
| :--- | :--- | :--- | :--- |
| **Tamanho do Download** | **`< 950 KB`** (1 binário portátil) | 120–250 MB | 300+ MB + runtime Overwolf |
| **Uso de GPU / VRAM** | **`0%` GPU · `0 MB` VRAM** | Processo GPU Chromium (100–400 MB) | Hook de GPU + renderizador de anúncios |
| **Dependências Externas** | **`0` crates** (Rust `std` puro) | 1.000+ pacotes npm | SDK proprietário fechado |
| **FreeSync / G-Sync (VRR)** | **Zero stutter** (janela layered em CPU) | Flicker ocasional de VRR | Conflitos frequentes de hook / VRR |
| **Anúncios / Telemetria / Login** | **Zero** (sem `POESESSID`, sem anúncios) | Geralmente nenhum | Anúncios + telemetria |

## Preview Visual

| HUD de Upgrade + Craftabilidade | Alerta de Waystone BRICK |
| :---: | :---: |
| ![HUD Upgrade](assets/screenshots/hud_upgrade_craft.png) | ![HUD Waystone Brick](assets/screenshots/hud_waystone_brick.png) |

| Command Deck Nativo (`F9`) | Barra Persistente Campanha / Atlas (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Barra Atlas](assets/screenshots/zone_bar_atlas.png) |

## Destaques Técnicos

- **Motor Procedural Dark Fantasy PoE 2 (`0% GPU/VRAM`)**: renderização 100% em CPU (`UpdateLayeredWindow` + GDI+ AntiAlias 4 no Windows; AppKit `NSPanel` no macOS; X11/Wayland CPU BGRA no Linux) — imune a stutter de FreeSync/G-Sync e sem queda de FPS.
- **Zero-Setup & Auto-Detecção PoE 2 1.0**:
  - Lê `Client.txt` automaticamente (classe, nível, área, penalidade de resistência, guia de Atos 1–6, recompensas permanentes, modo **Atlas/Endgame** e **Personal Best Delta** por mapa).
  - Hot-reload automático de `BuildPlanner/*.build` do PoE 2 1.0 (Windows + OneDrive, macOS e Linux/Proton).
  - Persistência de equipamento real em `equipped_gear.json` com suporte completo a **2 anéis** (`ring_1` e `ring_2`).
- **Posicionamento Sem Colisão + `Alt` Peek-Through**: limpa o tooltip nativo do PoE 2 em monitores `16:9`, `21:9` e `32:9` (`1920×1080` até `5120×1440`) e `100%–200%` DPI; segurar `Alt` oculta instantaneamente o overlay.
- **Economia Trade2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: governança de rate-limit (`X-Rate-Limit-*`, `Retry-After`, guarda Cloudflare), guardrails `Corrupted`/`Fractured`/`Exceptional`, fallback `poe2scout` + estimador offline e alerta Divine/Exalted na Merchant Tab.
- **Oráculo de Craft PoE 2 1.0**: elegibilidade de Fracturing Orb, previsão de alvo do Omen of Whittling, odds de Sanctify vs. Vaal, trava de Spirit para Weapon Set I/II e simulação Pre-Craft.
- **Acessibilidade & Controle**: modo daltônico **Okabe–Ito** + tags geométricas, bilíngue ao vivo **PT-BR / EN-US (`F10`)**, grade Dump-Tab 12×12 / 24×24 e HUD Radial XInput (`LB+RB`).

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
| `F11` | Copia o próximo Regex seguro (50/250 caracteres) para o clipboard |
| `LB+RB` / `LB+Y` | Abre o HUD Radial de controle / executa Price Check |

## Segurança, SmartScreen & Conformidade ToS GGG

- **100% Conformidade ToS GGG**: zero leitura de memória, zero injeção de DLL, zero automação/macros (estritamente 1 tecla = 1 ação) e zero `POESESSID`.
- **Por que o Windows SmartScreen pode aparecer na v1.0.0**: o VaalSight v1.0.0 é um lançamento open-source novo enquanto o certificado gratuito via SignPath Foundation é finalizado. Todo binário oficial é compilado de forma aberta no GitHub Actions com proveniência **SLSA Build Level 3**, build reproduzível (`/Brepro`), `SHA256SUMS.txt` e SBOM CycloneDX 1.5 (`vaalsight-sbom.cdx.json`).
- **Verifique ou compile você mesmo em ~15s**:
  ```powershell
  gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
  gh attestation verify VaalSight-Linux-x64 --repo VaalSight/VaalSight
  gh attestation verify VaalSight-macOS-arm64 --repo VaalSight/VaalSight
  # Ou compile direto do código Rust com 0 crates externas:
  cd vaalsight-rs && cargo build --release
  ```
- **Code Signing Policy**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.* Consulte a política completa e privacidade em [`SECURITY.md`](SECURITY.md).

## Bugs, Sugestões & Comunidade

Encontrou um bug ou quer sugerir uma melhoria? Abra uma issue guiada em [**Issues**](https://github.com/VaalSight/VaalSight/issues/new/choose) ou participe de [**GitHub Discussions**](https://github.com/VaalSight/VaalSight/discussions). Para questões de segurança, use [**Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) conforme [`SECURITY.md`](SECURITY.md).

## Licença

Distribuído sob **GNU GPL-3.0-or-later** — consulte [`LICENSE`](LICENSE) e [`SECURITY.md`](SECURITY.md).
