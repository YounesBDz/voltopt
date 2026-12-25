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
  diffReport: null,
  auditDiffFilter: "changed",
  auditSelectedKeys: new Set(),
  modalSelectedKeys: new Set(),
  modalShowUnchanged: false,
  modalSourceBtnId: null,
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
    if (view === "backup") {
      refreshBackupInfo();
      refreshInlineDiff();
    }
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

// Diff Row Renderer (shared by Inline Backup Audit & Pre-Undo Modal)
function renderDiffRows(containerEl, items, selectedSet, onToggle) {
  if (!items || items.length === 0) {
    containerEl.innerHTML = `<div class="muted small">No settings match this filter.</div>`;
    return;
  }

  containerEl.innerHTML = items
    .map((item) => {
      const isUnchanged = item.status === "unchanged";
      const isChecked = !isUnchanged && selectedSet.has(item.key);
      const statusBadge =
        item.status === "voltopt"
          ? `<span class="badge ok">Changed by VoltOpt</span>`
          : item.status === "external"
          ? `<span class="badge warn">External Change</span>`
          : `<span class="badge">Unchanged</span>`;
      const rebootBadge = item.needs_reboot ? `<span class="badge">Restart</span>` : "";

      const valuesHtml = isUnchanged
        ? `<div class="diff-values">
             <span class="diff-val-now">Current &amp; Backup: ${escapeHtml(item.current_value)}</span>
           </div>`
        : `<div class="diff-values">
             <span class="diff-val-now">Now: ${escapeHtml(item.current_value)}</span>
             <span class="diff-arrow">&rarr;</span>
             <span class="diff-val-backup">Backup: ${escapeHtml(item.backup_value)}</span>
           </div>`;

      return `
        <label class="diff-row status-${escapeHtml(item.status)}">
          <input type="checkbox" class="diff-check" data-key="${escapeHtml(item.key)}" ${isChecked ? "checked" : ""} ${isUnchanged ? "disabled" : ""} />
          <div>
            <div class="diff-row-head">
              <span class="diff-row-title">${escapeHtml(item.label)}</span>
              <div class="diff-row-badges">
                <span class="badge">${escapeHtml(item.category)}</span>
                ${statusBadge}
                ${rebootBadge}
              </div>
            </div>
            ${valuesHtml}
          </div>
        </label>`;
    })
    .join("");

  containerEl.querySelectorAll(".diff-check").forEach((chk) => {
    chk.addEventListener("change", (e) => {
      const key = e.target.dataset.key;
      if (e.target.checked) selectedSet.add(key);
      else selectedSet.delete(key);
      if (onToggle) onToggle();
    });
  });
}

function buildStatsBadgesHtml(rep) {
  const extCls = rep.external_changed_count > 0 ? "warn" : "";
  return `
    <span class="badge ok">${rep.voltopt_changed_count} VoltOpt</span>
    <span class="badge ${extCls}">${rep.external_changed_count} External</span>
    <span class="badge">${rep.unchanged_count} Unchanged</span>
  `;
}

function buildExternalWarningText(count) {
  return `${count} setting(s) differ from your backup but do not match what VoltOpt set — likely modified by a Windows feature update, driver install, or OEM utility. They are unchecked by default so Restore will not silently overwrite newer values. Review and check any you still want to revert.`;
}

// Inline Backup Diff & Change Audit
function updateAuditRestoreButton() {
  const btn = $("btn-audit-restore-selected");
  if (!btn) return;
  const count = state.auditSelectedKeys.size;
  const label = btn.querySelector(".btn-label");
  if (label) label.textContent = `Restore Selected (${count})`;
  btn.disabled = count === 0 || state.busy;
}

function renderInlineDiff() {
  const rep = state.diffReport;
  const listEl = $("audit-diff-list");
  const statsEl = $("audit-diff-stats");
  const warnEl = $("audit-diff-warning");

  if (!rep) {
    listEl.innerHTML = `<div class="muted small">Click "Refresh Diff" to compare current Windows settings against your backup snapshot.</div>`;
    return;
  }

  if (!rep.has_backup) {
    statsEl.innerHTML = `<span class="badge warn">No backup snapshot yet</span>`;
    warnEl.classList.add("hidden");
    listEl.innerHTML = `<div class="muted small">No backup.json exists yet. Click "Save Backup Now" or apply a tweak to capture your baseline snapshot first.</div>`;
    updateAuditRestoreButton();
    return;
  }

  statsEl.innerHTML = buildStatsBadgesHtml(rep);

  if (rep.external_changed_count > 0) {
    warnEl.textContent = buildExternalWarningText(rep.external_changed_count);
    warnEl.classList.remove("hidden");
  } else {
    warnEl.classList.add("hidden");
  }

  let filtered = rep.items;
  if (state.auditDiffFilter === "changed") {
    filtered = rep.items.filter((i) => i.status !== "unchanged");
  } else if (state.auditDiffFilter === "voltopt") {
    filtered = rep.items.filter((i) => i.status === "voltopt");
  } else if (state.auditDiffFilter === "external") {
    filtered = rep.items.filter((i) => i.status === "external");
  }

  if (filtered.length === 0 && state.auditDiffFilter === "changed") {
    listEl.innerHTML = `<div class="muted small">All ${rep.unchanged_count} backed-up settings currently match your original snapshot.</div>`;
  } else {
    renderDiffRows(listEl, filtered, state.auditSelectedKeys, updateAuditRestoreButton);
  }
  updateAuditRestoreButton();
}

async function refreshInlineDiff() {
  if (!invoke) return;
  setBtnLoading("btn-refresh-diff", true, "Comparing...");
  try {
    const rep = await invoke("get_undo_diff");
    state.diffReport = rep;
    state.auditSelectedKeys = new Set(
      rep.items.filter((i) => i.selected_by_default).map((i) => i.key)
    );
    renderInlineDiff();
  } catch (err) {
    $("audit-diff-list").innerHTML = `<div class="muted small">Failed to load diff: ${escapeHtml(err)}</div>`;
  } finally {
    setBtnLoading("btn-refresh-diff", false);
  }
}

// Pre-Undo Diff Confirmation Modal
function updateModalConfirmButton() {
  const btn = $("btn-confirm-undo-modal");
  const footNote = $("undo-modal-foot-note");
  const label = btn.querySelector(".btn-label");
  const rep = state.diffReport;

  if (!rep) {
    btn.disabled = true;
    return;
  }

  if (!rep.has_backup) {
    if (label) label.textContent = "Restore Windows Defaults";
    btn.disabled = state.busy;
    footNote.textContent = "No backup.json found — will apply clean Windows 11 defaults.";
    return;
  }

  const count = state.modalSelectedKeys.size;
  if (label) label.textContent = `Restore Selected (${count})`;
  btn.disabled = count === 0 || state.busy;

  const extSelected = rep.items.filter(
    (i) => i.status === "external" && state.modalSelectedKeys.has(i.key)
  ).length;
  if (extSelected > 0) {
    footNote.textContent = `Includes ${extSelected} externally-modified setting(s) you opted to overwrite.`;
  } else if (count > 0) {
    footNote.textContent = `${count} setting(s) will be reverted to your backup snapshot.`;
  } else {
    footNote.textContent = "Select at least one setting to restore, or click Cancel.";
  }
}

function renderUndoModalBody() {
  const rep = state.diffReport;
  const bodyEl = $("undo-modal-body");
  const toolbarEl = $("undo-modal-toolbar");
  const statsEl = $("undo-modal-stats");
  const warnEl = $("undo-modal-warning");
  const subEl = $("undo-modal-sub");

  if (!rep) return;

  if (!rep.has_backup) {
    subEl.textContent = "No baseline backup snapshot found on this laptop.";
    toolbarEl.classList.add("hidden");
    warnEl.textContent =
      "No backup.json exists yet. Proceeding will restore clean Windows 11 defaults (Balanced power plan, DHCP DNS, RSC ON, System Managed Pagefile, and Hypervisor Auto).";
    warnEl.classList.remove("hidden");
    bodyEl.innerHTML = `<div class="muted small">Tip: In the future, VoltOpt automatically saves a snapshot before your first tweak so you can see a per-setting diff here.</div>`;
    updateModalConfirmButton();
    return;
  }

  subEl.textContent = `Backup for ${rep.backup_laptop_model || "this laptop"} · captured ${rep.backup_created_at || ""}`;
  toolbarEl.classList.remove("hidden");
  statsEl.innerHTML = buildStatsBadgesHtml(rep);

  if (rep.external_changed_count > 0) {
    warnEl.textContent = buildExternalWarningText(rep.external_changed_count);
    warnEl.classList.remove("hidden");
  } else {
    warnEl.classList.add("hidden");
  }

  const visibleItems = state.modalShowUnchanged
    ? rep.items
    : rep.items.filter((i) => i.status !== "unchanged");

  if (visibleItems.length === 0) {
    bodyEl.innerHTML = `<div class="muted small">Everything already matches your saved backup (${rep.unchanged_count} settings checked). Toggle "Show unchanged" to inspect all backed-up values.</div>`;
  } else {
    renderDiffRows(bodyEl, visibleItems, state.modalSelectedKeys, updateModalConfirmButton);
  }
  updateModalConfirmButton();
}

async function openUndoDiffModal(sourceBtnId) {
  if (!invoke || state.busy) return;
  state.modalSourceBtnId = sourceBtnId;
  state.modalShowUnchanged = false;
  $("chk-modal-show-unchanged").checked = false;

  const modal = $("undo-diff-modal");
  modal.classList.remove("hidden");
  $("undo-modal-sub").textContent = "Comparing live Windows settings against your saved backup...";
  $("undo-modal-toolbar").classList.add("hidden");
  $("undo-modal-warning").classList.add("hidden");
  $("undo-modal-body").innerHTML = `<div class="muted small">Scanning current settings...</div>`;
  $("undo-modal-foot-note").textContent = "";
  $("btn-confirm-undo-modal").disabled = true;

  try {
    const rep = await invoke("get_undo_diff");
    state.diffReport = rep;
    state.modalSelectedKeys = new Set(
      rep.items.filter((i) => i.selected_by_default).map((i) => i.key)
    );
    state.auditSelectedKeys = new Set(state.modalSelectedKeys);
    renderUndoModalBody();
    renderInlineDiff();
  } catch (err) {
    $("undo-modal-body").innerHTML = `<div class="muted small">Failed to compare settings: ${escapeHtml(err)}</div>`;
  }
}

function closeUndoDiffModal() {
  if (state.busy) return;
  $("undo-diff-modal").classList.add("hidden");
}

// Execute Selective or Full Undo
async function executeUndo(selectedKeys, triggerBtnId, closeModalAfter = false) {
  if (!invoke || state.busy) return;
  state.busy = true;
  setBtnLoading(triggerBtnId, true, "Restoring...");
  clearLog();
  appendLog(
    "info",
    "Undo",
    selectedKeys
      ? `Restoring ${selectedKeys.length} selected setting(s) from laptop backup...`
      : "Restoring Windows defaults..."
  );

  try {
    const res = await invoke("undo_optimizations", { selectedKeys });
    res.steps.forEach((s) => appendLog(s.status, s.category, s.message));
    if (res.success) {
      showToast("Selected backup settings restored! Restart recommended.", "ok");
      if (res.needs_reboot) $("reboot-banner").classList.remove("hidden");
      if (closeModalAfter) $("undo-diff-modal").classList.add("hidden");
    } else {
      showToast(res.steps[0]?.message || "Run as Administrator to restore backup", "error");
    }
    await refreshTweakStatuses();
    await refreshBackupInfo();
    await refreshInlineDiff();
  } catch (err) {
    appendLog("error", "Undo", String(err));
    showToast(`Restore failed: ${err}`, "error");
  } finally {
    setBtnLoading(triggerBtnId, false);
    state.busy = false;
    updateAuditRestoreButton();
    updateModalConfirmButton();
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
$("btn-undo-all").addEventListener("click", () => openUndoDiffModal("btn-undo-all"));
$("btn-backup-undo-all").addEventListener("click", () => openUndoDiffModal("btn-backup-undo-all"));

// Inline Audit Diff Events
document.querySelectorAll("#audit-diff-filters .filter-pill").forEach((pill) => {
  pill.addEventListener("click", () => {
    document.querySelectorAll("#audit-diff-filters .filter-pill").forEach((p) => p.classList.remove("active"));
    pill.classList.add("active");
    state.auditDiffFilter = pill.dataset.diffFilter;
    renderInlineDiff();
  });
});

$("btn-refresh-diff").addEventListener("click", refreshInlineDiff);
$("btn-audit-restore-selected").addEventListener("click", () => {
  const keys = Array.from(state.auditSelectedKeys);
  if (keys.length > 0) executeUndo(keys, "btn-audit-restore-selected", false);
});

// Undo Modal Events
$("btn-close-undo-modal").addEventListener("click", closeUndoDiffModal);
$("btn-cancel-undo-modal").addEventListener("click", closeUndoDiffModal);
$("undo-diff-modal").addEventListener("click", (e) => {
  if (e.target === $("undo-diff-modal")) closeUndoDiffModal();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !$("undo-diff-modal").classList.contains("hidden")) {
    closeUndoDiffModal();
  }
});

$("btn-modal-sel-voltopt").addEventListener("click", () => {
  if (!state.diffReport) return;
  state.modalSelectedKeys = new Set(
    state.diffReport.items.filter((i) => i.status === "voltopt").map((i) => i.key)
  );
  renderUndoModalBody();
});
$("btn-modal-sel-all").addEventListener("click", () => {
  if (!state.diffReport) return;
  state.modalSelectedKeys = new Set(
    state.diffReport.items.filter((i) => i.status !== "unchanged").map((i) => i.key)
  );
  renderUndoModalBody();
});
$("btn-modal-sel-none").addEventListener("click", () => {
  state.modalSelectedKeys.clear();
  renderUndoModalBody();
});
$("chk-modal-show-unchanged").addEventListener("change", (e) => {
  state.modalShowUnchanged = e.target.checked;
  renderUndoModalBody();
});
$("btn-confirm-undo-modal").addEventListener("click", () => {
  if (!state.diffReport) return;
  const keys = state.diffReport.has_backup ? Array.from(state.modalSelectedKeys) : null;
  executeUndo(keys, "btn-confirm-undo-modal", true);
});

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
    await refreshInlineDiff();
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
