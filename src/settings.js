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
invoke("get_settings").then((s) => {
  // Browser preview (no Tauri): show the defaults.
  settings = s || {
    launch_at_startup: true, hide_in_fullscreen: true, auto_hide: true, hover_delay_ms: 150,
    show_music: true, claude_alerts: true, clipboard_history: true,
    notch_tools: DEFAULT_NOTCH_TOOLS,
  };
  // Keep only tools that still exist (an old settings file may name others).
  settings.notch_tools = (settings.notch_tools || []).filter((id) => TOOLS.some((t) => t.id === id));
  show();
  showPicks();
});
