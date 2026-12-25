<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt — Premium Universal Offline Windows PC & Gaming Optimizer" />
</a>

<br /><br />

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/get-it-on-github.svg" height="54" alt="Get it on GitHub Releases" />
</a>
&nbsp;&nbsp;
<a href="https://github.com/YounesBDz/voltopt/releases/download/v3.0.1/VoltOpt-v3.0.1-Universal.zip">
  <img src="assets/download-zip.svg" height="54" alt="Download Portable VoltOpt ZIP" />
</a>

<br /><br />

![Engine: Rust](https://img.shields.io/badge/engine-Rust-dea584?style=flat&logo=rust&logoColor=white&labelColor=232334)
![UI: Tauri v2](https://img.shields.io/badge/UI-Tauri%20v2%20%C2%B7%20WebView2-24C8DB?style=flat&logo=tauri&logoColor=white&labelColor=232334)
![OS: Windows 10 / 11](https://img.shields.io/badge/OS-Windows%2010%20%2F%2011-0078D6?style=flat&logo=windows11&logoColor=white&labelColor=232334)
![Mode: 100% Offline](https://img.shields.io/badge/mode-100%25%20Offline-10B981?style=flat&labelColor=232334)
[![License: MIT](https://img.shields.io/badge/license-MIT-3B82F6?style=flat&logo=opensourceinitiative&logoColor=white&labelColor=232334)](LICENSE)

[![Release: v3.0.1](https://img.shields.io/badge/release-v3.0.1-F59E0B?style=flat&logo=github&logoColor=white&labelColor=232334)](https://github.com/YounesBDz/voltopt/releases/tag/v3.0.1)
[![Build: GitHub Attested](https://img.shields.io/badge/build-Verified%20Provenance-10B981?style=flat&logo=githubactions&logoColor=white&labelColor=232334)](https://github.com/YounesBDz/voltopt/actions)
[![Stars](https://img.shields.io/github/stars/YounesBDz/voltopt?style=flat&color=7C3AED&labelColor=232334)](https://github.com/YounesBDz/voltopt/stargazers)
[![Downloads](https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&color=10B981&labelColor=232334)](https://github.com/YounesBDz/voltopt/releases)

<br />

[What's New in v3.0.1](#whats-new-in-v301) · [Why VoltOpt](#why-voltopt) · [All 20 Pages](#all-20-pages--modules) · [15 Manual Tweaks](#15-manual-onoff-settings) · [Diff-Before-Undo](#per-laptop-backup--diff-before-undo) · [Checksums](#verified-builds--checksums-v301) · [Build](#build-from-source) · [Wiki](docs/Home.md)

</div>

---

## Interface Preview

<div align="center">
  <img src="assets/app-preview.svg" width="100%" alt="VoltOpt Live Telemetry Dashboard and Manual Gaming Controls" />
</div>

<br />

> [!TIP]
> **Zero installation. Zero background daemon. Zero internet required.**  
> Run `voltopt.exe` directly from any folder or USB drive—your PC's exact baseline is automatically snapshotted before a single setting changes.

---

## What's New in `v3.0.1`

- **Complete 20-Page PC & Gaming Suite:** Expanded from a 5-tab laptop optimizer into a full 20-page Windows optimization platform covering Live Monitor, Gaming Center (Steam/Epic library + reversible Gaming Mode), Safe RAM Booster, Real System Benchmarks, Dedicated Hardware Centers (CPU/GPU/Thermal/Network/Storage), Startup & Process Managers, PC Cleaner, Windows Tools, Signed Driver Inventory, Security Center, and Restore Center.
- **Redesigned Accessible Desktop UI (Dark & Light Themes):** Collapsible icon sidebar with thin custom scrollbars, unified `Segoe UI Variable` typography, WCAG AA (`>= 4.5:1`) contrast, proportional SVG Health Ring with direct links to inactive optimizations, uniform 5-card metric strip, and right-to-left scrolling interactive Canvas charts with Y-axis (`0–100%`), time axis, and hover tooltips.
- **Optimize for Gaming Preview Modal:** Clicking **Optimize for Gaming** previews every pending change before applying and explains optional security/thermal trade-offs (Cool Mode and VBS/Hypervisor) upfront.

---

## Why VoltOpt?

Most Windows "optimizers" are either blind one-way PowerShell scripts that break laptop Turbo Boost (by disabling CPU C-states!) or bloated apps packed with ads and telemetry. **VoltOpt** is engineered for **modern Windows 10/11 PCs and laptops**:

| Capability | **VoltOpt v3.0** | One-Way Tweaker Scripts | Ad-Heavy "PC Boosters" |
|---|:---:|:---:|:---:|
| **100% Offline & Zero Telemetry** | Yes | Sometimes | No |
| **Safe for Laptop Turbo Boost (C-States ON)** | Yes | Often Broken | No |
| **Works on Any Brand, CPU & GPU** | Intel · AMD · NVIDIA | Generic | Generic |
| **Preview Before Applying + Trade-Off Guidance** | Yes (Preview Modal) | No | No |
| **15 Individual Manual ON/OFF Switches** | Yes (with live state) | No | Paywalled |
| **Automatic Per-Laptop Backup & Selective Undo** | Exact JSON Snapshot | No / Partial | Partial |
| **Diff-Before-Undo & External Drift Detection** | Yes (Protects Updates) | No | No |
| **Real Benchmarks, Game Library & Driver Audit** | Yes (Zero Fake Stats) | No | Fake / Simulated |
| **Preserves OEM Fan & Thermal Control** | Always | Often Breaks | Sometimes |
| **Open-Source + Verified GitHub Actions Build** | MIT + Provenance | Unverified | Closed Source |

---

## All 20 Pages & Modules

<details open>
<summary><strong>Click to inspect all 20 functional pages inside VoltOpt v3.0.1</strong></summary>

| Group | Page | What It Does |
|---|---|---|
| **Overview** | **Dashboard** | Proportional SVG Health/Gaming Readiness ring, clickable links to inactive tweaks, shortened device header with full-spec tooltip, 5 uniform live metric cards (CPU, GPU, Memory, Disk used/free, Network sparkline), interactive hover CPU/RAM chart, and timestamped Recent Activity. |
| **Overview** | **Live Monitor** | Dedicated 60-second real-time CPU/RAM and Network throughput graphs plus live GPU/VRAM, temperature sensors, and storage volume readouts. |
| **Gaming & Perf** | **Gaming Center** | Automatic **Steam & Epic Games** library detection, per-game profiles (`Balanced`, `Competitive`, `Quality`), and reversible **Gaming Mode** that restores temporary session changes on exit. |
| **Gaming & Perf** | **RAM Booster** | Total/Used/Available/Cached memory pressure, Before/After snapshot comparison, and safe user-controlled app closing (never kills critical OS processes or disables memory compression). |
| **Gaming & Perf** | **FPS & Benchmark** | Genuine CPU compute, 256 MiB memory bandwidth, and 32 MiB sequential disk write/read benchmarks with baseline comparison & history (explicitly notes in-game FPS requires PresentMon/RTSS — never fabricates FPS). |
| **Hardware Centers** | **CPU Center** | Real CPU vendor/cores/threads profile + direct CPU power plan controls (C-States, Min/Max state, Core Parking, Cool Mode). |
| **Hardware Centers** | **GPU Center** | Primary dGPU/iGPU details, Windows Graphics Settings shortcut, GPU pipeline tweaks (HAGS, VRR, Explorer VRAM, Game Mode/DVR, MMCSS/TDR), and auto-tailored GPU/VRAM Gaming Guide. |
| **Hardware Centers** | **Thermal Center** | Live GPU & ACPI/system temperature sensors, device overview, and thin-laptop **Cool Mode** control. |
| **Hardware Centers** | **Network Optimizer** | On-demand Router Gateway, `1.1.1.1`, and `8.8.8.8` latency/jitter/loss test, DNS cache flush, and Low-Latency Network tweak (RSC/Nagle/DNS). |
| **Hardware Centers** | **Storage Manager** | Click-to-drill-down recursive Disk Space Analyzer (skips symlinks/reparse points) plus Windows Storage Sense & Disk Cleanup shortcuts. |
| **System & Cleanup** | **Startup Manager** | Reversible `HKCU` / `HKLM` Run startup switches (`voltopt-disabled:` markers). |
| **System & Cleanup** | **Process Manager** | Searchable running process table with High-Resource badges and safe End Task. |
| **System & Cleanup** | **PC Cleaner** | Dry-run preview cleaner for User Temp, Windows Temp, Recycle Bin, Chrome/Edge/Brave caches, and Crash Dumps. |
| **System & Cleanup** | **Windows Tools** | 1-click launchers for Task Manager, Resource Monitor, Disk Cleanup, Services, Event Viewer, Device Manager, Power Options, Display, Graphics, Game Mode, Windows Update & Control Panel. |
| **System & Cleanup** | **Driver Information** | Real Windows signed driver inventory (`Win32_PnPSignedDriver`) for Display, Network, Audio, Storage, and USB devices. |
| **System & Cleanup** | **Laptop Optimization** | All **15 individual manual ON/OFF switches** with category filters, live `Current` vs `Recommended` values, and 1-click Optimize preview. |
| **Protection & Restore** | **Security Center** | Real **Microsoft Defender** status, Quick Scan, Signature Updates, Windows Firewall (Domain/Private/Public), Secure Boot, and Windows Update service status (never disables Defender). |
| **Protection & Restore** | **Restore Center** | Per-Laptop JSON Backup, **Diff-Before-Undo & External Drift Detection**, Selective Restore, plus **Windows System Restore Points** viewer & creator. |
| **Protection & Restore** | **Reports & History** | 100% read-only Deep Offline System Audit (NVMe SMART, SSD TRIM, Battery wear, Device Manager, Event Logs) with `.txt` export. |
| **Protection & Restore** | **Settings** | Dark/Light Fluent theme switcher, telemetry refresh interval (`1.5s` / `2.5s` / `5.0s`), Administrator status + Relaunch as Admin, and About info. |

</details>

---

## 15 Manual ON/OFF Settings

<details>
<summary><strong>CPU &amp; AC Power Plan (5 Tweaks)</strong> — Battery (DC) efficiency preserved</summary>

| Setting | What It Does | Impact |
|---|---|---|
| **CPU Idle C-States (AC)** | Keeps `IDLEDISABLE = 0` so idle cores sleep and **Intel Turbo Boost / AMD Precision Boost 2** hit peak gaming clocks without overheating. | `High` |
| **AC CPU Min 5% / Max 100%** | Clocks down cleanly at desktop idle (`5%`) while keeping full `100%` turbo unlocked under game load. | `High` |
| **AC Core Unparking (100%)** | Keeps all P-cores & E-cores unparked on AC power to eliminate core-wakeup micro-stutters. | `High` |
| **PCIe, Wi-Fi & USB AC Max Perf** | Disables AC PCIe ASPM, Wi-Fi power saving, and USB Selective Suspend to prevent mouse/audio/ping hiccups. | `Medium` |
| **Cool Mode *(Optional)*** | Sets AC `EPP = 20` & Efficient Aggressive Boost to drop thin-laptop CPU/SSD temps and fan noise. | `Thermal` |

</details>

<details>
<summary><strong>GPU &amp; Gaming Pipeline (5 Tweaks)</strong> — NVIDIA · AMD · Intel</summary>

| Setting | What It Does | Impact |
|---|---|---|
| **Hardware-Accelerated GPU Scheduling** | Sets `HwSchMode = 2` for lower GPU scheduling latency and DLSS/FSR Frame Generation support. | `High` |
| **Windowed Game Optimizations + VRR** | Enables `SwapEffectUpgradeEnable=1` + `VRROptimizeEnable=1` (flip-model cuts 1–2 frames of borderless lag). | `High` |
| **Keep Explorer Off dGPU VRAM** | Ensures `explorer.exe` stays on integrated graphics instead of wasting dedicated laptop GPU VRAM. | `High` |
| **Game Mode ON &amp; Xbox Game DVR OFF** | Prioritizes game threads and disables background video capture stealing GPU/CPU/VRAM. | `High` |
| **MMCSS Game Priority &amp; GPU TDR 8s** | Sets Games `GPU Priority=8`, `Priority=6`, `SFIO=High`, `NetworkThrottling=OFF`, and `TdrDelay=8s`. | `Medium` |

</details>

<details>
<summary><strong>Memory, SSD, Network, Cleanup &amp; Advanced (5 Tweaks)</strong></summary>

| Category | Setting | What It Does | Impact |
|---|---|---|---|
| **Memory &amp; SSD** | **System Managed Pagefile &amp; SSD TRIM** | Sets `PagingFiles = ?:\pagefile.sys` and ensures NVMe/SSD TRIM (`DisableDeleteNotify=0`) is active. | `High` |
| **Memory &amp; SSD** | **Memory Anti-Stutter (MMAgent)** | Keeps `MemoryCompression=ON` while turning `PageCombining` &amp; `ApplicationPreLaunch` OFF. | `High` |
| **Network** | **Low-Latency Network (Wi-Fi / Ethernet)** | Disables RSC &amp; Nagle's Algorithm (`TcpAckFrequency=1`, `TCPNoDelay=1`) and sets `1.1.1.1` / `8.8.8.8`. | `High` |
| **System &amp; Bloat** | **Telemetry, Widgets &amp; Orphaned Drivers** | Disables Widgets, Background Apps, Ad ID, telemetry services &amp; missing `.sys` Event 7000 entries (keeps OEM fan tools intact). | `Medium` |
| **Advanced** | **Disable VBS / Hypervisor *(Optional)*** | Optional CPU &amp; 1% low boost (`hypervisorlaunchtype off`). Security trade-off: turns off Memory Integrity &amp; pauses WSL2/Hyper-V VMs until restored. | `Caution` |

</details>

---

## Per-Laptop Backup & Diff-Before-Undo

> [!IMPORTANT]
> Before modifying your first setting, VoltOpt automatically snapshots **that exact PC's** original power plan, registry keys, pagefile, MMAgent flags, network adapter DNS/RSC/Nagle values, service startup types, and hypervisor state to `%LOCALAPPDATA%\VoltOpt\backup.json`, and records every value VoltOpt actually writes in `%LOCALAPPDATA%\VoltOpt\touched.json`.

### Live Diff Confirmation & External Drift Detection

Windows Updates, GPU driver installs, or OEM utilities can change system settings *after* your initial backup. Instead of blindly overwriting newer settings on Undo, VoltOpt compares **Live Windows State** vs **Saved Backup** vs **`touched.json`** and classifies every setting:

| Status Badge | Meaning | Default Selection |
|---|---|---|
| **VoltOpt** | Still matches the value VoltOpt applied—safe to revert to your backup. | **Checked** |
| **External Change** | Differs from backup *and* from what VoltOpt set (likely modified by Windows Update, a driver, or an OEM app). Shows `Now: X → Backup: Y` with a drift warning. | **Unchecked** *(opt-in)* |
| **Unchanged** | Already matches your original snapshot—no action needed. | *Disabled* |

---

## Verified Builds & Checksums (`v3.0.1`)

Every official release (`v2.1.2+`) is compiled directly on GitHub Actions (`windows-latest`), passes `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace`, and is cryptographically attested via **`actions/attest-build-provenance`**.

| Asset | SHA-256 (`v3.0.1`) |
|---|---|
| [`VoltOpt-v3.0.1-Universal.zip`](https://github.com/YounesBDz/voltopt/releases/download/v3.0.1/VoltOpt-v3.0.1-Universal.zip) | `8ebbbda625ef556d2f2126181e69b844f647591dc98ff7d650490af3a5a359f1` |
| [`voltopt.exe`](https://github.com/YounesBDz/voltopt/releases/download/v3.0.1/voltopt.exe) | `68241920300a2cb892822ec14093f02dabcc84bc18c06c648286424c3ac44021` |

Verify provenance & hash locally with GitHub CLI:

```powershell
gh attestation verify .\voltopt.exe --repo YounesBDz/voltopt
Get-FileHash .\voltopt.exe -Algorithm SHA256
```

> [!NOTE]
> See [SECURITY.md](SECURITY.md) for details on verifying official builds and why unsigned Rust/Tauri system utilities can occasionally trigger generic `!ml` heuristics.

---

## Build from Source

**Prerequisites:** Windows 10/11 (`x86_64`), [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`), Visual Studio C++ Build Tools.

```powershell
git clone https://github.com/YounesBDz/voltopt.git
cd voltopt
cargo fmt --check
cargo clippy --workspace -- -D warnings
cargo test --workspace
cargo build --release -p voltopt
```

The standalone portable executable is built at **`target/release/voltopt.exe`**.

---

## Documentation & Ecosystem

- **Companion App:** **[VoltCare](https://github.com/YounesBDz/voltcare)** — Complete 100% Offline Windows 11 PC Manager Alternative (Rust + Tauri v2)
- **Full Documentation / Wiki:** [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- **Project Info:** [CHANGELOG.md](CHANGELOG.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [MIT License](LICENSE)

---

<div align="center">

**Built with Rust & Tauri v2 by [YounesBDz](https://github.com/YounesBDz) · Licensed under [MIT](LICENSE)**  
If **VoltOpt** lowered your laptop temps, ping jitter, or boosted your 1% lows, consider giving the repo a **Star**!

</div>
