# Changelog

All notable changes to **VoltOpt** are documented here.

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
