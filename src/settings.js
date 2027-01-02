// Settings window: load settings from Rust, save on every change.
const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve(null));
const inputs = document.querySelectorAll("[data-key]");
let settings = {};

function show() {
  inputs.forEach((el) => {
    const v = settings[el.dataset.key];
    if (el.type === "checkbox") el.checked = !!v;
    else el.value = String(v);
  });
}

let savedTimer;
async function save() {
  inputs.forEach((el) => {
    const key = el.dataset.key;
    if (el.type === "checkbox") settings[key] = el.checked;
    else settings[key] = "number" in el.dataset ? Number(el.value) : el.value;
  });
  await invoke("set_settings", { settings });
  const saved = document.getElementById("saved");
  saved.textContent = "Saved";
  saved.classList.add("show");
  clearTimeout(savedTimer);
  savedTimer = setTimeout(() => {
    saved.classList.remove("show");
    saved.textContent = "Changes save instantly";
  }, 1400);
  showHotkeys();
}

inputs.forEach((el) => el.addEventListener("change", save));

// "Tools shown in the notch": click chips to pick exactly 4 (tools.js has
// the list). Saved as settings.notch_tools, an array of tool ids.
const picks = document.getElementById("tool-picks");
picks.innerHTML = TOOLS.map((t) =>
  `<button data-id="${t.id}" title="${t.title}"><svg viewBox="0 0 24 24">${t.icon}</svg>${t.label}</button>`
).join("");
function showPicks() {
  const chosen = settings.notch_tools || [];
  const full = chosen.length >= NOTCH_TOOL_COUNT;
  picks.querySelectorAll("button").forEach((b) => {
    const on = chosen.includes(b.dataset.id);
    b.classList.toggle("on", on);
    b.disabled = full && !on;
  });
  const count = document.getElementById("pick-count");
  count.textContent = `${chosen.length} of ${NOTCH_TOOL_COUNT}`;
  count.classList.toggle("full", full);
}
picks.addEventListener("click", (e) => {
  const id = e.target.closest("button")?.dataset.id;
  if (!id) return;
  const chosen = settings.notch_tools || [];
  settings.notch_tools = chosen.includes(id)
    ? chosen.filter((x) => x !== id)
    : [...chosen, id].slice(0, NOTCH_TOOL_COUNT);
  showPicks();
  // While fewer than 4 are picked the notch fills the gaps with defaults.
  save();
});
// Home tab widgets: click to add (in order) or remove; at most HOME_SLOTS slots.
const wPicks = document.getElementById("widget-picks");
wPicks.innerHTML = WIDGETS.map((w) =>
  `<button data-id="${w.id}" title="${w.title}"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${w.icon}</svg>${w.label}<i class="n"></i></button>`
).join("");
function showWidgetPicks() {
  const ids = fitWidgets(settings.home_widgets);
  const used = ids.reduce((n, id) => n + WIDGETS.find((w) => w.id === id).slots, 0);
  wPicks.querySelectorAll("button").forEach((b) => {
    const at = ids.indexOf(b.dataset.id);
    const w = WIDGETS.find((x) => x.id === b.dataset.id);
    b.classList.toggle("on", at >= 0);
    b.querySelector(".n").textContent = at >= 0 ? at + 1 : "";
    b.disabled = at < 0 && used + w.slots > HOME_SLOTS;
  });
  const count = document.getElementById("widget-count");
  count.textContent = `${used} of ${HOME_SLOTS} slots`;
  count.classList.toggle("full", used >= HOME_SLOTS);
}
wPicks.addEventListener("click", (e) => {
  const id = e.target.closest("button")?.dataset.id;
  if (!id) return;
  const ids = fitWidgets(settings.home_widgets);
  settings.home_widgets = ids.includes(id) ? ids.filter((x) => x !== id) : fitWidgets([...ids, id]);
  showWidgetPicks();
  save();
});

// Appearance → Theme: one card per theme (src/themes/index.js). The page itself follows the pick.
const themeBox = document.getElementById("themes");
themeBox.innerHTML = THEME_LIST.map((t) =>
  `<button class="theme" data-theme="${t.id}" data-id="${t.id}"><span class="tp${t.snow ? " snowy" : ""}"><span><i></i><i></i></span><b></b></span>` +
  `<span class="theme-name">${t.label}</span><span class="theme-mood">${t.mood}</span></button>`
).join("");
function showTheme() {
  const id = themeId(settings.theme);
  document.documentElement.dataset.theme = id;
  themeBox.querySelectorAll(".theme").forEach((b) => b.classList.toggle("on", b.dataset.id === id));
}
themeBox.addEventListener("click", (e) => {
  const id = e.target.closest(".theme")?.dataset.id;
  if (!id || id === settings.theme) return;
  settings.theme = id;
  showTheme();
  save();
});

// Appearance → Companion: a row of 13 tiles (companions.js). Picked tile = dark rounded
// background; hover = a little bob (companion-motion.css). Saved as settings.companion.
const companionBox = document.getElementById("companions");
companionBox.innerHTML = COMPANIONS.map((c) =>
  `<button class="companion-wrap" role="radio" data-id="${c.id}" title="${c.name} · ${c.kind}" aria-label="${c.name}">${c.svg}</button>`
).join("");
function showCompanion() {
  const id = companionId(settings.companion);
  companionBox.querySelectorAll("button").forEach((b) => {
    b.classList.toggle("on", b.dataset.id === id);
    b.setAttribute("aria-checked", b.dataset.id === id);
  });
}
companionBox.addEventListener("click", (e) => {
  const id = e.target.closest("button")?.dataset.id;
  if (!id || id === settings.companion) return;
  settings.companion = id;
  showCompanion();
  save();
});

// Tabs: a switch per tab; off = listed in hidden_tabs.
const tabBox = document.getElementById("tab-toggles");
tabBox.innerHTML = OPTIONAL_TABS.map((t) =>
  `<label class="row"><span><b>${t.label}</b></span><input type="checkbox" data-tab="${t.id}" /></label>`
).join("");
function showTabs() {
  tabBox.querySelectorAll("input").forEach((el) => {
    el.checked = !(settings.hidden_tabs || []).includes(el.dataset.tab);
  });
}
tabBox.addEventListener("change", () => {
  settings.hidden_tabs = [...tabBox.querySelectorAll("input")].filter((el) => !el.checked).map((el) => el.dataset.tab);
  save();
});

// The notch's "Customise Home" also saves settings: keep this page in step.
if (tauri?.event) tauri.event.listen("settings", (e) => {
  settings = e.payload;
  showAll();
});

invoke("get_settings").then((s) => {
  // Browser preview (no Tauri): show the defaults.
  settings = s || defaults();
  // Keep only tools that still exist (an old settings file may name others).
  settings.notch_tools = (settings.notch_tools || []).filter((id) => TOOLS.some((t) => t.id === id));
  showAll();
});
// A fresh copy of the defaults (widgets.js). ?theme=... previews a theme in the browser.
const defaults = () => structuredClone({ ...DEFAULT_SETTINGS,
  theme: new URLSearchParams(location.search).get("theme") || "sorbet" });
function showAll() {
  show();
  showPicks();
  showWidgetPicks();
  showTabs();
  showTheme();
  showCompanion();
  showHotkeys();
}

// ---------- Agents: "AI agents" switches (agent_setup.rs) ----------
const esc = (t) => String(t).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
// Codex "Approve in Codex" flow (codex_setup.rs). Kept outside the rows so a re-render on
// window focus doesn't lose it: null | {ask: {version, size_mb}} | {busy: "text"} | {opened: true} | {err: "text"}.
let codexFlow = null;
let lastHookRows = null;
function codexExtra(r) {
  if (r.id !== "codex" || !r.present) return "";
  const tip = `<small class="tip">Tip: turn off “Approve for me” in Codex to get Allow/Deny here.</small>`;
  // "Full" level line (hooks approved in Codex). Not a warning: Basic already works.
  const full = r.full ? `<small class="${r.fix ? "" : "ok"}">${esc(r.full)}</small>` : "";
  if (!r.on || !r.fix) return full + tip;
  const f = codexFlow || {};
  let body;
  if (f.ask?.page) body = `<small>Codex's own terminal app shows the approve screen, and it isn't on this PC.</small>
      <span class="btns"><button type="button" class="ghost main" data-codex="download">Get Codex</button><button type="button" class="ghost" data-codex="cancel">Not now</button></span>`;
  else if (f.ask) body = `<small>Codex's own terminal app shows the approve screen. Download it from OpenAI on GitHub (${esc(f.ask.version)}, about ${f.ask.size_mb} MB)?</small>
      <span class="btns"><button type="button" class="ghost main" data-codex="download">Download</button><button type="button" class="ghost" data-codex="cancel">Not now</button></span>`;
  else if (f.busy) body = `<span class="btns"><button type="button" class="ghost main" disabled>${esc(f.busy)}</button></span>`;
  else body = `${f.opened ? `<small class="ok">Codex is open: pick “Trust all and continue”, then come back here.</small>` : ""}${f.err ? `<small class="warn">${esc(f.err)}</small>` : ""}
      <span class="btns"><button type="button" class="ghost main" data-codex="open">Approve in Codex</button></span>`;
  return full + body + tip;
}
function showHooks(rows) {
  // Browser preview: all three found, all on, Codex not trusted yet.
  rows = rows || lastHookRows || [["claude", "Claude Code"], ["codex", "Codex"], ["antigravity", "Antigravity"]].map(([id, name]) => ({ id, name, present: true, on: true,
    note: id === "codex" ? "Basic: live status ✓ (no terminal needed)" : null, warn: false, fix: id === "codex",
    full: id === "codex" ? "Full: Allow/Deny + every step: needs a one-time approval in Codex (0 of 7 done)" : null }));
  lastHookRows = rows;
  if (rows.some((r) => r.id === "codex" && !r.fix)) codexFlow = null; // trusted now (or off): flow done
  document.getElementById("hook-rows").innerHTML = rows.map((r) => `<label class="row"><span><b>${r.name}</b>
      <small>${!r.present ? "Not found on this PC" : !r.on ? "Off: Pipnotch is not in its files" : r.id === "codex" ? "Live in the Agents tab" : "Live in the Agents tab, approvals in the notch"}</small>${r.note
        ? `<small class="${r.warn ? "warn" : "ok"}">${esc(r.note)}</small>` : ""}${codexExtra(r)}</span>
      <input type="checkbox" data-hook="${r.id}"${r.on ? " checked" : ""} /></label>`).join("");
}
// Buttons sit inside the row's <label>: preventDefault so a click never flips the switch.
document.getElementById("hook-rows").addEventListener("click", async (e) => {
  const b = e.target.closest("[data-codex]");
  if (!b) return;
  e.preventDefault();
  const act = b.dataset.codex;
  if (act === "cancel") { codexFlow = null; return showHooks(); }
  codexFlow = { busy: act === "download" ? "Downloading… (a minute or two)" : "Opening Codex…" };
  showHooks();
  try {
    const r = await invoke(act === "download" ? "codex_cli_download" : "codex_trust_open");
    codexFlow = !r ? { opened: true } : r.opened ? { opened: true } : { ask: r.download };
  } catch (err) {
    codexFlow = { err: String(err) };
  }
  showHooks();
});
document.getElementById("hook-rows").addEventListener("change", async (e) => {
  const box = e.target.closest("[data-hook]");
  if (!box) return;
  box.disabled = true;
  try {
    showHooks(await invoke("agent_hooks_set", { id: box.dataset.hook, on: box.checked }));
    invoke("mcp_status").then(showMcp); // switching Claude off also removes its MCP entry
  } catch (err) {
    box.checked = !box.checked;
    box.disabled = false;
    box.title = String(err);
  }
});
invoke("agent_hooks_status").then(showHooks);
// Codex's hook approval happens in Codex's own window: coming back here re-reads it.
window.addEventListener("focus", () => invoke("agent_hooks_status").then(showHooks));

// ---------- Agents: add Pipnotch's MCP tools to Claude Code / Codex (mcp.rs) ----------
// "chat" = the Claude desktop chat app (no hooks there: only these tools, via notchy.exe --mcp-stdio).
// Codex isn't here: its switch above adds the MCP entry itself (its "Basic" level).
const MCP_AGENTS = [["claude", "Claude Code"], ["chat", "Claude chat app"]];
function showMcp(st) {
  // Browser preview: pretend both are installed, Claude added.
  st = st || { claude: true, codex: false, chat: false, paste: "When you need my input or a decision, ask me with the notchy ask_user tool (it pops up on my screen). Between steps, call notchy read_messages to see if I sent you guidance." };
  document.getElementById("mcp-paste").textContent = st.paste;
  document.getElementById("mcp-rows").innerHTML = MCP_AGENTS.map(([id, name]) => {
    const on = st[id];
    const sub = on == null ? "Not found on this PC"
      : id === "chat" ? (on ? "Added. Quit and reopen the Claude app (tray icon → Quit)." : "Lets chats ask you in the notch and add to-dos")
      : on ? "Added. New sessions can ask you in the notch." : "Not added yet";
    const btn = on == null ? "" : `<button class="ghost" data-mcp="${id}" data-on="${on ? 0 : 1}">${on ? "Remove" : "Add Pipnotch"}</button>`;
    return `<div class="row static"><span><b>${name}</b><small>${sub}</small></span>${btn}</div>`;
  }).join("");
}
document.getElementById("mcp-rows").addEventListener("click", async (e) => {
  const b = e.target.closest("[data-mcp]");
  if (!b) return;
  b.disabled = true;
  b.textContent = "…";
  try {
    showMcp(await invoke("mcp_set", { who: b.dataset.mcp, on: b.dataset.on === "1" }));
  } catch (err) {
    b.disabled = false;
    b.textContent = "Try again";
    b.closest(".row").querySelector("small").textContent = String(err); // say why, in the row itself
  }
});
document.getElementById("mcp-copy").addEventListener("click", (e) => {
  navigator.clipboard?.writeText(document.getElementById("mcp-paste").textContent);
  e.target.textContent = "Copied";
  setTimeout(() => (e.target.textContent = "Copy"), 1400);
});
invoke("mcp_status").then(showMcp);

// ---------- Sidebar pages ----------
const nav = document.getElementById("nav");
function openPage(id) {
  nav.querySelectorAll("button").forEach((b) => b.classList.toggle("on", b.dataset.page === id));
  document.querySelectorAll(".page").forEach((p) => p.classList.toggle("on", p.dataset.page === id));
  document.getElementById("main").scrollTop = 0;
}
nav.addEventListener("click", (e) => {
  const id = e.target.closest("button")?.dataset.page;
  if (!id) return;
  searchBox.value = "";
  runSearch();
  openPage(id);
});

// ---------- Search: show every matching row from all pages ----------
const searchBox = document.getElementById("search");
function runSearch() {
  const q = searchBox.value.trim().toLowerCase();
  document.body.classList.toggle("searching", !!q);
  let any = false;
  document.querySelectorAll(".page").forEach((page) => {
    let hits = 0;
    page.querySelectorAll(".row").forEach((row) => {
      const hit = !q || row.textContent.toLowerCase().includes(q);
      row.hidden = !hit;
      if (hit) hits++;
    });
    // Group titles/notes/grids hide when nothing under them matches.
    page.querySelectorAll("h3, .note, .tool-picks, .themes, .companion-picker").forEach((el) => { el.hidden = !!q; });
    page.classList.toggle("hit", !!q && hits > 0);
    if (hits) any = true;
  });
  document.body.classList.toggle("none", !!q && !any);
}
searchBox.addEventListener("input", runSearch);

// ---------- Keyboard shortcuts (hotkeys.rs registers them) ----------
const HOTKEYS = [
  { id: "home", label: "Open Home", hint: "Widgets, Wi-Fi, recent apps" },
  { id: "clip", label: "Open Clipboard", hint: "Clipboard history and file shelf" },
  { id: "usage", label: "Open AI limits", hint: "Claude and Codex usage" },
  { id: "timer", label: "Open Timer & tasks", hint: "Timer, stopwatch and to-do list" },
  { id: "media", label: "Open Music", hint: "Now playing and lyrics" },
  { id: "tools", label: "Open Convert", hint: "PDF and picture tools" },
  { id: "playpause", label: "Play / pause", hint: "Whatever is playing" },
  { id: "snip", label: "Snip the screen", hint: "Windows' snipping overlay" },
];
const hkBox = document.getElementById("hotkeys");
let recording = null; // action id while waiting for keys
let failed = {}; // action → why it wasn't registered: "busy" or "letter" (hotkeys.rs)
const HK_WHY = {
  busy: "In use by another app: pick other keys",
  letter: "Types a letter on your keyboard (AltGr): pick other keys",
};
function showHotkeys() {
  const map = settings.shortcuts || {};
  hkBox.innerHTML = HOTKEYS.map((h) => {
    const keys = map[h.id] || "";
    const box = recording === h.id ? '<span class="off">Press keys…</span>'
      : keys ? keys.split("+").map((k) => `<kbd>${k}</kbd>`).join("") : '<span class="off">Off</span>';
    const bad = keys && failed[h.id];
    return `<div class="row static"><span><b>${h.label}</b><small class="${bad ? "bad" : ""}">${bad ? HK_WHY[bad] || HK_WHY.busy : h.hint}</small></span>` +
      `<button class="keys${recording === h.id ? " rec" : ""}" data-hk="${h.id}">${box}</button></div>`;
  }).join("");
  if (searchBox.value) runSearch();
}
// Ask Rust which shortcuts could not be registered (another app owns them, or AltGr types with them).
function refreshFailed() {
  invoke("hotkey_status").then((f) => { failed = f || {}; showHotkeys(); });
}
hkBox.addEventListener("click", (e) => {
  const id = e.target.closest("[data-hk]")?.dataset.hk;
  if (!id) return;
  recording = recording === id ? null : id;
  showHotkeys();
});
// Turn a key press into the plugin's format, e.g. "Ctrl+Alt+V". Needs Ctrl, Alt or Win.
function comboOf(e) {
  const c = e.code;
  const key = /^Key[A-Z]$/.test(c) ? c.slice(3) : /^Digit\d$/.test(c) ? c.slice(5)
    : /^F([1-9]|1[0-2])$/.test(c) ? c : c === "Space" ? "Space" : null;
  if (!key || !(e.ctrlKey || e.altKey || e.metaKey)) return null;
  return [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super", key].filter(Boolean).join("+");
}
document.addEventListener("keydown", (e) => {
  if (!recording) return;
  e.preventDefault();
  if (e.key === "Escape") { recording = null; showHotkeys(); return; }
  const map = { ...(settings.shortcuts || {}) };
  if (e.key === "Backspace" || e.key === "Delete") {
    map[recording] = "";
  } else {
    const combo = comboOf(e);
    if (!combo) return; // just a modifier so far, or a key we don't support: keep waiting
    // One combo = one action: take it away from any other action first.
    for (const k in map) if (map[k] === combo) map[k] = "";
    map[recording] = combo;
  }
  settings.shortcuts = map;
  recording = null;
  save().then(refreshFailed);
});

// ---------- Footer: version + Reset ----------
if (tauri?.app?.getVersion) tauri.app.getVersion().then((v) => {
  document.getElementById("version").textContent = `Pipnotch v${v}`;
  document.getElementById("about-version").textContent = `Version ${v}`;
});
document.getElementById("reset").addEventListener("click", () => {
  if (!confirm("Reset all settings to the defaults? Your theme and companion stay.")) return;
  // Also keep what you allowed for your AI agents: a reset must never say yes for you.
  const { theme, companion, agents_asked, agent_hooks_off, limits_ok } = settings;
  settings = { ...defaults(), theme, companion, agents_asked, agent_hooks_off, limits_ok };
  showAll();
  save().then(refreshFailed);
});
refreshFailed();
