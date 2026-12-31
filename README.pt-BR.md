<p align="center">
  <img src="assets/vaalsight.png" width="128" alt="VaalSight" />
</p>

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="https://vaalsight.github.io/VaalSight/">🌐 Site oficial</a>
</p>

<p align="center">
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/release.svg" alt="Release v1.0.1" /></a>
  <a href="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml"><img src="https://github.com/VaalSight/VaalSight/actions/workflows/ci.yml/badge.svg" alt="Multi-OS CI" /></a>
  <a href="https://github.com/VaalSight/VaalSight/releases/latest"><img src="assets/badges/size.svg" alt="Binário abaixo de 950 KB" /></a>
  <a href="vaalsight-rs/Cargo.toml"><img src="assets/badges/crates.svg" alt="0 Crates Externas" /></a>
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="GPL-3.0-or-later" /></a>
</p>

# VaalSight

**Consulte preços no Trade 2, identifique upgrades da build, bloqueie Waystones letais e acompanhe Campanha e Atlas no Path of Exile 2 (1.0+) — sem perder 1 FPS.**  
Feito em Rust puro (`0` dependências externas, `0%` GPU/VRAM em espera, `GPL-3.0-or-later`). Sem Electron · Sem Overwolf · Sem `POESESSID` · Sem leitura de memória · Binário portátil de `933,5 KB` no Windows (`667,4 KB` no Linux, `574,3 KB` no macOS arm64, limite estrito `< 950 KB` no CI).

> *This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*  
> *Este produto não é afiliado nem endossado pela Grinding Gear Games de nenhuma forma.*

## Download e início rápido (`v1.0.1`)

Baixe binários oficiais **apenas** em [**GitHub Releases**](https://github.com/VaalSight/VaalSight/releases/latest) (toda release inclui `SHA256SUMS.txt`, SBOM CycloneDX 1.5 e proveniência SLSA Build Level 3):

| Plataforma | Status | Arquivo oficial | Como usar |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **Estável** | [**`VaalSight.exe`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight.exe) (`933,5 KB`) | Portátil: abra com o PoE 2 em *Windowed Fullscreen*. Para instalar no Menu Iniciar/Área de Trabalho com desinstalador: `VaalSight.exe --install` (`--uninstall` remove). |
| **Linux / Steam Deck (x64)** | **Beta** | [**`VaalSight-Linux-x64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-Linux-x64) (`667,4 KB`) | No Desktop Mode: `chmod +x VaalSight-Linux-x64 && ./VaalSight-Linux-x64` (ou modo companion local no Game Mode: `--companion --serve 127.0.0.1:47820`). |
| **macOS 13+ (Apple Silicon)** | **Preview** | [**`VaalSight-macOS-arm64`**](https://github.com/VaalSight/VaalSight/releases/latest/download/VaalSight-macOS-arm64) (`574,3 KB`) | Janela AppKit `NSPanel` e modo companion local prontos; renderização nativa do overlay em desenvolvimento. Rode: `chmod +x VaalSight-macOS-arm64 && ./VaalSight-macOS-arm64` (ou `--companion --serve 127.0.0.1:47820`). |
| **Verificação, SBOM e Dados** | — | [**`SHA256SUMS.txt`**](https://github.com/VaalSight/VaalSight/releases/latest/download/SHA256SUMS.txt) · [**`vaalsight-sbom.cdx.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/vaalsight-sbom.cdx.json) · [**`repoe2-data.json`**](https://github.com/VaalSight/VaalSight/releases/latest/download/repoe2-data.json) ([`.sha256`](https://github.com/VaalSight/VaalSight/releases/latest/download/repoe2-data.json.sha256)) | Confira o SHA-256 e a proveniência SLSA Build Level 3: `gh attestation verify <binário> --repo VaalSight/VaalSight`. |

**Instalar via Scoop (Windows):**

```powershell
scoop bucket add vaalsight https://github.com/VaalSight/VaalSight
scoop install vaalsight/vaalsight
```

## Por que o VaalSight? (Comparativo honesto)

| Métrica | VaalSight v1.0.1 | Overlays Electron comuns | Overlays baseados em Overwolf |
| :--- | :--- | :--- | :--- |
| **Tamanho do binário** | **`933,5 KB`** Win · **`667,4 KB`** Linux · **`574,3 KB`** macOS | 120–250 MB | 300+ MB + runtime Overwolf |
| **Uso de GPU / VRAM em espera** | **`0%` GPU · `0 MB` VRAM** (render em CPU) | Processo GPU Chromium (100–400 MB) | Hook de GPU + renderizador de anúncios |
| **Dependências externas** | **`0` crates** (Rust `std` puro) | Centenas de pacotes npm | SDK proprietário fechado |
| **FreeSync / G-Sync (VRR)** | **Sem hook de GPU** (janela layered em CPU) | Flicker ocasional de VRR | Conflitos frequentes de hook / VRR |
| **Anúncios / Telemetria / Login** | **Zero** (`GPL-3.0-or-later`, sem `POESESSID`) | Geralmente nenhum | Anúncios + telemetria |

**Quando não usar o VaalSight:** se você procura guias em vídeo embutidos, loja de plugins, suporte a *Fullscreen* exclusivo (overlays no Windows exigem *Windowed Fullscreen* ou *Windowed*) ou um overlay gráfico completo no macOS hoje (a renderização nativa do overlay no macOS ainda está em *Preview*), outra ferramenta pode atender melhor.

## Preview visual

| HUD de Upgrade + Craftabilidade | Alerta de Waystone BRICK |
| :---: | :---: |
| ![HUD Upgrade](assets/screenshots/hud_upgrade_craft.png) | ![HUD Waystone Brick](assets/screenshots/hud_waystone_brick.png) |

| Command Deck Nativo (`F9`) | Barra Persistente Campanha / Atlas (`F7`) |
| :---: | :---: |
| ![Command Deck](assets/screenshots/deck_home.png) | ![Barra Atlas](assets/screenshots/zone_bar_atlas.png) |

## Recursos principais

- **Overlay PoE 2 renderizado em CPU (`0%` GPU/VRAM em espera)**: `UpdateLayeredWindow` + GDI+ AntiAlias 4 no Windows, X11/Wayland CPU BGRA no Linux e AppKit `NSPanel` (Preview) no macOS — sem hooks DirectX nem runtime Chromium.
- **Auto-detecção PoE 2 1.0 sem configuração manual**:
  - Acompanha o `Client.txt` local em modo somente leitura (classe, nível, área, penalidade de resistência, guia de Atos 1–6, recompensas permanentes, modo **Atlas/Endgame** e **Personal Best Delta** por mapa).
  - Hot-reload automático de `BuildPlanner/*.build` do PoE 2 1.0 (Windows + OneDrive, macOS e Linux/Proton).
  - Persistência de equipamento real em `equipped_gear.json` com suporte completo a **2 anéis** (`ring_1` e `ring_2`).
- **Posicionamento sem colisão + `Alt` Peek-Through**: evita sobrepor o tooltip nativo do PoE 2 em monitores `16:9`, `21:9` e `32:9` (`1920×1080` até `5120×1440`) de `100%` a `200%` DPI; segurar `Alt` oculta instantaneamente o overlay.
- **Economia Trade2 + `poe.ninja` + Anti-Price-Fixer + Anti-Scam**: governança de rate-limit (`X-Rate-Limit-*`, `Retry-After`, guarda Cloudflare), guardrails `Corrupted`/`Fractured`/`Exceptional`, fallback `poe2scout` + estimador offline e alerta Divine/Exalted na Merchant Tab.
- **Oráculo de Craft PoE 2 1.0**: elegibilidade de Fracturing Orb, previsão de alvo do Omen of Whittling, odds de Sanctify vs. Vaal, trava de Spirit para Weapon Set I/II e simulação Pre-Craft.
- **Acessibilidade e controle**: modo daltônico **Okabe–Ito** + tags geométricas, bilíngue ao vivo **PT-BR / EN-US (`F10`)**, grade Dump-Tab 12×12 / 24×24 e HUD Radial XInput (`LB+RB`).

## Atalhos no jogo

| Tecla / Controle | Ação |
| :--- | :--- |
| `Ctrl+C` | Analisa o item sob o cursor via listener passivo de clipboard (Upgrade, Craftabilidade, Whittling, Waystone BRICK) |
| `F2` / `Ctrl+D` | Consulta preço ao vivo no Trade2 no cursor (Anti-Price-Fixer e faixa de quick-sell) |
| `Shift+F2` / `Ctrl+Alt+D` | Fixa (Pin) o card de preço na tela |
| `Segurar Alt` | *Peek-through* instantâneo (esconde o overlay enquanto `Alt` está pressionada) |
| `F4` | Envia `/exit` no chat com o PoE 2 em foco (1 tecla = 1 ação) |
| `F5` | *Pin-to-Replace*: fixa o último item avaliado para comparar com o próximo `Ctrl+C` |
| `F6` / `LB+D-Pad Esq.` | Alterna **Weapon Set I ↔ Weapon Set II** |
| `F7` | Mostra/oculta o HUD e a barra persistente de Campanha / Atlas |
| `F8` | Equipa o último item avaliado (salvo em `equipped_gear.json`, com suporte a 2 anéis) |
| `F9` | Abre/foca o Command Deck nativo (6 abas: Início, Trade 2, Sessão, Regex, Atos 1–6, Setup) |
| `F10` | Alterna o idioma ao vivo (**PT-BR ↔ EN-US**) |
| `F11` | Copia a regex ativa para o clipboard (`<= 50` caracteres para Vendor/NPC; `<= 250` para Stash e Waystones no PoE 2 0.5+/1.0+) |
| `Alt+H` | Envia `/hideout` no chat com o PoE 2 em foco (1 tecla = 1 ação) |
| `LB+RB` / `LB+Y` | Abre o HUD Radial de controle / executa Price Check |

## Segurança, SmartScreen e postura de ToS da GGG

- **Projetado para conformidade com os Termos da GGG**: zero leitura de memória, zero injeção de DLL, zero alteração de arquivos do jogo, zero `POESESSID` ou tokens OAuth e regra estrita de `1 tecla manual = 1 ação no servidor`. (A Grinding Gear Games não pré-aprova nem endossa oficialmente ferramentas individuais de terceiros.)
- **Windows SmartScreen na v1.0.1**: a `v1.0.1` ainda não possui assinatura Authenticode enquanto nossa solicitação de certificado gratuito via SignPath Foundation aguarda aprovação, por isso o Windows Defender SmartScreen pode exibir aviso na primeira execução. Todo binário oficial é compilado de forma aberta no GitHub Actions com proveniência **SLSA Build Level 3**, flags determinísticas (`/Brepro`), `SHA256SUMS.txt` e SBOM CycloneDX 1.5 (`vaalsight-sbom.cdx.json`). A atestação SLSA comprova origem e integridade do build, não ausência garantida de bugs.
- **Verifique ou compile direto do código-fonte**:
  ```powershell
  # Verificar proveniência SLSA Build Level 3 (GitHub CLI):
  gh attestation verify VaalSight.exe --repo VaalSight/VaalSight
  # Ou conferir o SHA-256 direto no PowerShell (sem precisar do gh):
  Get-FileHash .\VaalSight.exe -Algorithm SHA256
  # Ou compilar offline direto do código Rust com 0 crates externas:
  cd vaalsight-rs && cargo build --release --locked
  ```
- **Code Signing Policy (em aprovação)**: *Once approved, free code signing will be provided by SignPath.io, certificate by SignPath Foundation.* Veja a política completa de segurança e privacidade em [`SECURITY.md`](SECURITY.md).

## Bugs, sugestões e comunidade

Encontrou um bug ou quer sugerir uma melhoria? Abra uma issue guiada em [**Issues**](https://github.com/VaalSight/VaalSight/issues/new/choose), participe de [**GitHub Discussions**](https://github.com/VaalSight/VaalSight/discussions) ou leia [`CONTRIBUTING.md`](CONTRIBUTING.md). Para vulnerabilidades de segurança, use [**Security Advisories**](https://github.com/VaalSight/VaalSight/security/advisories/new) conforme [`SECURITY.md`](SECURITY.md).

## Licença

Distribuído sob **GNU GPL-3.0-or-later** — veja [`LICENSE`](LICENSE) e [`SECURITY.md`](SECURITY.md).
