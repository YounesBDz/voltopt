# Changelog

All notable changes to **VoltOpt** are documented here.

## [v3.0.0] — Complete 20-Page Premium Windows PC & Gaming Suite

- **Dark & Light Fluent Design UI** with grouped 20-page sidebar navigation and original SVG visual assets in `ui/assets/` (logo, CPU/GPU/RAM/SSD/Network emblems, empty-state art).
- **Dashboard & Live Monitor:** Live CPU, GPU, RAM, Disk, Network RX/TX throughput, Temperature sensors, Uptime, Windows version, and 60-second Canvas charts.
- **Gaming Center:** Steam & Epic Games library detection, per-game profiles (`Balanced`, `Competitive`, `Quality`), and reversible **Gaming Mode** that restores temporary session changes on exit.
- **RAM Booster & Process Manager:** Total/Used/Available/Cached RAM breakdown, before/after comparison snapshot, and safe user-controlled app closing (protects critical Windows processes and preserves memory compression).
- **Real System Benchmarks:** Genuine CPU compute, 256 MiB memory copy bandwidth, and 32 MiB sequential disk write/read benchmarks with baseline comparison and persistent history (no fabricated FPS).
- **Hardware & System Centers:** Dedicated CPU, GPU, Thermal, Network, Storage Analyzer, Startup Manager, PC Cleaner, Windows Tools, Signed Driver Inventory, Laptop Optimization (all 15 reversible switches), Security Center (Defender + Firewall + Secure Boot), Restore Center (Per-Laptop Backup + Diff-Before-Undo + Windows System Restore Points), Reports & History, and Settings.

## [v2.1.4] — Diff-Before-Undo, External Drift Detection & Selective Restore

- **Pre-Undo Diff Confirmation Modal:** Clicking **Undo All** now opens a live `Current vs Backup` diff review instead of blindly overwriting settings.
- **External Drift Detection (`touched.json`):** VoltOpt tracks every setting value it actually writes alongside `backup.json`. Any setting modified later by a Windows Update, GPU driver install, or OEM utility is flagged as an **External Change** and left **unchecked by default** so Undo never silently clobbers newer values.
- **Inline Backup Diff & Change Audit:** Added a live audit view in the **Backup & Undo** tab with filters (*Changed Only*, *VoltOpt Only*, *External Drift*, *All Settings*) and selective per-setting restore.
- Added Rust unit tests covering `voltopt`, `external`, `unchanged`, and legacy backup classification.

## [v2.1.3] — Root Cargo Workspace & Clean Universal Scope

- Added root `Cargo.toml` workspace (`members = ["src-tauri"]`) and root `Cargo.lock` so `cargo-deny`, Dependabot, and `cargo build --release` work directly from the repository root.
- Removed third-party VPN (`HmaProVpn` / `HMA VPN Emergency Update`) entries from `optimizer.rs` so VoltOpt never alters unrelated third-party VPN services.

## [v2.1.2] — Verified Build Release

- Added `.github/workflows/release.yml` with `actions/attest-build-provenance` for GitHub Actions Verified Builds and automatic `SHA256SUMS.txt` generation.
- Removed redundant `homepage` key in `Cargo.toml` for zero Cargo/Clippy warnings.
- Updated repository URL to `https://github.com/YounesBDz/voltopt` with MIT license metadata and topics.

## [v2.1.1] — Embedded Author & GitHub Metadata

- Embedded `CompanyName: YounesBDz`, `ProductName: VoltOpt`, `Version`, and `LegalCopyright` with `https://github.com/YounesBDz/voltopt` directly inside `voltopt.exe` PE VersionInfo.
- Added clickable **`YounesBDz/voltopt`** GitHub button in the sidebar footer.
- Added SPDX/author headers across all Rust & UI source files and exported audit reports.
- Added **15 Individual Manual ON/OFF Switches** with descriptions, impact badges, category filters, per-switch loading spinners, and **Backup & Undo Center**.
- Rebranded to **VoltOpt** with custom glowing electric Flash icon and responsive UI (`760px+`).
