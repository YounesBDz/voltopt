<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt" />
</a>

<h1>VoltOpt</h1>

<p><strong>100% Pure Rust Native Windows 10/11 gaming and system optimizer (`egui` / `eframe`, zero WebView2).</strong><br />
Verifies an atomic backup before changing anything, checks for external drift before Undo, and runs completely offline with zero telemetry.</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest">
    <img src="assets/get-it-on-github.svg" height="48" alt="Get it on GitHub" />
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/voltopt.exe">
    <img src="assets/download-zip.svg" height="48" alt="Download Portable VoltOpt" />
  </a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.0.0"><img src="https://img.shields.io/badge/release-v4.0.0-F59E0B?style=flat&labelColor=1E2235" alt="v4.0.0" /></a>
  <a href="https://github.com/YounesBDz/voltopt/releases"><img src="https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&label=downloads&color=8B5CF6&labelColor=1E2235" alt="Total Downloads" /></a>
  <img src="https://img.shields.io/badge/UI-Pure%20Rust%20Native-dea584?style=flat&logo=rust&logoColor=white&labelColor=1E2235" alt="Pure Rust Native UI" />
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat&logo=windows11&logoColor=white&labelColor=1E2235" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Offline-100%25-10B981?style=flat&labelColor=1E2235" alt="100% Offline" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B82F6?style=flat&labelColor=1E2235" alt="MIT License" /></a>
  <a href="https://github.com/YounesBDz/voltopt/actions"><img src="https://img.shields.io/badge/build-GitHub%20Attested-10B981?style=flat&logo=githubactions&logoColor=white&labelColor=1E2235" alt="Verified Build" /></a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/voltopt.exe"><strong>Direct Download: voltopt.exe</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.0.0"><strong>v4.0.0 Release Notes & ZIP</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/SHA256SUMS.txt"><strong>SHA256SUMS.txt</strong></a>
</p>

</div>

---

<div align="center">
  <img src="assets/app-preview-v3.jpg" width="100%" alt="VoltOpt Dashboard Preview" />
</div>

---

## Why I built this

Most Windows "gaming optimizers" fall into two camps: one-way PowerShell scripts that silently break laptop Turbo Boost (for example by disabling CPU C-states), or ad-heavy utilities running background services you never asked for.

VoltOpt is a single portable native Rust `.exe` with no installer, no WebView2 runtime, and no hidden telemetry daemon. It reads your actual hardware (Intel, AMD, NVIDIA), verifies an atomic backup snapshot before changing a single setting, reports every command exit status honestly, and lets you roll back cleanly without clobbering changes made later by Windows Update or a GPU driver install.

---

## Safety first: Atomic Backup, Verified Rollback & Diff-Before-Undo

Before VoltOpt touches any registry key, power plan value, or service, it atomically writes and verifies two local files under `%LOCALAPPDATA%\VoltOpt\`:

1. **`backup.json`** captures your machine's original AC power plan indices, GPU/DirectX preferences, Game DVR flags, pagefile config, MMAgent state, per-adapter DNS/RSC/Nagle values, touched service startup types, and hypervisor state. If backup creation or JSON read-back verification fails, **VoltOpt aborts immediately with zero system changes**.
2. **`touched.json`** records only the settings VoltOpt actually succeeded in modifying.

When you click **Review & Undo**, VoltOpt compares your live Windows state against `backup.json` and `touched.json`:

- **VoltOpt** (checked by default): still holds the value VoltOpt applied; safe to revert.
- **External Change** (unchecked by default): changed after your backup by Windows Update, a GPU driver, or an OEM utility. Shows `Now: X -> Backup: Y` so you decide whether to overwrite it.
- **Unchanged**: already matches your original snapshot.
- **Checked Rollback:** Every registry, `powercfg`, PowerShell, `netsh`, and `bcdedit` restore call is checked individually — failed operations are never counted as restored and remain flagged for review.

---

## What's inside (`v4.0.0`)

- **Pure Rust Native Desktop UI (`native-ui`):** Built directly in Rust with `egui`/`eframe`, 28 local GPU-painted vector icons, Dark Graphite & Crisp Light themes, overlap-proof responsive layouts, AccessKit/Windows UI Automation accessibility roles, confirmation modals for destructive actions, and `0 Hz` repaint sleep when minimized to the System Tray.
- **Dashboard & Live Monitor:** Live CPU, GPU, RAM, Disk, Network RX/TX, and sensor temperatures with 60-second dual-line charts, proportional readiness ring, timestamped activity reports, and quick Gaming Mode controls.
- **Gaming Center:** Detects installed Steam and Epic Games libraries, stores validated per-game profiles (`Balanced`, `Competitive`, `Quality`), and runs a reversible Gaming Mode that restores temporary session changes on exit.
- **Safe RAM Booster & Process Manager:** Displays Total, Used, Available, and Cached memory with before/after snapshots and confirmation-guarded process closing. Protects critical Windows processes and `voltopt-native.exe`, and never disables Windows memory compression.
- **Real Benchmarks:** Runs local CPU compute, 256 MiB memory bandwidth, and 32 MiB sequential disk write/read measurements with Baseline vs. Latest delta comparison and persistent history.
- **Hardware & System Centers:** Dedicated views for CPU & GPU, Network (ping/jitter test + DNS flush), Storage (validated folder drill-down analyzer), reversible Startup Apps manager, allow-listed PC Junk Cleaner, Signed Driver Inventory, and all 16 Windows Tools (`taskmgr`, `resmon`, `cleanmgr`, `dxdiag`, `msconfig`, `services`, `eventvwr`, `devmgmt`, etc.).
- **Security & Restore Center:** Tri-state Windows Security overview (`ENABLED` / `DISABLED` / `UNKNOWN` — never reports an unavailable probe as Disabled), Defender Quick Scan & Signature Update, Atomic Backup/Export, Diff-Before-Undo, sanitized System Restore Points, and a read-only Deep Offline Audit exported to `.txt`.

<details>
<summary><strong>Inspect all 15 individual reversible ON/OFF tweaks</strong></summary>

| Category | Setting | Summary |
|---|---|---|
| CPU & Power | CPU Idle C-States (AC) | Keeps `IDLEDISABLE=0` so idle cores sleep and Turbo Boost / Precision Boost 2 hit peak clocks. |
| CPU & Power | AC CPU Min 5% / Max 100% | Low idle clocks at desktop, full turbo under load. |
| CPU & Power | AC Core Unparking (100%) | Prevents core-wakeup stutters on plugged-in power. |
| CPU & Power | PCIe, Wi-Fi & USB AC Max Perf | Disables AC ASPM, Wi-Fi power saving, and USB Selective Suspend. |
| CPU & Power | Cool Mode *(optional)* | Sets AC `EPP=20` and Efficient Aggressive Boost to lower thin-laptop temps. |
| GPU & Gaming | Hardware-Accelerated GPU Scheduling | Sets `HwSchMode=2` for lower scheduling latency and Frame Gen support. |
| GPU & Gaming | Windowed Game Optimizations + VRR | Enables `SwapEffectUpgradeEnable=1` and `VRROptimizeEnable=1`. |
| GPU & Gaming | Keep Explorer Off dGPU VRAM | Keeps `explorer.exe` on integrated graphics instead of dedicated VRAM. |
| GPU & Gaming | Game Mode ON & Xbox Game DVR OFF | Prioritizes game threads and disables background capture overhead. |
| GPU & Gaming | MMCSS Game Priority & GPU TDR 8s | Tunes Games MMCSS priorities, disables network throttling, sets `TdrDelay=8s`. |
| Memory & SSD | System Managed Pagefile & SSD TRIM | Sets `PagingFiles=?:\\pagefile.sys` and ensures NVMe/SSD TRIM is active. |
| Memory & SSD | Memory Anti-Stutter (MMAgent) | Keeps `MemoryCompression=ON` while disabling `PageCombining` and `ApplicationPreLaunch`. |
| Network | Low-Latency Network | Disables RSC and Nagle (`TcpAckFrequency=1`, `TCPNoDelay=1`) and sets `1.1.1.1` / `8.8.8.8`. |
| System & Bloat | Telemetry, Widgets & Orphaned Drivers | Disables Widgets, Background Apps, Ad ID, telemetry services, and missing `.sys` Event 7000 entries. Keeps OEM fan tools untouched. |
| Advanced | Disable VBS / Hypervisor *(optional)* | Sets `hypervisorlaunchtype off`. Trade-off: disables Memory Integrity and pauses WSL2/Hyper-V until undone. |

</details>

---

## What VoltOpt does NOT do

- **No fake FPS counters.** Reading live in-game FPS requires an external graphics hook (like PresentMon or RTSS); VoltOpt measures real CPU, memory, and disk benchmarks instead of guessing.
- **No guaranteed FPS claims.** Results depend on your hardware, thermals, and whether a game is CPU- or GPU-bound.
- **No antivirus tampering.** VoltOpt never disables Microsoft Defender or Windows Firewall.
- **No silent errors.** Non-zero process exit codes and failed registry writes are always surfaced — never hidden as success.

---

## Download & verify (`v4.0.0`)

Every release is compiled on GitHub Actions (`windows-latest`), verified with `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (43 automated tests), and signed with `actions/attest-build-provenance`.

Check the latest release page for `voltopt.exe`, `VoltOpt-v4.0.0-Universal.zip`, and `SHA256SUMS.txt`:
- [VoltOpt Releases](https://github.com/YounesBDz/voltopt/releases/latest)

Verify locally with GitHub CLI and PowerShell:

```powershell
gh attestation verify .\voltopt.exe --repo YounesBDz/voltopt
Get-FileHash .\voltopt.exe -Algorithm SHA256
```

Administrator rights are only required when applying system-wide power, registry, network, or Restore Point changes. Monitoring, auditing, and benchmarking work in standard mode.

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

Output binary: `target/release/voltopt-native.exe` (Pure Rust Native UI).
*(The legacy Tauri v2 WebView2 crate also remains available in `src-tauri/` via `cargo build --release -p voltopt`.)*

---

## Docs & links

- **Wiki:** [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- **Project:** [CHANGELOG.md](CHANGELOG.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [MIT License](LICENSE)
- **Companion projects:** [Pulse Capture](https://github.com/YounesBDz/pulse-capture) (Pure Rust zero-copy game recorder) · [VoltCare](https://github.com/YounesBDz/voltcare) (offline Windows 11 PC Manager).
