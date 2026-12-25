# FAQ & Troubleshooting

### Does VoltOpt work offline?
Yes — **100% offline**. There are zero external fonts, zero CDNs, zero telemetry, and zero background network calls.

### Why did Windows Defender flag `voltopt.exe` as `!ml`?
`!ml` stands for generic **Machine Learning** heuristic detection on newly compiled, unsigned Rust/Tauri binaries that modify Windows Registry and power settings. Every official release (`v2.1.2+`) is compiled directly by GitHub Actions with verifiable build provenance (`gh attestation verify voltopt.exe --repo YounesBDz/voltopt`), and you can inspect or compile the full source code yourself.

### Will Disable VBS break WSL2 or Hyper-V?
Yes — disabling VBS/Hypervisor (`bcdedit /set hypervisorlaunchtype off`) pauses WSL2, Hyper-V, and virtualization-based sandboxes. That is why **Disable VBS** is **OFF by default** in VoltOpt. Toggle it back OFF (or click **Undo All**) and reboot to re-enable VMs immediately.

### Why does it ask to Relaunch as Admin?
VoltOpt launches in safe read-only mode so you can monitor telemetry without UAC prompts. Applying system-wide power, registry, service, or network tweaks requires Administrator privileges—click **Relaunch as Admin** in the sidebar to elevate cleanly.

### Does VoltOpt break my laptop's fan control (MSI Center, Armoury Crate, Vantage)?
No. VoltOpt never disables OEM fan, thermal, or battery-charge-limit services.
