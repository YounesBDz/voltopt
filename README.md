<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt — Universal Offline Laptop Gaming Optimizer" />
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

[Preview](#interface-preview) · [Why VoltOpt](#why-voltopt) · [20 Pages](#core-highlights) · [15 Manual Tweaks](#15-manual-onoff-settings) · [Diff-Before-Undo](#per-laptop-backup--diff-before-undo) · [Security & Checksums](#verified-builds--checksums-v300) · [Build](#build-from-source) · [Wiki](docs/Home.md)

</div>

---

## Interface Preview

<div align="center">
  <img src="assets/app-preview.svg" width="100%" alt="VoltOpt Live Telemetry Dashboard and Manual Gaming Controls" />
</div>

<br />

> [!TIP]
> **Zero installation. Zero background daemon. Zero internet required.**  
> Run `voltopt.exe` directly from any folder or USB drive—your laptop's exact baseline is automatically snapshotted before a single setting changes.

---

## Why VoltOpt?

Most Windows "optimizers" are either blind one-way PowerShell scripts that break laptop Turbo Boost (by disabling CPU C-states!) or bloated apps packed with ads and telemetry. **VoltOpt** is engineered specifically for **modern Windows laptops**:

| Capability | **VoltOpt** | One-Way Tweaker Scripts | Ad-Heavy "PC Boosters" |
|---|:---:|:---:|:---:|
| **100% Offline & Zero Telemetry** | Yes | Sometimes | No |
| **Safe for Laptop Turbo Boost (C-States ON)** | Yes | Often Broken | No |
| **Works on Any Brand, CPU & GPU** | Intel · AMD · NVIDIA | Generic | Generic |
| **15 Individual Manual ON/OFF Switches** | Yes (with live state) | No | Paywalled |
| **Automatic Per-Laptop Backup & Selective Undo** | Exact JSON Snapshot | No / Partial | Partial |
| **Diff-Before-Undo & External Drift Detection** | Yes (Protects Updates) | No | No |
| **Preserves OEM Fan & Thermal Control** | Always | Often Breaks | Sometimes |
| **Open-Source + Verified GitHub Actions Build** | MIT + Provenance | Unverified | Closed Source |

---

## Core Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>Universal Hardware Auto-Detection</h3>
      <p>Automatically detects your laptop manufacturer/model, CPU vendor &amp; core layout (<strong>Intel Core / Hybrid P+E</strong> &amp; <strong>AMD Ryzen Mobile</strong>), dedicated &amp; integrated GPUs (<strong>NVIDIA, AMD Radeon, Intel Arc/UHD</strong>), accurate VRAM size, Single vs Dual-Channel RAM, display refresh rate, and active Wi-Fi/Ethernet adapters.</p>
    </td>
    <td width="50%" valign="top">
      <h3>15 Individual Manual ON/OFF Tweaks</h3>
      <p>Every optimization has its own live <strong>ON/OFF toggle switch</strong>, category filter, impact pill, plain-English description, and real-time <code>Now</code> vs <code>Rec</code> readout—plus a 1-click <strong>Apply Best Gaming</strong> button with responsive loading spinners and toast notifications.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Diff-Before-Undo &amp; Drift Protection</h3>
      <p>Never blindly overwrite a newer setting. Before restoring, VoltOpt shows a live <strong>Current vs Backup diff</strong>, tracks what it actually touched (<code>touched.json</code>), and flags <strong>External Changes</strong> (Windows Updates, GPU drivers, OEM apps) unchecked by default so you choose exactly what to revert.</p>
    </td>
    <td width="50%" valign="top">
      <h3>Selective Per-Setting Restore &amp; Audit</h3>
      <p>Every Undo doubles as a transparent <strong>Change Audit</strong>: filter by <em>Changed Only</em>, <em>VoltOpt Only</em>, <em>External Drift</em>, or <em>All Settings</em>, inspect exact <code>Now → Backup</code> values, and check only the individual tweaks you want to roll back.</p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Live Telemetry &amp; Deep Offline Audit</h3>
      <p>Monitor live CPU load/clocks, NVIDIA GPU temp/VRAM/wattage (plus AMD/Intel display &amp; VRAM readout), RAM pressure, and on-demand Router / <code>1.1.1.1</code> / <code>8.8.8.8</code> ping &amp; jitter. Run a 100% read-only <strong>Full Audit</strong> (NVMe SMART, SSD TRIM, Battery wear, Device Manager, Event Logs) and export to <code>.txt</code>.</p>
    </td>
    <td width="50%" valign="top">
      <h3>Auto-Tailored Gaming Guide</h3>
      <p>No generic advice—VoltOpt generates a custom guide matched to <em>your</em> laptop: <strong>NVIDIA Control Panel</strong> vs <strong>AMD Adrenalin</strong> vs <strong>Intel Graphics</strong> settings, texture recommendations by exact VRAM tier (<code>4 GB</code> / <code>6 GB</code> / <code>8 GB</code> / <code>12+ GB</code>), and FPS caps matched to your display Hz.</p>
    </td>
  </tr>
</table>

---

## 15 Manual ON/OFF Settings

Click any category below to inspect every reversible tweak inside VoltOpt:

<details open>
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
| **Advanced** | **Disable VBS / Hypervisor *(Optional)*** | Optional +5–12% CPU &amp; 1% low FPS boost (`hypervisorlaunchtype off`). Pauses WSL2/Hyper-V VMs until toggled OFF. | `Caution` |

</details>

---

## Per-Laptop Backup & Diff-Before-Undo

> [!IMPORTANT]
> Before modifying your first setting, VoltOpt automatically snapshots **that exact laptop's** original power plan, registry keys, pagefile, MMAgent flags, network adapter DNS/RSC/Nagle values, service startup types, and hypervisor state to `%LOCALAPPDATA%\VoltOpt\backup.json`, and records every value VoltOpt actually writes in `%LOCALAPPDATA%\VoltOpt\touched.json`.

### Live Diff Confirmation & External Drift Detection

Windows Updates, GPU driver installs, or OEM utilities can change system settings *after* your initial backup. Instead of blindly overwriting newer settings on Undo, VoltOpt compares **Live Windows State** vs **Saved Backup** vs **`touched.json`** and classifies every setting:

| Status Badge | Meaning | Default Selection |
|---|---|---|
| **Changed by VoltOpt** | Still matches the value VoltOpt applied—safe to revert to your backup. | **Checked** |
| **External Change** | Differs from backup *and* from what VoltOpt set (likely modified by Windows Update, a driver, or an OEM app). Shows `Now: X → Backup: Y` with a drift warning. | **Unchecked** *(opt-in)* |
| **Unchanged** | Already matches your original snapshot—no action needed. | *Disabled* |

From the **Backup & Undo** tab (or the **Pre-Undo Confirmation Modal**), you can:
- **Inspect the Change Audit** — Filter by *Changed Only*, *VoltOpt Only*, *External Drift*, or *All Settings* to see every single thing VoltOpt actually touched.
- **Selective Per-Setting Restore** — Check or uncheck individual settings before restoring (with quick presets: *VoltOpt Only*, *All Changed*, *None*).
- **Save Backup Now / Export `.JSON`** — Capture a fresh baseline or save a portable copy next to `voltopt.exe`.

---

## Verified Builds & Checksums (`v3.0.1`)

Every official release (`v2.1.2+`) is compiled directly on GitHub Actions (`windows-latest`), passes `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace`, and is cryptographically attested via **`actions/attest-build-provenance`**.

Download `voltopt.exe`, `VoltOpt-v3.0.1-Universal.zip`, and `SHA256SUMS.txt` from the [v3.0.1 Release page](https://github.com/YounesBDz/voltopt/releases/tag/v3.0.1), and verify provenance & hash locally with GitHub CLI:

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
cargo clippy --workspace -- -D warnings
cargo build --release -p voltopt
```

The standalone portable executable is built at **`target/release/voltopt.exe`**.

---

## Documentation & Community

- **Full Documentation / Wiki:** [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- **Project Info:** [CHANGELOG.md](CHANGELOG.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [MIT License](LICENSE)

---

<div align="center">

**Built with Rust & Tauri v2 by [YounesBDz](https://github.com/YounesBDz) · Licensed under [MIT](LICENSE)**  
If **VoltOpt** lowered your laptop temps, ping jitter, or boosted your 1% lows, consider giving the repo a **Star**!

</div>
