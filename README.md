# Laptop Gaming Optimizer (Rust + Tauri v2)

A fast, 100% offline, universal Windows 10/11 laptop performance optimizer and hardware auditor built with **Rust** and **Tauri v2**.

Works on **any Windows laptop** (Intel or AMD CPU · NVIDIA, AMD Radeon, or Intel Arc/UHD GPU · Wi-Fi or Ethernet).

## Features

- **Universal Hardware Auto-Detection:** Detects laptop brand/model, CPU vendor/cores, GPU vendor/VRAM, RAM channels (Single vs Dual-Channel), display resolution/Hz, battery health, and active network adapters.
- **Live Telemetry Dashboard:** Real-time CPU load/frequency, GPU temp/VRAM/power (`nvidia-smi` + universal AMD/Intel fallback), RAM usage, process count, and on-demand Router / `1.1.1.1` / `8.8.8.8` ping & jitter test.
- **1-Click Gaming Optimizations (AC Power Safe):**
  - **CPU & Power:** Keeps CPU C-states ON (required for Intel Turbo Boost & AMD Precision Boost 2), AC Min `5%` / Max `100%`, AC cores `100%` unparked, Active Cooling, PCIe ASPM Off, Wi-Fi/USB Max Perf, plus optional **Cool Mode** (`EPP=20` + Efficient Boost) while keeping battery (DC) efficient.
  - **GPU & Gaming:** HAGS ON, Windows 11 Optimizations for Windowed Games + VRR, VRAM hygiene (removes `explorer.exe` if forced onto dGPU), Game Mode ON, Xbox Game DVR OFF, MMCSS Games (`GPU Priority=8`, `Priority=6`, `SFIO=High`, `NetworkThrottling=OFF`), `TdrDelay=8s`.
  - **Memory & Storage:** System Managed Pagefile, SSD TRIM ON, `MemoryCompression=ON`, `PageCombining=OFF`, `ApplicationPreLaunch=OFF`.
  - **Network:** Tunes all active Wi-Fi & Ethernet adapters (RSC OFF, Nagle OFF, DNS `1.1.1.1` / `8.8.8.8`).
  - **Telemetry & Error Cleanup:** Widgets/Background Apps/Ad ID OFF, disables installed telemetry services, auto-cleans orphaned missing `.sys` driver entries (Event 7000) without touching OEM fan/thermal tools.
  - **Optional VBS/Hypervisor Toggle:** Extra +5–12% CPU & 1% low FPS (off by default to preserve WSL2/Hyper-V VMs).
- **Per-Laptop Auto-Backup & True Undo:** Automatically saves that laptop's exact original settings to `%LOCALAPPDATA%\LaptopGamingOptimizer\backup.json` before applying anything so **Undo All** restores that machine's true baseline.
- **Deep Offline Audit Scanner:** Generates and exports a complete `.txt` audit report covering hardware, power, storage SMART, network latency, Device Manager, and post-boot Event Logs.
- **Personalized Gaming Guide:** Automatically adapts NVIDIA Control Panel / AMD Adrenalin / Intel Graphics, VRAM texture tier, and FPS cap recommendations to the detected laptop.

## Build from Source

Prerequisites: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
cd src-tauri
cargo build --release
```

The standalone portable executable is created at:

```text
src-tauri/target/release/pc-gaming-opt.exe
```

## Run

Run `pc-gaming-opt.exe` directly (works 100% offline). Click **Relaunch as Admin** inside the app (or right-click -> **Run as administrator**) when ready to apply or undo system optimizations.

## License

Licensed under the [MIT License](LICENSE).
