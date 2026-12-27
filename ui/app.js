// VoltOpt v3.1.2 — Fast & Smooth 20-Page Windows PC & Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

const invoke = window.__TAURI__?.core?.invoke;

const MAX_POINTS = 25;
const state = {
  isAdmin: false,
  profile: null,
  tweaks: [],
  activeView: "dashboard",
  activeCategory: "All",
  cpuHist: [],
  ramHist: [],
  netHist: [],
  timeHist: [],
  pollMs: 2500,
  pollTimer: null,
  isRefreshing: false,
  rafChartId: null,
  lastAuditText: "",
  ramBeforeGb: null,
  stParent: null,
  cleanSelected: new Set(["user-temp", "win-temp", "recycle-bin", "chrome", "edge", "brave", "dumps"]),
  allProcesses: [],
  diffReport: null,
  auditSel: new Set(),
  modalSel: new Set(),
  activities: [],
};

function $(id) { return document.getElementById(id); }
function setText(id, val) {
  const el = $(id);
  const s = String(val);
  if (el && el.textContent !== s) el.textContent = s;
}
function setWidth(id, pct) {
  const el = $(id);
  const w = `${pct}%`;
  if (el && el.style.width !== w) el.style.width = w;
}
function setClass(id, cls) {
  const el = $(id);
  if (el && el.className !== cls) el.className = cls;
}
function esc(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

// Shorten verbose hardware strings while keeping full strings in tooltips
function shortenHardwareModel(mfg, model) {
  let cleanMfg = (mfg || "").replace(/Micro-Star International Co\.,?\s*Ltd\.?/i, "MSI")
    .replace(/ASUSTeK COMPUTER INC\.?/i, "ASUS")
    .replace(/Hewlett-Packard|HP Inc\./i, "HP")
    .replace(/Dell Inc\./i, "Dell")
    .replace(/LENOVO/i, "Lenovo")
    .replace(/Acer/i, "Acer")
    .trim();
  const cleanModel = (model || "").trim();
  if (!cleanMfg) return cleanModel || "Windows PC";
  if (cleanModel.toLowerCase().startsWith(cleanMfg.toLowerCase())) return cleanModel;
  return `${cleanMfg} ${cleanModel}`.trim();
}

function shortenCpuName(name) {
  return (name || "Unknown CPU")
    .replace(/\d+(?:th|st|nd|rd)\s+Gen\s+/i, "")
    .replace(/Intel\(R\)\s+Core\(TM\)\s+/i, "Intel Core ")
    .replace(/AMD\s+Ryzen\s+/i, "Ryzen ")
    .replace(/\s+with\s+Radeon.*$/i, "")
    .replace(/\s+@.*$/i, "")
    .trim();
}

function shortenGpuName(name) {
  return (name || "Unknown GPU")
    .replace(/NVIDIA\s+GeForce\s+/i, "")
    .replace(/AMD\s+Radeon\(TM\)\s+/i, "Radeon ")
    .replace(/Intel\(R\)\s+/i, "Intel ")
    .replace(/\s+Laptop\s+GPU/i, " Laptop")
    .trim();
}

function showToast(msg, type = "ok") {
  const c = $("toast-container");
  const el = document.createElement("div");
  el.className = `toast ${type}`;
  el.textContent = msg;
  c.appendChild(el);
  setTimeout(() => { el.style.opacity = "0"; setTimeout(() => el.remove(), 220); }, 3200);
}

function appendLog(status, cat, msg) {
  const time = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  state.activities.unshift({ time, status, cat, msg });
  if (state.activities.length > 60) state.activities.pop();
  renderActivityFeed();
}

function renderActivityFeed() {
  const feed = $("activity-feed");
  if (!feed) return;
  if (state.activities.length === 0) {
    feed.innerHTML = `<div class="empty-state"><strong>No system changes recorded in this session</strong><span>Click <em>Optimize for Gaming</em> to preview recommended tweaks, or open <em>Laptop Optimization</em> to toggle individual settings.</span></div>`;
    return;
  }
  feed.innerHTML = state.activities
    .map((a) => `<div class="activity-item ${esc(a.status)}"><span class="activity-time">${esc(a.time)}</span><div class="activity-msg"><strong>${esc(a.cat)}:</strong> ${esc(a.msg)}</div></div>`)
    .join("");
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

// Theme Toggle (Icon Button + Settings)
function applyTheme(t) {
  document.documentElement.setAttribute("data-theme", t);
  localStorage.setItem("voltopt_theme", t);
  const isDark = t === "dark";
  $("theme-icon-sun").classList.toggle("hidden", !isDark);
  $("theme-icon-moon").classList.toggle("hidden", isDark);
  $("btn-theme-toggle").title = isDark ? "Switch to Light Mode" : "Switch to Dark Mode";
  drawAllCharts();
}
applyTheme(localStorage.getItem("voltopt_theme") || "dark");
const toggleTheme = () => applyTheme(document.documentElement.getAttribute("data-theme") === "dark" ? "light" : "dark");
$("btn-theme-toggle").addEventListener("click", toggleTheme);
$("btn-set-theme").addEventListener("click", toggleTheme);

// Collapsible Sidebar Groups
document.querySelectorAll(".nav-group-toggle").forEach((btn) => {
  btn.addEventListener("click", () => {
    const sec = btn.closest(".nav-section");
    const collapsed = sec.classList.toggle("collapsed");
    btn.setAttribute("aria-expanded", String(!collapsed));
  });
});

// Navigation
const TITLES = {
  dashboard: "Dashboard",
  monitor: "Live Monitor",
  gaming: "Gaming Mode",
  ram: "RAM Booster",
  bench: "Benchmarks",
  cpu: "CPU",
  gpu: "GPU",
  thermal: "Thermals",
  network: "Network",
  storage: "Storage",
  startup: "Startup Apps",
  processes: "Processes",
  cleaner: "Junk Cleaner",
  tools: "Windows Tools",
  drivers: "Drivers",
  laptop: "Laptop & PC Tweaks",
  security: "Security",
  restore: "Backup & Restore",
  reports: "System Audit",
  settings: "Settings",
};

function switchView(view) {
  state.activeView = view;
  const navBtn = document.querySelector(`.nav-btn[data-view="${view}"]`);
  if (navBtn) {
    const sec = navBtn.closest(".nav-section");
    if (sec && sec.classList.contains("collapsed")) {
      sec.classList.remove("collapsed");
      sec.querySelector(".nav-group-toggle")?.setAttribute("aria-expanded", "true");
    }
  }
  document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.view === view));
  document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${view}`));
  setText("page-title", TITLES[view] || "VoltOpt");

  if (view === "dashboard") { loadGamingMode(); scheduleChartDraw(); }
  if (view === "gaming") { loadGamingMode(); loadGames(); }
  if (view === "ram") loadRamOverview();
  if (view === "bench") loadBenchHistory();
  if (view === "startup") loadStartup();
  if (view === "processes") loadProcesses();
  if (view === "cleaner") scanCleaner();
  if (view === "security") loadSecurity();
  if (view === "restore") { refreshBackupInfo(); refreshInlineDiff(); loadRestorePoints(); }
  if (view === "monitor") scheduleChartDraw();
}

document.querySelectorAll(".nav-btn").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.view)));
document.querySelectorAll("[data-jump]").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.jump)));

// Interactive Right-to-Left Telemetry Chart (HiDPI auto-sized, zero distortion, Y-axis 0-100%, Hover Tooltip)
function drawTelemetryChart(canvasId, tipId, cpuArr, ramArr, hoverX = null) {
  const c = $(canvasId);
  if (!c) return;
  const rect = c.getBoundingClientRect();
  const w = Math.max(240, Math.round(rect.width));
  const h = Math.max(150, Math.round(rect.height));
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const targetW = Math.round(w * dpr);
  const targetH = Math.round(h * dpr);
  if (c.width !== targetW || c.height !== targetH) {
    c.width = targetW;
    c.height = targetH;
  }

  const ctx = c.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const padL = 40, padR = 14, padT = 14, padB = 24;
  const plotW = w - padL - padR;
  const plotH = h - padT - padB;

  ctx.clearRect(0, 0, w, h);
  const isLight = document.documentElement.getAttribute("data-theme") === "light";
  const gridCol = isLight ? "rgba(15,23,42,0.1)" : "rgba(148,163,184,0.16)";
  const axisTxt = isLight ? "#475569" : "#9AA8BF";

  // Y-axis gridlines & labels (0%, 50%, 100%)
  ctx.font = '11px "Segoe UI Variable", "Segoe UI", sans-serif';
  ctx.fillStyle = axisTxt;
  ctx.textAlign = "right";
  ctx.textBaseline = "middle";
  [0, 50, 100].forEach((val) => {
    const y = padT + plotH - (val / 100) * plotH;
    ctx.strokeStyle = gridCol;
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(padL, y);
    ctx.lineTo(w - padR, y);
    ctx.stroke();
    ctx.fillText(`${val}%`, padL - 6, y);
  });

  // Time axis labels (right-to-left: oldest on left, Now on right)
  const spanSec = Math.round(((MAX_POINTS - 1) * state.pollMs) / 1000);
  ctx.textAlign = "left";
  ctx.textBaseline = "top";
  ctx.fillText(`-${spanSec}s`, padL, h - padB + 6);
  ctx.textAlign = "center";
  ctx.fillText(`-${Math.round(spanSec / 2)}s`, padL + plotW / 2, h - padB + 6);
  ctx.textAlign = "right";
  ctx.fillText("Now", w - padR, h - padB + 6);

  // Plot helper: right-aligned so new data enters at the right and scrolls left
  const n = cpuArr.length;
  const xForIdx = (i) => {
    const slot = MAX_POINTS - n + i;
    return padL + (slot / (MAX_POINTS - 1)) * plotW;
  };
  const yForVal = (v) => padT + plotH - (Math.min(100, Math.max(0, v)) / 100) * plotH;

  const drawSeries = (arr, color, fillStart, fillEnd) => {
    if (arr.length < 2) return;
    const pts = arr.map((v, i) => ({ x: xForIdx(i), y: yForVal(v) }));

    // Soft gradient area fill
    const grad = ctx.createLinearGradient(0, padT, 0, padT + plotH);
    grad.addColorStop(0, fillStart);
    grad.addColorStop(1, fillEnd);
    ctx.beginPath();
    ctx.moveTo(pts[0].x, padT + plotH);
    ctx.lineTo(pts[0].x, pts[0].y);
    for (let i = 0; i < pts.length - 1; i++) {
      const mx = (pts[i].x + pts[i + 1].x) / 2;
      const my = (pts[i].y + pts[i + 1].y) / 2;
      ctx.quadraticCurveTo(pts[i].x, pts[i].y, mx, my);
    }
    const last = pts[pts.length - 1];
    ctx.lineTo(last.x, last.y);
    ctx.lineTo(last.x, padT + plotH);
    ctx.closePath();
    ctx.fillStyle = grad;
    ctx.fill();

    // Smooth spline stroke
    ctx.strokeStyle = color;
    ctx.lineWidth = 2.2;
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    ctx.beginPath();
    ctx.moveTo(pts[0].x, pts[0].y);
    for (let i = 0; i < pts.length - 1; i++) {
      const mx = (pts[i].x + pts[i + 1].x) / 2;
      const my = (pts[i].y + pts[i + 1].y) / 2;
      ctx.quadraticCurveTo(pts[i].x, pts[i].y, mx, my);
    }
    ctx.lineTo(last.x, last.y);
    ctx.stroke();
  };

  drawSeries(
    cpuArr,
    isLight ? "#6D28D9" : "#8B5CF6",
    isLight ? "rgba(109,40,217,0.18)" : "rgba(139,92,246,0.24)",
    "rgba(139,92,246,0.0)"
  );
  drawSeries(
    ramArr,
    "#10B981",
    isLight ? "rgba(16,185,129,0.14)" : "rgba(16,185,129,0.18)",
    "rgba(16,185,129,0.0)"
  );

  // Hover crosshair & tooltip
  const tipEl = tipId ? $(tipId) : null;
  if (hoverX !== null && n > 0 && hoverX >= padL && hoverX <= w - padR) {
    const ratio = (hoverX - padL) / plotW;
    const slot = Math.round(ratio * (MAX_POINTS - 1));
    const idx = slot - (MAX_POINTS - n);
    if (idx >= 0 && idx < n) {
      const cx = xForIdx(idx);
      ctx.strokeStyle = isLight ? "rgba(15,23,42,0.3)" : "rgba(241,245,249,0.35)";
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(cx, padT);
      ctx.lineTo(cx, padT + plotH);
      ctx.stroke();

      [ [cpuArr[idx], isLight ? "#6D28D9" : "#8B5CF6"], [ramArr[idx], "#10B981"] ].forEach(([v, col]) => {
        ctx.fillStyle = col;
        ctx.beginPath();
        ctx.arc(cx, yForVal(v), 4, 0, Math.PI * 2);
        ctx.fill();
      });

      if (tipEl) {
        const ts = state.timeHist[idx] || "";
        tipEl.innerHTML = `<strong>${esc(ts)}</strong> · CPU ${cpuArr[idx].toFixed(1)}% · RAM ${ramArr[idx]}%`;
        tipEl.classList.remove("hidden");
        const pctX = (cx / w) * 100;
        tipEl.style.left = pctX > 65 ? "auto" : `${Math.max(4, pctX + 2)}%`;
        tipEl.style.right = pctX > 65 ? `${Math.max(4, 100 - pctX + 2)}%` : "auto";
        tipEl.style.top = "8px";
      }
      return;
    }
  }
  if (tipEl) tipEl.classList.add("hidden");
}

function drawSparkline(canvasId, arr, color) {
  const c = $(canvasId);
  if (!c) return;
  const ctx = c.getContext("2d");
  const w = c.width, h = c.height;
  ctx.clearRect(0, 0, w, h);
  if (arr.length < 2) return;
  const maxV = Math.max(50, ...arr);
  const n = arr.length;
  ctx.strokeStyle = color;
  ctx.lineWidth = 1.8;
  ctx.beginPath();
  arr.forEach((v, i) => {
    const slot = MAX_POINTS - n + i;
    const x = (slot / (MAX_POINTS - 1)) * w;
    const y = h - (Math.min(maxV, v) / maxV) * (h - 4) - 2;
    if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.stroke();
}

function scheduleChartDraw() {
  if (state.rafChartId) return;
  state.rafChartId = requestAnimationFrame(() => {
    state.rafChartId = null;
    drawAllCharts();
  });
}

function drawAllCharts() {
  if (state.activeView === "dashboard") {
    drawTelemetryChart("dash-chart", "dash-chart-tip", state.cpuHist, state.ramHist);
    drawSparkline("net-spark", state.netHist, "#38BDF8");
  }
  if (state.activeView === "monitor") {
    drawTelemetryChart("mon-cpu-ram", "mon-chart-tip", state.cpuHist, state.ramHist);
    const nc = $("mon-net");
    if (nc) {
      const maxNet = Math.max(100, ...state.netHist);
      const norm = state.netHist.map((v) => (v / maxNet) * 100);
      drawTelemetryChart("mon-net", null, norm, [], null);
    }
  }
}

function attachChartHover(canvasId, tipId) {
  const c = $(canvasId);
  if (!c) return;
  c.addEventListener("mousemove", (e) => {
    const rect = c.getBoundingClientRect();
    const x = e.clientX - rect.left;
    drawTelemetryChart(canvasId, tipId, state.cpuHist, state.ramHist, x);
  });
  c.addEventListener("mouseleave", () => drawTelemetryChart(canvasId, tipId, state.cpuHist, state.ramHist, null));
}
attachChartHover("dash-chart", "dash-chart-tip");
attachChartHover("mon-cpu-ram", "mon-chart-tip");
window.addEventListener("resize", () => scheduleChartDraw());

// Telemetry Refresh
function barClassForPct(pct, defaultCls = "") {
  if (pct >= 90) return "bar-fill danger";
  if (pct >= 75) return "bar-fill warn";
  return `bar-fill ${defaultCls}`.trim();
}

async function refreshTelemetry() {
  if (!invoke || state.isRefreshing) return;
  state.isRefreshing = true;
  try {
    const [t, ext] = await Promise.all([invoke("get_live_telemetry"), invoke("get_extended_metrics")]);
    state.isAdmin = t.is_admin;
    setText("live-clock", t.timestamp);

    // Status-text footer (not button-like pills)
    setClass("admin-dot", `status-dot ${t.is_admin ? "ok" : "warn"}`);
    setText("admin-status-text", t.is_admin ? "Administrator" : "Standard Mode");
    $("btn-relaunch-admin").classList.toggle("hidden", t.is_admin);

    setText("dash-uptime", `Uptime: ${ext.uptime_fmt}`);
    setText("dash-os", ext.os_version);

    // CPU Card
    setText("cpu-usage", `${t.cpu_usage_pct.toFixed(1)}%`);
    setText("cpu-cores", `${t.cpu_cores} Threads`);
    setWidth("cpu-bar", Math.min(100, t.cpu_usage_pct));
    setClass("cpu-bar", barClassForPct(t.cpu_usage_pct, ""));
    setText("cpu-name", shortenCpuName(t.cpu_name));
    if ($("cpu-name").title !== t.cpu_name) $("cpu-name").title = t.cpu_name;

    // Memory Card
    setText("ram-usage", `${t.ram_used_gb.toFixed(1)} GB`);
    setText("proc-count", `${t.process_count} Processes`);
    setWidth("ram-bar", Math.min(100, t.ram_pct));
    setClass("ram-bar", barClassForPct(t.ram_pct, "ok"));
    setText("ram-detail", `${t.ram_free_gb.toFixed(1)} GB free of ${t.ram_total_gb.toFixed(1)} GB (${t.ram_pct}%)`);

    // GPU Card
    if (t.gpu) {
      $("gpu-card-label").textContent = `${t.gpu.vendor} GPU`;
      const shortGpu = shortenGpuName(t.gpu.name);
      if (t.gpu.temp_c !== null && t.gpu.temp_c !== undefined) {
        const temp = Math.round(t.gpu.temp_c);
        $("gpu-temp").textContent = `${temp}°C`;
        $("gpu-pstate").textContent = `Power ${t.gpu.pstate}`;
        $("gpu-pstate").title = `NVIDIA Performance State ${t.gpu.pstate} (P0 = full 3D load, P8 = idle)`;
        const vp = t.gpu.vram_total_mb ? Math.round((t.gpu.vram_used_mb / t.gpu.vram_total_mb) * 100) : 0;
        $("gpu-vram-bar").style.width = `${Math.min(100, vp)}%`;
        $("gpu-vram-bar").className = temp >= 90 ? "bar-fill danger" : temp >= 80 ? "bar-fill warn" : "bar-fill accent";
        $("gpu-detail").textContent = `${shortGpu} · ${t.gpu.vram_used_mb}/${t.gpu.vram_total_mb} MB`;
        $("gpu-detail").title = `${t.gpu.name} (Driver ${t.gpu.driver})`;
      } else {
        $("gpu-temp").textContent = t.gpu.vram_total_mb ? `${(t.gpu.vram_total_mb / 1024).toFixed(0)} GB VRAM` : "Integrated";
        $("gpu-pstate").textContent = "Active";
        $("gpu-vram-bar").style.width = "100%";
        $("gpu-vram-bar").className = "bar-fill accent";
        $("gpu-detail").textContent = shortGpu;
        $("gpu-detail").title = `${t.gpu.name} (Driver ${t.gpu.driver})`;
      }
    } else {
      $("gpu-temp").textContent = "Unavailable";
      $("gpu-detail").textContent = "No GPU telemetry exposed";
    }

    // Disk Card — consistent used-of-total + free below
    if (ext.drives.length > 0) {
      const c = ext.drives[0];
      const usedGb = Math.max(0, c.total_gb - c.free_gb).toFixed(0);
      $("disk-used-of").textContent = `${usedGb} GB used of ${c.total_gb.toFixed(0)} GB`;
      $("disk-pct").textContent = `${c.used_pct}% used`;
      $("disk-bar").style.width = `${c.used_pct}%`;
      $("disk-bar").className = barClassForPct(c.used_pct, "");
      $("disk-detail").textContent = `${c.free_gb.toFixed(0)} GB free on ${c.mount}`;
    }

    // Network throughput (Live Monitor + optional Dashboard card)
    const totNet = ext.net_rx_kbs + ext.net_tx_kbs;
    const netFmt = totNet >= 1024 ? `${(totNet / 1024).toFixed(1)} MB/s` : `${totNet.toFixed(1)} KB/s`;
    setText("net-live", netFmt);
    setText("net-detail", `Down ${ext.net_rx_kbs.toFixed(0)} KB/s · Up ${ext.net_tx_kbs.toFixed(0)} KB/s`);
    setText("mon-net-badge", netFmt);

    // Legend current values
    setText("leg-cpu", `${t.cpu_usage_pct.toFixed(1)}%`);
    setText("leg-ram", `${t.ram_pct}%`);

    state.cpuHist.push(t.cpu_usage_pct);
    state.ramHist.push(t.ram_pct);
    state.netHist.push(totNet);
    state.timeHist.push(t.timestamp);
    if (state.cpuHist.length > MAX_POINTS) {
      state.cpuHist.shift();
      state.ramHist.shift();
      state.netHist.shift();
      state.timeHist.shift();
    }
    scheduleChartDraw();

    // Only rebuild Monitor / Thermal DOM boxes when viewing those pages
    if (state.activeView === "monitor" || state.activeView === "thermal") {
      $("mon-gpu-box").innerHTML = t.gpu
        ? `<div class="row-item"><span>Adapter</span><strong>${esc(t.gpu.name)}</strong></div>
           <div class="row-item"><span>Temperature / State</span><span class="tabular">${t.gpu.temp_c !== null ? Math.round(t.gpu.temp_c) + "°C" : "Not reported"} · ${esc(t.gpu.pstate)}</span></div>
           <div class="row-item"><span>VRAM</span><span class="tabular">${t.gpu.vram_used_mb ?? "—"} / ${t.gpu.vram_total_mb ?? "—"} MB</span></div>`
        : `<div class="muted small">GPU telemetry not exposed on this hardware.</div>`;

      const gpuTempTxt = t.gpu && t.gpu.temp_c !== null ? `${Math.round(t.gpu.temp_c)}°C (${shortenGpuName(t.gpu.name)})` : "Not reported";
      const compTempTxt = ext.component_temp_c !== null ? `${Math.round(ext.component_temp_c)}°C (${ext.component_temp_label})` : ext.component_temp_label;
      const tempHtml = `
        <div class="row-item"><span>GPU Sensor</span><strong class="tabular">${esc(gpuTempTxt)}</strong></div>
        <div class="row-item"><span>System / ACPI Sensor</span><strong class="tabular">${esc(compTempTxt)}</strong></div>`;
      $("mon-temp-box").innerHTML = tempHtml;
      $("thermal-stats").innerHTML = tempHtml + (state.profile ? `<div class="row-item"><span>Device</span><strong>${esc(shortenHardwareModel(state.profile.manufacturer, state.profile.model))}</strong></div>` : "");
      $("mon-disk-box").innerHTML = ext.drives.map((d) => `<div class="row-item"><span>${esc(d.mount)}</span><span class="tabular">${(d.total_gb - d.free_gb).toFixed(0)} GB used / ${d.total_gb.toFixed(0)} GB (${d.used_pct}%)</span></div>`).join("");
    }
  } catch (e) { console.error(e); }
  finally { state.isRefreshing = false; }
}

// Health Ring Arc + Inactive Optimizations Links
const RING_CIRC = 2 * Math.PI * 35; // 219.91

function updateHealthRing(score) {
  const clamped = Math.max(0, Math.min(100, score));
  const offset = RING_CIRC * (1 - clamped / 100);
  const arc = $("score-arc");
  arc.style.strokeDasharray = RING_CIRC.toFixed(2);
  arc.style.strokeDashoffset = offset.toFixed(2);
  arc.className = `score-arc ${clamped >= 80 ? "" : clamped >= 55 ? "mid" : "low"}`;
  $("gaming-score").textContent = `${clamped}%`;
}

function jumpToTweak(tweakId) {
  state.activeCategory = "All";
  document.querySelectorAll("#tweak-cat-pills .filter-pill").forEach((p) => p.classList.toggle("active", p.dataset.cat === "All"));
  switchView("laptop");
  refreshTweaks().then(() => {
    const card = document.querySelector(`.tweak-card[data-tweak-id="${tweakId}"]`);
    if (card) {
      card.scrollIntoView({ behavior: "smooth", block: "center" });
      card.classList.add("highlight-pulse");
      setTimeout(() => card.classList.remove("highlight-pulse"), 2200);
    }
  });
}

function buildTweakCardHtml(item) {
  return `<article class="tweak-card ${item.enabled ? "is-on" : ""}" data-tweak-id="${esc(item.id)}">
    <div>
      <div class="tweak-top">
        <div>
          <div class="tweak-title">${esc(item.label)}</div>
          <div class="inline-actions" style="margin-top:4px;"><span class="badge">${esc(item.category)}</span><span class="badge">${esc(item.impact)}</span></div>
        </div>
        <label class="switch" aria-label="Toggle ${esc(item.label)}"><input type="checkbox" class="tweak-chk" data-id="${esc(item.id)}" ${item.enabled ? "checked" : ""}/><span class="slider"></span></label>
      </div>
      <p class="tweak-desc" style="margin-top:8px;">${esc(item.description)}</p>
    </div>
    <div class="tweak-foot"><span>Current: <strong>${esc(item.current)}</strong></span><span>Recommended: ${esc(item.recommended)}</span></div>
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
  updateHealthRing(snap.score);
  $("score-summary").textContent = `${snap.optimal_count} of ${snap.total_count} core optimizations active · Virtualization security (VBS): ${snap.vbs_running ? "On" : "Off"}`;
  $("tweak-count-badge").textContent = `${snap.optimal_count} / ${snap.total_count} optimal`;

  // Show inactive core optimizations with direct links
  const inactive = snap.items.filter((t) => !t.enabled && t.id !== "cool_mode" && t.id !== "disable_vbs");
  const strip = $("inactive-strip");
  if (inactive.length > 0) {
    strip.classList.remove("hidden");
    strip.innerHTML = `<span class="inactive-label">${inactive.length} inactive:</span>` +
      inactive.map((t) => `<button class="inactive-link" data-tid="${esc(t.id)}" type="button" title="Jump to ${esc(t.label)}">${esc(t.label)} &rarr;</button>`).join("");
    strip.querySelectorAll(".inactive-link").forEach((b) => b.addEventListener("click", () => jumpToTweak(b.dataset.tid)));
  } else {
    strip.classList.add("hidden");
  }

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

// Optimize for Gaming Preview Modal (Shows every change before applying)
function openOptimizePreviewModal() {
  const core = state.tweaks.filter((t) => t.id !== "cool_mode" && t.id !== "disable_vbs");
  const toChange = core.filter((t) => !t.enabled);
  const already = core.filter((t) => t.enabled);

  const listEl = $("opt-preview-list");
  if (toChange.length === 0) {
    listEl.innerHTML = `<div class="row-item"><span>All ${already.length} core gaming optimizations are already active. You can still toggle Cool Mode or VBS below.</span><span class="badge ok">Optimal</span></div>`;
  } else {
    listEl.innerHTML = toChange.map((t) => `
      <div class="row-item">
        <div class="row-main">
          <div class="row-title">${esc(t.label)} <span class="badge">${esc(t.category)}</span></div>
          <div class="row-sub">Current: ${esc(t.current)} &rarr; Recommended: <strong>${esc(t.recommended)}</strong></div>
        </div>
      </div>`).join("");
  }
  $("opt-modal-cool").checked = false;
  $("opt-modal-vbs").checked = false;
  $("optimize-preview-modal").classList.remove("hidden");
}

$("btn-apply-all").addEventListener("click", openOptimizePreviewModal);
$("btn-tweaks-apply-all").addEventListener("click", openOptimizePreviewModal);
$("btn-close-opt-modal").addEventListener("click", () => $("optimize-preview-modal").classList.add("hidden"));
$("btn-cancel-opt-modal").addEventListener("click", () => $("optimize-preview-modal").classList.add("hidden"));
$("btn-confirm-opt-modal").addEventListener("click", async () => {
  setBtnLoading("btn-confirm-opt-modal", true, "Applying...");
  try {
    const res = await invoke("apply_optimizations", {
      options: {
        power_plan: true,
        gpu_gaming: true,
        memory: true,
        network: true,
        bloat_and_errors: true,
        cool_mode: $("opt-modal-cool").checked,
        disable_vbs: $("opt-modal-vbs").checked,
      },
    });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    showToast(res.success ? "Gaming optimizations applied!" : "Run as Administrator to apply system settings", res.success ? "ok" : "error");
    if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    $("optimize-preview-modal").classList.add("hidden");
    await refreshTweaks();
    await refreshBackupInfo();
  } catch (e) { showToast(String(e), "error"); }
  finally { setBtnLoading("btn-confirm-opt-modal", false); }
});

// Profile & Header (Short hardware name + full details in tooltip)
async function loadProfileAndGuide() {
  if (!invoke) return;
  const p = await invoke("get_laptop_profile");
  state.profile = p;
  const shortModel = shortenHardwareModel(p.manufacturer, p.model);
  const fullSummary = `${p.manufacturer} ${p.model} · ${p.cpu_vendor} ${p.physical_cores}C/${p.logical_threads}T · ${p.primary_gpu_name} · ${p.display_resolution} @ ${p.display_refresh_hz}Hz`;
  $("page-subtitle").textContent = `${shortModel} · ${p.display_resolution} @ ${p.display_refresh_hz}Hz`;
  $("page-subtitle").title = fullSummary;

  $("cpu-profile-box").innerHTML = `<div class="row-item"><span>Processor</span><strong>${esc(p.cpu_vendor)} · ${p.physical_cores} Cores / ${p.logical_threads} Threads</strong></div>`;
  $("gpu-profile-box").innerHTML = `<div class="row-item"><span>Primary GPU</span><strong>${esc(p.primary_gpu_name)} (${esc(p.primary_gpu_vendor)})</strong></div><div class="row-item"><span>Display</span><span class="tabular">${esc(p.display_resolution)} @ ${p.display_refresh_hz}Hz</span></div>`;

  const guide = await invoke("get_gaming_guide");
  $("dynamic-guide-grid").innerHTML = guide.map((s) => `<article class="panel"><h3>${esc(s.title)}</h3><p class="muted small">${esc(s.subtitle)}</p><ul class="guide-list">${s.tips.map((t) => `<li>${esc(t)}</li>`).join("")}</ul></article>`).join("");
}

// Gaming Center + Dashboard Quick-Switch Sync
async function loadGamingMode() {
  if (!invoke) return;
  const s = await invoke("get_gaming_mode_state");
  $("btn-gm-stop").classList.toggle("hidden", !s.active);
  $("gm-status-box").innerHTML = s.active
    ? `<div><strong>Gaming Mode Active (${esc(s.profile)})</strong> since ${esc(s.started_at || "")}<div class="muted small">${s.changes_summary.map(esc).join(" · ")}</div></div><span class="badge ok">Active</span>`
    : `<span class="muted">Gaming Mode is inactive. Choose a profile and click Activate before launching a game.</span>`;

  // Sync Dashboard Quick-Switch cards
  const dashBadge = $("dash-gm-badge");
  const dashStop = $("btn-dash-gm-stop");
  if (dashBadge) {
    dashBadge.textContent = s.active ? `Active · ${s.profile}` : "Standby";
    dashBadge.className = s.active ? "badge ok" : "badge";
  }
  if (dashStop) dashStop.classList.toggle("hidden", !s.active);
  setText(
    "dash-gm-sub",
    s.active
      ? `Running ${s.profile} profile since ${s.started_at || "now"} — click End & Restore when finished`
      : "Choose a temporary session profile — restores cleanly when turned off"
  );
  document.querySelectorAll(".gm-profile-card").forEach((btn) => {
    btn.classList.toggle("active", Boolean(s.active && btn.dataset.gmProfile === s.profile));
  });
}

document.querySelectorAll(".gm-profile-card").forEach((btn) => {
  btn.addEventListener("click", async () => {
    const profile = btn.dataset.gmProfile;
    try {
      await invoke("start_gaming_mode", { profile, gameName: null });
      if ($("gm-profile")) $("gm-profile").value = profile;
      showToast(`Gaming Mode (${profile}) activated`, "ok");
      appendLog("ok", "Gaming Mode", `Activated ${profile} profile from Dashboard.`);
      loadGamingMode();
    } catch (e) {
      showToast(String(e), "error");
    }
  });
});
$("btn-dash-gm-stop")?.addEventListener("click", async () => {
  try {
    await invoke("stop_gaming_mode");
    showToast("Gaming Mode ended & settings restored", "ok");
    appendLog("ok", "Gaming Mode", "Ended session and restored previous power settings.");
    loadGamingMode();
  } catch (e) {
    showToast(String(e), "error");
  }
});
async function loadGames() {
  try {
    const games = await invoke("get_detected_games");
    if (games.length === 0) {
      $("games-library").innerHTML = `<div class="empty-state"><img src="assets/empty-games.svg" width="160" alt="" aria-hidden="true"/><strong>No Steam or Epic Games found</strong><span>Games installed in standard Steam or Epic library folders appear here automatically.</span></div>`;
      return;
    }
    $("games-library").innerHTML = games.map((g) => `<div class="row-item"><div class="row-main"><div class="row-title">${esc(g.name)} <span class="badge">${esc(g.launcher)}</span></div><div class="row-sub" title="${esc(g.install_dir)}">${esc(g.install_dir)}</div></div><select class="input-box game-prof-sel" data-id="${esc(g.id)}"><option ${g.profile === "Balanced" ? "selected" : ""}>Balanced</option><option ${g.profile === "Competitive" ? "selected" : ""}>Competitive</option><option ${g.profile === "Quality" ? "selected" : ""}>Quality</option></select></div>`).join("");
    $("games-library").querySelectorAll(".game-prof-sel").forEach((sel) => sel.addEventListener("change", async (e) => {
      try {
        await invoke("set_game_profile", { gameId: e.target.dataset.id, profile: e.target.value });
        showToast(`Saved ${e.target.value} profile`, "ok");
      } catch (err) {
        showToast(String(err), "error");
      }
    }));
  } catch (e) {
    showToast(`Game scan failed: ${e}`, "error");
  }
}
$("btn-games-refresh").addEventListener("click", loadGames);
$("btn-gm-start").addEventListener("click", async () => {
  const profile = $("gm-profile").value;
  try {
    await invoke("start_gaming_mode", { profile, gameName: null });
    showToast(`Gaming Mode (${profile}) activated`, "ok");
    appendLog("ok", "Gaming Mode", `Activated ${profile} profile.`);
    loadGamingMode();
  } catch (e) {
    showToast(String(e), "error");
  }
});
$("btn-gm-stop").addEventListener("click", async () => {
  try {
    await invoke("stop_gaming_mode");
    showToast("Gaming Mode ended — temporary changes restored", "ok");
    appendLog("ok", "Gaming Mode", "Restored previous session settings.");
    loadGamingMode();
  } catch (e) {
    showToast(String(e), "error");
  }
});

// RAM Booster
async function loadRamOverview() {
  const m = await invoke("get_ram_overview");
  $("ram-cards").innerHTML = `
    <div class="metric-card"><div class="metric-title">Total Memory</div><div class="metric-value">${m.total_gb} GB</div></div>
    <div class="metric-card"><div class="metric-title">Used Memory</div><div class="metric-value">${m.used_gb} GB</div></div>
    <div class="metric-card"><div class="metric-title">Available</div><div class="metric-value">${m.available_gb} GB</div></div>
    <div class="metric-card"><div class="metric-title">Cached / Pressure</div><div class="metric-value">${m.cached_gb} GB · ${m.pressure_pct}%</div></div>`;
  if (state.ramBeforeGb !== null) {
    const diff = (state.ramBeforeGb - m.used_gb).toFixed(2);
    $("ram-compare").textContent = `Before snapshot: ${state.ramBeforeGb} GB used → Now: ${m.used_gb} GB used (${diff >= 0 ? "-" + diff : "+" + Math.abs(diff)} GB)`;
  }
  $("ram-proc-table").innerHTML = `<table><thead><tr><th>Process</th><th>PID</th><th>Memory</th><th>Action</th></tr></thead><tbody>${m.top_processes.map((p) => `<tr><td><strong>${esc(p.name)}</strong> ${p.protected ? `<span class="badge">System</span>` : ""}</td><td class="tabular">${p.pid}</td><td class="tabular">${p.memory_mb} MB</td><td>${p.protected ? `<span class="muted">Protected</span>` : `<button class="btn btn-danger-outline btn-xs ram-close" data-pid="${p.pid}" type="button">Close App</button>`}</td></tr>`).join("")}</tbody></table>`;
  $("ram-proc-table").querySelectorAll(".ram-close").forEach((b) => b.addEventListener("click", async () => {
    try { const msg = await invoke("close_process", { pid: Number(b.dataset.pid) }); showToast(msg, "ok"); appendLog("ok", "RAM", msg); loadRamOverview(); }
    catch (e) { showToast(String(e), "error"); }
  }));
}
$("btn-ram-refresh").addEventListener("click", loadRamOverview);
$("btn-ram-snap").addEventListener("click", async () => {
  const m = await invoke("get_ram_overview");
  state.ramBeforeGb = m.used_gb;
  $("ram-compare").textContent = `Recorded Before Snapshot: ${m.used_gb} GB used (${m.pressure_pct}% pressure).`;
});

// Benchmarks
async function loadBenchHistory() {
  const list = await invoke("get_benchmark_history");
  const base = list.find((r) => r.is_baseline);
  if (base && list.length >= 2 && list[0].id !== base.id) {
    const cur = list[0];
    const cpuDelta = (((cur.cpu_score - base.cpu_score) / Math.max(1, base.cpu_score)) * 100).toFixed(1);
    $("bench-delta").textContent = `Latest (${cur.label}) vs Baseline (${base.label}): CPU Score ${base.cpu_score} → ${cur.cpu_score} (${cpuDelta >= 0 ? "+" : ""}${cpuDelta}%) · Memory ${base.mem_mb_per_sec} → ${cur.mem_mb_per_sec} MB/s`;
  }
  $("bench-history").innerHTML = list.length === 0
    ? `<div class="muted small" style="padding:12px;">No benchmarks recorded yet.</div>`
    : `<table><thead><tr><th>Label</th><th>Time</th><th>CPU Score</th><th>Memory MB/s</th><th>Disk W / R MB/s</th><th>RAM %</th></tr></thead><tbody>${list.map((r) => `<tr><td><strong>${esc(r.label)}</strong> ${r.is_baseline ? `<span class="badge ok">Baseline</span>` : ""}</td><td class="tabular">${esc(r.timestamp)}</td><td class="tabular">${r.cpu_score} (${r.cpu_ms}ms)</td><td class="tabular">${r.mem_mb_per_sec}</td><td class="tabular">${r.disk_write_mb_s} / ${r.disk_read_mb_s}</td><td class="tabular">${r.ram_used_pct}%</td></tr>`).join("")}</tbody></table>`;
}
async function execBench(isBaseline, btnId) {
  setBtnLoading(btnId, true, "Running...");
  try {
    const r = await invoke("run_benchmark", { label: $("bench-label").value.trim(), isBaseline });
    showToast(`Benchmark complete: CPU Score ${r.cpu_score}`, "ok");
    appendLog("ok", "Benchmark", `${r.label}: CPU ${r.cpu_score}, Mem ${r.mem_mb_per_sec} MB/s`);
    await loadBenchHistory();
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading(btnId, false); }
}
$("btn-bench-base").addEventListener("click", () => execBench(true, "btn-bench-base"));
$("btn-bench-run").addEventListener("click", () => execBench(false, "btn-bench-run"));

// Network Ping
$("btn-ping").addEventListener("click", async () => {
  setBtnLoading("btn-ping", true, "Testing...");
  try {
    const res = await invoke("run_ping_test");
    $("net-ping-grid").innerHTML = res.map((r) => `<div class="cat-card"><strong>${esc(r.label)} (${esc(r.target)})</strong><div class="metric-value">${r.avg_ms} ms</div><div class="muted small">Jitter ${r.jitter_ms}ms · Loss ${r.loss_pct}%</div></div>`).join("") || `<div class="muted small">Offline — no network gateway responded.</div>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-ping", false); }
});

// Storage Analyzer
async function scanStorage() {
  setBtnLoading("btn-st-scan", true, "Scanning...");
  try {
    const rep = await invoke("scan_storage_folder", { path: $("st-path").value.trim() });
    state.stParent = rep.parent_path;
    $("btn-st-up").disabled = !rep.parent_path;
    $("st-summary").textContent = `${rep.path} — ${rep.total_files} files (${rep.total_fmt})`;
    $("st-results").innerHTML = rep.entries.map((e) => `<div class="row-item ${e.is_dir ? "clickable" : ""}" ${e.is_dir ? `data-dir="${esc(e.full_path)}"` : ""}><div class="row-main"><div class="row-title">${e.is_dir ? "[Folder] " : ""}${esc(e.name)} <span class="badge tabular">${e.pct.toFixed(1)}%</span></div><div class="bar-track" style="margin-top:4px;"><div class="bar-fill accent" style="width:${Math.min(100, Math.max(1, e.pct))}%"></div></div></div><span class="badge ok tabular">${esc(e.size_fmt)}</span></div>`).join("");
    $("st-results").querySelectorAll("[data-dir]").forEach((el) => el.addEventListener("click", () => { $("st-path").value = el.dataset.dir; scanStorage(); }));
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-st-scan", false); }
}
$("btn-st-scan").addEventListener("click", scanStorage);
$("btn-st-up").addEventListener("click", () => { if (state.stParent) { $("st-path").value = state.stParent; scanStorage(); } });

// Startup, Processes, Cleaner, Tools, Drivers, Security
async function loadStartup() {
  const items = await invoke("get_startup_apps");
  $("startup-list").innerHTML = items.map((e) => `<div class="row-item"><div class="row-main"><div class="row-title">${esc(e.name)} <span class="badge">${esc(e.scope_label)}</span></div><div class="row-sub" title="${esc(e.command)}">${esc(e.command)}</div></div><label class="switch"><input type="checkbox" class="st-sw" data-id="${esc(e.id)}" ${e.enabled ? "checked" : ""}/><span class="slider"></span></label></div>`).join("");
  $("startup-list").querySelectorAll(".st-sw").forEach((c) => c.addEventListener("change", async (ev) => {
    try { const m = await invoke("toggle_startup_app", { id: ev.target.dataset.id, enable: ev.target.checked }); showToast(m, "ok"); appendLog("ok", "Startup", m); }
    catch (err) { ev.target.checked = !ev.target.checked; showToast(String(err), "error"); }
  }));
}
$("btn-startup-refresh").addEventListener("click", loadStartup);

async function loadProcesses() {
  state.allProcesses = await invoke("get_all_processes");
  renderAllProcesses();
}
function renderAllProcesses() {
  const q = ($("proc-search").value || "").toLowerCase();
  const list = state.allProcesses.filter((p) => !q || p.name.toLowerCase().includes(q) || String(p.pid).includes(q));
  $("all-proc-table").innerHTML = `<table><thead><tr><th>Process</th><th>PID</th><th>Memory</th><th>Action</th></tr></thead><tbody>${list.slice(0, 150).map((p) => `<tr><td><strong>${esc(p.name)}</strong> ${p.high_resource ? `<span class="badge warn">High</span>` : ""} ${p.protected ? `<span class="badge">System</span>` : ""}</td><td class="tabular">${p.pid}</td><td class="tabular">${p.memory_mb} MB</td><td>${p.protected ? `<span class="muted">Protected</span>` : `<button class="btn btn-danger-outline btn-xs pkill" data-pid="${p.pid}" type="button">End Task</button>`}</td></tr>`).join("")}</tbody></table>`;
  $("all-proc-table").querySelectorAll(".pkill").forEach((b) => b.addEventListener("click", async () => {
    try { const m = await invoke("close_process", { pid: Number(b.dataset.pid) }); showToast(m, "ok"); loadProcesses(); }
    catch (e) { showToast(String(e), "error"); }
  }));
}
$("btn-proc-refresh").addEventListener("click", loadProcesses);
$("proc-search").addEventListener("input", renderAllProcesses);

async function scanCleaner() {
  setBtnLoading("btn-clean-scan", true, "Scanning...");
  try {
    const rep = await invoke("scan_cleaner_junk");
    $("btn-clean-run").disabled = rep.total_files === 0;
    $("clean-cats").innerHTML = rep.categories.map((c) => `<label class="cat-card ${state.cleanSelected.has(c.id) ? "selected" : ""}"><div class="cat-card-top"><strong>${esc(c.label)}</strong><input type="checkbox" class="cc-chk" data-id="${esc(c.id)}" ${state.cleanSelected.has(c.id) ? "checked" : ""}/></div><div class="metric-value compact">${esc(c.total_fmt)}</div><div class="muted small">${c.file_count} file(s)</div></label>`).join("");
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
    showToast(res.message, "ok"); appendLog("ok", "PC Cleaner", res.message); scanCleaner();
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-clean-run", false); }
});

document.querySelectorAll(".win-tool").forEach((b) => b.addEventListener("click", async () => {
  try { const m = await invoke("open_win_tool", { tool: b.dataset.tool }); showToast(m, "ok"); appendLog("ok", "Tools", m); }
  catch (e) { showToast(String(e), "error"); }
}));

$("btn-drv-refresh").addEventListener("click", async () => {
  setBtnLoading("btn-drv-refresh", true, "Scanning...");
  try {
    const list = await invoke("get_driver_inventory");
    $("drivers-table").innerHTML = `<table><thead><tr><th>Class</th><th>Device</th><th>Vendor</th><th>Version</th><th>Date</th></tr></thead><tbody>${list.map((d) => `<tr><td><span class="badge">${esc(d.device_class)}</span></td><td><strong>${esc(d.device_name)}</strong></td><td class="muted">${esc(d.manufacturer)}</td><td class="tabular">${esc(d.version)}</td><td class="tabular">${esc(d.date)}</td></tr>`).join("")}</tbody></table>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-drv-refresh", false); }
});

function fmtTriStateBadge(val, trueLbl = "Active", falseLbl = "Disabled") {
  if (val === true) return `<span class="badge ok">${trueLbl}</span>`;
  if (val === false) return `<span class="badge high">${falseLbl}</span>`;
  return `<span class="badge warn">Unknown</span>`;
}
function fmtTriStateWord(val) {
  if (val === true) return "On";
  if (val === false) return "Off";
  return "Unknown";
}
async function loadSecurity() {
  try {
    const s = await invoke("get_security_center");
    const errNote = s.probe_error ? `<div class="row-item"><span class="muted small">Probe note</span><span class="badge warn">${esc(s.probe_error)}</span></div>` : "";
    $("sec-info").innerHTML = `${errNote}<div class="row-item"><span>Microsoft Defender</span>${fmtTriStateBadge(s.defender_enabled, "Active", "Disabled")}</div>
      <div class="row-item"><span>Real-Time Protection</span>${fmtTriStateBadge(s.realtime_protection, "On", "Off")}</div>
      <div class="row-item"><span>Definition Age</span><span class="tabular">${s.signature_age_days >= 0 ? s.signature_age_days + " day(s)" : "Unknown"}</span></div>`;
    const fwCls = (s.firewall_domain === true && s.firewall_private === true && s.firewall_public === true) ? "ok" : (s.firewall_domain === false || s.firewall_private === false || s.firewall_public === false) ? "high" : "warn";
    $("sec-fw").innerHTML = `<div class="row-item"><span>Firewall (Domain / Private / Public)</span><span class="badge ${fwCls}">${fmtTriStateWord(s.firewall_domain)} / ${fmtTriStateWord(s.firewall_private)} / ${fmtTriStateWord(s.firewall_public)}</span></div>
      <div class="row-item"><span>Secure Boot</span>${fmtTriStateBadge(s.secure_boot, "Enabled", "Disabled")}</div>
      <div class="row-item"><span>Windows Update Service</span><span class="badge">${esc(s.windows_update_service)}</span></div>`;
  } catch (e) {
    showToast(`Security scan failed: ${e}`, "error");
  }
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

// Restore Center & Diff-Before-Undo
async function refreshBackupInfo() {
  const info = await invoke("get_backup_info");
  $("backup-dot").className = `status-dot ${info.exists ? "ok" : ""}`;
  $("backup-status-text").textContent = info.exists ? "Backup Saved" : "Auto-Backup Ready";
  $("backup-status-badge").textContent = info.exists ? "Active" : "None";
  $("bk-model").textContent = info.laptop_model || "Current PC";
  $("bk-date").textContent = info.created_at || "Auto-saved before first change";
  $("bk-counts").textContent = `${info.adapters_count} adapter(s) · ${info.services_count} service(s)`;
  $("bk-path").textContent = info.path;
}
function renderDiffRows(container, items, selSet, onChange) {
  container.innerHTML = items.map((i) => `<label class="diff-row status-${esc(i.status)}"><input type="checkbox" class="dchk" data-k="${esc(i.key)}" ${selSet.has(i.key) ? "checked" : ""} ${i.status === "unchanged" ? "disabled" : ""}/><div><strong>${esc(i.label)}</strong> <span class="badge ${i.status === "external" ? "warn" : "ok"}">${i.status === "external" ? "External Change" : "VoltOpt"}</span><div class="small muted">Now: ${esc(i.current_value)} &rarr; Backup: ${esc(i.backup_value)}</div></div></label>`).join("") || `<div class="muted small">All backed-up settings match your original snapshot.</div>`;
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
  $("audit-diff-warning").textContent = `${rep.external_changed_count} setting(s) changed externally (Windows Update, driver, or OEM app) and are unchecked by default.`;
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
  try {
    const keys = state.diffReport?.has_backup ? Array.from(state.modalSel) : null;
    const res = await invoke("undo_optimizations", { selectedKeys: keys });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    showToast(res.success ? "Selected settings restored!" : "Some settings failed to restore — check Activity Log", res.success ? "ok" : "error");
    if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    $("undo-diff-modal").classList.add("hidden");
    refreshTweaks(); refreshInlineDiff();
  } catch (e) { showToast(String(e), "error"); }
});
$("btn-audit-restore-selected").addEventListener("click", async () => {
  try {
    const res = await invoke("undo_optimizations", { selectedKeys: Array.from(state.auditSel) });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    showToast(res.success ? "Selected settings restored!" : "Some settings failed to restore — check Activity Log", res.success ? "ok" : "error");
    if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    refreshTweaks(); refreshInlineDiff();
  } catch (e) { showToast(String(e), "error"); }
});
$("btn-refresh-diff").addEventListener("click", refreshInlineDiff);
$("btn-save-backup-now").addEventListener("click", async () => {
  try { await invoke("create_backup_now"); showToast("Verified backup snapshot saved!", "ok"); refreshBackupInfo(); }
  catch (e) { showToast(String(e), "error"); }
});
$("btn-export-backup").addEventListener("click", async () => {
  try { const p = await invoke("export_backup_file"); showToast(`Exported backup to ${p}`, "ok"); }
  catch (e) { showToast(String(e), "error"); }
});

async function loadRestorePoints() {
  const pts = await invoke("get_system_restore_points");
  $("rp-list").innerHTML = pts.map((p) => `<div class="row-item"><span>#${p.sequence_number} · ${esc(p.description)}</span><span class="small muted">${esc(p.created_at)}</span></div>`).join("") || `<div class="muted small">No restore points returned (Admin may be required).</div>`;
}
$("btn-rp-refresh").addEventListener("click", loadRestorePoints);
$("btn-rp-create").addEventListener("click", async () => {
  setBtnLoading("btn-rp-create", true, "Creating...");
  try { const m = await invoke("create_system_restore_point", { desc: $("rp-desc").value.trim() }); showToast(m, "ok"); $("rp-desc").value = ""; loadRestorePoints(); }
  catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-rp-create", false); }
});

// Deep Audit
$("btn-run-audit").addEventListener("click", async () => {
  setBtnLoading("btn-run-audit", true, "Scanning...");
  try {
    const rep = await invoke("run_deep_audit");
    state.lastAuditText = rep.raw_report;
    $("audit-meta").textContent = `${rep.computer_name} · ${rep.os_summary}`;
    $("audit-raw").textContent = rep.raw_report;
    $("btn-save-audit").disabled = false;
    $("audit-findings").innerHTML = rep.findings.map((f) => `<div class="row-item"><span><span class="badge">${esc(f.severity)}</span> <strong>${esc(f.category)}</strong> — ${esc(f.message)}</span></div>`).join("") || `<div class="row-item"><span class="badge ok">Clean</span> All checks optimal.</div>`;
  } catch (e) { showToast(String(e), "error"); } finally { setBtnLoading("btn-run-audit", false); }
});
$("btn-save-audit").addEventListener("click", async () => {
  if (!state.lastAuditText) return;
  try {
    const p = await invoke("save_audit_report", { reportText: state.lastAuditText });
    showToast(`Saved report to ${p}`, "ok");
  } catch (e) { showToast(String(e), "error"); }
});

// Escape closes open modals
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    $("optimize-preview-modal").classList.add("hidden");
    $("undo-diff-modal").classList.add("hidden");
  }
});

// Non-overlapping Recursive Polling with Window Visibility Pause
function stopPolling() {
  if (state.pollTimer) {
    clearTimeout(state.pollTimer);
    state.pollTimer = null;
  }
}

async function pollLoop() {
  stopPolling();
  if (document.visibilityState === "hidden") return;
  await refreshTelemetry();
  if (document.visibilityState !== "hidden") {
    const isLiveView = state.activeView === "dashboard" || state.activeView === "monitor" || state.activeView === "thermal";
    const delay = isLiveView ? state.pollMs : Math.max(state.pollMs * 2, 5000);
    state.pollTimer = setTimeout(pollLoop, delay);
  }
}

function startPolling() {
  stopPolling();
  if (document.visibilityState !== "hidden") {
    state.pollTimer = setTimeout(pollLoop, state.pollMs);
  }
}

document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") {
    stopPolling();
  } else {
    pollLoop();
  }
});

$("sel-poll").addEventListener("change", (e) => { state.pollMs = Number(e.target.value) || 2500; startPolling(); showToast(`Refresh interval set to ${state.pollMs / 1000}s`, "ok"); });
$("btn-refresh-all").addEventListener("click", () => { refreshTelemetry(); refreshTweaks(); showToast("Metrics refreshed", "ok"); });
const openGh = () => invoke("open_external_url", { url: "https://github.com/YounesBDz/voltopt" });
$("btn-open-github").addEventListener("click", openGh);
$("btn-about-gh").addEventListener("click", openGh);
$("btn-relaunch-admin").addEventListener("click", () => invoke("relaunch_as_admin").catch((e) => showToast(String(e), "error")));

// Init
loadProfileAndGuide();
loadGamingMode();
refreshTelemetry().then(startPolling);
refreshTweaks();
refreshBackupInfo();
