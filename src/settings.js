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
invoke("get_settings").then((s) => {
  // Browser preview (no Tauri): show the defaults.
  settings = s || {
    launch_at_startup: true, hide_in_fullscreen: true, auto_hide: true, hover_delay_ms: 150,
    show_music: true, claude_alerts: true, clipboard_history: true,
  };
  show();
});
