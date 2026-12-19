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
  saved.classList.add("show");
  clearTimeout(savedTimer);
  savedTimer = setTimeout(() => saved.classList.remove("show"), 1200);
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
const THEMES = [
  { id: "graphite", name: "Graphite", mood: "Silver on black" },
  { id: "ember", name: "Ember", mood: "Cherry to amber" },
  { id: "frost", name: "Frost", mood: "Ice blue, winter", snow: true },
  { id: "champagne", name: "Champagne", mood: "Gold and cream" },
];
const themeBox = document.getElementById("themes");
themeBox.innerHTML = THEMES.map((t) =>
  `<button class="theme" data-theme="${t.id}" data-id="${t.id}"><span class="tp${t.snow ? " snowy" : ""}"><span><i></i><i></i></span><b></b></span>` +
  `<span class="theme-name">${t.name}</span><span class="theme-mood">${t.mood}</span></button>`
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
  show();
  showPicks();
  showWidgetPicks();
  showTabs();
  showTheme();
});

invoke("get_settings").then((s) => {
  // Browser preview (no Tauri): show the defaults.
  settings = s || {
    launch_at_startup: true, hide_in_fullscreen: true, auto_hide: true, hover_delay_ms: 150,
    show_music: true, claude_alerts: true, clipboard_history: true,
    notch_tools: DEFAULT_NOTCH_TOOLS, home_widgets: DEFAULT_HOME_WIDGETS, hidden_tabs: ["phone", "usage", "tools", "capture"],
    live_activities: true, lyrics: true, cover_search: false,
    show_wifi: true, show_bluetooth: true, show_recent: true, radio_controls: true,
    theme: new URLSearchParams(location.search).get("theme") || "graphite", snow: true,
  };
  // Keep only tools that still exist (an old settings file may name others).
  settings.notch_tools = (settings.notch_tools || []).filter((id) => TOOLS.some((t) => t.id === id));
  show();
  showPicks();
  showWidgetPicks();
  showTabs();
  showTheme();
});
