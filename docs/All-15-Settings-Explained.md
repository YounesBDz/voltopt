# All 15 Manual Settings Explained

Every setting in VoltOpt can be switched **ON** or **OFF** individually in the **Manual Tweaks** tab and is backed up before your first change.

## CPU & Power (AC Only — Battery Preserved)

1. **CPU Idle C-States (AC)** (`IDLEDISABLE = 0`)  
   Many desktop "tweaker" scripts disable CPU idle states (`1`), which causes high idle heat and **reduces** Intel Turbo Boost and AMD Precision Boost 2 clocks on laptops. Keeping C-states ON lets idle cores sleep so active gaming cores get full power/thermal headroom.
2. **AC CPU Min 5% / Max 100%** (`PROCTHROTTLEMIN = 5`, `PROCTHROTTLEMAX = 100`)  
   Lets the CPU clock down cleanly at idle while allowing full 100% turbo under gaming load.
3. **AC Core Unparking (100%)** (`CPMINCORES = 100`)  
   Prevents Windows from parking P-cores or E-cores on AC power, eliminating core-wakeup micro-stutters while C-states still keep idle temps low.
4. **PCIe, Wi-Fi & USB AC Max Perf**  
   Disables AC PCIe Link State Power Management (ASPM), Wi-Fi Power Saving, and USB Selective Suspend to prevent mouse/audio/network hiccups.
5. **Cool Mode *(Optional)*** (`EPP = 20`, Boost Mode = `4` Efficient Aggressive)  
   Drops CPU & NVMe SSD temps and fan noise on thin gaming laptops with minimal FPS loss.

## GPU & Gaming

6. **Hardware-Accelerated GPU Scheduling (HAGS)** (`HwSchMode = 2`)  
   Offloads frame scheduling to GPU hardware and is required for DLSS / FSR Frame Generation.
7. **Windowed Game Optimizations + VRR** (`SwapEffectUpgradeEnable=1;VRROptimizeEnable=1;`)  
   Upgrades borderless/windowed DX10/DX11 games to modern flip-model presentation, cutting 1–2 frames of input lag.
8. **Keep Desktop Explorer Off dGPU VRAM**  
   Removes `C:\Windows\explorer.exe` from forced dedicated GPU assignment so 100% of VRAM stays free for games.
9. **Game Mode ON & Xbox Game DVR OFF**  
   Prioritizes game threads and turns off background rolling video capture (`AppCaptureEnabled=0`, `HistoricalCaptureEnabled=0`, `GameDVR_Enabled=0`).
10. **MMCSS Game Priority & GPU TDR 8s**  
    Tunes Windows Multimedia Class Scheduler (`GPU Priority=8`, `Priority=6`, `SFIO Priority=High`, `NetworkThrottlingIndex=0xFFFFFFFF`, `SystemResponsiveness=10`) and sets `TdrDelay=8` to prevent false shader-compile driver resets.

## Memory & SSD

11. **System Managed Pagefile & SSD TRIM**  
    Sets `PagingFiles = ?:\pagefile.sys` (prevents out-of-memory crashes and expansion stutters) and ensures NTFS/ReFS TRIM is ON (`DisableDeleteNotify = 0`).
12. **Memory Anti-Stutter (MMAgent)**  
    Keeps `MemoryCompression = ON` (crucial on 8–16 GB laptops to reduce SSD pagefile writes/heat) while turning `PageCombining = OFF` and `ApplicationPreLaunch = OFF` to avoid background RAM-scan micro-stutters.

## Network

13. **Low-Latency Network (Wi-Fi & Ethernet)**  
    Disables Receive Segment Coalescing (`RSC`), disables Nagle's Algorithm (`TcpAckFrequency=1`, `TCPNoDelay=1`), and sets fast Cloudflare/Google DNS (`1.1.1.1`, `8.8.8.8`) across physical adapters to reduce ping spikes and jitter.

## System & Bloat

14. **Telemetry, Widgets & Orphaned Drivers**  
    Disables Taskbar Widgets, Background Apps, Advertising ID, installed telemetry services (`DiagTrack`, Intel telemetry, `NvTelemetryContainer`), and missing `.sys` kernel driver entries causing Event 7000 errors. **Never touches OEM fan/thermal control apps** (MSI Center, Armoury Crate, Lenovo Vantage, etc.).

## Advanced

15. **Disable VBS / Hypervisor *(Caution)*** (`bcdedit /set hypervisorlaunchtype off`)  
    Gives **+5–12% CPU & 1% low FPS** in CPU-heavy games. Pauses WSL2, Hyper-V, and virtualization sandboxes until switched back OFF (or restored via **Undo All**).
