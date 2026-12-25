// VoltOpt — Universal Offline Laptop Gaming Optimizer
// Author: YounesBDz (https://github.com/YounesBDz)
// Repository: https://github.com/YounesBDz/voltopt
// License: MIT

const invoke = window.__TAURI__?.core?.invoke;

const state = {
  isAdmin: false,
  profile: null,
  tweaks: [],
  activeCategory: "All",
  lastAuditText: "",
  busy: false,
};

function $(id) { return document.getElementById(id); }

function escapeHtml(str) {
  return String(str)
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function showToast(message, type = "ok") {
  const container = $("toast-container");
  const el = document.createElement("div");
  el.className = `toast ${type}`;
  el.textContent = message;
  container.appendChild(el);
  setTimeout(() => {
    el.style.opacity = "0";
    el.style.transition = "opacity 220ms ease";
    setTimeout(() => el.remove(), 240);
  }, 3200);
}

function setBtnLoading(btnId, loading, loadingText) {
  const btn = $(btnId);
  if (!btn) return;
  const spinner = btn.querySelector(".spinner");
  const icon = btn.querySelector(".btn-icon");
  const label = btn.querySelector(".btn-label");
  if (loading) {
    btn.disabled = true;
    if (!btn.dataset.origLabel && label) btn.dataset.origLabel = label.textContent;
    if (spinner) spinner.classList.remove("hidden");
    if (icon) icon.classList.add("hidden");
    if (label && loadingText) label.textContent = loadingText;
  } else {
    btn.disabled = false;
    if (spinner) spinner.classList.add("hidden");
    if (icon) icon.classList.remove("hidden");
    if (label && btn.dataset.origLabel) label.textContent = btn.dataset.origLabel;
  }
}

function appendLog(status, category, message) {
  const box = $("action-log");
  const line = document.createElement("div");
  line.className = `log-line ${status}`;
  const tag = status === "ok" ? "[OK]" : status === "warn" ? "[WARN]" : status === "error" ? "[ERR]" : "[INFO]";
  line.textContent = `${tag} [${category}] ${message}`;
  box.appendChild(line);
  box.scrollTop = box.scrollHeight;
}

function clearLog() {
  $("action-log").innerHTML = "";
}

function updateHeaderForView(view) {
  const hw = state.profile
    ? `${state.profile.manufacturer} ${state.profile.model} · ${state.profile.cpu_vendor} ${state.profile.physical_cores}C/${state.profile.logical_threads}T · ${state.profile.primary_gpu_name} · ${state.profile.display_resolution} @ ${state.profile.display_refresh_hz}Hz`
    : "Universal Offline Laptop Gaming Optimizer";

  const meta = {
    dashboard: ["VoltOpt Live Dashboard", hw],
    tweaks: ["Manual Settings Control (ON / OFF)", "Toggle any of the 15 settings individually — auto-backed up before your first change"],
    backup: ["Backup & Undo Center", "Save, export, or restore this laptop's exact original configuration"],
    audit: ["Complete Offline Laptop Audit", "100% read-only audit of CPU, GPU, RAM channels, Battery, SMART, Network & Event Logs"],
    guide: ["Custom Gaming Guide", hw],
  };
  const [title, sub] = meta[view] || ["VoltOpt", hw];
  $("page-title").textContent = title;
  $("page-subtitle").textContent = sub;
}

// Navigation
document.querySelectorAll(".nav-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    const view = btn.dataset.view;
    document.querySelectorAll(".nav-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
    btn.classList.add("active");
    $(`view-${view}`).classList.add("active");
    updateHeaderForView(view);
    if (view === "backup") refreshBackupInfo();
  });
});

// Category Filter Pills
document.querySelectorAll(".filter-pill").forEach((pill) => {
  pill.addEventListener("click", () => {
    document.querySelectorAll(".filter-pill").forEach((p) => p.classList.remove("active"));
    pill.classList.add("active");
    state.activeCategory = pill.dataset.cat;
    renderManualTweaks();
  });
});

// Render all 15 Manual ON/OFF Setting Cards
function renderManualTweaks() {
  const grid = $("manual-tweaks-list");
  const filtered =
    state.activeCategory === "All"
      ? state.tweaks
      : state.tweaks.filter((t) => t.category === state.activeCategory);

  if (filtered.length === 0) {
    grid.innerHTML = `<div class="panel muted">No settings in this category.</div>`;
    return;
  }

  grid.innerHTML = filtered
    .map((item) => {
      const impactCls =
        item.impact === "High"
          ? "high"
          : item.impact === "Caution"
          ? "high"
          : item.impact === "Thermal"
          ? "thermal"
          : "warn";
      const cardCls = `tweak-card ${item.enabled ? "is-on" : ""} ${item.impact === "Caution" ? "is-caution" : ""}`;
      const rebootTag = item.needs_reboot ? `<span class="badge">Restart</span>` : "";

      return `
        <article class="${cardCls}" id="card-${escapeHtml(item.id)}">
          <div>
            <div class="tweak-top">
              <div>
                <div class="tweak-title">${escapeHtml(item.label)}</div>
                <div class="tweak-badges">
                  <span class="badge">${escapeHtml(item.category)}</span>
                  <span class="badge ${impactCls}">${escapeHtml(item.impact)}</span>
                  ${rebootTag}
                </div>
              </div>
              <div class="switch-wrap">
                <span class="spinner spinner-xs hidden" id="spin-${escapeHtml(item.id)}" aria-hidden="true"></span>
                <label class="switch" aria-label="Toggle ${escapeHtml(item.label)}">
                  <input type="checkbox" class="manual-toggle-input" data-id="${escapeHtml(item.id)}" ${item.enabled ? "checked" : ""} />
                  <span class="slider"></span>
                </label>
              </div>
            </div>
            <p class="tweak-desc" style="margin-top:9px;">${escapeHtml(item.description)}</p>
          </div>
          <div class="tweak-foot">
            <span class="mono">Now: <strong>${escapeHtml(item.current)}</strong></span>
            <span class="mono muted">Rec: ${escapeHtml(item.recommended)}</span>
          </div>
        </article>`;
    })
    .join("");

  // Attach change listeners to every switch
  grid.querySelectorAll(".manual-toggle-input").forEach((input) => {
    input.addEventListener("change", async (e) => {
      const id = e.target.dataset.id;
      const enable = e.target.checked;
      await handleSingleToggle(id, enable, e.target);
    });
  });
}

async function handleSingleToggle(id, enable, checkboxEl) {
  if (!invoke) return;
  const card = $(`card-${id}`);
  const spin = $(`spin-${id}`);
  if (card) card.classList.add("is-loading");
  if (spin) spin.classList.remove("hidden");

  try {
    const res = await invoke("toggle_setting", { id, enable });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.success) {
      const msg = res.steps[0]?.message || `${id} updated`;
      showToast(msg, "ok");
      if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    } else {
      checkboxEl.checked = !enable;
      showToast(res.steps[0]?.message || "Administrator mode required", "error");
    }
    await refreshTweakStatuses();
    await refreshBackupInfo();
  } catch (err) {
    checkboxEl.checked = !enable;
    showToast(`Toggle error: ${err}`, "error");
  } finally {
    if (card) card.classList.remove("is-loading");
    if (spin) spin.classList.add("hidden");
  }
}

// Load Profile & Dynamic Guide
async function loadProfileAndGuide() {
  if (!invoke) return;
  try {
    const p = await invoke("get_laptop_profile");
    state.profile = p;
    updateHeaderForView(document.querySelector(".nav-btn.active")?.dataset.view || "dashboard");

    $("gpu-card-label").textContent = `${p.primary_gpu_vendor} GPU`;
    $("net-card-label").textContent = `${p.active_net_type} (${p.active_net_name})`;

    const sections = await invoke("get_gaming_guide");
    $("dynamic-guide-grid").innerHTML = sections
      .map(
        (sec) => `
        <article class="panel">
          <h3>${escapeHtml(sec.title)}</h3>
          <p class="muted small" style="margin-top:4px;">${escapeHtml(sec.subtitle)}</p>
          <ul class="guide-list">
            ${sec.tips.map((tip) => `<li>${escapeHtml(tip)}</li>`).join("")}
          </ul>
        </article>`
      )
      .join("");
  } catch (err) {
    console.error("Profile error:", err);
  }
}

async function refreshBackupInfo() {
  if (!invoke) return;
  try {
    const info = await invoke("get_backup_info");
    const pill = $("backup-pill");
    const badge = $("backup-status-badge");
    if (info.exists) {
      pill.className = "badge ok";
      pill.textContent = "Backup Saved";
      badge.className = "badge ok";
      badge.textContent = "Backup Active";
      $("bk-model").textContent = info.laptop_model || "This Laptop";
      $("bk-date").textContent = info.created_at || "Saved";
      $("bk-counts").textContent = `${info.adapters_count} network adapter(s) · ${info.services_count} service(s) + Power/Registry/VBS`;
      $("bk-path").textContent = info.path;
    } else {
      pill.className = "badge";
      pill.textContent = "Auto-Backup Ready";
      badge.className = "badge warn";
      badge.textContent = "No Snapshot Yet";
      $("bk-model").textContent = state.profile ? `${state.profile.manufacturer} ${state.profile.model}` : "Current Laptop";
      $("bk-date").textContent = "Will auto-save before your first tweak";
      $("bk-counts").textContent = "Power, GPU, Memory, Network, Services, VBS";
      $("bk-path").textContent = info.path;
    }
  } catch (err) {
    console.error("Backup info error:", err);
  }
}

// Live Telemetry
async function refreshTelemetry() {
  if (!invoke) return;
  try {
    const t = await invoke("get_live_telemetry");
    state.isAdmin = t.is_admin;
    $("live-clock").textContent = t.timestamp;

    const pill = $("admin-pill");
    const pillText = $("admin-pill-text");
    const relaunchBtn = $("btn-relaunch-admin");
    if (t.is_admin) {
      pill.className = "status-pill ok";
      pillText.textContent = "Administrator";
      relaunchBtn.classList.add("hidden");
    } else {
      pill.className = "status-pill warn";
      pillText.textContent = "Standard Mode";
      relaunchBtn.classList.remove("hidden");
    }

    $("cpu-usage").textContent = `${t.cpu_usage_pct.toFixed(1)}%`;
    $("cpu-cores").textContent = `${t.cpu_cores}T · ${t.cpu_freq_mhz} MHz`;
    $("cpu-bar").style.width = `${Math.min(100, Math.max(0, t.cpu_usage_pct))}%`;
    $("cpu-name").textContent = t.cpu_name;

    $("ram-usage").textContent = `${t.ram_used_gb.toFixed(2)} GB`;
    $("proc-count").textContent = `${t.process_count} procs`;
    $("ram-bar").style.width = `${Math.min(100, Math.max(0, t.ram_pct))}%`;
    const chTxt = state.profile ? ` · ${state.profile.ram_channels}` : "";
    $("ram-detail").textContent = `${t.ram_free_gb.toFixed(2)} GB free / ${t.ram_total_gb.toFixed(1)} GB (${t.ram_pct}%)${chTxt}`;

    if (t.gpu) {
      $("gpu-card-label").textContent = `${t.gpu.vendor} GPU`;
      if (t.gpu.temp_c !== null && t.gpu.temp_c !== undefined) {
        $("gpu-temp").textContent = `${Math.round(t.gpu.temp_c)}°C`;
        const wStr = t.gpu.power_w !== null ? ` · ${t.gpu.power_w.toFixed(1)}W` : "";
        $("gpu-pstate").textContent = `${t.gpu.pstate}${wStr}`;
        const vramPct =
          t.gpu.vram_total_mb && t.gpu.vram_used_mb !== null
            ? (t.gpu.vram_used_mb / t.gpu.vram_total_mb) * 100
            : 0;
        $("gpu-vram-bar").style.width = `${Math.min(100, vramPct)}%`;
        $("gpu-detail").textContent = `${t.gpu.name} · ${t.gpu.vram_used_mb}/${t.gpu.vram_total_mb} MB VRAM`;
      } else {
        const vramGb = t.gpu.vram_total_mb ? `${(t.gpu.vram_total_mb / 1024).toFixed(0)} GB VRAM` : "Shared VRAM";
        $("gpu-temp").textContent = vramGb;
        $("gpu-pstate").textContent = t.gpu.pstate;
        $("gpu-vram-bar").style.width = "100%";
        $("gpu-detail").textContent = `${t.gpu.name} · Driver ${t.gpu.driver}`;
      }
    }
  } catch (err) {
    console.error("Telemetry error:", err);
  }
}

async function refreshTweakStatuses() {
  if (!invoke) return;
  try {
    const snap = await invoke("get_tweak_statuses");
    state.tweaks = snap.items;
    $("gaming-score").textContent = snap.score;
    const ring = $("score-ring");
    ring.className = `score-ring ${snap.score >= 85 ? "high" : snap.score >= 55 ? "mid" : "low"}`;
    $("score-summary").textContent =
      `${snap.optimal_count} of ${snap.total_count} core checks optimal · VBS/Hypervisor: ${snap.vbs_running ? "Running" : "Off"}`;
    $("tweak-count-badge").textContent = `${snap.optimal_count} / ${snap.total_count} core optimal`;
    renderManualTweaks();
  } catch (err) {
    appendLog("error", "Status", String(err));
  }
}

// Ping Test
async function runPingTest() {
  if (!invoke) return;
  setBtnLoading("btn-ping", true, "Pinging...");
  $("ping-avg").textContent = "...";
  $("ping-detail").textContent = "Measuring router, 1.1.1.1 & 8.8.8.8...";
  try {
    const results = await invoke("run_ping_test");
    if (results.length > 0) {
      const cf = results.find((r) => r.target === "1.1.1.1") || results[0];
      const gw = results.find((r) => r.label.includes("Gateway"));
      $("ping-avg").textContent = `${cf.avg_ms} ms`;
      const gwTxt = gw ? `Router ${gw.avg_ms}ms (jitter ${gw.jitter_ms}ms) · ` : "";
      $("ping-detail").textContent = `${gwTxt}1.1.1.1 jitter ${cf.jitter_ms}ms · Loss ${cf.loss_pct}%`;
      showToast(`Ping: ${cf.avg_ms}ms (jitter ${cf.jitter_ms}ms)`, "ok");
    } else {
      $("ping-avg").textContent = "Offline";
      $("ping-detail").textContent = "No active network gateway detected (offline mode)";
      showToast("Offline mode — no network gateway detected", "warn");
    }
  } catch (err) {
    $("ping-detail").textContent = String(err);
  } finally {
    setBtnLoading("btn-ping", false);
  }
}

// Apply All Core Gaming Settings
async function handleApplyAll(sourceBtnId) {
  if (!invoke || state.busy) return;
  state.busy = true;
  setBtnLoading(sourceBtnId, true, "Applying...");
  clearLog();
  appendLog("info", "VoltOpt", "Capturing backup & applying all gaming settings...");

  const options = {
    power_plan: true,
    gpu_gaming: true,
    memory: true,
    network: true,
    bloat_and_errors: true,
    cool_mode: $("opt-cool-mode").checked,
    disable_vbs: $("opt-disable-vbs").checked,
  };

  try {
    const res = await invoke("apply_optimizations", { options });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.success) {
      showToast("All gaming settings applied! Restart recommended.", "ok");
      if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    } else {
      showToast(res.steps[0]?.message || "Run as Administrator to apply settings", "error");
    }
    await refreshTweakStatuses();
    await refreshBackupInfo();
  } catch (err) {
    appendLog("error", "Apply", String(err));
    showToast(`Apply failed: ${err}`, "error");
  } finally {
    setBtnLoading(sourceBtnId, false);
    state.busy = false;
  }
}

// Undo All (Restore Backup)
async function handleUndoAll(sourceBtnId) {
  if (!invoke || state.busy) return;
  state.busy = true;
  setBtnLoading(sourceBtnId, true, "Restoring...");
  clearLog();
  appendLog("info", "Undo", "Restoring saved laptop backup...");

  try {
    const res = await invoke("undo_optimizations");
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.success) {
      showToast("Original backup restored! Restart recommended.", "ok");
      if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
    } else {
      showToast(res.steps[0]?.message || "Run as Administrator to restore backup", "error");
    }
    await refreshTweakStatuses();
    await refreshBackupInfo();
  } catch (err) {
    appendLog("error", "Undo", String(err));
    showToast(`Restore failed: ${err}`, "error");
  } finally {
    setBtnLoading(sourceBtnId, false);
    state.busy = false;
  }
}

// Deep Audit
async function handleDeepAudit() {
  if (!invoke || state.busy) return;
  state.busy = true;
  setBtnLoading("btn-run-audit", true, "Scanning...");
  $("audit-raw").textContent = "Running full offline hardware, OS, SMART, Battery & Event Log audit...";
  $("audit-findings").innerHTML = `<div class="muted small">Scanning laptop... please wait a few seconds.</div>`;

  try {
    const rep = await invoke("run_deep_audit");
    state.lastAuditText = rep.raw_report;
    $("audit-meta").textContent = `${rep.computer_name} · ${rep.os_summary} · ${rep.hardware_summary}`;
    $("audit-raw").textContent = rep.raw_report;
    $("btn-copy-audit").disabled = false;
    $("btn-save-audit").disabled = false;

    const list = $("audit-findings");
    if (rep.findings.length === 0) {
      list.innerHTML = `<div class="finding-row"><span class="badge ok">CLEAN</span><span>All checked settings are optimal with 0 issues detected.</span></div>`;
    } else {
      list.innerHTML = rep.findings
        .map((f) => {
          const cls = f.severity === "HIGH" || f.severity === "CRITICAL" ? "high" : f.severity === "WARN" ? "warn" : "ok";
          return `<div class="finding-row"><span class="badge ${cls}">${escapeHtml(f.severity)}</span><strong>${escapeHtml(f.category)}</strong><span>${escapeHtml(f.message)}</span></div>`;
        })
        .join("");
    }
    showToast(`Audit complete (${rep.findings.length} finding(s))`, "ok");
  } catch (err) {
    $("audit-raw").textContent = `Audit failed: ${err}`;
    showToast(`Audit error: ${err}`, "error");
  } finally {
    setBtnLoading("btn-run-audit", false);
    state.busy = false;
  }
}

// Wire Events
$("btn-apply-all").addEventListener("click", () => handleApplyAll("btn-apply-all"));
$("btn-tweaks-apply-all").addEventListener("click", () => handleApplyAll("btn-tweaks-apply-all"));
$("btn-undo-all").addEventListener("click", () => handleUndoAll("btn-undo-all"));
$("btn-backup-undo-all").addEventListener("click", () => handleUndoAll("btn-backup-undo-all"));

$("btn-refresh-all").addEventListener("click", async () => {
  setBtnLoading("btn-refresh-all", true, "Refreshing...");
  await Promise.all([loadProfileAndGuide(), refreshTelemetry(), refreshTweakStatuses(), refreshBackupInfo()]);
  setBtnLoading("btn-refresh-all", false);
  showToast("Live status refreshed", "ok");
});

$("btn-ping").addEventListener("click", runPingTest);
$("btn-run-audit").addEventListener("click", handleDeepAudit);

$("btn-save-backup-now").addEventListener("click", async () => {
  if (!invoke) return;
  setBtnLoading("btn-save-backup-now", true, "Saving...");
  try {
    await invoke("create_backup_now");
    await refreshBackupInfo();
    showToast("Fresh laptop settings backup saved!", "ok");
  } catch (err) {
    showToast(`Backup failed: ${err}`, "error");
  } finally {
    setBtnLoading("btn-save-backup-now", false);
  }
});

$("btn-export-backup").addEventListener("click", async () => {
  if (!invoke) return;
  setBtnLoading("btn-export-backup", true, "Exporting...");
  try {
    const dest = await invoke("export_backup_file");
    $("backup-export-note").textContent = `Exported to: ${dest}`;
    showToast("Backup JSON exported!", "ok");
  } catch (err) {
    $("backup-export-note").textContent = String(err);
    showToast(String(err), "warn");
  } finally {
    setBtnLoading("btn-export-backup", false);
  }
});

$("btn-copy-audit").addEventListener("click", async () => {
  if (!state.lastAuditText) return;
  try {
    await navigator.clipboard.writeText(state.lastAuditText);
    $("save-path-note").textContent = "Copied to clipboard!";
    showToast("Audit report copied to clipboard", "ok");
  } catch (err) {
    showToast(`Copy failed: ${err}`, "error");
  }
});

$("btn-save-audit").addEventListener("click", async () => {
  if (!invoke || !state.lastAuditText) return;
  try {
    const saved = await invoke("save_audit_report", { reportText: state.lastAuditText });
    $("save-path-note").textContent = `Saved: ${saved}`;
    showToast("Audit report saved as .TXT", "ok");
  } catch (err) {
    showToast(`Save error: ${err}`, "error");
  }
});

$("btn-relaunch-admin").addEventListener("click", async () => {
  if (!invoke) return;
  try {
    await invoke("relaunch_as_admin");
  } catch (err) {
    showToast(`Admin elevation cancelled: ${err}`, "warn");
  }
});

$("btn-open-github").addEventListener("click", async () => {
  if (!invoke) return;
  try {
    await invoke("open_external_url", { url: "https://github.com/YounesBDz/voltopt" });
    showToast("Opened github.com/YounesBDz/voltopt", "ok");
  } catch (err) {
    showToast(`Could not open browser: ${err}`, "warn");
  }
});

// Init
loadProfileAndGuide().then(() => {
  refreshTelemetry();
  refreshTweakStatuses();
  refreshBackupInfo();
});
setInterval(refreshTelemetry, 2500);
