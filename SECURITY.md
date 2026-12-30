# Política de Segurança e Assinatura de Confiança — VaalSight

## Garantias Arquiteturais & Conformidade GGG ToS
- **Zero crates externos (`[dependencies]` vazio)**: toda a base Rust é 100% auditável a partir do código-fonte (`GPL-3.0-or-later`).
- **Zero leitura de memória ou modificação do cliente do jogo**: conformidade estrita com os Termos de Uso da Grinding Gear Games (seções 7b, 7c, 7i) — sem `ReadProcessMemory`, sem injeção de DLL, sem captura de pacotes, sem automação de cliques (`tos_automated_clicks = 0`).
- **Regra 1 tecla = 1 ação**: atalhos de chat (`/hideout`, `/exit`) e `Ctrl+C` sob demanda disparam exclusivamente por ação manual do jogador com o Path of Exile 2 em foco (`POEWindowClass`).
- **Zero `POESESSID` obrigatório e zero navegador embutido**: o overlay nunca exige cookies de sessão nem embute Electron, Chromium ou WebView2 (`0%` GPU/VRAM).
- **Verificação Criptográfica (Ed25519 RFC 8032 + SHA-256 + Anti-Rollback)**: pacotes de dados hot-updatable (`data/repoe2-data.json`) e atualizações suportam envelopes assinados com verificação Ed25519 e bloqueio de downgrade (`sequence_number`).
- **Builds Reproduzíveis, SBOM & Proveniência SLSA L3**: o workflow oficial `.github/workflows/release.yml` compila com `SOURCE_DATE_EPOCH`, `--remap-path-prefix`, `/Brepro /OPT:REF /OPT:ICF` (Windows), `SHA256SUMS.txt`, SBOM CycloneDX (`vaalsight-sbom.cdx.json`) e `actions/attest-build-provenance@v4`.

## Code Signing Policy (SignPath Foundation & Apple Notarization)
- **Windows Authenticode (SignPath Foundation)**: *Free code signing provided by SignPath.io, certificate by SignPath Foundation.*
  - **Team roles**: Maintainers / Authors, Reviewers, and Approvers are managed with MFA enforced on GitHub and SignPath; every signed release is built exclusively from public source on GitHub Actions CI with manual release approval.
  - **macOS Developer ID**: Optional `codesign` + `notarytool` + `stapler` pipeline is built into `.github/workflows/slsa-build-reusable.yml` and activates automatically when Apple Developer ID secrets are configured.
- **Privacy Policy**: *This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.* Optional live economy/price lookups (GGG CDN `web.poecdn.com`, `api.poe2scout.com`, `poe.ninja`, and `/api/trade2/`) transmit only the queried item/league data with no telemetry, analytics, or account credentials, and VaalSight operates 100% offline using its local RePoE2 database when offline mode is selected.

## Verificação de Downloads
Baixe binários **exclusivamente** pela aba oficial **Releases** deste repositório e confira o hash SHA-256 (`SHA256SUMS.txt`) e a proveniência GitHub (`gh attestation verify VaalSight.exe`) antes de executar.

## Aviso Legal
*This product isn't affiliated with or endorsed by Grinding Gear Games in any way.*

## Reportar Vulnerabilidades
Abra uma comunicação privada de segurança via GitHub Security Advisories antes de divulgar detalhes publicamente.
