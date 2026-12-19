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

// Appearance → Theme: 4 cards (colours in theme.css). The page itself follows the pick.
const THEMES = THEME_LIST; // src/themes/index.js
const themeBox = document.getElementById("themes");
themeBox.innerHTML = THEMES.map((t) =>
  `<button class="theme" data-theme="${t.id}" data-id="${t.id}"><span class="tp${t.snow ? " snowy" : ""}"><span><i></i><i></i></span><b></b></span>` +
  `<span class="theme-name">${t.label}${t.premium ? '<em class="theme-tag">Premium</em>' : ""}</span><span class="theme-mood">${t.mood}</span></button>`
).join("");
function showTheme() {
  const id = THEMES.some((t) => t.id === settings.theme) ? settings.theme : "graphite";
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
if (tauri && tauri.event) tauri.event.listen("settings", (e) => {
  settings = e.payload;
  showAll();
});

invoke("get_settings").then((s) => {
  // Browser preview (no Tauri): show the defaults.
  settings = s || structuredClone(DEFAULTS);
  // Keep only tools that still exist (an old settings file may name others).
  settings.notch_tools = (settings.notch_tools || []).filter((id) => TOOLS.some((t) => t.id === id));
  showAll();
});
// Same values as Settings::default() in settings.rs (used by the browser preview and Reset).
const DEFAULTS = {
    launch_at_startup: true, hide_in_fullscreen: true, auto_hide: true, hover_delay_ms: 150,
    show_music: true, claude_alerts: true, clipboard_history: true,
    notch_tools: DEFAULT_NOTCH_TOOLS, home_widgets: DEFAULT_HOME_WIDGETS, hidden_tabs: ["phone", "usage", "tools", "capture"],
    live_activities: true, lyrics: true, cover_search: false,
    show_wifi: true, show_bluetooth: true, show_recent: true, radio_controls: true,
    theme: new URLSearchParams(location.search).get("theme") || "graphite", snow: true,
    companion: "pip",
    tabs_configured: true,
    shortcuts: { home: "Ctrl+Alt+N", clip: "Ctrl+Alt+V", usage: "Ctrl+Alt+L", timer: "Ctrl+Alt+T",
      media: "Ctrl+Alt+M", tools: "Ctrl+Alt+C", playpause: "Ctrl+Alt+P", snip: "Ctrl+Alt+S" },
};
function showAll() {
  show();
  showPicks();
  showWidgetPicks();
  showTabs();
  showTheme();
  showCompanion();
  showHotkeys();
}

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
let failed = [];
function showHotkeys() {
  const map = settings.shortcuts || {};
  hkBox.innerHTML = HOTKEYS.map((h) => {
    const keys = map[h.id] || "";
    const box = recording === h.id ? '<span class="off">Press keys…</span>'
      : keys ? keys.split("+").map((k) => `<kbd>${k}</kbd>`).join("") : '<span class="off">Off</span>';
    const bad = keys && failed.includes(h.id);
    return `<div class="row static"><span><b>${h.label}</b><small class="${bad ? "bad" : ""}">${bad ? "In use by another app: pick other keys" : h.hint}</small></span>` +
      `<button class="keys${recording === h.id ? " rec" : ""}" data-hk="${h.id}">${box}</button></div>`;
  }).join("");
  if (searchBox.value) runSearch();
}
// Ask Rust which shortcuts could not be registered (another app owns them).
function refreshFailed() {
  invoke("hotkey_status").then((f) => { failed = f || []; showHotkeys(); });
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
  document.getElementById("version").textContent = `Notchy v${v}`;
  document.getElementById("about-version").textContent = `Version ${v}`;
});
document.getElementById("reset").addEventListener("click", () => {
  if (!confirm("Reset all settings to the defaults? Your theme and companion stay.")) return;
  settings = { ...structuredClone(DEFAULTS), theme: settings.theme, companion: settings.companion };
  showAll();
  save().then(refreshFailed);
});
refreshFailed();
