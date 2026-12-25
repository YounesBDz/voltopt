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

## Manual Backup, Export & Full Undo

Open the **Backup & Undo** tab inside VoltOpt:
- **Save Backup Now:** Overwrites/captures a fresh snapshot of your current state.
- **Export Backup `.JSON`:** Saves a timestamped copy next to `voltopt.exe` for safekeeping.
- **Restore Original Backup (Undo All):** Restores every single setting back to your laptop's saved snapshot (or clean Windows 11 defaults if no snapshot exists). Restart your laptop afterward.
