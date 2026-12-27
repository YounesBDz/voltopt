// VoltOpt v3.0 — Gaming Center, Game Library Detection, Real Benchmarks & Extended Telemetry
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

use crate::system::{reg_get_u32, run_hidden};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;
use sysinfo::{Components, Disks, Networks, System};
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedGame {
    pub id: String,
    pub name: String,
    pub launcher: String, // "Steam" | "Epic Games" | "Custom"
    pub install_dir: String,
    pub profile: String, // "Balanced" | "Competitive" | "Quality"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamingSessionState {
    pub active: bool,
    pub profile: String,
    pub game_name: Option<String>,
    pub started_at: Option<String>,
    pub prev_game_mode: Option<u32>,
    pub changes_summary: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRun {
    pub id: String,
    pub label: String,
    pub timestamp: String,
    pub cpu_score: u32,
    pub cpu_ms: f64,
    pub mem_mb_per_sec: f64,
    pub disk_write_mb_s: f64,
    pub disk_read_mb_s: f64,
    pub ram_used_pct: u32,
    pub is_baseline: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtendedMetrics {
    pub uptime_fmt: String,
    pub os_version: String,
    pub net_rx_kbs: f64,
    pub net_tx_kbs: f64,
    pub component_temp_c: Option<f32>,
    pub component_temp_label: String,
    pub drives: Vec<DriveMetric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveMetric {
    pub mount: String,
    pub total_gb: f64,
    pub free_gb: f64,
    pub used_pct: u32,
}

pub fn voltopt_data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("VoltOpt");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    if days > 0 {
        format!("{days}d {hours}h {mins}m")
    } else {
        format!("{hours}h {mins}m")
    }
}

pub fn collect_extended_metrics(networks: &mut Networks, elapsed_secs: f64) -> ExtendedMetrics {
    networks.refresh(true);
    let mut rx = 0u64;
    let mut tx = 0u64;
    for data in networks.values() {
        rx = rx.saturating_add(data.received());
        tx = tx.saturating_add(data.transmitted());
    }
    let dt = elapsed_secs.max(0.2);
    let net_rx_kbs = (rx as f64 / 1024.0) / dt;
    let net_tx_kbs = (tx as f64 / 1024.0) / dt;

    let mut temp_c: Option<f32> = None;
    let mut temp_label = "Not exposed by ACPI/sensor".to_string();
    if let Ok(comps) = Components::new_with_refreshed_list() {
        for c in &comps {
            if let Some(t) = c.temperature() {
                if (10.0..=125.0).contains(&t) && temp_c.map(|cur| t > cur).unwrap_or(true) {
                    temp_c = Some(t);
                    temp_label = c.label().to_string();
                }
            }
        }
    }

    let mut drives = Vec::new();
    if let Ok(disks) = Disks::new_with_refreshed_list() {
        for d in &disks {
            let total = d.total_space();
            let free = d.available_space();
            let used_pct = if total == 0 {
                0
            } else {
                (((total.saturating_sub(free)) as f64 / total as f64) * 100.0).round() as u32
            };
            drives.push(DriveMetric {
                mount: d.mount_point().to_string_lossy().to_string(),
                total_gb: (total as f64 / 1_073_741_824.0 * 10.0).round() / 10.0,
                free_gb: (free as f64 / 1_073_741_824.0 * 10.0).round() / 10.0,
                used_pct,
            });
        }
    }
    drives.sort_by(|a, b| a.mount.cmp(&b.mount));

    ExtendedMetrics {
        uptime_fmt: format_uptime(System::uptime().unwrap_or(0)),
        os_version: System::long_os_version().unwrap_or_else(|_| "Windows 10/11".into()),
        net_rx_kbs,
        net_tx_kbs,
        component_temp_c: temp_c,
        component_temp_label: temp_label,
        drives,
    }
}

fn parse_vdf_kv(content: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&needle) {
            let rest = rest.trim();
            if let Some(stripped) = rest.strip_prefix('"') {
                if let Some(end) = stripped.find('"') {
                    return Some(stripped[..end].replace("\\\\", "\\"));
                }
            }
        }
    }
    None
}

fn steam_library_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let default_steam = PathBuf::from(r"C:\Program Files (x86)\Steam");
    let vdf_path = default_steam.join("steamapps").join("libraryfolders.vdf");
    if default_steam.join("steamapps").is_dir() {
        dirs.push(default_steam.join("steamapps"));
    }
    if let Ok(content) = fs::read_to_string(&vdf_path) {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("\"path\"") {
                let rest = rest.trim();
                if let Some(stripped) = rest.strip_prefix('"') {
                    if let Some(end) = stripped.find('"') {
                        let lib =
                            PathBuf::from(stripped[..end].replace("\\\\", "\\")).join("steamapps");
                        if lib.is_dir() && !dirs.iter().any(|d| d == &lib) {
                            dirs.push(lib);
                        }
                    }
                }
            }
        }
    }
    dirs
}

fn load_saved_game_profiles() -> std::collections::HashMap<String, String> {
    let p = voltopt_data_dir().join("game_profiles.json");
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn validate_gaming_profile(profile: &str) -> Result<&'static str, String> {
    match profile.trim() {
        "Balanced" => Ok("Balanced"),
        "Competitive" => Ok("Competitive"),
        "Quality" => Ok("Quality"),
        other => Err(format!(
            "Invalid gaming profile '{other}'. Expected Balanced, Competitive, or Quality."
        )),
    }
}

pub fn save_game_profile(game_id: &str, profile: &str) -> Result<(), String> {
    let trimmed_id = game_id.trim();
    if trimmed_id.is_empty() {
        return Err("Game ID cannot be empty.".into());
    }
    let valid_profile = validate_gaming_profile(profile)?;
    let mut map = load_saved_game_profiles();
    map.insert(trimmed_id.to_string(), valid_profile.to_string());
    let p = voltopt_data_dir().join("game_profiles.json");
    let json = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    fs::write(p, json).map_err(|e| format!("Failed to save game profile: {e}"))
}

pub fn detect_installed_games() -> Vec<DetectedGame> {
    let profiles = load_saved_game_profiles();
    let mut games = Vec::new();

    // 1. Steam manifests
    for lib in steam_library_dirs() {
        if let Ok(rd) = fs::read_dir(&lib) {
            for entry in rd.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if fname.starts_with("appmanifest_") && fname.ends_with(".acf") {
                    if let Ok(text) = fs::read_to_string(entry.path()) {
                        let name = parse_vdf_kv(&text, "name").unwrap_or_default();
                        let appid = parse_vdf_kv(&text, "appid").unwrap_or_default();
                        let installdir = parse_vdf_kv(&text, "installdir").unwrap_or_default();
                        if !name.is_empty() && !name.contains("Steamworks Common Redistributables")
                        {
                            let id = format!("steam:{appid}");
                            let prof = profiles
                                .get(&id)
                                .cloned()
                                .unwrap_or_else(|| "Balanced".into());
                            games.push(DetectedGame {
                                id,
                                name,
                                launcher: "Steam".into(),
                                install_dir: lib
                                    .join("common")
                                    .join(installdir)
                                    .to_string_lossy()
                                    .to_string(),
                                profile: prof,
                            });
                        }
                    }
                }
            }
        }
    }

    // 2. Epic Games manifests
    if let Some(pd) = std::env::var_os("ProgramData").map(PathBuf::from) {
        let manifests = pd
            .join("Epic")
            .join("EpicGamesLauncher")
            .join("Data")
            .join("Manifests");
        if let Ok(rd) = fs::read_dir(&manifests) {
            for entry in rd.flatten() {
                if entry.path().extension().and_then(|e| e.to_str()) == Some("item") {
                    if let Ok(text) = fs::read_to_string(entry.path()) {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
                            let name = v["DisplayName"].as_str().unwrap_or("").to_string();
                            let app = v["AppName"].as_str().unwrap_or("").to_string();
                            let loc = v["InstallLocation"].as_str().unwrap_or("").to_string();
                            if !name.is_empty() {
                                let id = format!("epic:{app}");
                                let prof = profiles
                                    .get(&id)
                                    .cloned()
                                    .unwrap_or_else(|| "Balanced".into());
                                games.push(DetectedGame {
                                    id,
                                    name,
                                    launcher: "Epic Games".into(),
                                    install_dir: loc,
                                    profile: prof,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    games.sort_by_key(|g| g.name.to_ascii_lowercase());
    games
}

fn session_file() -> PathBuf {
    voltopt_data_dir().join("gaming_session.json")
}

pub fn get_gaming_session() -> GamingSessionState {
    fs::read_to_string(session_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(GamingSessionState {
            active: false,
            profile: "Balanced".into(),
            game_name: None,
            started_at: None,
            prev_game_mode: None,
            changes_summary: Vec::new(),
        })
}

pub fn activate_gaming_mode(
    profile: &str,
    game_name: Option<String>,
) -> Result<GamingSessionState, String> {
    let valid_profile = validate_gaming_profile(profile)?;
    let prev_gm = reg_get_u32(
        HKEY_CURRENT_USER,
        r"Software\Microsoft\GameBar",
        "AutoGameModeEnabled",
    );
    let mut changes = Vec::new();
    let mut errors = Vec::new();

    match RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\GameBar")
        .and_then(|(key, _)| key.set_value("AutoGameModeEnabled", &1u32))
    {
        Ok(()) => changes.push("Enabled Windows Game Mode (AutoGameModeEnabled = 1)".into()),
        Err(e) => errors.push(format!("Game Mode registry write failed: {e}")),
    }

    // Profile-aware AC EPP tuning (safe, reversible via backup/end-session)
    let epp_val = match valid_profile {
        "Competitive" => "0",
        "Quality" => "15",
        _ => "10",
    };
    match run_hidden(
        "powercfg.exe",
        &[
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "54533251-82be-4824-96c1-47b60b740d00",
            "36687f9e-e3a5-4dbf-b1dc-15eb381c6863",
            epp_val,
        ],
    )
    .and_then(|_| run_hidden("powercfg.exe", &["/setactive", "SCHEME_CURRENT"]))
    {
        Ok(_) => changes.push(format!(
            "Applied {valid_profile} profile AC Energy Performance Preference (EPP = {epp_val})"
        )),
        Err(e) => errors.push(format!("AC EPP powercfg update failed: {e}")),
    }

    if changes.is_empty() {
        return Err(errors.join("; "));
    }
    for err in errors {
        changes.push(format!("Warning: {err}"));
    }

    let session = GamingSessionState {
        active: true,
        profile: valid_profile.into(),
        game_name,
        started_at: Some(Local::now().format("%H:%M:%S").to_string()),
        prev_game_mode: prev_gm,
        changes_summary: changes,
    };
    let json = serde_json::to_string_pretty(&session).map_err(|e| e.to_string())?;
    fs::write(session_file(), json).map_err(|e| format!("Failed to save gaming session: {e}"))?;
    Ok(session)
}

pub fn deactivate_gaming_mode() -> Result<GamingSessionState, String> {
    let prev = get_gaming_session();
    let mut summary = Vec::new();
    let mut errors = Vec::new();

    if let Some(gm) = prev.prev_game_mode {
        match RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(r"Software\Microsoft\GameBar")
            .and_then(|(key, _)| key.set_value("AutoGameModeEnabled", &gm))
        {
            Ok(()) => summary.push(format!("Restored Windows Game Mode (AutoGameModeEnabled = {gm}).")),
            Err(e) => errors.push(format!("Failed to restore Game Mode: {e}")),
        }
    }
    // Restore balanced AC EPP (33) cleanly when exiting temporary gaming mode
    match run_hidden(
        "powercfg.exe",
        &[
            "/setacvalueindex",
            "SCHEME_CURRENT",
            "54533251-82be-4824-96c1-47b60b740d00",
            "36687f9e-e3a5-4dbf-b1dc-15eb381c6863",
            "33",
        ],
    )
    .and_then(|_| run_hidden("powercfg.exe", &["/setactive", "SCHEME_CURRENT"]))
    {
        Ok(_) => summary.push("Restored balanced AC power responsiveness (EPP = 33).".into()),
        Err(e) => errors.push(format!("Failed to restore AC EPP: {e}")),
    }

    if !errors.is_empty() {
        return Err(errors.join("; "));
    }

    let cleared = GamingSessionState {
        active: false,
        profile: prev.profile,
        game_name: None,
        started_at: None,
        prev_game_mode: None,
        changes_summary: summary,
    };
    let _ = fs::remove_file(session_file());
    Ok(cleared)
}

fn benchmarks_file() -> PathBuf {
    voltopt_data_dir().join("benchmarks.json")
}

pub fn load_benchmark_history() -> Vec<BenchmarkRun> {
    fs::read_to_string(benchmarks_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn run_system_benchmark(
    sys: &mut System,
    label: &str,
    is_baseline: bool,
) -> Result<BenchmarkRun, String> {
    run_system_benchmark_with_history_path(sys, label, is_baseline, &benchmarks_file())
}

pub fn run_system_benchmark_with_history_path(
    sys: &mut System,
    label: &str,
    is_baseline: bool,
    history_path: &Path,
) -> Result<BenchmarkRun, String> {
    // 1. Real CPU compute benchmark (deterministic integer + float math loop)
    let t_cpu = Instant::now();
    let mut acc: u64 = 1;
    for i in 1u64..=12_000_000 {
        acc = acc.wrapping_mul(6364136223846793005).wrapping_add(i);
    }
    std::hint::black_box(acc);
    let cpu_ms = (t_cpu.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;
    let cpu_score = (100_000.0 / cpu_ms.max(1.0)).round() as u32;

    // 2. Real Memory bandwidth benchmark (copy 64 MiB buffer 4 times = 256 MiB)
    let buf_size = 64 * 1024 * 1024usize;
    let src = vec![0x5Au8; buf_size];
    let mut dst = vec![0u8; buf_size];
    let t_mem = Instant::now();
    for _ in 0..4 {
        dst.copy_from_slice(&src);
        std::hint::black_box(&dst);
    }
    let mem_secs = t_mem.elapsed().as_secs_f64().max(0.0001);
    let mem_mb_per_sec = ((256.0 / mem_secs) * 10.0).round() / 10.0;

    // 3. Real Disk sequential write/read benchmark (32 MiB temp file, removed immediately)
    let tmp_path = std::env::temp_dir().join(format!("voltopt_bench_{}.tmp", std::process::id()));
    let io_buf = vec![0xA5u8; 32 * 1024 * 1024];
    let t_write = Instant::now();
    {
        let mut f = fs::File::create(&tmp_path).map_err(|e| format!("Bench write failed: {e}"))?;
        f.write_all(&io_buf)
            .map_err(|e| format!("Bench write failed: {e}"))?;
        let _ = f.sync_all();
    }
    let write_s = t_write.elapsed().as_secs_f64().max(0.0001);
    let disk_write_mb_s = ((32.0 / write_s) * 10.0).round() / 10.0;

    let t_read = Instant::now();
    {
        let mut f = fs::File::open(&tmp_path).map_err(|e| format!("Bench read failed: {e}"))?;
        let mut read_buf = Vec::with_capacity(io_buf.len());
        f.read_to_end(&mut read_buf)
            .map_err(|e| format!("Bench read failed: {e}"))?;
        std::hint::black_box(read_buf.len());
    }
    let read_s = t_read.elapsed().as_secs_f64().max(0.0001);
    let disk_read_mb_s = ((32.0 / read_s) * 10.0).round() / 10.0;
    let _ = fs::remove_file(Path::new(&tmp_path));

    sys.refresh_memory();
    let ram_used_pct = if sys.total_memory() == 0 {
        0
    } else {
        ((sys.used_memory() as f64 / sys.total_memory() as f64) * 100.0).round() as u32
    };

    let run = BenchmarkRun {
        id: format!("b{}", Local::now().timestamp_millis()),
        label: if label.trim().is_empty() {
            if is_baseline {
                "Baseline Run".into()
            } else {
                "Post-Optimization Run".into()
            }
        } else {
            label.trim().to_string()
        },
        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        cpu_score,
        cpu_ms,
        mem_mb_per_sec,
        disk_write_mb_s,
        disk_read_mb_s,
        ram_used_pct,
        is_baseline,
    };

    let mut history: Vec<BenchmarkRun> = fs::read_to_string(history_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    history.insert(0, run.clone());
    history.truncate(25);
    if let Ok(json) = serde_json::to_string_pretty(&history) {
        let _ = fs::write(history_path, json);
    }

    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uptime_formats_cleanly() {
        assert_eq!(format_uptime(3665), "1h 1m");
        assert_eq!(format_uptime(90_060), "1d 1h 1m");
    }

    #[test]
    fn parses_steam_vdf_kv() {
        let sample = "\"name\"\t\t\"Marvel Rivals\"\n\"appid\"\t\t\"2767030\"";
        assert_eq!(
            parse_vdf_kv(sample, "name").as_deref(),
            Some("Marvel Rivals")
        );
        assert_eq!(parse_vdf_kv(sample, "appid").as_deref(), Some("2767030"));
    }

    #[test]
    fn validates_gaming_profiles_and_rejects_bad_inputs() {
        assert_eq!(validate_gaming_profile("Balanced").unwrap(), "Balanced");
        assert_eq!(
            validate_gaming_profile(" Competitive ").unwrap(),
            "Competitive"
        );
        assert_eq!(validate_gaming_profile("Quality").unwrap(), "Quality");
        assert!(validate_gaming_profile("TurboMax").is_err());
        assert!(save_game_profile("", "Balanced").is_err());
        assert!(save_game_profile("steam:123", "InvalidProfile").is_err());
    }

    #[test]
    fn real_system_benchmark_produces_positive_metrics() {
        let mut sys = System::new().unwrap();
        let hist = std::env::temp_dir().join(format!(
            "voltopt_bench_hist_{}.json",
            std::process::id()
        ));
        let run =
            run_system_benchmark_with_history_path(&mut sys, "Unit Test Run", true, &hist).unwrap();
        assert_eq!(run.label, "Unit Test Run");
        assert!(run.is_baseline);
        assert!(run.cpu_score > 0);
        assert!(run.mem_mb_per_sec > 0.0);
        assert!(run.disk_write_mb_s > 0.0);
        assert!(run.disk_read_mb_s > 0.0);
        assert!(hist.exists());
        let _ = fs::remove_file(&hist);
    }
}
