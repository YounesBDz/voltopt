// VoltOpt — Universal Gaming Optimizer, Per-Setting Toggles & Auto-Backup Engine
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

use crate::system::{
    backup_file_path, parse_powercfg_ac, reg_get_multi_string, reg_get_string, reg_get_u32,
    run_hidden, run_powershell, touched_file_path, LaptopProfile,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyOptions {
    pub power_plan: bool,
    pub gpu_gaming: bool,
    pub memory: bool,
    pub network: bool,
    pub bloat_and_errors: bool,
    pub cool_mode: bool,
    pub disable_vbs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionStepResult {
    pub status: String, // "ok" | "warn" | "error"
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionReport {
    pub success: bool,
    pub needs_reboot: bool,
    pub steps: Vec<ActionStepResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub exists: bool,
    pub path: String,
    pub created_at: Option<String>,
    pub laptop_model: Option<String>,
    pub adapters_count: usize,
    pub services_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoDiffItem {
    pub key: String,
    pub category: String,
    pub label: String,
    pub current_value: String,
    pub backup_value: String,
    /// "voltopt" | "external" | "unchanged"
    pub status: String,
    pub selected_by_default: bool,
    pub needs_reboot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UndoDiffReport {
    pub has_backup: bool,
    pub backup_created_at: Option<String>,
    pub backup_laptop_model: Option<String>,
    pub voltopt_changed_count: usize,
    pub external_changed_count: usize,
    pub unchanged_count: usize,
    pub items: Vec<UndoDiffItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct TouchedRecord {
    applied_values: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AdapterBackup {
    name: String,
    guid: String,
    rsc_ipv4: bool,
    dns_dhcp: bool,
    dns_servers: Vec<String>,
    tcp_ack_freq: Option<u32>,
    tcp_no_delay: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ServiceBackup {
    name: String,
    start_type: String,
    was_running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LaptopBackup {
    created_at: String,
    laptop_model: String,
    ac_idle_disable: Option<u32>,
    ac_min_proc0: Option<u32>,
    ac_min_proc1: Option<u32>,
    ac_max_proc0: Option<u32>,
    ac_boost_mode: Option<u32>,
    ac_cp_min0: Option<u32>,
    ac_cp_min1: Option<u32>,
    ac_epp0: Option<u32>,
    ac_aspm: Option<u32>,
    ac_wifi_ps: Option<u32>,
    ac_usb_suspend: Option<u32>,
    hags: Option<u32>,
    explorer_gpu_pref: Option<String>,
    dx_global_settings: Option<String>,
    game_mode: Option<u32>,
    game_dvr: Option<u32>,
    app_capture: Option<u32>,
    hist_capture: Option<u32>,
    mm_gpu_prio: Option<u32>,
    mm_prio: Option<u32>,
    mm_sched: Option<String>,
    mm_sfio: Option<String>,
    mm_net_throttle: Option<u32>,
    mm_sys_resp: Option<u32>,
    tdr_delay: Option<u32>,
    paging_files: Option<Vec<String>>,
    mm_compression: bool,
    mm_page_combining: bool,
    mm_prelaunch: bool,
    widgets: Option<u32>,
    bg_apps_disabled: Option<u32>,
    ad_id: Option<u32>,
    adapters: Vec<AdapterBackup>,
    services: Vec<ServiceBackup>,
    hypervisor_launch: String,
}

const TELEMETRY_SERVICES: &[&str] = &[
    "DiagTrack",
    "dmwappushservice",
    "ESRV_SVC_QUEENCREEK",
    "SystemUsageReportSvc_QUEENCREEK",
    "IntelCollectorService",
    "IntelTelemetryAgent",
    "dptftcs",
    "NvTelemetryContainer",
];

const MANUAL_OPTIONAL_SERVICES: &[&str] = &[
    "IntelGraphicsSoftwareService",
    "LGHUBUpdaterService",
    "logi_lamparray_service",
    "Razer Game Manager Service 3",
    "PresentMonSharedService",
];

fn push_ok(steps: &mut Vec<ActionStepResult>, cat: &str, msg: impl Into<String>) {
    steps.push(ActionStepResult {
        status: "ok".into(),
        category: cat.into(),
        message: msg.into(),
    });
}
fn push_warn(steps: &mut Vec<ActionStepResult>, cat: &str, msg: impl Into<String>) {
    steps.push(ActionStepResult {
        status: "warn".into(),
        category: cat.into(),
        message: msg.into(),
    });
}
fn push_err(steps: &mut Vec<ActionStepResult>, cat: &str, msg: impl Into<String>) {
    steps.push(ActionStepResult {
        status: "error".into(),
        category: cat.into(),
        message: msg.into(),
    });
}

fn set_reg_u32(root: winreg::HKEY, path: &str, name: &str, value: u32) -> Result<(), String> {
    let (key, _) = RegKey::predef(root)
        .create_subkey(path)
        .map_err(|e| format!("Reg open {} failed: {}", path, e))?;
    key.set_value(name, &value)
        .map_err(|e| format!("Reg set {}\\{} failed: {}", path, name, e))
}
fn set_reg_string(root: winreg::HKEY, path: &str, name: &str, value: &str) -> Result<(), String> {
    let (key, _) = RegKey::predef(root)
        .create_subkey(path)
        .map_err(|e| format!("Reg open {} failed: {}", path, e))?;
    key.set_value(name, &value)
        .map_err(|e| format!("Reg set {}\\{} failed: {}", path, name, e))
}
fn set_reg_multi_string(
    root: winreg::HKEY,
    path: &str,
    name: &str,
    values: &[String],
) -> Result<(), String> {
    let (key, _) = RegKey::predef(root)
        .create_subkey(path)
        .map_err(|e| format!("Reg open {} failed: {}", path, e))?;
    let owned: Vec<String> = values.to_vec();
    key.set_value(name, &owned)
        .map_err(|e| format!("Reg set {}\\{} failed: {}", path, name, e))
}
fn delete_reg_value(root: winreg::HKEY, path: &str, name: &str) -> Result<(), String> {
    match RegKey::predef(root).open_subkey_with_flags(path, KEY_SET_VALUE) {
        Ok(key) => match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Reg delete {}\\{} failed: {}", path, name, e)),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Reg open {} for delete failed: {}", path, e)),
    }
}

fn powercfg_set_ac(sub: &str, guid: &str, val: &str) -> Result<(), String> {
    run_hidden(
        "powercfg.exe",
        &["/setacvalueindex", "SCHEME_CURRENT", sub, guid, val],
    )
    .map(|_| ())
}

fn powercfg_activate_current() -> Result<(), String> {
    run_hidden("powercfg.exe", &["/setactive", "SCHEME_CURRENT"]).map(|_| ())
}

pub fn read_backup_info_at(path: &std::path::Path) -> BackupInfo {
    let parsed: Option<LaptopBackup> = std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    if let Some(b) = parsed {
        BackupInfo {
            exists: true,
            path: path.to_string_lossy().to_string(),
            created_at: Some(b.created_at),
            laptop_model: Some(b.laptop_model),
            adapters_count: b.adapters.len(),
            services_count: b.services.len(),
        }
    } else {
        BackupInfo {
            exists: false,
            path: path.to_string_lossy().to_string(),
            created_at: None,
            laptop_model: None,
            adapters_count: 0,
            services_count: 0,
        }
    }
}

pub fn verify_backup_file(path: &std::path::Path) -> Result<BackupInfo, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Cannot read backup file {}: {}", path.display(), e))?;
    let parsed: LaptopBackup = serde_json::from_str(&raw)
        .map_err(|e| format!("Backup file {} is corrupt or unreadable: {}", path.display(), e))?;
    if parsed.created_at.trim().is_empty() {
        return Err(format!("Backup file {} has empty metadata.", path.display()));
    }
    Ok(BackupInfo {
        exists: true,
        path: path.to_string_lossy().to_string(),
        created_at: Some(parsed.created_at),
        laptop_model: Some(parsed.laptop_model),
        adapters_count: parsed.adapters.len(),
        services_count: parsed.services.len(),
    })
}

pub fn read_backup_info() -> BackupInfo {
    read_backup_info_at(&backup_file_path())
}

fn capture_laptop_backup(profile: &LaptopProfile) -> Result<LaptopBackup, String> {
    let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
    let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
    let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
    let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";
    let games_key =
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
    let mm_sys = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
    let gpu_pref = r"Software\Microsoft\DirectX\UserGpuPreferences";
    let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";

    let all_svcs: Vec<String> = TELEMETRY_SERVICES
        .iter()
        .chain(MANUAL_OPTIONAL_SERVICES.iter())
        .map(|s| format!("'{}'", s))
        .collect();

    let ps = format!(
        r#"
$ErrorActionPreference='SilentlyContinue'
$mm = Get-MMAgent
$adapters = @(Get-NetAdapter | Where-Object {{ $_.HardwareInterface -eq $true -or $_.Status -eq 'Up' }} | ForEach-Object {{
  $rsc = Get-NetAdapterRsc -Name $_.Name | Select-Object -First 1
  $dnsObj = Get-DnsClientServerAddress -InterfaceIndex $_.ifIndex -AddressFamily IPv4
  $ifKey = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($_.InterfaceGuid)"
  $ifProps = Get-ItemProperty $ifKey -EA SilentlyContinue
  $isDhcp = [string]::IsNullOrEmpty($ifProps.NameServer)
  [PSCustomObject]@{{
    name = $_.Name
    guid = $_.InterfaceGuid
    rsc_ipv4 = if ($rsc) {{ [bool]$rsc.IPv4Enabled }} else {{ $true }}
    dns_dhcp = [bool]$isDhcp
    dns_servers = @($dnsObj.ServerAddresses)
    tcp_ack_freq = if ($null -ne $ifProps.TcpAckFrequency) {{ [int]$ifProps.TcpAckFrequency }} else {{ $null }}
    tcp_no_delay = if ($null -ne $ifProps.TCPNoDelay) {{ [int]$ifProps.TCPNoDelay }} else {{ $null }}
  }}
}})
$svcs = @(Get-Service -Name @({svcs}) -EA SilentlyContinue | ForEach-Object {{
  [PSCustomObject]@{{
    name = $_.Name
    start_type = "$($_.StartType)"
    was_running = ($_.Status -eq 'Running')
  }}
}})
$bcd = (bcdedit.exe /enum '{{current}}' 2>$null | Select-String 'hypervisorlaunchtype') -join ''
$hv = if ($bcd -match 'Off') {{ 'off' }} else {{ 'auto' }}
[PSCustomObject]@{{
  mc = [bool]$mm.MemoryCompression
  pc = [bool]$mm.PageCombining
  ap = [bool]$mm.ApplicationPreLaunch
  adapters = $adapters
  services = $svcs
  hv = $hv
}} | ConvertTo-Json -Depth 5 -Compress
"#,
        svcs = all_svcs.join(",")
    );

    let v: serde_json::Value = run_powershell(&ps)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    let adapters: Vec<AdapterBackup> = v["adapters"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| serde_json::from_value(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default();
    let services: Vec<ServiceBackup> = v["services"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|x| serde_json::from_value(x.clone()).ok())
                .collect()
        })
        .unwrap_or_default();

    Ok(LaptopBackup {
        created_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        laptop_model: format!("{} {}", profile.manufacturer, profile.model),
        ac_idle_disable: parse_powercfg_ac(sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad"),
        ac_min_proc0: parse_powercfg_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c"),
        ac_min_proc1: parse_powercfg_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964d"),
        ac_max_proc0: parse_powercfg_ac(sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec"),
        ac_boost_mode: parse_powercfg_ac(sub_proc, "be337238-0d82-4146-a960-4f3749d470c7"),
        ac_cp_min0: parse_powercfg_ac(sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583"),
        ac_cp_min1: parse_powercfg_ac(sub_proc, "0cc5b647-c1df-4637-891a-dec35c318584"),
        ac_epp0: parse_powercfg_ac(sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863"),
        ac_aspm: parse_powercfg_ac(sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5"),
        ac_wifi_ps: parse_powercfg_ac(sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a"),
        ac_usb_suspend: parse_powercfg_ac(sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226"),
        hags: reg_get_u32(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "HwSchMode",
        ),
        explorer_gpu_pref: reg_get_string(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe"),
        dx_global_settings: reg_get_string(
            HKEY_CURRENT_USER,
            gpu_pref,
            "DirectXUserGlobalSettings",
        ),
        game_mode: reg_get_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\GameBar",
            "AutoGameModeEnabled",
        ),
        game_dvr: reg_get_u32(
            HKEY_CURRENT_USER,
            r"System\GameConfigStore",
            "GameDVR_Enabled",
        ),
        app_capture: reg_get_u32(HKEY_CURRENT_USER, dvr, "AppCaptureEnabled"),
        hist_capture: reg_get_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureEnabled"),
        mm_gpu_prio: reg_get_u32(HKEY_LOCAL_MACHINE, games_key, "GPU Priority"),
        mm_prio: reg_get_u32(HKEY_LOCAL_MACHINE, games_key, "Priority"),
        mm_sched: reg_get_string(HKEY_LOCAL_MACHINE, games_key, "Scheduling Category"),
        mm_sfio: reg_get_string(HKEY_LOCAL_MACHINE, games_key, "SFIO Priority"),
        mm_net_throttle: reg_get_u32(HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex"),
        mm_sys_resp: reg_get_u32(HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness"),
        tdr_delay: reg_get_u32(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "TdrDelay",
        ),
        paging_files: reg_get_multi_string(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
            "PagingFiles",
        ),
        mm_compression: v["mc"].as_bool().unwrap_or(true),
        mm_page_combining: v["pc"].as_bool().unwrap_or(true),
        mm_prelaunch: v["ap"].as_bool().unwrap_or(true),
        widgets: reg_get_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
        ),
        bg_apps_disabled: reg_get_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
            "GlobalUserDisabled",
        ),
        ad_id: reg_get_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            "Enabled",
        ),
        adapters,
        services,
        hypervisor_launch: v["hv"].as_str().unwrap_or("auto").to_string(),
    })
}

fn load_touched_record() -> (bool, TouchedRecord) {
    let path = touched_file_path();
    if !path.exists() {
        return (false, TouchedRecord::default());
    }
    let rec = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    (true, rec)
}

fn save_touched_record(rec: &TouchedRecord) {
    let path = touched_file_path();
    if let Ok(json) = serde_json::to_string_pretty(rec) {
        let _ = std::fs::write(&path, json);
    }
}

fn clear_touched_record() {
    let path = touched_file_path();
    let _ = std::fs::remove_file(&path);
}

fn record_touched_values(entries: &[(&str, String)]) {
    let (_, mut rec) = load_touched_record();
    for (k, v) in entries {
        rec.applied_values.insert((*k).to_string(), v.clone());
    }
    save_touched_record(&rec);
}

fn remove_touched_keys(keys: &[String]) {
    let (exists, mut rec) = load_touched_record();
    if !exists {
        return;
    }
    for k in keys {
        rec.applied_values.remove(k);
    }
    save_touched_record(&rec);
}

fn fmt_cstates(v: u32) -> String {
    match v {
        0 => "Enabled (0)".into(),
        1 => "Disabled (1)".into(),
        other => other.to_string(),
    }
}

fn fmt_pct(v: u32) -> String {
    format!("{}%", v)
}

fn fmt_boost(v: u32) -> String {
    match v {
        0 => "Disabled (0)".into(),
        1 => "Enabled (1)".into(),
        2 => "Aggressive (2)".into(),
        3 => "Efficient Enabled (3)".into(),
        4 => "Efficient Aggressive (4)".into(),
        other => other.to_string(),
    }
}

fn fmt_aspm(v: u32) -> String {
    match v {
        0 => "Off (0)".into(),
        1 => "Moderate (1)".into(),
        2 => "Maximum (2)".into(),
        other => other.to_string(),
    }
}

fn fmt_wifi_ps(v: u32) -> String {
    match v {
        0 => "Max Performance (0)".into(),
        1 => "Low Power Saving (1)".into(),
        2 => "Medium Power Saving (2)".into(),
        3 => "Max Power Saving (3)".into(),
        other => other.to_string(),
    }
}

fn fmt_usb_suspend(v: u32) -> String {
    match v {
        0 => "Disabled (0)".into(),
        1 => "Enabled (1)".into(),
        other => other.to_string(),
    }
}

fn fmt_hags(v: u32) -> String {
    match v {
        2 => "ON (2)".into(),
        1 => "OFF (1)".into(),
        other => other.to_string(),
    }
}

fn fmt_on_off_u32(v: u32) -> String {
    if v != 0 {
        "ON (1)".into()
    } else {
        "OFF (0)".into()
    }
}

fn fmt_bool_on_off(b: bool) -> String {
    if b {
        "ON".into()
    } else {
        "OFF".into()
    }
}

fn fmt_net_throttle(v: u32) -> String {
    if v == 0xFFFF_FFFF {
        "Disabled (0xFFFFFFFF)".into()
    } else {
        v.to_string()
    }
}

fn fmt_tdr(v: Option<u32>) -> String {
    match v {
        Some(s) => format!("{}s", s),
        None => "Not set (default 2s)".into(),
    }
}

fn fmt_opt_str(v: &Option<String>) -> String {
    v.as_deref()
        .filter(|s| !s.is_empty())
        .unwrap_or("Not set")
        .to_string()
}

fn fmt_paging(v: &Option<Vec<String>>) -> String {
    match v {
        Some(list) if !list.is_empty() => list.join(", "),
        _ => "Not set".into(),
    }
}

fn fmt_dns(dhcp: bool, servers: &[String]) -> String {
    if dhcp {
        "DHCP (Auto)".into()
    } else if servers.is_empty() {
        "Static (Empty)".into()
    } else {
        servers.join(", ")
    }
}

fn fmt_service(start_type: &str, running: bool) -> String {
    format!(
        "{} ({})",
        start_type,
        if running { "Running" } else { "Stopped" }
    )
}

fn classify_diff(
    key: &str,
    current_fmt: &str,
    values_equal: bool,
    has_touched_file: bool,
    touched: &TouchedRecord,
    legacy_voltopt_match: bool,
) -> (String, bool) {
    if values_equal {
        return ("unchanged".into(), false);
    }
    if let Some(applied) = touched.applied_values.get(key) {
        if applied == current_fmt {
            return ("voltopt".into(), true);
        }
        return ("external".into(), false);
    }
    if !has_touched_file && legacy_voltopt_match {
        return ("voltopt".into(), true);
    }
    ("external".into(), false)
}

fn build_diff_report(
    backup: &LaptopBackup,
    current: &LaptopBackup,
    has_touched_file: bool,
    touched: &TouchedRecord,
) -> UndoDiffReport {
    let mut items = Vec::new();

    let mut push_item = |key: String,
                         category: &str,
                         label: String,
                         cur_fmt: String,
                         bk_fmt: String,
                         equal: bool,
                         legacy_match: bool,
                         needs_reboot: bool| {
        let (status, selected_by_default) = classify_diff(
            &key,
            &cur_fmt,
            equal,
            has_touched_file,
            touched,
            legacy_match,
        );
        items.push(UndoDiffItem {
            key,
            category: category.into(),
            label,
            current_value: cur_fmt,
            backup_value: bk_fmt,
            status,
            selected_by_default,
            needs_reboot,
        });
    };

    // --- CPU & Power (only include settings that exist in the backup) ---
    let mut cmp_power = |key: &str,
                         label: &str,
                         bk: Option<u32>,
                         cur: Option<u32>,
                         fmt: fn(u32) -> String,
                         voltopt_vals: &[u32]| {
        if let Some(b_val) = bk {
            let equal = cur == Some(b_val);
            let cur_fmt = cur.map(fmt).unwrap_or_else(|| "Unavailable".into());
            let bk_fmt = fmt(b_val);
            let legacy = cur.map(|c| voltopt_vals.contains(&c)).unwrap_or(false);
            push_item(
                key.into(),
                "CPU & Power",
                label.into(),
                cur_fmt,
                bk_fmt,
                equal,
                legacy,
                false,
            );
        }
    };

    cmp_power(
        "ac_idle_disable",
        "CPU Idle C-States (AC)",
        backup.ac_idle_disable,
        current.ac_idle_disable,
        fmt_cstates,
        &[0],
    );
    cmp_power(
        "ac_min_proc0",
        "CPU Min Processor State (AC)",
        backup.ac_min_proc0,
        current.ac_min_proc0,
        fmt_pct,
        &[5],
    );
    cmp_power(
        "ac_min_proc1",
        "CPU Min Processor State — Class 1 (AC)",
        backup.ac_min_proc1,
        current.ac_min_proc1,
        fmt_pct,
        &[5],
    );
    cmp_power(
        "ac_max_proc0",
        "CPU Max Processor State (AC)",
        backup.ac_max_proc0,
        current.ac_max_proc0,
        fmt_pct,
        &[100],
    );
    cmp_power(
        "ac_boost_mode",
        "CPU Turbo Boost Mode (AC)",
        backup.ac_boost_mode,
        current.ac_boost_mode,
        fmt_boost,
        &[2, 4],
    );
    cmp_power(
        "ac_cp_min0",
        "Core Parking Min Cores (AC)",
        backup.ac_cp_min0,
        current.ac_cp_min0,
        fmt_pct,
        &[100],
    );
    cmp_power(
        "ac_cp_min1",
        "Core Parking Min Cores — Class 1 (AC)",
        backup.ac_cp_min1,
        current.ac_cp_min1,
        fmt_pct,
        &[100],
    );
    cmp_power(
        "ac_epp0",
        "Energy Performance Preference / EPP (AC)",
        backup.ac_epp0,
        current.ac_epp0,
        |v| v.to_string(),
        &[0, 20],
    );
    cmp_power(
        "ac_aspm",
        "PCIe Link State Power Mgmt / ASPM (AC)",
        backup.ac_aspm,
        current.ac_aspm,
        fmt_aspm,
        &[0],
    );
    cmp_power(
        "ac_wifi_ps",
        "Wi-Fi Adapter Power Saving (AC)",
        backup.ac_wifi_ps,
        current.ac_wifi_ps,
        fmt_wifi_ps,
        &[0],
    );
    cmp_power(
        "ac_usb_suspend",
        "USB Selective Suspend (AC)",
        backup.ac_usb_suspend,
        current.ac_usb_suspend,
        fmt_usb_suspend,
        &[0],
    );

    // --- GPU & Gaming ---
    if let Some(b_val) = backup.hags {
        let equal = current.hags == Some(b_val);
        let cur_fmt = current
            .hags
            .map(fmt_hags)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "hags".into(),
            "GPU & Gaming",
            "Hardware-Accelerated GPU Scheduling".into(),
            cur_fmt,
            fmt_hags(b_val),
            equal,
            current.hags == Some(2),
            true,
        );
    }
    push_item(
        "tdr_delay".into(),
        "GPU & Gaming",
        "GPU TDR Timeout (TdrDelay)".into(),
        fmt_tdr(current.tdr_delay),
        fmt_tdr(backup.tdr_delay),
        current.tdr_delay == backup.tdr_delay,
        current.tdr_delay == Some(8),
        true,
    );
    push_item(
        "explorer_gpu_pref".into(),
        "GPU & Gaming",
        "Explorer.exe GPU Preference".into(),
        fmt_opt_str(&current.explorer_gpu_pref),
        fmt_opt_str(&backup.explorer_gpu_pref),
        current.explorer_gpu_pref == backup.explorer_gpu_pref,
        current.explorer_gpu_pref.is_none(),
        false,
    );
    push_item(
        "dx_global_settings".into(),
        "GPU & Gaming",
        "Windowed Game Optimizations & VRR".into(),
        fmt_opt_str(&current.dx_global_settings),
        fmt_opt_str(&backup.dx_global_settings),
        current.dx_global_settings == backup.dx_global_settings,
        current.dx_global_settings.as_deref()
            == Some("VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;"),
        false,
    );
    if let Some(b_val) = backup.game_mode {
        let cur_fmt = current
            .game_mode
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "game_mode".into(),
            "GPU & Gaming",
            "Windows Game Mode".into(),
            cur_fmt,
            fmt_on_off_u32(b_val),
            current.game_mode == Some(b_val),
            current.game_mode == Some(1),
            false,
        );
    }
    if let Some(b_val) = backup.game_dvr {
        let cur_fmt = current
            .game_dvr
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "game_dvr".into(),
            "GPU & Gaming",
            "Xbox Game DVR".into(),
            cur_fmt,
            fmt_on_off_u32(b_val),
            current.game_dvr == Some(b_val),
            current.game_dvr == Some(0),
            false,
        );
    }
    if let Some(b_val) = backup.app_capture {
        let cur_fmt = current
            .app_capture
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "app_capture".into(),
            "GPU & Gaming",
            "Game Bar App Capture".into(),
            cur_fmt,
            fmt_on_off_u32(b_val),
            current.app_capture == Some(b_val),
            current.app_capture == Some(0),
            false,
        );
    }
    if let Some(b_val) = backup.hist_capture {
        let cur_fmt = current
            .hist_capture
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "hist_capture".into(),
            "GPU & Gaming",
            "Background Historical Capture".into(),
            cur_fmt,
            fmt_on_off_u32(b_val),
            current.hist_capture == Some(b_val),
            current.hist_capture == Some(0),
            false,
        );
    }
    if let Some(b_val) = backup.mm_net_throttle {
        let cur_fmt = current
            .mm_net_throttle
            .map(fmt_net_throttle)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "mm_net_throttle".into(),
            "GPU & Gaming",
            "MMCSS Network Throttling Index".into(),
            cur_fmt,
            fmt_net_throttle(b_val),
            current.mm_net_throttle == Some(b_val),
            current.mm_net_throttle == Some(0xFFFF_FFFF),
            true,
        );
    }
    if let Some(b_val) = backup.mm_sys_resp {
        let cur_fmt = current
            .mm_sys_resp
            .map(fmt_pct)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "mm_sys_resp".into(),
            "GPU & Gaming",
            "MMCSS System Responsiveness".into(),
            cur_fmt,
            fmt_pct(b_val),
            current.mm_sys_resp == Some(b_val),
            current.mm_sys_resp == Some(10),
            true,
        );
    }
    if let Some(b_val) = backup.mm_gpu_prio {
        let cur_fmt = current
            .mm_gpu_prio
            .map(|v| v.to_string())
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "mm_gpu_prio".into(),
            "GPU & Gaming",
            "MMCSS Games GPU Priority".into(),
            cur_fmt,
            b_val.to_string(),
            current.mm_gpu_prio == Some(b_val),
            current.mm_gpu_prio == Some(8),
            true,
        );
    }
    if let Some(b_val) = backup.mm_prio {
        let cur_fmt = current
            .mm_prio
            .map(|v| v.to_string())
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "mm_prio".into(),
            "GPU & Gaming",
            "MMCSS Games CPU Priority".into(),
            cur_fmt,
            b_val.to_string(),
            current.mm_prio == Some(b_val),
            current.mm_prio == Some(6),
            true,
        );
    }
    if let Some(ref b_val) = backup.mm_sched {
        push_item(
            "mm_sched".into(),
            "GPU & Gaming",
            "MMCSS Scheduling Category".into(),
            fmt_opt_str(&current.mm_sched),
            b_val.clone(),
            current.mm_sched.as_deref() == Some(b_val.as_str()),
            current.mm_sched.as_deref() == Some("High"),
            true,
        );
    }
    if let Some(ref b_val) = backup.mm_sfio {
        push_item(
            "mm_sfio".into(),
            "GPU & Gaming",
            "MMCSS SFIO Priority".into(),
            fmt_opt_str(&current.mm_sfio),
            b_val.clone(),
            current.mm_sfio.as_deref() == Some(b_val.as_str()),
            current.mm_sfio.as_deref() == Some("High"),
            true,
        );
    }

    // --- Memory & SSD ---
    if let Some(ref b_pf) = backup.paging_files {
        let norm = |v: &[String]| -> Vec<String> {
            v.iter().map(|s| s.trim().to_ascii_lowercase()).collect()
        };
        let equal = current
            .paging_files
            .as_ref()
            .map(|c| norm(c) == norm(b_pf))
            .unwrap_or(false);
        let legacy = current
            .paging_files
            .as_ref()
            .map(|c| norm(c) == vec![r"?:\pagefile.sys".to_string()])
            .unwrap_or(false);
        push_item(
            "paging_files".into(),
            "Memory & SSD",
            "Windows Pagefile".into(),
            fmt_paging(&current.paging_files),
            fmt_paging(&backup.paging_files),
            equal,
            legacy,
            true,
        );
    }
    push_item(
        "mm_compression".into(),
        "Memory & SSD",
        "MMAgent Memory Compression".into(),
        fmt_bool_on_off(current.mm_compression),
        fmt_bool_on_off(backup.mm_compression),
        current.mm_compression == backup.mm_compression,
        current.mm_compression,
        false,
    );
    push_item(
        "mm_page_combining".into(),
        "Memory & SSD",
        "MMAgent Page Combining".into(),
        fmt_bool_on_off(current.mm_page_combining),
        fmt_bool_on_off(backup.mm_page_combining),
        current.mm_page_combining == backup.mm_page_combining,
        !current.mm_page_combining,
        false,
    );
    push_item(
        "mm_prelaunch".into(),
        "Memory & SSD",
        "MMAgent Application PreLaunch".into(),
        fmt_bool_on_off(current.mm_prelaunch),
        fmt_bool_on_off(backup.mm_prelaunch),
        current.mm_prelaunch == backup.mm_prelaunch,
        !current.mm_prelaunch,
        false,
    );

    // --- Network Adapters ---
    for bk_ad in &backup.adapters {
        let cur_ad = current
            .adapters
            .iter()
            .find(|a| a.guid.eq_ignore_ascii_case(&bk_ad.guid))
            .or_else(|| {
                current
                    .adapters
                    .iter()
                    .find(|a| a.name.eq_ignore_ascii_case(&bk_ad.name))
            });

        if let Some(cur) = cur_ad {
            push_item(
                format!("adapter:{}:rsc", bk_ad.guid),
                "Network",
                format!("{} — Receive Segment Coalescing (RSC)", bk_ad.name),
                fmt_bool_on_off(cur.rsc_ipv4),
                fmt_bool_on_off(bk_ad.rsc_ipv4),
                cur.rsc_ipv4 == bk_ad.rsc_ipv4,
                !cur.rsc_ipv4,
                true,
            );

            let dns_equal = if bk_ad.dns_dhcp && cur.dns_dhcp {
                true
            } else {
                bk_ad.dns_dhcp == cur.dns_dhcp && bk_ad.dns_servers == cur.dns_servers
            };
            let dns_legacy = !cur.dns_dhcp
                && cur.dns_servers == vec!["1.1.1.1".to_string(), "8.8.8.8".to_string()];
            push_item(
                format!("adapter:{}:dns", bk_ad.guid),
                "Network",
                format!("{} — IPv4 DNS Servers", bk_ad.name),
                fmt_dns(cur.dns_dhcp, &cur.dns_servers),
                fmt_dns(bk_ad.dns_dhcp, &bk_ad.dns_servers),
                dns_equal,
                dns_legacy,
                false,
            );

            push_item(
                format!("adapter:{}:tcp_ack", bk_ad.guid),
                "Network",
                format!("{} — TcpAckFrequency", bk_ad.name),
                cur.tcp_ack_freq
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Not set".into()),
                bk_ad
                    .tcp_ack_freq
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Not set".into()),
                cur.tcp_ack_freq == bk_ad.tcp_ack_freq,
                cur.tcp_ack_freq == Some(1),
                true,
            );

            push_item(
                format!("adapter:{}:tcp_nodelay", bk_ad.guid),
                "Network",
                format!("{} — TCPNoDelay (Nagle)", bk_ad.name),
                cur.tcp_no_delay
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Not set".into()),
                bk_ad
                    .tcp_no_delay
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "Not set".into()),
                cur.tcp_no_delay == bk_ad.tcp_no_delay,
                cur.tcp_no_delay == Some(1),
                true,
            );
        } else {
            push_item(
                format!("adapter:{}:rsc", bk_ad.guid),
                "Network",
                format!("{} — Adapter (Disconnected)", bk_ad.name),
                "Not connected".into(),
                format!(
                    "RSC {}, DNS {}",
                    fmt_bool_on_off(bk_ad.rsc_ipv4),
                    fmt_dns(bk_ad.dns_dhcp, &bk_ad.dns_servers)
                ),
                true,
                false,
                false,
            );
        }
    }

    // --- System & Bloat ---
    push_item(
        "widgets".into(),
        "System & Bloat",
        "Taskbar Widgets (TaskbarDa)".into(),
        current
            .widgets
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into()),
        backup
            .widgets
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into()),
        current.widgets == backup.widgets,
        current.widgets == Some(0),
        false,
    );
    push_item(
        "bg_apps_disabled".into(),
        "System & Bloat",
        "Background Apps Disabled".into(),
        current
            .bg_apps_disabled
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into()),
        backup
            .bg_apps_disabled
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into()),
        current.bg_apps_disabled == backup.bg_apps_disabled,
        current.bg_apps_disabled == Some(1),
        false,
    );
    if let Some(b_val) = backup.ad_id {
        let cur_fmt = current
            .ad_id
            .map(fmt_on_off_u32)
            .unwrap_or_else(|| "Not set".into());
        push_item(
            "ad_id".into(),
            "System & Bloat",
            "Windows Advertising ID".into(),
            cur_fmt,
            fmt_on_off_u32(b_val),
            current.ad_id == Some(b_val),
            current.ad_id == Some(0),
            false,
        );
    }

    for bk_svc in &backup.services {
        if let Some(cur_svc) = current
            .services
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(&bk_svc.name))
        {
            let start_same = cur_svc.start_type.eq_ignore_ascii_case(&bk_svc.start_type);
            let equal = if start_same {
                if bk_svc.start_type.eq_ignore_ascii_case("Manual") {
                    true
                } else {
                    !bk_svc.was_running || cur_svc.was_running
                }
            } else {
                false
            };
            let is_telem = TELEMETRY_SERVICES
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&bk_svc.name));
            let is_manual = MANUAL_OPTIONAL_SERVICES
                .iter()
                .any(|s| s.eq_ignore_ascii_case(&bk_svc.name));
            let legacy = (is_telem && cur_svc.start_type.eq_ignore_ascii_case("Disabled"))
                || (is_manual && cur_svc.start_type.eq_ignore_ascii_case("Manual"));
            push_item(
                format!("service:{}", bk_svc.name),
                "System & Bloat",
                format!("Service: {}", bk_svc.name),
                fmt_service(&cur_svc.start_type, cur_svc.was_running),
                fmt_service(&bk_svc.start_type, bk_svc.was_running),
                equal,
                legacy,
                false,
            );
        }
    }

    // --- Advanced ---
    let hv_equal = current
        .hypervisor_launch
        .eq_ignore_ascii_case(&backup.hypervisor_launch);
    push_item(
        "hypervisor_launch".into(),
        "Advanced",
        "VBS / Hypervisor Launch Type".into(),
        current.hypervisor_launch.clone(),
        backup.hypervisor_launch.clone(),
        hv_equal,
        current.hypervisor_launch.eq_ignore_ascii_case("off"),
        true,
    );

    let voltopt_changed_count = items.iter().filter(|i| i.status == "voltopt").count();
    let external_changed_count = items.iter().filter(|i| i.status == "external").count();
    let unchanged_count = items.iter().filter(|i| i.status == "unchanged").count();

    UndoDiffReport {
        has_backup: true,
        backup_created_at: Some(backup.created_at.clone()),
        backup_laptop_model: Some(backup.laptop_model.clone()),
        voltopt_changed_count,
        external_changed_count,
        unchanged_count,
        items,
    }
}

pub fn compute_undo_diff(profile: &LaptopProfile) -> UndoDiffReport {
    let bpath = backup_file_path();
    let backup: Option<LaptopBackup> = std::fs::read_to_string(&bpath)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let Some(bk) = backup else {
        return UndoDiffReport {
            has_backup: false,
            backup_created_at: None,
            backup_laptop_model: None,
            voltopt_changed_count: 0,
            external_changed_count: 0,
            unchanged_count: 0,
            items: Vec::new(),
        };
    };

    let current = match capture_laptop_backup(profile) {
        Ok(c) => c,
        Err(_) => {
            return UndoDiffReport {
                has_backup: true,
                backup_created_at: Some(bk.created_at),
                backup_laptop_model: Some(bk.laptop_model),
                voltopt_changed_count: 0,
                external_changed_count: 0,
                unchanged_count: 0,
                items: Vec::new(),
            };
        }
    };

    let (has_touched, touched) = load_touched_record();
    build_diff_report(&bk, &current, has_touched, &touched)
}

pub fn save_backup_snapshot_to_path(
    bpath: &std::path::Path,
    profile: &LaptopProfile,
    overwrite: bool,
) -> Result<BackupInfo, String> {
    if bpath.exists() && !overwrite {
        return verify_backup_file(bpath);
    }
    if let Some(parent) = bpath.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create backup directory {}: {}", parent.display(), e))?;
    }
    let snap = capture_laptop_backup(profile)?;
    let json = serde_json::to_string_pretty(&snap)
        .map_err(|e| format!("Serialize backup failed: {}", e))?;
    // Atomic temp-file write + verify read-back so backup.json is never truncated or corrupt
    let tmp_path = bpath.with_extension("json.tmp");
    std::fs::write(&tmp_path, &json)
        .map_err(|e| format!("Write temp backup failed ({}): {}", tmp_path.display(), e))?;
    verify_backup_file(&tmp_path)?;
    if bpath.exists() {
        let _ = std::fs::remove_file(bpath);
    }
    std::fs::rename(&tmp_path, bpath).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        format!("Commit backup file failed ({}): {}", bpath.display(), e)
    })?;
    let verified = verify_backup_file(bpath)?;
    if overwrite {
        clear_touched_record();
    }
    Ok(verified)
}

pub fn save_backup_snapshot(
    profile: &LaptopProfile,
    overwrite: bool,
) -> Result<BackupInfo, String> {
    save_backup_snapshot_to_path(&backup_file_path(), profile, overwrite)
}

pub fn export_backup_copy() -> Result<String, String> {
    let src = backup_file_path();
    verify_backup_file(&src)?;
    let mut dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    if !dir.exists() {
        dir = std::env::temp_dir();
    }
    let filename = format!(
        "VoltOpt-Backup_{}.json",
        Local::now().format("%Y-%m-%d_%H-%M-%S")
    );
    let dest = dir.join(filename);
    std::fs::copy(&src, &dest).map_err(|e| format!("Export failed: {}", e))?;
    verify_backup_file(&dest)?;
    Ok(dest.to_string_lossy().to_string())
}

pub fn toggle_single_setting(
    id: &str,
    enable: bool,
    is_admin: bool,
    profile: &LaptopProfile,
) -> ActionReport {
    toggle_single_setting_with_backup_path(id, enable, is_admin, profile, &backup_file_path())
}

pub fn toggle_single_setting_with_backup_path(
    id: &str,
    enable: bool,
    is_admin: bool,
    profile: &LaptopProfile,
    bpath: &std::path::Path,
) -> ActionReport {
    let mut steps = Vec::new();
    let mut needs_reboot = false;

    if !is_admin {
        push_err(
            &mut steps,
            "Permissions",
            "Administrator privileges required to toggle Windows settings. Click 'Relaunch as Admin'.",
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    // Safety invariant: NEVER mutate Windows settings if baseline backup fails or is corrupt
    if let Err(e) = save_backup_snapshot_to_path(bpath, profile, false) {
        push_err(
            &mut steps,
            "Backup",
            format!("Required backup snapshot failed — aborted before changing '{id}': {e}"),
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
    let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
    let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
    let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";
    let mut touched_ok: Vec<(&str, String)> = Vec::new();

    match id {
        "cstates" => {
            let val = if enable { "0" } else { "1" };
            match powercfg_set_ac(sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad", val)
                .and_then(|_| powercfg_activate_current())
            {
                Ok(()) => {
                    touched_ok.push(("ac_idle_disable", fmt_cstates(if enable { 0 } else { 1 })));
                    push_ok(
                        &mut steps,
                        "CPU & Power",
                        format!(
                            "CPU Idle C-States (AC) -> {}",
                            if enable { "ON (0)" } else { "OFF (1)" }
                        ),
                    );
                }
                Err(e) => push_err(&mut steps, "CPU & Power", format!("CPU Idle C-States failed: {e}")),
            }
        }
        "cpu_min_max" => {
            let min_v = if enable { "5" } else { "100" };
            let min_num = if enable { 5 } else { 100 };
            let mut errs = Vec::new();
            let mut min0_ok = false;
            let mut min1_ok = false;
            let mut max0_ok = false;

            if let Err(e) = powercfg_set_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c", min_v) {
                errs.push(format!("min_proc0: {e}"));
            } else {
                min0_ok = true;
            }
            if powercfg_set_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964d", min_v).is_ok() {
                min1_ok = true;
            }
            let _ = powercfg_set_ac(sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964e", min_v);

            if let Err(e) = powercfg_set_ac(sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec", "100") {
                errs.push(format!("max_proc0: {e}"));
            } else {
                max0_ok = true;
            }
            let _ = powercfg_set_ac(sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ed", "100");

            if let Err(e) = powercfg_activate_current() {
                errs.push(format!("setactive: {e}"));
            }
            if min0_ok {
                touched_ok.push(("ac_min_proc0", fmt_pct(min_num)));
            }
            if min1_ok {
                touched_ok.push(("ac_min_proc1", fmt_pct(min_num)));
            }
            if max0_ok {
                touched_ok.push(("ac_max_proc0", fmt_pct(100)));
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "CPU & Power",
                    format!("AC CPU Min State -> {}% (Max 100%)", min_v),
                );
            } else {
                push_err(&mut steps, "CPU & Power", format!("AC CPU Min/Max failed: {}", errs.join("; ")));
            }
        }
        "core_parking" => {
            let v0 = if enable { "100" } else { "10" };
            let v1 = if enable { "100" } else { "0" };
            let mut errs = Vec::new();
            if let Err(e) = powercfg_set_ac(sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583", v0) {
                errs.push(format!("cp_min0: {e}"));
            } else {
                touched_ok.push(("ac_cp_min0", fmt_pct(if enable { 100 } else { 10 })));
            }
            if powercfg_set_ac(sub_proc, "0cc5b647-c1df-4637-891a-dec35c318584", v1).is_ok() {
                touched_ok.push(("ac_cp_min1", fmt_pct(if enable { 100 } else { 0 })));
            }
            if let Err(e) = powercfg_activate_current() {
                errs.push(format!("setactive: {e}"));
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "CPU & Power",
                    format!(
                        "AC Core Unparking -> {}",
                        if enable { "100% Unparked" } else { "Default Parking" }
                    ),
                );
            } else {
                push_err(&mut steps, "CPU & Power", format!("Core Unparking failed: {}", errs.join("; ")));
            }
        }
        "power_io" => {
            let val = if enable { "0" } else { "1" };
            let n = if enable { 0 } else { 1 };
            let mut errs = Vec::new();
            if let Err(e) = powercfg_set_ac(sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5", val) {
                errs.push(format!("ASPM: {e}"));
            } else {
                touched_ok.push(("ac_aspm", fmt_aspm(n)));
            }
            if let Err(e) = powercfg_set_ac(sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a", val) {
                errs.push(format!("WiFi PS: {e}"));
            } else {
                touched_ok.push(("ac_wifi_ps", fmt_wifi_ps(n)));
            }
            if let Err(e) = powercfg_set_ac(sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", val) {
                errs.push(format!("USB Suspend: {e}"));
            } else {
                touched_ok.push(("ac_usb_suspend", fmt_usb_suspend(n)));
            }
            let _ = powercfg_set_ac(sub_proc, "94d3a615-a899-4ac5-ae2b-e4d8f634367f", "1");
            if let Err(e) = powercfg_activate_current() {
                errs.push(format!("setactive: {e}"));
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "CPU & Power",
                    format!(
                        "PCIe/Wi-Fi/USB AC Power -> {}",
                        if enable { "Max Performance" } else { "Power Saving" }
                    ),
                );
            } else {
                push_err(&mut steps, "CPU & Power", format!("Power I/O partial failure: {}", errs.join("; ")));
            }
        }
        "cool_mode" => {
            let epp = if enable { "20" } else { "0" };
            let boost = if enable { "4" } else { "2" };
            let mut errs = Vec::new();
            if let Err(e) = powercfg_set_ac(sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863", epp) {
                errs.push(format!("EPP: {e}"));
            } else {
                touched_ok.push(("ac_epp0", epp.to_string()));
            }
            let _ = powercfg_set_ac(sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6864", epp);
            let _ = powercfg_set_ac(sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6865", epp);
            if let Err(e) = powercfg_set_ac(sub_proc, "be337238-0d82-4146-a960-4f3749d470c7", boost) {
                errs.push(format!("Boost: {e}"));
            } else {
                touched_ok.push(("ac_boost_mode", fmt_boost(if enable { 4 } else { 2 })));
            }
            if let Err(e) = powercfg_activate_current() {
                errs.push(format!("setactive: {e}"));
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "CPU & Power",
                    if enable {
                        "Cool Mode ON (EPP=20, Efficient Boost)"
                    } else {
                        "Cool Mode OFF (EPP=0, Max Performance)"
                    },
                );
            } else {
                push_err(&mut steps, "CPU & Power", format!("Cool Mode failed: {}", errs.join("; ")));
            }
        }
        "hags" => {
            let v = if enable { 2 } else { 1 };
            match set_reg_u32(
                HKEY_LOCAL_MACHINE,
                r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "HwSchMode",
                v,
            ) {
                Ok(()) => {
                    touched_ok.push(("hags", fmt_hags(v)));
                    needs_reboot = true;
                    push_ok(
                        &mut steps,
                        "GPU & Gaming",
                        format!(
                            "Hardware-Accelerated GPU Scheduling -> {} (restart required)",
                            if enable { "ON" } else { "OFF" }
                        ),
                    );
                }
                Err(e) => push_err(&mut steps, "GPU & Gaming", format!("HAGS update failed: {e}")),
            }
        }
        "windowed_opt" => {
            let p = r"Software\Microsoft\DirectX\UserGpuPreferences";
            let res = if enable {
                set_reg_string(
                    HKEY_CURRENT_USER,
                    p,
                    "DirectXUserGlobalSettings",
                    "VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;",
                )
            } else {
                delete_reg_value(HKEY_CURRENT_USER, p, "DirectXUserGlobalSettings")
            };
            match res {
                Ok(()) => {
                    touched_ok.push((
                        "dx_global_settings",
                        if enable {
                            "VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;".into()
                        } else {
                            "Not set".into()
                        },
                    ));
                    push_ok(
                        &mut steps,
                        "GPU & Gaming",
                        format!(
                            "Windowed Game Optimizations + VRR -> {}",
                            if enable { "ON" } else { "Default/OFF" }
                        ),
                    );
                }
                Err(e) => push_err(&mut steps, "GPU & Gaming", format!("Windowed Opt failed: {e}")),
            }
        }
        "explorer_vram" => {
            let p = r"Software\Microsoft\DirectX\UserGpuPreferences";
            let res = if enable {
                delete_reg_value(HKEY_CURRENT_USER, p, r"C:\Windows\explorer.exe")
            } else {
                set_reg_string(
                    HKEY_CURRENT_USER,
                    p,
                    r"C:\Windows\explorer.exe",
                    "GpuPreference=2;",
                )
            };
            match res {
                Ok(()) => {
                    touched_ok.push((
                        "explorer_gpu_pref",
                        if enable {
                            "Not set".into()
                        } else {
                            "GpuPreference=2;".into()
                        },
                    ));
                    push_ok(
                        &mut steps,
                        "GPU & Gaming",
                        if enable {
                            "Removed explorer.exe from forced dGPU list (VRAM freed)."
                        } else {
                            "Set explorer.exe to High-Performance GPU (GpuPreference=2)."
                        },
                    );
                }
                Err(e) => push_err(&mut steps, "GPU & Gaming", format!("Explorer VRAM preference failed: {e}")),
            }
        }
        "game_dvr" => {
            let gm_v = if enable { 1 } else { 0 };
            let dvr_v = if enable { 0 } else { 1 };
            let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
            let mut errs = Vec::new();
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", gm_v) {
                errs.push(e);
            } else {
                touched_ok.push(("game_mode", fmt_on_off_u32(gm_v)));
            }
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled", dvr_v) {
                errs.push(e);
            } else {
                touched_ok.push(("game_dvr", fmt_on_off_u32(dvr_v)));
            }
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, dvr, "AppCaptureEnabled", dvr_v) {
                errs.push(e);
            } else {
                touched_ok.push(("app_capture", fmt_on_off_u32(dvr_v)));
            }
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureEnabled", dvr_v) {
                errs.push(e);
            } else {
                touched_ok.push(("hist_capture", fmt_on_off_u32(dvr_v)));
            }
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureOnBatteryAllowed", dvr_v) {
                errs.push(e);
            }
            if let Err(e) = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureOnWirelessDisplayAllowed", dvr_v) {
                errs.push(e);
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "GPU & Gaming",
                    if enable {
                        "Game Mode ON & Xbox Game DVR OFF."
                    } else {
                        "Game Mode OFF & Xbox Game DVR ON."
                    },
                );
            } else {
                push_err(&mut steps, "GPU & Gaming", format!("Game Mode / DVR partial failure: {}", errs.join("; ")));
            }
        }
        "mmcss_tdr" => {
            let mm_sys = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
            let games = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
            let gfx = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
            let mut errs = Vec::new();
            if enable {
                for (r, tk, tv) in [
                    (set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex", 0xFFFF_FFFF), "mm_net_throttle", fmt_net_throttle(0xFFFF_FFFF)),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness", 10), "mm_sys_resp", fmt_pct(10)),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, games, "GPU Priority", 8), "mm_gpu_prio", "8".to_string()),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, games, "Priority", 6), "mm_prio", "6".to_string()),
                    (set_reg_string(HKEY_LOCAL_MACHINE, games, "Scheduling Category", "High"), "mm_sched", "High".to_string()),
                    (set_reg_string(HKEY_LOCAL_MACHINE, games, "SFIO Priority", "High"), "mm_sfio", "High".to_string()),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, gfx, "TdrDelay", 8), "tdr_delay", fmt_tdr(Some(8))),
                ] {
                    match r {
                        Ok(()) => touched_ok.push((tk, tv)),
                        Err(e) => errs.push(e),
                    }
                }
            } else {
                for (r, tk, tv) in [
                    (set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex", 10), "mm_net_throttle", fmt_net_throttle(10)),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness", 20), "mm_sys_resp", fmt_pct(20)),
                    (set_reg_u32(HKEY_LOCAL_MACHINE, games, "Priority", 2), "mm_prio", "2".to_string()),
                    (set_reg_string(HKEY_LOCAL_MACHINE, games, "SFIO Priority", "Normal"), "mm_sfio", "Normal".to_string()),
                    (delete_reg_value(HKEY_LOCAL_MACHINE, gfx, "TdrDelay"), "tdr_delay", fmt_tdr(None)),
                ] {
                    match r {
                        Ok(()) => touched_ok.push((tk, tv)),
                        Err(e) => errs.push(e),
                    }
                }
            }
            if !touched_ok.is_empty() {
                needs_reboot = true;
            }
            if errs.is_empty() {
                push_ok(
                    &mut steps,
                    "GPU & Gaming",
                    format!(
                        "MMCSS Game Priority & TDR -> {}",
                        if enable { "Gaming (Prio 6, TDR 8s)" } else { "Windows Defaults" }
                    ),
                );
            } else {
                push_err(&mut steps, "GPU & Gaming", format!("MMCSS / TDR partial failure: {}", errs.join("; ")));
            }
        }
        "pagefile_trim" => {
            let mm = r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
            let mut errs = Vec::new();
            if enable {
                let pf = vec![r"?:\pagefile.sys".to_string()];
                match set_reg_multi_string(HKEY_LOCAL_MACHINE, mm, "PagingFiles", &pf) {
                    Ok(()) => {
                        touched_ok.push(("paging_files", fmt_paging(&Some(pf))));
                        needs_reboot = true;
                    }
                    Err(e) => errs.push(e),
                }
                if let Err(e) = run_hidden("fsutil.exe", &["behavior", "set", "DisableDeleteNotify", "0"]) {
                    errs.push(format!("SSD TRIM: {e}"));
                }
                if errs.is_empty() {
                    push_ok(&mut steps, "Memory & SSD", "Pagefile -> System Managed & SSD TRIM -> ON (restart recommended).");
                } else {
                    push_err(&mut steps, "Memory & SSD", format!("Pagefile/TRIM failure: {}", errs.join("; ")));
                }
            } else {
                let pf = vec![r"c:\pagefile.sys 4096 16384".to_string()];
                match set_reg_multi_string(HKEY_LOCAL_MACHINE, mm, "PagingFiles", &pf) {
                    Ok(()) => {
                        touched_ok.push(("paging_files", fmt_paging(&Some(pf))));
                        needs_reboot = true;
                        push_ok(&mut steps, "Memory & SSD", "Pagefile -> Manual 4096-16384 MB (restart recommended).");
                    }
                    Err(e) => push_err(&mut steps, "Memory & SSD", format!("Pagefile update failed: {e}")),
                }
            }
        }
        "mmagent" => {
            let ps_cmd = if enable {
                "Enable-MMAgent -MemoryCompression -ErrorAction Stop; Disable-MMAgent -PageCombining -ErrorAction Stop; Disable-MMAgent -ApplicationPreLaunch -ErrorAction Stop"
            } else {
                "Enable-MMAgent -MemoryCompression -ErrorAction Stop; Enable-MMAgent -PageCombining -ErrorAction Stop; Enable-MMAgent -ApplicationPreLaunch -ErrorAction Stop"
            };
            match run_powershell(ps_cmd) {
                Ok(_) => {
                    touched_ok.push(("mm_compression", fmt_bool_on_off(true)));
                    touched_ok.push(("mm_page_combining", fmt_bool_on_off(!enable)));
                    touched_ok.push(("mm_prelaunch", fmt_bool_on_off(!enable)));
                    push_ok(
                        &mut steps,
                        "Memory & SSD",
                        if enable {
                            "MemoryCompression=ON, PageCombining=OFF, ApplicationPreLaunch=OFF."
                        } else {
                            "MMAgent restored to Windows defaults (PageCombining & PreLaunch ON)."
                        },
                    );
                }
                Err(e) => push_err(&mut steps, "Memory & SSD", format!("MMAgent update failed: {e}")),
            }
        }
        "network_latency" => {
            let ps_script = if enable {
                r#"
$ErrorActionPreference='Stop'
Get-NetAdapter | Where-Object { $_.HardwareInterface -eq $true -or $_.Status -eq 'Up' } | ForEach-Object {
  try { Disable-NetAdapterRsc -Name $_.Name -ErrorAction Stop } catch {}
  Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses @('1.1.1.1','8.8.8.8') -ErrorAction Stop
  $p = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($_.InterfaceGuid)"
  if (Test-Path $p) {
    New-ItemProperty -Path $p -Name 'TcpAckFrequency' -Value 1 -PropertyType DWord -Force | Out-Null
    New-ItemProperty -Path $p -Name 'TCPNoDelay' -Value 1 -PropertyType DWord -Force | Out-Null
  }
}
netsh int tcp set global rsc=disabled | Out-Null
if ($LASTEXITCODE -ne 0) { throw "netsh rsc=disabled failed ($LASTEXITCODE)" }
Clear-DnsClientCache
"#
            } else {
                r#"
$ErrorActionPreference='Stop'
Get-NetAdapter | Where-Object { $_.HardwareInterface -eq $true -or $_.Status -eq 'Up' } | ForEach-Object {
  try { Enable-NetAdapterRsc -Name $_.Name -ErrorAction Stop } catch {}
  Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses -ErrorAction Stop
  $p = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($_.InterfaceGuid)"
  if (Test-Path $p) {
    Remove-ItemProperty -Path $p -Name 'TcpAckFrequency' -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $p -Name 'TCPNoDelay' -Force -ErrorAction SilentlyContinue
  }
}
netsh int tcp set global rsc=enabled | Out-Null
if ($LASTEXITCODE -ne 0) { throw "netsh rsc=enabled failed ($LASTEXITCODE)" }
Clear-DnsClientCache
"#
            };
            match run_powershell(ps_script) {
                Ok(_) => {
                    if let Ok(bk_str) = std::fs::read_to_string(bpath) {
                        if let Ok(bk) = serde_json::from_str::<LaptopBackup>(&bk_str) {
                            let (_, mut rec) = load_touched_record();
                            for ad in &bk.adapters {
                                rec.applied_values.insert(
                                    format!("adapter:{}:rsc", ad.guid),
                                    fmt_bool_on_off(!enable),
                                );
                                rec.applied_values.insert(
                                    format!("adapter:{}:dns", ad.guid),
                                    if enable { "1.1.1.1, 8.8.8.8".into() } else { "DHCP (Auto)".into() },
                                );
                                rec.applied_values.insert(
                                    format!("adapter:{}:tcp_ack", ad.guid),
                                    if enable { "1".into() } else { "Not set".into() },
                                );
                                rec.applied_values.insert(
                                    format!("adapter:{}:tcp_nodelay", ad.guid),
                                    if enable { "1".into() } else { "Not set".into() },
                                );
                            }
                            save_touched_record(&rec);
                        }
                    }
                    needs_reboot = true;
                    push_ok(
                        &mut steps,
                        "Network",
                        if enable {
                            "Low-Latency Network ON (RSC OFF, Nagle OFF, DNS 1.1.1.1 / 8.8.8.8)."
                        } else {
                            "Network restored to Windows defaults (RSC ON, DHCP DNS, Nagle default)."
                        },
                    );
                }
                Err(e) => push_err(&mut steps, "Network", format!("Network tweak failed: {e}")),
            }
        }
        "bloat_cleanup" => {
            let mut errs = Vec::new();
            if enable {
                for (r, tk, tv) in [
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarDa", 0), "widgets", fmt_on_off_u32(0)),
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1), "bg_apps_disabled", fmt_on_off_u32(1)),
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0), "ad_id", fmt_on_off_u32(0)),
                ] {
                    match r {
                        Ok(()) => touched_ok.push((tk, tv)),
                        Err(e) => errs.push(e),
                    }
                }
                let telem = TELEMETRY_SERVICES
                    .iter()
                    .map(|s| format!("'{}'", s))
                    .collect::<Vec<_>>()
                    .join(",");
                let man = MANUAL_OPTIONAL_SERVICES
                    .iter()
                    .map(|s| format!("'{}'", s))
                    .collect::<Vec<_>>()
                    .join(",");
                match run_powershell(&format!(
                    "$errs=@(); foreach($s in @({})){{if(Get-Service $s -EA SilentlyContinue){{try{{Stop-Service $s -Force -EA Stop; Set-Service $s -StartupType Disabled -EA Stop}}catch{{$errs+=\"$($s): $($_.Exception.Message)\"}}}}}}; foreach($s in @({})){{if(Get-Service $s -EA SilentlyContinue){{try{{Stop-Service $s -Force -EA Stop; Set-Service $s -StartupType Manual -EA Stop}}catch{{$errs+=\"$($s): $($_.Exception.Message)\"}}}}}}; if($errs.Count -gt 0){{throw ($errs -join '; ')}}",
                    telem, man
                )) {
                    Ok(_) => {
                        let (_, mut rec) = load_touched_record();
                        for s in TELEMETRY_SERVICES {
                            rec.applied_values
                                .insert(format!("service:{}", s), fmt_service("Disabled", false));
                        }
                        for s in MANUAL_OPTIONAL_SERVICES {
                            rec.applied_values
                                .insert(format!("service:{}", s), fmt_service("Manual", false));
                        }
                        save_touched_record(&rec);
                    }
                    Err(e) => errs.push(format!("Services: {e}")),
                }
                if errs.is_empty() {
                    push_ok(&mut steps, "System & Bloat", "Telemetry, Widgets & Background Apps disabled.");
                } else {
                    push_err(&mut steps, "System & Bloat", format!("Bloat cleanup partial failure: {}", errs.join("; ")));
                }
            } else {
                for (r, tk, tv) in [
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarDa", 1), "widgets", fmt_on_off_u32(1)),
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 0), "bg_apps_disabled", fmt_on_off_u32(0)),
                    (set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 1), "ad_id", fmt_on_off_u32(1)),
                ] {
                    match r {
                        Ok(()) => touched_ok.push((tk, tv)),
                        Err(e) => errs.push(e),
                    }
                }
                if errs.is_empty() {
                    push_ok(&mut steps, "System & Bloat", "Re-enabled Taskbar Widgets, Background Apps & Ad ID.");
                } else {
                    push_err(&mut steps, "System & Bloat", format!("Re-enable UI flags partial failure: {}", errs.join("; ")));
                }
            }
        }
        "disable_vbs" => {
            let mut errs = Vec::new();
            if enable {
                if let Err(e) = run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", "off"]) {
                    errs.push(e);
                } else {
                    touched_ok.push(("hypervisor_launch", "off".to_string()));
                }
                if let Err(e) = set_reg_u32(
                    HKEY_LOCAL_MACHINE,
                    r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
                    "EnableVirtualizationBasedSecurity",
                    0,
                ) {
                    errs.push(e);
                }
                if errs.is_empty() {
                    needs_reboot = true;
                    push_ok(
                        &mut steps,
                        "Advanced",
                        "VBS / Hypervisor DISABLED (+5-12% FPS after restart; VMs paused).",
                    );
                } else {
                    push_err(&mut steps, "Advanced", format!("Disable VBS failed: {}", errs.join("; ")));
                }
            } else {
                if let Err(e) = run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", "auto"]) {
                    errs.push(e);
                } else {
                    touched_ok.push(("hypervisor_launch", "auto".to_string()));
                }
                if let Err(e) = delete_reg_value(
                    HKEY_LOCAL_MACHINE,
                    r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
                    "EnableVirtualizationBasedSecurity",
                ) {
                    errs.push(e);
                }
                if errs.is_empty() {
                    needs_reboot = true;
                    push_ok(
                        &mut steps,
                        "Advanced",
                        "VBS / Hypervisor set back to Auto (WSL2/Hyper-V VMs restored after restart).",
                    );
                } else {
                    push_err(&mut steps, "Advanced", format!("Restore VBS failed: {}", errs.join("; ")));
                }
            }
        }
        _ => {
            push_err(&mut steps, "Toggle", format!("Unknown setting id '{}'", id));
            return ActionReport {
                success: false,
                needs_reboot: false,
                steps,
            };
        }
    }

    if !touched_ok.is_empty() {
        record_touched_values(&touched_ok);
    }

    let has_err = steps.iter().any(|s| s.status == "error");
    ActionReport {
        success: !has_err,
        needs_reboot,
        steps,
    }
}

pub fn apply_gaming_optimizations(
    opts: &ApplyOptions,
    is_admin: bool,
    profile: &LaptopProfile,
) -> ActionReport {
    apply_gaming_optimizations_with_backup_path(opts, is_admin, profile, &backup_file_path())
}

pub fn apply_gaming_optimizations_with_backup_path(
    opts: &ApplyOptions,
    is_admin: bool,
    profile: &LaptopProfile,
    bpath: &std::path::Path,
) -> ActionReport {
    let mut steps = Vec::new();
    let mut needs_reboot = false;

    if !is_admin {
        push_err(
            &mut steps,
            "Permissions",
            "Administrator privileges required. Click 'Relaunch as Admin' in the sidebar.",
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    // Safety invariant: abort immediately if backup snapshot cannot be created or verified!
    match save_backup_snapshot_to_path(bpath, profile, false) {
        Ok(info) => push_ok(
            &mut steps,
            "Backup",
            format!(
                "Verified baseline backup ready ({}).",
                info.created_at.unwrap_or_else(|| "saved".into())
            ),
        ),
        Err(e) => {
            push_err(
                &mut steps,
                "Backup",
                format!("Backup snapshot failed — aborting optimizations to keep your PC safe: {e}"),
            );
            return ActionReport {
                success: false,
                needs_reboot: false,
                steps,
            };
        }
    }

    let mut run_id = |id: &str, en: bool| {
        let rep = toggle_single_setting_with_backup_path(id, en, is_admin, profile, bpath);
        if rep.needs_reboot {
            needs_reboot = true;
        }
        steps.extend(rep.steps);
    };

    if opts.power_plan {
        run_id("cstates", true);
        run_id("cpu_min_max", true);
        run_id("core_parking", true);
        run_id("power_io", true);
        run_id("cool_mode", opts.cool_mode);
    }
    if opts.gpu_gaming {
        run_id("hags", true);
        run_id("windowed_opt", true);
        run_id("explorer_vram", true);
        run_id("game_dvr", true);
        run_id("mmcss_tdr", true);
    }
    if opts.memory {
        run_id("pagefile_trim", true);
        run_id("mmagent", true);
    }
    if opts.network {
        run_id("network_latency", true);
    }
    let mut extra_warnings: Vec<String> = Vec::new();
    if opts.bloat_and_errors {
        run_id("bloat_cleanup", true);
        // Clean orphaned Event 7000 missing .sys drivers and surface errors cleanly
        if let Err(e) = run_powershell(
            r#"
$ErrorActionPreference='SilentlyContinue'
Get-WinEvent -FilterHashtable @{ LogName='System'; Id=7000; StartTime=(Get-Date).AddDays(-7) } -MaxEvents 25 | ForEach-Object {
  if ($_.Message -match 'The\s+([^\s]+)\s+service failed to start' -and $_.Message -match 'cannot find the file specified') {
    $regPath = "HKLM:\SYSTEM\CurrentControlSet\Services\$($Matches[1])"
    if (Test-Path $regPath) {
      $img = (Get-ItemProperty $regPath).ImagePath
      if ($img -match '\.sys$') {
        $diskPath = $img -replace '^\\\?\?\\','' -replace '^SystemRoot\\','C:\Windows\'
        if (-not (Test-Path $diskPath)) { Set-ItemProperty -Path $regPath -Name 'Start' -Value 4 -Type DWord -ErrorAction Stop }
      }
    }
  }
}
"#,
        ) {
            extra_warnings.push(format!("Orphaned driver scan notice: {e}"));
        }
    }
    if opts.disable_vbs {
        run_id("disable_vbs", true);
    }
    for warn in extra_warnings {
        push_warn(&mut steps, "System & Bloat", warn);
    }

    let has_err = steps.iter().any(|s| s.status == "error");
    ActionReport {
        success: !has_err,
        needs_reboot,
        steps,
    }
}

trait RestoreOps {
    fn powercfg_set_ac(&mut self, sub: &str, guid: &str, val: &str) -> Result<(), String>;
    fn powercfg_activate(&mut self) -> Result<(), String>;
    fn reg_set_u32(&mut self, root: winreg::HKEY, path: &str, name: &str, val: u32) -> Result<(), String>;
    fn reg_set_string(&mut self, root: winreg::HKEY, path: &str, name: &str, val: &str) -> Result<(), String>;
    fn reg_set_multi(&mut self, root: winreg::HKEY, path: &str, name: &str, vals: &[String]) -> Result<(), String>;
    fn reg_delete(&mut self, root: winreg::HKEY, path: &str, name: &str) -> Result<(), String>;
    fn powershell(&mut self, script: &str) -> Result<(), String>;
    fn hidden_cmd(&mut self, prog: &str, args: &[&str]) -> Result<(), String>;
}

struct WinRestoreOps;

impl RestoreOps for WinRestoreOps {
    fn powercfg_set_ac(&mut self, sub: &str, guid: &str, val: &str) -> Result<(), String> {
        powercfg_set_ac(sub, guid, val)
    }
    fn powercfg_activate(&mut self) -> Result<(), String> {
        powercfg_activate_current()
    }
    fn reg_set_u32(&mut self, root: winreg::HKEY, path: &str, name: &str, val: u32) -> Result<(), String> {
        set_reg_u32(root, path, name, val)
    }
    fn reg_set_string(&mut self, root: winreg::HKEY, path: &str, name: &str, val: &str) -> Result<(), String> {
        set_reg_string(root, path, name, val)
    }
    fn reg_set_multi(&mut self, root: winreg::HKEY, path: &str, name: &str, vals: &[String]) -> Result<(), String> {
        set_reg_multi_string(root, path, name, vals)
    }
    fn reg_delete(&mut self, root: winreg::HKEY, path: &str, name: &str) -> Result<(), String> {
        delete_reg_value(root, path, name)
    }
    fn powershell(&mut self, script: &str) -> Result<(), String> {
        run_powershell(script).map(|_| ())
    }
    fn hidden_cmd(&mut self, prog: &str, args: &[&str]) -> Result<(), String> {
        run_hidden(prog, args).map(|_| ())
    }
}

fn execute_backup_restore<O: RestoreOps>(
    b: &LaptopBackup,
    filter_set: &Option<HashSet<String>>,
    ops: &mut O,
) -> (ActionReport, Vec<String>, usize) {
    let mut steps = Vec::new();
    let mut needs_reboot = false;
    let mut restored_keys: Vec<String> = Vec::new();
    let mut failed_count = 0usize;

    let should = |key: &str| -> bool {
        match filter_set {
            Some(set) => set.contains(key),
            None => true,
        }
    };

    let mode_label = match filter_set {
        Some(set) => format!(
            "Restoring {} selected setting(s) from backup for {} (saved {}).",
            set.len(),
            b.laptop_model,
            b.created_at
        ),
        None => format!(
            "Restoring exact backup for {} (saved {}).",
            b.laptop_model, b.created_at
        ),
    };
    push_ok(&mut steps, "Backup", mode_label);

    let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
    let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
    let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
    let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";

    let mut power_restored = 0usize;
    for (key, sub, guid, maybe_val) in [
        ("ac_idle_disable", sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad", b.ac_idle_disable),
        ("ac_min_proc0", sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c", b.ac_min_proc0),
        ("ac_min_proc1", sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964d", b.ac_min_proc1),
        ("ac_max_proc0", sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec", b.ac_max_proc0),
        ("ac_boost_mode", sub_proc, "be337238-0d82-4146-a960-4f3749d470c7", b.ac_boost_mode),
        ("ac_cp_min0", sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583", b.ac_cp_min0),
        ("ac_cp_min1", sub_proc, "0cc5b647-c1df-4637-891a-dec35c318584", b.ac_cp_min1),
        ("ac_epp0", sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863", b.ac_epp0),
        ("ac_aspm", sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5", b.ac_aspm),
        ("ac_wifi_ps", sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a", b.ac_wifi_ps),
        ("ac_usb_suspend", sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", b.ac_usb_suspend),
    ] {
        if should(key) {
            if let Some(v) = maybe_val {
                let s = v.to_string();
                match ops.powercfg_set_ac(sub, guid, &s) {
                    Ok(()) => {
                        power_restored += 1;
                        restored_keys.push(key.to_string());
                    }
                    Err(e) => {
                        failed_count += 1;
                        push_err(&mut steps, "CPU & Power", format!("Failed to restore {key}: {e}"));
                    }
                }
            }
        }
    }
    if power_restored > 0 {
        match ops.powercfg_activate() {
            Ok(()) => push_ok(
                &mut steps,
                "CPU & Power",
                format!("Restored {} AC power plan setting(s).", power_restored),
            ),
            Err(e) => {
                failed_count += 1;
                push_err(
                    &mut steps,
                    "CPU & Power",
                    format!("Restored {power_restored} AC setting(s) but failed to activate scheme: {e}"),
                );
            }
        }
    }

    let mut gpu_restored = 0usize;
    let gfx_key = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
    if should("hags") {
        if let Some(h) = b.hags {
            match ops.reg_set_u32(HKEY_LOCAL_MACHINE, gfx_key, "HwSchMode", h) {
                Ok(()) => {
                    gpu_restored += 1;
                    needs_reboot = true;
                    restored_keys.push("hags".into());
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "GPU & Gaming", format!("Failed to restore HAGS: {e}"));
                }
            }
        }
    }
    if should("tdr_delay") {
        let res = if let Some(t) = b.tdr_delay {
            ops.reg_set_u32(HKEY_LOCAL_MACHINE, gfx_key, "TdrDelay", t)
        } else {
            ops.reg_delete(HKEY_LOCAL_MACHINE, gfx_key, "TdrDelay")
        };
        match res {
            Ok(()) => {
                gpu_restored += 1;
                needs_reboot = true;
                restored_keys.push("tdr_delay".into());
            }
            Err(e) => {
                failed_count += 1;
                push_err(&mut steps, "GPU & Gaming", format!("Failed to restore TdrDelay: {e}"));
            }
        }
    }

    let gpu_pref = r"Software\Microsoft\DirectX\UserGpuPreferences";
    if should("explorer_gpu_pref") {
        let res = if let Some(ref exp) = b.explorer_gpu_pref {
            ops.reg_set_string(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe", exp)
        } else {
            ops.reg_delete(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe")
        };
        match res {
            Ok(()) => {
                gpu_restored += 1;
                restored_keys.push("explorer_gpu_pref".into());
            }
            Err(e) => {
                failed_count += 1;
                push_err(&mut steps, "GPU & Gaming", format!("Failed to restore explorer_gpu_pref: {e}"));
            }
        }
    }
    if should("dx_global_settings") {
        let res = if let Some(ref dx) = b.dx_global_settings {
            ops.reg_set_string(HKEY_CURRENT_USER, gpu_pref, "DirectXUserGlobalSettings", dx)
        } else {
            ops.reg_delete(HKEY_CURRENT_USER, gpu_pref, "DirectXUserGlobalSettings")
        };
        match res {
            Ok(()) => {
                gpu_restored += 1;
                restored_keys.push("dx_global_settings".into());
            }
            Err(e) => {
                failed_count += 1;
                push_err(&mut steps, "GPU & Gaming", format!("Failed to restore dx_global_settings: {e}"));
            }
        }
    }

    let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
    let mm_sys = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
    let games = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";

    for (key, root, path, name, maybe_val, reboot) in [
        ("game_mode", HKEY_CURRENT_USER, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", b.game_mode, false),
        ("game_dvr", HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled", b.game_dvr, false),
        ("app_capture", HKEY_CURRENT_USER, dvr, "AppCaptureEnabled", b.app_capture, false),
        ("hist_capture", HKEY_CURRENT_USER, dvr, "HistoricalCaptureEnabled", b.hist_capture, false),
        ("mm_net_throttle", HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex", b.mm_net_throttle, true),
        ("mm_sys_resp", HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness", b.mm_sys_resp, true),
        ("mm_gpu_prio", HKEY_LOCAL_MACHINE, games, "GPU Priority", b.mm_gpu_prio, true),
        ("mm_prio", HKEY_LOCAL_MACHINE, games, "Priority", b.mm_prio, true),
    ] {
        if should(key) {
            if let Some(v) = maybe_val {
                match ops.reg_set_u32(root, path, name, v) {
                    Ok(()) => {
                        gpu_restored += 1;
                        if reboot {
                            needs_reboot = true;
                        }
                        restored_keys.push(key.into());
                    }
                    Err(e) => {
                        failed_count += 1;
                        push_err(&mut steps, "GPU & Gaming", format!("Failed to restore {key}: {e}"));
                    }
                }
            }
        }
    }
    for (key, name, maybe_str) in [
        ("mm_sched", "Scheduling Category", &b.mm_sched),
        ("mm_sfio", "SFIO Priority", &b.mm_sfio),
    ] {
        if should(key) {
            if let Some(ref v) = maybe_str {
                match ops.reg_set_string(HKEY_LOCAL_MACHINE, games, name, v) {
                    Ok(()) => {
                        gpu_restored += 1;
                        needs_reboot = true;
                        restored_keys.push(key.into());
                    }
                    Err(e) => {
                        failed_count += 1;
                        push_err(&mut steps, "GPU & Gaming", format!("Failed to restore {key}: {e}"));
                    }
                }
            }
        }
    }
    if gpu_restored > 0 {
        push_ok(
            &mut steps,
            "GPU & Gaming",
            format!("Restored {} GPU, Game DVR & MMCSS setting(s).", gpu_restored),
        );
    }

    let mut mem_restored = 0usize;
    if should("paging_files") {
        if let Some(ref pf) = b.paging_files {
            match ops.reg_set_multi(
                HKEY_LOCAL_MACHINE,
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
                "PagingFiles",
                pf,
            ) {
                Ok(()) => {
                    mem_restored += 1;
                    needs_reboot = true;
                    restored_keys.push("paging_files".into());
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Memory & SSD", format!("Failed to restore paging_files: {e}"));
                }
            }
        }
    }
    for (key, enabled, flag) in [
        ("mm_compression", b.mm_compression, "-MemoryCompression"),
        ("mm_page_combining", b.mm_page_combining, "-PageCombining"),
        ("mm_prelaunch", b.mm_prelaunch, "-ApplicationPreLaunch"),
    ] {
        if should(key) {
            let cmd = if enabled {
                format!("Enable-MMAgent {flag} -ErrorAction Stop")
            } else {
                format!("Disable-MMAgent {flag} -ErrorAction Stop")
            };
            match ops.powershell(&cmd) {
                Ok(()) => {
                    mem_restored += 1;
                    restored_keys.push(key.into());
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Memory & SSD", format!("Failed to restore {key}: {e}"));
                }
            }
        }
    }
    if mem_restored > 0 {
        push_ok(
            &mut steps,
            "Memory & SSD",
            format!("Restored {} Pagefile & MMAgent setting(s).", mem_restored),
        );
    }

    let mut net_restored = 0usize;
    let mut any_rsc_restored = false;
    for ad in &b.adapters {
        let safe_name = ad.name.replace('\'', "''");
        let rsc_key = format!("adapter:{}:rsc", ad.guid);
        let dns_key = format!("adapter:{}:dns", ad.guid);
        let ack_key = format!("adapter:{}:tcp_ack", ad.guid);
        let nd_key = format!("adapter:{}:tcp_nodelay", ad.guid);

        if should(&rsc_key) {
            let cmd = if ad.rsc_ipv4 {
                format!("Enable-NetAdapterRsc -Name '{safe_name}' -ErrorAction Stop")
            } else {
                format!("Disable-NetAdapterRsc -Name '{safe_name}' -ErrorAction Stop")
            };
            match ops.powershell(&cmd) {
                Ok(()) => {
                    any_rsc_restored = true;
                    net_restored += 1;
                    needs_reboot = true;
                    restored_keys.push(rsc_key);
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Network", format!("Failed to restore RSC for {}: {e}", ad.name));
                }
            }
        }
        if should(&dns_key) {
            let dns_cmd = if ad.dns_dhcp || ad.dns_servers.is_empty() {
                format!(
                    "Set-DnsClientServerAddress -InterfaceAlias '{safe_name}' -ResetServerAddresses -ErrorAction Stop; Clear-DnsClientCache"
                )
            } else {
                let list = ad
                    .dns_servers
                    .iter()
                    .map(|s| format!("'{}'", s.replace('\'', "")))
                    .collect::<Vec<_>>()
                    .join(",");
                format!(
                    "Set-DnsClientServerAddress -InterfaceAlias '{safe_name}' -ServerAddresses @({list}) -ErrorAction Stop; Clear-DnsClientCache"
                )
            };
            match ops.powershell(&dns_cmd) {
                Ok(()) => {
                    net_restored += 1;
                    restored_keys.push(dns_key);
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Network", format!("Failed to restore DNS for {}: {e}", ad.name));
                }
            }
        }
        let if_path = format!(
            r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{}",
            ad.guid
        );
        if should(&ack_key) {
            let res = if let Some(v) = ad.tcp_ack_freq {
                ops.reg_set_u32(HKEY_LOCAL_MACHINE, &if_path, "TcpAckFrequency", v)
            } else {
                ops.reg_delete(HKEY_LOCAL_MACHINE, &if_path, "TcpAckFrequency")
            };
            match res {
                Ok(()) => {
                    net_restored += 1;
                    needs_reboot = true;
                    restored_keys.push(ack_key);
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Network", format!("Failed to restore TcpAckFrequency for {}: {e}", ad.name));
                }
            }
        }
        if should(&nd_key) {
            let res = if let Some(v) = ad.tcp_no_delay {
                ops.reg_set_u32(HKEY_LOCAL_MACHINE, &if_path, "TCPNoDelay", v)
            } else {
                ops.reg_delete(HKEY_LOCAL_MACHINE, &if_path, "TCPNoDelay")
            };
            match res {
                Ok(()) => {
                    net_restored += 1;
                    needs_reboot = true;
                    restored_keys.push(nd_key);
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "Network", format!("Failed to restore TCPNoDelay for {}: {e}", ad.name));
                }
            }
        }
    }
    if any_rsc_restored {
        if let Err(e) = ops.hidden_cmd("netsh.exe", &["int", "tcp", "set", "global", "rsc=enabled"]) {
            failed_count += 1;
            push_err(&mut steps, "Network", format!("Failed to re-enable global TCP RSC: {e}"));
        }
    }
    if net_restored > 0 {
        push_ok(
            &mut steps,
            "Network",
            format!("Restored {} network adapter setting(s).", net_restored),
        );
    }

    let mut sys_restored = 0usize;
    if should("widgets") {
        let p = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        let res = if let Some(v) = b.widgets {
            ops.reg_set_u32(HKEY_CURRENT_USER, p, "TaskbarDa", v)
        } else {
            ops.reg_delete(HKEY_CURRENT_USER, p, "TaskbarDa")
        };
        match res {
            Ok(()) => {
                sys_restored += 1;
                restored_keys.push("widgets".into());
            }
            Err(e) => {
                failed_count += 1;
                push_err(&mut steps, "System & Bloat", format!("Failed to restore widgets: {e}"));
            }
        }
    }
    if should("bg_apps_disabled") {
        let p = r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications";
        let res = if let Some(v) = b.bg_apps_disabled {
            ops.reg_set_u32(HKEY_CURRENT_USER, p, "GlobalUserDisabled", v)
        } else {
            ops.reg_delete(HKEY_CURRENT_USER, p, "GlobalUserDisabled")
        };
        match res {
            Ok(()) => {
                sys_restored += 1;
                restored_keys.push("bg_apps_disabled".into());
            }
            Err(e) => {
                failed_count += 1;
                push_err(&mut steps, "System & Bloat", format!("Failed to restore bg_apps_disabled: {e}"));
            }
        }
    }
    if should("ad_id") {
        if let Some(v) = b.ad_id {
            match ops.reg_set_u32(
                HKEY_CURRENT_USER,
                r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
                "Enabled",
                v,
            ) {
                Ok(()) => {
                    sys_restored += 1;
                    restored_keys.push("ad_id".into());
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "System & Bloat", format!("Failed to restore ad_id: {e}"));
                }
            }
        }
    }

    for s in &b.services {
        let svc_key = format!("service:{}", s.name);
        if should(&svc_key) {
            let safe = s.name.replace('\'', "''");
            let mode = match s.start_type.as_str() {
                "Disabled" => "Disabled",
                "Manual" => "Manual",
                _ => "Automatic",
            };
            let mut cmd = format!("Set-Service -Name '{safe}' -StartupType {mode} -ErrorAction Stop");
            if s.was_running && mode != "Disabled" {
                cmd.push_str(&format!("; Start-Service -Name '{safe}' -ErrorAction Stop"));
            }
            match ops.powershell(&cmd) {
                Ok(()) => {
                    sys_restored += 1;
                    restored_keys.push(svc_key);
                }
                Err(e) => {
                    failed_count += 1;
                    push_err(&mut steps, "System & Bloat", format!("Failed to restore service {}: {e}", s.name));
                }
            }
        }
    }
    if sys_restored > 0 {
        push_ok(
            &mut steps,
            "System & Bloat",
            format!("Restored {} UI flag & service setting(s).", sys_restored),
        );
    }

    if should("hypervisor_launch") {
        let mut hv_errs = Vec::new();
        if let Err(e) = ops.hidden_cmd("bcdedit.exe", &["/set", "hypervisorlaunchtype", &b.hypervisor_launch]) {
            hv_errs.push(e);
        }
        if let Err(e) = ops.reg_delete(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
        ) {
            hv_errs.push(e);
        }
        if hv_errs.is_empty() {
            needs_reboot = true;
            restored_keys.push("hypervisor_launch".into());
            push_ok(
                &mut steps,
                "Advanced",
                format!("Restored hypervisorlaunchtype={}.", b.hypervisor_launch),
            );
        } else {
            failed_count += 1;
            push_err(&mut steps, "Advanced", format!("Failed to restore hypervisor_launch: {}", hv_errs.join("; ")));
        }
    }

    let report = ActionReport {
        success: failed_count == 0,
        needs_reboot,
        steps,
    };
    (report, restored_keys, failed_count)
}

pub fn undo_gaming_optimizations(
    is_admin: bool,
    selected_keys: Option<Vec<String>>,
) -> ActionReport {
    let mut steps = Vec::new();
    if !is_admin {
        push_err(
            &mut steps,
            "Permissions",
            "Administrator privileges required to restore backup. Click 'Relaunch as Admin'.",
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    let filter_set: Option<HashSet<String>> = selected_keys.map(|v| v.into_iter().collect());
    if let Some(ref set) = filter_set {
        if set.is_empty() {
            push_warn(&mut steps, "Undo", "No settings selected to restore.");
            return ActionReport {
                success: true,
                needs_reboot: false,
                steps,
            };
        }
    }

    let bpath = backup_file_path();
    let backup: Option<LaptopBackup> = std::fs::read_to_string(&bpath)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    if let Some(b) = backup {
        let mut ops = WinRestoreOps;
        let (report, restored_keys, failed_count) = execute_backup_restore(&b, &filter_set, &mut ops);
        if filter_set.is_none() && failed_count == 0 {
            clear_touched_record();
        } else if !restored_keys.is_empty() {
            remove_touched_keys(&restored_keys);
        }
        return report;
    }

    // No backup.json found -> restore Windows defaults with strict per-operation error checks
    let mut needs_reboot = false;
    let mut ok_count = 0usize;
    let mut fail_count = 0usize;
    push_warn(
        &mut steps,
        "Backup",
        "No backup.json found — restoring clean Windows 11 defaults.",
    );

    let default_ops: Vec<(&str, Result<(), String>, bool)> = vec![
        ("Balanced Power Plan", run_hidden("powercfg.exe", &["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"]).map(|_| ()), false),
        ("DirectX Global Settings", delete_reg_value(HKEY_CURRENT_USER, r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings"), false),
        ("GPU TDR Delay", delete_reg_value(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "TdrDelay"), true),
        ("MMCSS Games Priority", set_reg_u32(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games", "Priority", 2), true),
        ("System Managed Pagefile", set_reg_multi_string(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management", "PagingFiles", &[r"?:\pagefile.sys".to_string()]), true),
        ("MMAgent & Network Defaults", run_powershell("Enable-MMAgent -MemoryCompression -ErrorAction Stop; Enable-MMAgent -PageCombining -ErrorAction Stop; Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { try { Enable-NetAdapterRsc -Name $_.Name -ErrorAction Stop } catch {}; Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses -ErrorAction Stop }; netsh int tcp set global rsc=enabled | Out-Null; Clear-DnsClientCache").map(|_| ()), true),
        ("Hypervisor Auto", run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", "auto"]).map(|_| ()), true),
        ("VBS Registry Key", delete_reg_value(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\DeviceGuard", "EnableVirtualizationBasedSecurity"), true),
    ];

    for (label, res, reboot) in default_ops {
        match res {
            Ok(()) => {
                ok_count += 1;
                if reboot {
                    needs_reboot = true;
                }
            }
            Err(e) => {
                fail_count += 1;
                push_err(&mut steps, "Defaults", format!("Failed to restore {label}: {e}"));
            }
        }
    }

    if ok_count > 0 {
        push_ok(
            &mut steps,
            "Defaults",
            format!("Restored {ok_count} default Windows setting(s) ({fail_count} failed)."),
        );
    }
    if fail_count == 0 {
        clear_touched_record();
    }

    ActionReport {
        success: fail_count == 0,
        needs_reboot,
        steps,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuideSection {
    pub title: String,
    pub subtitle: String,
    pub tips: Vec<String>,
}

pub fn build_dynamic_gaming_guide(profile: &LaptopProfile) -> Vec<GuideSection> {
    let mut sections = Vec::new();
    let fps_cap = profile.display_refresh_hz;
    let vrr_cap = if fps_cap >= 60 {
        fps_cap.saturating_sub(3)
    } else {
        fps_cap
    };

    match profile.primary_gpu_vendor.as_str() {
        "NVIDIA" => sections.push(GuideSection {
            title: format!("NVIDIA Control Panel ({})", profile.primary_gpu_name),
            subtitle: format!("{:.0} GB VRAM · {} @ {}Hz", profile.primary_vram_gb, profile.display_resolution, fps_cap),
            tips: vec![
                "Low Latency Mode: ON globally (in-game NVIDIA Reflex On + Boost overrides automatically).".into(),
                "Power Management Mode: Normal globally → Prefer Maximum Performance per-game under Program Settings.".into(),
                "Shader Cache Size: 10 GB or Unlimited (eliminates UE5 / DX12 shader stutters).".into(),
                "Texture Filtering — Quality: High Performance | Trilinear Optimization: ON | Threaded Optimization: Auto.".into(),
                format!("PhysX Processor: Set to {}.", profile.primary_gpu_name),
            ],
        }),
        "AMD" => sections.push(GuideSection {
            title: format!("AMD Adrenalin ({})", profile.primary_gpu_name),
            subtitle: format!("{:.0} GB VRAM · {} @ {}Hz", profile.primary_vram_gb, profile.display_resolution, fps_cap),
            tips: vec![
                "Radeon Anti-Lag / Anti-Lag 2: Enabled for competitive shooters.".into(),
                "Radeon Chill & Radeon Boost: Disabled for steady frame pacing.".into(),
                "Texture Filtering Quality: Performance | Surface Format Optimization: Enabled.".into(),
                "Wait for Vertical Refresh: Off unless application specifies (enable FreeSync if display supports VRR).".into(),
            ],
        }),
        _ => sections.push(GuideSection {
            title: format!("Intel Graphics ({})", profile.primary_gpu_name),
            subtitle: format!("{} @ {}Hz", profile.display_resolution, fps_cap),
            tips: vec![
                "Keep Intel Arc / Xe drivers current for major DX11/DX12 FPS gains.".into(),
                "Low Latency Mode: On (or On + Boost where supported).".into(),
                "Use Intel XeSS or FSR Quality upscaling for smooth frame times.".into(),
            ],
        }),
    }

    let vram_tip = if profile.primary_vram_gb > 0.0 && profile.primary_vram_gb <= 4.5 {
        "Texture Quality: Low–Medium (4 GB VRAM limit — prevents sudden stutter spikes)."
    } else if profile.primary_vram_gb <= 6.5 {
        "Texture Quality: Medium (6 GB VRAM sweet spot — stays under 5.5 GB for smooth 1% lows)."
    } else if profile.primary_vram_gb <= 8.5 {
        "Texture Quality: High (8 GB VRAM handles High textures smoothly in most titles)."
    } else {
        "Texture Quality: High–Ultra (plenty of VRAM headroom)."
    };

    sections.push(GuideSection {
        title: format!("In-Game Settings ({} @ {}Hz)", profile.display_resolution, fps_cap),
        subtitle: format!("Auto-tuned for {:.0} GB VRAM & {:.0} GB RAM", profile.primary_vram_gb, profile.ram_total_gb),
        tips: vec![
            vram_tip.into(),
            "Shadows, Global Illumination, Reflections & Volumetric Fog: Low (biggest laptop FPS boost).".into(),
            format!("In-Game FPS Cap: {} FPS (or {} FPS with G-SYNC/FreeSync VRR) to keep GPU under 99% latency wall.", fps_cap, vrr_cap),
            "Display Mode: Fullscreen or Borderless Fullscreen (Flip-Model Windowed Optimizations enabled).".into(),
        ],
    });

    sections.push(GuideSection {
        title: format!("Laptop Thermals ({} {})", profile.manufacturer, profile.model),
        subtitle: format!("{} ({}C/{}T) · {:.0} GB {} RAM", profile.cpu_vendor, profile.physical_cores, profile.logical_threads, profile.ram_total_gb, profile.ram_channels),
        tips: vec![
            "Always play plugged into AC power so CPU/GPU turbo limits unlock fully.".into(),
            "Raise the rear of your laptop 2–3 cm (or use a stand) to drop CPU & NVMe SSD temps by 6–10°C.".into(),
            "Enable Cool Mode inside VoltOpt if CPU exceeds 90°C or fans feel too loud.".into(),
        ],
    });

    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_backup() -> LaptopBackup {
        LaptopBackup {
            created_at: "2026-12-25 18:00:00".into(),
            laptop_model: "TestBook Pro".into(),
            ac_idle_disable: Some(0),
            ac_min_proc0: Some(5),
            ac_min_proc1: None,
            ac_max_proc0: Some(100),
            ac_boost_mode: Some(2),
            ac_cp_min0: Some(10),
            ac_cp_min1: None,
            ac_epp0: Some(33),
            ac_aspm: Some(1),
            ac_wifi_ps: Some(1),
            ac_usb_suspend: Some(1),
            hags: Some(1),
            explorer_gpu_pref: None,
            dx_global_settings: None,
            game_mode: Some(1),
            game_dvr: Some(1),
            app_capture: Some(1),
            hist_capture: Some(1),
            mm_gpu_prio: Some(8),
            mm_prio: Some(2),
            mm_sched: Some("Medium".into()),
            mm_sfio: Some("Normal".into()),
            mm_net_throttle: Some(10),
            mm_sys_resp: Some(20),
            tdr_delay: None,
            paging_files: Some(vec![r"?:\pagefile.sys".into()]),
            mm_compression: true,
            mm_page_combining: true,
            mm_prelaunch: true,
            widgets: Some(1),
            bg_apps_disabled: Some(0),
            ad_id: Some(1),
            adapters: vec![AdapterBackup {
                name: "Wi-Fi".into(),
                guid: "{1111-2222}".into(),
                rsc_ipv4: true,
                dns_dhcp: true,
                dns_servers: vec!["192.168.1.1".into()],
                tcp_ack_freq: None,
                tcp_no_delay: None,
            }],
            services: vec![ServiceBackup {
                name: "DiagTrack".into(),
                start_type: "Automatic".into(),
                was_running: true,
            }],
            hypervisor_launch: "auto".into(),
        }
    }

    #[test]
    fn diff_classifies_voltopt_external_and_unchanged() {
        let bk = sample_backup();
        let mut cur = bk.clone();

        // 1) VoltOpt changed HAGS (1 -> 2) and DiagTrack (Automatic -> Disabled)
        cur.hags = Some(2);
        cur.services[0].start_type = "Disabled".into();
        cur.services[0].was_running = false;

        // 2) OEM utility changed EPP (33 -> 60) even though VoltOpt had set it to 20
        cur.ac_epp0 = Some(60);

        // 3) Windows Update changed ac_max_proc0 (100 -> 99) which VoltOpt never touched
        cur.ac_max_proc0 = Some(99);

        // 4) Router DHCP handed out a different DNS IP while still on DHCP -> should stay unchanged
        cur.adapters[0].dns_servers = vec!["10.0.0.1".into()];

        let mut touched = TouchedRecord::default();
        touched.applied_values.insert("hags".into(), fmt_hags(2));
        touched
            .applied_values
            .insert("service:DiagTrack".into(), fmt_service("Disabled", false));
        touched.applied_values.insert("ac_epp0".into(), "20".into());

        let rep = build_diff_report(&bk, &cur, true, &touched);
        assert!(rep.has_backup);
        assert_eq!(rep.voltopt_changed_count, 2);
        assert_eq!(rep.external_changed_count, 2);

        let by_key = |k: &str| rep.items.iter().find(|i| i.key == k).unwrap();
        assert_eq!(by_key("hags").status, "voltopt");
        assert!(by_key("hags").selected_by_default);

        assert_eq!(by_key("service:DiagTrack").status, "voltopt");
        assert!(by_key("service:DiagTrack").selected_by_default);

        assert_eq!(by_key("ac_epp0").status, "external");
        assert!(!by_key("ac_epp0").selected_by_default);

        assert_eq!(by_key("ac_max_proc0").status, "external");
        assert!(!by_key("ac_max_proc0").selected_by_default);

        assert_eq!(by_key("adapter:{1111-2222}:dns").status, "unchanged");
        assert!(!by_key("adapter:{1111-2222}:dns").selected_by_default);
    }

    #[test]
    fn diff_handles_legacy_backup_without_touched_file() {
        let bk = sample_backup();
        let mut cur = bk.clone();
        cur.game_dvr = Some(0); // Known VoltOpt value
        cur.ac_epp0 = Some(77); // Unknown external OEM value

        let rep = build_diff_report(&bk, &cur, false, &TouchedRecord::default());
        let by_key = |k: &str| rep.items.iter().find(|i| i.key == k).unwrap();
        assert_eq!(by_key("game_dvr").status, "voltopt");
        assert!(by_key("game_dvr").selected_by_default);
        assert_eq!(by_key("ac_epp0").status, "external");
        assert!(!by_key("ac_epp0").selected_by_default);
    }

    #[test]
    fn verify_backup_file_validates_valid_and_rejects_corrupt() {
        let dir = std::env::temp_dir().join(format!(
            "voltopt_bk_verify_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);

        let valid_path = dir.join("valid_backup.json");
        let bk = sample_backup();
        std::fs::write(&valid_path, serde_json::to_string_pretty(&bk).unwrap()).unwrap();
        let info = verify_backup_file(&valid_path).unwrap();
        assert!(info.exists);
        assert_eq!(info.laptop_model.as_deref(), Some("TestBook Pro"));
        assert_eq!(info.adapters_count, 1);
        assert_eq!(info.services_count, 1);

        let corrupt_path = dir.join("corrupt_backup.json");
        std::fs::write(&corrupt_path, "{ not valid json").unwrap();
        assert!(verify_backup_file(&corrupt_path).is_err());

        let missing_path = dir.join("missing.json");
        assert!(verify_backup_file(&missing_path).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_and_toggle_abort_when_backup_fails() {
        // Point backup path to an existing directory so atomic write/verify MUST fail.
        let dir_as_file = std::env::temp_dir().join(format!(
            "voltopt_bad_backup_dir_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir_as_file);

        let profile = LaptopProfile {
            manufacturer: "Test".into(),
            model: "UnitTest".into(),
            is_laptop: true,
            cpu_vendor: "Intel".into(),
            cpu_name: "Test CPU".into(),
            physical_cores: 4,
            logical_threads: 8,
            ram_total_gb: 16.0,
            ram_channels: "Dual-Channel".into(),
            ram_speed_mhz: 4800,
            gpus: Vec::new(),
            primary_gpu_name: "Test GPU".into(),
            primary_gpu_vendor: "NVIDIA".into(),
            primary_vram_gb: 6.0,
            display_refresh_hz: 144,
            display_resolution: "1920x1080".into(),
            active_net_name: "Wi-Fi".into(),
            active_net_type: "Wi-Fi".into(),
            battery_pct: Some(100),
            on_ac_power: true,
            has_backup: false,
        };
        let opts = ApplyOptions {
            power_plan: true,
            gpu_gaming: true,
            memory: false,
            network: false,
            bloat_and_errors: false,
            cool_mode: false,
            disable_vbs: false,
        };

        let apply_rep =
            apply_gaming_optimizations_with_backup_path(&opts, true, &profile, &dir_as_file);
        assert!(!apply_rep.success);
        assert_eq!(apply_rep.steps.len(), 1);
        assert_eq!(apply_rep.steps[0].status, "error");
        assert_eq!(apply_rep.steps[0].category, "Backup");

        let toggle_rep = toggle_single_setting_with_backup_path(
            "game_dvr",
            true,
            true,
            &profile,
            &dir_as_file,
        );
        assert!(!toggle_rep.success);
        assert_eq!(toggle_rep.steps.len(), 1);
        assert_eq!(toggle_rep.steps[0].status, "error");
        assert_eq!(toggle_rep.steps[0].category, "Backup");

        let _ = std::fs::remove_dir_all(&dir_as_file);
    }

    #[derive(Default)]
    struct MockRestoreOps {
        fail_power_guids: HashSet<String>,
        fail_reg_names: HashSet<String>,
        fail_ps_substrings: Vec<String>,
        fail_hidden_programs: HashSet<String>,
        power_calls: usize,
        reg_calls: usize,
        ps_calls: usize,
        hidden_calls: usize,
    }

    impl RestoreOps for MockRestoreOps {
        fn powercfg_set_ac(&mut self, _sub: &str, guid: &str, _val: &str) -> Result<(), String> {
            self.power_calls += 1;
            if self.fail_power_guids.contains(guid) {
                Err(format!("mock powercfg failure for {guid}"))
            } else {
                Ok(())
            }
        }
        fn powercfg_activate(&mut self) -> Result<(), String> {
            Ok(())
        }
        fn reg_set_u32(
            &mut self,
            _root: winreg::HKEY,
            _path: &str,
            name: &str,
            _val: u32,
        ) -> Result<(), String> {
            self.reg_calls += 1;
            if self.fail_reg_names.contains(name) {
                Err(format!("mock reg access denied: {name}"))
            } else {
                Ok(())
            }
        }
        fn reg_set_string(
            &mut self,
            _root: winreg::HKEY,
            _path: &str,
            name: &str,
            _val: &str,
        ) -> Result<(), String> {
            self.reg_calls += 1;
            if self.fail_reg_names.contains(name) {
                Err(format!("mock reg access denied: {name}"))
            } else {
                Ok(())
            }
        }
        fn reg_set_multi(
            &mut self,
            _root: winreg::HKEY,
            _path: &str,
            name: &str,
            _vals: &[String],
        ) -> Result<(), String> {
            self.reg_calls += 1;
            if self.fail_reg_names.contains(name) {
                Err(format!("mock reg access denied: {name}"))
            } else {
                Ok(())
            }
        }
        fn reg_delete(
            &mut self,
            _root: winreg::HKEY,
            _path: &str,
            name: &str,
        ) -> Result<(), String> {
            self.reg_calls += 1;
            if self.fail_reg_names.contains(name) {
                Err(format!("mock reg delete denied: {name}"))
            } else {
                Ok(())
            }
        }
        fn powershell(&mut self, script: &str) -> Result<(), String> {
            self.ps_calls += 1;
            if self.fail_ps_substrings.iter().any(|s| script.contains(s)) {
                Err("mock powershell execution error".into())
            } else {
                Ok(())
            }
        }
        fn hidden_cmd(&mut self, prog: &str, _args: &[&str]) -> Result<(), String> {
            self.hidden_calls += 1;
            if self.fail_hidden_programs.contains(prog) {
                Err(format!("mock {prog} failure"))
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn undo_partial_failures_never_increment_restored_counts_or_mark_failed_keys_restored() {
        let bk = sample_backup();
        let mut ops = MockRestoreOps::default();
        // Inject failures across powercfg, registry, PowerShell, and bcdedit
        ops.fail_power_guids
            .insert("36687f9e-e3a5-4dbf-b1dc-15eb381c6863".into()); // ac_epp0
        ops.fail_reg_names.insert("HwSchMode".into()); // hags
        ops.fail_ps_substrings.push("DiagTrack".into()); // service:DiagTrack
        ops.fail_hidden_programs.insert("bcdedit.exe".into()); // hypervisor_launch

        let filter: HashSet<String> = [
            "ac_epp0",
            "ac_boost_mode",
            "hags",
            "game_dvr",
            "service:DiagTrack",
            "hypervisor_launch",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let (report, restored_keys, failed_count) =
            execute_backup_restore(&bk, &Some(filter), &mut ops);

        assert!(!report.success, "partial failure must return success=false");
        assert_eq!(failed_count, 4);

        // Succeeded keys ARE recorded
        assert!(restored_keys.contains(&"ac_boost_mode".to_string()));
        assert!(restored_keys.contains(&"game_dvr".to_string()));

        // Failed keys MUST NOT be recorded as restored
        assert!(!restored_keys.contains(&"ac_epp0".to_string()));
        assert!(!restored_keys.contains(&"hags".to_string()));
        assert!(!restored_keys.contains(&"service:DiagTrack".to_string()));
        assert!(!restored_keys.contains(&"hypervisor_launch".to_string()));

        // Per-category restored counts must reflect ONLY succeeded operations (1 AC power, 1 GPU)
        assert!(report
            .steps
            .iter()
            .any(|s| s.status == "ok" && s.message.contains("Restored 1 AC power plan setting(s).")));
        assert!(report
            .steps
            .iter()
            .any(|s| s.status == "ok" && s.message.contains("Restored 1 GPU, Game DVR & MMCSS setting(s).")));
        assert_eq!(
            report.steps.iter().filter(|s| s.status == "error").count(),
            4
        );
    }

    #[test]
    fn undo_full_success_restores_all_selected_keys_cleanly() {
        let bk = sample_backup();
        let mut ops = MockRestoreOps::default();
        let filter: HashSet<String> = ["ac_epp0", "hags", "game_dvr", "service:DiagTrack"]
            .into_iter()
            .map(String::from)
            .collect();

        let (report, restored_keys, failed_count) =
            execute_backup_restore(&bk, &Some(filter), &mut ops);

        assert!(report.success);
        assert_eq!(failed_count, 0);
        assert_eq!(restored_keys.len(), 4);
        assert!(report.needs_reboot);
    }
}
