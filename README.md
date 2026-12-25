<div align="center">

<img src="src-tauri/icons/icon.png" width="116" height="116" alt="VoltOpt Flash Icon" />

# VoltOpt

---

**A 100% offline, open-source Windows 10/11 gaming optimizer & deep hardware auditor built for every laptop.**  
Auto-detects any laptop brand, CPU (Intel / AMD), and GPU (NVIDIA / AMD / Intel) with **15 manual ON/OFF switches**, descriptions, per-laptop auto-backup & 1-click Undo.

<br />

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/get-it-on-github.svg" height="54" alt="Get it on GitHub Releases" />
</a>
&nbsp;&nbsp;
<a href="https://github.com/YounesBDz/voltopt/releases/download/v2.1.1/VoltOpt-v2.1.1-Universal.zip">
  <img src="assets/download-zip.svg" height="54" alt="Download Portable VoltOpt ZIP" />
</a>

<br /><br />

![Engine: Rust](https://img.shields.io/badge/engine-Rust-dea584?style=flat&logo=rust&logoColor=white&labelColor=2d2d2d)
![UI: Tauri v2](https://img.shields.io/badge/UI-Tauri%20v2%20%C2%B7%20WebView2-24C8DB?style=flat&logo=tauri&logoColor=white&labelColor=2d2d2d)
![OS: Windows 10 / 11](https://img.shields.io/badge/OS-Windows%2010%20%2F%2011-0078D6?style=flat&logo=windows11&logoColor=white&labelColor=2d2d2d)
![Mode: 100% Offline](https://img.shields.io/badge/mode-100%25%20Offline-10B981?style=flat&logo=lightning&logoColor=white&labelColor=2d2d2d)
[![License: MIT](https://img.shields.io/badge/license-MIT-3B82F6?style=flat&logo=opensourceinitiative&logoColor=white&labelColor=2d2d2d)](LICENSE)

[![Release: v2.1.1](https://img.shields.io/badge/release-v2.1.1-F59E0B?style=flat&logo=github&logoColor=white&labelColor=2d2d2d)](https://github.com/YounesBDz/voltopt/releases/tag/v2.1.1)
[![Stars](https://img.shields.io/github/stars/YounesBDz/voltopt?style=flat&color=7C3AED&labelColor=2d2d2d)](https://github.com/YounesBDz/voltopt/stargazers)
[![Downloads](https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&color=10B981&labelColor=2d2d2d)](https://github.com/YounesBDz/voltopt/releases)

<br />

[Features](#features) · [15 Manual Tweaks](#15-manual-onoff-settings) · [Backup & Undo](#backup--undo-center) · [Checksums & Security](#checksums--security-v211) · [Building](#build-from-source) · [License](#license)

</div>

---

## Features

- **Universal Laptop Auto-Detection:** Works on any brand (MSI, ASUS, Lenovo, HP, Acer, Dell, Razer, Gigabyte), any CPU (Intel Core / Hybrid P+E & AMD Ryzen Mobile), and any GPU (NVIDIA / AMD Radeon / Intel Arc & UHD).
- **15 Individual Manual ON/OFF Switches:** Toggle every single setting independently with live status, impact badges, plain-English descriptions, category filter pills, and per-switch loading spinners.
- **Responsive UI with Loading Buttons & Toasts:** Every action button (`Apply Best Gaming`, `Undo All`, `Save Backup`, `Run Audit`, `Ping Test`) features responsive spinners, slide-in toast notifications, and compact-window support (`760px+`).
- **Live Telemetry Dashboard:** Real-time CPU load/frequency, GPU temperature/VRAM/wattage (`nvidia-smi` + AMD/Intel fallback), RAM usage & Single/Dual-Channel check, and Router / `1.1.1.1` / `8.8.8.8` ping & jitter diagnostics.
- **Deep Offline Laptop Audit:** Scans hardware, power plan, NVMe SMART temperature/wear, SSD TRIM, Device Manager errors, and post-boot Event Logs—with 1-click **Copy** and **Save `.TXT`** export.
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
- **Save Backup Now** — Capture a fresh snapshot of your current settings anytime.
- **Export Backup `.JSON`** — Save a portable copy next to `voltopt.exe`.
- **Restore Original Backup (Undo All)** — Revert every setting cleanly back to your laptop's saved baseline.

## Checksums & Security (`v2.1.1`)

| File | Size | SHA-256 |
|------|------|---------|
| [`VoltOpt-v2.1.1-Universal.zip`](https://github.com/YounesBDz/voltopt/releases/download/v2.1.1/VoltOpt-v2.1.1-Universal.zip) | 2.55 MB | `150a48ad289c25c96d5a1a6d0c98d8c9b8e39c52de33543fe5696e22b7a34f4e` |
| [`voltopt.exe`](https://github.com/YounesBDz/voltopt/releases/download/v2.1.1/voltopt.exe) | 8.28 MB | `c13dd1131e9eb8b1bb781ed88f61ecc929694a1380967fc66bde5a2f8baa1e94` |

> **100% Open-Source & Offline:** Unsigned Rust/Tauri binaries that modify Windows registry/power settings can occasionally trigger a generic `!ml` heuristic false positive in Defender. Every line of source code is open in this repository so you can audit and compile it yourself below.

## Build from Source

Prerequisites: Windows 10/11, [Rust](https://rustup.rs/) (`x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
cd src-tauri
cargo build --release
```

Output: `src-tauri/target/release/voltopt.exe`

## License

Licensed under the **[MIT License](LICENSE)** — Copyright (c) 2026 YounesBDz.
