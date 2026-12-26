<div align="center">

<a href="https://github.com/YounesBDz/voltopt/releases/latest">
  <img src="assets/hero-banner.svg" width="100%" alt="VoltOpt" />
</a>

<h1>VoltOpt</h1>

<p><strong>Offline Windows 10/11 gaming and system optimizer built in Rust + Tauri v2.</strong><br />
Snapshots your machine before changing anything, checks for external drift before Undo, and runs with zero telemetry.</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/latest">
    <img src="assets/get-it-on-github.svg" height="48" alt="Get it on GitHub" />
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/VoltOpt-v3.1.2-Universal.zip">
    <img src="assets/download-zip.svg" height="48" alt="Download Portable ZIP" />
  </a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/tag/v3.1.2"><img src="https://img.shields.io/badge/release-v3.1.2-F59E0B?style=flat&labelColor=1E2235" alt="v3.1.2" /></a>
  <a href="https://github.com/YounesBDz/voltopt/releases"><img src="https://img.shields.io/github/downloads/YounesBDz/voltopt/total?style=flat&label=downloads&color=8B5CF6&labelColor=1E2235" alt="Total Downloads" /></a>
  <img src="https://img.shields.io/badge/Rust-Tauri%20v2-dea584?style=flat&logo=rust&logoColor=white&labelColor=1E2235" alt="Rust + Tauri v2" />
  <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=flat&logo=windows11&logoColor=white&labelColor=1E2235" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Offline-100%25-10B981?style=flat&labelColor=1E2235" alt="100% Offline" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3B82F6?style=flat&labelColor=1E2235" alt="MIT License" /></a>
  <a href="https://github.com/YounesBDz/voltopt/actions"><img src="https://img.shields.io/badge/build-GitHub%20Attested-10B981?style=flat&logo=githubactions&logoColor=white&labelColor=1E2235" alt="Verified Build" /></a>
</p>

<p>
  <a href="https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/voltopt.exe"><strong>Direct Download: voltopt.exe</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/VoltOpt-v3.1.2-Universal.zip"><strong>Portable ZIP (v3.1.2)</strong></a> ·
  <a href="https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/SHA256SUMS.txt"><strong>SHA256SUMS.txt</strong></a>
</p>

</div>

---

<div align="center">
  <img src="assets/app-preview-v3.jpg" width="100%" alt="VoltOpt v3.1.1 Dashboard Preview" />
</div>

---

## Why I built this

Most Windows "gaming optimizers" fall into two camps: one-way PowerShell scripts that silently break laptop Turbo Boost (for example by disabling CPU C-states), or ad-heavy utilities running background services you never asked for.

VoltOpt is a single portable `.exe` with no installer and no background daemon. It reads your actual hardware (Intel, AMD, NVIDIA), shows you every change before applying it, backs up your exact configuration first, and lets you roll back cleanly without clobbering settings changed later by Windows Update or a driver install.

---

## Safety first: Backup, Preview, and Diff-Before-Undo

Before VoltOpt touches a single registry key or power setting, it writes two local files under `%LOCALAPPDATA%\VoltOpt\`:

1. **`backup.json`** captures your machine's original AC power plan indices, GPU/DirectX preferences, Game DVR flags, pagefile config, MMAgent state, per-adapter DNS/RSC/Nagle values, touched service startup types, and hypervisor state.
2. **`touched.json`** records the exact values VoltOpt wrote.

When you click **Optimize for Gaming**, VoltOpt opens a preview of every pending change and explicitly flags trade-offs (like disabling VBS/Hypervisor, which is off by default because it disables Memory Integrity and pauses WSL2/Hyper-V).

When you click **Review & Undo**, VoltOpt compares your live Windows state against `backup.json` and `touched.json`:

- **VoltOpt** (checked by default): still holds the value VoltOpt applied; safe to revert.
- **External Change** (unchecked by default): changed after your backup by Windows Update, a GPU driver, or an OEM utility. Shows `Now: X -> Backup: Y` so you decide whether to overwrite it.
- **Unchanged**: already matches your original snapshot.

---

## What's inside (`v3.1.2`)

- **Dashboard & Live Monitor:** Live CPU, GPU, RAM, Disk, Network RX/TX, and sensor temperatures with 60-second interactive hover charts, proportional readiness ring with direct links to inactive tweaks, Dark and Light themes, and timestamped activity logs.
- **Gaming Center:** Detects installed Steam and Epic Games libraries, stores per-game profiles (`Balanced`, `Competitive`, `Quality`), and runs a temporary Gaming Mode that restores session changes when you turn it off.
- **Safe RAM Booster & Process Manager:** Displays Total, Used, Available, and Cached memory with before/after snapshots and lets you close heavy user apps. Never disables memory compression or touches protected Windows processes.
- **Real Benchmarks:** Runs local CPU compute, 256 MiB memory copy bandwidth, and 32 MiB sequential disk write/read measurements with baseline comparison and history.
- **Hardware & System Centers:** Dedicated views for CPU, GPU (with a hardware-matched VRAM/display guide), Thermals (including optional thin-laptop Cool Mode), Network (ping/jitter test + DNS flush), Storage (click-to-drill-down folder analyzer), reversible Startup Manager, dry-run PC Cleaner, Signed Driver Inventory, and Windows Tools.
- **Security & Restore Center:** Reads real Microsoft Defender, Firewall, Secure Boot, and Windows Update status (never disables Defender), alongside Per-Laptop Backup, Diff-Before-Undo, Windows System Restore Points, and a read-only Deep Offline Audit exported to `.txt`.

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
- **No background agent.** When you close the window, nothing stays running.

---

## Download & verify (`v3.1.2`)

Every release is compiled on GitHub Actions (`windows-latest`), checked with `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, and `cargo test --workspace`, and signed with `actions/attest-build-provenance`.

| Asset | SHA-256 (`v3.1.2`) |
|---|---|
| [`VoltOpt-v3.1.2-Universal.zip`](https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/VoltOpt-v3.1.2-Universal.zip) | `fe4f7f6663ad9299adc30faf276736e675fbfa60c00cf749e377335774ba7bbc` |
| [`voltopt.exe`](https://github.com/YounesBDz/voltopt/releases/download/v3.1.2/voltopt.exe) | `b7a93ede12befd659b8c0a598cb0bad1c7c5f4fc1f147e605884bd66328bfc7d` |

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
cargo clippy --workspace -- -D warnings
cargo test --workspace
cargo build --release -p voltopt
```

Output binary: `target/release/voltopt.exe`.

---

## Docs & links

- **Wiki:** [Home](docs/Home.md) · [All 15 Settings](docs/All-15-Settings-Explained.md) · [Backup & Undo](docs/Backup-and-Undo.md) · [GPU & VRAM Guide](docs/Gaming-Guide-by-GPU.md) · [FAQ](docs/FAQ-and-Troubleshooting.md)
- **Project:** [CHANGELOG.md](CHANGELOG.md) · [SECURITY.md](SECURITY.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [MIT License](LICENSE)
- **Companion project:** [VoltCare](https://github.com/YounesBDz/voltcare) — offline Windows 11 PC Manager alternative in Rust + Tauri v2.
