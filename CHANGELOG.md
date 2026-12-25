# Changelog

All notable changes to **VoltOpt** are documented here.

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
