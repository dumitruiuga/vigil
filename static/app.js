"use strict";

/* ---------- i18n ---------- */
const I18N = {
  en: {
    tagline: "System & Container Monitor", live: "Live", cpu: "CPU", memory: "Memory", gpu: "GPU", network: "Network",
    temperatures: "Temperatures", system: "System", disks: "Disks",
    containers: "Containers", files: "Files", topProcesses: "Top processes",
    topHint: "by CPU, refreshed every second", name: "Name", image: "Image",
    state: "State", ports: "Ports", actions: "Actions", memoryLabel: "Memory",
    cores: "Cores", load: "Load", used: "Used", total: "Total",
    available: "Available", cached: "Cached", util: "Util", mem: "Mem",
    power: "Power", fan: "Fan", hostname: "Hostname", uptime: "Uptime",
    cpuMemHistory: "CPU & Memory — history", gpuHistory: "GPU — history",
    netHistory: "Network — history", up: "↑ Up", go: "Go",
    filesHint: "read-only browser", type: "Type", size: "Size", modified: "Modified",
    dir: "Directory", file: "File", start: "Start", stop: "Stop", restart: "Restart",
    footerTag: "— prototype, real-time from /proc, /sys and Docker API",
    noData: "No data", noGpu: "No GPU detected", noTemps: "No temperature sensors",
    noDisks: "No disks", noNet: "No interfaces", noContainers: "No containers",
    lastUpdate: "Updated", disconnected: "Disconnected", reconnecting: "Reconnecting…",
    io: "I/O", rx: "↓", tx: "↑", swap: "Swap", free: "Free",
    minMax: "Min / Max", temp: "Temp", powerOnHours: "Power-on hours", hours: "h", powerCycles: "Power cycles", wearRemaining: "Wear remaining", written: "Written", readTotal: "Read", badSectors: "Bad sectors", uncorrectable: "Uncorrectable errors", alerts: "Alerts", off: "Off", on: "On",
    alertAbove: "GPU above 90°C", alertBelow: "GPU below 85°C",
    alertCpuAbove: "CPU above 90%", alertCpuBelow: "CPU below 85%",
    alertMemAbove: "Memory above 90%", alertMemBelow: "Memory below 85%",
    alertDiskAbove: "Disk above 95%", alertDiskBelow: "Disk below 90%",
    loginTitle: "Vigil — sign in", loginHint: "Enter the access token set with VIGIL_TOKEN.",
    loginBtn: "Sign in", logout: "Logout", loginError: "Invalid token",
    stacks: "Stacks", edit: "Edit", deploy: "Deploy", save: "Save", validate: "Validate",
    newStack: "New stack", templates: "Templates", noStacks: "No stacks found",
    stackHint: "Compose projects detected from container labels",
    editorTitle: "Edit stack YAML", close: "Close", saved: "Saved", deployed: "Deployed",
    invalidYaml: "Invalid YAML", stackError: "Stack error",
  },
  ro: {
    tagline: "Monitor de sistem și containere", live: "Live", cpu: "CPU", memory: "Memorie", gpu: "GPU", network: "Rețea",
    temperatures: "Temperaturi", system: "Sistem", disks: "Discuri",
    containers: "Containere", files: "Fișiere", topProcesses: "Procese de top",
    topHint: "după CPU, actualizat în fiecare secundă", name: "Nume", image: "Imagine",
    state: "Stare", ports: "Porturi", actions: "Acțiuni", memoryLabel: "Memorie",
    cores: "Nuclee", load: "Load", used: "Utilizat", total: "Total",
    available: "Disponibil", cached: "Cache", util: "Utilizare", mem: "Mem",
    power: "Putere", fan: "Ventilator", hostname: "Hostname", uptime: "Uptime",
    cpuMemHistory: "CPU & Memorie — istoric", gpuHistory: "GPU — istoric",
    netHistory: "Rețea — istoric", up: "↑ Sus", go: "Mergi",
    filesHint: "browser doar-lectură", type: "Tip", size: "Mărime", modified: "Modificat",
    dir: "Director", file: "Fișier", start: "Pornire", stop: "Oprire", restart: "Repornire",
    footerTag: "— prototip, date în timp real din /proc, /sys și Docker API",
    noData: "Fără date", noGpu: "Nicio placă video detectată", noTemps: "Fără senzori de temperatură",
    noDisks: "Fără discuri", noNet: "Fără interfețe", noContainers: "Fără containere",
    lastUpdate: "Actualizat", disconnected: "Deconectat", reconnecting: "Reconectare…",
    io: "I/O", rx: "↓", tx: "↑", swap: "Swap", free: "Liber",
    minMax: "Min / Max", temp: "Temp", powerOnHours: "Ore de funcționare", hours: "h", powerCycles: "Cicluri de pornire", wearRemaining: "Uzură rămasă", written: "Scris", readTotal: "Citit", badSectors: "Sectoare defecte", uncorrectable: "Erori necorectabile", alerts: "Alerte", off: "Off", on: "On",
    alertAbove: "GPU peste 90°C", alertBelow: "GPU sub 85°C",
    alertCpuAbove: "CPU peste 90%", alertCpuBelow: "CPU sub 85%",
    alertMemAbove: "Memorie peste 90%", alertMemBelow: "Memorie sub 85%",
    alertDiskAbove: "Disc peste 95%", alertDiskBelow: "Disc sub 90%",
    loginTitle: "Vigil — autentificare", loginHint: "Introduceți tokenul setat cu VIGIL_TOKEN.",
    loginBtn: "Autentificare", logout: "Logout", loginError: "Token invalid",
    stacks: "Stack-uri", edit: "Editare", deploy: "Deploy", save: "Salvare", validate: "Validare",
    newStack: "Stack nou", templates: "Template-uri", noStacks: "Nicio stack detectat",
    stackHint: "Proiecte Compose detectate din label-uri de containere",
    editorTitle: "Editare stack YAML", close: "Închide", saved: "Salvat", deployed: "Deployat",
    invalidYaml: "YAML invalid", stackError: "Eroare stack",
  },
};
let lang = localStorage.getItem("vigil-lang") || "en";
const $ = (id) => document.getElementById(id);
function t(key) { return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key; }
function applyI18n() {
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (t(key)) el.textContent = t(key);
  });
  document.documentElement.lang = lang;
}
function setLang(l) {
  lang = l;
  localStorage.setItem("vigil-lang", lang);
  const en = $("langEn"), ro = $("langRo");
  if (en) en.setAttribute("aria-pressed", String(lang === "en"));
  if (ro) ro.setAttribute("aria-pressed", String(lang === "ro"));
  applyI18n();
  renderAll(lastSnapshot);
}
$("langEn")?.addEventListener("click", () => setLang("en"));
$("langRo")?.addEventListener("click", () => setLang("ro"));
(function syncLangBtns() {
  const en = $("langEn"), ro = $("langRo");
  if (en) en.setAttribute("aria-pressed", String(lang === "en"));
  if (ro) ro.setAttribute("aria-pressed", String(lang === "ro"));
})();

/* ---------- helpers ---------- */
function fmtBytes(n) {
  if (n == null || isNaN(n)) return "—";
  const u = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
  let i = 0, v = Number(n);
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return (i === 0 ? v.toFixed(0) : v.toFixed(1)) + " " + u[i];
}
function fmtRate(bps) {
  if (bps == null || isNaN(bps)) return "—";
  const u = ["B/s", "KiB/s", "MiB/s", "GiB/s"];
  let i = 0, v = Number(bps);
  while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
  return (i === 0 ? v.toFixed(0) : v.toFixed(1)) + " " + u[i];
}
function fmtPct(v) { return v == null || isNaN(v) ? "—" : v.toFixed(1) + "%"; }
function fmtTemp(v) { return v == null || isNaN(v) ? "—" : v.toFixed(1) + "°C"; }
function fmtUptime(s) {
  if (!s && s !== 0) return "—";
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600),
        m = Math.floor((s % 3600) / 60), sec = s % 60;
  return (d ? d + "d " : "") + String(h).padStart(2, "0") + ":" +
         String(m).padStart(2, "0") + ":" + String(sec).padStart(2, "0");
}
function fmtDate(ts) {
  if (!ts) return "—";
  return new Date(ts * 1000).toLocaleString();
}
function esc(s) {
  return String(s ?? "").replace(/[&<>"']/g, (c) =>
    ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}
function tempColor(c) {
  if (c >= 85) return "var(--danger)";
  if (c >= 70) return "var(--warn)";
  return "var(--accent-2)";
}

/* ---------- charts ---------- */
function setupCanvas(canvas) {
  const dpr = window.devicePixelRatio || 1;
  const w = canvas.clientWidth, h = canvas.clientHeight || parseInt(canvas.getAttribute("height"), 10) || 160;
  canvas.width = w * dpr; canvas.height = h * dpr;
  const ctx = canvas.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  return { ctx, w, h };
}
function drawAxes(ctx, w, h, pad, maxY, unit) {
  ctx.clearRect(0, 0, w, h);
  ctx.strokeStyle = "#232d38"; ctx.fillStyle = "#8b98a5";
  ctx.font = "11px system-ui, sans-serif"; ctx.lineWidth = 1;
  for (let i = 0; i <= 4; i++) {
    const y = pad.top + (h - pad.top - pad.bottom) * (i / 4);
    ctx.beginPath(); ctx.moveTo(pad.left, y); ctx.lineTo(w - pad.right, y); ctx.stroke();
    ctx.fillText(Math.round(maxY * (1 - i / 4)) + unit, 4, y + 4);
  }
}
function drawSeries(ctx, w, h, pad, series, maxY) {
  const x0 = pad.left, x1 = w - pad.right, y0 = pad.top, y1 = h - pad.bottom;
  series.forEach((s) => {
    if (!s.data || s.data.length < 2) return;
    ctx.strokeStyle = s.color; ctx.lineWidth = 2; ctx.beginPath();
    s.data.forEach((p, i) => {
      const x = x0 + (i / (s.data.length - 1)) * (x1 - x0);
      const y = y1 - ((p.value ?? 0) / maxY) * (y1 - y0);
      i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke();
  });
}
function drawLegend(ctx, w, pad, items) {
  let x = pad.left + 8;
  ctx.font = "11px system-ui, sans-serif";
  items.forEach((it) => {
    ctx.fillStyle = it.color; ctx.fillRect(x, 6, 14, 3);
    ctx.fillStyle = "#8b98a5"; ctx.fillText(it.label, x + 18, 12);
    x += 18 + ctx.measureText(it.label).width + 16;
  });
}
function drawCpuMemChart(hist) {
  const c = $("chartCpuMem"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 42, right: 10, top: 18, bottom: 8 };
  drawAxes(ctx, w, h, pad, 100, "%");
  drawSeries(ctx, w, h, pad, [
    { color: "#2ea6ff", data: hist.map((p) => ({ value: p.cpu })) },
    { color: "#22c55e", data: hist.map((p) => ({ value: p.mem_pct })) },
  ], 100);
  drawLegend(ctx, w, pad, [
    { color: "#2ea6ff", label: "CPU %" },
    { color: "#22c55e", label: "MEM %" },
  ]);
}
function drawGpuChart(hist) {
  const c = $("chartGpu"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 42, right: 10, top: 18, bottom: 8 };
  drawAxes(ctx, w, h, pad, 100, "%");
  drawSeries(ctx, w, h, pad, [
    { color: "#f59e0b", data: hist.map((p) => ({ value: p.gpu_util ?? 0 })) },
    { color: "#a78bfa", data: hist.map((p) => ({ value: p.gpu_mem_pct ?? 0 })) },
  ], 100);
  // Temperature on its own 0–100°C scale, dashed red line.
  const temps = hist.map((p) => ({ value: p.gpu_temp ?? 0 }));
  if (temps.length >= 2) {
    ctx.strokeStyle = "#ef4444"; ctx.setLineDash([5, 4]); ctx.lineWidth = 2; ctx.beginPath();
    temps.forEach((p, i) => {
      const x = pad.left + (i / (temps.length - 1)) * (w - pad.right - pad.left);
      const y = (h - pad.bottom) - (p.value / 100) * (h - pad.top - pad.bottom);
      i === 0 ? ctx.moveTo(x, y) : ctx.lineTo(x, y);
    });
    ctx.stroke(); ctx.setLineDash([]);
  }
  drawLegend(ctx, w, pad, [
    { color: "#f59e0b", label: "GPU util %" },
    { color: "#a78bfa", label: "GPU mem %" },
    { color: "#ef4444", label: "Temp °C" },
  ]);
}
function drawNetChart(hist) {
  const c = $("chartNet"); if (!c) return;
  const { ctx, w, h } = setupCanvas(c);
  const pad = { left: 52, right: 10, top: 18, bottom: 8 };
  const max = Math.max(1, ...hist.flatMap((p) => [p.rx_bps || 0, p.tx_bps || 0]));
  drawAxes(ctx, w, h, pad, max, "");
  drawSeries(ctx, w, h, pad, [
    { color: "#2ea6ff", data: hist.map((p) => ({ value: p.rx_bps || 0 })) },
    { color: "#f59e0b", data: hist.map((p) => ({ value: p.tx_bps || 0 })) },
  ], max);
  drawLegend(ctx, w, pad, [
    { color: "#2ea6ff", label: "RX" },
    { color: "#f59e0b", label: "TX" },
  ]);
}

/* ---------- render ---------- */
let lastSnapshot = null;
function setCardState(cardId, state) {
  const card = $(cardId);
  if (!card) return;
  card.dataset.state = state;
  const dot = card.querySelector(".card-status");
  if (dot) dot.className = "card-status" + (state === "ok" ? "" : " " + state);
}
function setBar(id, pct, valId, valText) {
  const bar = $(id);
  if (bar) bar.style.width = Math.min(100, Math.max(0, pct || 0)) + "%";
  if (valId) { const el = $(valId); if (el) el.textContent = valText; }
}
function renderAll(snap) {
  if (!snap) return;
  lastSnapshot = snap;
  const host = snap.host || {};
  const gpu = snap.gpu || null;
  const hist = snap.history || [];
  const set = (id, v) => { const el = $(id); if (el) el.textContent = v; };

  /* CPU */
  const cpu = host.cpu || {};
  $("cpuTotal").textContent = fmtPct(cpu.total);
  $("cpuModel").textContent = cpu.model || "—";
  $("cpuCores").textContent = cpu.cores ?? (cpu.per_core ? cpu.per_core.length : "—");
  $("loadAvg").textContent = host.load1 != null
    ? `${host.load1.toFixed(2)} / ${host.load5.toFixed(2)} / ${host.load15.toFixed(2)}` : "—";
  const coreBox = $("coreBars");
  coreBox.innerHTML = "";
  (cpu.per_core || []).forEach((v, i) => {
    const row = document.createElement("div");
    row.className = "core-row";
    const freq = cpu.freq_mhz && cpu.freq_mhz[i] != null ? ` · ${cpu.freq_mhz[i].toFixed(0)} MHz` : "";
    row.innerHTML = `<span class="lbl">CPU${i}${freq}</span>
      <span class="track"><div style="width:${Math.min(100, Math.max(0, v))}%"></div></span>
      <span class="val">${v.toFixed(1)}%</span>`;
    coreBox.appendChild(row);
  });

  /* Memory */
  const mem = host.mem || {};
  set("memPct", fmtPct(mem.percent));
  const memBar = $("memBar");
  if (memBar) memBar.style.width = Math.min(100, Math.max(0, mem.percent || 0)) + "%";
  set("memUsed", fmtBytes(mem.used));
  set("memTotal", fmtBytes(mem.total));
  set("memAvail", fmtBytes(mem.available));
  set("memCached", fmtBytes(mem.cached));
  set("swapInfo", mem.swap_total
    ? `${fmtBytes(mem.swap_used)} / ${fmtBytes(mem.swap_total)}` : "—");

  /* GPU */
  const gs = snap.gpu_stats || {};
  if (gpu) {
    set("gpuTemp", fmtTemp(gpu.temp_c));
    const gpuTempEl = $("gpuTemp");
    if (gpuTempEl) gpuTempEl.style.color = gpu.temp_c != null ? tempColor(gpu.temp_c) : "";
    set("gpuName", gpu.name || "—");
    set("gpuUtil", fmtPct(gpu.util_pct));
    set("gpuMem", gpu.mem_used_mib != null && gpu.mem_total_mib != null
      ? `${gpu.mem_used_mib.toFixed(0)} / ${gpu.mem_total_mib.toFixed(0)} MiB` : "—");
    set("gpuPower", gpu.power_w != null
      ? `${gpu.power_w.toFixed(1)}${gpu.power_limit_w != null ? " / " + gpu.power_limit_w.toFixed(0) : ""} W` : "—");
    set("gpuFan", gpu.fan_pct != null ? gpu.fan_pct.toFixed(0) + "%" : "—");
    set("gpuClockSm", gpu.clock_sm_mhz != null ? gpu.clock_sm_mhz.toFixed(0) + " MHz" : "—");
    set("gpuClockMem", gpu.clock_mem_mhz != null ? gpu.clock_mem_mhz.toFixed(0) + " MHz" : "—");
    set("gpuSource", gpu.source ? `Source: ${gpu.source}` : "");
    set("gpuTempRange", gs.temp_min != null && gs.temp_max != null
      ? `${gs.temp_min.toFixed(1)} / ${gs.temp_max.toFixed(1)}°C` : "—");
    set("gpuUtilRange", gs.util_min != null && gs.util_max != null
      ? `${gs.util_min.toFixed(1)} / ${gs.util_max.toFixed(1)}%` : "—");
    set("gpuMemRange", gs.mem_min_pct != null && gs.mem_max_pct != null
      ? `${gs.mem_min_pct.toFixed(1)} / ${gs.mem_max_pct.toFixed(1)}%` : "—");
    checkGpuAlert(gpu.temp_c);
  } else {
    set("gpuTemp", "—");
    set("gpuName", t("noGpu"));
    ["gpuUtil", "gpuMem", "gpuPower", "gpuFan", "gpuClockSm", "gpuClockMem"].forEach((id) => set(id, "—"));
    set("gpuSource", "");
    set("gpuTempRange", "—");
    set("gpuUtilRange", "—");
    set("gpuMemRange", "—");
  }

  /* Network */
  const netBox = $("netList");
  netBox.innerHTML = "";
  const nets = host.net || [];
  if (!nets.length) netBox.innerHTML = `<p class="dim">${t("noNet")}</p>`;
  nets.forEach((n) => {
    const row = document.createElement("div");
    row.className = "net-row";
    row.innerHTML = `<span class="iface">${esc(n.iface)}</span>
      <span class="rates">${t("rx")} ${fmtRate(n.rx_bps)} &nbsp; ${t("tx")} ${fmtRate(n.tx_bps)}</span>
      <span class="dim small">${fmtBytes(n.rx_total)} ↓ / ${fmtBytes(n.tx_total)} ↑</span>`;
    netBox.appendChild(row);
  });
  $("netTotals").textContent = nets.length
    ? `${t("rx")} ${fmtRate(nets.reduce((a, n) => a + (n.rx_bps || 0), 0))} · ${t("tx")} ${fmtRate(nets.reduce((a, n) => a + (n.tx_bps || 0), 0))}`
    : "—";

  /* Temperatures */
  const tempBox = $("tempList");
  tempBox.innerHTML = "";
  const temps = host.temps || [];
  if (!temps.length) tempBox.innerHTML = `<p class="dim">${t("noTemps")}</p>`;
  temps.forEach((tp) => {
    const row = document.createElement("div");
    row.className = "temp-row";
    row.innerHTML = `<span>${esc(tp.name)}</span>
      <span class="bar"><div class="fill" style="width:${Math.min(100, tp.temp_c)}%;background:${tempColor(tp.temp_c)}"></div></span>
      <b style="color:${tempColor(tp.temp_c)}">${fmtTemp(tp.temp_c)}</b>`;
    tempBox.appendChild(row);
  });

  /* System */
  $("sysHost").textContent = host.hostname || "—";
  $("hostLine").textContent = host.hostname
    ? `${host.hostname} · ${host.os || ""} · ${host.kernel || ""}` : "—";
  $("histRange").textContent = hist.length ? `${hist.length} samples` : "—";
  $("sysOs").textContent = host.os || "—";
  $("sysKernel").textContent = host.kernel || "—";
  $("sysUptime").textContent = fmtUptime(host.uptime_s);

  /* Disks */
  const diskBox = $("diskList");
  diskBox.innerHTML = "";
  const disks = host.disks || [];
  if (!disks.length) diskBox.innerHTML = `<p class="dim">${t("noDisks")}</p>`;
  disks.forEach((d) => {
    const row = document.createElement("div");
    row.className = "disk-row";
    let healthHtml = "";
    if (d.health) {
      const h = d.health;
      const bits = [];
      if (h.model) bits.push(esc(h.model));
      if (h.kind) bits.push(esc(h.kind));
      if (h.smart_status) bits.push(`SMART: ${esc(h.smart_status)}`);
      if (h.power_on_hours != null) bits.push(`${t("powerOnHours")}: ${h.power_on_hours.toLocaleString()} ${t("hours")}`);
      if (h.power_cycles != null) bits.push(`${t("powerCycles")}: ${h.power_cycles.toLocaleString()}`);
      if (h.temperature_c != null) bits.push(`${t("temp")}: ${h.temperature_c.toFixed(1)}°C`);
      if (h.wear_percent != null) bits.push(`${t("wearRemaining")}: ${h.wear_percent.toFixed(1)}%`);
      if (h.total_written_bytes != null) bits.push(`${t("written")}: ${fmtBytes(h.total_written_bytes)}`);
      if (h.total_read_bytes != null) bits.push(`${t("readTotal")}: ${fmtBytes(h.total_read_bytes)}`);
      if (h.bad_sectors != null && h.bad_sectors > 0) bits.push(`${t("badSectors")}: ${h.bad_sectors}`);
      if (h.uncorrectable_errors != null && h.uncorrectable_errors > 0) bits.push(`${t("uncorrectable")}: ${h.uncorrectable_errors}`);
      if (bits.length) healthHtml = `<div class="dim small">${bits.join(" · ")}</div>`;
    }
    row.innerHTML = `<div><div class="mount">${esc(d.device ? d.device + " — " : "")}${esc(d.mount)}</div>
        <div class="bar"><div class="fill" style="width:${Math.min(100, d.percent || 0)}%"></div></div>${healthHtml}</div>
      <div style="text-align:right"><b>${fmtPct(d.percent)}</b><br>
        <span class="dim small">${fmtBytes(d.used)} / ${fmtBytes(d.total)}</span><br>
        <span class="dim small">${t("io")}: ${fmtRate(d.read_bps)} ↓ ${fmtRate(d.write_bps)} ↑</span></div>`;
    diskBox.appendChild(row);
  });

  /* Processes */
  const procBody = document.querySelector("#procTable tbody");
  procBody.innerHTML = "";
  (host.processes || []).slice(0, 15).forEach((p) => {
    const tr = document.createElement("tr");
    tr.innerHTML = `<td>${p.pid}</td><td>${esc(p.name)}</td>
      <td>${p.cpu_percent.toFixed(1)}</td><td>${fmtBytes(p.mem_bytes)}</td>
      <td>${p.mem_percent.toFixed(1)}</td>`;
    procBody.appendChild(tr);
  });

  /* Containers */
  const docker = snap.docker || {};
  $("dockerSummary").textContent = docker.error
    ? `Docker: ${docker.error}`
    : `Docker ${docker.server_version || ""} · ${docker.containers_running ?? 0}/${docker.containers_total ?? 0} ${t("containers")} · ${docker.images ?? 0} images`;
  const contBody = $("contTable").querySelector("tbody");
  contBody.innerHTML = "";
  const conts = snap.containers || [];
  if (!conts.length) {
    contBody.innerHTML = `<tr><td colspan="7" class="dim">${t("noContainers")}</td></tr>`;
  }
  conts.forEach((c) => {
    const tr = document.createElement("tr");
    const stateCls = (c.state || "").toLowerCase();
    tr.innerHTML = `<td>
        <button class="btn small" data-act="start" data-id="${esc(c.id)}">${t("start")}</button>
        <button class="btn small" data-act="stop" data-id="${esc(c.id)}">${t("stop")}</button>
        <button class="btn small" data-act="restart" data-id="${esc(c.id)}">${t("restart")}</button>
      </td>
      <td><b>${esc(c.name)}</b><br><span class="dim small">${esc(c.id)}</span></td>
      <td>${esc(c.image)}</td>
      <td><span class="pill ${stateCls}">${esc(c.state || "—")}</span><br>
        <span class="dim small">${esc(c.status || "")}</span></td>
      <td>${c.cpu_pct.toFixed(1)}</td>
      <td>${fmtBytes(c.mem_bytes)}${c.mem_limit ? ` / ${fmtBytes(c.mem_limit)}` : ""}<br>
        <span class="dim small">${c.mem_pct.toFixed(1)}%</span></td>
      <td class="dim small">${(c.ports || []).map(esc).join("<br>") || "—"}</td>`;
    contBody.appendChild(tr);
  });

  /* Charts */
  drawCpuMemChart(hist);
  drawGpuChart(hist);
  drawNetChart(hist);

  setCardState("cpuCard", cpu.total >= 90 ? "bad" : cpu.total >= 75 ? "warn" : "ok");
  checkCpuAlert(cpu.total);
  setCardState("memCard", mem.percent >= 90 ? "bad" : mem.percent >= 80 ? "warn" : "ok");
  checkMemAlert(mem.percent);
  setCardState("gpuCard", !gpu ? "off" : gpu.temp_c >= 90 ? "bad" : gpu.temp_c >= 80 ? "warn" : "ok");
  setCardState("tempCard", (host.temps || []).some((tp) => tp.temp_c >= 85) ? "bad"
    : (host.temps || []).some((tp) => tp.temp_c >= 70) ? "warn" : "ok");
  setCardState("sysCard", "ok");
  setCardState("netCard", "ok");
  setCardState("diskCard", (host.disks || []).some((d) => d.percent >= 95) ? "bad"
    : (host.disks || []).some((d) => d.percent >= 85) ? "warn" : "ok");
  const worstDisk = (host.disks || []).reduce((m, d) => Math.max(m, d.percent || 0), 0);
  checkDiskAlert(worstDisk);
  setCardState("contCard", docker.error ? "bad" : "ok");
  if (gpu) {
    setBar("gpuUtilBar", gpu.util_pct, "gpuUtilVal", fmtPct(gpu.util_pct));
    const memPct = gpu.mem_used_mib != null && gpu.mem_total_mib ? gpu.mem_used_mib / gpu.mem_total_mib * 100 : 0;
    setBar("gpuMemBar", memPct, "gpuMemVal", fmtPct(memPct));
    setBar("gpuTempBar", gpu.temp_c, "gpuTempVal", fmtTemp(gpu.temp_c));
    const powPct = gpu.power_w != null && gpu.power_limit_w ? gpu.power_w / gpu.power_limit_w * 100 : 0;
    setBar("gpuPowerBar", powPct, "gpuPowerVal", gpu.power_w != null ? gpu.power_w.toFixed(1) + " W" : "—");
  } else {
    ["gpuUtilBar", "gpuMemBar", "gpuTempBar", "gpuPowerBar"].forEach((id) => setBar(id, 0, null, null));
    ["gpuUtilVal", "gpuMemVal", "gpuTempVal", "gpuPowerVal"].forEach((id) => set(id, "—"));
  }
  $("lastUpdate").textContent = `${t("lastUpdate")}: ${new Date().toLocaleTimeString()}`;
}

/* ---------- alerts ---------- */
const ALERT_ON = 90, ALERT_OFF = 85, ALERT_COOLDOWN_MS = 30000;
let alertsEnabled = localStorage.getItem("vigil-alerts") === "1";
let audioCtx = null;
const alertChannels = {
  gpu: { armed: true, lastAt: 0, on: 90, off: 85 },
  cpu: { armed: true, lastAt: 0, on: 90, off: 85 },
  mem: { armed: true, lastAt: 0, on: 90, off: 85 },
  disk: { armed: true, lastAt: 0, on: 95, off: 90 },
};
function ensureAudio() {
  if (!audioCtx) {
    try { audioCtx = new (window.AudioContext || window.webkitAudioContext)(); } catch (e) { return null; }
  }
  if (audioCtx && audioCtx.state === "suspended") audioCtx.resume();
  return audioCtx;
}
function beep(freq, dur, delay) {
  const ctx = ensureAudio();
  if (!ctx) return;
  const t0 = ctx.currentTime + (delay || 0);
  const osc = ctx.createOscillator();
  const gain = ctx.createGain();
  osc.type = "sine"; osc.frequency.value = freq;
  gain.gain.setValueAtTime(0.0001, t0);
  gain.gain.exponentialRampToValueAtTime(0.25, t0 + 0.02);
  gain.gain.exponentialRampToValueAtTime(0.0001, t0 + dur);
  osc.connect(gain); gain.connect(ctx.destination);
  osc.start(t0); osc.stop(t0 + dur);
}
function checkAlert(channel, value, label, fmt) {
  if (value == null || !alertsEnabled) return;
  const ch = alertChannels[channel];
  const status = $("alertStatus");
  const belowKey = channel === "gpu" ? "alertBelow" : channel === "cpu" ? "alertCpuBelow" : channel === "mem" ? "alertMemBelow" : "alertDiskBelow";
  if (value >= ch.on && ch.armed) {
    if (Date.now() - ch.lastAt >= ALERT_COOLDOWN_MS) {
      beep(880, 0.25, 0); beep(880, 0.25, 0.35); beep(880, 0.25, 0.7);
      ch.lastAt = Date.now();
      ch.armed = false;
      if (status) status.textContent = label + " — " + fmt(value);
    }
  } else if (value <= ch.off) {
    ch.armed = true;
    if (status) status.textContent = t(belowKey) + " — " + fmt(value);
  }
}
function checkGpuAlert(temp) {
  checkAlert("gpu", temp, t("alertAbove"), fmtTemp);
}
function checkCpuAlert(pct) {
  checkAlert("cpu", pct, t("alertCpuAbove"), fmtPct);
}
function checkMemAlert(pct) {
  checkAlert("mem", pct, t("alertMemAbove"), fmtPct);
}
function checkDiskAlert(pct) {
  checkAlert("disk", pct, t("alertDiskAbove"), fmtPct);
}
function refreshAlertBtn() {
  const btn = $("alertBtn");
  if (!btn) return;
  btn.setAttribute("aria-pressed", String(alertsEnabled));
  btn.innerHTML = `🔔 <span>${t("alerts")}</span>: ${alertsEnabled ? t("on") : t("off")}`;
}
$("alertBtn")?.addEventListener("click", () => {
  alertsEnabled = !alertsEnabled;
  localStorage.setItem("vigil-alerts", alertsEnabled ? "1" : "0");
  if (alertsEnabled) { ensureAudio(); Object.values(alertChannels).forEach((c) => { c.armed = true; }); }
  refreshAlertBtn();
});
refreshAlertBtn();

/* ---------- auth ---------- */
let authed = false;
function showLogin() {
  const ov = $("loginOverlay");
  if (ov) ov.classList.remove("hidden");
  const btn = $("logoutBtn");
  if (btn) btn.classList.add("hidden");
}
function hideLogin() {
  const ov = $("loginOverlay");
  if (ov) ov.classList.add("hidden");
  const btn = $("logoutBtn");
  if (btn) btn.classList.remove("hidden");
}
async function probeAuth() {
  try {
    const r = await fetch("/api/snapshot", { credentials: "same-origin" });
    if (r.ok) { authed = true; hideLogin(); return true; }
  } catch (e) { /* fall through */ }
  authed = false; showLogin(); return false;
}
$("loginForm")?.addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const token = $("loginToken").value;
  const err = $("loginError");
  try {
    const r = await fetch("/api/login", {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ token }),
    });
    if (r.ok) {
      authed = true; hideLogin(); $("loginToken").value = "";
      if (err) err.classList.add("hidden");
      connect(); loadFiles("/");
    } else {
      if (err) { err.textContent = t("loginError"); err.classList.remove("hidden"); }
    }
  } catch (e) {
    if (err) { err.textContent = t("loginError"); err.classList.remove("hidden"); }
  }
});
$("logoutBtn")?.addEventListener("click", async () => {
  try { await fetch("/api/logout", { method: "POST", credentials: "same-origin" }); } catch (e) {}
  authed = false;
  if (es) { es.close(); es = null; }
  showLogin();
});

/* ---------- SSE ---------- */
let es = null;
function setBadge(ok) {
  const badge = $("connBadge");
  if (!badge) return;
  badge.className = "status-pill " + (ok ? "ok" : "bad");
  const label = badge.querySelector("span:last-child");
  if (label) label.textContent = ok ? t("live") : t("disconnected");
}
function connect() {
  es = new EventSource("/api/stream");
  es.onmessage = (ev) => {
    try { renderAll(JSON.parse(ev.data)); setBadge(true); } catch (e) { /* ignore */ }
  };
  es.onerror = () => {
    setBadge(false);
    // Fallback: poll /api/snapshot while SSE is down.
    fetch("/api/snapshot", { credentials: "same-origin" }).then((r) => r.json()).then((snap) => renderAll(snap)).catch(() => {});
  };
}
probeAuth().then((ok) => { if (ok) { connect(); loadFiles("/"); loadStacks(); loadTemplates(); } });

/* ---------- stacks ---------- */
let editorProject = "";
async function loadStacks() {
  try {
    const res = await fetch("/api/stacks", { credentials: "same-origin" });
    const stacks = await res.json();
    const body = $("stackTable").querySelector("tbody");
    body.innerHTML = "";
    if (!Array.isArray(stacks) || !stacks.length) {
      body.innerHTML = `<tr><td colspan="4" class="dim">${t("noStacks")}</td></tr>`;
      return;
    }
    stacks.forEach((s) => {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td><b>${esc(s.project)}</b><br><span class="dim small">${esc(s.config_file || "")}</span></td>
        <td>
          <button class="btn small" data-stack-edit="${esc(s.project)}">${t("edit")}</button>
          <button class="btn small" data-stack-deploy="${esc(s.project)}">${t("deploy")}</button>
        </td>
        <td><span class="pill ${s.running > 0 ? "running" : "exited"}">${s.running}/${s.containers}</span><br>
          <span class="dim small">${esc((s.services || []).join(", ") || "—")}</span></td>
        <td class="dim small">${esc(s.working_dir || "—")}</td>`;
      body.appendChild(tr);
    });
  } catch (e) { /* ignore */ }
}
async function loadTemplates() {
  try {
    const res = await fetch("/api/stacks/templates", { credentials: "same-origin" });
    const templates = await res.json();
    const list = $("templateList");
    list.innerHTML = "";
    (templates || []).forEach((tpl) => {
      const b = document.createElement("button");
      b.textContent = tpl.name;
      b.title = tpl.description || "";
      b.addEventListener("click", () => openEditor("", tpl.yaml, tpl.name));
      list.appendChild(b);
    });
  } catch (e) { /* ignore */ }
}
function openEditor(project, yaml, title) {
  editorProject = project;
  $("editorYaml").value = yaml || "";
  $("editorPath").textContent = title || project || "";
  $("editorError").classList.add("hidden");
  $("stackEditor").classList.remove("hidden");
  $("editorYaml").focus();
}
async function openStackEditor(project) {
  try {
    const res = await fetch(`/api/stacks/${encodeURIComponent(project)}/yaml`, { credentials: "same-origin" });
    if (!res.ok) throw new Error(res.status);
    const data = await res.json();
    openEditor(project, data.yaml, data.path);
  } catch (e) {
    $("editorError").textContent = t("stackError");
    $("editorError").classList.remove("hidden");
    $("stackEditor").classList.remove("hidden");
  }
}
function editorError(msg) {
  const el = $("editorError");
  el.textContent = msg;
  el.classList.remove("hidden");
}
async function editorValidate() {
  try {
    const res = await fetch("/api/stacks/validate", {
      method: "POST", credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ project: editorProject, yaml: $("editorYaml").value }),
    });
    const data = await res.json();
    if (data.ok) { $("editorError").classList.add("hidden"); }
    else editorError(data.error || t("invalidYaml"));
  } catch (e) { editorError(t("stackError")); }
}
async function editorSave() {
  if (!editorProject) { editorError(t("invalidYaml")); return; }
  try {
    const res = await fetch("/api/stacks/save", {
      method: "POST", credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ project: editorProject, yaml: $("editorYaml").value }),
    });
    const data = await res.json();
    if (data.ok) { $("editorError").classList.add("hidden"); loadStacks(); }
    else editorError(data.error || t("invalidYaml"));
  } catch (e) { editorError(t("stackError")); }
}
async function editorDeploy() {
  if (!editorProject) { editorError(t("invalidYaml")); return; }
  try {
    const res = await fetch(`/api/stacks/${encodeURIComponent(editorProject)}/deploy`, { method: "POST", credentials: "same-origin" });
    const data = await res.json();
    if (data.ok) { $("editorError").classList.add("hidden"); loadStacks(); }
    else editorError(data.error || t("stackError"));
  } catch (e) { editorError(t("stackError")); }
}
$("stackTable").addEventListener("click", async (ev) => {
  const editBtn = ev.target.closest("button[data-stack-edit]");
  if (editBtn) { openStackEditor(editBtn.dataset.stackEdit); return; }
  const deployBtn = ev.target.closest("button[data-stack-deploy]");
  if (deployBtn) {
    try {
      const res = await fetch(`/api/stacks/${encodeURIComponent(deployBtn.dataset.stackDeploy)}/deploy`, { method: "POST", credentials: "same-origin" });
      if (res.ok) loadStacks();
    } catch (e) { /* ignore */ }
  }
});
$("newStackBtn").addEventListener("click", () => {
  const name = prompt("Project name (letters, digits, - _)");
  if (name) openEditor(name, "services:\n  web:\n    image: nginx:latest\n    ports:\n      - \"8080:80\"\n    restart: unless-stopped\n", name);
});
$("editorClose").addEventListener("click", () => $("stackEditor").classList.add("hidden"));
$("editorValidate").addEventListener("click", editorValidate);
$("editorSave").addEventListener("click", editorSave);
$("editorDeploy").addEventListener("click", editorDeploy);

/* ---------- container actions ---------- */
document.getElementById("contTable").addEventListener("click", async (ev) => {
  const btn = ev.target.closest("button[data-act]");
  if (!btn) return;
  btn.disabled = true;
  try {
    const res = await fetch(`/api/containers/${btn.dataset.id}/${btn.dataset.act}`, { method: "POST", credentials: "same-origin" });
    if (!res.ok) throw new Error(res.status);
  } catch (e) { /* next snapshot will reflect state */ }
  setTimeout(() => { btn.disabled = false; }, 800);
});

/* ---------- files ---------- */
let currentPath = "/";
async function loadFiles(path) {
  const res = await fetch(`/api/files?path=${encodeURIComponent(path)}`, { credentials: "same-origin" });
  const data = await res.json();
  const err = $("filesError");
  if (data.error) {
    err.textContent = data.error;
    err.classList.remove("hidden");
  } else {
    err.classList.add("hidden");
  }
  currentPath = data.path || path;
  $("filesPath").value = currentPath;
  const crumbs = $("crumbs");
  crumbs.innerHTML = "";
  const parts = currentPath.split("/").filter(Boolean);
  const root = document.createElement("button");
  root.textContent = "/";
  root.onclick = () => loadFiles("/");
  crumbs.appendChild(root);
  parts.forEach((part, i) => {
    const sep = document.createElement("span");
    sep.textContent = "›";
    crumbs.appendChild(sep);
    const b = document.createElement("button");
    b.textContent = part;
    b.onclick = () => loadFiles("/" + parts.slice(0, i + 1).join("/"));
    crumbs.appendChild(b);
  });
  const tbody = $("filesTable").querySelector("tbody");
  tbody.innerHTML = "";
  if (data.parent) {
    const tr = document.createElement("tr");
    tr.innerHTML = `<td><a href="#" data-path="${esc(data.parent)}">..</a></td><td>${t("dir")}</td><td>—</td><td>—</td>`;
    tr.querySelector("a").onclick = (e) => { e.preventDefault(); loadFiles(data.parent); };
    tbody.appendChild(tr);
  }
  (data.entries || []).forEach((e) => {
    const tr = document.createElement("tr");
    const nameCell = e.is_dir
      ? `<a href="#" data-path="${esc(e.path)}">${esc(e.name)}/</a>`
      : esc(e.name);
    tr.innerHTML = `<td>${nameCell}</td>
      <td>${e.is_dir ? t("dir") : t("file")}</td>
      <td>${e.is_dir ? "—" : fmtBytes(e.size)}</td>
      <td>${fmtDate(e.modified)}</td>`;
    const a = tr.querySelector("a");
    if (a) a.onclick = (ev) => { ev.preventDefault(); loadFiles(e.path); };
    tbody.appendChild(tr);
  });
}
$("filesUp").addEventListener("click", () => {
  const parent = currentPath.split("/").slice(0, -1).join("/") || "/";
  loadFiles(parent);
});
$("filesGo").addEventListener("click", () => loadFiles($("filesPath").value || "/"));
$("filesPath").addEventListener("keydown", (e) => {
  if (e.key === "Enter") loadFiles(e.target.value || "/");
});
/* ---------- clock ---------- */
setInterval(() => {
  $("clock").textContent = new Date().toLocaleTimeString();
}, 1000);
$("clock").textContent = new Date().toLocaleTimeString();

applyI18n();
