// ---------- Home tab: your own little dashboard ----------
// Loaded AFTER main.js (uses its state, render, invoke, clocks, tasks...).
// The widgets come from src/widgets.js. Which ones show (and their order) is
// state.settings.home_widgets, picked with right-click → "Customise Home" or in
// the settings window. Up to HOME_SLOTS slots in one row (Music takes 2).
//
// Cheap on purpose: the row is only rebuilt when the chosen widgets change; the
// live bits (clock, progress, CPU) are refreshed by a 1 s ticker that runs ONLY
// while the Home tab is open.

const home = {
  editing: false, // "Customise Home" picker is open
  built: "", // widget ids the row was last built for
  stats: null, // last sys_stats() answer from Rust
  ticker: null, // 1 s refresh while the Home tab shows
  kick: null, // first refresh, after the open animation
  statsAt: 0,
  drawnTasks: null, // the tasks the Tasks widget last drew
};

const homeRow = $(".hm-row");
const homeEdit = $(".hm-edit");

function homeIds() {
  return fitWidgets(state.settings.home_widgets || DEFAULT_HOME_WIDGETS);
}

// ---------- Building the row ----------
function widgetHtml(id) {
  switch (id) {
    case "music":
      return `<div class="w w-music" data-w="music">
        <img class="wm-art" alt="" />
        <div class="wm-meta">
          <div class="wm-title">Nothing playing</div>
          <div class="wm-artist">Play something to see it here</div>
          <div class="wm-lyric"></div>
          <div class="wm-bar song-track" aria-hidden="true"></div>
          <div class="wm-ctrl">
            <button data-hm-media="previous" title="Previous"><svg viewBox="0 0 24 24"><path d="M6 5h2v14H6zM20 5v14L9 12z"/></svg></button>
            <button data-hm-media="toggle" class="wm-play" title="Play / pause"><svg class="i-play" viewBox="0 0 24 24"><path d="M7 4v16l13-8z"/></svg><svg class="i-pause" viewBox="0 0 24 24"><path d="M6 4h4v16H6zM14 4h4v16h-4z"/></svg></button>
            <button data-hm-media="next" title="Next"><svg viewBox="0 0 24 24"><path d="M16 5h2v14h-2zM4 5v14l11-7z"/></svg></button>
          </div>
        </div>
      </div>`;
    case "stats":
      return `<div class="w w-stats" data-w="stats">
        <div class="w-head">System</div>
        <div class="ws-line"><span>CPU</span><b class="ws-cpu">–</b></div>
        <div class="ws-bar"><i class="ws-cpu-bar"></i></div>
        <div class="ws-line"><span>RAM</span><b class="ws-ram">–</b></div>
        <div class="ws-bar"><i class="ws-ram-bar"></i></div>
        <div class="ws-net"><span>↓ <b class="ws-down">–</b></span><span>↑ <b class="ws-up">–</b></span></div>
      </div>`;
    case "battery":
      return `<div class="w w-battery" data-w="battery">
        <div class="w-head">Battery</div>
        <div class="wb-cell"><i class="wb-level"></i><svg class="wb-bolt" viewBox="0 0 24 24"><path d="M13 2 4 14h7l-1 8 9-12h-7z"/></svg></div>
        <div class="wb-pct">–</div>
        <div class="wb-state">Checking…</div>
      </div>`;
    case "notes":
      return `<div class="w w-notes" data-w="notes">
        <div class="w-head">Notepad</div>
        <textarea class="wn-text" maxlength="2000" placeholder="Type a note…" spellcheck="false"></textarea>
        <div class="wn-foot">0 words</div>
      </div>`;
    case "tasks":
      return `<div class="w w-tasks" data-w="tasks">
        <div class="w-head">Today's tasks <span class="wt-count"></span></div>
        <div class="wt-list"></div>
      </div>`;
    case "focus":
      return `<div class="w w-focus" data-w="focus">
        <div class="w-head">Focus</div>
        <div class="wf-time">25:00</div>
        <div class="wf-state">Ready</div>
        <div class="wf-btns">
          <button class="wf-go">Start</button>
          <button class="wf-reset" title="Reset"><svg viewBox="0 0 24 24"><path d="M12 4a8 8 0 1 1-8 8h2a6 6 0 1 0 6-6v3L7.5 5 12 1z"/></svg></button>
        </div>
      </div>`;
    case "calendar":
      return `<div class="w w-calendar" data-w="calendar">
        <div class="w-head wc-month"></div>
        <div class="wc-grid"></div>
      </div>`;
    case "clock":
      return `<div class="w w-clock" data-w="clock">
        <div class="w-head wk-day"></div>
        <div class="wk-time"></div>
        <div class="wk-date"></div>
      </div>`;
  }
  return "";
}

function buildHome() {
  const ids = homeIds();
  const key = ids.join();
  if (key === home.built) return;
  home.built = key;
  if (!ids.length) {
    homeRow.innerHTML = `<div class="hm-empty">Nothing here yet.<br><button class="hm-custom">Customise Home</button></div>`;
    return;
  }
  homeRow.innerHTML = ids.map(widgetHtml).join("");
  // Widgets are as wide as their slots (Music = 2 small widgets).
  homeRow.querySelectorAll(".w").forEach((el) => {
    const w = WIDGETS.find((x) => x.id === el.dataset.w);
    el.style.flex = String(w.slots);
  });
  const note = homeRow.querySelector(".wn-text");
  if (note) {
    note.value = loadNote();
    countWords(note);
  }
  home.drawnTasks = null;
  // The first lyric can arrive before home.js builds the music card.
  setWidgetLyric($(".ly-now .ln:not(.out)")?.textContent || "");
  fillHome();
}

// ---------- Filling in the live parts ----------
function fillHome() {
  if (!home.built) return;
  const q = (sel) => homeRow.querySelector(sel);
  const now = new Date();

  // Music
  if (q(".w-music")) {
    const m = music();
    const art = artFor(m);
    const img = q(".wm-art");
    if (img.getAttribute("src") !== art) img.src = art;
    q(".w-music").classList.toggle("empty", !m);
    if (m) {
      q(".wm-title").textContent = m.title || "Unknown";
      q(".wm-artist").textContent = m.artist || prettyApp(m.app);
    } else {
      q(".wm-title").textContent = "Nothing playing";
      q(".wm-artist").textContent = "Play something to see it here";
    }
  }

  // System + battery
  const s = home.stats;
  if (q(".w-stats") && s) {
    q(".ws-cpu").textContent = `${Math.round(s.cpu)}%`;
    q(".ws-cpu-bar").style.width = `${s.cpu}%`;
    const gb = (b) => (b / 1073741824).toFixed(1);
    q(".ws-ram").textContent = `${gb(s.ram_used)}/${gb(s.ram_total)} GB`;
    q(".ws-ram-bar").style.width = `${s.ram_total ? (s.ram_used / s.ram_total) * 100 : 0}%`;
    q(".ws-down").textContent = speed(s.down);
    q(".ws-up").textContent = speed(s.up);
    q(".ws-cpu-bar").classList.toggle("hot", s.cpu >= 85);
  }
  if (q(".w-battery") && s) {
    const b = s.battery;
    const card = q(".w-battery");
    card.classList.toggle("none", !b);
    card.classList.toggle("charging", !!b?.charging);
    card.classList.toggle("plugged", !!b?.plugged); // bolt while plugged in, even at 100%
    card.classList.toggle("low", !!b && b.percent <= 20 && !b.plugged);
    if (b) {
      q(".wb-pct").textContent = `${b.percent}%`;
      q(".wb-level").style.width = `${b.percent}%`;
      q(".wb-state").textContent = b.charging ? "Charging" : b.plugged ? "Plugged in" : "On battery";
    } else {
      q(".wb-pct").textContent = "AC";
      q(".wb-level").style.width = "100%";
      q(".wb-state").textContent = "No battery · on power";
    }
  }

  // Tasks (same list as the Timer tab; first 4 open ones)
  if (q(".w-tasks")) {
    const open = tasks.filter((t) => !t.done);
    const key = JSON.stringify(open.slice(0, 4));
    if (key !== home.drawnTasks) {
      home.drawnTasks = key;
      q(".wt-count").textContent = open.length ? String(open.length) : "";
      q(".wt-list").innerHTML = open.length
        ? open.slice(0, 4).map((t) => `<div class="wt-item" data-id="${t.id}"><button class="task-check" title="Done"><svg viewBox="0 0 12 12"><path d="M2 6.5l2.5 2.5L10 3"/></svg></button><span>${escapeHtml(t.text)}</span></div>`).join("")
        : `<div class="wt-empty">You're all caught up.<br><small>Add tasks in the Timer tab</small></div>`;
    }
  }

  // Focus (uses the Timer tab's countdown, so the small pill shows it too)
  if (q(".w-focus")) {
    const t = clocks.timer;
    q(".wf-time").textContent = clockText(timerLeft(), true);
    q(".wf-go").textContent = t.running ? "Pause" : t.leftMs < t.setMs ? "Resume" : "Start";
    q(".wf-state").textContent = t.running ? "Focusing" : t.leftMs < t.setMs ? "Paused" : "Ready";
    q(".w-focus").classList.toggle("running", t.running);
  }

  // Calendar (redrawn once a day)
  if (q(".w-calendar")) {
    const day = now.toDateString();
    if (q(".wc-grid").dataset.day !== day) {
      q(".wc-grid").dataset.day = day;
      q(".wc-month").textContent = now.toLocaleDateString([], { month: "long", year: "numeric" });
      const first = new Date(now.getFullYear(), now.getMonth(), 1);
      const days = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();
      const lead = (first.getDay() + 6) % 7; // weeks start on Monday
      let html = ["M", "T", "W", "T", "F", "S", "S"].map((d) => `<b>${d}</b>`).join("");
      html += "<i></i>".repeat(lead);
      for (let d = 1; d <= days; d++) html += `<span${d === now.getDate() ? ' class="today"' : ""}>${d}</span>`;
      q(".wc-grid").innerHTML = html;
    }
  }

  // Clock
  if (q(".w-clock")) {
    // "04:51" big + "PM" small (so 12-hour times fit on one line).
    const parts = new Intl.DateTimeFormat([], { hour: "2-digit", minute: "2-digit" }).formatToParts(now);
    const hm = parts.filter((p) => p.type !== "dayPeriod").map((p) => p.value).join("").trim();
    const ap = parts.find((p) => p.type === "dayPeriod")?.value || "";
    q(".wk-time").innerHTML = `${escapeHtml(hm)}<small>${escapeHtml(ap)}</small>`;
    q(".wk-day").textContent = now.toLocaleDateString([], { weekday: "long" });
    q(".wk-date").textContent = now.toLocaleDateString([], { day: "numeric", month: "long" });
  }
}

function speed(bps) {
  if (bps < 1024) return `${bps} B/s`;
  if (bps < 1048576) return `${(bps / 1024).toFixed(bps < 10240 ? 1 : 0)} KB/s`;
  return `${(bps / 1048576).toFixed(1)} MB/s`;
}

// Ask Rust for CPU/RAM/network/battery, only when a widget shows it.
function pollStats(force) {
  const ids = homeIds();
  if (!force && !ids.includes("stats") && !ids.includes("battery")) return;
  if (!tauri) {
    // Browser preview: made-up numbers that wiggle a little.
    home.stats = { cpu: 14 + Math.random() * 10, ram_used: 14.3 * 1073741824, ram_total: 24 * 1073741824,
      down: 3400 + Math.random() * 900, up: 2900, battery: { percent: 82, charging: /charg/.test(location.search), plugged: true } };
    state.battery = home.stats.battery;
    fillHome();
    return;
  }
  invoke("sys_stats").then((s) => { home.stats = s; state.battery = s?.battery || null; fillHome(); }).catch(() => {});
}

// Each source refreshes independently so a slow Bluetooth query can't
// hold up Wi-Fi or the app switcher.
let shortcutsAt = 0;
const checking = new Set();
async function refreshApps() {
  const apps = tauri ? await invoke("recent_apps") : demo
    ? ["Code", "Spotify", "Chrome", "Explorer"].map((name, pid) => ({ name, pid })) : [];
  const list = $(".app-list");
  const key = JSON.stringify(apps);
  if (list.dataset.key === key) return;
  const caption = $(".recent span");
  caption.textContent = "Recent apps";
  list.dataset.key = key;
  list.textContent = apps.length ? "" : "No open apps";
  for (const { name, pid, icon } of apps) {
    const button = document.createElement("button");
    button.title = name;
    button.onmouseenter = button.onfocus = () => { caption.textContent = name; };
    button.onmouseleave = button.onblur = () => { caption.textContent = "Recent apps"; };
    button.setAttribute("aria-label", "Switch to " + name);
    button.textContent = name.slice(0, 2);
    if (icon) {
      const img = new Image();
      img.alt = "";
      img.onload = () => button.replaceChildren(img);
      img.src = icon;
    }
    button.style.setProperty("--hue", [...name].reduce((n, c) => n + c.codePointAt(0), 0) % 360);
    button.addEventListener("click", async () => {
      try {
        if (!tauri) return actionNote(name);
        await invoke("switch_app", { pid });
      } catch {
        actionNote("Can’t switch to " + name);
        refreshShortcut("apps");
      }
    });
    list.append(button);
  }
}

const radioDemo = { wifi: true, bluetooth: true };
const switching = new Set();
const radioVersion = { wifi: 0, bluetooth: 0 };

function paintRadio(kind, data) {
  const button = document.querySelector(`[data-radio="${kind}"]`);
  const toggle = document.querySelector(`[data-switch="${kind}"]`);
  const name = kind === "wifi" ? "Wi-Fi" : "Bluetooth";
  const label = data?.label || "Unavailable";
  button.querySelector("small").textContent = label;
  button.classList.toggle("connected", data?.enabled === true);
  button.title = label + " · Open " + name + " settings";
  toggle.disabled = typeof data?.enabled !== "boolean";
  toggle.setAttribute("aria-checked", String(data?.enabled === true));
  toggle.title = toggle.disabled ? "Use Windows Settings" : "Turn " + name + (data.enabled ? " off" : " on");
}

async function refreshRadio(kind) {
  const version = ++radioVersion[kind];
  const enabled = radioDemo[kind];
  const data = tauri ? await invoke("connection", { kind }).catch(() => null) :
    demo && { enabled, label: enabled ? (kind === "wifi" ? "Studio 5G" : "Headphones") : "Off" };
  if (version === radioVersion[kind]) paintRadio(kind, data);
}

document.querySelectorAll("[data-switch]").forEach(toggle => {
  toggle.addEventListener("click", async () => {
    const kind = toggle.dataset.switch;
    if (switching.has(kind) || state.settings.radio_controls === false) return;
    const enabled = toggle.getAttribute("aria-checked") !== "true";
    switching.add(kind);
    radioVersion[kind]++;
    toggle.disabled = true;
    toggle.setAttribute("aria-busy", "true");
    try {
      if (tauri) await invoke("set_radio", { kind, enabled });
      else radioDemo[kind] = enabled;
    } catch {
      actionNote("Couldn’t change " + (kind === "wifi" ? "Wi-Fi" : "Bluetooth") + " · Open Settings via its name");
    } finally {
      await refreshRadio(kind);
      switching.delete(kind);
      toggle.removeAttribute("aria-busy");
    }
  });
});

async function refreshShortcut(kind) {
  if (checking.has(kind) || switching.has(kind)) return;
  checking.add(kind);
  try {
    if (kind === "apps") await refreshApps();
    else await refreshRadio(kind);
  } catch {
    if (kind === "apps") {
      $(".app-list").removeAttribute("data-key");
      $(".app-list").textContent = "Unavailable";
    } else paintRadio(kind, null);
  } finally {
    checking.delete(kind);
  }
}
function refreshShortcuts() {
  shortcutsAt = Date.now();
  for (const cell of document.querySelectorAll("[data-shortcut]:not([hidden])")) {
    const id = cell.dataset.shortcut;
    refreshShortcut(id === "recent" ? "apps" : id);
  }
}
document.querySelectorAll("[data-radio]").forEach((button) => {
  button.addEventListener("click", () => {
    if (!tauri) return actionNote("Settings open on Windows");
    invoke("connection_settings", { kind: button.dataset.radio })
      .catch(() => actionNote("Couldn’t open Windows Settings"));
  });
});

// Called from render() in main.js on every state change.
function renderHome(m) {
  const showing = m === "home";
  buildHome();
  notch.classList.toggle("hm-editing", showing && home.editing);
  if (!showing) {
    home.editing = false;
    clearInterval(home.ticker);
    clearTimeout(home.kick);
    home.ticker = null;
    return;
  }
  let changed = false;
  for (const cell of document.querySelectorAll("[data-shortcut]")) {
    const hidden = state.settings["show_" + cell.dataset.shortcut] === false;
    if (cell.hidden !== hidden) changed = true;
    cell.hidden = hidden;
  }
  $(".shortcuts").classList.toggle("links-only", state.settings.radio_controls === false);
  if (changed && home.ticker) refreshShortcuts();
  if (home.editing) renderPicker();
  fillHome();
  if (!home.ticker) {
    // Smooth open: wait until the grow animation is done before asking Rust for
    // stats / Wi-Fi / Bluetooth / recent apps. Their answers redraw parts of Home, and
    // doing that mid-animation could make the opening stutter. Last values show meanwhile.
    home.kick = setTimeout(() => {
      if (!home.ticker) return;
      home.statsAt = Date.now();
      pollStats();
      refreshShortcuts();
    }, 350);
    home.ticker = setInterval(() => {
      fillHome();
      if (Date.now() - shortcutsAt >= 5000 && !home.editing) refreshShortcuts();
      // Stats every ~1.5 s is plenty (each call costs a little CPU itself).
      if (Date.now() - home.statsAt > 1400) { home.statsAt = Date.now(); pollStats(); }
    }, 1000);
  }
}

// ---------- Clicks inside widgets ----------
homeRow.addEventListener("click", (e) => {
  const media = e.target.closest("[data-hm-media]");
  if (media) {
    controlMedia(media.dataset.hmMedia);
    return;
  }
  if (e.target.closest(".hm-custom")) { openCustomise(); return; }
  if (e.target.closest(".wf-go")) {
    clocks.kind = "timer";
    const t = clocks.timer;
    // A fresh start is a 25-minute focus session.
    if (!t.running && t.leftMs >= t.setMs) t.setMs = t.leftMs = 25 * 60000;
    startPause();
    return;
  }
  if (e.target.closest(".wf-reset")) {
    clocks.kind = "timer";
    clocks.timer.running = false;
    clocks.timer.setMs = clocks.timer.leftMs = 25 * 60000;
    render();
    return;
  }
  const done = e.target.closest(".wt-item .task-check");
  if (done) {
    const id = Number(done.closest(".wt-item").dataset.id);
    const row = done.closest(".wt-item");
    row.classList.add("done");
    // Let the tick show for a moment, then it leaves the list.
    setTimeout(() => {
      tasks.forEach((t) => { if (t.id === id) t.done = true; });
      saveTasks();
      fillHome();
    }, 350);
  }
});

// ---------- Notepad (typing works like the to-do box: startTyping in main.js) ----------
const NOTE_KEY = "notchy.note";
function loadNote() {
  try { return localStorage.getItem(NOTE_KEY) || ""; } catch { return ""; }
}
function countWords(el) {
  const n = el.value.trim() ? el.value.trim().split(/\s+/).length : 0;
  el.closest(".w").querySelector(".wn-foot").textContent = `${n} word${n === 1 ? "" : "s"}`;
}
homeRow.addEventListener("pointerdown", (e) => {
  const note = e.target.closest(".wn-text");
  if (note) startTyping(note);
});
homeRow.addEventListener("input", (e) => {
  if (!e.target.matches(".wn-text")) return;
  try { localStorage.setItem(NOTE_KEY, e.target.value); } catch {}
  countWords(e.target);
});
homeRow.addEventListener("focusout", (e) => {
  if (e.target.matches(".wn-text")) stopTyping();
});
homeRow.addEventListener("keydown", (e) => {
  if (e.target.matches(".wn-text") && e.key === "Escape") e.target.blur();
});

// ---------- "Customise Home" picker ----------
function openCustomise() {
  state.tab = "home";
  home.editing = true;
  render();
}
function saveHome(ids) {
  const settings = { ...state.settings, home_widgets: ids };
  state.settings = settings;
  if (tauri) invoke("set_settings", { settings }); // also updates the settings window
  render();
}
function renderPicker() {
  const ids = homeIds();
  const used = ids.reduce((n, id) => n + WIDGETS.find((w) => w.id === id).slots, 0);
  homeEdit.querySelector(".he-count").textContent = `${used} of ${HOME_SLOTS} slots`;
  homeEdit.querySelectorAll(".he-grid button").forEach((b) => {
    const w = WIDGETS.find((x) => x.id === b.dataset.id);
    const at = ids.indexOf(w.id);
    b.classList.toggle("on", at >= 0);
    b.querySelector(".he-n").textContent = at >= 0 ? String(at + 1) : "";
    b.classList.toggle("nofit", at < 0 && used + w.slots > HOME_SLOTS);
  });
}
homeEdit.querySelector(".he-grid").innerHTML = WIDGETS.map((w) =>
  `<button data-id="${w.id}" title="${escapeHtml(w.title)}"><span class="he-n"></span>` +
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${w.icon}</svg>` +
  `<span>${w.label}${w.slots > 1 ? " <small>wide</small>" : ""}</span></button>`
).join("");
homeEdit.addEventListener("click", (e) => {
  if (e.target.closest(".he-done")) { home.editing = false; render(); return; }
  if (e.target.closest(".he-reset")) { saveHome([...DEFAULT_HOME_WIDGETS]); return; }
  const b = e.target.closest(".he-grid button");
  if (!b) return;
  const ids = homeIds();
  const id = b.dataset.id;
  if (ids.includes(id)) { saveHome(ids.filter((x) => x !== id)); return; }
  if (b.classList.contains("nofit")) {
    // Full: give a little shake instead of silently doing nothing.
    b.classList.remove("shake");
    void b.offsetWidth;
    b.classList.add("shake");
    return;
  }
  saveHome([...ids, id]);
});

// ---------- Right-click menu on the notch ----------
// The window's own (browser) menu is never useful here, so it's always replaced.
// It only opens on an open notch; a 32px pill has no room for it.
const ctx = $(".ctx");
const closeMenu = () => ctx.classList.remove("show");
document.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  const m = mode();
  if (!SIZES[m] || SIZES[m][1] < 100 || m === "approval") return;
  const r = notch.getBoundingClientRect();
  const w = 168, h = 112;
  // The box is window-wide; only the middle SIZES[m][0] px (the pill) is visible.
  const pill = SIZES[m][0], left = (r.width - pill) / 2;
  ctx.style.left = `${Math.min(Math.max(e.clientX - r.left, left + 8), left + pill - w - 8)}px`;
  ctx.style.top = `${Math.min(Math.max(e.clientY - r.top, 8), r.height - h - 6)}px`;
  ctx.classList.add("show");
});
document.addEventListener("pointerdown", (e) => {
  if (!e.target.closest(".ctx") && !e.target.closest(".hd-gear")) closeMenu();
}, true);
// Gear in the header: same menu, right under the gear.
$(".hd-gear").addEventListener("click", () => {
  if (ctx.classList.contains("show")) { closeMenu(); return; }
  // Follow the fixed header even when the Clip shelf is wider or still opening.
  ctx.style.left = `calc(50% + ${$(".header").offsetWidth / 2 - 168 - 14}px)`;
  ctx.style.top = "36px";
  ctx.classList.add("show");
});
ctx.addEventListener("click", (e) => {
  const act = e.target.closest("[data-act]")?.dataset.act;
  if (!act) return;
  closeMenu();
  if (act === "customise") openCustomise();
  if (act === "settings") { invoke("open_settings"); dismissNotch(); }
  if (act === "quit") invoke("quit_app");
});

// ---------- Browser preview: ?demo=home | home-edit | home-menu | home-all ----------
if (!tauri && demo && demo.startsWith("home")) {
  state.hovering = true;
  state.tab = "home";
  if (demo === "home-edit") home.editing = true;
  if (demo === "home-all") state.settings.home_widgets = ["focus", "calendar", "battery"];
  if (demo === "home-more") state.settings.home_widgets = ["tasks", "clock", "calendar"];
  if (demo === "home-empty") state.settings.home_widgets = [];
  if (!tasks.length) tasks = [
    { id: 1, text: "Reply to the design review", done: false },
    { id: 2, text: "Ship the release notes", done: false },
  ];
}
render();
if (!tauri && demo === "home-menu") {
  setTimeout(() => {
    document.dispatchEvent(new MouseEvent("contextmenu", { clientX: 330, clientY: 70, bubbles: true }));
  }, 600);
}

// Header battery: check once a minute while the notch is open (any tab). Cheap.
let battAt = 0;
setInterval(() => {
  const m = mode();
  if (SIZES[m][1] < 100 || Date.now() - battAt < 60000) return;
  battAt = Date.now();
  pollStats(true);
}, 2000);
pollStats(true);
