# Backup & Undo Guide

VoltOpt is built to be **100% reversible** on any laptop.

## How Auto-Backup Works

Before VoltOpt modifies your first setting (via **Apply Best Gaming** or any individual switch in **Manual Tweaks**), it automatically captures a full JSON snapshot of your laptop's exact original configuration:

```text
%LOCALAPPDATA%\VoltOpt\backup.json
```

### What Gets Saved
- Active AC Power Plan values (`IDLEDISABLE`, Min/Max states, Boost Mode, Core Parking, EPP, PCIe ASPM, Wi-Fi Power Saving, USB Selective Suspend)
- HAGS, `DirectXUserGlobalSettings`, Explorer GPU preference, Game Mode, Game DVR, MMCSS Games & SystemProfile values, `TdrDelay`
- Exact `PagingFiles` list & MMAgent flags (`MemoryCompression`, `PageCombining`, `ApplicationPreLaunch`)
- Every physical network adapter's original `RSC`, `DHCP` vs static `DNS`, `TcpAckFrequency`, and `TCPNoDelay`
- UI flags (Widgets, Background Apps, Ad ID), original `StartType` & running state of every touched service
- Original `hypervisorlaunchtype` (`auto` or `off`)

## Manual Backup, Diff-Before-Undo & Selective Restore

In addition to `backup.json`, VoltOpt records every value it actually writes in:

```text
%LOCALAPPDATA%\VoltOpt\touched.json
```

Before restoring, VoltOpt compares **Live Windows State** against your saved `backup.json` and `touched.json` so you never accidentally overwrite a setting changed later by a Windows Update, GPU driver install, or OEM utility:

- **Changed by VoltOpt (Checked by default):** The live value still matches what VoltOpt applied—safe to revert to your backup.
- **External Change (Unchecked by default):** The live value differs from both your backup and what VoltOpt set. VoltOpt shows `Now: X -> Backup: Y` with a warning and requires you to explicitly check it if you want to overwrite it.
- **Unchanged:** Already matches your original snapshot.

Open the **Backup & Undo** tab inside VoltOpt to:
- **Save Backup Now:** Overwrites/captures a fresh snapshot of your current state.
- **Export Backup `.JSON`:** Saves a timestamped copy next to `voltopt.exe` for safekeeping.
- **Review Diff & Undo / Restore Selected:** Inspect every touched setting, filter by *Changed Only* / *VoltOpt Only* / *External Drift* / *All Settings*, check/uncheck individual items, and restore only what you choose. Restart your laptop afterward.
