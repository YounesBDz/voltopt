// VoltOpt v3.0 — RAM Manager, Storage, PC Cleaner, Startup, Processes, Drivers, Security & Restore Points
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

use crate::system::{run_hidden, run_powershell};
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use winreg::enums::*;
use winreg::RegKey;

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
const DISABLED_REG_PREFIX: &str = "voltopt-disabled:";
const DISABLED_FILE_SUFFIX: &str = ".voltopt-disabled";
const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

const PROTECTED_PROCS: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "winlogon.exe",
    "dwm.exe",
    "explorer.exe",
    "voltopt.exe",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryOverview {
    pub total_gb: f64,
    pub used_gb: f64,
    pub available_gb: f64,
    pub cached_gb: f64,
    pub pressure_pct: u32,
    pub top_processes: Vec<ProcessItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessItem {
    pub pid: u32,
    pub name: String,
    pub memory_mb: f64,
    pub cpu_pct: f32,
    pub protected: bool,
    pub high_resource: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub scope: String,
    pub scope_label: String,
    pub enabled: bool,
    pub requires_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanCategory {
    pub id: String,
    pub label: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub total_fmt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanScanReport {
    pub total_files: usize,
    pub total_bytes: u64,
    pub total_fmt: String,
    pub categories: Vec<CleanCategory>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanResult {
    pub deleted_files: usize,
    pub deleted_fmt: String,
    pub skipped_files: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskNode {
    pub name: String,
    pub full_path: String,
    pub size_fmt: String,
    pub bytes: u64,
    pub pct: f32,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskReport {
    pub path: String,
    pub parent_path: Option<String>,
    pub total_files: usize,
    pub total_fmt: String,
    pub entries: Vec<DiskNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverItem {
    pub device_class: String,
    pub device_name: String,
    pub manufacturer: String,
    pub version: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityOverview {
    pub defender_enabled: bool,
    pub realtime_protection: bool,
    pub signature_age_days: i64,
    pub firewall_domain: bool,
    pub firewall_private: bool,
    pub firewall_public: bool,
    pub secure_boot: bool,
    pub windows_update_service: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestorePointItem {
    pub sequence_number: u32,
    pub description: String,
    pub created_at: String,
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if bytes < 1024 {
        format!("{bytes} B")
    } else if b < MIB {
        format!("{:.1} KiB", b / KIB)
    } else if b < GIB {
        format!("{:.1} MiB", b / MIB)
    } else {
        format!("{:.2} GiB", b / GIB)
    }
}

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink() || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

pub fn is_protected_proc(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    PROTECTED_PROCS.iter().any(|p| *p == lower)
}

pub fn get_processes_list(sys: &mut System) -> Vec<ProcessItem> {
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_memory().with_cpu(),
    );
    let own = std::process::id();
    let mut items: Vec<ProcessItem> = sys
        .processes()
        .iter()
        .map(|(pid, p)| {
            let pid_u32 = pid.as_u32();
            let name = p.name().to_string_lossy().to_string();
            let mb = (p.memory() as f64 / 1_048_576.0 * 10.0).round() / 10.0;
            let cpu = p.cpu_usage();
            ProcessItem {
                pid: pid_u32,
                protected: pid_u32 == own || is_protected_proc(&name),
                high_resource: mb >= 350.0 || cpu >= 15.0,
                name,
                memory_mb: mb,
                cpu_pct: cpu,
            }
        })
        .collect();
    items.sort_by(|a, b| {
        b.memory_mb
            .partial_cmp(&a.memory_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.pid.cmp(&b.pid))
    });
    items
}

pub fn get_memory_overview(sys: &mut System) -> MemoryOverview {
    sys.refresh_memory();
    let total = sys.total_memory();
    let used = sys.used_memory();
    let avail = sys.available_memory();
    let free = sys.free_memory();
    let cached = avail.saturating_sub(free);
    let pressure_pct = if total == 0 {
        0
    } else {
        ((used as f64 / total as f64) * 100.0).round() as u32
    };
    let mut procs = get_processes_list(sys);
    procs.truncate(20);

    MemoryOverview {
        total_gb: (total as f64 / 1_073_741_824.0 * 100.0).round() / 100.0,
        used_gb: (used as f64 / 1_073_741_824.0 * 100.0).round() / 100.0,
        available_gb: (avail as f64 / 1_073_741_824.0 * 100.0).round() / 100.0,
        cached_gb: (cached as f64 / 1_073_741_824.0 * 100.0).round() / 100.0,
        pressure_pct,
        top_processes: procs,
    }
}

pub fn close_user_process(sys: &mut System, pid: u32) -> Result<String, String> {
    if pid == std::process::id() {
        return Err("Cannot close VoltOpt itself.".into());
    }
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let target = sys
        .process(Pid::from_u32(pid))
        .ok_or_else(|| format!("Process PID {pid} not found."))?;
    let name = target.name().to_string_lossy().to_string();
    if is_protected_proc(&name) {
        return Err(format!(
            "Refusing to terminate protected Windows process '{name}'."
        ));
    }
    if target.kill() {
        Ok(format!("Closed {name} (PID {pid})."))
    } else {
        Err(format!(
            "Unable to close {name} (PID {pid}). Administrator privileges may be required."
        ))
    }
}

fn junk_roots() -> Vec<(&'static str, &'static str, PathBuf)> {
    let mut out = Vec::new();
    let temp = std::env::var_os("TEMP")
        .or_else(|| std::env::var_os("TMP"))
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    out.push(("user-temp", "User Temp", temp));

    let sys_root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    out.push(("win-temp", "Windows Temp", sys_root.join("Temp")));

    let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    out.push((
        "recycle-bin",
        "Recycle Bin",
        PathBuf::from(format!(r"{sys_drive}\$Recycle.Bin")),
    ));

    if let Some(la) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        out.push((
            "chrome",
            "Chrome Cache",
            la.join("Google")
                .join("Chrome")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        ));
        out.push((
            "edge",
            "Edge Cache",
            la.join("Microsoft")
                .join("Edge")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        ));
        out.push((
            "brave",
            "Brave Cache",
            la.join("BraveSoftware")
                .join("Brave-Browser")
                .join("User Data")
                .join("Default")
                .join("Cache"),
        ));
        out.push(("dumps", "App Crash Dumps", la.join("CrashDumps")));
    }
    out
}

fn walk_files(root: &Path, out: &mut Vec<(PathBuf, u64)>) {
    let Ok(m) = fs::symlink_metadata(root) else {
        return;
    };
    if is_symlink_or_reparse(&m) || !m.is_dir() {
        return;
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(meta) = fs::symlink_metadata(&p) else {
                continue;
            };
            if is_symlink_or_reparse(&meta) {
                continue;
            }
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file() {
                out.push((p, meta.len()));
            }
        }
    }
}

pub fn scan_junk_files() -> CleanScanReport {
    let mut categories = Vec::new();
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;
    for (id, label, root) in junk_roots() {
        let mut found = Vec::new();
        walk_files(&root, &mut found);
        let cnt = found.len();
        let bytes: u64 = found.iter().map(|(_, b)| *b).sum();
        total_files += cnt;
        total_bytes += bytes;
        categories.push(CleanCategory {
            id: id.into(),
            label: label.into(),
            file_count: cnt,
            total_bytes: bytes,
            total_fmt: format_bytes(bytes),
        });
    }
    CleanScanReport {
        total_files,
        total_bytes,
        total_fmt: format_bytes(total_bytes),
        categories,
    }
}

pub fn clean_junk_categories(selected: Vec<String>) -> CleanResult {
    let mut deleted_files = 0usize;
    let mut deleted_bytes = 0u64;
    let mut skipped_files = 0usize;
    for (id, _, root) in junk_roots() {
        if !selected.iter().any(|s| s == id) {
            continue;
        }
        let mut found = Vec::new();
        walk_files(&root, &mut found);
        for (p, sz) in found {
            match fs::remove_file(&p) {
                Ok(()) => {
                    deleted_files += 1;
                    deleted_bytes += sz;
                }
                Err(_) => skipped_files += 1,
            }
        }
    }
    let deleted_fmt = format_bytes(deleted_bytes);
    let message = format!(
        "Cleaned {deleted_files} junk file(s) ({deleted_fmt} freed). {skipped_files} in-use file(s) safely skipped."
    );
    CleanResult {
        deleted_files,
        deleted_fmt,
        skipped_files,
        message,
    }
}

pub fn analyze_folder(target: &str) -> Result<DiskReport, String> {
    let path = PathBuf::from(target.trim());
    let meta = fs::symlink_metadata(&path).map_err(|_| format!("Folder not found: {target}"))?;
    if !meta.is_dir() {
        return Err(format!("Not a directory: {target}"));
    }
    let rd = fs::read_dir(&path).map_err(|e| format!("Cannot read directory: {e}"))?;
    let mut raw = Vec::new();
    let mut total_files = 0usize;
    let mut total_bytes = 0u64;

    for e in rd.flatten() {
        let cp = e.path();
        let Ok(cm) = fs::symlink_metadata(&cp) else {
            continue;
        };
        if is_symlink_or_reparse(&cm) {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if cm.is_dir() {
            let mut sub = Vec::new();
            walk_files(&cp, &mut sub);
            let f = sub.len();
            let b: u64 = sub.iter().map(|(_, s)| *s).sum();
            total_files += f;
            total_bytes += b;
            raw.push((name, cp.to_string_lossy().to_string(), b, true));
        } else if cm.is_file() {
            let b = cm.len();
            total_files += 1;
            total_bytes += b;
            raw.push((name, cp.to_string_lossy().to_string(), b, false));
        }
    }
    raw.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));

    let entries = raw
        .into_iter()
        .take(120)
        .map(|(name, full_path, bytes, is_dir)| DiskNode {
            name,
            full_path,
            size_fmt: format_bytes(bytes),
            bytes,
            pct: if total_bytes == 0 {
                0.0
            } else {
                ((bytes as f64 / total_bytes as f64) * 100.0) as f32
            },
            is_dir,
        })
        .collect();

    Ok(DiskReport {
        path: path.to_string_lossy().to_string(),
        parent_path: path.parent().map(|p| p.to_string_lossy().to_string()),
        total_files,
        total_fmt: format_bytes(total_bytes),
        entries,
    })
}

pub fn list_startup_items() -> Vec<StartupItem> {
    let mut items = Vec::new();
    for (root, scope, label, admin) in [
        (HKEY_CURRENT_USER, "hkcu-run", "User Registry", false),
        (HKEY_LOCAL_MACHINE, "hklm-run", "System Registry", true),
    ] {
        if let Ok(key) = RegKey::predef(root).open_subkey_with_flags(RUN_KEY_PATH, KEY_READ) {
            for (raw_name, raw_val) in key.enum_values().flatten() {
                if raw_name.is_empty() {
                    continue;
                }
                let (name, enabled) = match raw_name.strip_prefix(DISABLED_REG_PREFIX) {
                    Some(orig) if !orig.is_empty() => (orig.to_string(), false),
                    _ => (raw_name, true),
                };
                items.push(StartupItem {
                    id: format!("{scope}:{name}"),
                    name,
                    command: raw_val.to_string(),
                    scope: scope.into(),
                    scope_label: label.into(),
                    enabled,
                    requires_admin: admin,
                });
            }
        }
    }
    items.sort_by_key(|i| i.id.to_ascii_lowercase());
    items
}

pub fn toggle_startup_item(id: &str, enable: bool) -> Result<String, String> {
    let Some((scope, name)) = id.split_once(':') else {
        return Err(format!("Invalid startup id: {id}"));
    };
    let root = match scope {
        "hkcu-run" => HKEY_CURRENT_USER,
        "hklm-run" => HKEY_LOCAL_MACHINE,
        _ => return Err(format!("Unsupported startup scope: {scope}")),
    };
    let key = RegKey::predef(root)
        .open_subkey_with_flags(RUN_KEY_PATH, KEY_READ | KEY_SET_VALUE)
        .map_err(|e| format!("Cannot modify {scope} (Admin may be required): {e}"))?;
    let disabled = format!("{DISABLED_REG_PREFIX}{name}");
    let (from, to) = if enable {
        (disabled.as_str(), name)
    } else {
        (name, disabled.as_str())
    };
    let val = key
        .get_raw_value(from)
        .map_err(|_| format!("Entry '{name}' not found in expected state."))?;
    key.set_raw_value(to, &val).map_err(|e| e.to_string())?;
    key.delete_value(from).map_err(|e| e.to_string())?;
    let _ = DISABLED_FILE_SUFFIX;
    Ok(format!(
        "{} startup app '{name}'.",
        if enable { "Enabled" } else { "Disabled" }
    ))
}

pub fn get_signed_drivers() -> Vec<DriverItem> {
    let ps = r#"
$ErrorActionPreference='SilentlyContinue'
$classes = @('Display','Net','MEDIA','DiskDrive','SCSIAdapter','USB','Bluetooth')
$list = @(Get-CimInstance Win32_PnPSignedDriver | Where-Object { $_.DeviceName -and ($classes -contains $_.DeviceClass) } | Select-Object -First 45 | ForEach-Object {
  [PSCustomObject]@{
    device_class = "$($_.DeviceClass)"
    device_name = "$($_.DeviceName)"
    manufacturer = "$($_.Manufacturer)"
    version = "$($_.DriverVersion)"
    date = if ($_.DriverDate) { $_.DriverDate.ToString('yyyy-MM-dd') } else { '—' }
  }
})
$list | ConvertTo-Json -Compress
"#;
    let Ok(raw) = run_powershell(ps) else {
        return Vec::new();
    };
    if let Ok(arr) = serde_json::from_str::<Vec<DriverItem>>(&raw) {
        return arr;
    }
    if let Ok(one) = serde_json::from_str::<DriverItem>(&raw) {
        return vec![one];
    }
    Vec::new()
}

pub fn get_security_overview() -> SecurityOverview {
    let ps = r#"
$ErrorActionPreference='SilentlyContinue'
$mp = Get-MpComputerStatus
$fw = Get-NetFirewallProfile
$sb = try { Confirm-SecureBootUEFI } catch { $false }
$wu = (Get-Service wuauserv).Status
[PSCustomObject]@{
  av = [bool]$mp.AntivirusEnabled
  rtp = [bool]$mp.RealTimeProtectionEnabled
  sigAge = if ($null -ne $mp.AntivirusSignatureAge) { [int]$mp.AntivirusSignatureAge } else { -1 }
  fwDom = [bool](($fw | Where-Object Name -eq 'Domain').Enabled)
  fwPri = [bool](($fw | Where-Object Name -eq 'Private').Enabled)
  fwPub = [bool](($fw | Where-Object Name -eq 'Public').Enabled)
  sb = [bool]$sb
  wu = "$wu"
} | ConvertTo-Json -Compress
"#;
    let v: serde_json::Value = run_powershell(ps)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    SecurityOverview {
        defender_enabled: v["av"].as_bool().unwrap_or(false),
        realtime_protection: v["rtp"].as_bool().unwrap_or(false),
        signature_age_days: v["sigAge"].as_i64().unwrap_or(-1),
        firewall_domain: v["fwDom"].as_bool().unwrap_or(false),
        firewall_private: v["fwPri"].as_bool().unwrap_or(false),
        firewall_public: v["fwPub"].as_bool().unwrap_or(false),
        secure_boot: v["sb"].as_bool().unwrap_or(false),
        windows_update_service: v["wu"].as_str().unwrap_or("Unknown").to_string(),
    }
}

pub fn run_defender_cmd(action: &str) -> Result<String, String> {
    match action {
        "quick_scan" => {
            run_powershell("Start-MpScan -ScanType QuickScan")?;
            Ok("Microsoft Defender Quick Scan finished.".into())
        }
        "update_defs" => {
            run_powershell("Update-MpSignature")?;
            Ok("Microsoft Defender definitions updated.".into())
        }
        _ => Err(format!("Unknown Defender action: {action}")),
    }
}

pub fn list_win_restore_points() -> Vec<RestorePointItem> {
    let ps = r#"
$ErrorActionPreference='SilentlyContinue'
@(Get-ComputerRestorePoint | Select-Object -Last 8 | ForEach-Object {
  [PSCustomObject]@{
    sequence_number = [int]$_.SequenceNumber
    description = "$($_.Description)"
    created_at = "$($_.CreationTime)"
  }
}) | ConvertTo-Json -Compress
"#;
    let Ok(raw) = run_powershell(ps) else {
        return Vec::new();
    };
    if let Ok(arr) = serde_json::from_str::<Vec<RestorePointItem>>(&raw) {
        return arr;
    }
    if let Ok(one) = serde_json::from_str::<RestorePointItem>(&raw) {
        return vec![one];
    }
    Vec::new()
}

pub fn create_win_restore_point(desc: &str, is_admin: bool) -> Result<String, String> {
    if !is_admin {
        return Err(
            "Administrator privileges are required to create a System Restore Point.".into(),
        );
    }
    let clean = desc.replace('\'', "");
    let label = if clean.trim().is_empty() {
        "VoltOpt Restore Point"
    } else {
        clean.trim()
    };
    run_powershell(&format!(
        "Checkpoint-Computer -Description '{label}' -RestorePointType 'MODIFY_SETTINGS'"
    ))?;
    Ok(format!("Created System Restore Point: '{label}'."))
}

pub fn launch_win_tool(tool: &str) -> Result<String, String> {
    let (target, label) = match tool {
        "taskmgr" => ("taskmgr.exe", "Task Manager"),
        "resmon" => ("resmon.exe", "Resource Monitor"),
        "cleanmgr" => ("cleanmgr.exe", "Disk Cleanup"),
        "services" => ("services.msc", "Windows Services"),
        "eventvwr" => ("eventvwr.msc", "Event Viewer"),
        "devmgmt" => ("devmgmt.msc", "Device Manager"),
        "control" => ("control.exe", "Control Panel"),
        "powercfg" => ("powercfg.cpl", "Power Options"),
        "display" => ("ms-settings:display", "Display Settings"),
        "graphics" => (
            "ms-settings:display-advancedgraphics",
            "Windows Graphics Settings",
        ),
        "windows_update" => ("ms-settings:windowsupdate", "Windows Update"),
        "windows_security" => ("windowsdefender://", "Windows Security"),
        "storage_sense" => ("ms-settings:storagesense", "Storage Sense"),
        "game_mode" => ("ms-settings:gaming-gamemode", "Windows Game Mode"),
        "flush_dns" => {
            let out = run_hidden("ipconfig.exe", &["/flushdns"])?;
            return Ok(if out.is_empty() {
                "Flushed DNS resolver cache.".into()
            } else {
                out
            });
        }
        _ => return Err(format!("Unknown tool: {tool}")),
    };
    run_hidden("cmd.exe", &["/C", "start", "", target])?;
    Ok(format!("Opened {label}."))
}
