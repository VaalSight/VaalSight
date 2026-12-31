# Contributing to VaalSight

Thanks for contributing to **VaalSight**! Issues and Pull Requests are welcome in **English** or **Portuguese (PT-BR)**.

## Core Architectural Rules
Every Pull Request must preserve these 6 invariants:
1. **Zero external crates**: `[dependencies]` in `vaalsight-rs/Cargo.toml` must remain empty.
2. **0% idle GPU/VRAM**: all overlay rendering stays on CPU (`UpdateLayeredWindow` + GDI+ on Windows, X11/Wayland CPU BGRA on Linux, AppKit `NSPanel` on macOS) — no Electron, Chromium, or WebView2.
3. **GGG Terms of Use compliance**:
   - No memory reading/writing (`ReadProcessMemory`, `WriteProcessMemory`), no DLL injection, and no global automation hooks.
   - Strict **1 manual keypress = 1 server action** while `POEWindowClass` is focused.
   - Respect `X-Rate-Limit-*` and `Retry-After` headers on all economy/trade requests.
4. **Binary size & zero warnings**: release binary must stay **`< 950 KB`** (`< 972,800` bytes) with **`0` warnings** under `RUSTFLAGS="-D warnings"`. Note: `v1.0.0` Windows `VaalSight.exe` is currently `972,288` bytes (`949.5 KB`, **512 bytes** of headroom), so check binary size carefully on any feature PR.
5. **PoE 2 regex limits**: Vendor/NPC regex presets in `vaalsight-rs/src/poe2.rs` must stay `<= 50` characters; PoE 2 0.5+/1.0+ Stash & Waystone regex presets must stay `<= 250` characters (`MAX_STASH_REGEX_LEN`).
6. **Passing tests & EN/PT-BR parity**: `cargo test --locked`, `--self-test`, and `--companion` smoke checks must pass, and user-facing strings should stay synchronized in English and PT-BR (`README.md`/`README.pt-BR.md` and `docs/*.html`).

## Local Validation
```bash
cd vaalsight-rs
RUSTFLAGS="-D warnings" cargo test --locked

# Windows deterministic release build:
RUSTFLAGS="-D warnings -Clink-arg=/Brepro -Clink-arg=/OPT:REF -Clink-arg=/OPT:ICF -Clink-arg=/DEBUG:NONE -Clink-arg=/EMITVOLATILEMETADATA:NO" cargo build --release --locked

# Linux / macOS release build:
RUSTFLAGS="-D warnings" cargo build --release --locked
```

## License
By submitting a Pull Request, you agree that your contribution is licensed under **GNU GPL-3.0-or-later**.
