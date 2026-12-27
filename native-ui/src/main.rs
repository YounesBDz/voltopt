// VoltOpt v4.0 — Pure Rust Native Windows PC & Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "../../src-tauri/src/gaming_bench.rs"]
mod gaming_bench;
mod icons;
mod native_win32;
#[path = "../../src-tauri/src/optimizer.rs"]
mod optimizer;
#[path = "../../src-tauri/src/suite.rs"]
mod suite;
#[path = "../../src-tauri/src/system.rs"]
mod system;
mod theme;
mod tray;

use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::Local;
use crossbeam_channel::{Receiver, Sender};
use eframe::egui;
use egui::{
    Color32, CornerRadius, Frame, Margin, RichText, Shadow, Stroke, TextureHandle, Vec2,
    ViewportCommand,
};
use gaming_bench::{
    activate_gaming_mode, collect_extended_metrics, deactivate_gaming_mode, detect_installed_games,
    get_gaming_session, load_benchmark_history, run_system_benchmark, save_game_profile,
    voltopt_data_dir, BenchmarkRun, DetectedGame, ExtendedMetrics, GamingSessionState,
};
use icons::{paint_icon, Icon};
use native_win32::{
    query_dxgi_gpu_vram, query_power_status, run_native_ping_diagnostics, UniversalGpuVram,
};
use optimizer::{
    apply_gaming_optimizations, build_dynamic_gaming_guide, compute_undo_diff, export_backup_copy,
    read_backup_info, save_backup_snapshot, toggle_single_setting, undo_gaming_optimizations,
    ActionReport, ApplyOptions, BackupInfo, GuideSection, UndoDiffReport,
};
use suite::{
    analyze_folder, clean_junk_categories, close_user_process, create_win_restore_point,
    get_memory_overview, get_processes_list, get_security_overview, get_signed_drivers,
    launch_win_tool, list_startup_items, list_win_restore_points, run_defender_cmd,
    scan_junk_files, toggle_startup_item, CleanResult, CleanScanReport, DiskReport, DriverItem,
    MemoryOverview, ProcessItem, RestorePointItem, SecurityOverview, StartupItem,
};
use sysinfo::{Networks, System};
use system::{
    collect_live_telemetry, collect_tweak_statuses, detect_laptop_profile, execute_deep_audit,
    is_elevated, run_powershell, DeepAuditReport, LaptopProfile, LiveTelemetry, PingResult,
    TelemetryCache, TweakStatusSnapshot,
};
use theme::{
    apply_visuals, badge_pill, card_frame, floating_shell_frame, gradient_button,
    load_logo_texture, load_window_icon, paint_ambient_backdrop, paint_bar, paint_dual_chart,
    paint_score_ring, paint_table_header, paint_terminal_box, segmented_tabs, setup_fonts,
    sora_font, studio_button, toggle_switch, with_alpha, Palette,
};
use tray::{SystemTrayHandle, TrayAction};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct VoltOptPrefs {
    pub dark_mode: bool,
    pub gaming_profile_choice: String,
    pub auto_gaming_mode: bool,
    pub apply_opts: ApplyOptions,
}

impl Default for VoltOptPrefs {
    fn default() -> Self {
        Self {
            dark_mode: true,
            gaming_profile_choice: "Competitive".into(),
            auto_gaming_mode: false,
            apply_opts: ApplyOptions {
                power_plan: true,
                gpu_gaming: true,
                memory: true,
                network: true,
                bloat_and_errors: true,
                cool_mode: false,
                disable_vbs: false,
            },
        }
    }
}

impl VoltOptPrefs {
    fn path() -> std::path::PathBuf {
        voltopt_data_dir().join("native-prefs.json")
    }

    pub(crate) fn sanitized(mut self) -> Self {
        if !matches!(
            self.gaming_profile_choice.as_str(),
            "Balanced" | "Competitive" | "Quality"
        ) {
            self.gaming_profile_choice = "Competitive".into();
        }
        self
    }

    pub(crate) fn load_from_path(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Self>(&s).ok())
            .map(Self::sanitized)
            .unwrap_or_default()
    }

    pub(crate) fn save_to_path(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Create prefs dir failed: {e}"))?;
        }
        let clean = self.clone().sanitized();
        let json = serde_json::to_string_pretty(&clean).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| format!("Write prefs failed: {e}"))
    }

    fn load() -> Self {
        Self::load_from_path(&Self::path())
    }

    fn save(&self) -> Result<(), String> {
        self.save_to_path(&Self::path())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavView {
    Dashboard,
    Monitor,
    Audit,
    Gaming,
    Benchmarks,
    Tweaks,
    RamBooster,
    Startup,
    Cleaner,
    Processes,
    Hardware,
    Network,
    Storage,
    Security,
    Drivers,
    Restore,
    Tools,
    Settings,
}

impl NavView {
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Monitor => "Live Monitor",
            Self::Audit => "System Audit",
            Self::Gaming => "Gaming Mode",
            Self::Benchmarks => "Benchmarks",
            Self::Tweaks => "Laptop & PC Tweaks",
            Self::RamBooster => "RAM Booster",
            Self::Startup => "Startup Apps",
            Self::Cleaner => "Junk Cleaner",
            Self::Processes => "Processes",
            Self::Hardware => "CPU & GPU",
            Self::Network => "Network",
            Self::Storage => "Storage",
            Self::Security => "Security",
            Self::Drivers => "Drivers",
            Self::Restore => "Backup & Restore",
            Self::Tools => "Windows Tools",
            Self::Settings => "Settings",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Dashboard => Icon::Dashboard,
            Self::Monitor => Icon::Monitor,
            Self::Audit => Icon::Audit,
            Self::Gaming => Icon::Gaming,
            Self::Benchmarks => Icon::Benchmarks,
            Self::Tweaks => Icon::Tweaks,
            Self::RamBooster => Icon::Ram,
            Self::Startup => Icon::Startup,
            Self::Cleaner => Icon::Cleaner,
            Self::Processes => Icon::Processes,
            Self::Hardware => Icon::Hardware,
            Self::Network => Icon::Network,
            Self::Storage => Icon::Storage,
            Self::Security => Icon::Security,
            Self::Drivers => Icon::Drivers,
            Self::Restore => Icon::Restore,
            Self::Tools => Icon::Tools,
            Self::Settings => Icon::Settings,
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::Dashboard => "Monitor live system readiness, gaming mode, and safe one-click performance presets.",
            Self::Monitor => "Real-time CPU, GPU, memory, thermal, and storage telemetry graphs with zero background bloat.",
            Self::Audit => "Read-only deep hardware, SMART, network, and Windows Event Log diagnostics exportable to text.",
            Self::Gaming => "Detect installed Steam & Epic libraries and activate reversible per-game performance sessions.",
            Self::Benchmarks => "Run genuine CPU compute, memory bandwidth, and disk I/O benchmarks with Before vs. After tracking.",
            Self::Tweaks => "Safely toggle 15 reversible Windows power, GPU, memory, network, and debloat optimizations.",
            Self::RamBooster => "Inspect live memory pressure, record Before/After snapshots, and close heavy user apps safely.",
            Self::Startup => "Review and reversibly disable HKCU, HKLM, and Startup folder entries for faster boot times.",
            Self::Cleaner => "Dry-run scan and remove temporary files, browser caches, and crash dumps with confirmation.",
            Self::Processes => "Search active processes, highlight heavy resource users, and terminate non-system apps safely.",
            Self::Hardware => "Full CPU, RAM, GPU, display, and dynamic VRAM-tailored gaming recommendations.",
            Self::Network => "Measure real ping, jitter, and packet loss to major resolvers and flush the DNS cache.",
            Self::Storage => "Drill down into directories to find large files and folders consuming disk capacity.",
            Self::Security => "Verify Microsoft Defender, Firewall, Secure Boot, and Windows Update status honestly.",
            Self::Drivers => "Inspect signed Windows hardware drivers, manufacturers, and installed versions.",
            Self::Restore => "Verify atomic configuration backups, inspect external drift before undo, and manage Restore Points.",
            Self::Tools => "Launch built-in Windows diagnostic, performance, and system administration utilities.",
            Self::Settings => "Customize theme appearance, Auto Gaming Mode behavior, and default optimization packages.",
        }
    }
}

#[derive(Debug, Clone)]
enum ConfirmAction {
    CloseProcess { pid: u32, name: String },
    CleanJunk { categories: Vec<String>, count: usize },
    ApplyWithVbs(ApplyOptions),
}

enum WorkerMsg {
    Profile(LaptopProfile),
    Telemetry(
        LiveTelemetry,
        ExtendedMetrics,
        Option<UniversalGpuVram>,
        (Option<u32>, bool),
    ),
    Tweaks(TweakStatusSnapshot),
    ActionDone(String, ActionReport),
    UndoDiff(UndoDiffReport),
    AuditDone(DeepAuditReport),
    Games(Vec<DetectedGame>),
    GamingSession(Result<GamingSessionState, String>),
    BenchDone(Result<BenchmarkRun, String>),
    RamOverview(MemoryOverview),
    Processes(Vec<ProcessItem>),
    ProcessClosed(Result<String, String>),
    StartupApps(Vec<StartupItem>),
    StartupToggled(Result<String, String>),
    CleanScan(CleanScanReport),
    CleanDone(CleanResult),
    DiskReport(Result<DiskReport, String>),
    PingResults(Vec<PingResult>),
    Drivers(Vec<DriverItem>),
    Security(SecurityOverview),
    DefenderResult(Result<String, String>),
    RestorePoints(Vec<RestorePointItem>),
    RestoreCreated(Result<String, String>),
    BackupUpdated(Result<BackupInfo, String>),
}

struct Toast {
    title: String,
    detail: String,
    color: Color32,
    created: Instant,
    expires: Instant,
}

struct VoltOptApp {
    sys: Arc<Mutex<System>>,
    telemetry_cache: Arc<Mutex<TelemetryCache>>,
    networks: Arc<Mutex<Networks>>,
    last_net_tick: Arc<Mutex<Instant>>,
    is_admin: bool,
    dark_mode: bool,
    nav: NavView,
    logo_tex: Option<TextureHandle>,
    egui_ctx: egui::Context,

    // Worker channel
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
    busy: Option<String>,
    toast: Option<Toast>,
    confirm_action: Option<ConfirmAction>,
    activity_log: Vec<(String, String, String, Color32)>,

    // Live state
    profile: Option<LaptopProfile>,
    telemetry: Option<LiveTelemetry>,
    extended: Option<ExtendedMetrics>,
    dxgi_vram: Option<UniversalGpuVram>,
    power_status: (Option<u32>, bool),
    tweaks: Option<TweakStatusSnapshot>,
    tweak_category: String,
    backup_info: BackupInfo,
    guide: Vec<GuideSection>,
    cpu_history: VecDeque<f32>,
    ram_history: VecDeque<f32>,
    last_telemetry_req: Instant,
    telemetry_in_flight: bool,

    // System Tray & Close-to-Tray (0 Hz sleep when hidden)
    _tray: Option<SystemTrayHandle>,
    tray_rx: Receiver<TrayAction>,
    allow_exit: bool,
    is_hidden_to_tray: bool,

    // Auto Gaming Mode
    auto_gaming_mode: bool,
    auto_gaming_triggered_by: Option<String>,
    last_game_watch: Instant,

    // Feature states
    apply_opts: ApplyOptions,
    last_report: Option<ActionReport>,
    undo_diff: Option<UndoDiffReport>,
    undo_selected: HashSet<String>,
    audit: Option<DeepAuditReport>,
    games: Vec<DetectedGame>,
    gaming_session: GamingSessionState,
    gaming_profile_choice: String,
    benchmarks: Vec<BenchmarkRun>,
    bench_label: String,
    ram_overview: Option<MemoryOverview>,
    ram_before_gb: Option<f64>,
    processes: Vec<ProcessItem>,
    proc_search: String,
    startup_items: Vec<StartupItem>,
    clean_scan: Option<CleanScanReport>,
    clean_selected: HashSet<String>,
    clean_result: Option<CleanResult>,
    storage_path: String,
    disk_report: Option<DiskReport>,
    ping_results: Vec<PingResult>,
    drivers: Vec<DriverItem>,
    driver_search: String,
    security: Option<SecurityOverview>,
    restore_points: Vec<RestorePointItem>,
    restore_desc: String,
}

impl VoltOptApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let logo_tex = load_logo_texture(&cc.egui_ctx);
        let egui_ctx = cc.egui_ctx.clone();

        let mut sys = System::new().expect("failed to initialize system monitor");
        sys.refresh_cpu_all();
        sys.refresh_memory();
        let networks =
            Networks::new_with_refreshed_list().expect("failed to initialize network monitor");
        let is_admin = is_elevated();
        let backup_info = read_backup_info();
        let gaming_session = get_gaming_session();
        let benchmarks = load_benchmark_history();

        let prefs = VoltOptPrefs::load();
        let (tx, rx) = crossbeam_channel::unbounded();
        let (tray_tx, tray_rx) = crossbeam_channel::unbounded();
        let tray = SystemTrayHandle::create(egui_ctx.clone(), tray_tx);

        let app = Self {
            sys: Arc::new(Mutex::new(sys)),
            telemetry_cache: Arc::new(Mutex::new(TelemetryCache::default())),
            networks: Arc::new(Mutex::new(networks)),
            last_net_tick: Arc::new(Mutex::new(Instant::now())),
            is_admin,
            dark_mode: prefs.dark_mode,
            nav: NavView::Dashboard,
            logo_tex,
            egui_ctx,
            tx,
            rx,
            busy: Some("Detecting hardware & system tweaks...".into()),
            toast: None,
            confirm_action: None,
            activity_log: vec![(
                Local::now().format("%H:%M:%S").to_string(),
                "VoltOpt".into(),
                "Engine initialized — scanning hardware profile & baseline tweaks...".into(),
                theme::DARK.accent,
            )],
            profile: None,
            telemetry: None,
            extended: None,
            dxgi_vram: query_dxgi_gpu_vram(),
            power_status: query_power_status(),
            tweaks: None,
            tweak_category: "All".into(),
            backup_info,
            guide: Vec::new(),
            cpu_history: VecDeque::with_capacity(60),
            ram_history: VecDeque::with_capacity(60),
            last_telemetry_req: Instant::now() - Duration::from_secs(5),
            telemetry_in_flight: false,
            _tray: tray,
            tray_rx,
            allow_exit: false,
            is_hidden_to_tray: false,
            auto_gaming_mode: prefs.auto_gaming_mode,
            auto_gaming_triggered_by: None,
            last_game_watch: Instant::now(),
            apply_opts: prefs.apply_opts,
            last_report: None,
            undo_diff: None,
            undo_selected: HashSet::new(),
            audit: None,
            games: Vec::new(),
            gaming_session,
            gaming_profile_choice: prefs.gaming_profile_choice,
            benchmarks,
            bench_label: "After Tweaks".into(),
            ram_overview: None,
            ram_before_gb: None,
            processes: Vec::new(),
            proc_search: String::new(),
            startup_items: Vec::new(),
            clean_scan: None,
            clean_selected: HashSet::new(),
            clean_result: None,
            storage_path: "C:\\Users".into(),
            disk_report: None,
            ping_results: Vec::new(),
            drivers: Vec::new(),
            driver_search: String::new(),
            security: None,
            restore_points: Vec::new(),
            restore_desc: "VoltOpt Manual Restore Point".into(),
        };

        let tx_init = app.tx.clone();
        let ctx_init = app.egui_ctx.clone();
        std::thread::spawn(move || {
            let prof = detect_laptop_profile();
            let _ = tx_init.send(WorkerMsg::Profile(prof));
            ctx_init.request_repaint();
            let tw = collect_tweak_statuses();
            let _ = tx_init.send(WorkerMsg::Tweaks(tw));
            ctx_init.request_repaint();
            let games = detect_installed_games();
            let _ = tx_init.send(WorkerMsg::Games(games));
            ctx_init.request_repaint();
        });

        app
    }

    fn save_prefs(&mut self, p: Palette) {
        let res = VoltOptPrefs {
            dark_mode: self.dark_mode,
            gaming_profile_choice: self.gaming_profile_choice.clone(),
            auto_gaming_mode: self.auto_gaming_mode,
            apply_opts: self.apply_opts.clone(),
        }
        .save();
        if let Err(e) = res {
            self.push_toast("Settings Save Failed", e, p.danger);
        }
    }

    fn process_tray_events(&mut self, ctx: &egui::Context, p: Palette) {
        let actions: Vec<TrayAction> = self.tray_rx.try_iter().collect();
        for act in actions {
            match act {
                TrayAction::Open => {
                    self.is_hidden_to_tray = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayAction::ToggleGamingMode => {
                    if self.busy.is_some() {
                        continue;
                    }
                    if self.gaming_session.active {
                        self.spawn_job("Stopping Gaming Mode...", |tx| {
                            let _ = tx.send(WorkerMsg::GamingSession(deactivate_gaming_mode()));
                        });
                    } else {
                        let pr = self.gaming_profile_choice.clone();
                        self.spawn_job("Activating Gaming Mode...", move |tx| {
                            let _ =
                                tx.send(WorkerMsg::GamingSession(activate_gaming_mode(&pr, None)));
                        });
                    }
                }
                TrayAction::Exit => {
                    self.save_prefs(p);
                    self.allow_exit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    fn check_auto_gaming_mode(&mut self) {
        if !self.auto_gaming_mode
            || self.games.is_empty()
            || self.busy.is_some()
            || self.last_game_watch.elapsed() < Duration::from_secs(4)
        {
            return;
        }
        self.last_game_watch = Instant::now();
        let Ok(mut sys_guard) = self.sys.try_lock() else {
            return;
        };
        sys_guard.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

        let mut running_game: Option<(String, String)> = None;
        for proc_info in sys_guard.processes().values() {
            let Some(exe) = proc_info.exe() else {
                continue;
            };
            let exe_low = exe.to_string_lossy().to_ascii_lowercase();
            for g in &self.games {
                if !g.install_dir.is_empty()
                    && exe_low.starts_with(&g.install_dir.to_ascii_lowercase())
                {
                    running_game = Some((g.name.clone(), g.profile.clone()));
                    break;
                }
            }
            if running_game.is_some() {
                break;
            }
        }
        drop(sys_guard);

        match (
            running_game,
            self.gaming_session.active,
            self.auto_gaming_triggered_by.is_some(),
        ) {
            (Some((gname, gprof)), false, _) => {
                self.auto_gaming_triggered_by = Some(gname.clone());
                self.spawn_job(format!("Auto Gaming Mode for {gname}..."), move |tx| {
                    let _ = tx.send(WorkerMsg::GamingSession(activate_gaming_mode(
                        &gprof,
                        Some(gname),
                    )));
                });
            }
            (None, true, true) => {
                self.auto_gaming_triggered_by = None;
                self.spawn_job("Game closed — restoring normal mode...", |tx| {
                    let _ = tx.send(WorkerMsg::GamingSession(deactivate_gaming_mode()));
                });
            }
            _ => {}
        }
    }

    fn push_log(&mut self, tag: impl Into<String>, msg: impl Into<String>, color: Color32) {
        let ts = Local::now().format("%H:%M:%S").to_string();
        self.activity_log.push((ts, tag.into(), msg.into(), color));
        if self.activity_log.len() > 60 {
            let excess = self.activity_log.len() - 60;
            self.activity_log.drain(0..excess);
        }
    }

    fn spawn_job<F>(&mut self, busy_label: impl Into<String>, f: F)
    where
        F: FnOnce(Sender<WorkerMsg>) + Send + 'static,
    {
        let label = busy_label.into();
        self.push_log(self.nav.title(), &label, theme::DARK.muted);
        self.busy = Some(label);
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();
        std::thread::spawn(move || {
            f(tx);
            ctx.request_repaint();
        });
    }

    fn push_toast(&mut self, title: impl Into<String>, detail: impl Into<String>, color: Color32) {
        let t = title.into();
        let d = detail.into();
        let log_line = if d.is_empty() {
            t.clone()
        } else {
            format!("{t}: {d}")
        };
        self.push_log(self.nav.title(), log_line, color);
        let now = Instant::now();
        self.toast = Some(Toast {
            title: t,
            detail: d,
            color,
            created: now,
            expires: now + Duration::from_secs(4),
        });
    }

    fn poll_telemetry_if_due(&mut self) {
        if self.is_hidden_to_tray
            || self.telemetry_in_flight
            || self.last_telemetry_req.elapsed() < Duration::from_millis(1800)
        {
            return;
        }
        let Some(profile) = self.profile.clone() else {
            return;
        };
        self.telemetry_in_flight = true;
        self.last_telemetry_req = Instant::now();

        let sys = Arc::clone(&self.sys);
        let cache = Arc::clone(&self.telemetry_cache);
        let nets = Arc::clone(&self.networks);
        let tick = Arc::clone(&self.last_net_tick);
        let is_admin = self.is_admin;
        let tx = self.tx.clone();
        let ctx = self.egui_ctx.clone();

        std::thread::spawn(move || {
            let tel = {
                let mut s = sys.lock().unwrap_or_else(|e| e.into_inner());
                let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
                collect_live_telemetry(&mut s, &mut c, is_admin, &profile)
            };
            let ext = {
                let mut n = nets.lock().unwrap_or_else(|e| e.into_inner());
                let mut t = tick.lock().unwrap_or_else(|e| e.into_inner());
                let elapsed = t.elapsed().as_secs_f64();
                *t = Instant::now();
                collect_extended_metrics(&mut n, elapsed)
            };
            let dxgi = query_dxgi_gpu_vram();
            let pwr = query_power_status();
            let _ = tx.send(WorkerMsg::Telemetry(tel, ext, dxgi, pwr));
            ctx.request_repaint();
        });
    }

    fn drain_messages(&mut self, p: Palette) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Profile(prof) => {
                    self.guide = build_dynamic_gaming_guide(&prof);
                    self.profile = Some(prof);
                    self.poll_telemetry_if_due();
                }
                WorkerMsg::Telemetry(tel, ext, dxgi, pwr) => {
                    self.telemetry_in_flight = false;
                    if self.cpu_history.len() >= 60 {
                        self.cpu_history.pop_front();
                    }
                    if self.ram_history.len() >= 60 {
                        self.ram_history.pop_front();
                    }
                    self.cpu_history.push_back(tel.cpu_usage_pct);
                    self.ram_history.push_back(tel.ram_pct as f32);
                    self.telemetry = Some(tel);
                    self.extended = Some(ext);
                    self.dxgi_vram = dxgi;
                    self.power_status = pwr;
                }
                WorkerMsg::Tweaks(tw) => {
                    self.busy = None;
                    self.backup_info = read_backup_info();
                    self.tweaks = Some(tw);
                }
                WorkerMsg::ActionDone(label, rep) => {
                    self.busy = None;
                    let ok_cnt = rep.steps.iter().filter(|s| s.status == "ok").count();
                    let err_cnt = rep.steps.iter().filter(|s| s.status == "error").count();
                    let col = if rep.success {
                        p.success
                    } else if ok_cnt > 0 {
                        p.warning
                    } else {
                        p.danger
                    };
                    let detail = if err_cnt > 0 {
                        let first_err = rep
                            .steps
                            .iter()
                            .find(|s| s.status == "error")
                            .map(|s| s.message.as_str())
                            .unwrap_or("Check Action Log for details");
                        format!("{ok_cnt} ok, {err_cnt} failed — {first_err}")
                    } else {
                        format!(
                            "{ok_cnt}/{} steps succeeded{}",
                            rep.steps.len(),
                            if rep.needs_reboot {
                                " (restart recommended)"
                            } else {
                                ""
                            }
                        )
                    };
                    self.push_toast(label, detail, col);
                    self.last_report = Some(rep);
                    self.refresh_tweaks();
                }
                WorkerMsg::UndoDiff(diff) => {
                    self.busy = None;
                    self.undo_selected = diff
                        .items
                        .iter()
                        .filter(|i| i.selected_by_default)
                        .map(|i| i.key.clone())
                        .collect();
                    self.undo_diff = Some(diff);
                }
                WorkerMsg::AuditDone(rep) => {
                    self.busy = None;
                    self.push_toast(
                        "System Audit Complete",
                        format!("{} findings analyzed", rep.findings.len()),
                        p.accent,
                    );
                    self.audit = Some(rep);
                }
                WorkerMsg::Games(list) => {
                    self.busy = None;
                    self.games = list;
                }
                WorkerMsg::GamingSession(res) => {
                    self.busy = None;
                    match res {
                        Ok(s) => {
                            let title = if s.active {
                                "Gaming Mode Active"
                            } else {
                                "Gaming Mode Stopped"
                            };
                            self.push_toast(title, format!("Profile: {}", s.profile), p.success);
                            self.gaming_session = s;
                        }
                        Err(e) => self.push_toast("Gaming Mode Error", e, p.danger),
                    }
                }
                WorkerMsg::BenchDone(res) => {
                    self.busy = None;
                    match res {
                        Ok(run) => {
                            self.push_toast(
                                "Benchmark Complete",
                                format!(
                                    "CPU Score: {} • RAM: {:.0} MB/s",
                                    run.cpu_score, run.mem_mb_per_sec
                                ),
                                p.success,
                            );
                            self.benchmarks = load_benchmark_history();
                        }
                        Err(e) => self.push_toast("Benchmark Failed", e, p.danger),
                    }
                }
                WorkerMsg::RamOverview(ov) => {
                    self.busy = None;
                    self.ram_overview = Some(ov);
                }
                WorkerMsg::Processes(list) => {
                    self.busy = None;
                    self.processes = list;
                }
                WorkerMsg::ProcessClosed(res) => {
                    self.busy = None;
                    match res {
                        Ok(m) => {
                            self.push_toast("Process Closed", m, p.success);
                            self.refresh_processes();
                            self.refresh_ram();
                        }
                        Err(e) => self.push_toast("Close Failed", e, p.danger),
                    }
                }
                WorkerMsg::StartupApps(list) => {
                    self.busy = None;
                    self.startup_items = list;
                }
                WorkerMsg::StartupToggled(res) => {
                    self.busy = None;
                    match res {
                        Ok(m) => {
                            self.push_toast("Startup Updated", m, p.success);
                            self.refresh_startup();
                        }
                        Err(e) => self.push_toast("Startup Error", e, p.danger),
                    }
                }
                WorkerMsg::CleanScan(rep) => {
                    self.busy = None;
                    self.clean_selected = rep.categories.iter().map(|c| c.id.clone()).collect();
                    self.push_toast(
                        "Junk Scan Complete",
                        format!("{} across {} files", rep.total_fmt, rep.total_files),
                        p.accent,
                    );
                    self.clean_scan = Some(rep);
                }
                WorkerMsg::CleanDone(res) => {
                    self.busy = None;
                    self.push_toast("Junk Cleaned", res.message.clone(), p.success);
                    self.clean_result = Some(res);
                    self.scan_junk();
                }
                WorkerMsg::DiskReport(res) => {
                    self.busy = None;
                    match res {
                        Ok(rep) => {
                            self.storage_path = rep.path.clone();
                            self.disk_report = Some(rep);
                        }
                        Err(e) => self.push_toast("Storage Scan Error", e, p.danger),
                    }
                }
                WorkerMsg::PingResults(res) => {
                    self.busy = None;
                    self.push_toast(
                        "Ping Diagnostics Done",
                        format!("Tested {} targets", res.len()),
                        p.accent,
                    );
                    self.ping_results = res;
                }
                WorkerMsg::Drivers(list) => {
                    self.busy = None;
                    self.drivers = list;
                }
                WorkerMsg::Security(sec) => {
                    self.busy = None;
                    self.security = Some(sec);
                }
                WorkerMsg::DefenderResult(res) => {
                    self.busy = None;
                    match res {
                        Ok(m) => self.push_toast("Windows Security", m, p.success),
                        Err(e) => self.push_toast("Security Action Failed", e, p.danger),
                    }
                }
                WorkerMsg::RestorePoints(list) => {
                    self.busy = None;
                    self.restore_points = list;
                }
                WorkerMsg::RestoreCreated(res) => {
                    self.busy = None;
                    match res {
                        Ok(m) => {
                            self.push_toast("Restore Point Created", m, p.success);
                            self.refresh_restore_points();
                        }
                        Err(e) => self.push_toast("Restore Point Error", e, p.danger),
                    }
                }
                WorkerMsg::BackupUpdated(res) => {
                    self.busy = None;
                    match res {
                        Ok(info) => {
                            self.push_toast(
                                "Verified Backup Saved",
                                info.path.clone(),
                                p.success,
                            );
                            self.backup_info = info;
                        }
                        Err(e) => self.push_toast("Backup Failed", e, p.danger),
                    }
                }
            }
        }
    }

    fn refresh_tweaks(&mut self) {
        self.spawn_job("Refreshing tweaks...", |tx| {
            let _ = tx.send(WorkerMsg::Tweaks(collect_tweak_statuses()));
        });
    }

    fn refresh_ram(&mut self) {
        let sys = Arc::clone(&self.sys);
        self.spawn_job("Reading memory...", move |tx| {
            let mut s = sys.lock().unwrap_or_else(|e| e.into_inner());
            let _ = tx.send(WorkerMsg::RamOverview(get_memory_overview(&mut s)));
        });
    }

    fn refresh_processes(&mut self) {
        let sys = Arc::clone(&self.sys);
        self.spawn_job("Scanning processes...", move |tx| {
            let mut s = sys.lock().unwrap_or_else(|e| e.into_inner());
            let _ = tx.send(WorkerMsg::Processes(get_processes_list(&mut s)));
        });
    }

    fn refresh_startup(&mut self) {
        self.spawn_job("Loading startup apps...", |tx| {
            let _ = tx.send(WorkerMsg::StartupApps(list_startup_items()));
        });
    }

    fn scan_junk(&mut self) {
        self.spawn_job("Scanning junk files...", |tx| {
            let _ = tx.send(WorkerMsg::CleanScan(scan_junk_files()));
        });
    }

    fn refresh_restore_points(&mut self) {
        self.spawn_job("Loading restore points...", |tx| {
            let _ = tx.send(WorkerMsg::RestorePoints(list_win_restore_points()));
        });
    }

    fn trigger_apply_opts(&mut self, opts: ApplyOptions) {
        if self.busy.is_some() {
            return;
        }
        if opts.disable_vbs {
            self.confirm_action = Some(ConfirmAction::ApplyWithVbs(opts));
            return;
        }
        self.execute_apply_opts(opts);
    }

    fn execute_apply_opts(&mut self, opts: ApplyOptions) {
        if let Some(prof) = self.profile.clone() {
            let admin = self.is_admin;
            self.spawn_job("Verifying backup & applying optimizations...", move |tx| {
                let rep = apply_gaming_optimizations(&opts, admin, &prof);
                let _ = tx.send(WorkerMsg::ActionDone("Optimizations Finished".into(), rep));
            });
        }
    }

    fn on_nav_selected(&mut self, view: NavView) {
        self.nav = view;
        match view {
            NavView::Gaming if self.games.is_empty() => {
                self.spawn_job("Detecting installed games...", |tx| {
                    let _ = tx.send(WorkerMsg::Games(detect_installed_games()));
                });
            }
            NavView::RamBooster if self.ram_overview.is_none() => self.refresh_ram(),
            NavView::Processes if self.processes.is_empty() => self.refresh_processes(),
            NavView::Startup if self.startup_items.is_empty() => self.refresh_startup(),
            NavView::Cleaner if self.clean_scan.is_none() => self.scan_junk(),
            NavView::Security if self.security.is_none() => {
                self.spawn_job("Checking Windows Security...", |tx| {
                    let _ = tx.send(WorkerMsg::Security(get_security_overview()));
                });
            }
            NavView::Drivers if self.drivers.is_empty() => {
                self.spawn_job("Loading signed drivers...", |tx| {
                    let _ = tx.send(WorkerMsg::Drivers(get_signed_drivers()));
                });
            }
            NavView::Restore if self.restore_points.is_empty() => self.refresh_restore_points(),
            _ => {}
        }
    }

    fn relaunch_as_admin(&mut self, ctx: &egui::Context, p: Palette) {
        if let Ok(exe) = std::env::current_exe() {
            let exe_str = exe.to_string_lossy().replace('\'', "''");
            let cmd = format!("Start-Process -FilePath '{exe_str}' -Verb RunAs");
            match run_powershell(&cmd) {
                Ok(_) => {
                    self.allow_exit = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Err(e) => self.push_toast("Elevation Failed", e, p.danger),
            }
        }
    }
}

impl eframe::App for VoltOptApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = apply_visuals(&ctx, self.dark_mode);

        // Close-to-tray only when System Tray is actually active
        if ctx.input(|i| i.viewport().close_requested())
            && self._tray.is_some()
            && !self.allow_exit
        {
            self.is_hidden_to_tray = true;
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }

        self.process_tray_events(&ctx, p);
        self.drain_messages(p);
        self.poll_telemetry_if_due();
        self.check_auto_gaming_mode();

        // Low-power repaint scheduling: 0 Hz when hidden in System Tray!
        if !self.is_hidden_to_tray {
            let active_anim = self.busy.is_some() || self.toast.is_some();
            let ms = if active_anim {
                33
            } else if matches!(self.nav, NavView::Dashboard | NavView::Monitor) {
                500
            } else {
                1000
            };
            ctx.request_repaint_after(Duration::from_millis(ms));
        }

        let is_idle = self.busy.is_none();

        // Full-window midnight obsidian backdrop with subtle ambient violet/sky glow
        let screen_rect = ctx.content_rect();
        paint_ambient_backdrop(
            &ctx.layer_painter(egui::LayerId::background()),
            screen_rect,
            p,
        );

        // Edge resize zones for frameless window
        if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
            let m = 6.0;
            let left = pos.x <= screen_rect.left() + m;
            let right = pos.x >= screen_rect.right() - m;
            let top = pos.y <= screen_rect.top() + m;
            let bottom = pos.y >= screen_rect.bottom() - m;
            let dir = match (left, right, top, bottom) {
                (true, _, true, _) => Some(egui::ResizeDirection::NorthWest),
                (_, true, true, _) => Some(egui::ResizeDirection::NorthEast),
                (true, _, _, true) => Some(egui::ResizeDirection::SouthWest),
                (_, true, _, true) => Some(egui::ResizeDirection::SouthEast),
                (true, _, _, _) => Some(egui::ResizeDirection::West),
                (_, true, _, _) => Some(egui::ResizeDirection::East),
                (_, _, true, _) => Some(egui::ResizeDirection::North),
                (_, _, _, true) => Some(egui::ResizeDirection::South),
                _ => None,
            };
            if let Some(d) = dir {
                ctx.set_cursor_icon(match d {
                    egui::ResizeDirection::North | egui::ResizeDirection::South => {
                        egui::CursorIcon::ResizeVertical
                    }
                    egui::ResizeDirection::East | egui::ResizeDirection::West => {
                        egui::CursorIcon::ResizeHorizontal
                    }
                    egui::ResizeDirection::NorthWest | egui::ResizeDirection::SouthEast => {
                        egui::CursorIcon::ResizeNwSe
                    }
                    egui::ResizeDirection::NorthEast | egui::ResizeDirection::SouthWest => {
                        egui::CursorIcon::ResizeNeSw
                    }
                });
                if ctx.input(|i| i.pointer.primary_pressed()) {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
                }
            }
        }

        // Custom Frameless Top Window Chrome with Centered Floating Live Telemetry Pill
        egui::Panel::top("volt_chrome")
            .exact_size(48.0)
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin {
                        left: 16,
                        right: 16,
                        top: 8,
                        bottom: 2,
                    }),
            )
            .show(ui, |ui| {
                let bar_rect = ui.max_rect();
                let drag_resp = ui.interact(
                    bar_rect,
                    egui::Id::unique("volt_titlebar_drag"),
                    egui::Sense::click_and_drag(),
                );
                if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if drag_resp.double_clicked() {
                    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }

                let cpu_pct = self.telemetry.as_ref().map(|t| t.cpu_usage_pct).unwrap_or(0.0);
                let ram_used = self.telemetry.as_ref().map(|t| t.ram_used_gb).unwrap_or(0.0);
                let ram_tot = self.telemetry.as_ref().map(|t| t.ram_total_gb).unwrap_or(0.0);
                let pill_text = if let Some(ref b) = self.busy {
                    b.clone()
                } else {
                    format!("CPU {cpu_pct:.0}%  •  RAM {ram_used:.1}/{ram_tot:.0} GB")
                };

                let hw_label = self
                    .profile
                    .as_ref()
                    .map(|pr| format!("{} {}", pr.manufacturer, pr.model));
                let is_busy = self.busy.is_some();
                let logo_tex = self.logo_tex.clone();

                egui::Sides::new().show(
                    ui,
                    |ui| {
                        // Left brand icon + subtle hardware tag
                        ui.add_space(4.0);
                        if let Some(ref tex) = logo_tex {
                            ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(20.0)));
                            ui.add_space(4.0);
                        }
                        if let Some(ref lbl) = hw_label {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(lbl)
                                        .size(11.0)
                                        .color(with_alpha(p.muted, 180)),
                                )
                                .truncate(),
                            );
                        }
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;

                        // Minimal frameless window buttons (Close / Maximize / Minimize — RTL order)
                        let win_btn = |ui: &mut egui::Ui, glyph: &str, tip: &str, hover_col: Color32| {
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(30.0, 26.0), egui::Sense::click());
                            resp.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Button, true, tip)
                            });
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(r, CornerRadius::same(8), with_alpha(hover_col, 48));
                            }
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                glyph,
                                egui::FontId::proportional(13.0),
                                if resp.hovered() { hover_col } else { p.muted },
                            );
                            resp.on_hover_text(tip)
                        };

                        if win_btn(ui, "✕", "Close", p.danger).clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                        if win_btn(ui, "□", "Maximize", p.text).clicked() {
                            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                        }
                        if win_btn(ui, "—", "Minimize", p.text).clicked() {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        ui.add_space(10.0);

                        // Sleek floating top glass pill (theme + refresh + live telemetry)
                        Frame::new()
                            .fill(if p.is_dark {
                                Color32::from_rgb(0x16, 0x1A, 0x2E)
                            } else {
                                p.surface
                            })
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(CornerRadius::same(16))
                            .inner_margin(Margin::symmetric(12, 4))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if studio_button(
                                    ui,
                                    "top_refresh",
                                    Some(Icon::Refresh),
                                    "Refresh",
                                    p.accent,
                                    false,
                                    86.0,
                                    24.0,
                                    is_idle,
                                    p,
                                    "Re-scan all 15 optimization checks & backup state",
                                )
                                .clicked()
                                {
                                    self.refresh_tweaks();
                                }
                                if studio_button(
                                    ui,
                                    "top_theme",
                                    Some(if self.dark_mode { Icon::Sun } else { Icon::Moon }),
                                    if self.dark_mode { "Light" } else { "Dark" },
                                    p.warning,
                                    false,
                                    76.0,
                                    24.0,
                                    true,
                                    p,
                                    "Toggle Dark / Light theme",
                                )
                                .clicked()
                                {
                                    self.dark_mode = !self.dark_mode;
                                    self.save_prefs(p);
                                }
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&pill_text)
                                            .size(11.5)
                                            .color(if is_busy { p.accent } else { p.text }),
                                    )
                                    .truncate(),
                                );
                                // Mini animated 3-bar pulse indicator
                                let (eq_r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::hover());
                                let load = (cpu_pct / 100.0).clamp(0.18, 1.0);
                                for (idx, mult) in [(0, 0.55f32), (1, 1.0), (2, 0.72)] {
                                    let bh = (eq_r.height() * load * mult).max(3.5);
                                    let bx = eq_r.left() + idx as f32 * 5.0;
                                    let bar = egui::Rect::from_min_max(
                                        egui::Pos2::new(bx, eq_r.bottom() - bh),
                                        egui::Pos2::new(bx + 2.8, eq_r.bottom()),
                                    );
                                    ui.painter().rect_filled(bar, CornerRadius::same(1), p.sky);
                                }
                            });
                    },
                );
            });

        // Detached Floating Rounded Glass Sidebar
        egui::Panel::left("volt_sidebar")
            .exact_size(254.0)
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin {
                        left: 14,
                        right: 6,
                        top: 8,
                        bottom: 14,
                    }),
            )
            .show(ui, |ui| {
                floating_shell_frame(p).show(ui, |ui| {
                    ui.set_height(ui.available_height());
                    ui.set_width(ui.available_width());

                    // Official VoltOpt Brand Logo + Volt (White) / Opt (#FACC15 Gold)
                    ui.horizontal(|ui| {
                        if let Some(ref tex) = self.logo_tex {
                            ui.add(egui::Image::new(tex).fit_to_exact_size(Vec2::splat(38.0)));
                            ui.add_space(6.0);
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new("Volt")
                                        .font(egui::FontId::proportional(21.5))
                                        .strong()
                                        .color(if p.is_dark { Color32::WHITE } else { p.text }),
                                );
                                ui.label(
                                    RichText::new("Opt")
                                        .font(egui::FontId::proportional(21.5))
                                        .strong()
                                        .color(Color32::from_rgb(0xFA, 0xCC, 0x15)),
                                );
                            });
                            ui.label(
                                RichText::new("LAPTOP PERFORMANCE SUITE")
                                    .size(9.0)
                                    .strong()
                                    .color(p.muted),
                            );
                        });
                    });

                    ui.add_space(16.0);

                    let footer_reserve = if self.is_admin { 76.0 } else { 112.0 };
                    egui::ScrollArea::vertical()
                        .max_height((ui.available_height() - footer_reserve).max(160.0))
                        .show(ui, |ui| {
                            let groups: &[(&str, &[NavView])] = &[
                                ("MAIN", &[NavView::Dashboard, NavView::Monitor, NavView::Audit]),
                                ("GAMING", &[NavView::Gaming, NavView::Benchmarks]),
                                (
                                    "OPTIMIZATION",
                                    &[
                                        NavView::Tweaks,
                                        NavView::RamBooster,
                                        NavView::Startup,
                                        NavView::Cleaner,
                                        NavView::Processes,
                                    ],
                                ),
                                ("HARDWARE", &[NavView::Hardware, NavView::Network, NavView::Storage]),
                                (
                                    "SYSTEM & SECURITY",
                                    &[
                                        NavView::Security,
                                        NavView::Drivers,
                                        NavView::Restore,
                                        NavView::Tools,
                                        NavView::Settings,
                                    ],
                                ),
                            ];

                            for (gtitle, items) in groups {
                                ui.label(
                                    RichText::new(*gtitle)
                                        .size(9.5)
                                        .strong()
                                        .color(with_alpha(p.muted, 175)),
                                );
                                ui.add_space(5.0);
                                for &view in *items {
                                    let active = self.nav == view;
                                    let (row_rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width().max(180.0), 33.0),
                                        egui::Sense::click(),
                                    );
                                    resp.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::Role::Button,
                                            true,
                                            view.title(),
                                        )
                                    });
                                    if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    let hov = ui.ctx().animate_bool_with_time(
                                        egui::Id::unique(("vnav_h", view.title())),
                                        resp.hovered() || resp.has_focus(),
                                        0.12,
                                    );
                                    let fill = if active {
                                        if p.is_dark {
                                            Color32::from_rgb(0x23, 0x27, 0x3E)
                                        } else {
                                            with_alpha(p.sky, 34)
                                        }
                                    } else if hov > 0.01 {
                                        with_alpha(p.raised, (hov * 185.0) as u8)
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    ui.painter()
                                        .rect_filled(row_rect, CornerRadius::same(11), fill);
                                    if active || resp.has_focus() {
                                        ui.painter().rect_stroke(
                                            row_rect,
                                            CornerRadius::same(11),
                                            Stroke::new(
                                                1.0,
                                                if resp.has_focus() {
                                                    p.accent
                                                } else {
                                                    with_alpha(p.border, 210)
                                                },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    let ico_col = if active {
                                        if p.is_dark { Color32::WHITE } else { p.primary }
                                    } else {
                                        p.muted
                                    };
                                    let ico_rect = egui::Rect::from_center_size(
                                        egui::Pos2::new(row_rect.left() + 18.0, row_rect.center().y),
                                        Vec2::splat(14.5),
                                    );
                                    icons::paint_icon_at(ui.painter(), ico_rect, view.icon(), ico_col);
                                    ui.painter().text(
                                        egui::Pos2::new(row_rect.left() + 35.0, row_rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        view.title(),
                                        egui::FontId::proportional(13.0),
                                        if active { p.text } else { p.muted },
                                    );
                                    if resp.clicked() {
                                        self.on_nav_selected(view);
                                    }
                                    ui.add_space(2.0);
                                }
                                ui.add_space(10.0);
                            }
                        });

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        Frame::new()
                            .fill(p.recessed)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(if self.backup_info.exists {
                                        "● Verified Backup Ready"
                                    } else {
                                        "● Auto-Backup Active"
                                    })
                                    .size(10.5)
                                    .color(if self.backup_info.exists {
                                        p.success
                                    } else {
                                        p.accent
                                    }),
                                );
                                ui.label(
                                    RichText::new(if self.is_admin {
                                        "● Administrator  •  v4.1"
                                    } else {
                                        "● Standard User  •  v4.1"
                                    })
                                    .size(10.5)
                                    .color(if self.is_admin {
                                        p.success
                                    } else {
                                        p.warning
                                    }),
                                );
                                if !self.is_admin {
                                    ui.add_space(6.0);
                                    if studio_button(
                                        ui,
                                        "relaunch_admin",
                                        Some(Icon::Shield),
                                        "Relaunch as Admin",
                                        p.warning,
                                        false,
                                        176.0,
                                        28.0,
                                        true,
                                        p,
                                        "Restart VoltOpt elevated so registry & power tweaks can be applied",
                                    )
                                    .clicked()
                                    {
                                        self.relaunch_as_admin(&ctx, p);
                                    }
                                }
                            });
                    });
                });
            });

        // Detached Floating Rounded Main Content Container
        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(Margin {
                        left: 6,
                        right: 14,
                        top: 8,
                        bottom: 14,
                    }),
            )
            .show(ui, |ui| {
                floating_shell_frame(p)
                    .inner_margin(Margin::symmetric(24, 20))
                    .show(ui, |ui| {
                        ui.set_height(ui.available_height());
                        ui.set_width(ui.available_width());

                        // Crisp Page Heading + Subtitle directly inside main floating card
                        ui.label(
                            RichText::new(self.nav.title())
                                .font(sora_font(23.0))
                                .strong()
                                .color(p.text),
                        );
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new(self.nav.subtitle())
                                .size(12.5)
                                .color(p.muted),
                        );
                        ui.add_space(14.0);

                        // Scrollable main content area pinned above the bottom terminal console dock
                        let dock_h = 84.0;
                        let body_h = (ui.available_height() - dock_h).max(200.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(ui.available_width(), body_h),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(body_h)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| match self.nav {
                                        NavView::Dashboard => self.render_dashboard(ui, p),
                                        NavView::Monitor => self.render_monitor(ui, p),
                                        NavView::Audit => self.render_audit(ui, p),
                                        NavView::Gaming => self.render_gaming(ui, p),
                                        NavView::Benchmarks => self.render_benchmarks(ui, p),
                                        NavView::Tweaks => self.render_tweaks(ui, p),
                                        NavView::RamBooster => self.render_ram(ui, p),
                                        NavView::Startup => self.render_startup(ui, p),
                                        NavView::Cleaner => self.render_cleaner(ui, p),
                                        NavView::Processes => self.render_processes(ui, p),
                                        NavView::Hardware => self.render_hardware(ui, p),
                                        NavView::Network => self.render_network(ui, p),
                                        NavView::Storage => self.render_storage(ui, p),
                                        NavView::Security => self.render_security(ui, p),
                                        NavView::Drivers => self.render_drivers(ui, p),
                                        NavView::Restore => self.render_restore(ui, p),
                                        NavView::Tools => self.render_tools(ui, p),
                                        NavView::Settings => self.render_settings(ui, p),
                                    });
                            },
                        );

                        ui.add_space(10.0);
                        // Bottom Recessed Monospace Activity Terminal + Contextual Action Pill
                        let mut trigger_undo = false;
                        let dock_w = ui.available_width();
                        egui::Sides::new().shrink_left().show(
                            ui,
                            |ui| {
                                ui.set_max_width((dock_w - 196.0).max(200.0));
                                paint_terminal_box(ui, &self.activity_log, p);
                            },
                            |ui| {
                                ui.add_space(4.0);
                                if studio_button(
                                    ui,
                                    "dock_undo",
                                    Some(Icon::Restore),
                                    "Review & Undo",
                                    p.danger,
                                    true,
                                    172.0,
                                    40.0,
                                    is_idle,
                                    p,
                                    "Inspect live diff vs. backup and selectively restore settings",
                                )
                                .clicked()
                                {
                                    trigger_undo = true;
                                }
                            },
                        );
                        if trigger_undo {
                            if let Some(prof) = self.profile.clone() {
                                self.spawn_job("Computing backup diff...", move |tx| {
                                    let _ = tx.send(WorkerMsg::UndoDiff(compute_undo_diff(&prof)));
                                });
                            }
                        }
                    });
            });

        // Modals
        self.render_undo_modal(&ctx, p);
        self.render_confirm_modal(&ctx, p);

        // Animated Toast with countdown bar
        if let Some(ref toast) = self.toast {
            let now = Instant::now();
            if now < toast.expires {
                let total = (toast.expires - toast.created).as_secs_f32().max(0.1);
                let frac = ((toast.expires - now).as_secs_f32() / total).clamp(0.0, 1.0);
                egui::Area::new(egui::Id::unique("volt_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-22.0, -22.0))
                    .order(egui::Order::Tooltip)
                    .show(&ctx, |ui| {
                        Frame::new()
                            .fill(p.surface)
                            .stroke(Stroke::new(1.3, with_alpha(toast.color, 190)))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(16, 12))
                            .shadow(Shadow {
                                offset: [0, 6],
                                blur: 18,
                                spread: 0,
                                color: Color32::from_black_alpha(110),
                            })
                            .show(ui, |ui| {
                                ui.set_min_width(240.0);
                                ui.label(
                                    RichText::new(&toast.title)
                                        .font(sora_font(13.0))
                                        .color(toast.color),
                                );
                                if !toast.detail.is_empty() {
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(&toast.detail).size(12.0).color(p.text),
                                    );
                                }
                                ui.add_space(6.0);
                                let (bar_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width().max(200.0), 3.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    bar_rect,
                                    CornerRadius::same(2),
                                    p.raised,
                                );
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        bar_rect.min,
                                        Vec2::new(bar_rect.width() * frac, bar_rect.height()),
                                    ),
                                    CornerRadius::same(2),
                                    toast.color,
                                );
                            });
                    });
            } else {
                self.toast = None;
            }
        }
    }
}

impl VoltOptApp {
    fn render_dashboard(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        let score = self.tweaks.as_ref().map(|t| t.score).unwrap_or(0);
        let opt_cnt = self.tweaks.as_ref().map(|t| t.optimal_count).unwrap_or(0);
        let tot_cnt = self.tweaks.as_ref().map(|t| t.total_count).unwrap_or(0);
        let uptime = self
            .extended
            .as_ref()
            .map(|e| format!("Uptime: {} • {}", e.uptime_fmt, e.os_version))
            .unwrap_or_else(|| "Gathering system telemetry...".into());

        // Hero Card
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                paint_score_ring(ui, score, p);
                ui.add_space(18.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("PC Health & Gaming Readiness")
                            .font(sora_font(20.0))
                            .color(p.text),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{opt_cnt} of {tot_cnt} core gaming optimizations active"
                        ))
                        .size(13.5)
                        .color(p.muted),
                    );
                    ui.label(RichText::new(uptime).size(12.0).color(p.muted));
                    ui.add_space(12.0);
                    ui.horizontal_wrapped(|ui| {
                        if gradient_button(
                            ui,
                            Some(Icon::Bolt),
                            "Optimize for Gaming",
                            205.0,
                            is_idle,
                            "Creates verified backup first, then applies selected safe gaming optimizations",
                        )
                        .clicked()
                        {
                            let opts = self.apply_opts.clone();
                            self.trigger_apply_opts(opts);
                        }
                        if studio_button(
                            ui,
                            "dash_undo",
                            Some(Icon::Restore),
                            "Review & Undo",
                            p.accent,
                            false,
                            148.0,
                            40.0,
                            is_idle,
                            p,
                            "Compare live settings against backup and selectively restore",
                        )
                        .clicked()
                        {
                            if let Some(prof) = self.profile.clone() {
                                self.spawn_job("Computing backup diff...", move |tx| {
                                    let _ = tx.send(WorkerMsg::UndoDiff(compute_undo_diff(&prof)));
                                });
                            }
                        }
                        if studio_button(
                            ui,
                            "dash_audit",
                            Some(Icon::Audit),
                            "Run Deep Audit",
                            p.primary,
                            false,
                            152.0,
                            40.0,
                            is_idle,
                            p,
                            "Run full read-only hardware, SMART, network & Event Log audit",
                        )
                        .clicked()
                        {
                            self.nav = NavView::Audit;
                            let admin = self.is_admin;
                            let prof = self.profile.clone();
                            self.spawn_job("Running deep system audit...", move |tx| {
                                let fresh = prof.unwrap_or_else(detect_laptop_profile);
                                let rep = execute_deep_audit(admin, &fresh);
                                let _ = tx.send(WorkerMsg::AuditDone(rep));
                            });
                        }
                    });
                });
            });
        });

        ui.add_space(16.0);

        // 4 Uniform Hardware Metric Cards
        let tel = self.telemetry.clone();
        let ext = self.extended.clone();
        ui.columns(4, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                let cpu_pct = tel.as_ref().map(|t| t.cpu_usage_pct).unwrap_or(0.0);
                let cores = tel
                    .as_ref()
                    .map(|t| format!("{} threads", t.cpu_cores))
                    .unwrap_or_default();
                let name = tel
                    .as_ref()
                    .map(|t| t.cpu_name.as_str())
                    .unwrap_or("Detecting...");
                ui.horizontal(|ui| {
                    paint_icon(ui, Icon::Hardware, 15.0, p.primary);
                    ui.label(RichText::new("CPU").strong().color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(cores).size(11.0).color(p.muted));
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{cpu_pct:.1}%"))
                        .font(sora_font(22.0))
                        .color(p.text),
                );
                ui.add_space(6.0);
                paint_bar(ui, cpu_pct / 100.0, p.primary, p);
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(RichText::new(name).size(11.0).color(p.muted)).truncate(),
                );
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                let gpu = tel.as_ref().and_then(|t| t.gpu.as_ref());
                let dxgi = self.dxgi_vram.as_ref();
                let temp_str = gpu
                    .and_then(|g| g.temp_c)
                    .map(|c| format!("{c:.0}°C"))
                    .or_else(|| dxgi.map(|d| format!("{} MB", d.used_mb)))
                    .unwrap_or_else(|| "Active".into());
                let vram_frac = gpu
                    .and_then(|g| g.vram_used_mb.zip(g.vram_total_mb))
                    .or_else(|| dxgi.map(|d| (d.used_mb, d.total_mb)))
                    .map(|(u, t)| if t > 0 { u as f32 / t as f32 } else { 0.0 })
                    .unwrap_or(0.0);
                let pstate = gpu
                    .map(|g| g.pstate.clone())
                    .or_else(|| dxgi.map(|d| format!("{:.1} GB", d.total_mb as f32 / 1024.0)))
                    .unwrap_or_else(|| "--".into());
                let gname = gpu
                    .map(|g| g.name.as_str())
                    .or_else(|| dxgi.map(|d| d.name.as_str()))
                    .or_else(|| self.profile.as_ref().map(|pr| pr.primary_gpu_name.as_str()))
                    .unwrap_or("Detecting...");
                ui.horizontal(|ui| {
                    paint_icon(ui, Icon::Gaming, 15.0, p.accent);
                    ui.label(RichText::new("GPU").strong().color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(pstate).size(11.0).color(p.accent));
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new(temp_str).font(sora_font(22.0)).color(p.text));
                ui.add_space(6.0);
                paint_bar(ui, vram_frac, p.accent, p);
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(RichText::new(gname).size(11.0).color(p.muted)).truncate(),
                );
            });

            card_frame(p).show(&mut cols[2], |ui| {
                ui.set_width(ui.available_width());
                let ram_pct = tel.as_ref().map(|t| t.ram_pct as f32).unwrap_or(0.0);
                let ram_str = tel
                    .as_ref()
                    .map(|t| format!("{:.1} / {:.1} GB", t.ram_used_gb, t.ram_total_gb))
                    .unwrap_or_else(|| "--".into());
                let procs = tel
                    .as_ref()
                    .map(|t| format!("{} procs", t.process_count))
                    .unwrap_or_default();
                ui.horizontal(|ui| {
                    paint_icon(ui, Icon::Ram, 15.0, p.success);
                    ui.label(RichText::new("Memory").strong().color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(procs).size(11.0).color(p.muted));
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!("{ram_pct:.0}%"))
                        .font(sora_font(22.0))
                        .color(p.text),
                );
                ui.add_space(6.0);
                paint_bar(ui, ram_pct / 100.0, p.success, p);
                ui.add_space(6.0);
                ui.label(RichText::new(ram_str).size(11.0).color(p.muted));
            });

            card_frame(p).show(&mut cols[3], |ui| {
                ui.set_width(ui.available_width());
                let drv = ext.as_ref().and_then(|e| e.drives.first());
                let used_pct = drv.map(|d| d.used_pct).unwrap_or(0);
                let free_str = drv
                    .map(|d| format!("{:.1} GB free", d.free_gb))
                    .unwrap_or_else(|| "--".into());
                let tot_str = drv
                    .map(|d| format!("{} • {:.0} GB total", d.mount, d.total_gb))
                    .unwrap_or_else(|| "System Drive".into());
                ui.horizontal(|ui| {
                    paint_icon(ui, Icon::Storage, 15.0, p.warning);
                    ui.label(RichText::new("System Disk").strong().color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{used_pct}%")).size(11.0).color(p.warning));
                    });
                });
                ui.add_space(6.0);
                ui.label(RichText::new(free_str).font(sora_font(22.0)).color(p.text));
                ui.add_space(6.0);
                paint_bar(ui, used_pct as f32 / 100.0, p.warning, p);
                ui.add_space(6.0);
                ui.label(RichText::new(tot_str).size(11.0).color(p.muted));
            });
        });

        ui.add_space(16.0);

        // Lower Split: Performance History + Gaming Mode & Action Log
        ui.columns(2, |cols| {
            card_frame(p).show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Performance History")
                            .font(sora_font(15.5))
                            .color(p.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("● RAM").size(11.5).color(p.success));
                        ui.add_space(8.0);
                        ui.label(RichText::new("● CPU").size(11.5).color(p.primary));
                    });
                });
                ui.add_space(10.0);
                let cpu_slice: Vec<f32> = self.cpu_history.iter().copied().collect();
                let ram_slice: Vec<f32> = self.ram_history.iter().copied().collect();
                paint_dual_chart(ui, &cpu_slice, &ram_slice, 195.0, p);
            });

            card_frame(p).show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Gaming Mode")
                            .font(sora_font(15.5))
                            .color(p.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.gaming_session.active {
                            badge_pill(ui, &format!("ACTIVE • {}", self.gaming_session.profile), p.success);
                        } else {
                            badge_pill(ui, "STANDBY", p.muted);
                        }
                    });
                });
                ui.add_space(6.0);
                let active = self.gaming_session.active;
                ui.label(
                    RichText::new(if active {
                        format!(
                            "Running {} profile (started {})",
                            self.gaming_session.profile,
                            self.gaming_session.started_at.as_deref().unwrap_or("now")
                        )
                    } else {
                        "Boosts AC power responsiveness & Windows Game Mode for your session."
                            .into()
                    })
                    .size(12.5)
                    .color(if active { p.success } else { p.muted }),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    for prof in ["Balanced", "Competitive", "Quality"] {
                        if ui
                            .selectable_value(&mut self.gaming_profile_choice, prof.into(), prof)
                            .clicked()
                        {
                            self.save_prefs(p);
                        }
                    }
                });
                ui.add_space(12.0);
                if active {
                    if studio_button(
                        ui,
                        "dash_gm_stop",
                        Some(Icon::Stop),
                        "Stop Gaming Mode",
                        p.danger,
                        true,
                        182.0,
                        38.0,
                        is_idle,
                        p,
                        "Restore previous Windows Game Mode & balanced AC EPP",
                    )
                    .clicked()
                    {
                        self.spawn_job("Stopping Gaming Mode...", |tx| {
                            let _ = tx.send(WorkerMsg::GamingSession(deactivate_gaming_mode()));
                        });
                    }
                } else if gradient_button(
                    ui,
                    Some(Icon::Gaming),
                    "Activate Gaming Mode",
                    205.0,
                    is_idle,
                    "Apply temporary Gaming Mode session profile",
                )
                .clicked()
                {
                    let pr = self.gaming_profile_choice.clone();
                    self.spawn_job("Activating Gaming Mode...", move |tx| {
                        let _ = tx.send(WorkerMsg::GamingSession(activate_gaming_mode(&pr, None)));
                    });
                }

                if let Some(ref rep) = self.last_report {
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Latest Action Report")
                                .size(12.0)
                                .strong()
                                .color(p.muted),
                        );
                        if rep.needs_reboot {
                            badge_pill(ui, "RESTART RECOMMENDED", p.warning);
                        }
                    });
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("dash_action_log")
                        .max_height(86.0)
                        .show(ui, |ui| {
                            for step in &rep.steps {
                                let col = match step.status.as_str() {
                                    "ok" => p.success,
                                    "warn" => p.warning,
                                    _ => p.danger,
                                };
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!(
                                            "• [{}] {}",
                                            step.category, step.message
                                        ))
                                        .size(11.5)
                                        .color(col),
                                    )
                                    .wrap(),
                                );
                            }
                        });
                }
            });
        });
    }

    fn render_monitor(&mut self, ui: &mut egui::Ui, p: Palette) {
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Live CPU & Memory Telemetry")
                    .font(sora_font(16.0))
                    .color(p.text),
            );
            ui.add_space(10.0);
            let cpu_slice: Vec<f32> = self.cpu_history.iter().copied().collect();
            let ram_slice: Vec<f32> = self.ram_history.iter().copied().collect();
            paint_dual_chart(ui, &cpu_slice, &ram_slice, 230.0, p);
        });
        ui.add_space(14.0);
        if let Some(ref ext) = self.extended {
            ui.columns(3, |cols| {
                card_frame(p).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Network Down").size(12.0).color(p.muted));
                    ui.label(
                        RichText::new(format!("{:.1} KB/s", ext.net_rx_kbs))
                            .font(sora_font(20.0))
                            .color(p.accent),
                    );
                });
                card_frame(p).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Network Up").size(12.0).color(p.muted));
                    ui.label(
                        RichText::new(format!("{:.1} KB/s", ext.net_tx_kbs))
                            .font(sora_font(20.0))
                            .color(p.primary),
                    );
                });
                card_frame(p).show(&mut cols[2], |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(&ext.component_temp_label)
                            .size(12.0)
                            .color(p.muted),
                    );
                    let t = ext
                        .component_temp_c
                        .map(|c| format!("{c:.1}°C"))
                        .unwrap_or_else(|| "Not exposed".into());
                    ui.label(RichText::new(t).font(sora_font(20.0)).color(p.warning));
                });
            });
        }
    }

    fn render_audit(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal(|ui| {
            if gradient_button(
                ui,
                Some(Icon::Audit),
                "Run Deep System Audit",
                215.0,
                is_idle,
                "Read-only check of power plan, GPU, RAM channels, SMART, network & Event Logs",
            )
            .clicked()
            {
                let admin = self.is_admin;
                let prof = self.profile.clone();
                self.spawn_job("Running deep audit...", move |tx| {
                    let fresh = prof.unwrap_or_else(detect_laptop_profile);
                    let _ = tx.send(WorkerMsg::AuditDone(execute_deep_audit(admin, &fresh)));
                });
            }
            if let Some(ref rep) = self.audit {
                if studio_button(
                    ui,
                    "audit_save",
                    Some(Icon::Folder),
                    "Save Report (.txt)",
                    p.success,
                    false,
                    160.0,
                    40.0,
                    true,
                    p,
                    "Export complete audit report text file",
                )
                .clicked()
                {
                    let dir = std::env::current_exe()
                        .ok()
                        .and_then(|x| x.parent().map(|d| d.to_path_buf()))
                        .unwrap_or_else(std::env::temp_dir);
                    let path = dir.join(format!(
                        "VoltOpt-Report_{}.txt",
                        Local::now().format("%Y-%m-%d_%H-%M-%S")
                    ));
                    match std::fs::write(&path, &rep.raw_report) {
                        Ok(()) => self.push_toast(
                            "Report Saved",
                            path.to_string_lossy().to_string(),
                            p.success,
                        ),
                        Err(e) => self.push_toast("Save Report Failed", e.to_string(), p.danger),
                    }
                }
            }
        });
        ui.add_space(14.0);
        if let Some(ref rep) = self.audit {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(&rep.computer_name)
                        .font(sora_font(17.0))
                        .color(p.text),
                );
                ui.label(RichText::new(&rep.os_summary).size(12.5).color(p.muted));
                ui.label(
                    RichText::new(&rep.hardware_summary)
                        .size(12.5)
                        .color(p.accent),
                );
                ui.add_space(12.0);
                if rep.findings.is_empty() {
                    badge_pill(ui, "ALL CHECKS OPTIMAL • 0 ISSUES", p.success);
                } else {
                    for f in &rep.findings {
                        let sev_up = f.severity.to_ascii_uppercase();
                        let col = match sev_up.as_str() {
                            "HIGH" | "CRITICAL" | "ERROR" => p.danger,
                            "WARN" | "WARNING" => p.warning,
                            "INFO" => p.accent,
                            _ => p.success,
                        };
                        ui.horizontal_wrapped(|ui| {
                            badge_pill(ui, &sev_up, col);
                            ui.label(
                                RichText::new(format!("{}: {}", f.category, f.message))
                                    .size(12.5)
                                    .color(p.text),
                            );
                        });
                        ui.add_space(4.0);
                    }
                }
            });
        } else {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(
                        "Click 'Run Deep System Audit' to inspect power plans, GPU, thermals, and Windows gaming bottlenecks.",
                    )
                    .color(p.muted),
                );
            });
        }
    }

    fn render_gaming(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if ui
                    .checkbox(
                        &mut self.auto_gaming_mode,
                        "Auto Gaming Mode (automatically activate when any detected game launches, restore on exit)",
                    )
                    .changed()
                {
                    self.save_prefs(p);
                }
            });
            if let Some(ref g) = self.auto_gaming_triggered_by {
                ui.label(
                    RichText::new(format!("● Auto-boosted for active game: {g}"))
                        .size(12.0)
                        .color(p.success),
                );
            }
        });
        ui.add_space(12.0);
        let mut save_err: Option<String> = None;
        let mut save_ok: Option<String> = None;
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Detected Games Library")
                        .font(sora_font(16.0))
                        .color(p.text),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if studio_button(
                        ui,
                        "games_rescan",
                        Some(Icon::Refresh),
                        "Rescan Games",
                        p.accent,
                        false,
                        136.0,
                        32.0,
                        is_idle,
                        p,
                        "Scan Steam and Epic Games manifests",
                    )
                    .clicked()
                    {
                        self.spawn_job("Scanning Steam & Epic Games...", |tx| {
                            let _ = tx.send(WorkerMsg::Games(detect_installed_games()));
                        });
                    }
                });
            });
            ui.add_space(10.0);
            if self.games.is_empty() {
                ui.label(
                    RichText::new("No Steam or Epic Games detected yet. Click Rescan Games.")
                        .color(p.muted),
                );
            } else {
                for game in &mut self.games {
                    let row_w = ui.available_width();
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.set_max_width((row_w - 250.0).max(160.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&game.name).strong().color(p.text),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&game.name);
                            badge_pill(ui, &game.launcher, p.accent);
                        },
                        |ui| {
                            for prof in ["Quality", "Competitive", "Balanced"] {
                                if ui.selectable_label(game.profile == prof, prof).clicked() {
                                    match save_game_profile(&game.id, prof) {
                                        Ok(()) => {
                                            game.profile = prof.into();
                                            save_ok = Some(format!("{}: {prof}", game.name));
                                        }
                                        Err(e) => save_err = Some(e),
                                    }
                                }
                            }
                        },
                    );
                    ui.separator();
                }
            }
        });
        if let Some(m) = save_ok {
            self.push_toast("Game Profile Saved", m, p.success);
        }
        if let Some(e) = save_err {
            self.push_toast("Save Profile Failed", e, p.danger);
        }
    }

    fn render_benchmarks(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label("Run Label:");
                ui.text_edit_singleline(&mut self.bench_label);
                if studio_button(
                    ui,
                    "bench_base",
                    Some(Icon::Benchmarks),
                    "Run Baseline",
                    p.accent,
                    false,
                    142.0,
                    40.0,
                    is_idle,
                    p,
                    "Record a baseline CPU / RAM / Disk benchmark before optimizing",
                )
                .clicked()
                {
                    let sys = Arc::clone(&self.sys);
                    let lbl = self.bench_label.clone();
                    self.spawn_job("Running Baseline CPU / RAM / Disk benchmark...", move |tx| {
                        let mut s = sys.lock().unwrap_or_else(|e| e.into_inner());
                        let _ =
                            tx.send(WorkerMsg::BenchDone(run_system_benchmark(&mut s, &lbl, true)));
                    });
                }
                if gradient_button(
                    ui,
                    Some(Icon::Bolt),
                    "Run Benchmark",
                    175.0,
                    is_idle,
                    "Run comparison benchmark (CPU compute, 256 MiB RAM copy, 32 MiB Disk R/W)",
                )
                .clicked()
                {
                    let sys = Arc::clone(&self.sys);
                    let lbl = self.bench_label.clone();
                    let is_base = self.benchmarks.is_empty();
                    self.spawn_job("Running CPU / RAM / Disk benchmark...", move |tx| {
                        let mut s = sys.lock().unwrap_or_else(|e| e.into_inner());
                        let _ = tx.send(WorkerMsg::BenchDone(run_system_benchmark(
                            &mut s, &lbl, is_base,
                        )));
                    });
                }
            });
        });
        ui.add_space(14.0);
        // Fixed indexing: load_benchmark_history() stores NEWEST at index 0!
        if self.benchmarks.len() >= 2 {
            let latest = &self.benchmarks[0];
            let base = self
                .benchmarks
                .iter()
                .rev()
                .find(|b| b.is_baseline)
                .unwrap_or(&self.benchmarks[self.benchmarks.len() - 1]);
            if base.id != latest.id {
                let pct = |new_v: f64, old_v: f64| -> f64 {
                    if old_v > 0.01 {
                        ((new_v - old_v) / old_v) * 100.0
                    } else {
                        0.0
                    }
                };
                let cpu_d = pct(latest.cpu_score as f64, base.cpu_score as f64);
                let ram_d = pct(latest.mem_mb_per_sec, base.mem_mb_per_sec);
                let dsk_d = pct(latest.disk_read_mb_s, base.disk_read_mb_s);
                card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(format!(
                            "Before vs. After ({} -> {})",
                            base.label, latest.label
                        ))
                        .font(sora_font(15.0))
                        .color(p.text),
                    );
                    ui.add_space(8.0);
                    ui.columns(3, |cols| {
                        for (i, (name, delta)) in [
                            ("CPU Score", cpu_d),
                            ("Memory Throughput", ram_d),
                            ("Disk Read", dsk_d),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let col = if delta >= 0.0 { p.success } else { p.danger };
                            cols[i].label(RichText::new(name).size(11.5).color(p.muted));
                            cols[i].label(
                                RichText::new(format!("{delta:+.1}%"))
                                    .font(sora_font(19.0))
                                    .color(col),
                            );
                        }
                    });
                });
                ui.add_space(12.0);
            }
        }
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Benchmark History (Newest First)")
                    .font(sora_font(15.5))
                    .color(p.text),
            );
            ui.add_space(8.0);
            if self.benchmarks.is_empty() {
                ui.label(
                    RichText::new(
                        "No benchmark runs yet. Click 'Run Baseline' before optimizing.",
                    )
                    .color(p.muted),
                );
            } else {
                for b in &self.benchmarks {
                    let row_w = ui.available_width();
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.set_max_width((row_w - 430.0).max(180.0));
                            ui.add(
                                egui::Label::new(RichText::new(&b.label).strong().color(p.text))
                                    .truncate(),
                            );
                            if b.is_baseline {
                                badge_pill(ui, "BASELINE", p.success);
                            }
                            ui.label(RichText::new(&b.timestamp).size(11.5).color(p.muted));
                        },
                        |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Disk R/W: {:.0}/{:.0} MB/s",
                                    b.disk_read_mb_s, b.disk_write_mb_s
                                ))
                                .size(12.0)
                                .color(p.warning),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format!("RAM: {:.0} MB/s", b.mem_mb_per_sec))
                                    .size(12.0)
                                    .color(p.success),
                            );
                            ui.add_space(10.0);
                            ui.label(
                                RichText::new(format!("CPU Score: {}", b.cpu_score))
                                    .strong()
                                    .color(p.accent),
                            );
                        },
                    );
                    ui.separator();
                }
            }
        });
    }

    fn render_tweaks(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut opts_changed = false;
            ui.horizontal_wrapped(|ui| {
                opts_changed |= ui.checkbox(&mut self.apply_opts.power_plan, "Power Plan").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.gpu_gaming, "GPU & Game Mode").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.memory, "Memory").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.network, "Network").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.bloat_and_errors, "Bloat & Telemetry").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.cool_mode, "Cool Mode").changed();
                opts_changed |= ui.checkbox(&mut self.apply_opts.disable_vbs, "Disable VBS (Caution)").changed();
            });
            if opts_changed {
                self.save_prefs(p);
            }
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if gradient_button(
                    ui,
                    Some(Icon::Bolt),
                    "Apply Selected Tweaks",
                    210.0,
                    is_idle,
                    "Verifies baseline backup first, then applies every checked category",
                )
                .clicked()
                {
                    let opts = self.apply_opts.clone();
                    self.trigger_apply_opts(opts);
                }
                if studio_button(
                    ui,
                    "tweaks_undo",
                    Some(Icon::Restore),
                    "Review & Undo",
                    p.accent,
                    false,
                    150.0,
                    40.0,
                    is_idle,
                    p,
                    "Compare live values with backup and selectively revert",
                )
                .clicked()
                {
                    if let Some(prof) = self.profile.clone() {
                        self.spawn_job("Computing undo diff...", move |tx| {
                            let _ = tx.send(WorkerMsg::UndoDiff(compute_undo_diff(&prof)));
                        });
                    }
                }
            });
            ui.add_space(10.0);
            if let Some(cat) = segmented_tabs(
                ui,
                "tweak_cats",
                &[
                    "All",
                    "CPU & Power",
                    "GPU & Gaming",
                    "Memory & SSD",
                    "Network",
                    "System & Bloat",
                    "Advanced",
                ],
                &self.tweak_category,
                p,
            ) {
                self.tweak_category = cat.into();
            }
        });

        ui.add_space(12.0);

        let mut toggle_req: Option<(String, bool)> = None;
        if let Some(ref tw) = self.tweaks {
            for item in tw
                .items
                .iter()
                .filter(|i| self.tweak_category == "All" || i.category == self.tweak_category)
            {
                card_frame(p).show(ui, |ui| {
                    let card_w = ui.available_width();
                    ui.set_width(card_w);
                    let left_max = (card_w - 72.0).max(200.0);
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.set_max_width(left_max);
                            ui.vertical(|ui| {
                                ui.set_max_width(left_max);
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(&item.label)
                                            .strong()
                                            .size(14.0)
                                            .color(p.text),
                                    );
                                    badge_pill(ui, &item.category, p.muted);
                                    let imp_col = match item.impact.as_str() {
                                        "High" => p.accent,
                                        "Thermal" => p.success,
                                        "Caution" => p.danger,
                                        _ => p.primary,
                                    };
                                    badge_pill(ui, &item.impact, imp_col);
                                    if item.needs_reboot {
                                        badge_pill(ui, "REBOOT", p.warning);
                                    }
                                });
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(&item.description).size(12.0).color(p.muted),
                                );
                                ui.add_space(3.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Current: {}  •  Recommended: {}",
                                        item.current, item.recommended
                                    ))
                                    .size(11.5)
                                    .color(if item.optimal { p.success } else { p.warning }),
                                );
                            });
                        },
                        |ui| {
                            let tip = if item.enabled {
                                format!("Disable {}", item.label)
                            } else {
                                format!("Enable {}", item.label)
                            };
                            if toggle_switch(ui, &item.id, item.enabled, is_idle, p)
                                .on_hover_text(tip)
                                .clicked()
                            {
                                toggle_req = Some((item.id.clone(), !item.enabled));
                            }
                        },
                    );
                });
                ui.add_space(8.0);
            }
        }

        if let Some((id, enable)) = toggle_req {
            if let Some(prof) = self.profile.clone() {
                let admin = self.is_admin;
                self.spawn_job(format!("Updating {id}..."), move |tx| {
                    let rep = toggle_single_setting(&id, enable, admin, &prof);
                    let _ = tx.send(WorkerMsg::ActionDone(format!("Updated {id}"), rep));
                });
            }
        }
    }

    fn render_ram(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal_wrapped(|ui| {
            if gradient_button(
                ui,
                Some(Icon::Refresh),
                "Refresh RAM Overview",
                205.0,
                is_idle,
                "Read live Windows memory pressure & top memory consumers",
            )
            .clicked()
            {
                self.refresh_ram();
            }
            if studio_button(
                ui,
                "ram_snap",
                Some(Icon::Check),
                "Record Before Snapshot",
                p.accent,
                false,
                195.0,
                40.0,
                self.ram_overview.is_some(),
                p,
                "Save current RAM usage so you can measure freed memory after closing apps",
            )
            .clicked()
            {
                if let Some(ref ov) = self.ram_overview {
                    self.ram_before_gb = Some(ov.used_gb);
                    self.push_toast(
                        "RAM Snapshot Recorded",
                        format!("{:.2} GB used ({}% pressure)", ov.used_gb, ov.pressure_pct),
                        p.accent,
                    );
                }
            }
        });
        ui.add_space(12.0);
        if let Some(ref ov) = self.ram_overview {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!(
                        "Used: {:.2} GB / {:.2} GB ({}% pressure) • Available: {:.2} GB • Cached: {:.2} GB",
                        ov.used_gb, ov.total_gb, ov.pressure_pct, ov.available_gb, ov.cached_gb
                    ))
                    .font(sora_font(14.5))
                    .color(p.text),
                );
                if let Some(before) = self.ram_before_gb {
                    let freed = before - ov.used_gb;
                    let col = if freed >= 0.0 { p.success } else { p.warning };
                    ui.label(
                        RichText::new(format!(
                            "Before snapshot: {before:.2} GB -> Now: {:.2} GB ({:+.2} GB freed)",
                            ov.used_gb, freed
                        ))
                        .size(12.0)
                        .color(col),
                    );
                }
                ui.add_space(8.0);
                paint_bar(ui, ov.pressure_pct as f32 / 100.0, p.success, p);
                ui.add_space(14.0);
                ui.label(
                    RichText::new("Top Memory Processes")
                        .strong()
                        .color(p.muted),
                );
                for proc in &ov.top_processes {
                    let row_w = ui.available_width();
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.set_max_width((row_w - 200.0).max(160.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&proc.name).strong().color(p.text),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&proc.name);
                            if proc.protected {
                                badge_pill(ui, "SYSTEM", p.muted);
                            }
                            ui.label(
                                RichText::new(format!("PID {}", proc.pid))
                                    .size(11.5)
                                    .color(p.muted),
                            );
                        },
                        |ui| {
                            if !proc.protected
                                && studio_button(
                                    ui,
                                    &format!("ram_close_{}", proc.pid),
                                    None,
                                    "Close App",
                                    p.danger,
                                    false,
                                    82.0,
                                    24.0,
                                    is_idle,
                                    p,
                                    "Ask confirmation before closing this user process",
                                )
                                .clicked()
                            {
                                self.confirm_action = Some(ConfirmAction::CloseProcess {
                                    pid: proc.pid,
                                    name: proc.name.clone(),
                                });
                            }
                            ui.label(
                                RichText::new(format!("{:.0} MB", proc.memory_mb)).color(p.accent),
                            );
                        },
                    );
                    ui.separator();
                }
            });
        }
    }

    fn render_startup(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        if studio_button(
            ui,
            "startup_ref",
            Some(Icon::Refresh),
            "Refresh Startup Items",
            p.accent,
            false,
            188.0,
            34.0,
            is_idle,
            p,
            "Re-read HKCU and HKLM Run startup entries",
        )
        .clicked()
        {
            self.refresh_startup();
        }
        ui.add_space(12.0);
        let mut toggle_req: Option<(String, bool)> = None;
        for item in &self.startup_items {
            card_frame(p).show(ui, |ui| {
                let card_w = ui.available_width();
                ui.set_width(card_w);
                let left_max = (card_w - 72.0).max(200.0);
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        ui.set_max_width(left_max);
                        ui.vertical(|ui| {
                            ui.set_max_width(left_max);
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&item.name).strong().color(p.text),
                                    )
                                    .truncate(),
                                );
                                badge_pill(ui, &item.scope_label, p.accent);
                            });
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&item.command).size(11.5).color(p.muted),
                                )
                                .truncate(),
                            )
                            .on_hover_text(&item.command);
                        });
                    },
                    |ui| {
                        if toggle_switch(ui, &item.id, item.enabled, is_idle, p)
                            .on_hover_text(if item.enabled {
                                "Disable startup item (reversible)"
                            } else {
                                "Re-enable startup item"
                            })
                            .clicked()
                        {
                            toggle_req = Some((item.id.clone(), !item.enabled));
                        }
                    },
                );
            });
            ui.add_space(6.0);
        }
        if let Some((id, en)) = toggle_req {
            self.spawn_job("Updating startup item...", move |tx| {
                let _ = tx.send(WorkerMsg::StartupToggled(toggle_startup_item(&id, en)));
            });
        }
    }

    fn render_cleaner(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal_wrapped(|ui| {
            if studio_button(
                ui,
                "clean_scan",
                Some(Icon::Refresh),
                "Rescan Junk",
                p.accent,
                false,
                136.0,
                40.0,
                is_idle,
                p,
                "Dry-run scan temp folders & browser caches without deleting anything",
            )
            .clicked()
            {
                self.scan_junk();
            }
            let can_clean = is_idle
                && self.clean_scan.as_ref().is_some_and(|r| r.total_files > 0)
                && !self.clean_selected.is_empty();
            if studio_button(
                ui,
                "clean_run",
                Some(Icon::Trash),
                "Clean Selected Junk",
                p.danger,
                true,
                190.0,
                40.0,
                can_clean,
                p,
                "Asks confirmation before deleting checked temp & cache categories",
            )
            .clicked()
            {
                let cats: Vec<String> = self.clean_selected.iter().cloned().collect();
                let count = self
                    .clean_scan
                    .as_ref()
                    .map(|r| {
                        r.categories
                            .iter()
                            .filter(|c| self.clean_selected.contains(&c.id))
                            .map(|c| c.file_count)
                            .sum()
                    })
                    .unwrap_or(0);
                self.confirm_action = Some(ConfirmAction::CleanJunk {
                    categories: cats,
                    count,
                });
            }
        });
        ui.add_space(12.0);
        if let Some(ref res) = self.clean_result {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(&res.message).size(12.5).color(p.success));
            });
            ui.add_space(8.0);
        }
        if let Some(ref rep) = self.clean_scan {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!(
                        "Reclaimable: {} ({} files)",
                        rep.total_fmt, rep.total_files
                    ))
                    .font(sora_font(16.0))
                    .color(p.accent),
                );
                ui.add_space(10.0);
                paint_table_header(
                    ui,
                    &[("Category", 0.56), ("Files", 0.22), ("Size", 0.22)],
                    p,
                );
                ui.add_space(6.0);
                for cat in &rep.categories {
                    let mut checked = self.clean_selected.contains(&cat.id);
                    if ui
                        .checkbox(
                            &mut checked,
                            format!("{} — {} ({} files)", cat.label, cat.total_fmt, cat.file_count),
                        )
                        .changed()
                    {
                        if checked {
                            self.clean_selected.insert(cat.id.clone());
                        } else {
                            self.clean_selected.remove(&cat.id);
                        }
                    }
                }
            });
        }
    }

    fn render_processes(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.proc_search)
                    .hint_text("Filter processes by name or PID..."),
            );
            if studio_button(
                ui,
                "proc_ref",
                Some(Icon::Refresh),
                "Refresh",
                p.accent,
                false,
                104.0,
                30.0,
                is_idle,
                p,
                "Refresh live process list",
            )
            .clicked()
            {
                self.refresh_processes();
            }
        });
        ui.add_space(10.0);
        let q = self.proc_search.to_lowercase();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            for proc in self
                .processes
                .iter()
                .filter(|pr| {
                    q.is_empty()
                        || pr.name.to_lowercase().contains(&q)
                        || pr.pid.to_string().contains(&q)
                })
                .take(80)
            {
                let row_w = ui.available_width();
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        ui.set_max_width((row_w - 280.0).max(160.0));
                        ui.add(
                            egui::Label::new(RichText::new(&proc.name).strong().color(p.text))
                                .truncate(),
                        )
                        .on_hover_text(&proc.name);
                        if proc.protected {
                            badge_pill(ui, "SYSTEM", p.muted);
                        } else if proc.high_resource {
                            badge_pill(ui, "HIGH", p.warning);
                        }
                        ui.label(
                            RichText::new(format!("PID {}", proc.pid))
                                .size(11.0)
                                .color(p.muted),
                        );
                    },
                    |ui| {
                        if !proc.protected
                            && studio_button(
                                ui,
                                &format!("proc_kill_{}", proc.pid),
                                None,
                                "End Task",
                                p.danger,
                                false,
                                78.0,
                                24.0,
                                is_idle,
                                p,
                                "Ask confirmation before closing process",
                            )
                            .clicked()
                        {
                            self.confirm_action = Some(ConfirmAction::CloseProcess {
                                pid: proc.pid,
                                name: proc.name.clone(),
                            });
                        }
                        ui.label(
                            RichText::new(format!("{:.1}% CPU", proc.cpu_pct))
                                .size(11.5)
                                .color(p.warning),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("{:.0} MB", proc.memory_mb)).color(p.accent),
                        );
                    },
                );
                ui.separator();
            }
        });
    }

    fn render_hardware(&mut self, ui: &mut egui::Ui, p: Palette) {
        if let Some(ref pr) = self.profile {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!("{} {}", pr.manufacturer, pr.model))
                        .font(sora_font(18.0))
                        .color(p.text),
                );
                ui.add_space(8.0);
                ui.label(format!(
                    "CPU: {} ({} cores / {} threads)",
                    pr.cpu_name, pr.physical_cores, pr.logical_threads
                ));
                ui.label(format!(
                    "RAM: {:.1} GB ({}, {} MHz)",
                    pr.ram_total_gb, pr.ram_channels, pr.ram_speed_mhz
                ));
                ui.label(format!(
                    "Display: {} @ {} Hz",
                    pr.display_resolution, pr.display_refresh_hz
                ));
                ui.label(format!(
                    "Network: {} ({})",
                    pr.active_net_name, pr.active_net_type
                ));
                ui.add_space(10.0);
                ui.label(RichText::new("Detected GPUs").strong().color(p.accent));
                for g in &pr.gpus {
                    ui.label(format!(
                        "• {} ({}) — {:.1} GB VRAM • Driver {}",
                        g.name, g.vendor, g.vram_gb, g.driver
                    ));
                }
            });
        }
    }

    fn render_network(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal_wrapped(|ui| {
            if gradient_button(
                ui,
                Some(Icon::Network),
                "Run Native ICMP Ping",
                215.0,
                is_idle,
                "Measure ping, jitter & packet loss directly via Win32 IcmpSendEcho (zero PowerShell)",
            )
            .clicked()
            {
                self.spawn_job("Pinging DNS servers via Win32 ICMP...", |tx| {
                    let _ = tx.send(WorkerMsg::PingResults(run_native_ping_diagnostics()));
                });
            }
            if studio_button(
                ui,
                "net_flush_dns",
                Some(Icon::Refresh),
                "Flush DNS Cache",
                p.accent,
                false,
                160.0,
                40.0,
                is_idle,
                p,
                "Clear Windows DNS resolver cache (ipconfig /flushdns)",
            )
            .clicked()
            {
                match launch_win_tool("flush_dns") {
                    Ok(m) => self.push_toast("DNS Cache Flushed", m, p.success),
                    Err(e) => self.push_toast("Flush DNS Failed", e, p.danger),
                }
            }
        });
        ui.add_space(12.0);
        for res in &self.ping_results {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&res.label).strong().color(p.text));
                    ui.label(RichText::new(&res.target).size(12.0).color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Loss: {}%", res.loss_pct)).color(
                                if res.loss_pct == 0 {
                                    p.success
                                } else {
                                    p.danger
                                },
                            ),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!("Jitter: {:.1} ms", res.jitter_ms))
                                .color(p.warning),
                        );
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(format!("Avg: {:.1} ms", res.avg_ms))
                                .strong()
                                .color(p.accent),
                        );
                    });
                });
            });
            ui.add_space(6.0);
        }
    }

    fn render_storage(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.storage_path)
                    .desired_width(360.0)
                    .hint_text("Enter folder path (e.g. C:\\Users)"),
            );
            if gradient_button(
                ui,
                Some(Icon::Storage),
                "Analyze Folder",
                165.0,
                is_idle,
                "Scan recursive folder sizes (safely skips symlinks & reparse points)",
            )
            .clicked()
            {
                let path = self.storage_path.clone();
                self.spawn_job("Analyzing folder sizes...", move |tx| {
                    let _ = tx.send(WorkerMsg::DiskReport(analyze_folder(&path)));
                });
            }
        });
        ui.add_space(12.0);
        let mut drill: Option<String> = None;
        if let Some(ref rep) = self.disk_report {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "{} — {} ({} files)",
                            rep.path, rep.total_fmt, rep.total_files
                        ))
                        .strong()
                        .color(p.text),
                    );
                    if let Some(ref parent) = rep.parent_path {
                        if ui.small_button("⬆ Up").clicked() {
                            drill = Some(parent.clone());
                        }
                    }
                });
                ui.add_space(8.0);
                for node in &rep.entries {
                    let row_w = ui.available_width();
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            ui.set_max_width((row_w - 110.0).max(160.0));
                            if node.is_dir {
                                if ui.link(&node.name).on_hover_text(&node.full_path).clicked() {
                                    drill = Some(node.full_path.clone());
                                }
                            } else {
                                ui.add(egui::Label::new(&node.name).truncate())
                                    .on_hover_text(&node.full_path);
                            }
                        },
                        |ui| {
                            ui.label(
                                RichText::new(&node.size_fmt)
                                    .strong()
                                    .color(p.accent),
                            );
                        },
                    );
                    paint_bar(ui, node.pct / 100.0, p.primary, p);
                    ui.add_space(4.0);
                }
            });
        }
        if let Some(next_path) = drill {
            self.spawn_job("Analyzing folder...", move |tx| {
                let _ = tx.send(WorkerMsg::DiskReport(analyze_folder(&next_path)));
            });
        }
    }

    fn render_security(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal_wrapped(|ui| {
            if studio_button(
                ui,
                "sec_refresh",
                Some(Icon::Refresh),
                "Refresh Security",
                p.accent,
                false,
                156.0,
                38.0,
                is_idle,
                p,
                "Query Microsoft Defender, Firewall, Secure Boot & Windows Update",
            )
            .clicked()
            {
                self.spawn_job("Checking Windows Security...", |tx| {
                    let _ = tx.send(WorkerMsg::Security(get_security_overview()));
                });
            }
            if studio_button(
                ui,
                "sec_update",
                Some(Icon::Shield),
                "Update Defender Signatures",
                p.success,
                false,
                225.0,
                38.0,
                is_idle,
                p,
                "Download latest Microsoft Defender virus definitions",
            )
            .clicked()
            {
                self.spawn_job("Updating Defender definitions...", |tx| {
                    let _ = tx.send(WorkerMsg::DefenderResult(run_defender_cmd("update_defs")));
                });
            }
            if gradient_button(
                ui,
                Some(Icon::Security),
                "Quick Defender Scan",
                195.0,
                is_idle,
                "Run Microsoft Defender QuickScan",
            )
            .clicked()
            {
                self.spawn_job("Running Defender Quick Scan...", |tx| {
                    let _ = tx.send(WorkerMsg::DefenderResult(run_defender_cmd("quick_scan")));
                });
            }
        });
        ui.add_space(12.0);
        if let Some(ref s) = self.security {
            card_frame(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(ref err) = s.probe_error {
                    ui.horizontal_wrapped(|ui| {
                        badge_pill(ui, "PROBE ERROR", p.warning);
                        ui.label(RichText::new(err).size(12.0).color(p.warning));
                    });
                    ui.add_space(8.0);
                }

                let tri_row = |ui: &mut egui::Ui, label: &str, val: Option<bool>, on: &str, off: &str| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).strong().color(p.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            match val {
                                Some(true) => badge_pill(ui, on, p.success),
                                Some(false) => badge_pill(ui, off, p.danger),
                                None => badge_pill(ui, "UNKNOWN (QUERY UNAVAILABLE)", p.warning),
                            }
                        });
                    });
                    ui.add_space(4.0);
                };

                tri_row(ui, "Microsoft Defender Antivirus", s.defender_enabled, "ENABLED", "DISABLED");
                tri_row(ui, "Real-Time Protection", s.realtime_protection, "ACTIVE", "OFF");
                tri_row(ui, "UEFI Secure Boot", s.secure_boot, "ENABLED", "DISABLED");
                tri_row(ui, "Firewall — Domain Profile", s.firewall_domain, "ON", "OFF");
                tri_row(ui, "Firewall — Private Profile", s.firewall_private, "ON", "OFF");
                tri_row(ui, "Firewall — Public Profile", s.firewall_public, "ON", "OFF");

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Definition Age").strong().color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let txt = if s.signature_age_days >= 0 {
                            format!("{} day(s)", s.signature_age_days)
                        } else {
                            "Unknown".into()
                        };
                        ui.label(RichText::new(txt).color(p.accent));
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Windows Update Service").strong().color(p.text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        badge_pill(ui, &s.windows_update_service, p.accent);
                    });
                });
            });
        }
    }

    fn render_drivers(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.driver_search)
                    .hint_text("Search signed drivers..."),
            );
            if studio_button(
                ui,
                "drv_ref",
                Some(Icon::Refresh),
                "Refresh",
                p.accent,
                false,
                104.0,
                30.0,
                is_idle,
                p,
                "Query installed Windows signed drivers",
            )
            .clicked()
            {
                self.spawn_job("Loading signed drivers...", |tx| {
                    let _ = tx.send(WorkerMsg::Drivers(get_signed_drivers()));
                });
            }
        });
        ui.add_space(10.0);
        let q = self.driver_search.to_lowercase();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            paint_table_header(
                ui,
                &[("Class & Driver Name", 0.58), ("Manufacturer", 0.24), ("Version", 0.18)],
                p,
            );
            ui.add_space(6.0);
            for d in self
                .drivers
                .iter()
                .filter(|dr| {
                    q.is_empty()
                        || dr.device_name.to_lowercase().contains(&q)
                        || dr.manufacturer.to_lowercase().contains(&q)
                })
                .take(80)
            {
                let row_w = ui.available_width();
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        ui.set_max_width((row_w - 280.0).max(180.0));
                        badge_pill(ui, &d.device_class, p.muted);
                        ui.add(
                            egui::Label::new(
                                RichText::new(&d.device_name).strong().color(p.text),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&d.device_name);
                    },
                    |ui| {
                        ui.label(RichText::new(&d.version).color(p.accent));
                        ui.add(
                            egui::Label::new(
                                RichText::new(&d.manufacturer).size(11.5).color(p.muted),
                            )
                            .truncate(),
                        );
                    },
                );
                ui.separator();
            }
        });
    }

    fn render_restore(&mut self, ui: &mut egui::Ui, p: Palette) {
        let is_idle = self.busy.is_none();
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("VoltOpt Configuration Backup")
                    .font(sora_font(15.5))
                    .color(p.text),
            );
            ui.add_space(6.0);
            ui.label(format!(
                "Verified Snapshot: {} ({})",
                if self.backup_info.exists { "Available" } else { "Not yet saved" },
                self.backup_info.path
            ));
            if let Some(ref ts) = self.backup_info.created_at {
                ui.label(
                    RichText::new(format!(
                        "Captured: {ts} • {} adapter(s), {} service(s)",
                        self.backup_info.adapters_count, self.backup_info.services_count
                    ))
                    .size(12.0)
                    .color(p.muted),
                );
            }
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if gradient_button(
                    ui,
                    Some(Icon::Shield),
                    "Create Backup Snapshot",
                    215.0,
                    is_idle,
                    "Atomically capture and verify all baseline system settings to backup.json",
                )
                .clicked()
                {
                    if let Some(prof) = self.profile.clone() {
                        self.spawn_job("Saving & verifying backup snapshot...", move |tx| {
                            let _ = tx.send(WorkerMsg::BackupUpdated(save_backup_snapshot(
                                &prof, true,
                            )));
                        });
                    }
                }
                if studio_button(
                    ui,
                    "bk_export",
                    Some(Icon::Folder),
                    "Export Backup Copy",
                    p.accent,
                    false,
                    170.0,
                    40.0,
                    self.backup_info.exists,
                    p,
                    "Export verified backup JSON copy alongside the app",
                )
                .clicked()
                {
                    match export_backup_copy() {
                        Ok(path) => self.push_toast("Backup Exported", path, p.success),
                        Err(e) => self.push_toast("Export Failed", e, p.danger),
                    }
                }
                if studio_button(
                    ui,
                    "bk_diff",
                    Some(Icon::Restore),
                    "Review & Undo",
                    p.warning,
                    false,
                    150.0,
                    40.0,
                    is_idle,
                    p,
                    "Inspect live vs. backup diff and selectively restore",
                )
                .clicked()
                {
                    if let Some(prof) = self.profile.clone() {
                        self.spawn_job("Computing backup diff...", move |tx| {
                            let _ = tx.send(WorkerMsg::UndoDiff(compute_undo_diff(&prof)));
                        });
                    }
                }
            });
        });
        ui.add_space(12.0);
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Windows System Restore Points")
                    .font(sora_font(15.5))
                    .color(p.text),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.restore_desc)
                        .desired_width(300.0)
                        .hint_text("Restore point description..."),
                );
                if studio_button(
                    ui,
                    "rp_create",
                    Some(Icon::Shield),
                    "Create Restore Point",
                    p.success,
                    false,
                    176.0,
                    34.0,
                    is_idle,
                    p,
                    "Create a Windows System Restore Point (requires Administrator)",
                )
                .clicked()
                {
                    let desc = self.restore_desc.clone();
                    let admin = self.is_admin;
                    self.spawn_job("Creating Windows Restore Point...", move |tx| {
                        let _ = tx.send(WorkerMsg::RestoreCreated(create_win_restore_point(
                            &desc, admin,
                        )));
                    });
                }
                if studio_button(
                    ui,
                    "rp_ref",
                    Some(Icon::Refresh),
                    "Refresh",
                    p.accent,
                    false,
                    104.0,
                    34.0,
                    is_idle,
                    p,
                    "Refresh existing Windows Restore Points",
                )
                .clicked()
                {
                    self.refresh_restore_points();
                }
            });
            ui.add_space(8.0);
            if self.restore_points.is_empty() {
                ui.label(
                    RichText::new("No restore points returned (Administrator may be required).")
                        .size(12.0)
                        .color(p.muted),
                );
            } else {
                for rp in &self.restore_points {
                    ui.label(format!(
                        "#{} • {} ({})",
                        rp.sequence_number, rp.description, rp.created_at
                    ));
                }
            }
        });
    }

    fn render_tools(&mut self, ui: &mut egui::Ui, p: Palette) {
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Quick Windows Utilities")
                    .font(sora_font(16.0))
                    .color(p.text),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                for (id, label, tip) in [
                    ("taskmgr", "Task Manager", "Launch Windows Task Manager"),
                    ("resmon", "Resource Monitor", "Inspect live CPU, disk & network I/O"),
                    ("devmgmt", "Device Manager", "Inspect hardware devices & drivers"),
                    ("cleanmgr", "Disk Cleanup", "Launch built-in Windows Disk Cleanup"),
                    ("dxdiag", "DirectX Diagnostic", "Run DirectX & GPU diagnostics (dxdiag)"),
                    ("msconfig", "System Config", "Open Windows System Configuration (msconfig)"),
                    ("services", "Windows Services", "Manage Windows background services"),
                    ("eventvwr", "Event Viewer", "Inspect Windows System & App event logs"),
                    ("powercfg", "Power Options", "Open Windows Power Plans control panel"),
                    ("display", "Display Settings", "Configure refresh rate, HDR & resolution"),
                    ("graphics", "Graphics Settings", "Configure per-app GPU preference"),
                    ("game_mode", "Windows Game Mode", "Open Windows Game Mode settings"),
                    ("storage_sense", "Storage Sense", "Open Windows Storage Sense settings"),
                    ("windows_update", "Windows Update", "Check Windows Update status"),
                    ("windows_security", "Windows Security", "Open Windows Security Center"),
                    ("control", "Control Panel", "Open classic Windows Control Panel"),
                ] {
                    if studio_button(
                        ui,
                        &format!("tool_{id}"),
                        Some(Icon::Tools),
                        label,
                        p.accent,
                        false,
                        182.0,
                        38.0,
                        true,
                        p,
                        tip,
                    )
                    .clicked()
                    {
                        match launch_win_tool(id) {
                            Ok(m) => self.push_toast("Launched Tool", m, p.accent),
                            Err(e) => self.push_toast("Launch Failed", e, p.danger),
                        }
                    }
                }
            });
        });
    }

    fn render_settings(&mut self, ui: &mut egui::Ui, p: Palette) {
        card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("Appearance & Hardware Guide")
                    .font(sora_font(16.0))
                    .color(p.text),
            );
            ui.add_space(8.0);
            let (batt_pct, on_ac) = self.power_status;
            let pwr_str = match batt_pct {
                Some(pct) => format!("{}% ({})", pct, if on_ac { "AC Power" } else { "Battery" }),
                None => "AC Power (Desktop)".into(),
            };
            ui.label(format!("Power Status: {pwr_str}"));
            ui.add_space(8.0);
            if ui.checkbox(&mut self.dark_mode, "Dark Graphite Theme").changed() {
                self.save_prefs(p);
            }
            if ui
                .checkbox(
                    &mut self.auto_gaming_mode,
                    "Auto Gaming Mode (watch game launches & restore on exit)",
                )
                .changed()
            {
                self.save_prefs(p);
            }
            ui.add_space(12.0);
            for sec in &self.guide {
                ui.label(RichText::new(&sec.title).strong().color(p.accent));
                for tip in &sec.tips {
                    ui.label(RichText::new(format!("• {tip}")).size(12.5).color(p.muted));
                }
                ui.add_space(8.0);
            }
        });
    }

    fn render_confirm_modal(&mut self, ctx: &egui::Context, p: Palette) {
        let Some(action) = self.confirm_action.clone() else {
            return;
        };
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("confirm_backdrop"))
            .fixed_pos(screen.min)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let r = ui.allocate_response(screen.size(), egui::Sense::click());
                ui.painter()
                    .rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(195));
                if r.clicked() {
                    close = true;
                }
            });

        let (title, body, confirm_label) = match &action {
            ConfirmAction::CloseProcess { pid, name } => (
                "Confirm Close Process",
                format!("Terminate '{name}' (PID {pid})? Unsaved work inside that app may be lost."),
                "Terminate Process",
            ),
            ConfirmAction::CleanJunk { categories, count } => (
                "Confirm Delete Junk Files",
                format!(
                    "Permanently delete up to {count} temporary/cache file(s) across {} selected category(ies)? Active locked files are skipped safely.",
                    categories.len()
                ),
                "Delete Junk Files",
            ),
            ConfirmAction::ApplyWithVbs(_) => (
                "Confirm Disable VBS / Hypervisor",
                "Disabling VBS boosts gaming FPS (+5-12%) after reboot, but pauses WSL2, Hyper-V, and Memory Integrity until reverted in Backup & Restore. Continue?".to_string(),
                "Confirm & Apply",
            ),
        };

        egui::Area::new(egui::Id::unique("confirm_modal"))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.5, p.danger))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(22))
                    .shadow(Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(130),
                    })
                    .show(ui, |ui| {
                        ui.set_width((screen.width() - 120.0).clamp(380.0, 520.0));
                        ui.horizontal(|ui| {
                            paint_icon(ui, Icon::Warn, 20.0, p.danger);
                            ui.label(RichText::new(title).font(sora_font(17.0)).color(p.text));
                        });
                        ui.add_space(10.0);
                        ui.label(RichText::new(body).size(13.0).color(p.muted));
                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            if studio_button(
                                ui,
                                "confirm_ok",
                                Some(Icon::Check),
                                confirm_label,
                                p.danger,
                                true,
                                170.0,
                                36.0,
                                true,
                                p,
                                "",
                            )
                            .clicked()
                            {
                                match action.clone() {
                                    ConfirmAction::CloseProcess { pid, .. } => {
                                        let sys = Arc::clone(&self.sys);
                                        self.spawn_job(format!("Closing PID {pid}..."), move |tx| {
                                            let mut s =
                                                sys.lock().unwrap_or_else(|e| e.into_inner());
                                            let _ = tx.send(WorkerMsg::ProcessClosed(
                                                close_user_process(&mut s, pid),
                                            ));
                                        });
                                    }
                                    ConfirmAction::CleanJunk { categories, .. } => {
                                        self.spawn_job("Cleaning selected junk...", move |tx| {
                                            let _ = tx.send(WorkerMsg::CleanDone(
                                                clean_junk_categories(categories),
                                            ));
                                        });
                                    }
                                    ConfirmAction::ApplyWithVbs(opts) => {
                                        self.execute_apply_opts(opts);
                                    }
                                }
                                close = true;
                            }
                            ui.add_space(8.0);
                            if studio_button(
                                ui,
                                "confirm_cancel",
                                None,
                                "Cancel",
                                p.muted,
                                false,
                                100.0,
                                36.0,
                                true,
                                p,
                                "",
                            )
                            .clicked()
                            {
                                close = true;
                            }
                        });
                    });
            });

        if close {
            self.confirm_action = None;
        }
    }

    fn render_undo_modal(&mut self, ctx: &egui::Context, p: Palette) {
        let Some(diff) = self.undo_diff.clone() else {
            return;
        };
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("undo_backdrop"))
            .fixed_pos(screen.min)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let r = ui.allocate_response(screen.size(), egui::Sense::click());
                ui.painter()
                    .rect_filled(screen, CornerRadius::ZERO, Color32::from_black_alpha(190));
                if r.clicked() {
                    close = true;
                }
            });

        egui::Area::new(egui::Id::unique("undo_modal"))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.5, p.border))
                    .corner_radius(CornerRadius::same(16))
                    .inner_margin(Margin::same(20))
                    .show(ui, |ui| {
                        ui.set_width((screen.width() - 100.0).clamp(460.0, 700.0));
                        ui.label(
                            RichText::new("Review & Undo Optimizations")
                                .font(sora_font(18.0))
                                .color(p.text),
                        );
                        ui.add_space(4.0);
                        if !diff.has_backup {
                            ui.label(
                                RichText::new("No VoltOpt backup snapshot found yet.")
                                    .color(p.warning),
                            );
                        } else {
                            if diff.external_changed_count > 0 {
                                ui.label(
                                    RichText::new(format!(
                                        "{} external change(s) detected and unchecked by default so Windows Update / OEM changes are preserved.",
                                        diff.external_changed_count
                                    ))
                                    .size(12.0)
                                    .color(p.warning),
                                );
                                ui.add_space(6.0);
                            }
                            egui::ScrollArea::vertical()
                                .max_height(320.0)
                                .show(ui, |ui| {
                                    for item in diff.items.iter().filter(|i| i.status != "unchanged")
                                    {
                                        let mut sel = self.undo_selected.contains(&item.key);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .checkbox(
                                                    &mut sel,
                                                    format!(
                                                        "{} ({} -> {})",
                                                        item.label,
                                                        item.current_value,
                                                        item.backup_value
                                                    ),
                                                )
                                                .changed()
                                            {
                                                if sel {
                                                    self.undo_selected.insert(item.key.clone());
                                                } else {
                                                    self.undo_selected.remove(&item.key);
                                                }
                                            }
                                            badge_pill(
                                                ui,
                                                if item.status == "external" {
                                                    "EXTERNAL"
                                                } else {
                                                    "VOLTOPT"
                                                },
                                                if item.status == "external" {
                                                    p.warning
                                                } else {
                                                    p.success
                                                },
                                            );
                                        });
                                    }
                                });
                        }
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if diff.has_backup
                                && gradient_button(
                                    ui,
                                    Some(Icon::Restore),
                                    &format!("Restore Selected ({})", self.undo_selected.len()),
                                    205.0,
                                    !self.undo_selected.is_empty(),
                                    "Restore each selected setting and verify every operation result",
                                )
                                .clicked()
                            {
                                let keys: Vec<String> =
                                    self.undo_selected.iter().cloned().collect();
                                let admin = self.is_admin;
                                self.spawn_job("Restoring backup values...", move |tx| {
                                    let rep = undo_gaming_optimizations(admin, Some(keys));
                                    let _ = tx.send(WorkerMsg::ActionDone("Undo Complete".into(), rep));
                                });
                                close = true;
                            }
                            if studio_button(
                                ui,
                                "undo_close",
                                None,
                                "Close",
                                p.muted,
                                false,
                                96.0,
                                40.0,
                                true,
                                p,
                                "",
                            )
                            .clicked()
                            {
                                close = true;
                            }
                        });
                    });
            });

        if close {
            self.undo_diff = None;
        }
    }
}

fn main() -> eframe::Result<()> {
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("VoltOpt {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "VoltOpt {} — Pure Rust Native Windows PC & Gaming Optimizer",
                    env!("CARGO_PKG_VERSION")
                );
                println!("Usage: voltopt-native.exe [--help | --version]");
                return Ok(());
            }
            _ => {}
        }
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("VoltOpt — Windows PC & Gaming Optimizer")
        .with_decorations(false)
        .with_inner_size([1260.0, 820.0])
        .with_min_inner_size([960.0, 640.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    eframe::run_native(
        "VoltOpt",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(VoltOptApp::new(cc)))),
    )
}

#[cfg(test)]
mod native_ui_tests {
    use super::*;

    #[test]
    fn prefs_roundtrip_sanitization_and_corrupt_recovery() {
        let dir = std::env::temp_dir().join(format!("voltopt_prefs_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("prefs.json");

        let prefs = VoltOptPrefs {
            dark_mode: false,
            gaming_profile_choice: "Quality".into(),
            auto_gaming_mode: true,
            ..Default::default()
        };
        prefs.save_to_path(&p).expect("save prefs");

        let loaded = VoltOptPrefs::load_from_path(&p);
        assert!(!loaded.dark_mode);
        assert_eq!(loaded.gaming_profile_choice, "Quality");
        assert!(loaded.auto_gaming_mode);

        // Invalid gaming profile sanitizes back to Competitive
        let bad = VoltOptPrefs {
            gaming_profile_choice: "UltraHacked".into(),
            ..Default::default()
        };
        assert_eq!(bad.sanitized().gaming_profile_choice, "Competitive");

        // Corrupt JSON recovers safely to defaults
        std::fs::write(&p, "{ broken json !!!").unwrap();
        let rec = VoltOptPrefs::load_from_path(&p);
        assert!(rec.dark_mode);
        assert_eq!(rec.gaming_profile_choice, "Competitive");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
