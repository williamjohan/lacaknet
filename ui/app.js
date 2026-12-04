"use strict";

const $ = (id) => document.getElementById(id);
const TAURI = window.__TAURI__;
const Q = new URLSearchParams(location.search); // preview flags for the browser mock

// ---------- language ----------
let lang = Q.get("lang") || localStorage.getItem("lang") || ((navigator.language || "id").toLowerCase().startsWith("id") ? "id" : "en");

/** t("key", {var: value}) in the current language, falling back to Indonesian. */
function t(key, vars) {
  const dict = window.NT_I18N[lang] || window.NT_I18N.id;
  let s = dict[key] ?? window.NT_I18N.id[key] ?? key;
  if (vars) s = s.replace(/\{(\w+)\}/g, (_, k) => (vars[k] ?? ""));
  return s;
}

function applyStaticText() {
  document.documentElement.lang = lang;
  for (const el of document.querySelectorAll("[data-i18n]")) el.textContent = t(el.dataset.i18n);
  for (const el of document.querySelectorAll("[data-i18n-html]")) el.innerHTML = t(el.dataset.i18nHtml); // trusted dictionary text
  for (const el of document.querySelectorAll("[data-i18n-title]")) el.title = t(el.dataset.i18nTitle);
  for (const el of document.querySelectorAll("[data-i18n-placeholder]")) el.placeholder = t(el.dataset.i18nPlaceholder);
  for (const el of document.querySelectorAll(".help-btn")) el.setAttribute("aria-label", t("help.open"));
  $("lang-code").textContent = lang.toUpperCase();
}

function setLang(next) {
  lang = next;
  localStorage.setItem("lang", lang);
  backend.invoke("set_lang", { lang }).catch(() => {});
  applyStaticText();
  renderProviders();
  render();
  renderSaved();
  renderSaveButton();
  if (!$("ping-panel").hidden) drawPing(lastPing);
  $("ping-label").textContent = t("tool.ping");
  $("scan-label").textContent = t("scan.btn");
  $("footer-info").textContent = t("footer.by", { v: info.version, a: info.author });
  if (!bench) $("bench-note").textContent = t("bench.idle");
  renderHelp();
  renderVpnNote();
  renderFeed();
  renderNews();
  trayKey = ""; // tray labels are rebuilt by set_lang; resend so the provider name stays
  render();
}

// ---------- theme ----------
function renderTheme() {
  const dark = document.documentElement.dataset.theme === "dark";
  $("theme-icon").setAttribute("href", dark ? "#i-sun" : "#i-moon");
  $("btn-theme").title = t(dark ? "theme.toLight" : "theme.toDark");
}
function toggleTheme() {
  const next = document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  document.documentElement.dataset.theme = next;
  localStorage.setItem("theme", next);
  renderTheme();
}

// ---------- backend (real Tauri, or a mock for browser previews) ----------
const backend = TAURI ? {
  invoke: (cmd, args) => TAURI.core.invoke(cmd, args),
  minimize: () => TAURI.window.getCurrentWindow().minimize(),
  close: () => TAURI.window.getCurrentWindow().close(),
} : createMock();

function createMock() {
  const scene = Q.get("scene") || "ok";
  const providers = [
    { id: "cloudflare", name: "Cloudflare", note: "", v4: ["1.1.1.1", "1.0.0.1"] },
    { id: "google", name: "Google", note: "", v4: ["8.8.8.8", "8.8.4.4"] },
    { id: "quad9", name: "Quad9", note: "", v4: ["9.9.9.9", "149.112.112.112"] },
    { id: "adguard", name: "AdGuard", note: "", v4: ["94.140.14.14", "94.140.15.15"] },
  ];
  const st = {
    dns: {
      mode: scene === "blocked" ? "auto" : "cloudflare",
      adapters: [{ name: "Ethernet", wifi: false, isStatic: true, dns: ["1.1.1.1", "1.0.0.1"] }],
      pending: Q.has("pending") ? ["Wi-Fi"] : [],
      encrypted: !Q.has("plain"),
      dohCapable: true,
    },
    warp: { installed: true, connected: false },
    vpn: Q.has("vpn") ? { name: "Proton VPN", adapter: "ProtonVPN", full: true } : null,
    elevated: false,
  };
  const EN = lang === "en"; // mock text follows the preview language
  if (Q.has("servers")) localStorage.setItem("servers", JSON.stringify([
    { name: "RO Komunitas · Login", target: "play.contohserver.com:6900", code: "online", ms: 38, verdict: EN ? "Port open" : "Port terbuka", at: Date.now() - 120000 },
    { name: "RO Komunitas · Patch", target: "patch.contohserver.com", code: "dns", verdict: EN ? "Blocked via DNS" : "Diblokir lewat DNS", at: Date.now() - 120000 },
    { name: "Minecraft SMP", target: "mc.contoh.id:25565", code: "down", verdict: EN ? "Port unreachable" : "Port tidak terjangkau", at: Date.now() - 120000 },
  ]));
  if (Q.has("fresh")) for (const k of ["servers", "recent", "watch"]) localStorage.removeItem(k);
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const results = {
    ok: { host: "play.contohserver.com", port: 6900, label: "play.contohserver.com:6900", kind: "tcp", systemIp: "103.84.12.40", cleanIp: "103.84.12.40",
      system: { result: "ok", http: null, ms: 38 }, clean: { result: "ok", http: null, ms: 38 },
      level: "ok", verdict: EN ? "Port open" : "Port terbuka", advice: EN ? "Port 6900 accepts connections (38 ms). The server is reachable from this network." : "Port 6900 menerima koneksi (38 ms). Server bisa dijangkau dari jaringan ini.", fix: null },
    blocked: { host: "patch.contohserver.com", port: 443, label: "patch.contohserver.com", kind: "https", systemIp: "208.91.112.55", cleanIp: "103.84.12.41",
      system: { result: "tls", http: null, ms: null }, clean: { result: "ok", http: 200, ms: 221 },
      level: "warn", verdict: EN ? "Blocked via DNS" : "Diblokir lewat DNS", advice: EN ? "The network's DNS returns a fake address or a block page. Switch to Secure DNS to open it." : "DNS jaringan memberi alamat palsu atau halaman blokir. Ganti ke Secure DNS untuk membukanya.", fix: "dns" },
  };
  return {
    async invoke(cmd, args) {
      await wait(cmd === "diagnose" ? 900 : 200);
      switch (cmd) {
        case "app_info": return { version: "1.2.1", author: "willjon", providers };
        case "get_state": return structuredClone(st);
        case "set_dns": st.dns.mode = args.mode; st.dns.pending = []; st.dns.encrypted = args.mode !== "auto"; return structuredClone(st);
        case "diagnostics": return "LacakNet 1.0.0\nWindows build 26100\n\n--- recent errors ---\n(none)\n";
        case "take_crash": return Q.has("crash") ? "LacakNet 1.1.0 crash" : null;
        case "set_warp": st.warp.connected = args.on; return structuredClone(st);
        case "diagnose": return results[scene] || results.ok;
        case "exit_location": return { ip: "203.0.113.5", country: st.vpn ? "SG" : "ID", warp: st.warp.connected };
        case "bench_dns": return [
          { id: "quad9", name: "Quad9", server: "9.9.9.9", ms: 20 },
          { id: "cloudflare", name: "Cloudflare", server: "1.1.1.1", ms: 21 },
          { id: "adguard", name: "AdGuard", server: "94.140.14.14", ms: 21 },
          { id: "google", name: "Google", server: "8.8.8.8", ms: 31 },
          { id: "network", name: "Network", server: "172.18.1.48", ms: 48 },
        ];
        case "tcp_ping": await wait(Math.random() * 200); return !Q.has("steady") && Math.random() < 0.04 ? null : Math.round(34 + Math.random() * 14 + (!Q.has("steady") && Math.random() < 0.1 ? 40 : 0));
        case "trace_route": await wait(1200); return { target: args.ip, reached: true, level: "ok", summary: "Rute sampai ke server dalam 9 hop. Jalur jaringan tidak putus.", hops: [
          { ttl: 1, ip: "192.168.1.1", ms: 1, zone: "local" }, { ttl: 2, ip: "100.68.0.1", ms: 6, zone: "carrier" },
          { ttl: 3, ip: "118.97.218.157", ms: 9, zone: "public" }, { ttl: 4, ip: null, ms: null, zone: "unknown" },
          { ttl: 5, ip: "180.240.190.65", ms: 14, zone: "public" }, { ttl: 6, ip: null, ms: null, zone: "unknown" },
          { ttl: 7, ip: "103.28.54.1", ms: 31, zone: "public" }, { ttl: 8, ip: "103.84.12.1", ms: 35, zone: "public" },
          { ttl: 9, ip: args.ip, ms: 38, zone: "target" }] };
        case "check_update": return Q.has("update") ? { version: "1.1.0", notes: "Monitor ping, cek rute, pantau server" } : null;
        case "install_update": await wait(1500); return null;
        default: return null; // open_url, set_watch, set_lang
      }
    },
    minimize() {}, close() {},
  };
}

// ---------- state ----------
let info = { version: "1.2.1", author: "willjon", providers: [] };
let state = null;
let lastResult = null;
let exit = null; // { ip, country, warp }: where sites see us, checked while WARP/VPN is on
let lastPing = [];
let busy = false;
let bench = null; // { [providerId]: ms|null }, filled by the speed test
let preferred = localStorage.getItem("provider") || "cloudflare";

// Colors come from CSS custom properties, so both themes stay consistent.
const LEVEL = { ok: "var(--ok)", warn: "var(--warn)", bad: "var(--bad)", off: "var(--muted)" };
const tint = (c, pct) => `color-mix(in srgb, ${c} ${pct}%, transparent)`;
const LANE_LEVEL = { ok: "ok", tls: "bad", timeout: "bad", refused: "bad", reset: "bad", error: "bad", "no-ip": "off" };

const providerById = (id) => info.providers.find((p) => p.id === id);
const dnsOn = () => state && !["auto", "offline"].includes(state.dns.mode);

// ---------- rendering ----------
function renderProviders() {
  const box = $("providers");
  box.innerHTML = "";
  for (const p of info.providers) {
    const b = document.createElement("button");
    b.className = "prov";
    b.dataset.id = p.id;
    b.dataset.best = t("prov.best");
    b.title = p.v4.join(" · ");
    b.innerHTML = `<b></b><small></small>`;
    b.querySelector("b").textContent = p.name;
    b.addEventListener("click", () => chooseProvider(p.id));
    box.appendChild(b);
  }
}

function render() {
  if (!state) return;
  const on = dnsOn();
  const mode = state.dns.mode;
  if (providerById(mode)) preferred = mode;
  const adapter = state.dns.adapters[0];
  const v4 = adapter ? adapter.dns.filter((d) => !d.includes(":")) : [];
  const ips = v4.join(" · ") || "-";

  $("tgl-dns").checked = on;
  $("providers").classList.toggle("off", !on);
  const ranked = bench ? info.providers.filter((p) => bench[p.id] != null).sort((a, b) => bench[a.id] - bench[b.id]) : [];
  for (const el of $("providers").children) {
    const id = el.dataset.id;
    el.classList.toggle("active", id === preferred);
    el.setAttribute("aria-pressed", String(id === preferred && on));
    el.classList.toggle("best", ranked.length > 0 && ranked[0].id === id);
    const small = el.querySelector("small");
    if (bench && id in bench) {
      const ms = bench[id];
      small.textContent = ms == null ? t("bench.noAnswer") : `${ms} ms`;
      small.className = "ms" + (ms == null ? " dead" : ms > 80 ? " slow" : "");
    } else {
      small.textContent = t(`prov.${id}`);
      small.className = "";
    }
  }
  $("admin-badge").hidden = state.elevated;
  $("dns-sub").textContent =
    mode === "offline" ? t("dns.offline") :
    mode === "custom" ? t("dns.custom", { ips }) :
    on ? `${providerById(mode).name} · ${ips}${state.dns.encrypted ? ` · ${t("dns.encrypted")}` : ""}` :
    t("dns.network", { ips });
  // Secure DNS turned on before encryption existed (or Windows refused it): offer to switch it on.
  $("dns-encrypt").hidden = !(on && providerById(mode) && state.dns.dohCapable && !state.dns.encrypted);

  // An adapter that came up after Secure DNS was turned on (new Wi-Fi, LAN plugged in).
  const pending = state.dns.pending || [];
  $("dns-pending").hidden = !(on && pending.length);
  $("dns-pending-text").textContent = t("dns.pending", { names: pending.join(", ") });

  const w = state.warp;
  $("warp-switch").hidden = !w.installed;
  $("btn-warp-install").hidden = w.installed;
  $("tgl-warp").checked = w.connected;
  $("warp-sub").textContent = !w.installed ? t("warp.missing") : w.connected ? t("warp.on") : t("warp.off");

  // A VPN connected by another app: LacakNet only reports it.
  const vpn = state.vpn;
  const orb = $("orb");
  orb.classList.toggle("on", on || w.connected || !!vpn);
  orb.classList.toggle("tunnel", w.connected || !!vpn?.full);
  $("hero-title").textContent = vpn?.full ? t("hero.vpn") : w.connected ? t("hero.tunnel") : on ? t("hero.protected") : mode === "offline" ? t("hero.offline") : t("hero.direct");
  const link = vpn ? (vpn.full ? vpn.name : t("vpn.partial", { name: vpn.name }))
    : adapter ? `${adapter.name} · ${adapter.wifi ? "Wi-Fi" : t("hero.lan")}` : t("hero.noAdapter");
  $("hero-sub").textContent = exit && (vpn || w.connected) ? `${link} · ${t("where", { c: countryName(exit.country) })}` : link;
  reportTray(on, mode, w);
  $("pill-vpn").hidden = !vpn;
  if (vpn) $("pill-vpn").textContent = `VPN · ${vpn.name.toUpperCase()}`;
  onNetChange();
  $("pill-dns").textContent = on ? `DNS · ${(providerById(mode)?.name || t("pill.custom")).toUpperCase()}` : "DNS · AUTO";
  $("pill-dns").classList.toggle("on", on);
  $("pill-warp").textContent = w.connected ? "WARP · ON" : "WARP · OFF";
  $("pill-warp").classList.toggle("on", w.connected);
}

function renderResult(r) {
  lastResult = r;
  const c = LEVEL[r.level];
  const box = $("result");
  box.hidden = false;
  box.style.borderColor = tint(c, 45);
  box.style.setProperty("--level", c);
  $("res-verdict").textContent = r.verdict;
  $("res-host").textContent = `${r.host}:${r.port} · ${r.kind === "tcp" ? t("res.tcp") : r.kind.toUpperCase()}`;
  lane("sys", r.systemIp, r.system);
  lane("clean", r.cleanIp, r.clean);
  $("res-advice").textContent = r.advice;
  renderVpnNote();

  $("btn-fix").hidden = !r.fix;
  renderFixLabel();

  $("save-form").hidden = true;
  stopPing();
  $("ping-panel").hidden = true;
  $("trace-panel").hidden = true;
  const ip = targetIp(r);
  $("btn-ping").disabled = !ip;
  $("btn-trace").disabled = !ip;
  recordStatus(r);
  renderSaveButton();
  // Bring the verdict into view when the result opens below the fold.
  requestAnimationFrame(() => box.scrollIntoView({ block: "nearest", behavior: "auto" }));
}

function renderFixLabel() {
  const r = lastResult;
  if (!r || !r.fix) return;
  $("fix-label").textContent = r.fix === "dns"
    ? t("fix.dns", { name: (providerById(preferred)?.name || "SECURE").toUpperCase() })
    : state?.warp.installed ? t("fix.warp") : t("fix.install");
}

function renderSaveButton() {
  const saved = lastResult && servers().some((s) => s.target === lastResult.label);
  $("save-label").textContent = saved ? t("res.saved") : t("res.save");
  $("btn-save").classList.toggle("saved-on", !!saved);
  $("btn-save").title = saved ? t("res.savedTitle") : t("res.saveTitle");
}

function lane(key, ip, probe) {
  const lvl = LANE_LEVEL[probe.result] || "bad";
  const label = probe.result === "no-ip" ? "—" : t(`lane.${probe.result}`) || t("lane.error");
  $(`res-${key}-ip`).textContent = ip || "—";
  const st = $(`res-${key}-state`);
  st.textContent = probe.ms != null ? `${label} · ${probe.ms} ms` : label;
  st.style.color = LEVEL[lvl];
  st.title = probe.detail || "";
}

function renderRecent() {
  const box = $("recent");
  box.innerHTML = "";
  const pinned = new Set(servers().map((s) => s.target));
  const list = recent().filter((h) => !pinned.has(h));
  $("scan-hint").hidden = list.length > 0 || pinned.size > 0;
  for (const h of list) {
    const chip = document.createElement("span");
    chip.className = "chip recent-chip";
    const b = document.createElement("button");
    b.type = "button";
    b.className = "chip-main";
    b.textContent = h;
    b.addEventListener("click", () => { $("target").value = h; scan(); });
    const x = document.createElement("button");
    x.type = "button";
    x.className = "chip-x";
    x.title = t("recent.del");
    x.setAttribute("aria-label", `${t("recent.del")} ${h}`);
    x.innerHTML = '<svg><use href="#i-close" /></svg>';
    x.addEventListener("click", () => removeRecent(h));
    chip.append(b, x);
    box.appendChild(chip);
  }
}

// ---------- saved servers ("Server Saya") ----------
// Each entry: { name, target, code: online|dns|notfound|down|fail, ms, verdict, at }.
// The status is stored as a code (not text) so it re-renders in either language.
function servers() {
  try {
    return (JSON.parse(localStorage.getItem("servers")) || []).map(migrateServer);
  } catch { return []; }
}
function migrateServer(s) {
  if (s.code || !s.level) return s; // older builds stored display text + color
  const code = s.level === "ok" ? "online" : s.level === "warn" ? "dns" : "down";
  const ms = /(\d+)\s*ms/.exec(s.stat || "")?.[1];
  return { name: s.name, target: s.target, code, ms: ms ? Number(ms) : null, verdict: s.verdict, at: s.at };
}
function storeServers(list) {
  localStorage.setItem("servers", JSON.stringify(list));
  renderSaved();
  renderRecent();
  renderSaveButton();
}

function statusCode(r) {
  if (r.level === "ok") return "online";
  if (r.fix === "dns") return "dns";
  if (r.systemIp == null && r.cleanIp == null) return "notfound";
  return "down";
}
const CODE_LEVEL = { online: "ok", dns: "warn", notfound: "bad", down: "bad", fail: "bad" };

function recordStatus(r) {
  const list = servers();
  const s = list.find((x) => x.target === r.label);
  if (!s) return;
  Object.assign(s, { code: statusCode(r), ms: r.level === "ok" ? r.system.ms : null, verdict: r.verdict, at: Date.now() });
  localStorage.setItem("servers", JSON.stringify(list));
  renderSaved();
}

function ago(ts) {
  if (!ts) return "";
  const m = Math.round((Date.now() - ts) / 60000);
  return m < 1 ? t("srv.ago.now") : m < 60 ? t("srv.ago.min", { n: m }) : m < 1440 ? t("srv.ago.hour", { n: Math.round(m / 60) }) : t("srv.ago.day", { n: Math.round(m / 1440) });
}

function renderSaved(checking) {
  const list = servers();
  $("saved-empty").hidden = list.length > 0;
  $("saved-links").hidden = list.length === 0;
  const box = $("saved");
  box.innerHTML = "";
  const watching = watched();
  for (const s of list) {
    const row = document.createElement("div");
    row.className = "srv";
    row.setAttribute("role", "button");
    row.tabIndex = 0;
    row.innerHTML = `<i class="sdot"></i><div class="meta"><div class="name"></div><div class="addr"></div></div><span class="stat"></span>
      <button class="icon-btn bell"><svg><use href="#i-bell" /></svg></button>
      <button class="icon-btn del"><svg><use href="#i-close" /></svg></button>`;
    row.querySelector(".name").textContent = s.name;
    row.querySelector(".addr").textContent = s.target;
    const bell = row.querySelector(".bell");
    const on = watching.includes(s.target);
    bell.classList.toggle("on", on);
    bell.title = on ? t("srv.bellOn") : t("srv.bell");
    bell.setAttribute("aria-label", bell.title);
    bell.setAttribute("aria-pressed", String(on));
    bell.addEventListener("click", (e) => { e.stopPropagation(); toggleWatch(s); });
    const del = row.querySelector(".del");
    del.title = t("srv.del");
    del.setAttribute("aria-label", `${t("srv.del")} ${s.name}`);
    del.addEventListener("click", (e) => {
      e.stopPropagation();
      setWatched(watched().filter((x) => x !== s.target));
      storeServers(servers().filter((x) => x.target !== s.target));
    });

    const dot = row.querySelector(".sdot");
    const stat = row.querySelector(".stat");
    if (checking === s.target) {
      dot.classList.add("pulse");
      stat.textContent = t("stat.checking");
    } else if (s.code) {
      const c = LEVEL[CODE_LEVEL[s.code] || "bad"];
      dot.style.background = c;
      dot.style.boxShadow = `0 0 8px ${tint(c, 70)}`;
      stat.textContent = s.code === "online" && s.ms != null ? `${t("stat.online")} · ${s.ms} ms` : t(`stat.${s.code}`);
      stat.style.color = c;
      row.title = `${s.verdict || ""} · ${ago(s.at)}`;
    }
    const open = () => { if (busy) return; $("target").value = s.target; scan(); };
    row.addEventListener("click", open);
    row.addEventListener("keydown", (e) => { if (e.key === "Enter" && e.target === row) open(); });
    box.appendChild(row);
  }
}

function toggleSave() {
  const r = lastResult;
  if (!r) return;
  if (servers().some((s) => s.target === r.label)) {
    setWatched(watched().filter((x) => x !== r.label));
    storeServers(servers().filter((s) => s.target !== r.label));
    toast(t("save.removed", { name: r.label }), "info");
    return;
  }
  $("save-form").hidden = false;
  $("save-name").value = "";
  const guess = `${r.host.split(".").slice(-2, -1)[0] || "Server"} ${r.kind === "tcp" ? "Login" : "Patch"}`;
  $("save-name").placeholder = t("save.placeholder", { name: guess });
  $("save-name").focus();
}

function confirmSave(e) {
  e.preventDefault();
  const r = lastResult;
  if (!r) return;
  const name = $("save-name").value.trim() || r.label;
  const list = servers().filter((s) => s.target !== r.label);
  list.push({ name, target: r.label });
  storeServers(list);
  recordStatus(r);
  $("save-form").hidden = true;
  toast(t("save.done"), "info");
}

function checkAll() {
  const list = servers();
  if (!list.length) return;
  run(async () => {
    let ok = 0;
    for (const [i, s] of list.entries()) {
      $("check-all-label").textContent = t("srv.checking", { i: i + 1, n: list.length });
      renderSaved(s.target);
      try {
        const r = await backend.invoke("diagnose", { target: s.target });
        recordStatus(r);
        if (r.level === "ok") ok++;
      } catch (err) {
        const all = servers();
        const x = all.find((y) => y.target === s.target);
        if (x) Object.assign(x, { code: "fail", ms: null, verdict: String(err), at: Date.now() });
        localStorage.setItem("servers", JSON.stringify(all));
      }
    }
    renderSaved();
    toast(t("check.summary", { ok, n: list.length }), ok === list.length ? "info" : "error");
  }, t("srv.checkBusy"));
}

// ---------- watch: "Kabari kalau online" ----------
// The Rust side re-checks watched servers every minute, even with the window hidden in the tray.
function watched() {
  try { return JSON.parse(localStorage.getItem("watch")) || []; }
  catch { return []; }
}
function setWatched(list) {
  localStorage.setItem("watch", JSON.stringify(list));
  const names = Object.fromEntries(servers().map((s) => [s.target, s.name]));
  backend.invoke("set_watch", { items: list.map((x) => [x, names[x] || x]) }).catch(() => {});
}
function toggleWatch(s) {
  const list = watched();
  if (list.includes(s.target)) {
    setWatched(list.filter((x) => x !== s.target));
    toast(t("watch.off", { name: s.name }), "info");
  } else {
    setWatched([...list, s.target]);
    toast(t("watch.on", { name: s.name }), "info");
  }
  renderSaved();
}
function onServerOnline({ target, name, diagnosis }) {
  setWatched(watched().filter((x) => x !== target));
  recordStatus(diagnosis);
  toast(t("watch.online", { name }), "info");
}

// ---------- share / import a server list ----------
// Format: "LN1." + base64url(JSON [[name, target], ...]) + "." — the closing dot lets the code
// be found inside a whole pasted chat message (inputs drop line breaks on paste).
const CODE_PREFIX = "LN1.";
// "LN1.<payload>." or a web link ".../s/<payload>".
const CODE_RE = /LN1\.([A-Za-z0-9_-]{8,})\.|lacaknet\.vercel\.app\/(?:(?:id|en)\/)?s\/([A-Za-z0-9_-]{8,})/;
const SITE = "https://lacaknet.vercel.app";
function sharePayload(list) {
  const bytes = new TextEncoder().encode(JSON.stringify(list.map((s) => [s.name, s.target])));
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
const encodeServers = (list) => CODE_PREFIX + sharePayload(list) + ".";
function decodeServers(code) {
  const m = CODE_RE.exec(code);
  if (!m) throw new Error("format");
  const bin = atob((m[1] || m[2]).replace(/-/g, "+").replace(/_/g, "/"));
  const data = JSON.parse(new TextDecoder().decode(Uint8Array.from(bin, (c) => c.charCodeAt(0))));
  if (!Array.isArray(data)) throw new Error("format");
  return data
    .filter((x) => Array.isArray(x) && typeof x[0] === "string" && typeof x[1] === "string")
    .map(([name, target]) => ({ name: name.slice(0, 28).trim() || target, target: target.trim().slice(0, 300) }))
    .filter((x) => x.target && !/\s/.test(x.target))
    .slice(0, 30);
}
async function copyText(text) {
  try { await navigator.clipboard.writeText(text); }
  catch {
    const ta = Object.assign(document.createElement("textarea"), { value: text });
    document.body.appendChild(ta); ta.select(); document.execCommand("copy"); ta.remove();
  }
}
async function shareServers() {
  const list = servers();
  if (!list.length) return;
  await copyText(t("share.link", { names: list.map((s) => s.name).join(", "), link: `${SITE}/s/${sharePayload(list)}` }));
  toast(t("share.done", { n: list.length }), "info");
}
function importServers(code) {
  let incoming;
  try { incoming = decodeServers(code); }
  catch { toast(t("import.bad")); return; }
  if (!incoming.length) { toast(t("import.empty")); return; }
  const list = servers();
  let added = 0;
  for (const s of incoming) {
    if (list.some((x) => x.target === s.target)) continue;
    list.push(s);
    added++;
  }
  storeServers(list);
  $("target").value = "";
  toast(added ? t("import.done", { n: added }) : t("import.dupe"), "info");
  $("saved-box").scrollIntoView({ block: "nearest", behavior: "auto" });
}

// ---------- ping monitor ----------
const targetIp = (r) => (r.system.result === "ok" ? r.systemIp : r.clean.result === "ok" ? r.cleanIp : r.systemIp || r.cleanIp);
let pingRun = 0; // bumped to cancel a running monitor

function stopPing() {
  pingRun++;
  $("btn-ping").classList.remove("live");
  $("btn-ping").setAttribute("aria-pressed", "false");
  $("ping-label").textContent = t("tool.ping");
}

async function startPing() {
  if ($("btn-ping").classList.contains("live")) { stopPing(); return; }
  const r = lastResult;
  const ip = r && targetIp(r);
  if (!ip) return;
  const runId = ++pingRun;
  const samples = (lastPing = []);
  $("btn-ping").classList.add("live");
  $("btn-ping").setAttribute("aria-pressed", "true");
  $("ping-panel").hidden = false;
  $("ping-note").style.color = "";
  $("ping-note").textContent = t("ping.measuring", { addr: `${ip}:${r.port}` });
  drawPing(samples);
  for (let i = 0; i < 30 && runId === pingRun; i++) {
    $("ping-label").textContent = t("tool.stop", { s: 30 - i });
    const t0 = performance.now();
    let ms = null;
    try { ms = await backend.invoke("tcp_ping", { ip, port: r.port }); } catch {}
    if (runId !== pingRun) return;
    samples.push(ms);
    drawPing(samples);
    await new Promise((res) => setTimeout(res, Math.max(0, 1000 - (performance.now() - t0))));
  }
  if (runId !== pingRun) return;
  stopPing();
  pingVerdict(samples);
}

function pingStats(samples) {
  const ok = samples.filter((v) => v != null);
  const loss = samples.length ? Math.round(((samples.length - ok.length) / samples.length) * 100) : 0;
  if (!ok.length) return { avg: null, min: null, jitter: null, loss };
  const avg = Math.round(ok.reduce((a, b) => a + b, 0) / ok.length);
  let jitter = 0;
  for (let i = 1; i < ok.length; i++) jitter += Math.abs(ok[i] - ok[i - 1]);
  jitter = ok.length > 1 ? Math.round(jitter / (ok.length - 1)) : 0;
  return { avg, min: Math.min(...ok), jitter, loss };
}

function drawPing(samples) {
  const svg = $("spark");
  const W = 300, H = 64, N = 30;
  const ok = samples.filter((v) => v != null);
  const top = Math.max(80, ...ok) * 1.15;
  const x = (i) => (i / (N - 1)) * W;
  const y = (v) => H - 4 - (v / top) * (H - 10);
  let line = "", area = "";
  samples.forEach((v, i) => {
    if (v == null) return;
    line += `${line ? "L" : "M"}${x(i).toFixed(1)},${y(v).toFixed(1)}`;
  });
  if (ok.length > 1) {
    const first = samples.findIndex((v) => v != null);
    const last = samples.length - 1 - [...samples].reverse().findIndex((v) => v != null);
    area = `${line}L${x(last).toFixed(1)},${H}L${x(first).toFixed(1)},${H}Z`;
  }
  const drops = samples.map((v, i) => (v == null ? `<line x1="${x(i)}" x2="${x(i)}" y1="0" y2="${H}" style="stroke:var(--bad)" stroke-width="2" opacity=".7"/>` : "")).join("");
  svg.innerHTML = `
    <defs><linearGradient id="g-spark" x1="0" y1="0" x2="0" y2="1"><stop offset="0" style="stop-color:var(--cyan)" stop-opacity=".35"/><stop offset="1" style="stop-color:var(--cyan)" stop-opacity="0"/></linearGradient></defs>
    <line x1="0" x2="${W}" y1="${y(100)}" y2="${y(100)}" style="stroke:var(--line-2)" stroke-dasharray="3 4"/>
    ${area ? `<path d="${area}" fill="url(#g-spark)"/>` : ""}
    ${drops}
    ${line ? `<path d="${line}" fill="none" stroke="url(#g-accent)" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" vector-effect="non-scaling-stroke"/>` : ""}`;
  const st = pingStats(samples);
  const cell = (v, unit, label) => `<div>${v == null ? "—" : v + unit}<small>${label}</small></div>`;
  $("ping-stats").innerHTML = cell(st.avg, "", t("ping.avg")) + cell(st.min, "", t("ping.min")) + cell(st.jitter, "", t("ping.jitter")) + cell(st.loss, "%", t("ping.loss"));
}

function pingVerdict(samples) {
  const st = pingStats(samples);
  const note = $("ping-note");
  if (st.avg == null) { note.textContent = t("ping.none"); note.style.color = LEVEL.bad; return; }
  const great = st.avg < 60 && st.jitter < 10 && st.loss === 0;
  const fine = st.avg < 120 && st.jitter < 25 && st.loss <= 3;
  note.style.color = great ? LEVEL.ok : fine ? LEVEL.warn : LEVEL.bad;
  note.textContent = great ? t("ping.great") : fine ? t("ping.fine") : st.loss > 3 ? t("ping.loss.bad", { loss: st.loss }) : t("ping.high");
}

// ---------- route check ----------
function traceRoute() {
  const r = lastResult;
  const ip = r && targetIp(r);
  if (!ip) return;
  run(async () => {
    const tr = await backend.invoke("trace_route", { ip });
    $("trace-panel").hidden = false;
    $("trace-summary").textContent = tr.summary;
    $("trace-summary").style.color = LEVEL[tr.level];
    const ol = $("hops");
    ol.innerHTML = "";
    for (const h of tr.hops) {
      const li = document.createElement("li");
      li.className = h.zone === "target" ? "target" : h.ip ? "" : "silent";
      li.innerHTML = `<span class="n"></span><span class="ip"></span><span class="ms"></span><span class="z"></span>`;
      li.querySelector(".n").textContent = h.ttl;
      li.querySelector(".ip").textContent = h.ip || t("trace.silent");
      li.querySelector(".ms").textContent = h.ms != null ? `${h.ms} ms` : "";
      const z = li.querySelector(".z");
      const zone = ["local", "carrier", "target"].includes(h.zone) ? t(`zone.${h.zone}`) : "";
      if (zone) z.textContent = zone; else z.remove();
      ol.appendChild(li);
    }
    $("trace-panel").scrollIntoView({ block: "nearest", behavior: "auto" });
  }, t("tool.traceBusy"));
}

// ---------- auto-update ----------
// Checked at start-up and every 6 hours (the app may live in the tray for days).
async function checkUpdate() {
  try {
    const u = await backend.invoke("check_update");
    if (!u) return;
    $("update-title").textContent = t("update.title", { v: u.version });
    $("update-notes").textContent = u.notes || t("update.notes");
    $("update").hidden = false;
  } catch { /* offline or no release channel yet: stay quiet */ }
}
function installUpdate() {
  $("btn-update").disabled = true;
  $("btn-update").textContent = t("update.downloading");
  backend.invoke("install_update").catch((e) => {
    toast(String(e));
    $("btn-update").disabled = false;
    $("btn-update").textContent = t("update.btn");
  });
}

// ---------- helpers ----------
function recent() {
  try { return JSON.parse(localStorage.getItem("recent")) || []; }
  catch { return []; }
}
function removeRecent(host) {
  localStorage.setItem("recent", JSON.stringify(recent().filter((h) => h !== host)));
  if ($("target").value.trim() === host) $("target").value = "";
  renderRecent();
  // Keep keyboard users in the list: focus the next remaining chip, or the scan box.
  ($("recent").querySelector(".chip-x") || $("target")).focus();
}
function pushRecent(host) {
  const list = [host, ...recent().filter((h) => h !== host)].slice(0, 6);
  localStorage.setItem("recent", JSON.stringify(list));
  renderRecent();
}

let toastTimer;
function toast(msg, kind = "error") {
  const el = $("toast");
  el.textContent = msg;
  el.className = `toast show ${kind === "info" ? "info" : ""}`;
  el.setAttribute("role", kind === "info" ? "status" : "alert");
  clearTimeout(toastTimer);
  // Long messages stay longer so they can actually be read.
  toastTimer = setTimeout(() => (el.className = "toast"), Math.min(9000, 3000 + msg.length * 45));
}

const BUSY_IDS = ["tgl-dns", "tgl-warp", "btn-scan", "btn-fix", "btn-bench", "btn-check-all", "btn-save", "btn-trace", "btn-pending"];
function setBusy(on, label) {
  busy = on;
  for (const id of BUSY_IDS) $(id).disabled = on;
  if (!on) $("check-all-label").textContent = t("srv.checkAll");
  for (const el of $("providers").children) el.disabled = on;
  $("scan-label").textContent = on && label ? label : t("scan.btn");
  $("btn-scan").querySelector("svg").classList.toggle("spin", on && !!label);
  document.body.classList.toggle("busy", on);
}

async function run(task, label) {
  if (busy) return;
  setBusy(true, label);
  try { await task(); }
  catch (e) { toast(String(e)); }
  finally {
    setBusy(false);
    render();
    renderFixLabel();
    if (lastResult && $("btn-trace")) $("btn-trace").disabled = !targetIp(lastResult);
  }
}

const refresh = async () => { state = await backend.invoke("get_state"); };
const setDns = async (mode) => { state = await backend.invoke("set_dns", { mode }); };
const openUrl = (url) => backend.invoke("open_url", { url }).catch((e) => toast(String(e)));
const WARP_URL = "https://one.one.one.one/";

// Keep the status fresh (Wi-Fi changes, WARP toggled elsewhere) without hammering warp-cli:
// only while the window is visible and nothing else is running.
async function quietRefresh() {
  if (busy || document.hidden) return;
  try { state = await backend.invoke("get_state"); render(); } catch {}
}

// ---------- feed (sneak peek, feedback link) from the website ----------
const FEED_URL = `${SITE}/feed.json`;
const PEEK_STATUS = ["idea", "exploring", "building", "soon"];
let feed = readFeed(localStorage.getItem("feed"));

// Strict reading: anything unexpected is dropped, text is clamped, links must be https.
function readFeed(raw) {
  try {
    const f = typeof raw === "string" ? JSON.parse(raw) : raw;
    if (!f || f.schema !== 1) return null;
    const text = (o) => (o && typeof o.id === "string" && typeof o.en === "string" ? { id: o.id.slice(0, 200), en: o.en.slice(0, 400) } : null);
    const peek = (Array.isArray(f.peek) ? f.peek : [])
      .map((p) => ({ status: PEEK_STATUS.includes(p?.status) ? p.status : "idea", title: text(p?.title), body: text(p?.body) }))
      .filter((p) => p.title && p.body)
      .slice(0, 8);
    const fb = f.links?.feedback;
    return { peek, feedback: typeof fb === "string" && /^https:\/\/[^\s]+$/.test(fb) ? fb : null };
  } catch { return null; }
}

async function loadFeed() {
  if (!TAURI && !Q.has("feed")) return renderFeed();
  try {
    const res = await fetch(FEED_URL, { cache: "no-cache" });
    const next = readFeed(await res.json());
    if (next) { feed = next; localStorage.setItem("feed", JSON.stringify({ schema: 1, peek: next.peek, links: { feedback: next.feedback } })); }
  } catch { /* offline: keep the cached copy */ }
  renderFeed();
}

function renderFeed() {
  $("btn-peek").hidden = !feed?.peek.length;
  const list = $("peek-items");
  list.replaceChildren();
  for (const p of feed?.peek || []) {
    const item = document.createElement("div");
    item.className = "peek-item";
    const badge = document.createElement("span");
    badge.className = `peek-status ${p.status}`;
    badge.textContent = t(`peek.${p.status}`);
    const b = document.createElement("b");
    b.textContent = p.title[lang] || p.title.id;
    const d = document.createElement("p");
    d.textContent = p.body[lang] || p.body.id;
    item.append(badge, b, d);
    list.append(item);
  }
}

// ---------- "Yang baru" (what's new, bundled in whatsnew.js) ----------
const NEWS = Array.isArray(window.LN_WHATSNEW) ? window.LN_WHATSNEW : [];
function renderNews() {
  const list = $("news-items");
  list.replaceChildren();
  NEWS.forEach((rel, i) => {
    const head = document.createElement("div");
    head.className = "news-ver";
    head.textContent = `v${rel.v}`;
    if (i === 0) {
      const badge = document.createElement("span");
      badge.className = "news-latest";
      badge.textContent = t("news.latest");
      head.append(badge);
    }
    list.append(head);
    for (const it of rel.items) {
      const item = document.createElement("div");
      item.className = "help-item";
      const tile = document.createElement("div");
      tile.className = `tile ${it.color || "cyan"}`;
      tile.innerHTML = `<svg><use href="#i-${it.icon}" /></svg>`; // icon ids from the bundled whatsnew.js
      const body = document.createElement("div");
      const b = document.createElement("b");
      b.textContent = it.t[lang] || it.t.id;
      const p = document.createElement("p");
      p.textContent = it.d[lang] || it.d.id;
      body.append(b, p);
      item.append(tile, body);
      list.append(item);
    }
  });
}
function openNews(from) {
  localStorage.setItem("seenVersion", info.version);
  $("news-dot").hidden = true;
  openSheet("news", from || $("btn-news"));
}
// After an update, show what's new once (with a dot on the version button until opened).
// A fresh install only records the version: nothing to announce yet.
function setupNews() {
  const seen = localStorage.getItem("seenVersion");
  if (!seen) { localStorage.setItem("seenVersion", info.version); return; }
  if (seen === info.version || NEWS[0]?.v !== info.version) return;
  $("news-dot").hidden = false;
  setTimeout(() => { if (!document.querySelector(".modal:not([hidden])")) openNews(); }, 1200);
}

// ---------- feedback & crash reports ----------
async function diagnosticsText() {
  const base = await backend.invoke("diagnostics").catch(() => `LacakNet ${info.version}\n`);
  const st = state ? [
    `DNS: ${state.dns.mode}${state.dns.encrypted ? " (encrypted)" : ""} · adapters ${state.dns.adapters.length}`,
    `WARP: ${state.warp.installed ? (state.warp.connected ? "on" : "off") : "not installed"}`,
    `VPN: ${state.vpn ? `${state.vpn.name}${state.vpn.full ? "" : " (split)"}` : "none"}`,
  ].join("\n") : "";
  return `${base.trim()}\n\n--- app state ---\n${st}\nLanguage: ${lang}`;
}
async function copyDiagnostics() {
  await copyText(await diagnosticsText());
  toast(t("fb.copied"), "info");
}
// The form posts to the website, which files it in the owner's sheet. No secret lives in the app.
const FEEDBACK_URL = `${SITE}/api/feedback`;
let fbBusy = false;
function setFbStatus(msg, tone = "") {
  const el = $("fb-status");
  el.hidden = !msg;
  el.textContent = msg;
  el.className = `fb-status ${tone}`;
}
async function openFeedback(from, crashed = false) {
  if (crashed) {
    $("fb-crashed").hidden = false;
    document.querySelector('input[name="fb-kind"][value="bug"]').checked = true;
    $("fb-diag").checked = true;
  }
  setFbStatus("");
  openSheet("fb", from);
  $("fb-message").focus();
  $("fb-diag-text").textContent = await diagnosticsText();
}
async function sendFeedback(e) {
  e.preventDefault();
  if (fbBusy) return;
  const message = $("fb-message").value.trim();
  if (message.length < 5) {
    setFbStatus(t("fb.tooShort"), "bad");
    $("fb-message").focus();
    return;
  }
  fbBusy = true;
  $("btn-fb-send").disabled = true;
  setFbStatus(t("fb.sending"));
  try {
    const body = {
      kind: document.querySelector('input[name="fb-kind"]:checked')?.value || "other",
      message,
      contact: $("fb-contact").value.trim(),
      diagnostics: $("fb-diag").checked ? await diagnosticsText() : "",
      version: info.version,
      source: "app",
      lang,
    };
    if (!TAURI) {
      // Browser preview: the site only accepts the app's origin, so fake the round trip.
      await new Promise((r) => setTimeout(r, 400));
      if (Q.has("fbfail")) throw new Error("failed");
    } else {
      const res = await fetch(FEEDBACK_URL, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
      if (!res.ok) throw new Error(res.status === 429 ? "rate" : "failed");
    }
    $("fb-message").value = "";
    $("fb-contact").value = "";
    $("fb-crashed").hidden = true;
    setFbStatus(t("fb.sent"), "ok");
  } catch (err) {
    // Offline or refused: what they typed stays in the form.
    setFbStatus(t(err?.message === "rate" ? "fb.rate" : "fb.failed"), "bad");
  } finally {
    fbBusy = false;
    $("btn-fb-send").disabled = false;
  }
}

// ---------- sheets (support, help, sneak peek, feedback) ----------
let sheetFrom = null;
function openSheet(id, from) {
  sheetFrom = from || document.activeElement;
  $(id).hidden = false;
  $(id).querySelector(".sheet").scrollTop = 0;
  // Focus the close button without scrolling the sheet to it, so it opens at the top.
  $(id).querySelector('[id$="-close"]')?.focus({ preventScroll: true });
}
function closeSheet(id) {
  $(id).hidden = true;
  sheetFrom?.focus?.();
}

// ---------- tray menu ----------
let trayKey = "";
function reportTray(on, mode, w) {
  const info = { dnsOn: on, dnsName: on ? providerById(mode)?.name || t("pill.custom") : "", warpOn: w.connected, warpInstalled: w.installed };
  const key = JSON.stringify(info);
  if (key === trayKey) return;
  trayKey = key;
  backend.invoke("set_tray_state", { info }).catch(() => {});
}
// The tray's Secure DNS / WARP items act exactly like the switches in the window.
function onTrayToggle(what) {
  if (!state || busy) return;
  if (what === "dns") run(() => setDns(dnsOn() ? "auto" : preferred));
  else if (what === "warp" && state.warp.installed) run(async () => { state = await backend.invoke("set_warp", { on: !state.warp.connected }); });
}

// ---------- VPN / WARP awareness ----------
function countryName(code) {
  try { return new Intl.DisplayNames([lang === "en" ? "en" : "id"], { type: "region" }).of(code) || code; }
  catch { return code; }
}

let netKey = null;
let vpnKey = null;
// Called from render(): when WARP or a VPN comes or goes, look up where we appear from again,
// and re-run the last scan if the VPN changed (its verdict was measured on the old path).
function onNetChange() {
  if (!state) return;
  const vpnNow = JSON.stringify(state.vpn ?? null);
  const key = `${vpnNow}|${!!state.warp.connected}`;
  if (key === netKey) return;
  const vpnChanged = vpnKey !== null && vpnNow !== vpnKey;
  netKey = key;
  vpnKey = vpnNow;
  exit = null;
  refreshExit();
  if (vpnChanged && lastResult && !busy) {
    const target = lastResult.label;
    setTimeout(() => run(async () => {
      renderResult(await backend.invoke("diagnose", { target }));
      toast(t("vpn.changed"), "info");
    }, t("scan.busy")), 0);
  }
}

async function refreshExit() {
  if (!state || (!state.vpn && !state.warp.connected)) return;
  const asked = netKey;
  try {
    const e = await backend.invoke("exit_location");
    if (asked !== netKey) return; // the connection changed again meanwhile
    exit = e;
    render();
    renderVpnNote();
  } catch { /* offline or blocked: just don't show a location */ }
}

function vpnReportLine(vpn) {
  const parts = [vpn.name];
  if (exit) parts.push(countryName(exit.country));
  if (!vpn.full) parts.push(t("report.split"));
  return `${t("report.vpn")}: ${parts.join(" · ")}`;
}

function renderVpnNote() {
  const r = lastResult;
  if (!r) return;
  const vpn = state?.vpn;
  const text = vpn
    ? t("res.vpnActive", { name: vpn.name, where: exit ? ` · ${t("where", { c: countryName(exit.country) })}` : "" })
    : r.level === "bad" && !r.fix ? t("res.vpnHint") : "";
  $("res-vpn").hidden = !text;
  $("res-vpn").textContent = text;
}

// ---------- actions ----------
function chooseProvider(id) {
  preferred = id;
  localStorage.setItem("provider", id);
  run(() => setDns(id));
}

function scan() {
  const target = $("target").value.trim();
  if (!target) { toast(t("scan.empty")); $("target").focus(); return; }
  if (CODE_RE.test(target)) { importServers(target); return; }
  run(async () => {
    const r = await backend.invoke("diagnose", { target });
    renderResult(r);
    pushRecent(r.label);
  }, t("scan.busy"));
}

function runBench() {
  if (busy) return;
  $("bench-note").textContent = t("bench.running");
  run(async () => {
    const items = await backend.invoke("bench_dns");
    bench = Object.fromEntries(items.map((i) => [i.id, i.ms]));
    const best = items.find((i) => i.id !== "network" && i.ms != null);
    const net = items.find((i) => i.id === "network");
    $("bench-note").textContent = !best ? t("bench.none")
      : net?.ms != null ? t("bench.vsNet", { net: net.ms, name: best.name, ms: best.ms })
      : t("bench.best", { name: best.name, ms: best.ms });
    $("bench-note").title = t("bench.hint");
  });
}

function reportText(r) {
  const label = (p) => (p.result === "tls" ? t("report.tls") : p.result === "no-ip" ? t("report.noip") : t(`lane.${p.result}`));
  const laneText = (ip, p) => `${ip || "-"} → ${label(p)}${p.ms != null ? ` (${p.ms} ms)` : ""}`;
  const mode = state?.dns.mode;
  const dnsName = providerById(mode)?.name || (mode === "auto" ? t("report.auto") : mode);
  const stamp = new Date().toLocaleString(lang === "en" ? "en-GB" : "id-ID", { dateStyle: "medium", timeStyle: "short" });
  return [
    t("report.title", { v: info.version }),
    `${t("report.target")}: ${r.label} (${r.kind === "tcp" ? t("report.portTest") : r.kind.toUpperCase()})`,
    `${t("report.result")}: ${r.verdict}`,
    `${t("report.sys")}: ${laneText(r.systemIp, r.system)}`,
    `${t("report.clean")}: ${laneText(r.cleanIp, r.clean)}`,
    `${t("report.settings")}: DNS ${dnsName} · WARP ${state?.warp.connected ? "on" : "off"}`,
    ...(state?.vpn ? [vpnReportLine(state.vpn)] : []),
    `${t("report.advice")}: ${r.advice}`,
    `${t("report.time")}: ${stamp}`,
  ].join("\n");
}

async function copyReport() {
  if (!lastResult) return;
  await copyText(reportText(lastResult));
  toast(t("report.copied"), "info");
}

function fix() {
  const r = lastResult;
  if (!r) return;
  if (r.fix === "warp" && !state.warp.installed) { openUrl(WARP_URL); return; }
  run(async () => {
    if (r.fix === "dns") await setDns(preferred);
    else state = await backend.invoke("set_warp", { on: true });
    renderResult(await backend.invoke("diagnose", { target: r.label }));
  }, t("fix.busy"));
}

function openModal() {
  $("modal").hidden = false;
  $("btn-modal-close").focus({ preventScroll: true });
}
function closeModal() {
  $("modal").hidden = true;
  $("btn-support").focus();
}

// ---------- "?" help: one sheet per feature ----------
// Each item reads help.<id>.t / .d / .w (".w" = optional "when to use" line).
const HELP = {
  status: { title: "help.status.title", tip: "help.status.tip", items: [["state", "shield", "cyan"], ["vpnDetect", "tunnel", "pink"], ["where", "globe", "violet"]] },
  dns: { title: "help.title", tip: "help.tip", focus: "dns", items: [["dns", "globe", "cyan"], ["warp", "tunnel", "violet"], ["vpn", "globe", "pink"], ["bench", "bolt", "cyan"]] },
  warp: { title: "help.title", tip: "help.tip", focus: "warp", items: [["dns", "globe", "cyan"], ["warp", "tunnel", "violet"], ["vpn", "globe", "pink"]] },
  scan: { title: "help.scan.title", tip: "help.scan.tip", items: [["scanWhat", "search", "cyan"], ["scanLanes", "shield", "violet"], ["scanFix", "bolt", "cyan"]] },
  tools: { title: "help.tools.title", items: [["ping", "pulse", "cyan"], ["trace", "route", "violet"], ["report", "copy", "cyan"]] },
  saved: { title: "help.saved.title", items: [["savedList", "star", "cyan"], ["bell", "bell", "violet"], ["share", "share", "cyan"]] },
};

let helpFrom = null;
let helpTopic = null;
function renderHelp() {
  const topic = HELP[helpTopic];
  if (!topic) return;
  $("help-title").textContent = t(topic.title);
  const list = $("help-items");
  list.replaceChildren();
  for (const [id, icon, color] of topic.items) {
    const item = document.createElement("div");
    item.className = "help-item" + (topic.focus === id ? " focus" : "");
    const tile = document.createElement("div");
    tile.className = `tile ${color}`;
    tile.innerHTML = `<svg><use href="#i-${icon}" /></svg>`; // fixed icon names from HELP above
    const body = document.createElement("div");
    const b = document.createElement("b");
    b.textContent = t(`help.${id}.t`);
    const p = document.createElement("p");
    p.textContent = t(`help.${id}.d`);
    body.append(b, p);
    const when = window.NT_I18N[lang][`help.${id}.w`];
    if (when) {
      const small = document.createElement("small");
      small.textContent = when;
      body.append(small);
    }
    item.append(tile, body);
    list.append(item);
  }
  $("help-tip").hidden = !topic.tip;
  $("help-tip").textContent = topic.tip ? t(topic.tip) : "";
}
function openHelp(e) {
  helpFrom = e.currentTarget;
  helpTopic = helpFrom.dataset.help;
  renderHelp();
  $("help").hidden = false;
  $("help").querySelector(".sheet").scrollTop = 0;
  $("btn-help-close").focus({ preventScroll: true });
}
function closeHelp() {
  $("help").hidden = true;
  helpFrom?.focus();
}

// ---------- wiring ----------
$("btn-min").addEventListener("click", () => backend.minimize());
$("btn-close").addEventListener("click", () => backend.close());
$("btn-lang").addEventListener("click", () => setLang(lang === "id" ? "en" : "id"));
$("btn-theme").addEventListener("click", toggleTheme);
$("tgl-dns").addEventListener("change", (e) => {
  const on = e.target.checked;
  run(() => setDns(on ? preferred : "auto"));
});
$("tgl-warp").addEventListener("change", (e) => {
  const on = e.target.checked;
  run(async () => { state = await backend.invoke("set_warp", { on }); });
});
$("btn-pending").addEventListener("click", () => run(() => setDns(state.dns.mode)));
$("btn-encrypt").addEventListener("click", () => run(() => setDns(state.dns.mode)));
$("btn-peek").addEventListener("click", (e) => openSheet("peek", e.currentTarget));
$("btn-news").addEventListener("click", (e) => openNews(e.currentTarget));
$("btn-news-close").addEventListener("click", () => closeSheet("news"));
$("btn-news-web").addEventListener("click", () => openUrl(`${SITE}/${lang}/baru`));
$("btn-feedback").addEventListener("click", (e) => openFeedback(e.currentTarget));
$("btn-peek-close").addEventListener("click", () => closeSheet("peek"));
$("btn-fb-close").addEventListener("click", () => closeSheet("fb"));
$("btn-peek-feedback").addEventListener("click", () => { closeSheet("peek"); openFeedback($("btn-feedback")); });
$("fb-form").addEventListener("submit", sendFeedback);
$("btn-fb-peek").addEventListener("click", (e) => {
  const open = $("fb-diag-box").hidden;
  $("fb-diag-box").hidden = !open;
  e.currentTarget.setAttribute("aria-expanded", String(open));
});
$("btn-fb-copy").addEventListener("click", copyDiagnostics);
$("btn-fb-logs").addEventListener("click", () => backend.invoke("open_logs").catch((e) => toast(String(e))));
for (const id of ["peek", "fb", "news"]) $(id).addEventListener("click", (e) => { if (e.target.id === id) closeSheet(id); });
$("btn-warp-install").addEventListener("click", () => openUrl(WARP_URL));
$("scan-form").addEventListener("submit", (e) => { e.preventDefault(); scan(); });
$("btn-fix").addEventListener("click", fix);
$("btn-bench").addEventListener("click", runBench);
$("btn-copy").addEventListener("click", copyReport);
$("btn-save").addEventListener("click", toggleSave);
$("save-form").addEventListener("submit", confirmSave);
$("btn-check-all").addEventListener("click", checkAll);
$("btn-share").addEventListener("click", shareServers);
$("target").addEventListener("paste", (e) => {
  const text = e.clipboardData?.getData("text") || "";
  if (CODE_RE.test(text)) { e.preventDefault(); importServers(text); }
});
$("btn-ping").addEventListener("click", startPing);
$("btn-trace").addEventListener("click", traceRoute);
$("btn-update").addEventListener("click", installUpdate);
if (TAURI?.event) {
  TAURI.event.listen("watch-online", (e) => onServerOnline(e.payload));
  TAURI.event.listen("tray-toggle", (e) => onTrayToggle(e.payload));
}
// UI errors go to the local log (Rust-side errors are logged where they happen).
const logUi = (source, message) => backend.invoke("log_error", { source, message: String(message) }).catch(() => {});
window.addEventListener("error", (e) => logUi("error", `${e.message} @ ${e.filename}:${e.lineno}`));
window.addEventListener("unhandledrejection", (e) => logUi("promise", e.reason?.stack || e.reason));

const support = window.LN_SUPPORT || {};
if (support.saweria || support.qris) {
  $("btn-support").hidden = false;
  if (support.qris) { $("qris").src = support.qris; $("qris").hidden = false; $("qris").onerror = () => ($("qris").hidden = true); }
  if (support.saweria) {
    $("btn-saweria").hidden = false;
    $("btn-saweria").addEventListener("click", () => openUrl(support.saweria));
  }
}
$("btn-support").addEventListener("click", openModal);
$("btn-modal-close").addEventListener("click", closeModal);
$("modal").addEventListener("click", (e) => { if (e.target.id === "modal") closeModal(); });
for (const b of document.querySelectorAll(".help-btn")) b.addEventListener("click", openHelp);
$("btn-help-close").addEventListener("click", closeHelp);
$("help").addEventListener("click", (e) => { if (e.target.id === "help") closeHelp(); });

document.addEventListener("keydown", (e) => {
  // Block the webview's reload shortcuts so it feels native.
  if (e.key === "F5" || (e.ctrlKey && e.key.toLowerCase() === "r")) e.preventDefault();
  if (e.key === "Escape") {
    if (!$("help").hidden) closeHelp();
    else if (!$("news").hidden) closeSheet("news");
    else if (!$("peek").hidden) closeSheet("peek");
    else if (!$("fb").hidden) closeSheet("fb");
    else if (!$("modal").hidden) closeModal();
    else if (!$("save-form").hidden) $("save-form").hidden = true;
  }
  // Ctrl+K / "/" jumps to the scan box.
  if ((e.ctrlKey && e.key.toLowerCase() === "k") || (e.key === "/" && !["INPUT", "TEXTAREA"].includes(document.activeElement?.tagName))) {
    e.preventDefault();
    $("target").focus();
    $("target").select();
  }
});
document.addEventListener("contextmenu", (e) => { if (e.target.tagName !== "INPUT") e.preventDefault(); });
document.addEventListener("visibilitychange", () => { if (!document.hidden) quietRefresh(); });
window.addEventListener("focus", quietRefresh);
// Follow the system theme until the user picks one.
matchMedia("(prefers-color-scheme: light)").addEventListener("change", (e) => {
  if (localStorage.getItem("theme")) return;
  document.documentElement.dataset.theme = e.matches ? "light" : "dark";
  renderTheme();
});

// ---------- boot ----------
(async () => {
  backend.invoke("set_lang", { lang }).catch(() => {});
  applyStaticText();
  renderTheme();
  $("ping-label").textContent = t("tool.ping");
  $("scan-label").textContent = t("scan.btn");
  try { info = await backend.invoke("app_info"); } catch {}
  $("footer-info").textContent = t("footer.by", { v: info.version, a: info.author });
  renderNews();
  setupNews();
  renderProviders();
  renderSaved();
  renderRecent();
  renderSaveButton();
  $("target").value = recent()[0] || "";
  setWatched(watched().filter((x) => servers().some((s) => s.target === x)));
  await run(refresh);
  checkUpdate();
  loadFeed();
  setInterval(() => { checkUpdate(); loadFeed(); }, 6 * 60 * 60 * 1000);
  // A crash last time: offer the report once (the backend marks it as seen).
  backend.invoke("take_crash").then((c) => { if (c) openFeedback($("btn-feedback"), true); }).catch(() => {});
  setInterval(quietRefresh, 20 * 1000);

  // Browser preview flags: ?scene=ok|blocked scans, &bench=1 speed test, &tools=1 ping+route,
  // &support=1 donation modal, &help=<status|dns|warp|scan|tools|saved> help sheet, &vpn=1 a detected VPN, &servers=1 sample list, &pending=1 new-adapter notice, &update=1 banner.
  if (Q.has("bench")) { runBench(); await new Promise((r) => setTimeout(r, 600)); }
  if (Q.has("support")) openModal();
  if (Q.has("peek")) openSheet("peek", $("btn-peek"));
  if (Q.has("news")) openNews();
  if (Q.has("fb")) openFeedback($("btn-feedback"), Q.has("crash"));
  if (Q.has("help")) document.querySelector(`.help-btn[data-help="${Q.get("help") || "dns"}"]`)?.click();
  if (Q.has("scene")) { $("target").value ||= "patch.contohserver.com"; scan(); }
  if (Q.has("tools")) setTimeout(() => { startPing(); setTimeout(traceRoute, 300); }, 1500);
})();
