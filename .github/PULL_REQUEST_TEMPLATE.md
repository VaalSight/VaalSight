## Resumo / Summary
Descreva brevemente o problema resolvido ou a melhoria adicionada.

## Checklist Obrigatório
- [ ] `vaalsight-rs/Cargo.toml` continua com **0 crates externas** (`[dependencies]` vazio).
- [ ] Compila com **0 warnings** (`RUSTFLAGS="-D warnings"`).
- [ ] `cargo test --locked` passa integralmente.
- [ ] Binário release Windows permanece **`< 950 KB`** (`< 972.800` bytes).
- [ ] **100% GGG ToS**: zero leitura de memória, zero injeção e regra estrita `1 tecla manual = 1 ação`.
- [ ] Compatibilidade multi-OS verificada (`#[cfg(target_os = "windows")]` isolado onde aplicável).
