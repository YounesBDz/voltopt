<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt — Gaming Laptop Performance Suite" />
</a>

<h1>VoltOpt</h1>

<p><strong>100% Pure Rust Native Windows 10/11 gaming laptop optimizer (<code>egui</code> / <code>eframe</code>, zero WebView2).</strong><br />
Built specifically for gaming laptops — preserves Turbo Boost C-states, lowers thin-laptop thermals with Cool Mode, protects dGPU VRAM, verifies atomic backups before any change, and runs completely offline with zero background drain.</p>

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
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.1.0"><img src="https://img.shields.io/badge/release-v4.1.0-FACC15?style=flat&labelColor=121424" alt="v4.1.0" /></a>
  <a href="https://github.com/YounesBDz/voltopt/releases"><img src="https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&label=downloads&color=7C5CFF&labelColor=121424" alt="Total Downloads" /></a>
  <img src="https://img.shields.io/badge/UI-Pure%20Rust%20Native-38BDF8?style=flat&logo=rust&logoColor=white&labelColor=121424" alt="Pure Rust Native UI" />
  <img src="https://img.shields.io/badge/Built%20For-Gaming%20Laptops-22C55E?style=flat&labelColor=121424" alt="Built for Gaming Laptops" />
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat&logo=windows11&logoColor=white&labelColor=121424" alt="Windows 10/11" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B82F6?style=flat&labelColor=121424" alt="MIT License" /></a>
  <a href="https://github.com/YounesBDz/voltopt/actions"><img src="https://img.shields.io/badge/build-GitHub%20Attested-10B981?style=flat&logo=githubactions&logoColor=white&labelColor=121424" alt="Verified Build" /></a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/voltopt.exe"><strong>Direct Download: voltopt.exe</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v4.1.0"><strong>v4.1.0 Release &amp; Portable ZIP</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/latest/download/SHA256SUMS.txt"><strong>SHA256SUMS.txt</strong></a>
</p>

</div>

---

<div align="center">
  <img src="assets/app-preview-v4.png" width="100%" alt="VoltOpt v4.1.0 — Gaming Laptop Dashboard (Frameless Pure Rust UI)" />
  <br /><br />
  <img src="assets/app-tweaks-v4.png" width="100%" alt="VoltOpt v4.1.0 — 15 Reversible Laptop & PC Tweaks with Segmented Category Tabs & Live Terminal Dock" />
</div>

---

## Built Specifically for Gaming Laptops

Most generic Windows "FPS boosters" blindly copy desktop scripts that **hurt gaming laptops**: disabling CPU C-states kills Intel Turbo Boost / AMD Precision Boost 2 and drives thin-chassis temps past 95°C, forcing constant thermal throttling, while leaving heavy background agents draining your battery.

**VoltOpt is engineered laptop-first:**

- **Protects Laptop Turbo Boost (`IDLEDISABLE = 0`):** Keeps CPU idle C-states enabled so unused cores sleep cool while active gaming cores hit maximum single/multi-core boost clocks.
- **AC-Only Power Plan Tuning:** Applies performance tweaks strictly to **AC (plugged-in) power indices** (`powercfg /setacvalueindex`), keeping your battery profile untouched when unplugged.
- **Thin-Laptop Cool Mode *(optional)*:** Tunes AC Energy Performance Preference (`EPP = 20`) and Efficient Aggressive Boost to cut CPU temperatures by 6–12°C and quiet laptop fans without tanking frame pacing.
- **Keeps `explorer.exe` Off Dedicated Laptop VRAM:** Prevents Windows Explorer from waking or reserving VRAM on 4 GB / 6 GB / 8 GB laptop RTX/Radeon GPUs.
- **Leaves OEM Fan & MUX Utilities Untouched:** Disables Windows telemetry bloat while keeping Lenovo Vantage, MSI Center, ASUS Armoury Crate, Acer NitroSense, and Dell/HP thermal tools intact.
- **Zero Background Battery Drain (`0 Hz` Tray Sleep):** Pure native Rust binary with no WebView2 runtime, no background service, and `0 Hz` idle sleep when minimized to the System Tray.

---

## Safety First: Atomic Backup, Verified Rollback & Diff-Before-Undo

Before VoltOpt touches any registry key, power plan value, or service, it atomically writes and verifies two local files under `%LOCALAPPDATA%\VoltOpt\`:

1. **`backup.json`** captures your exact laptop's original AC power plan indices, GPU/DirectX preferences, Game DVR flags, pagefile config, MMAgent state, per-adapter DNS/RSC/Nagle values, touched service startup types, and hypervisor state. If backup creation or JSON read-back verification fails, **VoltOpt aborts immediately with zero system changes**.
2. **`touched.json`** records only the settings VoltOpt actually succeeded in modifying.

When you click **Review & Undo**, VoltOpt compares your live Windows state against `backup.json` and `touched.json`:

- **VoltOpt** (checked by default): still holds the value VoltOpt applied; safe to revert.
- **External Change** (unchecked by default): changed after your backup by Windows Update, a GPU driver, or your laptop's OEM utility. Shows `Now: X -> Backup: Y` so you decide whether to overwrite it.
- **Unchanged**: already matches your original snapshot.
- **Checked Rollback:** Every registry, `powercfg`, PowerShell, `netsh`, and `bcdedit` restore call is verified individually — failed operations are never counted as restored and remain flagged for review.

---

## What's Inside (`v4.1.0`)

- **Frameless Glassmorphic Pure Rust UI (`native-ui`):** Borderless Midnight Obsidian-Indigo floating shell built in Rust with `egui`/`eframe`, 28 local GPU-painted vector icons, top floating live CPU/RAM pill, sky-blue segmented category tabs, full-pill controls, bottom recessed monospace activity console, Dark & Light themes, confirmation modals, and Windows UI Automation accessibility roles.
- **Dashboard & Live Monitor:** Live CPU, NVIDIA/AMD/Intel GPU temp & P-state, RAM, System Disk, Network RX/TX, and 60-second dual-line performance history charts with a proportional gaming readiness ring.
- **Gaming Center:** Detects installed Steam and Epic Games libraries, stores validated per-game profiles (`Balanced`, `Competitive`, `Quality`), and runs a reversible Gaming Mode that restores temporary AC EPP & Game Mode settings when you stop it.
- **Safe RAM Booster & Process Manager:** Total, Used, Available, and Cached RAM breakdown with before/after snapshots and confirmation-guarded process closing. Protects critical Windows processes and `voltopt-native.exe`, and never disables Windows memory compression.
- **Real Benchmarks:** Runs genuine local CPU compute, 256 MiB memory copy bandwidth, and 32 MiB sequential disk write/read measurements with Baseline vs. Latest delta comparison and persistent history.
- **Hardware & System Centers:** Dedicated views for CPU & GPU (with dynamic laptop VRAM & thermal tips), Network (ping/jitter test + DNS flush), Storage (validated folder drill-down analyzer), reversible Startup Apps manager, allow-listed PC Junk Cleaner, Signed Driver Inventory, and all 16 Windows Tools (`taskmgr`, `resmon`, `cleanmgr`, `dxdiag`, `msconfig`, `services`, `eventvwr`, `devmgmt`, etc.).
- **Security & Restore Center:** Tri-state Windows Security overview (`ENABLED` / `DISABLED` / `UNKNOWN` — never falsely reports an unavailable query as Disabled), Defender Quick Scan & Signature Update, Atomic Backup/Export, Diff-Before-Undo, sanitized System Restore Points, and a read-only Deep Offline Audit exported to `.txt`.

<details>
<summary><strong>Inspect all 15 individual reversible laptop &amp; PC tweaks</strong></summary>

| Category | Setting | Laptop-Safe Summary |
|---|---|---|
| CPU & Power | CPU Idle C-States (AC) | Keeps `IDLEDISABLE=0` so idle cores sleep and laptop Turbo Boost / Precision Boost 2 hit peak clocks without overheating. |
| CPU & Power | AC CPU Min 5% / Max 100% | Low idle clocks at desktop for cool temps, full 100% turbo unlocked under load. |
| CPU & Power | AC Core Unparking (100%) | Prevents P-core/E-core wakeup micro-stutters on AC power while C-states keep idle cool. |
| CPU & Power | PCIe, Wi-Fi & USB AC Max Perf | Disables AC ASPM, Wi-Fi power saving, and USB Selective Suspend to stop mouse/audio/ping hiccups. |
| CPU & Power | Cool Mode *(optional)* | Sets AC `EPP=20` and Efficient Aggressive Boost to drop thin-laptop temps and fan noise. |
| GPU & Gaming | Hardware-Accelerated GPU Scheduling | Sets `HwSchMode=2` for lower scheduling latency and Frame Gen support. |
| GPU & Gaming | Windowed Game Optimizations + VRR | Enables `SwapEffectUpgradeEnable=1` and `VRROptimizeEnable=1` for 144Hz/240Hz laptop panels. |
| GPU & Gaming | Keep Explorer Off dGPU VRAM | Keeps `explorer.exe` on integrated graphics instead of dedicated laptop VRAM. |
| GPU & Gaming | Game Mode ON & Xbox Game DVR OFF | Prioritizes game threads and disables background capture overhead. |
| GPU & Gaming | MMCSS Game Priority & GPU TDR 8s | Tunes Games MMCSS priorities, disables network throttling, sets `TdrDelay=8s`. |
| Memory & SSD | System Managed Pagefile & SSD TRIM | Sets `PagingFiles=?:\\pagefile.sys` and ensures NVMe SSD TRIM is active. |
| Memory & SSD | Memory Anti-Stutter (MMAgent) | Keeps `MemoryCompression=ON` (crucial for 16 GB laptops) while disabling `PageCombining` and `ApplicationPreLaunch`. |
| Network | Low-Latency Network | Disables RSC and Nagle (`TcpAckFrequency=1`, `TCPNoDelay=1`) and sets `1.1.1.1` / `8.8.8.8`. |
| System & Bloat | Telemetry, Widgets & Orphaned Drivers | Disables Widgets, Background Apps, Ad ID, telemetry services, and missing `.sys` Event 7000 entries. Keeps OEM laptop fan tools untouched. |
| Advanced | Disable VBS / Hypervisor *(optional)* | Sets `hypervisorlaunchtype off`. Trade-off: disables Memory Integrity and pauses WSL2/Hyper-V until undone. |

</details>

---

## What VoltOpt Does NOT Do

- **No fake FPS counters.** Reading live in-game FPS requires an external graphics hook; VoltOpt measures real CPU, memory, and disk benchmarks instead of guessing.
- **No destructive C-state disabling.** Never breaks laptop Turbo Boost or triggers thermal throttling.
- **No antivirus tampering.** Never disables Microsoft Defender or Windows Firewall.
- **No silent errors.** Non-zero exit codes and failed registry writes are always surfaced honestly.

---

## Download & Verify (`v4.1.0`)

Every release is compiled on GitHub Actions (`windows-latest`), checked with `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (43 automated tests), and signed with `actions/attest-build-provenance`.

- **Latest Release (`voltopt.exe`, `VoltOpt-v4.1.0-Universal.zip`, `SHA256SUMS.txt`):** [VoltOpt Releases](https://github.com/YounesBDz/voltopt/releases/latest)

Verify locally with GitHub CLI and PowerShell:

```powershell
gh attestation verify .\voltopt.exe --repo YounesBDz/voltopt
Get-FileHash .\voltopt.exe -Algorithm SHA256
```

Administrator rights are only required when applying system-wide power, registry, network, or Restore Point changes. Monitoring, auditing, and benchmarking work in standard mode.

---

## Build From Source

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

## Docs & Links

- **Wiki:** [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- **Project:** [CHANGELOG.md](CHANGELOG.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [MIT License](LICENSE)
- **Companion projects:** [Pulse Capture](https://github.com/YounesBDz/pulse-capture) (Pure Rust zero-copy game recorder) · [VoltCare](https://github.com/YounesBDz/voltcare) (offline Windows 11 PC Manager).
