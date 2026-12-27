<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt" />
</a>

<h1>VoltOpt</h1>

<p>Offline Windows 10/11 optimizer for gaming laptops, written in Rust with <code>egui</code> and <code>eframe</code>.<br />
Keeps CPU idle C-states on for Turbo Boost, tunes AC power settings without touching battery mode, saves a verified backup before any change, and runs with no background service.</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest"><img src="assets/get-it-on-github.svg" height="48" alt="Get it on GitHub" /></a>
  &nbsp;&nbsp;
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/voltopt.exe"><img src="assets/download-zip.svg" height="48" alt="Download Portable VoltOpt" /></a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.1.0"><img src="assets/badges/release.svg" alt="v4.1.0" /></a>
  <a href="https://github.com/YounesBDz/voltopt/releases"><img src="https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&label=downloads&color=7C5CFF&labelColor=121424" height="22" alt="Total Downloads" /></a>
  <img src="assets/badges/ui.svg" alt="Pure Rust Native UI" />
  <img src="assets/badges/laptop.svg" alt="Built for Gaming Laptops" />
  <img src="assets/badges/windows.svg" alt="Windows 10/11" />
  <a href="LICENSE"><img src="assets/badges/license.svg" alt="MIT License" /></a>
  <a href="https://github.com/YounesBDz/voltopt/actions"><img src="assets/badges/verified.svg" alt="Verified Build" /></a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/voltopt.exe"><strong>Direct Download: voltopt.exe</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.1.0"><strong>v4.1.0 Release &amp; Portable ZIP</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/SHA256SUMS.txt"><strong>SHA256SUMS.txt</strong></a>
</p>

</div>

---

<div align="center">
  <img src="assets/app-preview-v4.png" width="100%" alt="VoltOpt v4.1.0 Dashboard" />
  <br /><br />
  <img src="assets/app-tweaks-v4.png" width="100%" alt="VoltOpt v4.1.0 Laptop and PC Tweaks" />
</div>

---

## Why it works on gaming laptops

Most Windows tuning scripts copy desktop tweaks that break gaming laptops. Disabling CPU C-states stops Intel Turbo Boost and AMD Precision Boost 2 from reaching full clocks and pushes thin laptops past 95°C into thermal throttling, while background utility agents sit in memory draining the battery.

VoltOpt focuses on what gaming laptops actually need:

- Keeps CPU idle C-states enabled (`IDLEDISABLE = 0`) so idle cores stay cool and active cores hit peak boost clocks.
- Changes AC (plugged-in) power indices only (`powercfg /setacvalueindex`), leaving your unplugged battery settings alone.
- Includes an optional Cool Mode that sets AC Energy Performance Preference (`EPP = 20`) and Efficient Aggressive Boost to drop CPU temps by 6–12°C and quiet the fans.
- Keeps `explorer.exe` off dedicated laptop GPU memory, which helps on 4 GB, 6 GB, and 8 GB GPUs.
- Leaves OEM fan and MUX utilities (Lenovo Vantage, MSI Center, ASUS Armoury Crate, Acer NitroSense, Dell and HP tools) untouched while disabling Windows telemetry bloat.
- Runs as a single native Rust executable with no WebView2 runtime, no background service, and 0 Hz idle sleep when minimized to the system tray.

---

## Backups and undo

Before changing any registry key, power setting, or service, VoltOpt writes and verifies two files in `%LOCALAPPDATA%\VoltOpt\`:

1. `backup.json` stores your machine's original AC power indices, GPU and DirectX preferences, Game DVR flags, pagefile settings, MMAgent state, per-adapter DNS/RSC/Nagle values, service startup types, and hypervisor state. If creating or reading back the backup fails, VoltOpt stops without changing anything.
2. `touched.json` records only the settings VoltOpt actually succeeded in changing.

Clicking **Review & Undo** compares live Windows values against `backup.json` and `touched.json`:

- **VoltOpt** (checked by default): still holds the value VoltOpt wrote and can be reverted safely.
- **External Change** (unchecked by default): changed later by Windows Update, a GPU driver, or an OEM utility. Shows `Now: X -> Backup: Y` so you choose whether to overwrite it.
- **Unchanged**: already matches your original snapshot.

During restore, every registry, `powercfg`, PowerShell, `netsh`, and `bcdedit` call is checked individually. Anything that fails stays flagged instead of being counted as restored.

---

## What is included in v4.1.0

- Native Rust interface (`native-ui`) using `egui` and `eframe`, with a frameless dark/light window, 28 local vector icons, segmented category tabs, confirmation dialogs for destructive actions, a live activity log at the bottom, and Windows UI Automation labels.
- Live Dashboard and Monitor showing CPU, NVIDIA/AMD/Intel GPU temperature and P-state, RAM, disk space, network RX/TX, a 60-second dual-line history graph, and a readiness score ring.
- Gaming Center that scans Steam and Epic Games libraries, saves per-game profiles (`Balanced`, `Competitive`, `Quality`), and runs a reversible Gaming Mode that restores temporary AC EPP and Game Mode changes on exit.
- RAM Booster and Process Manager showing Total, Used, Available, and Cached memory with before/after snapshots and confirmation before closing user apps. Critical Windows processes and `voltopt-native.exe` are protected, and Windows memory compression stays on.
- Local CPU compute, 256 MiB memory copy, and 32 MiB sequential disk read/write benchmarks with baseline comparison and saved history.
- Hardware and system tools: CPU and GPU specs with VRAM/thermal guidance, ping/jitter test and DNS flush, drill-down Storage Analyzer, reversible Startup Apps toggles, dry-run Junk Cleaner with category validation, Signed Driver Inventory, and 16 built-in Windows utilities (`taskmgr`, `resmon`, `cleanmgr`, `dxdiag`, `msconfig`, `services`, `eventvwr`, `devmgmt`, and more).
- Security and Restore views showing Microsoft Defender, Firewall, Secure Boot, and Windows Update status as `ENABLED`, `DISABLED`, or `UNKNOWN` (failed queries are never shown as disabled), along with Defender Quick Scan, signature updates, backup export, Windows System Restore Points, and a read-only Deep Offline Audit saved to `.txt`.

<details>
<summary><strong>All 15 reversible tweaks</strong></summary>

| Category | Setting | What it changes |
|---|---|---|
| CPU & Power | CPU Idle C-States (AC) | Keeps `IDLEDISABLE=0` so idle cores sleep and Turbo Boost / Precision Boost 2 reach full clocks without overheating. |
| CPU & Power | AC CPU Min 5% / Max 100% | Low idle clocks at the desktop, full 100% boost under load. |
| CPU & Power | AC Core Unparking (100%) | Keeps cores unparked on AC power to reduce wakeup stutters while C-states keep idle cool. |
| CPU & Power | PCIe, Wi-Fi & USB AC Max Perf | Turns off AC ASPM, Wi-Fi power saving, and USB Selective Suspend to prevent mouse, audio, and ping hiccups. |
| CPU & Power | Cool Mode *(optional)* | Sets AC `EPP=20` and Efficient Aggressive Boost to lower temperatures and fan noise on thin laptops. |
| GPU & Gaming | Hardware-Accelerated GPU Scheduling | Sets `HwSchMode=2` for lower scheduling latency and Frame Generation support. |
| GPU & Gaming | Windowed Game Optimizations + VRR | Enables `SwapEffectUpgradeEnable=1` and `VRROptimizeEnable=1` for 144 Hz / 240 Hz displays. |
| GPU & Gaming | Keep Explorer Off dGPU VRAM | Keeps `explorer.exe` on integrated graphics instead of dedicated VRAM. |
| GPU & Gaming | Game Mode ON & Xbox Game DVR OFF | Prioritizes game threads and disables background capture overhead. |
| GPU & Gaming | MMCSS Game Priority & GPU TDR 8s | Tunes Games MMCSS priorities, turns off network throttling, and sets `TdrDelay=8s`. |
| Memory & SSD | System Managed Pagefile & SSD TRIM | Sets `PagingFiles=?:\\pagefile.sys` and confirms NVMe/SSD TRIM is active. |
| Memory & SSD | Memory Anti-Stutter (MMAgent) | Keeps `MemoryCompression=ON` (helpful on 16 GB laptops) while turning off `PageCombining` and `ApplicationPreLaunch`. |
| Network | Low-Latency Network | Turns off RSC and Nagle (`TcpAckFrequency=1`, `TCPNoDelay=1`) and sets `1.1.1.1` / `8.8.8.8`. |
| System & Bloat | Telemetry, Widgets & Orphaned Drivers | Disables Widgets, Background Apps, Ad ID, telemetry services, and missing `.sys` Event 7000 entries. Leaves OEM fan tools alone. |
| Advanced | Disable VBS / Hypervisor *(optional)* | Sets `hypervisorlaunchtype off`. Trade-off: disables Memory Integrity and pauses WSL2/Hyper-V until undone. |

</details>

---

## What VoltOpt does not do

- No fake FPS counters. Reading live in-game FPS requires an external graphics hook, so VoltOpt runs local CPU, memory, and disk benchmarks instead.
- No disabling CPU C-states. Laptop Turbo Boost and thermal management stay intact.
- No antivirus tampering. Microsoft Defender and Windows Firewall are never disabled.
- No silent failures. Non-zero exit codes and failed registry writes are reported directly.

---

## Download and verify (v4.1.0)

Releases are built on GitHub Actions (`windows-latest`), tested with `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (43 tests), and signed with `actions/attest-build-provenance`.

- Latest release (`voltopt.exe`, `VoltOpt-v4.1.0-Universal.zip`, `SHA256SUMS.txt`): [VoltOpt Releases](https://github.com/YounesBDz/voltopt/releases/latest)

Verify a download with GitHub CLI and PowerShell:

```powershell
gh attestation verify .\voltopt.exe --repo YounesBDz/voltopt
Get-FileHash .\voltopt.exe -Algorithm SHA256
```

Administrator rights are only needed when applying system-wide power, registry, network, or Restore Point changes. Monitoring, auditing, and benchmarking work in standard user mode.

---

## Build from source

Requires Windows 10/11 (`x86_64`), [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`), and Visual Studio C++ Build Tools.

```powershell
git clone https://github.com/YounesBDz/voltopt.git
cd voltopt
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p voltopt-native
```

The native binary is written to `target/release/voltopt-native.exe`. The legacy Tauri v2 crate is still in `src-tauri/` (`cargo build --release -p voltopt`).

---

## Docs and links

- Wiki: [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- Project: [CHANGELOG.md](CHANGELOG.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [MIT License](LICENSE)
- Other tools: [Pulse Capture](https://github.com/YounesBDz/pulse-capture) (Pure Rust game recorder) · [VoltCare](https://github.com/YounesBDz/voltcare) (offline Windows 11 PC manager).
