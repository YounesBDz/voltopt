<div align="center">

<img src="src-tauri/icons/icon.png" width="112" height="112" alt="VoltOpt Flash Icon" />

# VoltOpt

---

**A 100% offline, open-source Windows 10/11 gaming optimizer & deep hardware auditor built for every laptop.**  
Auto-detects any laptop brand, CPU (Intel / AMD), and GPU (NVIDIA / AMD / Intel) with **15 manual ON/OFF switches**, descriptions, per-laptop auto-backup & 1-click Undo.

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

[![Release: v2.1.0](https://img.shields.io/badge/release-v2.1.0-F59E0B?style=flat&labelColor=3b3b3b)](https://github.com/YounesBDz/laptop-gaming-optimizer/releases/tag/v2.1.0)
[![VirusTotal v2.0 ZIP: 0/62](https://img.shields.io/badge/VirusTotal%20ZIP-0%2F62%20Clean-10B981?style=flat&labelColor=3b3b3b)](https://www.virustotal.com/gui/file/76da5e56c7e9f94b3895721788f7b8bf5b80fc0e7d48d495a2879f8a6671e729)

<br />

[Features](#features) · [15 Manual Tweaks](#15-manual-onoff-settings) · [Backup & Undo](#backup--undo-center) · [Security](#security--transparency) · [Building](#build-from-source) · [License](#license)

</div>

---

## Features

- **Universal Laptop Auto-Detection:** Works on any brand (MSI, ASUS, Lenovo, HP, Acer, Dell, Razer, Gigabyte), any CPU (Intel Core / Hybrid P+E & AMD Ryzen Mobile), and any GPU (NVIDIA / AMD Radeon / Intel Arc & UHD).
- **15 Individual Manual ON/OFF Switches:** Toggle every single setting independently with live state, impact badges, plain-English descriptions, category filters, and per-switch loading spinners.
- **Responsive UI with Loading Buttons & Toasts:** Every action button (`Apply Best Gaming`, `Undo All`, `Save Backup`, `Run Audit`, `Ping Test`) features responsive spinners, toast notifications, and compact-window support (`760px+`).
- **Live Telemetry Dashboard:** Real-time CPU usage/clock, GPU temperature/VRAM/wattage (`nvidia-smi` + AMD/Intel fallback), RAM usage & Single/Dual-Channel check, and Router / `1.1.1.1` / `8.8.8.8` ping & jitter diagnostics.
- **100% Offline & Portable:** Zero internet calls, zero CDNs, zero external fonts—runs offline as a single `voltopt.exe` binary.

## 15 Manual ON/OFF Settings

| Category | Setting | Description |
|----------|---------|-------------|
| **CPU & Power** | CPU Idle C-States (AC) | Lets idle cores sleep so Intel Turbo Boost & AMD Precision Boost 2 reach peak gaming clocks. |
| **CPU & Power** | AC CPU Min 5% / Max 100% | Stays cool at idle (`5%`) while allowing full `100%` turbo under game load. |
| **CPU & Power** | AC Core Unparking (100%) | Keeps all cores unparked on AC power to eliminate core-wakeup micro-stutters. |
| **CPU & Power** | PCIe, Wi-Fi & USB AC Max Perf | Turns off AC PCIe ASPM, Wi-Fi power saving, and USB Selective Suspend. |
| **CPU & Power** | Cool Mode *(Optional)* | Sets AC `EPP=20` & Efficient Boost to drop thin-laptop temps and fan noise. |
| **GPU & Gaming** | Hardware-Accelerated GPU Scheduling | Offloads GPU frame scheduling for lower latency & DLSS/FSR Frame Gen support. |
| **GPU & Gaming** | Windowed Game Optimizations + VRR | Upgrades DX10/DX11 borderless games to flip-model presentation (-1 to 2 frames latency). |
| **GPU & Gaming** | Keep Explorer Off dGPU VRAM | Removes `explorer.exe` from forced dedicated GPU assignment to free VRAM for games. |
| **GPU & Gaming** | Game Mode ON & Xbox Game DVR OFF | Prioritizes game threads and stops background capture from stealing GPU/VRAM. |
| **GPU & Gaming** | MMCSS Game Priority & GPU TDR 8s | Sets Games `GPU Priority=8`, `Priority=6`, `SFIO=High`, `NetworkThrottling=OFF`, `TdrDelay=8s`. |
| **Memory & SSD** | System Managed Pagefile & SSD TRIM | Prevents OOM crashes/pagefile stutters and keeps NVMe/SSD TRIM active. |
| **Memory & SSD** | Memory Anti-Stutter (MMAgent) | Keeps `MemoryCompression=ON` while disabling `PageCombining` & `ApplicationPreLaunch`. |
| **Network** | Low-Latency Network (Wi-Fi / Eth) | Disables RSC & Nagle's Algorithm and sets fast DNS (`1.1.1.1` / `8.8.8.8`) on all adapters. |
| **System & Bloat** | Telemetry, Widgets & Orphaned Drivers | Disables Widgets, Background Apps, Ad ID, telemetry services & missing `.sys` Event 7000 drivers (preserves OEM fan control). |
| **Advanced** | Disable VBS / Hypervisor *(Caution)* | Optional +5–12% CPU & 1% low FPS boost (pauses WSL2/Hyper-V VMs until toggled OFF). |

## Backup & Undo Center

Before any tweak runs, VoltOpt saves a full JSON snapshot of that laptop's exact original settings to:

```text
%LOCALAPPDATA%\VoltOpt\backup.json
```

From the **Backup & Undo** tab you can:
- **Save Backup Now** — Manually capture a fresh snapshot of your current settings.
- **Export Backup `.JSON`** — Save a portable copy next to `voltopt.exe`.
- **Restore Original Backup (Undo All)** — Revert every setting back to your laptop's exact saved baseline.

## Security & Transparency

- 100% open-source Rust + Tauri v2, zero telemetry, 100% offline.
- Check the [Releases page](https://github.com/YounesBDz/laptop-gaming-optimizer/releases/latest) for SHA-256 checksums and VirusTotal scan links for each release binary.

## Build from Source

Prerequisites: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
cd src-tauri
cargo build --release
```

Output: `src-tauri/target/release/voltopt.exe`

## License

Licensed under the [MIT License](LICENSE).
