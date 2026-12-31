## Summary / Resumo
Briefly describe the problem solved or improvement added.

## Required Checklist
- [ ] `vaalsight-rs/Cargo.toml` still has **0 external crates** (`[dependencies]` empty).
- [ ] Compiles with **0 warnings** (`RUSTFLAGS="-D warnings"`).
- [ ] `cargo test --locked` passes across platforms.
- [ ] Release binary stays **`< 950 KB`** (`< 972,800` bytes).
- [ ] **GGG ToS compliance**: no memory reading, no DLL injection, and strict `1 manual keypress = 1 server action`.
- [ ] Multi-OS gating verified (`#[cfg(target_os = "...")]` isolated where needed).
