// VoltOpt — Universal Offline Laptop Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod optimizer;
mod system;

use chrono::Local;
use optimizer::{
    apply_gaming_optimizations, build_dynamic_gaming_guide, compute_undo_diff, export_backup_copy,
    read_backup_info, save_backup_snapshot, toggle_single_setting, undo_gaming_optimizations,
    ActionReport, ApplyOptions, BackupInfo, GuideSection, UndoDiffReport,
};
use std::sync::Mutex;
use sysinfo::System;
use system::{
    collect_live_telemetry, collect_tweak_statuses, detect_laptop_profile, execute_deep_audit,
    is_elevated, run_ping_diagnostics, run_powershell, DeepAuditReport, LaptopProfile,
    LiveTelemetry, PingResult, TweakStatusSnapshot,
};
use tauri::State;

struct AppState {
    sys: Mutex<System>,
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
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut sys = state.sys.lock().unwrap_or_else(|e| e.into_inner());
    collect_live_telemetry(&mut sys, state.is_admin, &profile)
}

#[tauri::command]
fn get_tweak_statuses() -> TweakStatusSnapshot {
    collect_tweak_statuses()
}

#[tauri::command]
fn get_gaming_guide(state: State<'_, AppState>) -> Vec<GuideSection> {
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
    build_dynamic_gaming_guide(&profile)
}

#[tauri::command]
fn get_backup_info() -> BackupInfo {
    read_backup_info()
}

#[tauri::command]
fn create_backup_now(state: State<'_, AppState>) -> Result<BackupInfo, String> {
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
    save_backup_snapshot(&profile, true)
}

#[tauri::command]
fn export_backup_file() -> Result<String, String> {
    export_backup_copy()
}

#[tauri::command]
fn toggle_setting(id: String, enable: bool, state: State<'_, AppState>) -> ActionReport {
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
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
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
    apply_gaming_optimizations(&options, state.is_admin, &profile)
}

#[tauri::command]
fn get_undo_diff(state: State<'_, AppState>) -> UndoDiffReport {
    let profile = state.profile.lock().unwrap_or_else(|e| e.into_inner()).clone();
    compute_undo_diff(&profile)
}

#[tauri::command]
fn undo_optimizations(selected_keys: Option<Vec<String>>, state: State<'_, AppState>) -> ActionReport {
    undo_gaming_optimizations(state.is_admin, selected_keys)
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
    let filename = format!("VoltOpt-Audit_{}.txt", Local::now().format("%Y-%m-%d_%H-%M-%S"));
    let path = dir.join(filename);
    std::fs::write(&path, &report_text).map_err(|e| format!("Failed to save report: {}", e))?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/YounesBDz") {
        return Err("Only official VoltOpt GitHub URLs can be opened.".into());
    }
    system::run_hidden("cmd.exe", &["/C", "start", "", &url])?;
    Ok(())
}

#[tauri::command]
fn relaunch_as_admin(app: tauri::AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate executable: {}", e))?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let cmd = format!("Start-Process -FilePath '{}' -Verb RunAs", exe_str);
    run_powershell(&cmd)?;
    app.exit(0);
    Ok(())
}

fn main() {
    let mut sys = System::new_all().expect("failed to initialize system monitor");
    sys.refresh_all();
    let admin = is_elevated();
    let profile = detect_laptop_profile();

    tauri::Builder::default()
        .manage(AppState {
            sys: Mutex::new(sys),
            profile: Mutex::new(profile),
            is_admin: admin,
        })
        .invoke_handler(tauri::generate_handler![
            get_laptop_profile,
            get_live_telemetry,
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
            save_audit_report,
            open_external_url,
            relaunch_as_admin,
        ])
        .run(tauri::generate_context!())
        .expect("error while running VoltOpt");
}
