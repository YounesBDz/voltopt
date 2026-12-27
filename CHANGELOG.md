# Changelog

All notable changes to **VoltOpt** are documented here.

## [v4.1.0] — Frameless Glassmorphic Laptop Performance Suite UI

- **Borderless Frameless Window & Custom Top Chrome:** Added native drag, double-click maximize, 8-edge resize handles, minimal right-side window controls (`—` / `□` / `✕`), and a floating top live CPU/RAM telemetry pill with quick `Light`/`Dark` and `Refresh` controls.
- **Midnight Obsidian-Indigo Floating Shell:** Detached rounded floating sidebar (`18px` radius) featuring the official VoltOpt lightning logo + white/gold wordmark (`LAPTOP PERFORMANCE SUITE`), paired with a detached rounded main panel, bold view headings + subtitles, and zero header/row overlap across all 18 views.
- **Modern Pill Controls, Segmented Tabs & Activity Terminal Dock:** Added a sky-blue segmented category tab bar on Laptop & PC Tweaks, full-pill gradient/outlined/coral-red buttons with pointer cursors and keyboard focus rings, structured data table headers on Junk Cleaner & Drivers, and a pinned bottom recessed monospace activity console (`[HH:MM:SS] [Module] ...`) paired with a coral-red **Review & Undo** pill.
- **Updated Laptop-Focused Documentation & Live Screenshots:** Refreshed `README.md` with real `v4.1.0` Dashboard and Laptop Tweaks captures (`assets/app-preview-v4.png`, `assets/app-tweaks-v4.png`) highlighting AC-only power tuning, C-state Turbo Boost protection, Cool Mode, and dGPU VRAM savings.

## [v4.0.0] — Pure Rust Native UI (`egui` / `eframe`), Safety Audit & 43 Automated Tests

- **100% Pure Rust Native UI (`native-ui`):** Built a zero-WebView2 native desktop interface using `egui`/`eframe` with 28 local GPU-painted vector icons, Dark Graphite & Crisp Light themes, overlap-proof responsive layouts, AccessKit/Windows UI Automation roles, confirmation modals for destructive actions, and `0 Hz` repaint sleep when hidden in the System Tray.
- **Strict Process Exit-Code Enforcement (`system.rs`):** Fixed `run_hidden()` via `evaluate_process_output()` so non-zero exit codes are never treated as success when stdout contains text.
- **Atomic Verified Backups & Hard Abort (`optimizer.rs`):** Backup snapshots are written atomically (`.json.tmp` → JSON verification → rename → re-verify). Both `apply_gaming_optimizations()` and `toggle_single_setting()` abort with zero system mutations if backup creation or verification fails.
- **Checked Rollback & Accurate Reporting (`optimizer.rs`):** Refactored `undo_gaming_optimizations()` onto testable `RestoreOps` + `execute_backup_restore()`: every registry, `powercfg`, PowerShell, `netsh`, and `bcdedit` result is checked; failed operations never increment restored counts or clear failed `touched.json` keys.
- **Tri-State Windows Security (`suite.rs`, `native-ui`, `ui`):** Replaced ambiguous `bool` flags with `Option<bool>` + `probe_error` so unavailable security queries display `UNKNOWN` instead of falsely reporting `DISABLED`.
- **Hardened Validation & Bug Fixes:** Added cleaner category allow-listing, storage path validation, PowerShell metacharacter sanitization for restore points, `voltopt-native.exe` process protection, `dxdiag`/`msconfig` Windows tools, fixed Defender signature update command (`update_defs`), fixed Benchmark Before/After ordering, and added `try/catch` guards to all Tauri frontend `invoke()` handlers.
- **Automated Test Suite & UIA Verification:** Added 43 workspace unit/integration tests (`cargo test --workspace`) covering exit codes, backup failures, mocked partial undo failures, security tri-state parsing, validation guards, settings persistence, and real benchmarks, plus a live Windows UI Automation test script (`scripts/test_uia.ps1`).

## [v3.1.2] — HiDPI Chart Fix, Flexible Window Sizing & Clean Navigation

- **Fixed Performance History Chart Aspect Ratio & HiDPI Rendering:** Dynamically syncs canvas internal pixel dimensions to container size and `devicePixelRatio` on draw and window resize — eliminating stretched labels and blurry curves across all resolutions and DPI scales (100%, 125%, 150%).
- **Flexible Default Window Size (`1100 × 680`, min `680 × 520`):** Fits comfortably on 1080p laptops at 125%–150% Windows scaling without clipping the Dashboard header or hero card, with responsive compact spacing for smaller screens.
- **Reorganized & Renamed Navigation:** Moved **System & Laptop Tweaks** into **Optimization** alongside RAM Booster, Startup Apps, Junk Cleaner, and Processes, and gave every sidebar page a short, clear, related name.

## [v3.1.1] — Executive Dashboard Layout (62/38 Split, Hero Glow & Stacked Gaming Mode)

- **Hero Card & Topbar Polish:** Added glowing electric-violet left accent rail on the PC Readiness hero card, lightning icon on the **Optimize for Gaming** primary button, and a crisp bordered `LIVE` pill in the topbar.
- **Balanced 4-Card Hardware Strip:** Streamlined Dashboard top metrics to a breathable 4-column grid (**CPU**, **GPU**, **Memory**, **System Disk**; live network throughput remains in Live Monitor & Network Optimizer).
- **62% / 38% Dashboard Split:** Full-height **Performance History** smooth Bezier spline chart with inline `LIVE` badge & CPU/RAM legend on the left, paired with **Gaming Mode** stacked icon profile cards (**Competitive** / **Balanced** / **Quality** with active glow & checkmark) and compact **Recent Activity** on the right.

## [v3.1.0] — Fast & Smooth Performance Engine + Gaming UI/UX Upgrade

- **Ultra-Lightweight Rust Telemetry (`TelemetryCache`):** Fast dashboard ticks now only refresh CPU & RAM; `nvidia-smi.exe` polling is cached for 5s and full process enumeration is throttled to 15s (full process scans run on demand in Process Manager / RAM Booster).
- **Non-Blocking Async Tauri Commands:** Moved telemetry, audits, benchmarks, storage scans, cleaner scans, driver inventory, and system operations onto `tauri::async_runtime::spawn_blocking` so the UI thread never freezes.
- **Smarter Frontend Polling & Rendering:** Replaced `setInterval` with non-overlapping recursive `setTimeout` + `isRefreshing` guard, automatic pause when the window is hidden (`visibilitychange`), DOM-diffing helpers, and `requestAnimationFrame`-scheduled smooth Bezier spline Canvas charts with translucent gradient area fills.
- **Dashboard Gaming Mode Quick-Switch:** Added one-click **Competitive**, **Balanced**, and **Quality** profile cards directly on the Dashboard, synced with Gaming Center's reversible session engine.
- **Cleaner 6-Group Sidebar & Smooth Transitions:** Reorganized navigation into Overview, Gaming, Hardware, Optimization, System & Security, and Settings with GPU-composited (`transform`/`opacity`) view animations and `panic = "abort"` release optimization.

## [v3.0.2] — Security Hardening (Opener Plugin, Strict CSP & Release Workflow Fix)

- **Replaced `cmd /C start` in `open_external_url` with `tauri-plugin-opener`:** Eliminates shell command injection risk (`&`, `|`, etc.) and restricts URLs strictly to `https://github.com/YounesBDz/*` with safe ASCII character validation and unit tests.
- **Enabled Content Security Policy (CSP) in `tauri.conf.json`:** Replaced `"csp": null` with `default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'self'`.
- **Removed unnecessary `-ExecutionPolicy Bypass`** from inline PowerShell `-Command` calls in `src-tauri/src/system.rs`.
- **Fixed `.github/workflows/release.yml` fallback tag:** Dynamically reads the crate version from `src-tauri/Cargo.toml` instead of falling back to hardcoded `v2.1.3`.

## [v3.0.1] — Complete UI/UX Redesign (Accessibility, Charts & Preview Modal)

- **Sidebar:** Thin dark/light custom scrollbars, removed numbered prefixes (`1.`, `2.`), consistent 16×16 stroke SVG icon set, collapsible navigation groups, and clean status-text footer (`Backup Saved` / `Administrator`).
- **Typography & Tokens:** Unified `Segoe UI Variable` / `Segoe UI` font (monospace strictly for logs), 8px spacing grid, shared design tokens, and WCAG AA (>= 4.5:1) contrast for all secondary text in Dark & Light modes.
- **Header & Health Card:** Shortened hardware model header with full-spec tooltip, compact Theme & Refresh icon buttons, true proportional SVG arc ring, clickable links for each inactive optimization, neutral secondary **Review & Undo** button, and **Optimize for Gaming** preview modal with explicit VBS security trade-off guidance.
- **Metric Cards & Charts:** Uniform 4-part metric cards (`335 GB used of 452 GB` + `117 GB free`), plain labels with tooltips instead of jargon, threshold-only amber/red accents, interactive right-to-left scrolling CPU/RAM chart with Y-axis (`0–100%`), time axis, live values, and hover tooltips, plus structured timestamped Recent Activity with empty state and full-height lower panels.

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
