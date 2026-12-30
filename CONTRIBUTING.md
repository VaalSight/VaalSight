# Contribuindo com o VaalSight / Contributing

Obrigado pelo interesse em contribuir com o **VaalSight**!

## Regras Invioláveis de Arquitetura
Todo Pull Request deve preservar estes 5 pilares:
1. **Zero crates externas**: `[dependencies]` em `vaalsight-rs/Cargo.toml` deve permanecer vazio.
2. **0% GPU/VRAM**: renderização estritamente em CPU (`UpdateLayeredWindow` + GDI+ no Windows, `NSPanel`/CPU BGRA no macOS, X11/Wayland CPU BGRA no Linux) — sem Electron, Chromium ou WebView2.
3. **100% conformidade com os Termos de Uso da GGG**:
   - Zero leitura/escrita de memória (`ReadProcessMemory`, `WriteProcessMemory`), zero injeção de DLL, zero hooks globais de automação.
   - Regra estrita **1 tecla manual = 1 ação no servidor** com `POEWindowClass` em foco.
   - Respeito obrigatório aos cabeçalhos `X-Rate-Limit-*` e `Retry-After`.
4. **Binário Windows `< 950 KB` (`< 972.800` bytes)** e **`0` warnings** com `RUSTFLAGS="-D warnings"`.
5. **Testes autônomos passando**: `cargo test --locked` + `--self-test` + `--visual-test`.

## Como validar localmente
```bash
cd vaalsight-rs
RUSTFLAGS="-D warnings" cargo test --locked
RUSTFLAGS="-D warnings -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/PDBALTPATH:VaalSight.pdb" cargo build --release --locked
```

## Licença
Ao enviar um Pull Request, você concorda que sua contribuição será licenciada sob **GNU GPL-3.0-or-later**.
