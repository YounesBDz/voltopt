# Contributing to VoltOpt

Thank you for contributing to **VoltOpt**!

## Development Prerequisites

- Windows 10 or Windows 11 (x86_64)
- [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`)
- Visual Studio C++ Build Tools
- Microsoft Edge WebView2 Runtime (built into Windows 11)

## Building & Testing Locally

```powershell
cd src-tauri
cargo clippy -- -D warnings
cargo build --release
```

The standalone portable binary is created at `src-tauri/target/release/voltopt.exe`.

## Guidelines

1. **100% Offline & Zero Telemetry:** Never introduce external CDNs, remote fonts, analytics, or unrequested network calls.
2. **Always Reversible:** Every optimization added to `src-tauri/src/optimizer.rs` must be captured in `backup.json` and cleanly undone by **Undo All**.
3. **Universal Hardware Safety:** Tweaks must work safely across Intel & AMD CPUs and NVIDIA, AMD Radeon, & Intel GPUs without touching OEM fan/thermal services.
4. **Clean Rust Code:** `cargo clippy -- -D warnings` must pass with zero warnings before opening a Pull Request.
