// VoltOpt v3.0 — 20-Page Premium Windows PC & Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

const invoke = window.__TAURI__?.core?.invoke;

const state = {
  isAdmin: false,
  profile: null,
  tweaks: [],
  activeCategory: "All",
  cpuHist: [],
  ramHist: [],
  netHist: [],
  pollMs: 2500,
  pollTimer: null,
  lastAuditText: "",
  ramBeforeGb: null,
  stParent: null,
  cleanSelected: new Set(["user-temp", "win-temp", "recycle-bin", "chrome", "edge", "brave", "dumps"]),
  allProcesses: [],
  diffReport: null,
  auditSel: new Set(),
  modalSel: new Set(),
};

function $(id) { return document.getElementById(id); }
function esc(s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;"); }

function showToast(msg, type = "ok") {
  const c = $("toast-container");
  const el = document.createElement("div");
  el.className = `toast ${type}`;
  el.textContent = msg;
  c.appendChild(el);
  setTimeout(() => { el.style.opacity = "0"; setTimeout(() => el.remove(), 220); }, 3200);
}

function appendLog(status, cat, msg) {
  const box = $("action-log");
  if (!box) return;
  const line = document.createElement("div");
  line.className = `log-line ${status}`;
  line.textContent = `[${new Date().toLocaleTimeString()}] [${cat}] ${msg}`;
  box.appendChild(line);
  box.scrollTop = box.scrollHeight;
}

function setBtnLoading(id, loading, text) {
  const btn = $(id);
  if (!btn) return;
  const sp = btn.querySelector(".spinner");
  const lb = btn.querySelector(".btn-label");
  if (loading) {
    btn.disabled = true;
    if (!btn.dataset.orig && lb) btn.dataset.orig = lb.textContent;
    if (sp) sp.classList.remove("hidden");
    if (lb && text) lb.textContent = text;
  } else {
    btn.disabled = false;
    if (sp) sp.classList.add("hidden");
    if (lb && btn.dataset.orig) lb.textContent = btn.dataset.orig;
  }
}

// Theme
function applyTheme(t) {
  document.documentElement.setAttribute("data-theme", t);
  localStorage.setItem("voltopt_theme", t);
  $("btn-theme-toggle").textContent = t === "dark" ? "Light Mode" : "Dark Mode";
  drawCharts();
}
applyTheme(localStorage.getItem("voltopt_theme") || "dark");
const toggleTheme = () => applyTheme(document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark");
$("btn-theme-toggle").addEventListener("click", toggleTheme);
$("btn-set-theme").addEventListener("click", toggleTheme);

// Navigation
const TITLES = {
  dashboard: "Dashboard",
  monitor: "Live Hardware Monitor",
  gaming: "Gaming Center",
  ram: "RAM Booster",
  bench: "FPS & Benchmark",
  cpu: "CPU Center",
  gpu: "GPU Center",
  thermal: "Thermal Center",
  network: "Network Optimizer",
  storage: "Storage Manager",
  startup: "Startup Manager",
  processes: "Process Manager",
  cleaner: "PC Cleaner",
  tools: "Windows Tools",
  drivers: "Driver Information",
  laptop: "Laptop Optimization (15 Tweaks)",
  security: "Security Center",
  restore: "Restore Center",
  reports: "Reports & History",
  settings: "Settings",
};

function switchView(view) {
  document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.view === view));
  document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${view}`));
  $("page-title").textContent = TITLES[view] || "VoltOpt";

  if (view === "gaming") { loadGamingMode(); loadGames(); }
  if (view === "ram") loadRamOverview();
  if (view === "bench") loadBenchHistory();
  if (view === "startup") loadStartup();
  if (view === "processes") loadProcesses();
  if (view === "cleaner") scanCleaner();
  if (view === "security") loadSecurity();
  if (view === "restore") { refreshBackupInfo(); refreshInlineDiff(); loadRestorePoints(); }
}
document.querySelectorAll(".nav-btn").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.view)));
document.querySelectorAll("[data-jump]").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.jump)));

// Canvas Charts
function drawDualChart(canvasId, a, b, colA, colB, maxVal = 100) {
  const c = $(canvasId);
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  ctx.clearRect(0, 0, w, h);
  ctx.strokeStyle = "rgba(148,163,184,0.14)";
  ctx.lineWidth = 1;
  for (let i = 1; i <= 3; i++) {
    const y = (h / 4) * i;
    ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(w, y); ctx.stroke();
  }
  const plot = (arr, col) => {
    if (arr.length < 2) return;
    ctx.strokeStyle = col; ctx.lineWidth = 2.2; ctx.beginPath();
    arr.forEach((v, i) => {
      const x = (i / 29) * w;
      const y = h - (Math.min(maxVal, Math.max(0, v)) / maxVal) * (h - 12) - 6;
      if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.stroke();
  };
  plot(a, colA);
  if (b) plot(b, colB);
}

function drawCharts() {
  drawDualChart("dash-chart", state.cpuHist, state.ramHist, "#7C3AED", "#10B981", 100);
  drawDualChart("mon-cpu-ram", state.cpuHist, state.ramHist, "#7C3AED", "#10B981", 100);
  const maxNet = Math.max(100, ...state.netHist);
  drawDualChart("mon-net", state.netHist, null, "#38BDF8", null, maxNet);
}

// Telemetry Polling
async function refreshTelemetry() {
  if (!invoke) return;
  try {
    const [t, ext] = await Promise.all([invoke("get_live_telemetry"), invoke("get_extended_metrics")]);
    state.isAdmin = t.is_admin;
    $("live-clock").textContent = t.timestamp;
    $("admin-pill").className = `status-pill ${t.is_admin ? "ok" : "warn"}`;
    $("admin-pill-text").textContent = t.is_admin ? "Administrator" : "Standard Mode";
    $("btn-relaunch-admin").classList.toggle("hidden", t.is_admin);

    $("dash-uptime").textContent = `Uptime: ${ext.uptime_fmt}`;
    $("dash-os").textContent = ext.os_version;

    $("cpu-usage").textContent = `${t.cpu_usage_pct.toFixed(1)}%`;
    $("cpu-cores").textContent = `${t.cpu_cores}T`;
    $("cpu-bar").style.width = `${Math.min(100, t.cpu_usage_pct)}%`;
    $("cpu-name").textContent = t.cpu_name;

    $("ram-usage").textContent = `${t.ram_used_gb.toFixed(2)} GB`;
    $("proc-count").textContent = `${t.process_count} procs`;
    $("ram-bar").style.width = `${Math.min(100, t.ram_pct)}%`;
    $("ram-detail").textContent = `${t.ram_free_gb.toFixed(2)} GB free / ${t.ram_total_gb.toFixed(1)} GB (${t.ram_pct}%)`;

    if (t.gpu) {
      $("gpu-card-label").textContent = `${t.gpu.vendor} GPU`;
      if (t.gpu.temp_c !== null && t.gpu.temp_c !== undefined) {
        $("gpu-temp").textContent = `${Math.round(t.gpu.temp_c)}°C`;
        $("gpu-pstate").textContent = t.gpu.pstate;
        const vp = t.gpu.vram_total_mb ? (t.gpu.vram_used_mb / t.gpu.vram_total_mb) * 100 : 0;
        $("gpu-vram-bar").style.width = `${Math.min(100, vp)}%`;
        $("gpu-detail").textContent = `${t.gpu.name} · ${t.gpu.vram_used_mb}/${t.gpu.vram_total_mb} MB`;
      } else {
        $("gpu-temp").textContent = t.gpu.vram_total_mb ? `${(t.gpu.vram_total_mb / 1024).toFixed(0)} GB` : "iGPU";
        $("gpu-pstate").textContent = t.gpu.pstate;
        $("gpu-vram-bar").style.width = "100%";
        $("gpu-detail").textContent = `${t.gpu.name}`;
      }
    }

    if (ext.drives.length > 0) {
      const c = ext.drives[0];
      $("disk-free").textContent = `${c.free_gb} GB`;
      $("disk-pct").textContent = `${c.used_pct}%`;
      $("disk-bar").style.width = `${c.used_pct}%`;
      $("disk-detail").textContent = `${c.mount} free of ${c.total_gb} GB`;
    }

    const totNet = ext.net_rx_kbs + ext.net_tx_kbs;
    const netFmt = totNet >= 1024 ? `${(totNet / 1024).toFixed(1)} MB/s` : `${totNet.toFixed(1)} KB/s`;
    $("net-live").textContent = netFmt;
    $("net-detail").textContent = `Down ${ext.net_rx_kbs.toFixed(0)} · Up ${ext.net_tx_kbs.toFixed(0)} KB/s`;
    $("mon-net-badge").textContent = netFmt;

    state.cpuHist.push(t.cpu_usage_pct);
    state.ramHist.push(t.ram_pct);
    state.netHist.push(totNet);
    if (state.cpuHist.length > 30) { state.cpuHist.shift(); state.ramHist.shift(); state.netHist.shift(); }
    drawCharts();

    // Update Monitor & Thermal panels
    $("mon-gpu-box").innerHTML = t.gpu
      ? `<div class="row-item"><span>Adapter</span><strong>${esc(t.gpu.name)}</strong></div>
         <div class="row-item"><span>Temperature / P-State</span><span class="mono">${t.gpu.temp_c !== null ? Math.round(t.gpu.temp_c) + "°C" : "N/A"} · ${esc(t.gpu.pstate)}</span></div>
         <div class="row-item"><span>VRAM</span><span class="mono">${t.gpu.vram_used_mb ?? "—"} / ${t.gpu.vram_total_mb ?? "—"} MB</span></div>`
      : `<div class="muted small">No GPU telemetry reported.</div>`;

    const gpuTempTxt = t.gpu && t.gpu.temp_c !== null ? `${Math.round(t.gpu.temp_c)}°C (${t.gpu.name})` : "Not reported";
    const compTempTxt = ext.component_temp_c !== null ? `${Math.round(ext.component_temp_c)}°C (${ext.component_temp_label})` : ext.component_temp_label;
    const tempHtml = `
      <div class="row-item"><span>GPU Sensor</span><strong class="mono">${esc(gpuTempTxt)}</strong></div>
      <div class="row-item"><span>System / ACPI Sensor</span><strong class="mono">${esc(compTempTxt)}</strong></div>`;
    $("mon-temp-box").innerHTML = tempHtml;
    $("thermal-stats").innerHTML = tempHtml + (state.profile ? `<div class="row-item"><span>Laptop Model</span><strong>${esc(state.profile.manufacturer)} ${esc(state.profile.model)}</strong></div>` : "");

    $("mon-disk-box").innerHTML = ext.drives.map((d) => `<div class="row-item"><span>${esc(d.mount)}</span><span class="mono">${d.free_gb} GB free / ${d.total_gb} GB (${d.used_pct}%)</span></div>`).join("");
  } catch (e) { console.error(e); }
}

// Profile, Tweaks & Hardware Centers
function buildTweakCardHtml(item) {
  return `<article class="tweak-card ${item.enabled ? "is-on" : ""}">
    <div>
      <div class="tweak-top">
        <div><div class="tweak-title">${esc(item.label)}</div><div class="inline-actions" style="margin-top:4px;"><span class="badge">${esc(item.category)}</span><span class="badge">${esc(item.impact)}</span></div></div>
        <label class="switch"><input type="checkbox" class="tweak-chk" data-id="${esc(item.id)}" ${item.enabled ? "checked" : ""}/><span class="slider"></span></label>
      </div>
      <p class="tweak-desc" style="margin-top:6px;">${esc(item.description)}</p>
    </div>
    <div class="tweak-foot mono"><span>Now: <strong>${esc(item.current)}</strong></span><span class="muted">Rec: ${esc(item.recommended)}</span></div>
  </article>`;
}

function wireTweakCheckboxes(container) {
  container.querySelectorAll(".tweak-chk").forEach((chk) => {
    chk.addEventListener("change", async (e) => {
      const id = e.target.dataset.id, enable = e.target.checked;
      e.target.disabled = true;
      try {
        const res = await invoke("toggle_setting", { id, enable });
        res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
        showToast(res.steps[0]?.message || `${id} updated`, res.success ? "ok" : "error");
        if (!res.success) e.target.checked = !enable;
        if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
        await refreshTweaks();
        await refreshBackupInfo();
      } catch (err) { e.target.checked = !enable; showToast(String(err), "error"); }
      finally { e.target.disabled = false; }
    });
  });
}

async function refreshTweaks() {
  if (!invoke) return;
  const snap = await invoke("get_tweak_statuses");
  state.tweaks = snap.items;
  $("gaming-score").textContent = snap.score;
  $("score-ring").className = `score-ring ${snap.score >= 85 ? "high" : snap.score >= 55 ? "mid" : "low"}`;
  $("score-summary").textContent = `${snap.optimal_count} of ${snap.total_count} core optimizations active · VBS: ${snap.vbs_running ? "Running" : "Off"}`;
  $("tweak-count-badge").textContent = `${snap.optimal_count} / ${snap.total_count} optimal`;

  const renderInto = (elId, list) => {
    const el = $(elId);
    if (!el) return;
    el.innerHTML = list.map(buildTweakCardHtml).join("");
    wireTweakCheckboxes(el);
  };
  const filtered = state.activeCategory === "All" ? state.tweaks : state.tweaks.filter((t) => t.category === state.activeCategory);
  renderInto("manual-tweaks-list", filtered);
  renderInto("cpu-tweaks-list", state.tweaks.filter((t) => t.category === "CPU & Power"));
  renderInto("gpu-tweaks-list", state.tweaks.filter((t) => t.category === "GPU & Gaming"));
  renderInto("thermal-tweaks-list", state.tweaks.filter((t) => t.id === "cool_mode" || t.id === "cstates"));
  renderInto("net-tweaks-list", state.tweaks.filter((t) => t.category === "Network"));
}

document.querySelectorAll("#tweak-cat-pills .filter-pill").forEach((p) => {
  p.addEventListener("click", () => {
    document.querySelectorAll("#tweak-cat-pills .filter-pill").forEach((x) => x.classList.remove("active"));
    p.classList.add("active");
    state.activeCategory = p.dataset.cat;
    refreshTweaks();
  });
});

async function loadProfileAndGuide() {
  if (!invoke) return;
  const p = await invoke("get_laptop_profile");
  state.profile = p;
  $("page-subtitle").textContent = `${p.manufacturer} ${p.model} · ${p.cpu_vendor} ${p.physical_cores}C/${p.logical_threads}T · ${p.primary_gpu_name} · ${p.display_resolution} @ ${p.display_refresh_hz}Hz`;
  $("cpu-profile-box").innerHTML = `<div class="row-item"><span>Processor</span><strong>${esc(p.cpu_vendor)} · ${p.physical_cores} Cores / ${p.logical_threads} Threads</strong></div>`;
  $("gpu-profile-box").innerHTML = `<div class="row-item"><span>Primary GPU</span><strong>${esc(p.primary_gpu_name)} (${esc(p.primary_gpu_vendor)})</strong></div><div class="row-item"><span>Display</span><span class="mono">${esc(p.display_resolution)} @ ${p.display_refresh_hz}Hz</span></div>`;

  const guide = await invoke("get_gaming_guide");
  $("dynamic-guide-grid").innerHTML = guide.map((s) => `<article class="panel"><h3>${esc(s.title)}</h3><p class="muted small">${esc(s.subtitle)}</p><ul class="guide-list">${s.tips.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></article>`).join("");
}

// 3. Gaming Center
async function loadGamingMode() {
  const s = await invoke("get_gaming_mode_state");
  $("btn-gm-stop").classList.toggle("hidden", !s.active);
  $("gm-status-box").innerHTML = s.active
    ? `<div><strong>Gaming Mode ACTIVE (${esc(s.profile)})</strong> since ${esc(s.started_at || "")}<div class="muted small">${s.changes_summary.map(esc).join(" · ")}</div></div><span class="badge ok">Active</span>`
    : `<span class="muted">Gaming Mode is inactive. Choose a profile and click Activate before launching a game.</span>`;
}
async function loadGames() {
  const games = await invoke("get_detected_games");
  if (games.length === 0) {
    $("games-library").innerHTML = `<div style="text-align:center;padding:18px;"><img src="assets/empty-games.svg" width="180" alt=""/><p class="muted small">No Steam or Epic Games manifests detected on default paths.</p></div>`;
    return;
  }
  $("games-library").innerHTML = games.map((g) => `
    <div class="row-item">
      <div class="row-main"><div class="row-title">${esc(g.name)} <span class="badge">${esc(g.launcher)}</span></div><div class="row-sub mono">${esc(g.install_dir)}</div></div>
      <select class="input-box game-prof-sel" data-id="${esc(g.id)}">
        <option ${g.profile === "Balanced" ? "selected" : ""}>Balanced</option>
        <option ${g.profile === "Competitive" ? "selected" : ""}>Competitive</option>
        <option ${g.profile === "Quality" ? "selected" : ""}>Quality</option>
      </select>
    </div>`).join("");
  $("games-library").querySelectorAll(".game-prof-sel").forEach((sel) => {
    sel.addEventListener("change", async (e) => {
      await invoke("set_game_profile", { gameId: e.target.dataset.id, profile: e.target.value });
      showToast(`Saved ${e.target.value} profile`, "ok");
    });
  });
}
$("btn-games-refresh").addEventListener("click", loadGames);
$("btn-gm-start").addEventListener("click", async () => {
  const profile = $("gm-profile").value;
  await invoke("start_gaming_mode", { profile, gameName: null });
  showToast(`Gaming Mode (${profile}) activated`, "ok");
  appendLog("ok", "Gaming Mode", `Activated ${profile} profile.`);
  loadGamingMode();
});
$("btn-gm-stop").addEventListener("click", async () => {
  await invoke("stop_gaming_mode");
  showToast("Gaming Mode ended — temporary changes restored", "ok");
  appendLog("ok", "Gaming Mode", "Ended session and restored previous state.");
  loadGamingMode();
});

// 4. RAM Booster
async function loadRamOverview() {
  const m = await invoke("get_ram_overview");
  $("ram-cards").innerHTML = `
    <div class="metric-card"><div class="metric-label">Total RAM</div><div class="metric-value mono">${m.total_gb} GB</div></div>
    <div class="metric-card"><div class="metric-label">Used RAM</div><div class="metric-value mono">${m.used_gb} GB</div></div>
    <div class="metric-card"><div class="metric-label">Available</div><div class="metric-value mono">${m.available_gb} GB</div></div>
    <div class="metric-card"><div class="metric-label">Cached / Pressure</div><div class="metric-value mono">${m.cached_gb} GB · ${m.pressure_pct}%</div></div>`;
  if (state.ramBeforeGb !== null) {
    const diff = (state.ramBeforeGb - m.used_gb).toFixed(2);
    $("ram-compare").textContent = `Before snapshot: ${state.ramBeforeGb} GB used → Now: ${m.used_gb} GB used (Delta: ${diff >= 0 ? "-" + diff : "+" + Math.abs(diff)} GB)`;
  }
  $("ram-proc-table").innerHTML = `<table><thead><tr><th>Process</th><th>PID</th><th>RAM</th><th>Action</th></tr></thead><tbody>${m.top_processes.map((p) => `
    <tr><td><strong>${esc(p.name)}</strong> ${p.protected ? `<span class="badge">System</span>` : ""}</td><td class="mono">${p.pid}</td><td class="mono">${p.memory_mb} MB</td>
    <td>${p.protected ? `<span class="muted small">Protected</span>` : `<button class="btn btn-danger-outline btn-xs ram-close" data-pid="${p.pid}" type="button">Close App</button>`}</td></tr>`).join("")}</tbody></table>`;
  $("ram-proc-table").querySelectorAll(".ram-close").forEach((b) => b.addEventListener("click", async () => {
    try { const msg = await invoke("close_process", { pid: Number(b.dataset.pid) }); showToast(msg, "ok"); appendLog("ok", "RAM", msg); loadRamOverview(); }
    catch (e) { showToast(String(e), "error"); }
  }));
}
$("btn-ram-refresh").addEventListener("click", loadRamOverview);
$("btn-ram-snap").addEventListener("click", async () => {
  const m = await invoke("get_ram_overview");
  state.ramBeforeGb = m.used_gb;
  $("ram-compare").textContent = `Recorded Before Snapshot: ${m.used_gb} GB used (${m.pressure_pct}% pressure). Close unneeded apps and click Refresh to compare.`;
});

// 5. Benchmarks
async function loadBenchHistory() {
  const list = await invoke("get_benchmark_history");
  const base = list.find((r) => r.is_baseline);
  if (base && list.length >= 2 && list[0].id !== base.id) {
    const cur = list[0];
    const cpuDelta = (((cur.cpu_score - base.cpu_score) / Math.max(1, base.cpu_score)) * 100).toFixed(1);
    $("bench-delta").textContent = `Latest (${cur.label}) vs Baseline (${base.label}): CPU Score ${base.cpu_score} → ${cur.cpu_score} (${cpuDelta >= 0 ? "+" : ""}${cpuDelta}%) · Mem ${base.mem_mb_per_sec} → ${cur.mem_mb_per_sec} MB/s`;
  }
  $("bench-history").innerHTML = list.length === 0
    ? `<div class="muted small" style="padding:12px;">No benchmarks recorded yet.</div>`
    : `<table><thead><tr><th>Label</th><th>Time</th><th>CPU Score</th><th>Memory MB/s</th><th>Disk W / R MB/s</th><th>RAM %</th></tr></thead><tbody>${list.map((r) => `
      <tr><td><strong>${esc(r.label)}</strong> ${r.is_baseline ? `<span class="badge ok">Baseline</span>` : ""}</td><td class="mono small">${esc(r.timestamp)}</td><td class="mono">${r.cpu_score} (${r.cpu_ms}ms)</td><td class="mono">${r.mem_mb_per_sec}</td><td class="mono">${r.disk_write_mb_s} / ${r.disk_read_mb_s}</td><td class="mono">${r.ram_used_pct}%</td></tr>`).join("")}</tbody></table>`;
}
async function execBench(isBaseline, btnId) {
  setBtnLoading(btnId, true, "Running...");
  try {
    const r = await invoke("run_benchmark", { label: $("bench-label").value.trim(), isBaseline });
    showToast(`Benchmark complete: CPU Score ${r.cpu_score}, Mem ${r.mem_mb_per_sec} MB/s`, "ok");
    appendLog("ok", "Benchmark", `${r.label}: CPU ${r.cpu_score}, Mem ${r.mem_mb_per_sec} MB/s`);
    await loadBenchHistory();
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading(btnId, false); }
}
$("btn-bench-base").addEventListener("click", () => execBench(true, "btn-bench-base"));
$("btn-bench-run").addEventListener("click", () => execBench(false, "btn-bench-run"));

// 9. Network Ping
$("btn-ping").addEventListener("click", async () => {
  setBtnLoading("btn-ping", true, "Pinging...");
  try {
    const res = await invoke("run_ping_test");
    $("net-ping-grid").innerHTML = res.map((r) => `<div class="cat-card"><strong>${esc(r.label)} (${esc(r.target)})</strong><div class="mono" style="font-size:18px;font-weight:800;">${r.avg_ms} ms</div><div class="muted small">Jitter ${r.jitter_ms}ms · Loss ${r.loss_pct}%</div></div>`).join("") || `<div class="muted small">Offline — no network gateway detected.</div>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-ping", false); }
});

// 10. Storage Analyzer
async function scanStorage() {
  setBtnLoading("btn-st-scan", true, "Scanning...");
  try {
    const rep = await invoke("scan_storage_folder", { path: $("st-path").value.trim() });
    state.stParent = rep.parent_path;
    $("btn-st-up").disabled = !rep.parent_path;
    $("st-summary").textContent = `${rep.path} — ${rep.total_files} files (${rep.total_fmt})`;
    $("st-results").innerHTML = rep.entries.map((e) => `<div class="row-item ${e.is_dir ? "clickable" : ""}" ${e.is_dir ? `data-dir="${esc(e.full_path)}"` : ""}><div class="row-main"><div class="row-title">${e.is_dir ? "[DIR] " : ""}${esc(e.name)} <span class="badge mono">${e.pct.toFixed(1)}%</span></div><div class="bar-track" style="margin-top:4px;"><div class="bar-fill accent" style="width:${Math.min(100, Math.max(1, e.pct))}%"></div></div></div><span class="badge ok mono">${esc(e.size_fmt)}</span></div>`).join("");
    $("st-results").querySelectorAll("[data-dir]").forEach((el) => el.addEventListener("click", () => { $("st-path").value = el.dataset.dir; scanStorage(); }));
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-st-scan", false); }
}
$("btn-st-scan").addEventListener("click", scanStorage);
$("btn-st-up").addEventListener("click", () => { if (state.stParent) { $("st-path").value = state.stParent; scanStorage(); } });

// 11. Startup
async function loadStartup() {
  const items = await invoke("get_startup_apps");
  $("startup-list").innerHTML = items.map((e) => `<div class="row-item"><div class="row-main"><div class="row-title">${esc(e.name)} <span class="badge">${esc(e.scope_label)}</span></div><div class="row-sub mono">${esc(e.command)}</div></div><label class="switch"><input type="checkbox" class="st-sw" data-id="${esc(e.id)}" ${e.enabled ? "checked" : ""}/><span class="slider"></span></label></div>`).join("");
  $("startup-list").querySelectorAll(".st-sw").forEach((c) => c.addEventListener("change", async (ev) => {
    try { const m = await invoke("toggle_startup_app", { id: ev.target.dataset.id, enable: ev.target.checked }); showToast(m, "ok"); appendLog("ok", "Startup", m); }
    catch (err) { ev.target.checked = !ev.target.checked; showToast(String(err), "error"); }
  }));
}
$("btn-startup-refresh").addEventListener("click", loadStartup);

// 12. Processes
async function loadProcesses() {
  state.allProcesses = await invoke("get_all_processes");
  renderAllProcesses();
}
function renderAllProcesses() {
  const q = ($("proc-search").value || "").toLowerCase();
  const list = state.allProcesses.filter((p) => !q || p.name.toLowerCase().includes(q) || String(p.pid).includes(q));
  $("all-proc-table").innerHTML = `<table><thead><tr><th>Process</th><th>PID</th><th>RAM</th><th>Action</th></tr></thead><tbody>${list.slice(0, 150).map((p) => `
    <tr><td><strong>${esc(p.name)}</strong> ${p.high_resource ? `<span class="badge warn">High</span>` : ""} ${p.protected ? `<span class="badge">System</span>` : ""}</td><td class="mono">${p.pid}</td><td class="mono">${p.memory_mb} MB</td>
    <td>${p.protected ? `<span class="muted small">Protected</span>` : `<button class="btn btn-danger-outline btn-xs pkill" data-pid="${p.pid}" type="button">End Task</button>`}</td></tr>`).join("")}</tbody></table>`;
  $("all-proc-table").querySelectorAll(".pkill").forEach((b) => b.addEventListener("click", async () => {
    try { const m = await invoke("close_process", { pid: Number(b.dataset.pid) }); showToast(m, "ok"); loadProcesses(); }
    catch (e) { showToast(String(e), "error"); }
  }));
}
$("btn-proc-refresh").addEventListener("click", loadProcesses);
$("proc-search").addEventListener("input", renderAllProcesses);

// 13. PC Cleaner
async function scanCleaner() {
  setBtnLoading("btn-clean-scan", true, "Scanning...");
  try {
    const rep = await invoke("scan_cleaner_junk");
    $("btn-clean-run").disabled = rep.total_files === 0;
    $("clean-cats").innerHTML = rep.categories.map((c) => `<label class="cat-card ${state.cleanSelected.has(c.id) ? "selected" : ""}"><div class="cat-card-top"><strong>${esc(c.label)}</strong><input type="checkbox" class="cc-chk" data-id="${esc(c.id)}" ${state.cleanSelected.has(c.id) ? "checked" : ""}/></div><div class="mono" style="font-size:16px;font-weight:800;">${esc(c.total_fmt)}</div><div class="muted small">${c.file_count} file(s)</div></label>`).join("");
    $("clean-cats").querySelectorAll(".cc-chk").forEach((c) => c.addEventListener("change", (e) => {
      if (e.target.checked) state.cleanSelected.add(e.target.dataset.id); else state.cleanSelected.delete(e.target.dataset.id);
      e.target.closest(".cat-card").classList.toggle("selected", e.target.checked);
    }));
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-clean-scan", false); }
}
$("btn-clean-scan").addEventListener("click", scanCleaner);
$("btn-clean-run").addEventListener("click", async () => {
  setBtnLoading("btn-clean-run", true, "Cleaning...");
  try {
    const res = await invoke("clean_cleaner_junk", { categories: Array.from(state.cleanSelected) });
    showToast(res.message, "ok"); appendLog("ok", "Cleaner", res.message); scanCleaner();
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-clean-run", false); }
});

// 14. Windows Tools
document.querySelectorAll(".win-tool").forEach((b) => b.addEventListener("click", async () => {
  try { const m = await invoke("open_win_tool", { tool: b.dataset.tool }); showToast(m, "ok"); appendLog("ok", "Tools", m); }
  catch (e) { showToast(String(e), "error"); }
}));

// 15. Drivers
$("btn-drv-refresh").addEventListener("click", async () => {
  setBtnLoading("btn-drv-refresh", true, "Scanning...");
  try {
    const list = await invoke("get_driver_inventory");
    $("drivers-table").innerHTML = `<table><thead><tr><th>Class</th><th>Device</th><th>Vendor</th><th>Version</th><th>Date</th></tr></thead><tbody>${list.map((d) => `<tr><td><span class="badge">${esc(d.device_class)}</span></td><td><strong>${esc(d.device_name)}</strong></td><td class="muted">${esc(d.manufacturer)}</td><td class="mono">${esc(d.version)}</td><td class="mono">${esc(d.date)}</td></tr>`).join("")}</tbody></table>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-drv-refresh", false); }
});

// 17. Security
async function loadSecurity() {
  const s = await invoke("get_security_center");
  $("sec-info").innerHTML = `<div class="row-item"><span>Microsoft Defender</span><span class="badge ${s.defender_enabled ? "ok" : "high"}">${s.defender_enabled ? "Active" : "Inactive"}</span></div>
    <div class="row-item"><span>Real-Time Protection</span><span class="badge ${s.realtime_protection ? "ok" : "high"}">${s.realtime_protection ? "ON" : "OFF"}</span></div>
    <div class="row-item"><span>Definition Age</span><span class="mono">${s.signature_age_days >= 0 ? s.signature_age_days + " day(s)" : "N/A"}</span></div>`;
  $("sec-fw").innerHTML = `<div class="row-item"><span>Firewall (Dom / Pri / Pub)</span><span class="badge ok">${s.firewall_domain ? "ON" : "OFF"} / ${s.firewall_private ? "ON" : "OFF"} / ${s.firewall_public ? "ON" : "OFF"}</span></div>
    <div class="row-item"><span>Secure Boot</span><span class="badge ${s.secure_boot ? "ok" : "warn"}">${s.secure_boot ? "Enabled" : "Off / Unknown"}</span></div>
    <div class="row-item"><span>Windows Update Service</span><span class="badge">${esc(s.windows_update_service)}</span></div>`;
}
$("btn-sec-refresh").addEventListener("click", loadSecurity);
$("btn-def-quick").addEventListener("click", async () => {
  setBtnLoading("btn-def-quick", true, "Scanning...");
  try { const m = await invoke("run_security_defender", { action: "quick_scan" }); showToast(m, "ok"); loadSecurity(); }
  catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-def-quick", false); }
});
$("btn-def-update").addEventListener("click", async () => {
  setBtnLoading("btn-def-update", true, "Updating...");
  try { const m = await invoke("run_security_defender", { action: "update_defs" }); showToast(m, "ok"); loadSecurity(); }
  catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-def-update", false); }
});

// 18. Restore Center (Backup + Diff-Before-Undo + Restore Points)
async function refreshBackupInfo() {
  const info = await invoke("get_backup_info");
  $("backup-pill").textContent = info.exists ? "Backup Saved" : "Auto-Backup Ready";
  $("backup-pill").className = `badge ${info.exists ? "ok" : ""}`;
  $("backup-status-badge").textContent = info.exists ? "Active" : "None";
  $("bk-model").textContent = info.laptop_model || "Current PC";
  $("bk-date").textContent = info.created_at || "Auto-saved before first tweak";
  $("bk-counts").textContent = `${info.adapters_count} adapter(s) · ${info.services_count} service(s)`;
  $("bk-path").textContent = info.path;
}
function renderDiffRows(container, items, selSet, onChange) {
  container.innerHTML = items.map((i) => `<label class="diff-row status-${esc(i.status)}"><input type="checkbox" class="dchk" data-k="${esc(i.key)}" ${selSet.has(i.key) ? "checked" : ""} ${i.status === "unchanged" ? "disabled" : ""}/><div><strong>${esc(i.label)}</strong> <span class="badge ${i.status === "external" ? "warn" : "ok"}">${esc(i.status)}</span><div class="mono small muted">Now: ${esc(i.current_value)} → Backup: ${esc(i.backup_value)}</div></div></label>`).join("") || `<div class="muted small">All backed-up settings match your original snapshot.</div>`;
  container.querySelectorAll(".dchk").forEach((c) => c.addEventListener("change", (e) => {
    if (e.target.checked) selSet.add(e.target.dataset.k); else selSet.delete(e.target.dataset.k);
    onChange();
  }));
}
async function refreshInlineDiff() {
  const rep = await invoke("get_undo_diff");
  state.diffReport = rep;
  state.auditSel = new Set(rep.items.filter((i) => i.selected_by_default).map((i) => i.key));
  $("audit-diff-warning").classList.toggle("hidden", rep.external_changed_count === 0);
  $("audit-diff-warning").textContent = `${rep.external_changed_count} setting(s) changed externally (Windows Update / driver / OEM) and are unchecked by default.`;
  const upd = () => { $("btn-audit-restore-selected").textContent = `Restore Selected (${state.auditSel.size})`; $("btn-audit-restore-selected").disabled = state.auditSel.size === 0; };
  renderDiffRows($("audit-diff-list"), rep.items.filter((i) => i.status !== "unchanged"), state.auditSel, upd);
  upd();
}
async function openUndoModal() {
  $("undo-diff-modal").classList.remove("hidden");
  const rep = await invoke("get_undo_diff");
  state.diffReport = rep;
  state.modalSel = new Set(rep.items.filter((i) => i.selected_by_default).map((i) => i.key));
  $("undo-modal-sub").textContent = rep.has_backup ? `Backup captured ${rep.backup_created_at || ""}` : "No backup snapshot — will restore Windows defaults.";
  $("undo-modal-warning").classList.toggle("hidden", rep.external_changed_count === 0);
  $("undo-modal-warning").textContent = `${rep.external_changed_count} external change(s) detected and unchecked by default.`;
  const upd = () => { $("btn-confirm-undo-modal").textContent = rep.has_backup ? `Restore Selected (${state.modalSel.size})` : "Restore Defaults"; $("btn-confirm-undo-modal").disabled = rep.has_backup && state.modalSel.size === 0; };
  renderDiffRows($("undo-modal-body"), rep.items.filter((i) => i.status !== "unchanged"), state.modalSel, upd);
  upd();
}
$("btn-undo-all").addEventListener("click", openUndoModal);
$("btn-backup-undo-all").addEventListener("click", openUndoModal);
$("btn-close-undo-modal").addEventListener("click", () => $("undo-diff-modal").classList.add("hidden"));
$("btn-cancel-undo-modal").addEventListener("click", () => $("undo-diff-modal").classList.add("hidden"));
$("btn-confirm-undo-modal").addEventListener("click", async () => {
  const keys = state.diffReport?.has_backup ? Array.from(state.modalSel) : null;
  const res = await invoke("undo_optimizations", { selectedKeys: keys });
  res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
  showToast(res.success ? "Selected settings restored!" : "Admin required to restore", res.success ? "ok" : "error");
  $("undo-diff-modal").classList.add("hidden");
  refreshTweaks(); refreshInlineDiff();
});
$("btn-audit-restore-selected").addEventListener("click", async () => {
  const res = await invoke("undo_optimizations", { selectedKeys: Array.from(state.auditSel) });
  res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
  showToast(res.success ? "Selected settings restored!" : "Admin required", res.success ? "ok" : "error");
  refreshTweaks(); refreshInlineDiff();
});
$("btn-refresh-diff").addEventListener("click", refreshInlineDiff);
$("btn-save-backup-now").addEventListener("click", async () => { await invoke("create_backup_now"); showToast("Backup snapshot saved!", "ok"); refreshBackupInfo(); });
$("btn-export-backup").addEventListener("click", async () => { const p = await invoke("export_backup_file"); showToast(`Exported backup to ${p}`, "ok"); });

async function loadRestorePoints() {
  const pts = await invoke("get_system_restore_points");
  $("rp-list").innerHTML = pts.map((p) => `<div class="row-item"><span>#${p.sequence_number} · ${esc(p.description)}</span><span class="mono small muted">${esc(p.created_at)}</span></div>`).join("") || `<div class="muted small">No restore points returned (Admin may be required).</div>`;
}
$("btn-rp-refresh").addEventListener("click", loadRestorePoints);
$("btn-rp-create").addEventListener("click", async () => {
  setBtnLoading("btn-rp-create", true, "Creating...");
  try { const m = await invoke("create_system_restore_point", { desc: $("rp-desc").value.trim() }); showToast(m, "ok"); $("rp-desc").value = ""; loadRestorePoints(); }
  catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-rp-create", false); }
});

// 19. Deep Audit & Apply All
async function applyAllCore(btnId) {
  setBtnLoading(btnId, true, "Applying...");
  try {
    const res = await invoke("apply_optimizations", { options: { power_plan: true, gpu_gaming: true, memory: true, network: true, bloat_and_errors: true, cool_mode: false, disable_vbs: false } });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    showToast(res.success ? "Best gaming settings applied!" : "Run as Administrator to apply", res.success ? "ok" : "error");
    if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    refreshTweaks(); refreshBackupInfo();
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading(btnId, false); }
}
$("btn-apply-all").addEventListener("click", () => applyAllCore("btn-apply-all"));
$("btn-tweaks-apply-all").addEventListener("click", () => applyAllCore("btn-tweaks-apply-all"));

$("btn-run-audit").addEventListener("click", async () => {
  setBtnLoading("btn-run-audit", true, "Scanning...");
  try {
    const rep = await invoke("run_deep_audit");
    state.lastAuditText = rep.raw_report;
    $("audit-meta").textContent = `${rep.computer_name} · ${rep.os_summary}`;
    $("audit-raw").textContent = rep.raw_report;
    $("btn-save-audit").disabled = false;
    $("audit-findings").innerHTML = rep.findings.map((f) => `<div class="row-item"><span><span class="badge">${esc(f.severity)}</span> <strong>${esc(f.category)}</strong> — ${esc(f.message)}</span></div>`).join("") || `<div class="row-item"><span class="badge ok">CLEAN</span> All checks optimal.</div>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-run-audit", false); }
});
$("btn-save-audit").addEventListener("click", async () => {
  if (!state.lastAuditText) return;
  const p = await invoke("save_audit_report", { reportText: state.lastAuditText });
  showToast(`Saved report to ${p}`, "ok");
});

// 20. Settings & Global
function startPolling() {
  if (state.pollTimer) clearInterval(state.pollTimer);
  state.pollTimer = setInterval(refreshTelemetry, state.pollMs);
}
$("sel-poll").addEventListener("change", (e) => { state.pollMs = Number(e.target.value) || 2500; startPolling(); showToast(`Polling set to ${state.pollMs / 1000}s`, "ok"); });
$("btn-refresh-all").addEventListener("click", () => { refreshTelemetry(); refreshTweaks(); });
const openGh = () => invoke("open_external_url", { url: "https://github.com/YounesBDz/voltopt" });
$("btn-open-github").addEventListener("click", openGh);
$("btn-about-gh").addEventListener("click", openGh);
$("btn-relaunch-admin").addEventListener("click", () => invoke("relaunch_as_admin").catch((e) => showToast(String(e), "error")));

// Init
loadProfileAndGuide();
refreshTelemetry();
refreshTweaks();
refreshBackupInfo();
startPolling();
