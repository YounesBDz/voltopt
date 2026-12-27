// VoltOpt — Universal Hardware Detection, Telemetry & Deep Offline Audit
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use sysinfo::{ProcessesToUpdate, System};
use winreg::enums::*;
use winreg::RegKey;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn backup_file_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join("VoltOpt");
    let _ = std::fs::create_dir_all(&dir);
    let primary = dir.join("backup.json");
    if !primary.exists() {
        let legacy = base.join("LaptopGamingOptimizer").join("backup.json");
        if legacy.exists() {
            let _ = std::fs::copy(&legacy, &primary);
        }
    }
    primary
}

pub fn touched_file_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dir = base.join("VoltOpt");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("touched.json")
}

pub fn evaluate_process_output(
    program: &str,
    exit_code: Option<i32>,
    success: bool,
    stdout: &str,
    stderr: &str,
) -> Result<String, String> {
    let out = stdout.trim().to_string();
    let err = stderr.trim().to_string();
    if success {
        Ok(out)
    } else {
        let detail = if !err.is_empty() {
            err
        } else if !out.is_empty() {
            out
        } else {
            "no error output".to_string()
        };
        Err(format!(
            "{} failed (exit code {:?}): {}",
            program, exit_code, detail
        ))
    }
}

pub fn run_hidden(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run {}: {}", program, e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    evaluate_process_output(
        program,
        output.status.code(),
        output.status.success(),
        &stdout,
        &stderr,
    )
}

pub fn run_powershell(script: &str) -> Result<String, String> {
    run_hidden(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    )
}

pub fn is_elevated() -> bool {
    if run_hidden("fltmc.exe", &[]).is_ok() {
        return true;
    }
    run_hidden("net.exe", &["session"]).is_ok()
}

pub fn reg_get_u32(root: winreg::HKEY, path: &str, name: &str) -> Option<u32> {
    let key = RegKey::predef(root).open_subkey(path).ok()?;
    key.get_value::<u32, _>(name).ok()
}

pub fn reg_get_string(root: winreg::HKEY, path: &str, name: &str) -> Option<String> {
    let key = RegKey::predef(root).open_subkey(path).ok()?;
    key.get_value::<String, _>(name).ok()
}

pub fn reg_get_multi_string(root: winreg::HKEY, path: &str, name: &str) -> Option<Vec<String>> {
    let key = RegKey::predef(root).open_subkey(path).ok()?;
    key.get_value::<Vec<String>, _>(name).ok()
}

pub fn parse_powercfg_ac(sub: &str, guid: &str) -> Option<u32> {
    let out = run_hidden("powercfg.exe", &["/qh", "SCHEME_CURRENT", sub, guid]).ok()?;
    for line in out.lines() {
        let trimmed = line.trim();
        if let Some(hex_part) = trimmed.strip_prefix("Current AC Power Setting Index:") {
            let clean = hex_part
                .trim()
                .trim_start_matches("0x")
                .trim_start_matches("0X");
            if let Ok(v) = u32::from_str_radix(clean, 16) {
                return Some(v);
            }
        }
    }
    None
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedGpu {
    pub name: String,
    pub vendor: String,
    pub driver: String,
    pub vram_gb: f64,
    pub is_dedicated: bool,
    pub refresh_hz: u32,
    pub resolution: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LaptopProfile {
    pub manufacturer: String,
    pub model: String,
    pub is_laptop: bool,
    pub cpu_vendor: String,
    pub cpu_name: String,
    pub physical_cores: u32,
    pub logical_threads: u32,
    pub ram_total_gb: f64,
    pub ram_channels: String,
    pub ram_speed_mhz: u32,
    pub gpus: Vec<DetectedGpu>,
    pub primary_gpu_name: String,
    pub primary_gpu_vendor: String,
    pub primary_vram_gb: f64,
    pub display_refresh_hz: u32,
    pub display_resolution: String,
    pub active_net_name: String,
    pub active_net_type: String,
    pub battery_pct: Option<u32>,
    pub on_ac_power: bool,
    pub has_backup: bool,
}

pub fn detect_laptop_profile() -> LaptopProfile {
    let ps = r#"
$ErrorActionPreference='SilentlyContinue'
$cs = Get-CimInstance Win32_ComputerSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$batt = Get-CimInstance Win32_Battery | Select-Object -First 1
$dimms = @(Get-CimInstance Win32_PhysicalMemory)
$ramTotal = [math]::Round((Get-CimInstance Win32_OperatingSystem).TotalVisibleMemorySize / 1MB, 1)
$ramSpeed = if ($dimms.Count -gt 0) { [int]($dimms | Measure-Object ConfiguredClockSpeed -Maximum).Maximum } else { 0 }
if ($ramSpeed -eq 0 -and $dimms.Count -gt 0) { $ramSpeed = [int]($dimms | Measure-Object Speed -Maximum).Maximum }
$channels = if ($dimms.Count -ge 2) { 'Dual-Channel' } elseif ($dimms.Count -eq 1) { 'Single-Channel' } else { 'Unknown' }

$vramMap = @{}
Get-ChildItem 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}' -ErrorAction SilentlyContinue | ForEach-Object {
  $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
  if ($p.'DriverDesc' -and $p.'HardwareInformation.qwMemorySize') {
    $vramMap[$p.'DriverDesc'] = [math]::Round([double]$p.'HardwareInformation.qwMemorySize' / 1GB, 1)
  }
}

$gpus = @(Get-CimInstance Win32_VideoController | ForEach-Object {
  $n = $_.Name
  $vendor = if ($n -match 'NVIDIA|GeForce|RTX|GTX|Quadro') { 'NVIDIA' }
            elseif ($n -match 'AMD|Radeon') { 'AMD' }
            elseif ($n -match 'Intel|Arc|Iris|UHD') { 'Intel' }
            else { 'Other' }
  $vgb = if ($vramMap.ContainsKey($n)) { $vramMap[$n] }
         elseif ($_.AdapterRAM -gt 0) { [math]::Round([double]$_.AdapterRAM / 1GB, 1) }
         else { 0 }
  $isDed = ($vendor -eq 'NVIDIA') -or ($n -match 'RX\s*\d|Radeon\s*Pro|Arc\s*A\d|Arc\s*B\d')
  $res = if ($_.CurrentHorizontalResolution -gt 0) { "$($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)" } else { '' }
  [PSCustomObject]@{
    name = $n
    vendor = $vendor
    driver = "$($_.DriverVersion)"
    vram_gb = [double]$vgb
    is_dedicated = [bool]$isDed
    refresh_hz = [int]$_.CurrentRefreshRate
    resolution = $res
  }
})

$net = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1
$netName = if ($net) { $net.Name } else { 'Offline' }
$netType = if ($net -and ($net.Name -match 'Wi-Fi|WLAN|Wireless' -or $net.InterfaceDescription -match 'Wi-Fi|Wireless|802\.11')) { 'Wi-Fi' } elseif ($net) { 'Ethernet' } else { 'Offline' }

$cpuName = if ($cpu) { $cpu.Name.Trim() } else { 'Unknown CPU' }
$cpuVendor = if ($cpuName -match 'Intel') { 'Intel' } elseif ($cpuName -match 'AMD|Ryzen') { 'AMD' } elseif ($cpuName -match 'Snapdragon|Qualcomm|ARM') { 'ARM' } else { 'Other' }

[PSCustomObject]@{
  manufacturer = "$($cs.Manufacturer)".Trim()
  model = "$($cs.Model)".Trim()
  is_laptop = ($null -ne $batt) -or ($cs.PCSystemType -eq 2)
  cpu_vendor = $cpuVendor
  cpu_name = $cpuName
  physical_cores = if ($cpu) { [int]$cpu.NumberOfCores } else { 0 }
  logical_threads = if ($cpu) { [int]$cpu.NumberOfLogicalProcessors } else { 0 }
  ram_total_gb = [double]$ramTotal
  ram_channels = $channels
  ram_speed_mhz = [int]$ramSpeed
  gpus = $gpus
  active_net_name = $netName
  active_net_type = $netType
  battery_pct = if ($batt) { [int]$batt.EstimatedChargeRemaining } else { $null }
  on_ac_power = if ($batt) { $batt.BatteryStatus -eq 2 -or $batt.BatteryStatus -eq 6 -or $batt.BatteryStatus -eq 7 -or $batt.BatteryStatus -eq 8 } else { $true }
} | ConvertTo-Json -Depth 4 -Compress
"#;

    let v: serde_json::Value = run_powershell(ps)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let gpus: Vec<DetectedGpu> = v["gpus"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|g| serde_json::from_value::<DetectedGpu>(g.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    let primary_gpu = gpus
        .iter()
        .find(|g| g.is_dedicated)
        .or_else(|| gpus.first());
    let display_gpu = gpus.iter().find(|g| g.refresh_hz > 0).or(primary_gpu);

    let mut primary_vram_gb = primary_gpu.map(|g| g.vram_gb).unwrap_or(0.0);
    if primary_gpu.map(|g| g.vendor.as_str()) == Some("NVIDIA") {
        if let Some(nv) = query_nvidia_smi() {
            if nv.vram_total_mb > 0 {
                primary_vram_gb = ((nv.vram_total_mb as f64 / 1024.0) * 10.0).round() / 10.0;
            }
        }
    }

    LaptopProfile {
        manufacturer: v["manufacturer"].as_str().unwrap_or("Laptop").to_string(),
        model: v["model"].as_str().unwrap_or("Windows Laptop").to_string(),
        is_laptop: v["is_laptop"].as_bool().unwrap_or(true),
        cpu_vendor: v["cpu_vendor"].as_str().unwrap_or("Other").to_string(),
        cpu_name: v["cpu_name"].as_str().unwrap_or("Unknown CPU").to_string(),
        physical_cores: v["physical_cores"].as_u64().unwrap_or(0) as u32,
        logical_threads: v["logical_threads"].as_u64().unwrap_or(0) as u32,
        ram_total_gb: v["ram_total_gb"].as_f64().unwrap_or(0.0),
        ram_channels: v["ram_channels"].as_str().unwrap_or("Unknown").to_string(),
        ram_speed_mhz: v["ram_speed_mhz"].as_u64().unwrap_or(0) as u32,
        primary_gpu_name: primary_gpu
            .map(|g| g.name.clone())
            .unwrap_or_else(|| "Integrated Graphics".into()),
        primary_gpu_vendor: primary_gpu
            .map(|g| g.vendor.clone())
            .unwrap_or_else(|| "Other".into()),
        primary_vram_gb,
        display_refresh_hz: display_gpu
            .map(|g| g.refresh_hz)
            .filter(|&h| h > 0)
            .unwrap_or(60),
        display_resolution: display_gpu
            .map(|g| g.resolution.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "1920x1080".into()),
        gpus,
        active_net_name: v["active_net_name"]
            .as_str()
            .unwrap_or("Offline")
            .to_string(),
        active_net_type: v["active_net_type"]
            .as_str()
            .unwrap_or("Offline")
            .to_string(),
        battery_pct: v["battery_pct"].as_u64().map(|x| x as u32),
        on_ac_power: v["on_ac_power"].as_bool().unwrap_or(true),
        has_backup: backup_file_path().exists(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuTelemetry {
    pub name: String,
    pub vendor: String,
    pub driver: String,
    pub temp_c: Option<f32>,
    pub util_pct: Option<u32>,
    pub vram_used_mb: Option<u32>,
    pub vram_total_mb: Option<u32>,
    pub power_w: Option<f32>,
    pub pstate: String,
    pub clock_mhz: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LiveTelemetry {
    pub is_admin: bool,
    pub cpu_name: String,
    pub cpu_usage_pct: f32,
    pub cpu_cores: usize,
    pub cpu_freq_mhz: u64,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_free_gb: f64,
    pub ram_pct: f64,
    pub process_count: usize,
    pub gpu: Option<GpuTelemetry>,
    pub timestamp: String,
}

struct NvidiaRaw {
    name: String,
    driver: String,
    temp_c: f32,
    util_pct: u32,
    vram_used_mb: u32,
    vram_total_mb: u32,
    power_w: f32,
    pstate: String,
    clock_mhz: u32,
}

fn query_nvidia_smi() -> Option<NvidiaRaw> {
    let out = run_hidden(
        "nvidia-smi.exe",
        &[
            "--query-gpu=name,driver_version,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw,pstate,clocks.gr",
            "--format=csv,noheader,nounits",
        ],
    )
    .ok()?;
    let line = out.lines().next()?;
    let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
    if parts.len() < 9 {
        return None;
    }
    Some(NvidiaRaw {
        name: parts[0].to_string(),
        driver: parts[1].to_string(),
        temp_c: parts[2].parse().unwrap_or(0.0),
        util_pct: parts[3].parse().unwrap_or(0),
        vram_used_mb: parts[4].parse().unwrap_or(0),
        vram_total_mb: parts[5].parse().unwrap_or(0),
        power_w: parts[6].parse().unwrap_or(0.0),
        pstate: parts[7].to_string(),
        clock_mhz: parts[8].parse().unwrap_or(0),
    })
}

#[derive(Default)]
pub struct TelemetryCache {
    pub last_gpu_poll: Option<std::time::Instant>,
    pub cached_gpu: Option<GpuTelemetry>,
    pub last_proc_poll: Option<std::time::Instant>,
    pub cached_proc_count: usize,
}

pub fn collect_live_telemetry(
    sys: &mut System,
    cache: &mut TelemetryCache,
    is_admin_flag: bool,
    cached_profile: &LaptopProfile,
) -> LiveTelemetry {
    sys.refresh_cpu_all();
    sys.refresh_memory();

    // Throttle full process enumeration to every 15s (saves significant CPU on dashboard ticks)
    let now = std::time::Instant::now();
    let should_refresh_procs = cache
        .last_proc_poll
        .map(|t| now.duration_since(t).as_secs() >= 15)
        .unwrap_or(true);
    if should_refresh_procs {
        sys.refresh_processes(ProcessesToUpdate::All, false);
        cache.cached_proc_count = sys.processes().len();
        cache.last_proc_poll = Some(now);
    }

    let cpu_name = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .unwrap_or_else(|| cached_profile.cpu_name.clone());
    let cpu_usage_pct = sys.global_cpu_usage();
    let cpu_cores = sys.cpus().len();
    let cpu_freq_mhz = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0);

    let total_bytes = sys.total_memory() as f64;
    let used_bytes = sys.used_memory() as f64;
    let gib = 1024.0 * 1024.0 * 1024.0;
    let ram_total_gb = (total_bytes / gib * 100.0).round() / 100.0;
    let ram_used_gb = (used_bytes / gib * 100.0).round() / 100.0;
    let ram_free_gb = ((ram_total_gb - ram_used_gb).max(0.0) * 100.0).round() / 100.0;
    let ram_pct = if total_bytes > 0.0 {
        ((used_bytes / total_bytes) * 1000.0).round() / 10.0
    } else {
        0.0
    };

    // Cache nvidia-smi subprocess polling for 5s to keep live telemetry ultra-lightweight
    let should_refresh_gpu = cache
        .last_gpu_poll
        .map(|t| now.duration_since(t).as_secs() >= 5)
        .unwrap_or(true);
    if should_refresh_gpu {
        cache.cached_gpu = if let Some(nv) = query_nvidia_smi() {
            Some(GpuTelemetry {
                name: nv.name,
                vendor: "NVIDIA".into(),
                driver: nv.driver,
                temp_c: Some(nv.temp_c),
                util_pct: Some(nv.util_pct),
                vram_used_mb: Some(nv.vram_used_mb),
                vram_total_mb: Some(nv.vram_total_mb),
                power_w: Some(nv.power_w),
                pstate: nv.pstate,
                clock_mhz: Some(nv.clock_mhz),
            })
        } else {
            cached_profile
                .gpus
                .iter()
                .find(|g| g.is_dedicated)
                .or_else(|| cached_profile.gpus.first())
                .map(|g| GpuTelemetry {
                    name: g.name.clone(),
                    vendor: g.vendor.clone(),
                    driver: g.driver.clone(),
                    temp_c: None,
                    util_pct: None,
                    vram_used_mb: None,
                    vram_total_mb: if g.vram_gb > 0.0 {
                        Some((g.vram_gb * 1024.0) as u32)
                    } else {
                        None
                    },
                    power_w: None,
                    pstate: format!("{}Hz", cached_profile.display_refresh_hz),
                    clock_mhz: None,
                })
        };
        cache.last_gpu_poll = Some(now);
    }

    LiveTelemetry {
        is_admin: is_admin_flag,
        cpu_name,
        cpu_usage_pct: (cpu_usage_pct * 10.0).round() / 10.0,
        cpu_cores,
        cpu_freq_mhz,
        ram_used_gb,
        ram_total_gb,
        ram_free_gb,
        ram_pct,
        process_count: cache.cached_proc_count,
        gpu: cache.cached_gpu.clone(),
        timestamp: Local::now().format("%H:%M:%S").to_string(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TweakCheckItem {
    pub id: String,
    pub category: String,
    pub label: String,
    pub description: String,
    pub current: String,
    pub recommended: String,
    pub enabled: bool,
    pub optimal: bool,
    pub counts_toward_score: bool,
    pub impact: String, // "High" | "Medium" | "Thermal" | "Caution"
    pub needs_reboot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TweakStatusSnapshot {
    pub score: u32,
    pub optimal_count: usize,
    pub total_count: usize,
    pub vbs_running: bool,
    pub has_backup: bool,
    pub items: Vec<TweakCheckItem>,
}

pub fn collect_tweak_statuses() -> TweakStatusSnapshot {
    let mut items: Vec<TweakCheckItem> = Vec::new();
    let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
    let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
    let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
    let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";

    // 1. CPU Idle C-States (AC)
    let idle_disable = parse_powercfg_ac(sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad");
    let cstates_on = idle_disable.unwrap_or(0) == 0;
    items.push(TweakCheckItem {
        id: "cstates".into(),
        category: "CPU & Power".into(),
        label: "CPU Idle C-States (AC)".into(),
        description: "Allows idle CPU cores to sleep so Intel Turbo Boost & AMD Precision Boost 2 hit peak gaming clocks without overheating.".into(),
        current: if cstates_on { "Enabled (0)".into() } else { "Disabled (1) — Limits Boost".into() },
        recommended: "Enabled (0)".into(),
        enabled: cstates_on,
        optimal: cstates_on,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 2. AC Min / Max Processor State
    let min_proc = parse_powercfg_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c");
    let max_proc = parse_powercfg_ac(sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec");
    let min_max_ok = min_proc.map(|v| v <= 10).unwrap_or(false) && max_proc.unwrap_or(100) == 100;
    items.push(TweakCheckItem {
        id: "cpu_min_max".into(),
        category: "CPU & Power".into(),
        label: "AC CPU Min 5% / Max 100%".into(),
        description: "Drops idle clocks down to 5% to stay cool at desktop while keeping full 100% turbo unlocked under game load.".into(),
        current: format!("Min={}% | Max={}%", min_proc.unwrap_or(0), max_proc.unwrap_or(100)),
        recommended: "Min=5% | Max=100%".into(),
        enabled: min_max_ok,
        optimal: min_max_ok,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 3. AC Core Unparking (100%)
    let cp_min = parse_powercfg_ac(sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583");
    let unparked = cp_min == Some(100);
    items.push(TweakCheckItem {
        id: "core_parking".into(),
        category: "CPU & Power".into(),
        label: "AC Core Unparking (100%)".into(),
        description: "Keeps all P-cores & E-cores unparked on AC power to eliminate core-wakeup micro-stutters while C-states still keep idle cool.".into(),
        current: format!("{}% unparked", cp_min.unwrap_or(0)),
        recommended: "100% unparked".into(),
        enabled: unparked,
        optimal: unparked,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 4. PCIe ASPM, Wi-Fi & USB AC Max Performance
    let aspm = parse_powercfg_ac(sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5").unwrap_or(0);
    let wifi_ps = parse_powercfg_ac(sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a").unwrap_or(0);
    let usb_susp = parse_powercfg_ac(sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226").unwrap_or(0);
    let io_ok = aspm == 0 && wifi_ps == 0 && usb_susp == 0;
    items.push(TweakCheckItem {
        id: "power_io".into(),
        category: "CPU & Power".into(),
        label: "PCIe, Wi-Fi & USB AC Max Perf".into(),
        description: "Turns off AC PCIe power saving (ASPM), Wi-Fi power saving, and USB Selective Suspend to prevent mouse/audio/ping hiccups.".into(),
        current: format!("ASPM={} | WiFiPS={} | USB={}", aspm, wifi_ps, usb_susp),
        recommended: "0 / 0 / 0".into(),
        enabled: io_ok,
        optimal: io_ok,
        counts_toward_score: true,
        impact: "Medium".into(),
        needs_reboot: false,
    });

    // 5. Cool Mode (Optional Thermal Profile)
    let epp = parse_powercfg_ac(sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863").unwrap_or(0);
    let cool_on = epp >= 15;
    items.push(TweakCheckItem {
        id: "cool_mode".into(),
        category: "CPU & Power".into(),
        label: "Cool Mode (Lower Laptop Temps)".into(),
        description: "Optional: Sets AC Energy Performance Preference (EPP=20) & Efficient Aggressive Boost to drop CPU/SSD heat and fan noise on thin laptops.".into(),
        current: if cool_on { format!("ON (EPP={})", epp) } else { format!("OFF — Max Perf (EPP={})", epp) },
        recommended: "Optional (ON if hot)".into(),
        enabled: cool_on,
        optimal: true,
        counts_toward_score: false,
        impact: "Thermal".into(),
        needs_reboot: false,
    });

    // 6. HAGS
    let hags = reg_get_u32(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
    )
    .unwrap_or(1);
    let hags_on = hags == 2;
    items.push(TweakCheckItem {
        id: "hags".into(),
        category: "GPU & Gaming".into(),
        label: "Hardware-Accelerated GPU Scheduling".into(),
        description: "Offloads GPU frame scheduling to dedicated GPU hardware for lower latency and required support for DLSS/FSR Frame Generation.".into(),
        current: if hags_on { "Enabled (2)".into() } else { format!("Disabled ({})", hags) },
        recommended: "Enabled (2)".into(),
        enabled: hags_on,
        optimal: hags_on,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: true,
    });

    // 7. Windowed Game Optimizations + VRR
    let dx_global = reg_get_string(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\DirectX\UserGpuPreferences",
        "DirectXUserGlobalSettings",
    )
    .unwrap_or_default();
    let win_opt_on = dx_global.contains("SwapEffectUpgradeEnable=1");
    items.push(TweakCheckItem {
        id: "windowed_opt".into(),
        category: "GPU & Gaming".into(),
        label: "Windowed Game Optimizations + VRR".into(),
        description: "Upgrades DX10/DX11 borderless & windowed games to modern flip-model presentation, reducing input lag by 1-2 frames.".into(),
        current: if win_opt_on { "Enabled (Flip-Model + VRR)".into() } else { "Disabled".into() },
        recommended: "Enabled".into(),
        enabled: win_opt_on,
        optimal: win_opt_on,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 8. Explorer off Dedicated VRAM
    let explorer_dgpu = reg_get_string(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\DirectX\UserGpuPreferences",
        r"C:\Windows\explorer.exe",
    );
    let vram_clean = explorer_dgpu.is_none();
    items.push(TweakCheckItem {
        id: "explorer_vram".into(),
        category: "GPU & Gaming".into(),
        label: "Keep Desktop Explorer Off dGPU VRAM".into(),
        description: "Ensures Windows Explorer stays on integrated graphics instead of wasting precious dedicated GPU VRAM (crucial on 4-8 GB laptop GPUs).".into(),
        current: if vram_clean { "Clean (Auto / iGPU)".into() } else { "Forced on dGPU".into() },
        recommended: "Clean (Auto / iGPU)".into(),
        enabled: vram_clean,
        optimal: vram_clean,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 9. Game Mode ON & Game DVR OFF
    let game_mode = reg_get_u32(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
    )
    .unwrap_or(1);
    let game_dvr = reg_get_u32(
        HKEY_CURRENT_USER,
        r"System\GameConfigStore",
        "GameDVR_Enabled",
    )
    .unwrap_or(1);
    let app_cap = reg_get_u32(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
        "AppCaptureEnabled",
    )
    .unwrap_or(1);
    let dvr_ok = game_mode == 1 && game_dvr == 0 && app_cap == 0;
    items.push(TweakCheckItem {
        id: "game_dvr".into(),
        category: "GPU & Gaming".into(),
        label: "Game Mode ON & Xbox Game DVR OFF".into(),
        description: "Enables Windows Game Mode thread priority and stops Xbox Game DVR background video recording from stealing GPU/VRAM.".into(),
        current: format!(
            "Mode={} | DVR={}",
            if game_mode == 1 { "ON" } else { "OFF" },
            if game_dvr == 0 && app_cap == 0 { "OFF" } else { "ON" }
        ),
        recommended: "Mode=ON | DVR=OFF".into(),
        enabled: dvr_ok,
        optimal: dvr_ok,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 10. MMCSS Games Priority & GPU TDR
    let mm_prio = reg_get_u32(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
        "Priority",
    )
    .unwrap_or(2);
    let net_throt = reg_get_u32(
        HKEY_LOCAL_MACHINE,
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
        "NetworkThrottlingIndex",
    )
    .unwrap_or(10);
    let tdr = reg_get_u32(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "TdrDelay",
    )
    .unwrap_or(2);
    let mmcss_ok = mm_prio >= 6 && net_throt == 0xFFFF_FFFF && tdr >= 8;
    items.push(TweakCheckItem {
        id: "mmcss_tdr".into(),
        category: "GPU & Gaming".into(),
        label: "MMCSS Game Priority & GPU TDR 8s".into(),
        description: "Prioritizes game CPU/GPU/IO threads (Priority=6, GPU=8, SFIO=High), disables network throttling, and stops false shader-load driver timeouts.".into(),
        current: format!(
            "Prio={} | NetThrot={} | TDR={}s",
            mm_prio,
            if net_throt == 0xFFFF_FFFF { "OFF" } else { "ON" },
            tdr
        ),
        recommended: "Prio=6 | NetThrot=OFF | TDR=8s".into(),
        enabled: mmcss_ok,
        optimal: mmcss_ok,
        counts_toward_score: true,
        impact: "Medium".into(),
        needs_reboot: true,
    });

    // 11. Pagefile & SSD TRIM
    let paging = reg_get_multi_string(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
        "PagingFiles",
    )
    .unwrap_or_default();
    let pf_auto = paging.iter().any(|s| s.starts_with("?:"));
    items.push(TweakCheckItem {
        id: "pagefile_trim".into(),
        category: "Memory & SSD".into(),
        label: "System Managed Pagefile & SSD TRIM".into(),
        description: "Prevents out-of-memory crashes and pagefile-expansion stutters while ensuring NVMe/SSD TRIM stays active for peak write speeds.".into(),
        current: if pf_auto { "System Managed".into() } else { paging.join(", ") },
        recommended: "System Managed + TRIM ON".into(),
        enabled: pf_auto,
        optimal: pf_auto,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: true,
    });

    // Batched probe for MMAgent, Network RSC/DNS, VBS, Telemetry
    let ps_probe = r#"
$ErrorActionPreference='SilentlyContinue'
$mm = Get-MMAgent
$net = Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | Select-Object -First 1
$rsc4 = $false; $dns = ''; $netName = 'Offline'
if ($net) {
  $netName = $net.Name
  $r = Get-NetAdapterRsc -Name $net.Name | Select-Object -First 1
  if ($r) { $rsc4 = [bool]$r.IPv4Enabled }
  $dns = (Get-DnsClientServerAddress -InterfaceIndex $net.ifIndex -AddressFamily IPv4).ServerAddresses -join ','
}
$vbs = (Get-CimInstance -ClassName Win32_DeviceGuard -Namespace root\Microsoft\Windows\DeviceGuard).VirtualizationBasedSecurityStatus
$bcd = (bcdedit.exe /enum '{current}' 2>$null | Select-String 'hypervisorlaunchtype') -join ''
$hvOff = $bcd -match 'Off'
$telemList = @('DiagTrack','ESRV_SVC_QUEENCREEK','SystemUsageReportSvc_QUEENCREEK','IntelCollectorService','IntelTelemetryAgent','dptftcs','NvTelemetryContainer')
$runningTelem = @(Get-Service -Name $telemList -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Running' }).Count
[PSCustomObject]@{
  mc = [bool]$mm.MemoryCompression
  pc = [bool]$mm.PageCombining
  ap = [bool]$mm.ApplicationPreLaunch
  net_name = $netName
  rsc4 = $rsc4
  dns = $dns
  vbs = [int]$vbs
  hv_off = [bool]$hvOff
  running_telem = $runningTelem
} | ConvertTo-Json -Compress
"#;

    let probe = run_powershell(ps_probe)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());

    let mc = probe
        .as_ref()
        .and_then(|v| v["mc"].as_bool())
        .unwrap_or(false);
    let pc = probe
        .as_ref()
        .and_then(|v| v["pc"].as_bool())
        .unwrap_or(true);
    let ap = probe
        .as_ref()
        .and_then(|v| v["ap"].as_bool())
        .unwrap_or(true);
    let net_name = probe
        .as_ref()
        .and_then(|v| v["net_name"].as_str())
        .unwrap_or("Adapter");
    let rsc4 = probe
        .as_ref()
        .and_then(|v| v["rsc4"].as_bool())
        .unwrap_or(false);
    let dns = probe
        .as_ref()
        .and_then(|v| v["dns"].as_str())
        .unwrap_or("")
        .to_string();
    let vbs_status = probe.as_ref().and_then(|v| v["vbs"].as_i64()).unwrap_or(0);
    let hv_off = probe
        .as_ref()
        .and_then(|v| v["hv_off"].as_bool())
        .unwrap_or(false);
    let running_telem = probe
        .as_ref()
        .and_then(|v| v["running_telem"].as_u64())
        .unwrap_or(0);

    // 12. Memory Anti-Stutter (MMAgent)
    let mm_ok = mc && !pc && !ap;
    items.push(TweakCheckItem {
        id: "mmagent".into(),
        category: "Memory & SSD".into(),
        label: "Memory Anti-Stutter (MMAgent)".into(),
        description: "Keeps Memory Compression ON (stretches 8-16 GB RAM & lowers SSD heat) while disabling PageCombining & PreLaunch micro-stutters.".into(),
        current: format!(
            "Compress={} | Comb={} | Pre={}",
            if mc { "ON" } else { "OFF" },
            if pc { "ON" } else { "OFF" },
            if ap { "ON" } else { "OFF" }
        ),
        recommended: "ON / OFF / OFF".into(),
        enabled: mm_ok,
        optimal: mm_ok,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: false,
    });

    // 13. Low-Latency Network
    let fast_dns = dns.contains("1.1.1.1") || dns.contains("8.8.8.8") || dns.contains("9.9.9.9");
    let net_ok = !rsc4 && (fast_dns || net_name == "Offline");
    items.push(TweakCheckItem {
        id: "network_latency".into(),
        category: "Network".into(),
        label: format!("Low-Latency Network ({})", net_name),
        description: "Disables Receive Segment Coalescing (RSC) & Nagle's Algorithm and sets Cloudflare/Google DNS (1.1.1.1 / 8.8.8.8) to cut ping spikes.".into(),
        current: format!(
            "RSC={} | DNS={}",
            if rsc4 { "ON" } else { "OFF" },
            if dns.is_empty() { "DHCP" } else { &dns }
        ),
        recommended: "RSC=OFF | 1.1.1.1, 8.8.8.8".into(),
        enabled: net_ok,
        optimal: net_ok,
        counts_toward_score: true,
        impact: "High".into(),
        needs_reboot: true,
    });

    // 14. Telemetry, Widgets & Orphaned Driver Cleanup
    let widgets = reg_get_u32(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
        "TaskbarDa",
    );
    let bg_apps = reg_get_u32(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
        "GlobalUserDisabled",
    );
    let bloat_ok = running_telem == 0 && widgets == Some(0) && bg_apps == Some(1);
    items.push(TweakCheckItem {
        id: "bloat_cleanup".into(),
        category: "System & Bloat".into(),
        label: "Telemetry, Widgets & Orphaned Drivers".into(),
        description: "Turns off Taskbar Widgets, Background Apps, Ad ID, telemetry services, and broken missing .sys drivers while keeping OEM fan tools safe.".into(),
        current: format!(
            "Telem={} | Widgets={} | BgApps={}",
            running_telem,
            if widgets == Some(0) { "OFF" } else { "ON" },
            if bg_apps == Some(1) { "OFF" } else { "ON" }
        ),
        recommended: "0 Telem | OFF | OFF".into(),
        enabled: bloat_ok,
        optimal: bloat_ok,
        counts_toward_score: true,
        impact: "Medium".into(),
        needs_reboot: false,
    });

    // 15. Disable VBS / Hypervisor (Optional Advanced FPS Boost)
    let vbs_disabled = hv_off || vbs_status == 0;
    items.push(TweakCheckItem {
        id: "disable_vbs".into(),
        category: "Advanced".into(),
        label: "Disable VBS / Hypervisor (+5–12% FPS)".into(),
        description: "Optional competitive FPS boost: disables Windows Hypervisor overhead for higher CPU & 1% low FPS. Pauses WSL2 & Hyper-V VMs until switched OFF.".into(),
        current: if vbs_disabled { "Disabled (Max FPS)".into() } else { "Running (VMs Active)".into() },
        recommended: "Optional (+FPS vs VMs)".into(),
        enabled: vbs_disabled,
        optimal: true,
        counts_toward_score: false,
        impact: "Caution".into(),
        needs_reboot: true,
    });

    let scored: Vec<&TweakCheckItem> = items.iter().filter(|i| i.counts_toward_score).collect();
    let optimal_count = scored.iter().filter(|i| i.optimal).count();
    let total_count = scored.len();
    let score = if total_count > 0 {
        ((optimal_count as f64 / total_count as f64) * 100.0).round() as u32
    } else {
        100
    };

    TweakStatusSnapshot {
        score,
        optimal_count,
        total_count,
        vbs_running: vbs_status == 2,
        has_backup: backup_file_path().exists(),
        items,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingResult {
    pub target: String,
    pub label: String,
    pub min_ms: f64,
    pub avg_ms: f64,
    pub max_ms: f64,
    pub jitter_ms: f64,
    pub loss_pct: u32,
}

pub fn run_ping_diagnostics() -> Vec<PingResult> {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$gw = (Get-NetIPConfiguration | Where-Object { $_.IPv4DefaultGateway } | Select-Object -First 1).IPv4DefaultGateway.NextHop
if (-not $gw) { Write-Output '[]'; exit 0 }
$targets = @(
  @{ ip = $gw; label = 'Router Gateway' },
  @{ ip = '1.1.1.1'; label = 'Cloudflare DNS' },
  @{ ip = '8.8.8.8'; label = 'Google DNS' }
)
$res = @()
foreach ($t in $targets) {
  $p = Test-Connection -ComputerName $t.ip -Count 4 -ErrorAction SilentlyContinue
  if ($p) {
    $times = $p | Select-Object -ExpandProperty ResponseTime
    $min = ($times | Measure-Object -Minimum).Minimum
    $max = ($times | Measure-Object -Maximum).Maximum
    $avg = [math]::Round(($times | Measure-Object -Average).Average, 1)
    $loss = [math]::Round(((4 - $p.Count) / 4.0) * 100)
    $res += [PSCustomObject]@{ target=$t.ip; label=$t.label; min_ms=[double]$min; avg_ms=[double]$avg; max_ms=[double]$max; jitter_ms=[double]($max-$min); loss_pct=[int]$loss }
  } else {
    $res += [PSCustomObject]@{ target=$t.ip; label=$t.label; min_ms=0; avg_ms=0; max_ms=0; jitter_ms=0; loss_pct=100 }
  }
}
$res | ConvertTo-Json -Compress
"#;

    let raw = match run_powershell(script) {
        Ok(s) => s,
        Err(_) => return vec![],
    };
    if raw.starts_with('[') {
        serde_json::from_str(&raw).unwrap_or_default()
    } else if raw.starts_with('{') {
        serde_json::from_str::<PingResult>(&raw)
            .map(|x| vec![x])
            .unwrap_or_default()
    } else {
        vec![]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditFinding {
    pub severity: String,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepAuditReport {
    pub generated_at: String,
    pub computer_name: String,
    pub os_summary: String,
    pub hardware_summary: String,
    pub findings: Vec<AuditFinding>,
    pub raw_report: String,
}

pub fn execute_deep_audit(is_admin_flag: bool, profile: &LaptopProfile) -> DeepAuditReport {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$os = Get-CimInstance Win32_OperatingSystem
$bios = Get-CimInstance Win32_BIOS
$cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$uptime = (Get-Date) - $os.LastBootUpTime
$vols = @(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object {
  $fr=[math]::Round($_.FreeSpace/1GB,1); $sz=[math]::Round($_.Size/1GB,1)
  $pct=if($_.Size -gt 0){[math]::Round(($_.FreeSpace/$_.Size)*100,1)}else{0}
  [PSCustomObject]@{ Drive=$_.DeviceID; FreeGB=$fr; TotalGB=$sz; FreePct=$pct }
})
$rel = Get-PhysicalDisk | Get-StorageReliabilityCounter | Select-Object -First 1 Temperature, Wear
$badDev = @(Get-CimInstance Win32_PnPEntity | Where-Object { $_.ConfigManagerErrorCode -ne 0 } | Select-Object Name, ConfigManagerErrorCode)
$sysErr = @(Get-WinEvent -FilterHashtable @{ LogName='System'; Level=1,2; StartTime=$os.LastBootUpTime } -MaxEvents 50 | Group-Object ProviderName, Id | Select-Object Count, Name)
$topProcs = @(Get-Process | Group-Object Name | ForEach-Object {
  [PSCustomObject]@{ Name=$_.Name; Count=$_.Count; RAM_MB=[math]::Round(($_.Group | Measure-Object WorkingSet64 -Sum).Sum/1MB,1) }
} | Sort-Object RAM_MB -Descending | Select-Object -First 10)
$trim = (fsutil behavior query DisableDeleteNotify 2>$null) -join ' | '
$battStatic = Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData | Select-Object -First 1
$battFull = Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity | Select-Object -First 1
$battHealth = if ($battStatic -and $battFull -and $battStatic.DesignedCapacity -gt 0) {
  [math]::Round(($battFull.FullChargedCapacity / $battStatic.DesignedCapacity) * 100, 1)
} else { $null }
[PSCustomObject]@{
  computer = $env:COMPUTERNAME
  os = "$($os.Caption) ($($cv.DisplayVersion) Build $($cv.CurrentBuild).$($cv.UBR))"
  bios = "$($bios.SMBIOSBIOSVersion)"
  uptime = "$($uptime.Days)d $($uptime.Hours)h $($uptime.Minutes)m"
  ssd_temp = $rel.Temperature
  ssd_wear = $rel.Wear
  trim = $trim
  batt_health = $battHealth
  volumes = $vols
  bad_devices = $badDev
  sys_errors = $sysErr
  top_procs = $topProcs
} | ConvertTo-Json -Depth 5 -Compress
"#;

    let tweaks = collect_tweak_statuses();
    let pings = run_ping_diagnostics();
    let data = run_powershell(script)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let computer_name = data["computer"].as_str().unwrap_or("LAPTOP").to_string();
    let os_summary = data["os"].as_str().unwrap_or("Windows 10/11").to_string();
    let bios_ver = data["bios"].as_str().unwrap_or("Unknown");
    let hardware_summary = format!(
        "{} {} | {} | {} ({:.0} GB VRAM) | BIOS {}",
        profile.manufacturer,
        profile.model,
        profile.cpu_name,
        profile.primary_gpu_name,
        profile.primary_vram_gb,
        bios_ver
    );

    let mut findings: Vec<AuditFinding> = Vec::new();
    if !is_admin_flag {
        findings.push(AuditFinding {
            severity: "INFO".into(),
            category: "PERMISSIONS".into(),
            message: "Running in Standard mode. Click 'Relaunch as Admin' to toggle settings or read full SMART/Event Logs.".into(),
        });
    }
    if profile.ram_channels == "Single-Channel" {
        findings.push(AuditFinding {
            severity: "HIGH".into(),
            category: "MEMORY".into(),
            message: "Single-channel RAM detected (1 stick). Adding a matching 2nd RAM stick boosts laptop FPS by 15-30%.".into(),
        });
    }
    if !profile.on_ac_power && profile.is_laptop {
        findings.push(AuditFinding {
            severity: "WARN".into(),
            category: "POWER".into(),
            message: "Laptop is on battery. Plug in AC power for full CPU/GPU gaming performance."
                .into(),
        });
    }
    if let Some(bh) = data["batt_health"].as_f64() {
        if bh < 75.0 {
            findings.push(AuditFinding {
                severity: "WARN".into(),
                category: "BATTERY".into(),
                message: format!("Battery health is {:.1}% of design capacity.", bh),
            });
        }
    }
    for item in &tweaks.items {
        if item.counts_toward_score && !item.optimal {
            findings.push(AuditFinding {
                severity: if item.impact == "High" {
                    "HIGH"
                } else {
                    "WARN"
                }
                .into(),
                category: item.category.clone(),
                message: format!(
                    "{} is '{}' (recommended: {}).",
                    item.label, item.current, item.recommended
                ),
            });
        }
    }
    if let Some(temp) = data["ssd_temp"].as_i64() {
        if temp >= 65 {
            findings.push(AuditFinding {
                severity: "WARN".into(),
                category: "STORAGE".into(),
                message: format!(
                    "NVMe SSD temperature is warm ({} C). Elevate laptop rear for airflow.",
                    temp
                ),
            });
        }
    }
    if let Some(vols) = data["volumes"].as_array() {
        for v in vols {
            let pct = v["FreePct"].as_f64().unwrap_or(100.0);
            if pct < 15.0 {
                findings.push(AuditFinding {
                    severity: "HIGH".into(),
                    category: "STORAGE".into(),
                    message: format!(
                        "Drive {} has only {:.1}% free space.",
                        v["Drive"].as_str().unwrap_or("?"),
                        pct
                    ),
                });
            }
        }
    }
    for p in &pings {
        if p.loss_pct > 0 {
            findings.push(AuditFinding {
                severity: "HIGH".into(),
                category: "NETWORK".into(),
                message: format!(
                    "Packet loss ({}%) to {} ({}).",
                    p.loss_pct, p.label, p.target
                ),
            });
        } else if p.jitter_ms >= 25.0 {
            findings.push(AuditFinding {
                severity: "WARN".into(),
                category: "NETWORK".into(),
                message: format!(
                    "Ping jitter {:.0}ms to {} ({}).",
                    p.jitter_ms, p.label, p.target
                ),
            });
        }
    }
    if let Some(bads) = data["bad_devices"].as_array() {
        for b in bads {
            let code = b["ConfigManagerErrorCode"].as_i64().unwrap_or(0);
            let name = b["Name"].as_str().unwrap_or("Unknown");
            findings.push(AuditFinding {
                severity: if code == 22 { "INFO" } else { "HIGH" }.into(),
                category: "DRIVERS".into(),
                message: format!(
                    "Device '{}' Code {}{}.",
                    name,
                    code,
                    if code == 22 { " (Disabled)" } else { "" }
                ),
            });
        }
    }
    if let Some(errs) = data["sys_errors"].as_array() {
        for e in errs {
            findings.push(AuditFinding {
                severity: "WARN".into(),
                category: "EVENTLOG".into(),
                message: format!(
                    "Post-boot System error: {} ({}x).",
                    e["Name"].as_str().unwrap_or("Unknown"),
                    e["Count"].as_i64().unwrap_or(1)
                ),
            });
        }
    }

    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let mut txt = String::new();
    txt.push_str("========================================================================\n");
    txt.push_str("  VOLTOPT — UNIVERSAL LAPTOP HARDWARE & SETTINGS AUDIT REPORT\n");
    txt.push_str("  Author: YounesBDz | GitHub: https://github.com/YounesBDz/voltopt\n");
    txt.push_str("========================================================================\n");
    txt.push_str(&format!("Generated:    {}\n", generated_at));
    txt.push_str(&format!(
        "Computer:     {} | Admin: {}\n",
        computer_name, is_admin_flag
    ));
    txt.push_str(&format!("OS:           {}\n", os_summary));
    txt.push_str(&format!(
        "Laptop:       {} {} (BIOS {})\n",
        profile.manufacturer, profile.model, bios_ver
    ));
    txt.push_str(&format!(
        "CPU:          {} ({}C/{}T, {})\n",
        profile.cpu_name, profile.physical_cores, profile.logical_threads, profile.cpu_vendor
    ));
    txt.push_str(&format!(
        "Memory:       {:.1} GB ({} @ {} MHz)\n",
        profile.ram_total_gb, profile.ram_channels, profile.ram_speed_mhz
    ));
    txt.push_str(&format!(
        "Display:      {} @ {}Hz | Network: {} ({})\n",
        profile.display_resolution,
        profile.display_refresh_hz,
        profile.active_net_name,
        profile.active_net_type
    ));
    for g in &profile.gpus {
        txt.push_str(&format!(
            "GPU:          {} [{}] | {:.1} GB VRAM | Driver {}\n",
            g.name, g.vendor, g.vram_gb, g.driver
        ));
    }
    txt.push_str(&format!(
        "VoltOpt Score: {}/100 ({}/{} core checks optimal)\n\n",
        tweaks.score, tweaks.optimal_count, tweaks.total_count
    ));

    txt.push_str("--- ALL 15 SETTINGS STATUS ---\n");
    for item in &tweaks.items {
        let tag = if item.enabled { "ON  " } else { "OFF " };
        txt.push_str(&format!(
            "  [{}] [{}] {} => {}\n",
            tag, item.category, item.label, item.current
        ));
    }

    txt.push_str("\n--- NETWORK PING & JITTER ---\n");
    if pings.is_empty() {
        txt.push_str("  Offline (no active gateway detected — skipped internet ping).\n");
    } else {
        for p in &pings {
            txt.push_str(&format!(
                "  {} ({}): Min={:.0}ms | Avg={:.1}ms | Max={:.0}ms | Jitter={:.0}ms | Loss={}%\n",
                p.label, p.target, p.min_ms, p.avg_ms, p.max_ms, p.jitter_ms, p.loss_pct
            ));
        }
    }

    txt.push_str("\n--- DETECTED FINDINGS ---\n");
    if findings.is_empty() {
        txt.push_str("  All checks optimal! 0 issues found.\n");
    } else {
        for f in &findings {
            txt.push_str(&format!(
                "  * [{}] [{}] {}\n",
                f.severity, f.category, f.message
            ));
        }
    }

    DeepAuditReport {
        generated_at,
        computer_name,
        os_summary,
        hardware_summary,
        findings,
        raw_report: txt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluate_process_output_rejects_nonzero_exit_even_with_stdout() {
        let res = evaluate_process_output("powercfg.exe", Some(1), false, "Some stdout output", "");
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(err.contains("exit code Some(1)"));
        assert!(err.contains("Some stdout output"));
    }

    #[test]
    fn evaluate_process_output_prefers_stderr_on_failure_and_trims_stdout_on_success() {
        let err = evaluate_process_output("reg.exe", Some(5), false, "out", "Access is denied.")
            .unwrap_err();
        assert!(err.contains("Access is denied."));

        let ok = evaluate_process_output("echo", Some(0), true, "  hello world \r\n", "ignored")
            .unwrap();
        assert_eq!(ok, "hello world");
    }

    #[test]
    fn run_hidden_propagates_nonzero_exit_code_with_stdout() {
        let res = run_hidden("cmd.exe", &["/C", "echo fake_success & exit /b 5"]);
        assert!(
            res.is_err(),
            "run_hidden must NOT treat non-zero exit code as Ok when stdout is non-empty"
        );
        let msg = res.unwrap_err();
        assert!(msg.contains("5"), "expected exit code 5 in error: {msg}");
    }

    #[test]
    fn run_hidden_succeeds_on_zero_exit_code() {
        let out = run_hidden("cmd.exe", &["/C", "echo voltopt_ok"]).unwrap();
        assert_eq!(out, "voltopt_ok");
    }

    #[test]
    fn telemetry_collection_handles_minimal_hardware_fallback_profile() {
        let fallback = LaptopProfile {
            manufacturer: "Generic".into(),
            model: "Fallback Machine".into(),
            is_laptop: false,
            cpu_vendor: "Other".into(),
            cpu_name: "Unknown CPU".into(),
            physical_cores: 0,
            logical_threads: 0,
            ram_total_gb: 0.0,
            ram_channels: "Unknown".into(),
            ram_speed_mhz: 0,
            gpus: Vec::new(),
            primary_gpu_name: "Integrated Graphics".into(),
            primary_gpu_vendor: "Other".into(),
            primary_vram_gb: 0.0,
            display_refresh_hz: 60,
            display_resolution: "1920x1080".into(),
            active_net_name: "Offline".into(),
            active_net_type: "Offline".into(),
            battery_pct: None,
            on_ac_power: true,
            has_backup: false,
        };
        let mut sys = System::new().unwrap();
        let mut cache = TelemetryCache::default();
        let t = collect_live_telemetry(&mut sys, &mut cache, false, &fallback);
        assert!(t.ram_total_gb >= 0.0);
        assert!(!t.timestamp.is_empty());
    }
}
