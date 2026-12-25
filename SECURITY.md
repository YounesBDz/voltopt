# Security Policy

## Supported Versions

| Version | Supported | Notes |
|---------|-----------|-------|
| `v2.1.x` | Yes | Verified GitHub Actions builds with provenance attestation |
| `< v2.1.1` | No | Removed (superseded by verified builds) |

## Verifying Official Downloads

Every official release (`v2.1.2+`) is built directly by GitHub Actions in this repository and attested with `actions/attest-build-provenance`:

1. Verify the **SHA-256** checksum against `SHA256SUMS.txt` attached to the GitHub Release:
   ```powershell
   Get-FileHash .\voltopt.exe -Algorithm SHA256
   ```
2. Optionally verify the GitHub build provenance attestation using GitHub CLI:
   ```powershell
   gh attestation verify .\voltopt.exe --repo YounesBDz/voltopt
   ```

## About Antivirus False Positives (`!ml`)

VoltOpt is an unsigned, open-source Rust + Tauri v2 utility that reads and adjusts Windows Registry, Power Plan, and Network Adapter settings. Occasionally, generic machine-learning heuristics (such as Microsoft Defender's `Wacatac.B!ml`) flag newly compiled unsigned system utilities.

- VoltOpt makes **zero** background network calls and works **100% offline**.
- Every line of Rust & UI code is open for inspection in this repository.
- You can compile `voltopt.exe` yourself from source (`cd src-tauri && cargo build --release`).

## Reporting a Vulnerability

If you discover a security issue, please report it privately via **GitHub Security Advisories** (`Security → Advisories → Report a vulnerability`) or open a minimal issue without posting sensitive exploit details publicly.
