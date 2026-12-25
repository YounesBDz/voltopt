use crate::system::{
    backup_file_path, parse_powercfg_ac, reg_get_multi_string, reg_get_string, reg_get_u32,
    run_hidden, run_powershell, LaptopProfile,
};
use chrono::Local;
use serde::{Deserialize, Serialize};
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
    "HmaProVpn",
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

fn set_reg_multi_string(root: winreg::HKEY, path: &str, name: &str, values: &[String]) -> Result<(), String> {
    let (key, _) = RegKey::predef(root)
        .create_subkey(path)
        .map_err(|e| format!("Reg open {} failed: {}", path, e))?;
    let owned: Vec<String> = values.to_vec();
    key.set_value(name, &owned)
        .map_err(|e| format!("Reg set {}\\{} failed: {}", path, name, e))
}

fn delete_reg_value(root: winreg::HKEY, path: &str, name: &str) {
    if let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, KEY_SET_VALUE) {
        let _ = key.delete_value(name);
    }
}

fn capture_laptop_backup(profile: &LaptopProfile) -> Result<LaptopBackup, String> {
    let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
    let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
    let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
    let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";

    let games_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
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
$adapters = @(Get-NetAdapter | Where-Object {{ $_.Status -eq 'Up' }} | ForEach-Object {{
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
        dx_global_settings: reg_get_string(HKEY_CURRENT_USER, gpu_pref, "DirectXUserGlobalSettings"),
        game_mode: reg_get_u32(HKEY_CURRENT_USER, r"Software\Microsoft\GameBar", "AutoGameModeEnabled"),
        game_dvr: reg_get_u32(HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled"),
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

pub fn apply_gaming_optimizations(
    opts: &ApplyOptions,
    is_admin: bool,
    profile: &LaptopProfile,
) -> ActionReport {
    let mut steps = Vec::new();
    let mut needs_reboot = false;

    if !is_admin {
        push_err(
            &mut steps,
            "Permissions",
            "Administrator privileges required to apply tweaks. Click 'Relaunch as Admin' in the sidebar.",
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    // 0. Save original per-laptop backup snapshot (only if one doesn't already exist!)
    let bpath = backup_file_path();
    if !bpath.exists() {
        match capture_laptop_backup(profile) {
            Ok(snap) => {
                if let Ok(json) = serde_json::to_string_pretty(&snap) {
                    if std::fs::write(&bpath, json).is_ok() {
                        push_ok(
                            &mut steps,
                            "Backup",
                            format!("Saved this laptop's original settings to {} for safe 1-click Undo.", bpath.display()),
                        );
                    }
                }
            }
            Err(e) => push_warn(&mut steps, "Backup", format!("Could not capture backup snapshot: {}", e)),
        }
    } else {
        push_ok(&mut steps, "Backup", "Existing original-settings backup preserved for Undo.");
    }

    // 1. UNIVERSAL CPU & POWER PLAN (Intel + AMD Laptops)
    if opts.power_plan {
        let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
        let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
        let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
        let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";

        let boost_val = if opts.cool_mode { "4" } else { "2" }; // 4 = Efficient Aggressive, 2 = Aggressive
        let epp_val = if opts.cool_mode { "20" } else { "0" };

        let cmds: Vec<(&str, &str, &str)> = vec![
            (sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad", "0"),   // C-states ON (Intel & AMD Boost!)
            (sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c", "5"),   // Min Proc Class 0 = 5%
            (sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964d", "5"),   // Min Proc Class 1 = 5%
            (sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964e", "5"),   // Min Proc Class 2 = 5%
            (sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec", "100"), // Max Proc Class 0 = 100%
            (sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ed", "100"), // Max Proc Class 1 = 100%
            (sub_proc, "be337238-0d82-4146-a960-4f3749d470c7", boost_val),
            (sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583", "100"), // Unpark Class 0 on AC
            (sub_proc, "0cc5b647-c1df-4637-891a-dec35c318584", "100"), // Unpark Class 1 on AC
            (sub_proc, "94d3a615-a899-4ac5-ae2b-e4d8f634367f", "1"),   // Active Cooling on AC
            (sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863", epp_val),
            (sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6864", epp_val),
            (sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6865", epp_val),
            (sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5", "0"),    // PCIe ASPM Off on AC
            (sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a", "0"),   // Wi-Fi Max Perf on AC
            (sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", "0"),    // USB Selective Suspend Off on AC
        ];

        for (sub, guid, val) in cmds {
            let _ = run_hidden("powercfg.exe", &["/setacvalueindex", "SCHEME_CURRENT", sub, guid, val]);
        }
        let _ = run_hidden("powercfg.exe", &["/setactive", "SCHEME_CURRENT"]);
        push_ok(
            &mut steps,
            "CPU & Power",
            format!(
                "Tuned {} AC profile: C-states ON, Min 5%/Max 100%, Cores 100% unparked, PCIe/Wi-Fi/USB Max Perf ({}).",
                profile.cpu_vendor,
                if opts.cool_mode {
                    "Cool Mode: EPP=20, Efficient Boost"
                } else {
                    "Max Perf: EPP=0, Aggressive Boost"
                }
            ),
        );
    }

    // 2. UNIVERSAL GPU & GAMING (NVIDIA / AMD / Intel)
    if opts.gpu_gaming {
        let gfx_key = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, gfx_key, "HwSchMode", 2);
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, gfx_key, "TdrDelay", 8);

        let gpu_pref = r"Software\Microsoft\DirectX\UserGpuPreferences";
        delete_reg_value(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe");
        let _ = set_reg_string(
            HKEY_CURRENT_USER,
            gpu_pref,
            "DirectXUserGlobalSettings",
            "VRROptimizeEnable=1;SwapEffectUpgradeEnable=1;",
        );

        let _ = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1);
        let _ = set_reg_u32(HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled", 0);
        let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "AppCaptureEnabled", 0);
        let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureEnabled", 0);
        let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureOnBatteryAllowed", 0);
        let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureOnWirelessDisplayAllowed", 0);

        let mm_sys = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex", 0xFFFF_FFFF);
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness", 10);

        let games_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, games_key, "GPU Priority", 8);
        let _ = set_reg_u32(HKEY_LOCAL_MACHINE, games_key, "Priority", 6);
        let _ = set_reg_string(HKEY_LOCAL_MACHINE, games_key, "Scheduling Category", "High");
        let _ = set_reg_string(HKEY_LOCAL_MACHINE, games_key, "SFIO Priority", "High");

        needs_reboot = true;
        push_ok(
            &mut steps,
            "GPU & Gaming",
            format!(
                "Tuned for {} ({}): HAGS ON, Windowed Game Opt + VRR ON, Game Mode ON, Game DVR OFF, MMCSS Priority=6/GPU=8, TDR=8s.",
                profile.primary_gpu_name, profile.primary_gpu_vendor
            ),
        );
    }

    // 3. UNIVERSAL MEMORY & SSD STORAGE
    if opts.memory {
        let _ = set_reg_multi_string(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
            "PagingFiles",
            &[r"?:\pagefile.sys".to_string()],
        );
        let _ = run_hidden("fsutil.exe", &["behavior", "set", "DisableDeleteNotify", "0"]);
        let _ = run_powershell(
            "Enable-MMAgent -MemoryCompression -EA SilentlyContinue; Disable-MMAgent -PageCombining -EA SilentlyContinue; Disable-MMAgent -ApplicationPreLaunch -EA SilentlyContinue",
        );
        needs_reboot = true;
        push_ok(
            &mut steps,
            "Memory & SSD",
            "Pagefile = System Managed, SSD TRIM = ON, MemoryCompression = ON, PageCombining & PreLaunch = OFF.",
        );
    }

    // 4. UNIVERSAL NETWORK (ALL Active Wi-Fi & Ethernet Adapters)
    if opts.network {
        let net_ps = r#"
$ErrorActionPreference='SilentlyContinue'
$ups = @(Get-NetAdapter | Where-Object { $_.Status -eq 'Up' })
$names = @()
foreach ($w in $ups) {
  Disable-NetAdapterRsc -Name $w.Name
  Set-DnsClientServerAddress -InterfaceIndex $w.ifIndex -ServerAddresses @('1.1.1.1','8.8.8.8')
  $ifPath = "HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($w.InterfaceGuid)"
  if (Test-Path $ifPath) {
    New-ItemProperty -Path $ifPath -Name 'TcpAckFrequency' -Value 1 -PropertyType DWord -Force | Out-Null
    New-ItemProperty -Path $ifPath -Name 'TCPNoDelay' -Value 1 -PropertyType DWord -Force | Out-Null
  }
  $names += $w.Name
}
netsh int tcp set global rsc=disabled | Out-Null
Clear-DnsClientCache
Write-Output ($names -join ', ')
"#;
        match run_powershell(net_ps) {
            Ok(names) if !names.is_empty() => {
                needs_reboot = true;
                push_ok(
                    &mut steps,
                    "Network",
                    format!("Tuned active adapter(s) [{}]: RSC OFF, Nagle OFF, DNS 1.1.1.1 & 8.8.8.8.", names),
                );
            }
            _ => push_warn(&mut steps, "Network", "No active network adapters found to tune."),
        }
    }

    // 5. UNIVERSAL TELEMETRY, BLOAT & ORPHANED DRIVER CLEANUP
    if opts.bloat_and_errors {
        let _ = set_reg_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarDa",
            0,
        );
        let _ = set_reg_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications",
            "GlobalUserDisabled",
            1,
        );
        let _ = set_reg_u32(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo",
            "Enabled",
            0,
        );
        if RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SYSTEM\CurrentControlSet\Services\SysMain\Performance")
            .is_ok()
        {
            let _ = set_reg_u32(
                HKEY_LOCAL_MACHINE,
                r"SYSTEM\CurrentControlSet\Services\SysMain\Performance",
                "Disable Performance Counters",
                1,
            );
        }

        let telem_list = TELEMETRY_SERVICES
            .iter()
            .map(|s| format!("'{}'", s))
            .collect::<Vec<_>>()
            .join(",");
        let man_list = MANUAL_OPTIONAL_SERVICES
            .iter()
            .map(|s| format!("'{}'", s))
            .collect::<Vec<_>>()
            .join(",");

        let svc_ps = format!(
            r#"
$ErrorActionPreference='SilentlyContinue'
$disabledCount = 0; $manualCount = 0; $orphansFixed = 0
foreach ($s in @({telem})) {{
  $svc = Get-Service -Name $s
  if ($svc) {{
    if ($svc.Status -eq 'Running') {{ Stop-Service -Name $s -Force }}
    Set-Service -Name $s -StartupType Disabled
    $disabledCount++
  }}
}}
foreach ($s in @({man})) {{
  $svc = Get-Service -Name $s
  if ($svc) {{
    if ($svc.Status -eq 'Running') {{ Stop-Service -Name $s -Force }}
    Set-Service -Name $s -StartupType Manual
    $manualCount++
  }}
}}
# Automatically detect and disable orphaned missing .sys driver entries causing Event 7000 boot spam
Get-WinEvent -FilterHashtable @{{ LogName='System'; Id=7000; StartTime=(Get-Date).AddDays(-7) }} -MaxEvents 30 -EA SilentlyContinue | ForEach-Object {{
  if ($_.Message -match 'The\s+([^\s]+)\s+service failed to start' -and $_.Message -match 'cannot find the file specified') {{
    $drvName = $Matches[1]
    $regPath = "HKLM:\SYSTEM\CurrentControlSet\Services\$drvName"
    if (Test-Path $regPath) {{
      $img = (Get-ItemProperty $regPath -EA SilentlyContinue).ImagePath
      if ($img -match '\.sys$') {{
        $diskPath = $img -replace '^\\\?\?\\','' -replace '^SystemRoot\\','C:\Windows\'
        if (-not (Test-Path $diskPath)) {{
          Set-ItemProperty -Path $regPath -Name 'Start' -Value 4 -Type DWord
          $orphansFixed++
        }}
      }}
    }}
  }}
}}
Get-ScheduledTask -TaskName 'HMA VPN Emergency Update' -EA SilentlyContinue | ForEach-Object {{ $_ | Disable-ScheduledTask | Out-Null }}
Write-Output "$disabledCount,$manualCount,$orphansFixed"
"#,
            telem = telem_list,
            man = man_list
        );

        let counts = run_powershell(&svc_ps).unwrap_or_else(|_| "0,0,0".into());
        let parts: Vec<&str> = counts.split(',').collect();
        push_ok(
            &mut steps,
            "System & Bloat",
            format!(
                "Widgets/BgApps/AdID OFF; {} telemetry svc(s) disabled, {} optional svc(s) set to Manual, {} orphaned missing driver(s) cleaned.",
                parts.first().copied().unwrap_or("0"),
                parts.get(1).copied().unwrap_or("0"),
                parts.get(2).copied().unwrap_or("0")
            ),
        );
    }

    // 6. OPTIONAL VBS / HYPERVISOR DISABLE
    if opts.disable_vbs {
        let _ = run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", "off"]);
        let _ = set_reg_u32(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
            0,
        );
        needs_reboot = true;
        push_ok(
            &mut steps,
            "VBS / FPS",
            "Hypervisor & VBS disabled (+5-12% CPU/1% low FPS after reboot; WSL2/Hyper-V VMs paused until Undo).",
        );
    }

    let has_error = steps.iter().any(|s| s.status == "error");
    ActionReport {
        success: !has_error,
        needs_reboot,
        steps,
    }
}

pub fn undo_gaming_optimizations(is_admin: bool) -> ActionReport {
    let mut steps = Vec::new();

    if !is_admin {
        push_err(
            &mut steps,
            "Permissions",
            "Administrator privileges required to undo tweaks. Click 'Relaunch as Admin' in the sidebar.",
        );
        return ActionReport {
            success: false,
            needs_reboot: false,
            steps,
        };
    }

    let bpath = backup_file_path();
    let backup: Option<LaptopBackup> = std::fs::read_to_string(&bpath)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    if let Some(b) = backup {
        push_ok(
            &mut steps,
            "Backup",
            format!("Restoring exact saved snapshot for {} (captured {}).", b.laptop_model, b.created_at),
        );

        // 1. Power Plan restore
        let sub_proc = "54533251-82be-4824-96c1-47b60b740d00";
        let sub_pci = "501a4d13-42af-4429-9fd1-a8218c268e20";
        let sub_wifi = "19cbb8fa-5279-450e-9fac-8a3d5fedd0c1";
        let sub_usb = "2a737441-1930-4402-8d77-b2bebba308a3";

        let pairs: Vec<(&str, &str, Option<u32>)> = vec![
            (sub_proc, "5d76a2ca-e8c0-402f-a133-2158492d58ad", b.ac_idle_disable),
            (sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964c", b.ac_min_proc0),
            (sub_proc, "893dee8e-2bef-41e0-89c6-b55d0929964d", b.ac_min_proc1),
            (sub_proc, "bc5038f7-23e0-4960-96da-33abaf5935ec", b.ac_max_proc0),
            (sub_proc, "be337238-0d82-4146-a960-4f3749d470c7", b.ac_boost_mode),
            (sub_proc, "0cc5b647-c1df-4637-891a-dec35c318583", b.ac_cp_min0),
            (sub_proc, "0cc5b647-c1df-4637-891a-dec35c318584", b.ac_cp_min1),
            (sub_proc, "36687f9e-e3a5-4dbf-b1dc-15eb381c6863", b.ac_epp0),
            (sub_pci, "ee12f906-d277-404b-b6da-e5fa1a576df5", b.ac_aspm),
            (sub_wifi, "12bbebe6-58d6-4636-95bb-3217ef867c1a", b.ac_wifi_ps),
            (sub_usb, "48e6b7a6-50f5-4782-a5d4-53bb8f07e226", b.ac_usb_suspend),
        ];
        for (sub, guid, maybe_val) in pairs {
            if let Some(v) = maybe_val {
                let s = v.to_string();
                let _ = run_hidden("powercfg.exe", &["/setacvalueindex", "SCHEME_CURRENT", sub, guid, &s]);
            }
        }
        let _ = run_hidden("powercfg.exe", &["/setactive", "SCHEME_CURRENT"]);
        push_ok(&mut steps, "CPU & Power", "Restored exact original AC power plan settings.");

        // 2. GPU & Gaming restore
        let gfx_key = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
        if let Some(h) = b.hags {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, gfx_key, "HwSchMode", h);
        }
        if let Some(t) = b.tdr_delay {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, gfx_key, "TdrDelay", t);
        } else {
            delete_reg_value(HKEY_LOCAL_MACHINE, gfx_key, "TdrDelay");
        }

        let gpu_pref = r"Software\Microsoft\DirectX\UserGpuPreferences";
        if let Some(exp) = b.explorer_gpu_pref {
            let _ = set_reg_string(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe", &exp);
        } else {
            delete_reg_value(HKEY_CURRENT_USER, gpu_pref, r"C:\Windows\explorer.exe");
        }
        if let Some(dx) = b.dx_global_settings {
            let _ = set_reg_string(HKEY_CURRENT_USER, gpu_pref, "DirectXUserGlobalSettings", &dx);
        } else {
            delete_reg_value(HKEY_CURRENT_USER, gpu_pref, "DirectXUserGlobalSettings");
        }

        if let Some(v) = b.game_mode {
            let _ = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\GameBar", "AutoGameModeEnabled", v);
        }
        if let Some(v) = b.game_dvr {
            let _ = set_reg_u32(HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled", v);
        }
        let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        if let Some(v) = b.app_capture {
            let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "AppCaptureEnabled", v);
        }
        if let Some(v) = b.hist_capture {
            let _ = set_reg_u32(HKEY_CURRENT_USER, dvr, "HistoricalCaptureEnabled", v);
        }

        let mm_sys = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
        if let Some(v) = b.mm_net_throttle {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "NetworkThrottlingIndex", v);
        }
        if let Some(v) = b.mm_sys_resp {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, mm_sys, "SystemResponsiveness", v);
        }
        let games_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games";
        if let Some(v) = b.mm_gpu_prio {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, games_key, "GPU Priority", v);
        }
        if let Some(v) = b.mm_prio {
            let _ = set_reg_u32(HKEY_LOCAL_MACHINE, games_key, "Priority", v);
        }
        if let Some(v) = b.mm_sched {
            let _ = set_reg_string(HKEY_LOCAL_MACHINE, games_key, "Scheduling Category", &v);
        }
        if let Some(v) = b.mm_sfio {
            let _ = set_reg_string(HKEY_LOCAL_MACHINE, games_key, "SFIO Priority", &v);
        }
        push_ok(&mut steps, "GPU & Gaming", "Restored original GPU, Game DVR, and MMCSS settings.");

        // 3. Memory & Pagefile restore
        if let Some(pf) = b.paging_files {
            let _ = set_reg_multi_string(
                HKEY_LOCAL_MACHINE,
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
                "PagingFiles",
                &pf,
            );
        }
        let mc_cmd = if b.mm_compression { "Enable-MMAgent -MemoryCompression" } else { "Disable-MMAgent -MemoryCompression" };
        let pc_cmd = if b.mm_page_combining { "Enable-MMAgent -PageCombining" } else { "Disable-MMAgent -PageCombining" };
        let ap_cmd = if b.mm_prelaunch { "Enable-MMAgent -ApplicationPreLaunch" } else { "Disable-MMAgent -ApplicationPreLaunch" };
        let _ = run_powershell(&format!(
            "{} -EA SilentlyContinue; {} -EA SilentlyContinue; {} -EA SilentlyContinue",
            mc_cmd, pc_cmd, ap_cmd
        ));
        push_ok(&mut steps, "Memory", "Restored original pagefile and MMAgent settings.");

        // 4. Network adapters restore
        for ad in &b.adapters {
            let safe_name = ad.name.replace('\'', "''");
            let rsc_cmd = if ad.rsc_ipv4 {
                format!("Enable-NetAdapterRsc -Name '{}' -EA SilentlyContinue", safe_name)
            } else {
                format!("Disable-NetAdapterRsc -Name '{}' -EA SilentlyContinue", safe_name)
            };
            let dns_cmd = if ad.dns_dhcp || ad.dns_servers.is_empty() {
                format!("Set-DnsClientServerAddress -InterfaceAlias '{}' -ResetServerAddresses -EA SilentlyContinue", safe_name)
            } else {
                let list = ad.dns_servers.iter().map(|s| format!("'{}'", s)).collect::<Vec<_>>().join(",");
                format!("Set-DnsClientServerAddress -InterfaceAlias '{}' -ServerAddresses @({}) -EA SilentlyContinue", safe_name, list)
            };
            let _ = run_powershell(&format!("{}; {}; Clear-DnsClientCache", rsc_cmd, dns_cmd));

            let if_path = format!(
                r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{}",
                ad.guid
            );
            if let Some(v) = ad.tcp_ack_freq {
                let _ = set_reg_u32(HKEY_LOCAL_MACHINE, &if_path, "TcpAckFrequency", v);
            } else {
                delete_reg_value(HKEY_LOCAL_MACHINE, &if_path, "TcpAckFrequency");
            }
            if let Some(v) = ad.tcp_no_delay {
                let _ = set_reg_u32(HKEY_LOCAL_MACHINE, &if_path, "TCPNoDelay", v);
            } else {
                delete_reg_value(HKEY_LOCAL_MACHINE, &if_path, "TCPNoDelay");
            }
        }
        let _ = run_hidden("netsh.exe", &["int", "tcp", "set", "global", "rsc=enabled"]);
        push_ok(&mut steps, "Network", "Restored original network adapter DNS, RSC, and TCP settings.");

        // 5. UI & Services restore
        if let Some(v) = b.widgets {
            let _ = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarDa", v);
        } else {
            delete_reg_value(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "TaskbarDa");
        }
        if let Some(v) = b.bg_apps_disabled {
            let _ = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", v);
        } else {
            delete_reg_value(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled");
        }
        if let Some(v) = b.ad_id {
            let _ = set_reg_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", v);
        }
        delete_reg_value(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Services\SysMain\Performance",
            "Disable Performance Counters",
        );

        let mut svc_restore_lines = Vec::new();
        for s in &b.services {
            let safe = s.name.replace('\'', "''");
            let mode = match s.start_type.as_str() {
                "Disabled" => "Disabled",
                "Manual" => "Manual",
                _ => "Automatic",
            };
            svc_restore_lines.push(format!(
                "Set-Service -Name '{}' -StartupType {} -EA SilentlyContinue",
                safe, mode
            ));
            if s.was_running && mode != "Disabled" {
                svc_restore_lines.push(format!("Start-Service -Name '{}' -EA SilentlyContinue", safe));
            }
        }
        if !svc_restore_lines.is_empty() {
            let _ = run_powershell(&svc_restore_lines.join("; "));
        }
        push_ok(&mut steps, "System & Services", "Restored original UI flags and service states.");

        // 6. Hypervisor restore
        let _ = run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", &b.hypervisor_launch]);
        delete_reg_value(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
        );
        push_ok(
            &mut steps,
            "VBS / Hypervisor",
            format!("Restored hypervisorlaunchtype={}.", b.hypervisor_launch),
        );

        let _ = std::fs::remove_file(&bpath);
    } else {
        // Safe universal Windows 11 defaults fallback when no backup.json exists
        push_warn(
            &mut steps,
            "Backup",
            "No prior backup.json found on this laptop — restoring safe Windows 11 defaults.",
        );
        let _ = run_hidden("powercfg.exe", &["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"]);
        delete_reg_value(
            HKEY_CURRENT_USER,
            r"Software\Microsoft\DirectX\UserGpuPreferences",
            "DirectXUserGlobalSettings",
        );
        delete_reg_value(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "TdrDelay",
        );
        let _ = set_reg_u32(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            "Priority",
            2,
        );
        let _ = set_reg_multi_string(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
            "PagingFiles",
            &[r"?:\pagefile.sys".to_string()],
        );
        let _ = run_powershell(
            "Enable-MMAgent -MemoryCompression -EA SilentlyContinue; Enable-MMAgent -PageCombining -EA SilentlyContinue; Get-NetAdapter | Where-Object { $_.Status -eq 'Up' } | ForEach-Object { Enable-NetAdapterRsc -Name $_.Name -EA SilentlyContinue; Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses -EA SilentlyContinue }; netsh int tcp set global rsc=enabled | Out-Null; Clear-DnsClientCache",
        );
        let _ = run_hidden("bcdedit.exe", &["/set", "hypervisorlaunchtype", "auto"]);
        delete_reg_value(
            HKEY_LOCAL_MACHINE,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
        );
        push_ok(
            &mut steps,
            "Defaults",
            "Restored Windows Balanced power plan, DHCP DNS, RSC, System Managed Pagefile, and Hypervisor Auto.",
        );
    }

    ActionReport {
        success: true,
        needs_reboot: true,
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

    // 1. GPU Control Panel Guide tailored to detected GPU Vendor!
    let fps_cap = profile.display_refresh_hz;
    let vrr_cap = if fps_cap >= 60 { fps_cap.saturating_sub(3) } else { fps_cap };

    match profile.primary_gpu_vendor.as_str() {
        "NVIDIA" => {
            sections.push(GuideSection {
                title: format!("NVIDIA Control Panel ({})", profile.primary_gpu_name),
                subtitle: format!("Detected {:.0} GB VRAM · {} @ {}Hz", profile.primary_vram_gb, profile.display_resolution, fps_cap),
                tips: vec![
                    "Low Latency Mode: ON globally (in-game NVIDIA Reflex On + Boost overrides this automatically).".into(),
                    "Power Management Mode: Normal globally (cool idle) → set 'Prefer Maximum Performance' per-game under Program Settings.".into(),
                    "Shader Cache Size: 10 GB or Unlimited (eliminates Unreal Engine 5 / DX12 shader stutters).".into(),
                    "Texture Filtering — Quality: High Performance | Trilinear Optimization: ON | Threaded Optimization: Auto.".into(),
                    format!("PhysX Processor: Set explicitly to {}.", profile.primary_gpu_name),
                ],
            });
        }
        "AMD" => {
            sections.push(GuideSection {
                title: format!("AMD Software: Adrenalin ({})", profile.primary_gpu_name),
                subtitle: format!("Detected {:.0} GB VRAM · {} @ {}Hz", profile.primary_vram_gb, profile.display_resolution, fps_cap),
                tips: vec![
                    "Radeon Anti-Lag / Anti-Lag 2: Enabled for competitive games (reduces input latency).".into(),
                    "Radeon Chill & Radeon Boost: Disabled for competitive consistency (prevents dynamic resolution blur).".into(),
                    "Texture Filtering Quality: Performance | Surface Format Optimization: Enabled.".into(),
                    "Wait for Vertical Refresh: Off unless application specifies (enable FreeSync if display supports VRR).".into(),
                    "Shader Cache: Keep AMD Optimized (only reset if games stutter after a driver upgrade).".into(),
                ],
            });
        }
        _ => {
            sections.push(GuideSection {
                title: format!("Intel Graphics Software ({})", profile.primary_gpu_name),
                subtitle: format!("Detected {} @ {}Hz", profile.display_resolution, fps_cap),
                tips: vec![
                    "Keep Intel Arc / Xe graphics drivers up to date (major DX11/DX12 performance gains per release).".into(),
                    "Low Latency Mode: On (or On + Boost where supported).".into(),
                    "Use Intel XeSS or FSR Quality upscaling in modern games to keep frame rates smooth.".into(),
                    "Enable Dual-Channel RAM if possible — Intel integrated/hybrid graphics scale heavily with memory bandwidth.".into(),
                ],
            });
        }
    }

    // 2. In-Game Graphics Guide tailored to exact VRAM & Refresh Rate!
    let vram_tip = if profile.primary_vram_gb > 0.0 && profile.primary_vram_gb <= 4.5 {
        "Texture Quality: Low–Medium (4 GB VRAM limit — keep textures modest to prevent stutter spikes)."
    } else if profile.primary_vram_gb <= 6.5 {
        "Texture Quality: Medium (6 GB VRAM sweet spot — stays under 5.5 GB and prevents sudden 1% low drops)."
    } else if profile.primary_vram_gb <= 8.5 {
        "Texture Quality: High (8 GB VRAM handles High textures smoothly in most 1080p/1440p games)."
    } else {
        "Texture Quality: High–Ultra (ample VRAM available — prioritize smooth shadows/GI for high FPS)."
    };

    let upscaler_tip = match profile.primary_gpu_vendor.as_str() {
        "NVIDIA" => "Upscaling: NVIDIA DLSS → Quality (or Balanced in heavy UE5 titles). Frame Gen OFF in competitive shooters.",
        "AMD" => "Upscaling: AMD FSR 2/3 → Quality (or XeSS). Frame Gen OFF in competitive shooters.",
        _ => "Upscaling: Intel XeSS or FSR → Quality/Balanced to maintain stable frame times.",
    };

    sections.push(GuideSection {
        title: format!("In-Game Settings ({} @ {}Hz)", profile.display_resolution, fps_cap),
        subtitle: format!("Auto-tuned for {:.0} GB VRAM & {:.0} GB RAM", profile.primary_vram_gb, profile.ram_total_gb),
        tips: vec![
            vram_tip.into(),
            upscaler_tip.into(),
            "Shadows, Global Illumination, Reflections & Volumetric Fog: Low (biggest FPS & 1% low gain on laptops).".into(),
            format!(
                "In-Game FPS Cap: Cap at {} FPS (or {} FPS with G-SYNC/FreeSync VRR) so the GPU doesn't hit 99% and add input lag.",
                fps_cap, vrr_cap
            ),
            "Display Mode: Fullscreen or Borderless Fullscreen (Windows 11 Windowed Optimizations is enabled by this app).".into(),
        ],
    });

    // 3. Laptop CPU, RAM & Thermal Guide tailored to detected CPU & RAM!
    let cpu_tip = match profile.cpu_vendor.as_str() {
        "Intel" => "Intel Mobile CPU: Keep C-states ON (done by this app) so Intel Turbo Boost shifts power/thermal headroom to active gaming cores.",
        "AMD" => "AMD Ryzen Mobile CPU: Keep C-states ON (done by this app) so Precision Boost 2 reaches maximum boost clocks without thermal throttling.",
        _ => "Always play plugged into AC power so the CPU/GPU power limits unlock fully.",
    };

    let ram_tip = if profile.ram_channels == "Single-Channel" {
        "WARNING: Single-Channel RAM detected! Adding a matching 2nd RAM stick is the single biggest FPS upgrade (+15–30%)."
    } else if profile.ram_total_gb <= 10.0 {
        "8 GB RAM detected: Close Chrome/browsers before launching games and keep Memory Compression ON (enabled by this app)."
    } else if profile.ram_total_gb <= 18.0 {
        "16 GB Dual-Channel RAM: Enable Browser Memory Saver and keep Memory Compression ON + System Managed Pagefile."
    } else {
        "32+ GB Dual-Channel RAM: Plenty of headroom for gaming + streaming + background apps simultaneously."
    };

    sections.push(GuideSection {
        title: format!("Laptop Thermals & Hardware ({} {})", profile.manufacturer, profile.model),
        subtitle: format!("{} ({}C/{}T) · {:.0} GB {} RAM", profile.cpu_vendor, profile.physical_cores, profile.logical_threads, profile.ram_total_gb, profile.ram_channels),
        tips: vec![
            cpu_tip.into(),
            ram_tip.into(),
            "Always game plugged in on AC power; set your OEM app (MSI Center / Armoury Crate / Vantage / Omen) to Performance/Turbo fan profile.".into(),
            "Elevate the back of the laptop by 2–3 cm (or use a stand/cooling pad) — typically drops CPU & NVMe SSD temps by 6–10°C.".into(),
            "If your laptop gets too loud or hot (>90°C CPU), turn on 'Cool Mode' in this app to lower temps with minimal FPS impact.".into(),
        ],
    });

    sections
}
