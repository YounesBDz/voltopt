const invoke = window.__TAURI__?.core?.invoke;

const state = {
  isAdmin: false,
  profile: null,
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

function setBusy(busy) {
  state.busy = busy;
  for (const id of ["btn-apply-all", "btn-undo-all", "btn-apply-selected", "btn-undo-selected", "btn-run-audit", "btn-refresh-all"]) {
    const el = $(id);
    if (el) el.disabled = busy;
  }
}

function updateHeaderForView(view) {
  const hw = state.profile
    ? `${state.profile.manufacturer} ${state.profile.model} · ${state.profile.cpu_vendor} ${state.profile.physical_cores}C/${state.profile.logical_threads}T · ${state.profile.primary_gpu_name} · ${state.profile.display_resolution} @ ${state.profile.display_refresh_hz}Hz`
    : "Universal Windows Laptop Optimizer";

  const meta = {
    dashboard: ["Universal Laptop Telemetry & Gaming Readiness", hw],
    tweaks: ["Universal Gaming Optimization Tweaks", hw],
    audit: ["Complete Laptop Hardware & Event Log Audit", "100% read-only audit of CPU, GPU, RAM channels, Battery, SMART, Network & Event Logs"],
    guide: ["Personalized Gaming Guide (Auto-Tuned to This Laptop)", hw],
  };
  const [title, sub] = meta[view] || ["Laptop Gaming Optimizer", hw];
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
  });
});

// Load Universal Laptop Profile & Dynamic Guide
async function loadProfileAndGuide() {
  if (!invoke) return;
  try {
    const p = await invoke("get_laptop_profile");
    state.profile = p;
    updateHeaderForView(document.querySelector(".nav-btn.active")?.dataset.view || "dashboard");

    $("gpu-card-label").textContent = `${p.primary_gpu_vendor} GPU`;
    $("net-card-label").textContent = `${p.active_net_type} (${p.active_net_name})`;
    updateBackupBadge(p.has_backup);

    const sections = await invoke("get_gaming_guide");
    const grid = $("dynamic-guide-grid");
    grid.innerHTML = sections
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
    console.error("Profile load error:", err);
  }
}

function updateBackupBadge(hasBackup) {
  const pill = $("backup-pill");
  if (!pill) return;
  if (hasBackup) {
    pill.className = "badge ok";
    pill.textContent = "Original Backup Saved";
  } else {
    pill.className = "badge";
    pill.textContent = "Auto-Backup on Apply";
  }
}

// Live Telemetry Poll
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
      pillText.textContent = "Administrator Mode";
      relaunchBtn.classList.add("hidden");
    } else {
      pill.className = "status-pill warn";
      pillText.textContent = "Standard User (Read-Only)";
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
        // AMD / Intel universal display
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

// Live Tweaks Status
async function refreshTweakStatuses() {
  if (!invoke) return;
  try {
    const snap = await invoke("get_tweak_statuses");
    updateBackupBadge(snap.has_backup);
    $("gaming-score").textContent = snap.score;
    const ring = $("score-ring");
    ring.className = `score-ring ${snap.score >= 85 ? "high" : snap.score >= 55 ? "mid" : "low"}`;
    $("score-summary").textContent =
      `${snap.optimal_count} of ${snap.total_count} universal checks optimal · VBS/Hypervisor: ${snap.vbs_running ? "Running" : "Off"}`;
    $("tweak-count-badge").textContent = `${snap.optimal_count} / ${snap.total_count} optimal`;

    const tbody = $("tweaks-tbody");
    tbody.innerHTML = snap.items
      .map((item) => {
        const statusBadge = item.optimal
          ? `<span class="badge ok">OPTIMAL</span>`
          : `<span class="badge ${item.impact === "High" ? "high" : "warn"}">NEEDS FIX</span>`;
        return `<tr>
          <td>${statusBadge}</td>
          <td>${escapeHtml(item.category)}</td>
          <td><strong>${escapeHtml(item.label)}</strong></td>
          <td class="mono">${escapeHtml(item.current)}</td>
          <td class="mono muted">${escapeHtml(item.recommended)}</td>
          <td>${escapeHtml(item.impact)}</td>
        </tr>`;
      })
      .join("");
  } catch (err) {
    appendLog("error", "Status", String(err));
  }
}

// Ping Test
async function runPingTest() {
  if (!invoke) return;
  $("btn-ping").disabled = true;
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
    } else {
      $("ping-avg").textContent = "ERR";
      $("ping-detail").textContent = "Ping test failed";
    }
  } catch (err) {
    $("ping-detail").textContent = String(err);
  } finally {
    $("btn-ping").disabled = false;
  }
}

// Apply Optimizations
async function handleApply(useGranular) {
  if (!invoke || state.busy) return;
  setBusy(true);
  clearLog();
  appendLog("info", "Optimizer", "Capturing per-laptop backup & applying gaming optimizations...");

  const options = {
    power_plan: useGranular ? $("chk-power").checked : true,
    gpu_gaming: useGranular ? $("chk-gpu").checked : true,
    memory: useGranular ? $("chk-memory").checked : true,
    network: useGranular ? $("chk-network").checked : true,
    bloat_and_errors: useGranular ? $("chk-bloat").checked : true,
    cool_mode: $("opt-cool-mode").checked,
    disable_vbs: $("opt-disable-vbs").checked,
  };

  try {
    const res = await invoke("apply_optimizations", { options });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.needs_reboot) {
      $("reboot-banner").classList.remove("hidden");
    }
    await refreshTweakStatuses();
  } catch (err) {
    appendLog("error", "Apply", String(err));
  } finally {
    setBusy(false);
  }
}

// Undo Optimizations
async function handleUndo() {
  if (!invoke || state.busy) return;
  setBusy(true);
  clearLog();
  appendLog("info", "Undo", "Restoring this laptop's saved backup settings...");
  try {
    const res = await invoke("undo_optimizations");
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.needs_reboot) {
      $("reboot-banner").classList.remove("hidden");
    }
    await refreshTweakStatuses();
  } catch (err) {
    appendLog("error", "Undo", String(err));
  } finally {
    setBusy(false);
  }
}

// Deep Audit
async function handleDeepAudit() {
  if (!invoke || state.busy) return;
  setBusy(true);
  $("audit-raw").textContent = "Running full hardware, OS, SMART, Battery, Network & Event Log audit...";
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
  } catch (err) {
    $("audit-raw").textContent = `Audit failed: ${err}`;
  } finally {
    setBusy(false);
  }
}

// Wire Events
$("btn-apply-all").addEventListener("click", () => handleApply(false));
$("btn-apply-selected").addEventListener("click", () => handleApply(true));
$("btn-undo-all").addEventListener("click", handleUndo);
$("btn-undo-selected").addEventListener("click", handleUndo);
$("btn-refresh-all").addEventListener("click", () => {
  loadProfileAndGuide();
  refreshTelemetry();
  refreshTweakStatuses();
});
$("btn-ping").addEventListener("click", runPingTest);
$("btn-run-audit").addEventListener("click", handleDeepAudit);

$("btn-copy-audit").addEventListener("click", async () => {
  if (!state.lastAuditText) return;
  try {
    await navigator.clipboard.writeText(state.lastAuditText);
    $("save-path-note").textContent = "Copied to clipboard!";
  } catch (err) {
    $("save-path-note").textContent = `Copy failed: ${err}`;
  }
});

$("btn-save-audit").addEventListener("click", async () => {
  if (!invoke || !state.lastAuditText) return;
  try {
    const saved = await invoke("save_audit_report", { reportText: state.lastAuditText });
    $("save-path-note").textContent = `Saved: ${saved}`;
  } catch (err) {
    $("save-path-note").textContent = `Save error: ${err}`;
  }
});

$("btn-relaunch-admin").addEventListener("click", async () => {
  if (!invoke) return;
  try {
    await invoke("relaunch_as_admin");
  } catch (err) {
    appendLog("error", "Admin", `Relaunch cancelled or failed: ${err}`);
  }
});

// Initial load & 2.5s telemetry loop
loadProfileAndGuide().then(() => {
  refreshTelemetry();
  refreshTweakStatuses();
});
setInterval(refreshTelemetry, 2500);
