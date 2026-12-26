// VoltOpt v3.0 — Premium Universal Offline Windows PC & Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod gaming_bench;
mod optimizer;
mod suite;
mod system;

use chrono::Local;
use gaming_bench::{
    activate_gaming_mode, collect_extended_metrics, deactivate_gaming_mode, detect_installed_games,
    get_gaming_session, load_benchmark_history, run_system_benchmark, save_game_profile,
    BenchmarkRun, DetectedGame, ExtendedMetrics, GamingSessionState,
};
use optimizer::{
    apply_gaming_optimizations, build_dynamic_gaming_guide, compute_undo_diff, export_backup_copy,
    read_backup_info, save_backup_snapshot, toggle_single_setting, undo_gaming_optimizations,
    ActionReport, ApplyOptions, BackupInfo, GuideSection, UndoDiffReport,
};
use std::sync::Mutex;
use std::time::Instant;
use suite::{
    analyze_folder, clean_junk_categories, close_user_process, create_win_restore_point,
    get_memory_overview, get_processes_list, get_security_overview, get_signed_drivers,
    launch_win_tool, list_startup_items, list_win_restore_points, run_defender_cmd,
    scan_junk_files, toggle_startup_item, CleanResult, CleanScanReport, DiskReport, DriverItem,
    MemoryOverview, ProcessItem, RestorePointItem, SecurityOverview, StartupItem,
};
use sysinfo::{Networks, ProcessesToUpdate, System};
use system::{
    collect_live_telemetry, collect_tweak_statuses, detect_laptop_profile, execute_deep_audit,
    is_elevated, run_ping_diagnostics, run_powershell, DeepAuditReport, LaptopProfile,
    LiveTelemetry, PingResult, TweakStatusSnapshot,
};
use tauri::State;
use tauri_plugin_opener::OpenerExt;

struct AppState {
    sys: Mutex<System>,
    networks: Mutex<Networks>,
    last_net_tick: Mutex<Instant>,
    last_process_refresh: Mutex<Instant>,
    profile: Mutex<LaptopProfile>,
    is_admin: bool,
}

#[tauri::command]
fn get_laptop_profile(state: State<'_, AppState>) -> LaptopProfile {
    let mut guard = state.profile.lock().unwrap_or_else(|e| e.into_inner());
    guard.has_backup = system::backup_file_path().exists();
    guard.clone()
}

#[tauri::command]
fn get_live_telemetry(state: State<'_, AppState>) -> LiveTelemetry {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    let mut process_tick = state
        .last_process_refresh
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if process_tick.elapsed() >= std::time::Duration::from_secs(15) {
        sys.refresh_processes(ProcessesToUpdate::All, false);
        *process_tick = Instant::now();
    }
    collect_live_telemetry(&mut sys, state.is_admin, &profile)
}

#[tauri::command]
fn get_extended_metrics(state: State<'_, AppState>) -> ExtendedMetrics {
    let mut nets = state.networks.lock().unwrap_or_else(|e| e.into_inner());
    let mut tick = state
        .last_net_tick
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let elapsed = tick.elapsed().as_secs_f64();
    *tick = Instant::now();
    collect_extended_metrics(&mut nets, elapsed)
}

#[tauri::command]
fn get_tweak_statuses() -> TweakStatusSnapshot {
    collect_tweak_statuses()
}

#[tauri::command]
fn get_gaming_guide(state: State<'_, AppState>) -> Vec<GuideSection> {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    build_dynamic_gaming_guide(&profile)
}

#[tauri::command]
fn get_backup_info() -> BackupInfo {
    read_backup_info()
}

#[tauri::command]
fn create_backup_now(state: State<'_, AppState>) -> Result<BackupInfo, String> {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    save_backup_snapshot(&profile, true)
}

#[tauri::command]
fn export_backup_file() -> Result<String, String> {
    export_backup_copy()
}

#[tauri::command]
fn toggle_setting(id: String, enable: bool, state: State<'_, AppState>) -> ActionReport {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    toggle_single_setting(&id, enable, state.is_admin, &profile)
}

#[tauri::command]
fn run_ping_test() -> Vec<PingResult> {
    run_ping_diagnostics()
}

#[tauri::command]
fn run_deep_audit(state: State<'_, AppState>) -> DeepAuditReport {
    let fresh = detect_laptop_profile();
    {
        let mut guard = state.profile.lock().unwrap_or_else(|e| e.into_inner());
        *guard = fresh.clone();
    }
    execute_deep_audit(state.is_admin, &fresh)
}

#[tauri::command]
fn apply_optimizations(options: ApplyOptions, state: State<'_, AppState>) -> ActionReport {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    apply_gaming_optimizations(&options, state.is_admin, &profile)
}

#[tauri::command]
fn get_undo_diff(state: State<'_, AppState>) -> UndoDiffReport {
    let profile = state
        .profile
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    compute_undo_diff(&profile)
}

#[tauri::command]
fn undo_optimizations(
    selected_keys: Option<Vec<String>>,
    state: State<'_, AppState>,
) -> ActionReport {
    undo_gaming_optimizations(state.is_admin, selected_keys)
}

// --- New v3.0 Commands ---
#[tauri::command]
fn get_detected_games() -> Vec<DetectedGame> {
    detect_installed_games()
}

#[tauri::command]
fn set_game_profile(game_id: String, profile: String) -> Result<(), String> {
    save_game_profile(&game_id, &profile)
}

#[tauri::command]
fn get_gaming_mode_state() -> GamingSessionState {
    get_gaming_session()
}

#[tauri::command]
fn start_gaming_mode(
    profile: String,
    game_name: Option<String>,
) -> Result<GamingSessionState, String> {
    activate_gaming_mode(&profile, game_name)
}

#[tauri::command]
fn stop_gaming_mode() -> Result<GamingSessionState, String> {
    deactivate_gaming_mode()
}

#[tauri::command]
fn get_benchmark_history() -> Vec<BenchmarkRun> {
    load_benchmark_history()
}

#[tauri::command]
fn run_benchmark(
    label: String,
    is_baseline: bool,
    state: State<'_, AppState>,
) -> Result<BenchmarkRun, String> {
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    run_system_benchmark(&mut sys, &label, is_baseline)
}

#[tauri::command]
fn get_ram_overview(state: State<'_, AppState>) -> MemoryOverview {
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    get_memory_overview(&mut sys)
}

#[tauri::command]
fn get_all_processes(state: State<'_, AppState>) -> Vec<ProcessItem> {
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    // Refresh process inventory only when Process Manager is opened.
    sys.refresh_processes(ProcessesToUpdate::All, false);
    let mut process_tick = state
        .last_process_refresh
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    *process_tick = Instant::now();
    get_processes_list(&mut sys)
}

#[tauri::command]
fn close_process(pid: u32, state: State<'_, AppState>) -> Result<String, String> {
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    close_user_process(&mut sys, pid)
}

#[tauri::command]
fn scan_cleaner_junk() -> CleanScanReport {
    scan_junk_files()
}

#[tauri::command]
fn clean_cleaner_junk(categories: Vec<String>) -> CleanResult {
    clean_junk_categories(categories)
}

#[tauri::command]
fn scan_storage_folder(path: String) -> Result<DiskReport, String> {
    analyze_folder(&path)
}

#[tauri::command]
fn get_startup_apps() -> Vec<StartupItem> {
    list_startup_items()
}

#[tauri::command]
fn toggle_startup_app(id: String, enable: bool) -> Result<String, String> {
    toggle_startup_item(&id, enable)
}

#[tauri::command]
fn get_driver_inventory() -> Vec<DriverItem> {
    get_signed_drivers()
}

#[tauri::command]
fn get_security_center() -> SecurityOverview {
    get_security_overview()
}

#[tauri::command]
fn run_security_defender(action: String) -> Result<String, String> {
    run_defender_cmd(&action)
}

#[tauri::command]
fn get_system_restore_points() -> Vec<RestorePointItem> {
    list_win_restore_points()
}

#[tauri::command]
fn create_system_restore_point(desc: String, state: State<'_, AppState>) -> Result<String, String> {
    create_win_restore_point(&desc, state.is_admin)
}

#[tauri::command]
fn open_win_tool(tool: String) -> Result<String, String> {
    launch_win_tool(&tool)
}

#[tauri::command]
fn save_audit_report(report_text: String) -> Result<String, String> {
    let mut dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(std::env::temp_dir);
    if !dir.exists() {
        dir = std::env::temp_dir();
    }
    let filename = format!(
        "VoltOpt-Report_{}.txt",
        Local::now().format("%Y-%m-%d_%H-%M-%S")
    );
    let path = dir.join(filename);
    std::fs::write(&path, &report_text).map_err(|e| format!("Failed to save report: {e}"))?;
    Ok(path.to_string_lossy().to_string())
}

fn validate_github_url(url: &str) -> Result<&str, String> {
    let trimmed = url.trim();
    let allowed = trimmed == "https://github.com/YounesBDz"
        || trimmed.starts_with("https://github.com/YounesBDz/");
    let safe_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.' | ':'));
    if !allowed || !safe_chars {
        return Err("Only official https://github.com/YounesBDz/* URLs can be opened.".into());
    }
    Ok(trimmed)
}

#[tauri::command]
fn open_external_url(url: String, app: tauri::AppHandle) -> Result<(), String> {
    let safe = validate_github_url(&url)?;
    app.opener()
        .open_url(safe, None::<&str>)
        .map_err(|e| format!("Failed to open URL: {e}"))?;
    Ok(())
}

#[tauri::command]
fn relaunch_as_admin(app: tauri::AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate executable: {e}"))?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let cmd = format!("Start-Process -FilePath '{exe_str}' -Verb RunAs");
    run_powershell(&cmd)?;
    app.exit(0);
    Ok(())
}

fn main() {
    let mut sys = System::new_all().expect("failed to initialize system monitor");
    sys.refresh_all();
    let networks =
        Networks::new_with_refreshed_list().expect("failed to initialize network monitor");
    let admin = is_elevated();
    let profile = detect_laptop_profile();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            sys: Mutex::new(sys),
            networks: Mutex::new(networks),
            last_net_tick: Mutex::new(Instant::now()),
            last_process_refresh: Mutex::new(Instant::now()),
            profile: Mutex::new(profile),
            is_admin: admin,
        })
        .invoke_handler(tauri::generate_handler![
            get_laptop_profile,
            get_live_telemetry,
            get_extended_metrics,
            get_tweak_statuses,
            get_gaming_guide,
            get_backup_info,
            create_backup_now,
            export_backup_file,
            toggle_setting,
            run_ping_test,
            run_deep_audit,
            apply_optimizations,
            get_undo_diff,
            undo_optimizations,
            get_detected_games,
            set_game_profile,
            get_gaming_mode_state,
            start_gaming_mode,
            stop_gaming_mode,
            get_benchmark_history,
            run_benchmark,
            get_ram_overview,
            get_all_processes,
            close_process,
            scan_cleaner_junk,
            clean_cleaner_junk,
            scan_storage_folder,
            get_startup_apps,
            toggle_startup_app,
            get_driver_inventory,
            get_security_center,
            run_security_defender,
            get_system_restore_points,
            create_system_restore_point,
            open_win_tool,
            save_audit_report,
            open_external_url,
            relaunch_as_admin,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoltOpt");
}

#[cfg(test)]
mod tests {
    use super::validate_github_url;

    #[test]
    fn accepts_official_github_urls() {
        assert_eq!(
            validate_github_url("https://github.com/YounesBDz"),
            Ok("https://github.com/YounesBDz")
        );
        assert_eq!(
            validate_github_url("https://github.com/YounesBDz/voltopt"),
            Ok("https://github.com/YounesBDz/voltopt")
        );
        assert_eq!(
            validate_github_url("  https://github.com/YounesBDz/voltopt/releases  "),
            Ok("https://github.com/YounesBDz/voltopt/releases")
        );
    }

    #[test]
    fn rejects_shell_metacharacters_and_other_hosts() {
        assert!(validate_github_url("https://github.com/YounesBDz&calc").is_err());
        assert!(validate_github_url("https://github.com/YounesBDz/voltopt&calc").is_err());
        assert!(validate_github_url("https://github.com/YounesBDz/voltopt|calc").is_err());
        assert!(validate_github_url("https://github.com/YounesBDz/voltopt;calc").is_err());
        assert!(validate_github_url("https://github.com/YounesBDz/voltopt?a=1").is_err());
        assert!(validate_github_url("https://github.com/OtherUser/voltopt").is_err());
        assert!(validate_github_url("http://github.com/YounesBDz/voltopt").is_err());
        assert!(validate_github_url("javascript:alert(1)").is_err());
    }
}
