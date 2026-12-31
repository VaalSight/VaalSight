## Summary
<!-- Briefly describe what this PR changes and why. -->

## VaalSight Invariants Checklist
- [ ] **0 external Rust crates** (`vaalsight-rs/Cargo.toml` `[dependencies]` remains empty)
- [ ] **0% idle GPU/VRAM & GGG ToS compliant** (no memory reading, no DLL injection, 1 keypress = 1 action)
- [ ] **`cargo test --locked` passes with `RUSTFLAGS="-D warnings"`** (zero warnings)
- [ ] **Release binary stays `< 950 KB` (`972,800` bytes)** on Windows, Linux, and macOS arm64
- [ ] **GitHub Actions changes (if any)** pin all third-party `uses:` to full 40-char commit SHAs and set `timeout-minutes`
- [ ] **Docs / Site changes (if any)** keep `PT == EN` parity (`data-l="pt"` / `data-l="en"`) and pass `docs-integrity.yml`
