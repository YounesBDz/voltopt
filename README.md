<div align="center">

<img src="src-tauri/icons/icon.png" width="112" height="112" alt="Laptop Gaming Optimizer Icon" />

# Laptop Gaming Optimizer

---

**A 100% offline, open-source Windows 10/11 gaming optimizer & deep hardware auditor built for every laptop.**  
Auto-detects any laptop brand, CPU (Intel / AMD), and GPU (NVIDIA / AMD / Intel) with per-laptop auto-backup & 1-click Undo.

<br />

<a href="https://github.com/YounesBDz/laptop-gaming-optimizer/releases/latest">
  <img src="assets/get-it-on-github.svg" height="54" alt="Get it on GitHub Releases" />
</a>

<br />

![Engine: Rust](https://img.shields.io/badge/engine-Rust-dea584?style=flat&logo=rust&logoColor=white&labelColor=3b3b3b)
![UI: Tauri v2](https://img.shields.io/badge/UI-Tauri%20v2%20%C2%B7%20WebView2-24C8DB?style=flat&logo=tauri&logoColor=white&labelColor=3b3b3b)
![OS: Windows 10 / 11](https://img.shields.io/badge/OS-Windows%2010%20%2F%2011-0078D6?style=flat&labelColor=3b3b3b)
![Mode: 100% Offline](https://img.shields.io/badge/mode-100%25%20Offline-10B981?style=flat&labelColor=3b3b3b)
[![License: MIT](https://img.shields.io/badge/license-MIT-3B82F6?style=flat&labelColor=3b3b3b)](LICENSE)

[![Release: v2.0.0](https://img.shields.io/badge/release-v2.0.0-7C3AED?style=flat&labelColor=3b3b3b)](https://github.com/YounesBDz/laptop-gaming-optimizer/releases/tag/v2.0.0)
[![VirusTotal ZIP: 0/62](https://img.shields.io/badge/VirusTotal%20ZIP-0%2F62%20Clean-10B981?style=flat&labelColor=3b3b3b)](https://www.virustotal.com/gui/file/76da5e56c7e9f94b3895721788f7b8bf5b80fc0e7d48d495a2879f8a6671e729)
[![VirusTotal EXE: 1/70](https://img.shields.io/badge/VirusTotal%20EXE-1%2F70%20(ML%20FP)-F59E0B?style=flat&labelColor=3b3b3b)](https://www.virustotal.com/gui/file/73ed4f9444cfddb608f8cfd66b3e0c08de85dfdc05aabc35ea12402bcf3952ed)

<br />

[Features](#features) · [Optimizations](#optimizations) · [Auto-Backup & Undo](#auto-backup--undo) · [VirusTotal & Security](#security--virustotal-results-v200) · [Building](#build-from-source) · [License](#license)

</div>

---

## Features

- **Universal Laptop Auto-Detection:** Detects laptop manufacturer/model, CPU vendor & cores (Intel / AMD), GPU vendor & VRAM (NVIDIA / AMD Radeon / Intel Arc & UHD), RAM speed & Single/Dual-Channel status, display resolution/Hz, battery health, and active network adapters.
- **Live Telemetry Dashboard:** Real-time CPU usage/frequency, GPU temperature/VRAM/wattage (`nvidia-smi` + AMD/Intel fallback), RAM usage, process count, and on-demand Router / `1.1.1.1` / `8.8.8.8` ping & jitter test.
- **Deep Offline Laptop Audit:** Scans hardware, power settings, NVMe SMART temperature/wear, SSD TRIM, Device Manager errors, and post-boot Event Logs—with 1-click **Copy** and **Save `.TXT`** export.
- **Personalized Gaming Guide:** Automatically tailors NVIDIA Control Panel / AMD Adrenalin / Intel Graphics settings, VRAM texture tiers (`4 GB` / `6 GB` / `8 GB` / `12+ GB`), and FPS cap recommendations to the detected laptop's exact hardware and refresh rate.

## Optimizations

| Category | What Gets Tuned |
|----------|-----------------|
| **CPU & Power (AC)** | Keeps CPU C-states **ON** (essential for Intel Turbo Boost & AMD Precision Boost 2), AC Min `5%` / Max `100%`, AC cores `100%` unparked, Active Cooling, PCIe ASPM Off, Wi-Fi & USB Max Perf, plus optional **Cool Mode** (`EPP=20` + Efficient Boost) while keeping battery (DC) efficient. |
| **GPU & Gaming** | HAGS **ON**, Windows 11 Optimizations for Windowed Games + VRR, VRAM hygiene (removes `explorer.exe` if forced onto dGPU), Game Mode **ON**, Xbox Game DVR **OFF**, MMCSS Games (`GPU Priority=8`, `Priority=6`, `SFIO=High`, `NetworkThrottling=OFF`), `TdrDelay=8s`. |
| **Memory & SSD** | System Managed Pagefile, SSD TRIM **ON**, `MemoryCompression=ON`, `PageCombining=OFF`, `ApplicationPreLaunch=OFF`. |
| **Network (Wi-Fi / Ethernet)** | Automatically tunes all active adapters: RSC **OFF** (reduces ping spikes/jitter), Nagle **OFF** (`TcpAckFrequency=1`, `TCPNoDelay=1`), fast DNS (`1.1.1.1`, `8.8.8.8`). |
| **Telemetry & Cleanup** | Taskbar Widgets, Background Apps & Ad ID **OFF**; disables installed telemetry services; auto-cleans orphaned missing `.sys` driver entries (Event 7000) without touching OEM fan/thermal tools. |
| **Optional VBS Toggle** | Optional **Disable VBS/Hypervisor** checkbox for +5–12% CPU & 1% low FPS (off by default to preserve WSL2/Hyper-V VMs). |

## Auto-Backup & Undo

Before modifying any setting on a laptop, the app saves a complete snapshot of that laptop's exact original configuration to:

```text
%LOCALAPPDATA%\LaptopGamingOptimizer\backup.json
```

Clicking **Undo All (Restore Backup)** restores that machine's true original power plan, registry, pagefile, network, service, and hypervisor settings cleanly.

## Security & VirusTotal Results (`v2.0.0`)

| File | Size | VirusTotal Result | SHA-256 | Report |
|------|------|-------------------|---------|--------|
| `Laptop-Gaming-Optimizer-Universal.zip` | 2.49 MB | **0 / 62** Clean | `76da5e56c7e9f94b3895721788f7b8bf5b80fc0e7d48d495a2879f8a6671e729` | [View Report](https://www.virustotal.com/gui/file/76da5e56c7e9f94b3895721788f7b8bf5b80fc0e7d48d495a2879f8a6671e729) |
| `pc-gaming-opt.exe` | 8.21 MB | **1 / 70** *(69/70 Clean)* | `73ed4f9444cfddb608f8cfd66b3e0c08de85dfdc05aabc35ea12402bcf3952ed` | [View Report](https://www.virustotal.com/gui/file/73ed4f9444cfddb608f8cfd66b3e0c08de85dfdc05aabc35ea12402bcf3952ed) |

> **Note on the single `pc-gaming-opt.exe` flag (`Microsoft: Trojan:Win32/Wacatac.B!ml`):**  
> `!ml` is Microsoft Defender's generic machine-learning heuristic that commonly flags newly compiled, unsigned Rust/Tauri executables that adjust Windows registry/power settings. All 69 other engines (Bitdefender, Kaspersky, ESET, CrowdStrike, Malwarebytes, Avast, Sophos, etc.) report **Undetected**. The entire project is 100% open-source and offline—you can inspect every file and compile it yourself below.

## Build from Source

Prerequisites: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
cd src-tauri
cargo build --release
```

The standalone portable executable is generated at `src-tauri/target/release/pc-gaming-opt.exe`.

## Run

Download `pc-gaming-opt.exe` (or `Laptop-Gaming-Optimizer-Universal.zip`) from [Releases](https://github.com/YounesBDz/laptop-gaming-optimizer/releases/latest) and run it directly—works 100% offline. Click **Relaunch as Admin** inside the app when ready to apply or undo optimizations.

## License

Licensed under the [MIT License](LICENSE).
