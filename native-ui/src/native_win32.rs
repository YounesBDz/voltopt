//! Pure Win32 native replacements for PowerShell calls in VoltOpt:
//! - Win32 ICMP (`IcmpSendEcho`) for instant zero-PowerShell ping & jitter diagnostics
//! - DXGI `IDXGIAdapter3::QueryVideoMemoryInfo` for universal AMD / Intel / NVIDIA live VRAM telemetry
//! - Win32 `GetSystemPowerStatus` for instant battery & AC status

use std::net::Ipv4Addr;

use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_MEMORY_SEGMENT_GROUP_LOCAL,
    DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3, IDXGIFactory1,
};
use windows::Win32::NetworkManagement::IpHelper::{
    ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::core::Interface;

use crate::system::PingResult;

/// Live VRAM usage snapshot for any hardware GPU (NVIDIA, AMD, or Intel) via DXGI.
#[derive(Debug, Clone)]
pub struct UniversalGpuVram {
    pub name: String,
    pub used_mb: u32,
    pub total_mb: u32,
}

/// Queries live dedicated VRAM usage & total VRAM for the best hardware GPU via DXGI (zero PowerShell, works on AMD/Intel/NVIDIA).
pub fn query_dxgi_gpu_vram() -> Option<UniversalGpuVram> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1().ok()? };
    let mut best: Option<(u8, UniversalGpuVram)> = None;
    let mut idx = 0u32;

    while let Ok(adapter) = unsafe { factory.EnumAdapters1(idx) } {
        idx += 1;
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            continue;
        };
        if (desc.Flags & (DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32)) != 0 {
            continue;
        }
        let len = desc
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(desc.Description.len());
        let name = String::from_utf16_lossy(&desc.Description[..len]);
        let total_mb = (desc.DedicatedVideoMemory as u64 / (1024 * 1024)) as u32;
        let used_mb = adapter
            .cast::<IDXGIAdapter3>()
            .ok()
            .and_then(|a3| {
                let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                unsafe {
                    a3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info)
                        .ok()?;
                }
                Some((info.CurrentUsage / (1024 * 1024)) as u32)
            })
            .unwrap_or(0);

        // Prefer discrete GPU (highest dedicated VRAM, NVIDIA/AMD prioritized over Intel iGPU).
        let prio = match desc.VendorId {
            0x10DE => 0,
            0x1002 => 1,
            0x8086 => 2,
            _ => 3,
        };
        let replace = match best {
            None => true,
            Some((bp, ref b)) => prio < bp || (prio == bp && total_mb > b.total_mb),
        };
        if replace {
            best = Some((
                prio,
                UniversalGpuVram {
                    name,
                    used_mb,
                    total_mb,
                },
            ));
        }
    }

    best.map(|(_, v)| v)
}

/// Instant native Win32 battery percentage & AC power state (`GetSystemPowerStatus`, zero PowerShell).
pub fn query_power_status() -> (Option<u32>, bool) {
    let mut st = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut st) }.is_ok() {
        let pct = if st.BatteryLifePercent <= 100 {
            Some(st.BatteryLifePercent as u32)
        } else {
            None
        };
        let on_ac = st.ACLineStatus != 0;
        (pct, on_ac)
    } else {
        (None, true)
    }
}

/// Pure Win32 ICMP ping diagnostics using `IcmpSendEcho` (0 PowerShell processes spawned).
pub fn run_native_ping_diagnostics() -> Vec<PingResult> {
    let targets = [
        ("1.1.1.1", "Cloudflare DNS"),
        ("8.8.8.8", "Google DNS"),
        ("9.9.9.9", "Quad9 DNS"),
    ];
    targets
        .into_iter()
        .map(|(ip, label)| ping_ipv4_native(ip, label, 4))
        .collect()
}

fn ping_ipv4_native(ip_str: &str, label: &str, count: u32) -> PingResult {
    let Ok(addr) = ip_str.parse::<Ipv4Addr>() else {
        return PingResult {
            target: ip_str.into(),
            label: label.into(),
            min_ms: 0.0,
            avg_ms: 0.0,
            max_ms: 0.0,
            jitter_ms: 0.0,
            loss_pct: 100,
        };
    };

    let dest = u32::from_ne_bytes(addr.octets());
    let Ok(handle) = (unsafe { IcmpCreateFile() }) else {
        return PingResult {
            target: ip_str.into(),
            label: label.into(),
            min_ms: 0.0,
            avg_ms: 0.0,
            max_ms: 0.0,
            jitter_ms: 0.0,
            loss_pct: 100,
        };
    };

    let payload = [0x56u8; 32];
    let mut reply_buf = vec![0u8; std::mem::size_of::<ICMP_ECHO_REPLY>() + payload.len() + 32];
    let mut rtts: Vec<f64> = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let replies = unsafe {
            IcmpSendEcho(
                handle,
                dest,
                payload.as_ptr() as *const _,
                payload.len() as u16,
                None,
                reply_buf.as_mut_ptr() as *mut _,
                reply_buf.len() as u32,
                1000,
            )
        };
        if replies > 0 {
            let reply = unsafe { &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY) };
            if reply.Status == 0 {
                rtts.push(reply.RoundTripTime as f64);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }

    unsafe {
        let _ = IcmpCloseHandle(handle);
    }

    if rtts.is_empty() {
        return PingResult {
            target: ip_str.into(),
            label: label.into(),
            min_ms: 0.0,
            avg_ms: 0.0,
            max_ms: 0.0,
            jitter_ms: 0.0,
            loss_pct: 100,
        };
    }

    let min_ms = rtts.iter().copied().fold(f64::INFINITY, f64::min);
    let max_ms = rtts.iter().copied().fold(0.0f64, f64::max);
    let avg_ms = ((rtts.iter().sum::<f64>() / rtts.len() as f64) * 10.0).round() / 10.0;
    let jitter_ms = ((max_ms - min_ms) * 10.0).round() / 10.0;
    let loss_pct = (((count - rtts.len() as u32) as f64 / count as f64) * 100.0).round() as u32;

    PingResult {
        target: ip_str.into(),
        label: label.into(),
        min_ms,
        avg_ms,
        max_ms,
        jitter_ms,
        loss_pct,
    }
}
