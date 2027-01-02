// Pipnotch frontend. Plain JavaScript, no framework.
//
// The Rust side sends us events:
//   "hover"            -> true/false, cursor entered/left the notch
//   "media"            -> what's playing (or null)
//   "approval"         -> Claude Code wants permission
//   "approval-closed"  -> that request was answered/expired
//   "claude-alert"     -> Claude is waiting / finished
//   "tauri://drag-*"   -> files dragged onto Clip or Convert
//   "clipboard"        -> clipboard history changed (Clip tab)
//   "phone-received"   -> a file/text arrived from the phone (Phone tab)
//   "settings", "power", "level", "hotkey", "claude-limits", "account-connected"
// and we call Rust "commands" with invoke().

const WIN_W = 560; // must match WIN_W in src-tauri/src/lib.rs

// Target sizes for the shell, its content and the native hover rectangle.
const SIZES = {
  // Resting pill: Little Companion (companion.js) + local time. "line" (auto-hide) looks
  // the same as idle.
  line: [110, 24],
  home: [460, 244], // Home tab: your widgets (home.js)
  idle: [110, 24],
  playing: [200, 24], // art left, waveform right (island "live activity")
  alert: [290, 24],
  charge: [178, 24], // plug-in pop-up: battery + "Charging" + %
  expanded: [460, 140],
  tools: [460, 234], // two rows, as tall as Shortcuts; changes when "More" shows all tools (see toolLayout)
  timer: [460, 200], // timer left + to-do list right
  clip: [530, 244], quick: [460, 232], capture: [460, 164],
  phone: [460, 196],
  usage: [460, 200],
  agents: [530, 158], // wide block per session; height from agentsHeight() (170/198, +54 open), see render()
  counting: [170, 24],
  welcome: [480, 163], // first start, styles.css ".welcome"
  approval: [480, 128], // styles.css ".ask": 14 + head 18 + 9 + line 24 + 13 + buttons 34 + 16
};

// "Dynamic island" look: the pill floats this many px below the top of the screen
// (same number as --top in styles.css).
const TOP = 8;

const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve(null));
const listen = (evt, fn) => tauri && tauri.event.listen(evt, (e) => fn(e.payload));

const $ = (sel) => document.querySelector(sel);
const notch = $("#notch");

// ---------- App state ----------
const state = {
  hovering: false,
  // Closed on purpose (Settings clicked) while the mouse is still on it: stay closed
  // until the mouse leaves and comes back.
  dismissed: false,
  media: null, // latest MediaState from Rust
  art: {}, // track_id -> data URL
  approvals: [], // queue of cards; first one is shown
  alert: null, // { text, until }
  tab: "home", // which expanded tab: "home", "media", "timer", "clip", "phone", "usage", "agents" or "tools"
  dragging: false, // files are being dragged over the notch
  staged: [], // dropped file paths waiting for a tool
  busy: null, // tool id while picking/working
  toolsMore: false, // Convert tab shows all tools instead of the chosen 4
  picking: false, // the file picker is open (nothing is being worked on yet)
  result: null, // { ok, message, detail, output } from the last job
  dropAt: 0, // when files were last dropped (to ignore the drop's own mouse-up)
  doneUntil: 0, // keep the notch open to show a finished job until then
  clips: [], // clipboard history from Rust, newest first: { id, text }
  shotBusy: false, // full-screen screenshot being taken
  typing: false, // typing in Clip search or Timer tasks (notch takes the keyboard, stays open)
  shot: null, // { ok, message, detail, output } from the last screenshot
  phone: null, // { url, qr } once the phone receiver runs, or { error }
  received: [], // things from the phone, newest first (max 20): { kind, name, detail, output }
  busyWhat: "", // file name(s) the running tool works on
  battery: null, // { percent, charging, plugged } or null (no battery)
  charge: null, // { until }: the "Charging 64%" pop-up after plugging in
  hotkeyUntil: 0, // opened by a keyboard shortcut: stays open until then
  settings: { ...DEFAULT_SETTINGS }, // widgets.js, until Rust sends the saved settings
};

// The music to show, or null if there's none or Music is turned off.
const music = () => (state.settings.show_music ? state.media : null);

function applySettings(s) {
  if (!s) return;
  const refreshArt = s.cover_search !== state.settings.cover_search || s.show_music !== state.settings.show_music;
  const wasHidden = state.settings.hidden_tabs?.includes(state.tab);
  if (s.lyrics !== state.settings.lyrics || s.show_music !== state.settings.show_music) {
    resetPhrase();
    clearLyrics();
  }
  state.settings = s;
  if (s.agents_asked) state.intro = null; // answered (also when done in Settings → Agents)
  applyTheme(s);
  if (refreshArt) updateArtwork(state.media, true);
  // Tabs turned off in Settings disappear; if you were on one, go Home.
  const hidden = s.hidden_tabs || [];
  buildShortcuts(hidden);
  if (hidden.includes(state.tab) && !wasHidden) state.tab = "home";
  render();
}
// Theme (theme.css): one attribute on <html> swaps every colour. Unknown names fall back
// to Sorbet (the default) so an old or hand-edited settings file can't leave the notch unstyled.
function applyTheme(s) {
  const root = document.documentElement;
  root.dataset.theme = themeId(s.theme); // src/themes/index.js
  root.classList.toggle("snow-on", s.snow !== false);
  companion.setMotion(s.companion_motion !== false);
  companion.show(s.companion); // Settings → Appearance → Companion (unknown id → Pip)
}
// Hidden window (full screen app, etc.): pause the companion's CSS animations, and render()
// stops Rust's ~30/s sound level events while hidden (wantLevel), then turns them back on.
document.addEventListener("visibilitychange", () => {
  document.documentElement.classList.toggle("page-hidden", document.hidden);
  render();
});
listen("settings", applySettings);
invoke("get_settings").then(applySettings);

// Decide which look the notch should have right now. Priority order:
// an approval beats everything, then hover, then alerts, then a running
// timer/stopwatch, then music.
// While a PDF job runs (or its file picker is open) the notch stays open,
// even though the mouse has moved away to the picker. It also stays open
// while dropped files wait for "what should I do?" and for a few seconds
// after a job finishes, so you always see what happened.
function stayOpen() {
  return state.staged.length > 0 || state.busy || Date.now() < state.doneUntil;
}
// Is a tab open right now (mouse on the notch, typing, a job running, ...)?
function notchOpen() {
  return (state.hovering && !state.dismissed) || state.dragging || seek.drag || state.shotBusy || state.typing || stayOpen() || hotkeyOpen();
}
// The approval card popped out of a CLOSED notch. Then it is a visitor: it keeps its place when
// the mouse comes to click Allow (no jump to the Agents tab under the mouse), and once it is
// answered the notch closes again. If a tab was open already, you go back to that tab.
let askPopup = false;
function mode() {
  // While you look at the Agents tab, an approval for the session shown there is answered
  // in its block (Allow/Deny in the bottom row) instead of the big approval card.
  const looking = (state.hovering && !state.dismissed) || state.typing;
  if (state.approvals.length && (askPopup || !(looking && state.tab === "agents" && agentApproval(agentSelected())))) return "approval";
  // First start: "Connect your AI agents?" stays until it's answered (two buttons).
  if (state.intro) return "welcome";
  if (notchOpen()) {
    return state.tab === "media" ? "expanded" : state.tab;
  }
  if (state.alert && Date.now() < state.alert.until) return "alert";
  if (state.charge && Date.now() < state.charge.until) return "charge";
  // Auto-hide returns to the companion unless a live activity takes priority:
  // music that is PLAYING or a running timer still shows as the small pill
  // (Settings "Live activities", default on).
  const live = state.settings.live_activities !== false && (activeClock() || music()?.playing);
  if (state.settings.auto_hide && !live) return "line";
  if (activeClock()) return "counting";
  if (music()?.playing) return "playing";
  return "idle";
}

// ---------- Notch size ----------
// Only the shell resizes. Each view keeps its last layout through its fade-out,
// even when the next tab has a different size or the pointer reverses course.
const VIEW_NAMES = { expanded: "big", approval: "ask" };
function sizeNotch(mode, width, height, small) {
  const name = small ? "compact" : VIEW_NAMES[mode] || mode;
  const view = $(".view." + name);
  if (small) view.dataset.mode = mode;
  view.style.setProperty("--view-width", width + "px");
  view.style.height = height + "px";
  // Width and corners animate the clip mask (styles.css #notch), not the box itself.
  notch.style.setProperty("--w", width + "px");
  notch.style.height = height + "px";
  notch.style.setProperty("--r", small ? "12px" : "36px");
}

let lastMode = null;
let lastRect = "";
let lastPinned = null;
let lastWantLevel = "";
let progressLoop = false, stillFrames = 0; // see startProgressLoop()
const seek = { drag: null, hold: null }; // song bar drag, see "Drag (or click) the song bar"
function render() {
  const m = mode();
  askPopup = state.approvals.length > 0 && (askPopup || (m === "approval" && !notchOpen())); // see mode()
  // Preserve the live level and paused lyric flags between renders.
  if (m !== lastMode) notch.classList.replace(lastMode || "idle", m);
  notch.classList.toggle("is-playing", !!music()?.playing);
  notch.classList.toggle("no-media", !music());
  notch.classList.toggle("dragging", state.dragging);
  // No bolt in the resting pill (owner: "constant charging logo at top is annoying").
  // Plugging in still shows the short "Charging 64%" pop-up, and the open notch's header
  // battery keeps its bolt while plugged in.
  if (m === "charge" && state.battery) {
    $(".cb-pct").textContent = state.battery.percent + "%";
    $(".cb-fill").style.width = state.battery.percent + "%";
    $(".cb-label").textContent = state.battery.charging ? "Charging" : "Plugged in";
  }
  notch.classList.toggle("tm-stopwatch", clocks.kind === "stopwatch");
  notch.classList.toggle("tm-running", shownClock().running);
  // Companion mood: busy while a timer/stopwatch or a conversion runs.
  // Also while a coding agent works (Agents tab), so the resting pill shows it.
  companion.setWorking(clocks.timer.running || clocks.stopwatch.running || !!state.busy ||
    agentRows().some((a) => a.state === "working"));
  notch.classList.toggle("choosing", state.staged.length > 0 && !state.busy);
  // "working" (sliding bar) only once files are chosen, not while the
  // file picker is still open.
  notch.classList.toggle("working", !!state.busy && !state.picking);
  notch.classList.toggle("picking", state.picking);
  notch.classList.toggle("clock-running", !!activeClock());

  // While asking for approval or a PDF choice (or working on one), stay
  // clickable even if the mouse is away.
  // Dragging the song bar: stay clickable even if the pointer slides off the notch.
  const pinned = !!seek.drag || m === "approval" || m === "welcome" || (m === "tools" && stayOpen()) || state.typing || hotkeyOpen();
  // Convert tab: "More" closes again once the notch closes.
  if (m !== "tools") state.toolsMore = false;
  // Home is shorter without the shortcuts row (Wi-Fi, Bluetooth, recent apps).
  const hasShortcuts = ["show_wifi", "show_bluetooth", "show_recent"].some(key => state.settings[key] !== false);
  SIZES.home[1] = hasShortcuts ? 244 : 200;
  // Convert tab height: one row of big buttons, or a taller grid of all tools.
  SIZES.tools[1] = toolLayout().height;
  // AI usage tab: height fits the tools actually found (1 tool = short notch,
  // no big empty gap). Each row is 40px + 6px gap; 64px = top tabs + footer.
  // No tools found -> the tall "nothing found" card, so keep 200.
  const found = usage.data ? usage.data.tools.filter((t) => t.found).length : 0;
  const setup = usageSetup();
  SIZES.usage[1] = setup ? (setup.length > 1 ? 200 : 158)
    : found ? Math.min(200, 64 + 46 * found) : 200;
  // Agents tab: one block (+ chips row with several sessions, taller while opened).
  SIZES.agents[1] = agentsHeight();
  // Media tab grows a little when the song has lyrics (two lines under the player).
  const hasLyrics = !!(lyr.lines?.length && state.settings.lyrics !== false && music()?.duration_ms > 0);
  SIZES.playing[0] = hasLyrics ? LYRIC_WIDTH : 200;
  notch.classList.toggle("has-lyrics", hasLyrics);
  SIZES.expanded[1] = hasLyrics ? 176 : 140;
  // Real sound level for the waveform: only while music plays and bars are on screen.
  const wantLevel = !document.hidden && !!music()?.playing && (m === "playing" || m === "expanded" ||
    (m === "home" && (state.settings.home_widgets || DEFAULT_HOME_WIDGETS).includes("music")));
  const levelKey = wantLevel + "," + (m === "playing");
  if (levelKey !== lastWantLevel) {
    lastWantLevel = levelKey;
    invoke("set_level_watch", { on: wantLevel, pill: m === "playing" }); // pill: 20x/s is enough
  }
  if (m !== lastMode) $(".action-note").textContent = "";
  // The agent mark beside the small pill is part of the hover zone (hover it = open its card).
  const markW = agentMarkShown(m) ? AGENT_MARK_W : 0;
  if (m !== lastMode || SIZES[m].join() + markW !== lastRect) {
    lastMode = m;
    lastRect = SIZES[m].join() + markW;
    const [w, h] = SIZES[m];
    // An open notch's hover zone also covers the TOP px gap above it, so a flick to the
    // very top edge keeps it open. Small pills get NO top gap, so the notch doesn't pop
    // open just from the mouse passing near the top of the screen.
    const small = h < 60;
    sizeNotch(m, w, h, small);
    restSoon(small);
    sendHitRect({ x: (WIN_W - w) / 2 - markW, y: small ? TOP : 0, w: w + markW, h: small ? h : h + TOP }, small);
  }
  // Only tell Rust when it actually changes (not on every tab switch).
  if (pinned !== lastPinned) {
    lastPinned = pinned;
    invoke("set_pinned", { pinned });
  }

  renderMedia();
  renderApproval();
  if (m === "tools") renderTools(); // keep the outgoing grid intact through its fade
  renderClocks();
  renderShelf(m);
  renderCapture();
  renderPhone();
  renderUsage(m);
  renderAgents(m);
  // Home tab lives in home.js (loaded after this file, so not there on the first render).
  if (typeof renderHome === "function") renderHome(m);
  selectProgress(m);
  startProgressLoop();
  if (SIZES[m][1] < 100) $(".ctx").classList.remove("show"); // no room for the menu
  armAlertEnd();
  if (state.alert?.agent) renderAgentAlert(state.alert);
  else if (state.alert) {
    const el = $(".alert-text");
    delete el.dataset.agent;
    const icon = state.alert.icon || "✳";
    // lead (project) shrinks first, so "asks a question" stays readable (styles.css).
    const lead = state.alert.lead ? `<span class="al-lead">${escapeHtml(state.alert.lead)}</span><span class="al-sep">·</span>` : "";
    el.innerHTML = `<b>${icon}</b>${lead}<span class="al-msg">${escapeHtml(state.alert.text)}</span>`;
  }
}

// ---------- Less memory at rest (memory.rs) ----------
// Closed for 20 s = tell Windows' browser engine to give back what it can. Opening the notch
// switches it back to full speed at once. The page keeps running either way.
let restTimer = 0, resting = false;
function restSoon(small) {
  clearTimeout(restTimer);
  if (small && !resting) restTimer = setTimeout(() => setResting(true), 20000);
  else if (!small && resting) setResting(false);
}
function setResting(on) {
  resting = on;
  invoke("set_resting", { on });
}

// ---------- Hover zone (hover.rs) ----------
// Clicking a button can open a SMALLER page (Shortcuts → Phone). The mouse is then below the
// new page without having moved, and the notch used to close under it. So when a page shrinks
// away from the mouse, the old zone stays active until the mouse reaches the new page (then
// the zone fits it again) or leaves the old zone (then the notch closes as usual).
const mouse = { x: -1, y: -1 };
let hitRect = null;      // what Rust has now
let hitSmall = true;
let waitingRect = null;  // the real, smaller zone, while the old one is kept
const inRect = (r) => mouse.x >= r.x && mouse.x <= r.x + r.w && mouse.y >= r.y && mouse.y <= r.y + r.h;
function sendHitRect(rect, small) {
  waitingRect = null;
  if (!small && !hitSmall && hitRect && state.hovering && inRect(hitRect) && !inRect(rect)) {
    waitingRect = rect;
    const x = Math.min(rect.x, hitRect.x), y = Math.min(rect.y, hitRect.y);
    rect = { x, y, w: Math.max(rect.x + rect.w, hitRect.x + hitRect.w) - x, h: Math.max(rect.y + rect.h, hitRect.y + hitRect.h) - y };
  }
  hitRect = rect;
  hitSmall = small;
  invoke("set_hit_rect", { rect });
}
for (const type of ["pointermove", "pointerdown"]) document.addEventListener(type, (e) => {
  mouse.x = e.clientX;
  mouse.y = e.clientY;
  if (waitingRect && inRect(waitingRect)) sendHitRect(waitingRect, false);
}, true);

// ---------- Agent alert pill ----------
// [mark] "Claude finished" · what it finished. Small ORIGINAL marks (CLAUDE.md: no real
// logos/branding): a soft rounded sparkle for Claude, rounded code brackets for Codex, a dot
// for any other agent. Colour = the agent's theme token (--agent-claude / --agent-codex).
const AGENT_MARKS = {
  claude: `<svg viewBox="0 0 16 16" aria-hidden="true"><path fill="currentColor" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round" d="M8 1.8Q8.9 7.1 14.2 8 8.9 8.9 8 14.2 7.1 8.9 1.8 8 7.1 7.1 8 1.8Z"/></svg>`,
  codex: `<svg viewBox="0 0 16 16" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" d="M5.6 3.8 2.2 8l3.4 4.2M10.4 3.8 13.8 8l-3.4 4.2"/></svg>`,
  other: `<svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="4.2" fill="currentColor"/></svg>`,
};
const agentKind = (agent) => (agent === "Claude" || agent === "Claude chat" ? "claude" : agent === "Codex" ? "codex" : "other");
// Room for text inside the 290 px alert pill (styles.css: 14 px padding each side).
const ALERT_TEXT_W = SIZES.alert[0] - 28;
// Built ONLY from this one alert's own data (agent, title, detail): two alerts are never mixed.
function renderAgentAlert(al) {
  const el = $(".alert-text");
  const kind = agentKind(al.agent);
  el.dataset.agent = kind;
  el.dataset.key = al.key;
  el.innerHTML = `<span class="al-mark">${AGENT_MARKS[kind]}</span><span class="al-title"><b>${escapeHtml(al.agent)}</b> ${escapeHtml(al.title)}</span>` +
    (al.detail ? `<span class="al-detail"><span class="al-sep">·</span>${escapeHtml(al.detail)}</span>` : "");
  // The detail shows only if the WHOLE line fits; else it's dropped entirely (owner: no "…",
  // nothing past the pill). Measured against the pill's fixed text room, not the live width,
  // so the grow animation from the small pill can't make it guess wrong.
  const d = el.querySelector(".al-detail");
  if (d && el.scrollWidth > ALERT_TEXT_W) d.remove();
}

// Agent alerts take turns: one per session key waits in the queue while another shows.
// Each keeps its own data, so "Codex finished" can never get Claude's mark or text.
const alertQueue = [];
const AGENT_ALERT_MS = 5000;  // "needs you": stays longer, it wants an answer
const AGENT_DONE_MS = 2500;   // "finished": just news
const NOTE_MS = 2000;         // small good news: screenshot saved, file from the phone...
const AGENT_ALERT_MIN_MS = 2000; // a queued one waits at most this long after the shown one appeared
function showAlert(al) {
  state.alert = { ...al, at: Date.now(), until: Date.now() + (al.kind === "done" ? AGENT_DONE_MS : AGENT_ALERT_MS) };
}
function pushAgentAlert(al) {
  const cur = state.alert;
  if (cur?.key && cur.key !== al.key && Date.now() < cur.until) {
    const i = alertQueue.findIndex((q) => q.key === al.key);
    if (i >= 0) alertQueue[i] = al; else alertQueue.push(al); // newest news of that session
    cur.until = Math.min(cur.until, Math.max(Date.now(), cur.at + AGENT_ALERT_MIN_MS));
    return;
  }
  showAlert(al); // same session (newer news replaces it) or nothing agent-ish on screen
}
// Take the alert away exactly when its time is up (the once-a-second clock could leave it up
// to a second longer). One timer, only while an alert shows; render() re-arms it.
let alertEndTimer;
function armAlertEnd() {
  clearTimeout(alertEndTimer);
  const left = state.alert ? state.alert.until - Date.now() : Infinity;
  if (left < 60000) alertEndTimer = setTimeout(expireAlert, Math.max(0, left) + 5);
}
function expireAlert() {
  if (!state.alert || Date.now() < state.alert.until) return;
  nextAlert();
  render();
}
// The shown alert is over: the next queued one (if any) gets its own full turn.
function nextAlert() {
  const al = alertQueue.shift();
  if (al) showAlert(al); else state.alert = null;
}
// One session's alert is no longer wanted: only THAT one goes; the others stay as they are.
function dropAlert(key, onlyWaiting = false) {
  const gone = (a) => a.key === key && (!onlyWaiting || a.kind === "waiting");
  for (let i = alertQueue.length - 1; i >= 0; i--) if (gone(alertQueue[i])) alertQueue.splice(i, 1);
  if (state.alert && gone(state.alert)) nextAlert();
}
// Turns a claude-alert event into the pill's data (kept per alert, see pushAgentAlert).
function agentAlert(a) {
  const agent = a.agent || "Claude";
  const done = a.kind === "done";
  // "needs you · run a command": the title already says it wants you, "wants to" is noise.
  let detail = done ? a.detail : alertWords(a.message).replace(/^wants to /, "");
  // Finished with no prompt known: the project folder ("Codex · web" → "web") instead.
  if (done && !detail) {
    const p = String(a.project || "");
    detail = p === agent ? "" : p.startsWith(agent + " · ") ? p.slice(agent.length + 3) : p;
  }
  const key = a.key || agent + ":?";
  return { agent, key, kind: done ? "done" : "waiting",
    title: done ? "finished" : "needs you", detail: String(detail || "").trim(),
    sawWaiting: !done && agents.list.some((x) => x.key === key && x.state === "waiting") };
}

// ---------- Clock ----------
function tickClock() {
  const now = new Date();
  const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  $(".compact-time").textContent = time;
  $(".big-time").textContent = time;
  // Battery in the header (only laptops; home.js keeps state.battery fresh).
  const b = state.battery;
  const hb = $(".hd-batt");
  hb.hidden = !b;
  if (b) {
    hb.querySelector("span").textContent = b.percent + "%";
    hb.classList.toggle("charging", b.charging);
    hb.classList.toggle("plugged", b.plugged); // bolt stays while plugged in, even at 100%
    hb.classList.toggle("low", b.percent <= 20 && !b.plugged);
    hb.querySelector("i").style.width = b.percent + "%";
  }
  $(".date").textContent = now.toLocaleDateString([], {
    weekday: "short", day: "numeric", month: "short",
  });
  // The plug-in pop-up goes away on its own too.
  if (state.charge && Date.now() >= state.charge.until) {
    state.charge = null;
    render();
  }
  // Alerts expire on their own.
  expireAlert(); // backup for armAlertEnd
  // A finished PDF job was shown long enough: let the notch close.
  if (state.doneUntil && Date.now() >= state.doneUntil) {
    state.doneUntil = 0;
    render();
  }
  // Dropped files nobody chose a tool for (mouse away for 30 s): give up.
  if (state.staged.length && !state.hovering && !state.busy && Date.now() - state.dropAt > 30000) {
    state.staged = [];
    render();
  }
}
setInterval(tickClock, 1000);
tickClock();

// ---------- Hover ----------
let collapseTimer = null;
let expandTimer = null;
listen("hover", (inside) => {
  if (inside) companion.poke(); // wakes a sleepy companion
  mouseInside = inside;
  letGoWhenAway(!inside);
  clearTimeout(collapseTimer);
  clearTimeout(expandTimer);
  if (inside) {
    // Wait a moment before opening, so flicking the mouse up to a browser
    // tab or a close button doesn't pop the notch open by accident.
    expandTimer = setTimeout(() => {
      state.hovering = true;
      render();
    // At least 90 ms: the moment the mouse arrives, Rust makes the window clickable
    // (a Windows style change). Starting the grow animation in that same instant could
    // cost its first frames ("laggy opening"), so let that settle first.
    }, Math.max(90, state.settings.hover_delay_ms || 0));
  } else {
    // Mouse left: next visit opens normally again. It was closed on purpose, so it is closed
    // NOW: any redraw in the next 250 ms would otherwise flash the old tab.
    if (state.dismissed) state.dismissed = state.hovering = false;
    // Small delay so a mouse wiggle at the edge doesn't flicker.
    collapseTimer = setTimeout(() => {
      state.hovering = false;
      state.hotkeyUntil = 0; // opened by a shortcut, then visited: leaving closes it
      render();
    }, 250);
  }
});

// Close the open notch now (e.g. Settings was clicked), even though the mouse is still on it.
function dismissNotch() {
  state.dismissed = true;
  state.hotkeyUntil = 0;
  if (state.typing) document.activeElement?.blur?.();
  render();
}

// ---------- Music ----------
function setMedia(m) {
  updateArtwork(m, m?.track_id !== state.media?.track_id);
  if (m?.track_id !== state.media?.track_id) {
    clearTimeout(skipTimer);
    lyr.key = lyr.lines = null;
    resetPhrase();
    clearLyrics();
  }
  // Just after a jump, a player can still report the OLD spot for a moment (browsers are
  // slow). Keep the spot we jumped to until the player agrees or 2.5 s pass.
  if (m && seek.hold && m.track_id === seek.hold.track_id && Date.now() < seek.hold.until) {
    const expected = seek.hold.ms + (m.playing ? Date.now() - seek.hold.at : 0);
    if (Math.abs(livePos(m) - expected) > 2500) m = { ...m, position_ms: expected, updated_at_ms: Date.now() };
    else seek.hold = null;
  }
  // Just after a play/pause click, the player's old state can still arrive: keep showing what
  // was clicked until the player agrees, or the check in settleToggle() runs.
  if (playHold && m?.track_id !== playHold.track_id) dropPlayHold();
  if (playHold && m.playing === playHold.playing && !playHold.pending) dropPlayHold();
  else if (playHold) m = { ...m, playing: playHold.playing, position_ms: livePos(state.media), updated_at_ms: Date.now() };
  state.media = m;
  render();
}
listen("media", setMedia);
// Where the song is right now (position + time since Rust measured it, if playing).
function livePos(m) {
  return m.position_ms + (m.playing && m.updated_at_ms > 0 ? Date.now() - m.updated_at_ms : 0);
}

// ---------- Drag (or click) the song bar to jump ----------
// Works on both bars (Media tab `.progress`, Home `.wm-bar`), only with class `can-seek`
// (renderMedia). Pointer capture keeps the drag going when the pointer leaves the bar,
// and `seek.drag` keeps the notch open + clickable (mode() / set_pinned). While dragging
// only the thumb and the time move; we ask Windows to jump ONCE, on release.
function seekMs(bar, x) {
  const r = bar.getBoundingClientRect();
  const f = r.width ? Math.min(1, Math.max(0, (x - r.left) / r.width)) : 0;
  return Math.round(f * state.media.duration_ms);
}
function seekTip(bar, ms) {
  // Small time label above the thumb (shown on Home, which has no time row).
  let tip = bar.querySelector(".seek-tip");
  if (!tip) { tip = document.createElement("span"); tip.className = "seek-tip"; bar.append(tip); }
  tip.textContent = fmt(ms);
}
document.addEventListener("pointerdown", (e) => {
  const bar = e.target.closest?.(".song-track.can-seek");
  if (!bar || e.button !== 0 || !state.media?.duration_ms) return;
  e.preventDefault();
  bar.setPointerCapture(e.pointerId);
  seek.drag = { bar, id: e.pointerId, ms: seekMs(bar, e.clientX), track_id: state.media.track_id };
  bar.classList.add("seeking");
  seekTip(bar, seek.drag.ms);
  render(); // pins the notch and restarts the frame loop
});
document.addEventListener("pointermove", (e) => {
  const d = seek.drag;
  if (!d || e.pointerId !== d.id) return;
  d.ms = seekMs(d.bar, e.clientX);
  seekTip(d.bar, d.ms);
  startProgressLoop();
});
function endSeek(e, apply) {
  const d = seek.drag;
  if (!d || e.pointerId !== d.id) return;
  seek.drag = null;
  d.bar.classList.remove("seeking");
  const m = state.media;
  if (apply && m && m.track_id === d.track_id) {
    // Show the new spot (and lyric) right away instead of waiting for Rust's next update.
    seek.hold = { track_id: m.track_id, ms: d.ms, at: Date.now(), until: Date.now() + 2500 };
    state.media = { ...m, position_ms: d.ms, updated_at_ms: Date.now() };
    invoke("media_seek", { positionMs: d.ms }).catch(() => {
      seek.hold = null; // Rust's next update shows the real spot again
      actionNote("This player can't jump");
    });
  }
  render();
}
document.addEventListener("pointerup", (e) => endSeek(e, true));
document.addEventListener("pointercancel", (e) => endSeek(e, false));

// ---------- Charging (system.rs start_power_watch) ----------
// Rust sends `power` only when the battery state changes (checked every 2 s).
// Plugging the charger in shows a short "Charging 64%" pop-up (not on the very first
// event at start-up, and not over an open notch).
// lastPower is our own copy: Home's sys_stats also refreshes state.battery, and could
// otherwise "see" the plug-in first and swallow the pop-up.
let lastPower; // undefined until the first event
listen("power", (b) => {
  const wasPlugged = !!lastPower?.plugged;
  if (lastPower !== undefined && b?.plugged && !wasPlugged && !state.hovering) {
    state.charge = { until: Date.now() + 4500 };
  }
  if (!b?.plugged) state.charge = null;
  lastPower = b || null;
  state.battery = lastPower;
  render();
});
invoke("get_media").then((m) => m && setMedia(m));

// The waveform takes its colour from the album art (like a phone's island does).
// Average of the colourful pixels of a 12x12 copy; grey art -> soft white.
let accentFor = "";
function pickAccent(src) {
  if (src === accentFor) return;
  accentFor = src;
  const img = new Image();
  img.onload = () => {
    if (src !== accentFor) return;
    try {
      const c = document.createElement("canvas");
      c.width = c.height = 12;
      const g = c.getContext("2d");
      g.drawImage(img, 0, 0, 12, 12);
      const d = g.getImageData(0, 0, 12, 12).data;
      let r = 0, gr = 0, b = 0, n = 0;
      for (let i = 0; i < d.length; i += 4) {
        const mx = Math.max(d[i], d[i + 1], d[i + 2]), mn = Math.min(d[i], d[i + 1], d[i + 2]);
        if (mx < 50 || mx - mn < 40) continue; // skip dark and grey pixels
        r += d[i]; gr += d[i + 1]; b += d[i + 2]; n++;
      }
      let col = "#e8e8ed";
      if (n) {
        // Brighten so it glows on black.
        const k = 235 / Math.max(r / n, gr / n, b / n);
        col = `rgb(${Math.round((r / n) * k)},${Math.round((gr / n) * k)},${Math.round((b / n) * k)})`;
      }
      notch.style.setProperty("--accent", col);
    } catch { notch.style.setProperty("--accent", "#e8e8ed"); }
  };
  img.src = src;
}
function renderMedia() {
  const m = music();
  // The bar is draggable only when the player allows jumping and the song has a length.
  const seekable = !!(m?.can_seek && m.duration_ms > 0);
  for (const bar of document.querySelectorAll(".song-track")) {
    bar.classList.toggle("can-seek", seekable);
    // Invisible, taller grab area so the 4 px bar is easy to hit (styles.css .seek-hit).
    if (seekable && !bar.querySelector(".seek-hit")) bar.append(Object.assign(document.createElement("span"), { className: "seek-hit" }));
  }
  if (!m) return;
  const art = artFor(m); // artwork.js: own art, else the previous one for ≤2 s, else vinyl
  pickAccent(art);
  loadLyrics(m);
  for (const img of [$(".art"), $(".mini-art")]) {
    if (img.getAttribute("src") !== art) img.src = art;
  }
  $(".title").textContent = m.title;
  $(".artist").textContent = m.artist || prettyApp(m.app);
}

// The progress bar, waves, sound meter and lyrics move smoothly between Rust's updates.
// This frame loop only runs while something moves AND is on screen: when no music plays and the
// waves have settled, or another page is open, it stops (idle CPU ~0). render() starts it again.
// The small pill only has six 12 px bars, so there it runs ~20x a second instead of 60.
const PILL_FRAME_MS = 45;
function startProgressLoop() {
  stillFrames = 0;
  if (progressLoop) return;
  progressLoop = true;
  requestAnimationFrame(tickProgress);
}
function tickProgress(now) {
  const m = music();
  drawLevel();
  const timed = m?.duration_ms > 0;
  let pos = m?.position_ms || 0;
  if (timed && m.playing && m.updated_at_ms > 0) pos += Date.now() - m.updated_at_ms;
  pos = timed ? Math.min(Math.max(pos, 0), m.duration_ms) : 0;
  if (timed && seek.drag) pos = seek.drag.ms; // the bar follows the pointer, not the song
  if (lastMode === "expanded") {
    const elapsed = timed ? fmt(pos) : "–:––";
    const duration = timed ? fmt(m.duration_ms) : "–:––";
    if ($(".pos").textContent !== elapsed) $(".pos").textContent = elapsed;
    if ($(".dur").textContent !== duration) $(".dur").textContent = duration;
  }
  if (m && (lastMode === "home" || lastMode === "expanded" || lastMode === "playing")) showLyric(pos, m);
  // No level events = browser preview: a made-up 128 bpm pulse so the beat ripples show.
  const fakeBeat = tauri ? .68 : .35 + .5 * Math.pow(Math.max(0, Math.sin(now / 1000 * 6.7)), 6);
  paintProgress(now, timed ? pos / m.duration_ms : null, !!m?.playing, Date.now() - levelAt < 500 ? smooth : fakeBeat);
  // A few extra frames after the last change: paintProgress skips frames < 30 ms apart.
  if (m?.playing || amplitude) stillFrames = 0;
  const pill = lastMode === "playing";
  if (++stillFrames > 10 || !(pill || lastMode === "home" || lastMode === "expanded")) { progressLoop = false; return; }
  if (pill) setTimeout(() => requestAnimationFrame(tickProgress), PILL_FRAME_MS);
  else requestAnimationFrame(tickProgress);
}

let noteTimer;
function actionNote(message) {
  const el = $(".action-note");
  el.textContent = message;
  clearTimeout(noteTimer);
  noteTimer = setTimeout(() => { el.textContent = ""; }, 2400);
}

// Play/pause changes the button the moment you click; Windows and the player catch up after.
// playHold = what was clicked { track_id, playing, pending: calls still on their way }.
let playHold = null;
let playHoldTimer;
let toggleQueue = Promise.resolve();
function dropPlayHold() {
  playHold = null;
  clearTimeout(playHoldTimer);
}
// 1.5 s after the last click, ask Rust what is really playing. Needed because Rust only sends
// changes: a player that ignored the click would otherwise leave the wrong icon up for good.
function settleToggle() {
  clearTimeout(playHoldTimer);
  playHoldTimer = setTimeout(async () => {
    const real = await invoke("get_media").catch(() => undefined);
    if (!playHold || playHold.pending) return; // agreed meanwhile, or clicked again
    dropPlayHold();
    if (real !== undefined) setMedia(real);
  }, 1500);
}
function togglePlay(before) {
  const playing = !before.playing;
  clearTimeout(playHoldTimer);
  playHold = { track_id: before.track_id, playing, pending: (playHold?.pending || 0) + 1 };
  state.media = { ...before, playing, position_ms: livePos(before), updated_at_ms: Date.now() };
  render();
  // One after the other, so quick double clicks all count and stay in order.
  toggleQueue = toggleQueue.then(async () => {
    let failed = false;
    try { await invoke("media_control", { action: "toggle" }); } catch { failed = true; }
    if (failed) actionNote("Playback unavailable · Check your player");
    if (!playHold) return; // the song changed meanwhile
    if (failed && playHold.pending === 1) { // the player said no: show the old state again, at once
      dropPlayHold();
      state.media = { ...state.media, playing: before.playing, updated_at_ms: Date.now() };
      render();
      return;
    }
    playHold.pending = Math.max(0, playHold.pending - 1);
    if (!playHold.pending) settleToggle();
  });
}

let skipTimer;
let mediaPending = false;
async function controlMedia(action) {
  const before = music();
  if (action === "toggle" && tauri) { if (before) togglePlay(before); return; }
  if (!before || mediaPending) return;
  mediaPending = true;
  notch.classList.add("command-pending");
  try {
    if (!tauri) {
      if (action === "toggle") setMedia({ ...before, playing: !before.playing });
      else setMedia({ ...before, title: before.track_id === "x" ? "After Hours" : "Midnight Drive",
        track_id: before.track_id === "x" ? "y" : "x", position_ms: 0, updated_at_ms: Date.now() });
      return;
    }
    await invoke("media_control", { action });
    // Leave the play icon in sync with Windows. A media key can be delivered
    // even when the current playlist has no next track.
    if (action === "next" && music()?.track_id === before.track_id) {
      clearTimeout(skipTimer);
      skipTimer = setTimeout(() => {
        if (music()?.track_id === before.track_id && ["home", "expanded"].includes(mode()))
          actionNote("Track unchanged · Check the player queue");
      }, 3000);
    }
  } catch {
    actionNote("Playback unavailable · Check your player");
  } finally {
    mediaPending = false;
    notch.classList.remove("command-pending");
  }
}
document.querySelectorAll("[data-media]").forEach((btn) =>
  btn.addEventListener("click", () => controlMedia(btn.dataset.media))
);

// ---------- Lyrics ----------
// Rust (lyrics.rs) asks lrclib.net once per song. Synced lyrics look like
// "[01:02.50] line"; we keep [{ms, text}] and show the line for the play position
// (Media tab + Home's music card here, the small pill in now-playing.js).
const lyr = { key: null, lines: null, idx: -2, tries: 0, retryAt: 0 };
function parseLrc(text) {
  const out = [];
  for (const row of text.split(/\r?\n/)) {
    const times = [...row.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)];
    const words = row.replace(/\[[^\]]*\]/g, "").trim();
    for (const t of times) out.push({ ms: (+t[1] * 60 + +t[2]) * 1000, text: words });
  }
  return out.sort((a, b) => a.ms - b.ms);
}
// An empty answer can mean "offline right after boot" or a timeout (Rust answers the same
// as for "no lyrics"), so the same song is asked again later: after 30 s, then 60 s, then
// never, so songs that really have no lyrics aren't re-asked forever. Checked on render().
function retryLyricsLater() {
  lyr.retryAt = lyr.tries < 2 ? Date.now() + 30000 * ++lyr.tries : 0;
}
function loadLyrics(m) {
  const key = `${m.title}|${m.artist}`;
  if (state.settings.lyrics === false || !tauri) return;
  if (key === lyr.key) {
    if (lyr.lines || !lyr.retryAt || Date.now() < lyr.retryAt) return;
  } else {
    lyr.key = key;
    lyr.tries = 0;
    lyr.lines = null;
    lyr.idx = -2;
  }
  lyr.retryAt = 0; // nothing more until this answer is in
  invoke("lyrics_get", { title: m.title || "", artist: m.artist || "", album: "", durationS: Math.round((m.duration_ms || 0) / 1000) })
    .then((l) => {
      if (lyr.key !== key) return; // song changed meanwhile
      // Only synced lyrics are shown (plain text can't follow the song).
      lyr.lines = l?.synced ? parseLrc(l.synced) : null;
      if (!l?.synced && !l?.plain) retryLyricsLater(); // plain only = the song has no synced lyrics
      render();
    })
    .catch(() => { if (lyr.key === key) retryLyricsLater(); });
}
function clearLyrics() {
  lyr.idx = -2;
  $(".ly-now").replaceChildren();
  $(".ly-next").replaceChildren();
  $(".wm-lyric")?.replaceChildren();
}
function showLyric(pos, m) {
  const lines = state.settings.lyrics !== false && m.duration_ms > 0 ? lyr.lines : null;
  if (!lines || !lines.length) {
    if (lyr.idx !== -2) clearLyrics();
    if (lastMode === "playing") showPhrase(m, null);
    return;
  }
  notch.classList.toggle("ly-paused", !(state.media && state.media.playing));
  // Lyrics are a tiny bit early: feels in sync with the voice.
  const t = pos + 250;
  // Resume from the last cue, rewinding on backwards seeks.
  let i = Math.max(-1, lyr.idx);
  while (i >= 0 && lines[i].ms > t) i--;
  while (i + 1 < lines.length && lines[i + 1].ms <= t) i++;
  if (lastMode === "playing") showPhrase(m, lines[i] || null, lines[i + 1], t);
  if (i === lyr.idx) return;
  lyr.idx = i;
  const now = i >= 0 ? lines[i].text || "♪" : "♪";
  const next = lines[i + 1]?.text || "";
  // How long this line is sung = until the next line starts (drives the highlight sweep).
  const ms = lines[i + 1] ? lines[i + 1].ms - t : 0;
  swapLine($(".ly-now"), now, ms);
  const nx = $(".ly-next");
  nx.textContent = next;
  nx.classList.remove("ly-in");
  void nx.offsetWidth;
  nx.classList.add("ly-in");
  setWidgetLyric(now, ms);
}
function setWidgetLyric(text, ms = 0) {
  swapLine(document.querySelector(".wm-lyric"), text === "♪" ? "" : text, ms);
}
// Smooth lyric change: the old line floats up and fades out, the new one rises in, and a
// soft highlight sweeps across it while it's being sung, timed to when the next line starts
// (karaoke). Only transform/opacity/background move, which the GPU handles (no blur: that
// lagged in the transparent window).
function swapLine(el, text, ms) {
  if (!el) return;
  const old = el.querySelector(".ln:not(.out)");
  if (old && old.textContent === text) return;
  if (old) {
    old.classList.add("out");
    setTimeout(() => old.remove(), 450);
  }
  if (!text) return;
  const s = document.createElement("span");
  s.className = "ln";
  s.textContent = text;
  // Very long gaps (instrumental breaks) would sweep painfully slowly: cap at 12 s.
  if (ms > 0) s.style.setProperty("--d", `${Math.min(ms, 12000)}ms`);
  else s.classList.add("lit");
  el.appendChild(s);
}

// ---------- Waveform in sync with the sound ----------
// audio_level.rs sends the speakers' loudness (20-30/s) as "level". Fast up, slow down,
// and each bar gets its own wobble so it looks like a spectrum, not 6 equal bars.
// Without level events (browser preview, or before the first one) the CSS animation runs.
let level = 0, smooth = 0, levelAt = 0;
listen("level", (v) => {
  level = Math.min(1, Math.max(0, +v || 0));
  levelAt = Date.now();
});
const barEls = document.querySelectorAll(".compact .bars i");
const PHASE = [0, 1.7, 3.1, 0.6, 2.4, 4.2];
// The sound travels across the bars: the newest loudness enters the LEFT bar and moves
// one bar to the right every ~45 ms, so each beat rolls through the meter like a wave.
// SHAPE keeps the middle a bit taller.
const SHAPE = [0.62, 0.85, 1, 1, 0.85, 0.62];
const LAG_MS = 45;
const levelTrail = []; // [time, value], newest first, ~300 ms
let drawnAt = 0;
function drawLevel() {
  const live = Date.now() - levelAt < 500 && !!music()?.playing;
  notch.classList.toggle("live-level", live);
  if (!live) return;
  const target = Math.sqrt(level); // closer to how loud it sounds
  const now = performance.now(), t = now / 1000;
  // Same speed at 20 or 60 frames a second: the factors are per 1/60 s.
  const frames = Math.min(12, (now - drawnAt) / 16.7);
  drawnAt = now;
  smooth = target + (smooth - target) * Math.pow(target > smooth ? 0.25 : 0.84, frames);
  levelTrail.unshift([now, smooth]);
  while (levelTrail.length > 2 && now - levelTrail[levelTrail.length - 1][0] > LAG_MS * 7) levelTrail.pop();
  barEls.forEach((b, i) => {
    const past = levelTrail.find(([at]) => now - at >= i * LAG_MS) || levelTrail[levelTrail.length - 1];
    const wobble = 0.85 + 0.15 * Math.sin(t * 6 + PHASE[i]);
    b.style.transform = `scaleY(${Math.max(0.18, Math.min(1, past[1] * 1.4 * SHAPE[i] * wobble))})`;
  });
}

// ---------- Claude Code approvals ----------
// ---------- First start: "Connect your AI agents?" ----------
// Rust (agent_setup.rs agents_intro) gives the AI tools found on this PC, or nothing when
// it was answered before / there are none. Until the answer it touches none of their files.
function showWelcome(found) {
  if (!found?.length) return;
  state.intro = found;
  const list = (a) => (a.length > 1 ? a.slice(0, -1).join(", ") + " and " + a.at(-1) : a[0]);
  const app = "the Claude app"; // desktop app only: no settings entry, just the limits
  const files = found.filter((n) => n !== app);
  // Own gradient id: the resting pill's Pip uses the same one, and is hidden right now.
  $(".wl-pip").innerHTML = companionSvg("pip").replaceAll("g-pip", "g-wl-pip");
  $(".wl-small").textContent = files.length
    ? `Pipnotch adds a small entry to the settings of ${list(files)}` + // Antigravity has no limits to ask for
      (files.some((n) => n !== "Antigravity") ? " and uses the sign-in saved on this PC to ask for your limits." : ".")
    : `Pipnotch uses the sign-in ${app} saved on this PC to ask for your limits.`;
  render();
}
$(".view.welcome").addEventListener("click", async (e) => {
  const b = e.target.closest("[data-welcome]");
  if (!b || !state.intro) return;
  const connect = b.dataset.welcome === "yes";
  state.intro = null; // close at once; Rust saves the answer and does the work
  render();
  try {
    await invoke("agents_answer", { connect });
    if (connect) state.alert = { text: "Connected · start a new agent session", until: Date.now() + 4000, icon: "✓" };
  } catch (err) {
    state.alert = { text: "Couldn't save that · try Settings → Agents", until: Date.now() + 5000, icon: "!" };
  }
  render();
});
invoke("agents_intro").then(showWelcome);

listen("approval", (card) => {
  state.approvals.push(card);
  render();
});
listen("approval-closed", (id) => {
  state.approvals = state.approvals.filter((c) => c.id !== id);
  approvalGone();
});
// A card was answered (here or in the terminal) or ran out. Last one gone and it had popped
// out of the closed notch → close again, even though the mouse is still where "Allow" was.
function approvalGone() {
  if (askPopup && !state.approvals.length) {
    askPopup = false;
    if (mouseInside) state.dismissed = true; // until the mouse leaves
    else state.hovering = false;
  }
  render();
}

// Rust's one-line summary ("Run: cargo test", "Edit main.js", "Search: foo") split into
// plain words + the thing itself, for "wants to run [cargo test]". Unknown shapes (an MCP
// tool name…) → "wants to use [name]". Used by the big card and the Agents block.
const APPROVAL_VERBS = [["Run: ", "wants to run"], ["Edit ", "wants to edit"], ["Create ", "wants to create"],
  ["Delete ", "wants to delete"], ["Read ", "wants to read"], ["Open ", "wants to open"], ["Search: ", "wants to search"],
  ["Find files: ", "wants to find files"], ["Subagent: ", "wants to start a helper"]];
function approvalWords(summary) {
  const s = String(summary || "");
  if (s === "Update to-do list") return ["wants to update its to-do list", ""];
  for (const [pre, verb] of APPROVAL_VERBS) if (s.startsWith(pre)) return [verb, s.slice(pre.length)];
  return ["wants to use", s];
}

function renderApproval() {
  const card = state.approvals[0];
  if (!card) return;
  // card.agent = "Claude", "Codex" or "Antigravity" (all send approvals to Pipnotch).
  const agent = card.agent || "Claude";
  $(".ask-mark").innerHTML = buddySvg(agentBuddy({ agent }), "ag-buddy");
  $(".ask-agent").textContent = agent;
  // Antigravity has no terminal prompt: the "pass it back" link answers in its app.
  const back = $('[data-decision="terminal"]');
  const inApp = agent === "Antigravity";
  back.textContent = inApp ? "Answer in Antigravity" : "Answer in terminal";
  back.title = inApp ? "Answer in Antigravity instead" : "Leave it to the agent's own prompt";
  $(".ask-project").textContent = card.project || "";
  $(".ask-project").hidden = !card.project; // no folder name → just "Codex"
  const [verb, thing] = approvalWords(card.summary);
  $(".ask-verb").textContent = verb;
  $(".ask-chip").textContent = thing;
  $(".ask-chip").hidden = !thing;
  $(".ask-line").title = card.summary;
  const more = state.approvals.length - 1;
  $(".ask-more").textContent = more > 0 ? `+${more} more` : "";
  $(".always").classList.toggle("hidden", !card.can_always);
  $(".edits").classList.toggle("hidden", !card.can_edits); // Claude file edits: "All edits" instead of Always
}

document.querySelectorAll("[data-decision]").forEach((btn) =>
  btn.addEventListener("click", () => {
    const card = state.approvals.shift();
    if (!card) return;
    invoke("resolve_approval", { id: card.id, decision: btn.dataset.decision });
    approvalGone();
  })
);

// Claude's own notification texts are long ("Claude needs your permission to use
// AskUserQuestion"): say it short, the pill already names the agent. Anything else as is
// (CSS cuts it to one line with "…" anyway).
function alertWords(msg) {
  const m = String(msg || "");
  const tool = /needs your permission to use\s+(.+)$/i.exec(m)?.[1]?.trim();
  if (tool) return tool === "AskUserQuestion" ? "asks a question" : tool === "Bash" ? "wants to run a command" : `wants to use ${tool}`;
  if (/waiting for your input|needs your (attention|input)/i.test(m)) return "waiting for you";
  if (/^has a question/i.test(m)) return "asks a question";
  return m;
}
// "Claude finished" / "Claude needs you" pops up for a few seconds.
listen("claude-alert", (a) => {
  if (!state.settings.claude_alerts) return;
  pushAgentAlert(agentAlert(a));
  if (a.kind === "done") companion.hop();
  render();
});

// ---------- Timer + stopwatch ----------
// Both keep running while you look at other tabs. Times are worked out from
// Date.now(), so they stay right even if the page is busy for a moment.
const clocks = {
  kind: "timer", // which one the Timer tab shows
  timer: { running: false, setMs: 5 * 60000, leftMs: 5 * 60000, endAt: 0 },
  stopwatch: { running: false, elapsedMs: 0, startAt: 0 },
};
const shownClock = () => clocks[clocks.kind];
// The one to show in the small pill: a running timer wins over a stopwatch.
function activeClock() {
  if (clocks.timer.running) return "timer";
  if (clocks.stopwatch.running) return "stopwatch";
  return null;
}
function timerLeft() {
  const t = clocks.timer;
  return t.running ? Math.max(0, t.endAt - Date.now()) : t.leftMs;
}
function stopwatchElapsed() {
  const s = clocks.stopwatch;
  return s.running ? Date.now() - s.startAt : s.elapsedMs;
}
// 65000 -> "01:05", 3725000 -> "1:02:05". Countdowns round up so "00:00"
// shows only when it's really over.
function clockText(ms, roundUp) {
  const total = roundUp ? Math.ceil(ms / 1000) : Math.floor(ms / 1000);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const sec = total % 60;
  const mm = String(m).padStart(2, "0");
  const ss = String(sec).padStart(2, "0");
  return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`;
}
const clockOf = (kind) => (kind === "timer" ? clockText(timerLeft(), true) : clockText(stopwatchElapsed()));

function renderClocks() {
  $(".tm-display").textContent = clockOf(clocks.kind);
  document.querySelectorAll("[data-kind]").forEach((b) =>
    b.classList.toggle("on", b.dataset.kind === clocks.kind)
  );
  const a = activeClock();
  if (a) $(".count-time").textContent = clockOf(a);
  // Both running: the pill shows the timer, the side bubble shows the stopwatch. Only next
  // to the small "counting" pill; it hides while the notch is open.
  const both = clocks.timer.running && clocks.stopwatch.running && lastMode === "counting";
  const side = $(".side-pill");
  side.classList.toggle("show", both);
  if (both) {
    side.style.setProperty("--x", SIZES.counting[0] / 2 + 6 + "px");
    $(".side-time").textContent = clockOf("stopwatch");
  }
}

function startPause() {
  unlockSound(); // a click is needed before the page may play sound
  if (clocks.kind === "timer") {
    const t = clocks.timer;
    if (t.running) {
      t.leftMs = Math.max(0, t.endAt - Date.now());
      t.running = false;
    } else {
      if (t.leftMs <= 0) t.leftMs = t.setMs;
      t.endAt = Date.now() + t.leftMs;
      t.running = true;
    }
  } else {
    const s = clocks.stopwatch;
    if (s.running) {
      s.elapsedMs = Date.now() - s.startAt;
      s.running = false;
    } else {
      s.startAt = Date.now() - s.elapsedMs;
      s.running = true;
    }
  }
  render();
}

function resetClock() {
  if (clocks.kind === "timer") {
    clocks.timer.running = false;
    clocks.timer.leftMs = clocks.timer.setMs;
  } else {
    clocks.stopwatch.running = false;
    clocks.stopwatch.elapsedMs = 0;
  }
  render();
}

// Preset: set the timer to N minutes (keeps running if it was).
function setPreset(min) {
  const t = clocks.timer;
  t.setMs = t.leftMs = min * 60000;
  if (t.running) t.endAt = Date.now() + t.leftMs;
  render();
}
function addMinutes(min) {
  const t = clocks.timer;
  if (t.running) t.endAt += min * 60000;
  else t.leftMs += min * 60000;
  render();
}

$(".tm-go").addEventListener("click", startPause);
$(".tm-reset").addEventListener("click", resetClock);
document.querySelectorAll("[data-kind]").forEach((b) =>
  b.addEventListener("click", () => {
    clocks.kind = b.dataset.kind;
    render();
  })
);
document.querySelectorAll("[data-preset]").forEach((b) =>
  b.addEventListener("click", () => setPreset(+b.dataset.preset))
);
document.querySelectorAll("[data-add]").forEach((b) =>
  b.addEventListener("click", () => addMinutes(+b.dataset.add))
);

// Tick 4x a second while something runs; catch the moment the timer ends.
setInterval(() => {
  const t = clocks.timer;
  if (t.running && Date.now() >= t.endAt) {
    t.running = false;
    t.leftMs = t.setMs; // ready to go again
    state.alert = { text: "Time's up", until: Date.now() + 12000, icon: "⏱" };
    companion.hop();
    ring();
    render();
    return;
  }
  if (activeClock()) renderClocks();
}, 250);

// A soft three-beep chime made in code (no sound file needed).
let audio = null;
function unlockSound() {
  try {
    audio = audio || new AudioContext();
    if (audio.state === "suspended") audio.resume();
  } catch (_) {
    /* no sound available: the pill still shows "Time's up" */
  }
}
function ring() {
  if (!audio) return;
  const now = audio.currentTime;
  for (let i = 0; i < 3; i++) {
    const t0 = now + i * 0.35;
    const osc = audio.createOscillator();
    const gain = audio.createGain();
    osc.type = "sine";
    osc.frequency.value = 880;
    gain.gain.setValueAtTime(0, t0);
    gain.gain.linearRampToValueAtTime(0.25, t0 + 0.02);
    gain.gain.exponentialRampToValueAtTime(0.001, t0 + 0.3);
    osc.connect(gain).connect(audio.destination);
    osc.start(t0);
    osc.stop(t0 + 0.32);
  }
}

// ---------- Convert tab (PDF + picture tools) ----------
// Rust does the work (src-tauri/src/pdf.rs). Here we only pick files,
// show progress and show the result. The tool list lives in src/tools.js.
const IMAGE_RE = /\.(jpe?g|png|webp|bmp|gif|tiff?)$/i;
const PDF_RE = /\.pdf$/i;
const toolById = Object.fromEntries(TOOLS.map((t) => [t.id, t]));
// The two extra buttons that open / close the "all tools" grid.
const MORE_BUTTONS = {
  more: { label: "More", title: "Show all tools",
    icon: '<circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/>' },
  less: { label: "Less", title: "Back to your 4 tools",
    icon: '<path d="M12 7l7 7-1.6 1.6L12 10.2l-5.4 5.4L5 14z"/>' },
};

// Can this tool use these files as they are?
function fits(tool, paths) {
  const t = toolById[tool];
  if (!t || !paths.length) return false;
  if (t.takes === "img") return paths.every((p) => IMAGE_RE.test(p));
  const pdfs = paths.every((p) => PDF_RE.test(p));
  if (t.takes === "pdfs") return pdfs && paths.length >= 2;
  return pdfs && paths.length === 1;
}

// Which buttons the Convert tab shows, and how tall the notch must be.
//  - files dropped: only the tools that fit them
//  - "More" open:   every tool + "Less"
//  - normally:      two rows of big buttons: the 4 tools chosen in Settings, then the next
//    ones from the list, + "More". 234px, so the page is not smaller than Shortcuts (232px),
//    where its "Convert" button sits at the bottom.
// Files dropped, up to 5 buttons: one row of big buttons (164px).
// Else more than 5: a grid of small tiles, 5 per row. Each row is 46px + 6px gap;
// 84px = tabs on top + status line + padding. Must match styles.css.
function toolLayout() {
  let ids;
  if (state.staged.length) ids = TOOLS.filter((t) => fits(t.id, state.staged)).map((t) => t.id);
  else if (state.toolsMore) ids = [...TOOLS.map((t) => t.id), "less"];
  else {
    const first = notchTools(state.settings.notch_tools);
    const rest = TOOLS.map((t) => t.id).filter((id) => !first.includes(id));
    return { ids: [...first, ...rest.slice(0, 9 - first.length), "more"], compact: false, twoRows: true, height: 234 };
  }
  const compact = ids.length > 5;
  const height = compact ? 84 + 52 * Math.ceil(ids.length / 5) : 164;
  return { ids, compact, height };
}

// Rebuild the buttons only when the list changes (keeps hover states calm).
let gridKey = "";
function buildToolGrid({ ids, compact, twoRows }) {
  const key = ids.join() + compact;
  if (key === gridKey) return;
  gridKey = key;
  const grid = $(".tool-grid");
  grid.classList.toggle("compact", compact);
  grid.classList.toggle("two-rows", !!twoRows);
  grid.innerHTML = ids.map((id) => {
    const t = toolById[id] || MORE_BUTTONS[id];
    return `<button data-tool="${id}" title="${escapeHtml(t.title)}">` +
      `<svg viewBox="0 0 24 24">${t.icon}</svg><span>${escapeHtml(t.label)}</span></button>`;
  }).join("");
}

buildShortcuts(state.settings.hidden_tabs);
document.querySelectorAll(".tabs [data-tab]").forEach((btn) =>
  btn.addEventListener("click", () => {
    state.tab = btn.dataset.tab;
    state.toolsMore = false;
    if (state.tab === "phone") startPhone();
    render();
  })
);

// ---------- Keyboard shortcuts (hotkeys.rs, Settings → Shortcuts) ----------
// Rust sends the action name. A tab action opens the notch on that tab for 8 s
// (clickable, like hovering); moving the mouse onto it and away closes it, and the
// same shortcut again closes it at once.
const HOTKEY_TABS = ["home", "media", "timer", "clip", "usage", "tools"];
let hotkeyTimer;
function hotkeyOpen() { return Date.now() < (state.hotkeyUntil || 0); }
listen("hotkey", (action) => {
  if (action === "playpause") return controlMedia("toggle");
  if (action === "snip") return takeShot("snip");
  if (!HOTKEY_TABS.includes(action)) return;
  clearTimeout(hotkeyTimer);
  if (hotkeyOpen() && state.tab === action) {
    state.hotkeyUntil = 0;
  } else {
    state.tab = action;
    state.toolsMore = false;
    state.hotkeyUntil = Date.now() + 8000;
    hotkeyTimer = setTimeout(render, 8050);
  }
  render();
});

// One click handler for the whole grid (its buttons are rebuilt often).
$(".tool-grid").addEventListener("click", (e) => {
  const id = e.target.closest("[data-tool]")?.dataset.tool;
  if (!id) return;
  if (MORE_BUTTONS[id]) {
    if (state.busy) return;
    state.toolsMore = id === "more";
    render();
    return;
  }
  runTool(id);
});

async function runTool(tool) {
  if (state.busy) return;
  // Letting go of dropped files can land as a "click" on the tool under the
  // mouse. Ignore clicks right after a drop so nothing starts by itself.
  if (Date.now() - state.dropAt < 700) return;
  // Files are waiting but don't fit this tool: its button is hidden anyway.
  if (state.staged.length && !fits(tool, state.staged)) return;
  state.busy = tool;
  state.busyWhat = state.staged.length === 1 ? baseName(state.staged[0])
    : state.staged.length ? `${state.staged.length} files` : "";
  state.result = null;
  render();
  try {
    // Use the dropped files if they fit this tool, otherwise ask for files.
    let paths = fits(tool, state.staged) ? state.staged : null;
    if (!paths) {
      // Picker open: say "pick files", no progress bar yet.
      state.picking = true;
      render();
      try {
        paths = (await invoke("pdf_pick", { tool })) || [];
      } finally {
        state.picking = false;
      }
      if (!paths.length) return; // cancelled
    }
    if (!state.busyWhat) state.busyWhat = paths.length === 1 ? baseName(paths[0]) : `${paths.length} files`;
    render();
    const r = await invoke("pdf_run", { tool, paths });
    state.staged = [];
    state.result = { ok: true, ...r };
    companion.hop();
    state.doneUntil = Date.now() + 5000; // keep it open to show the result
    // Mouse is away (it went to the file picker): say it in the small pill too.
    if (!state.hovering) {
      state.alert = { text: r.message, until: Date.now() + NOTE_MS, icon: "✓" };
    }
  } catch (err) {
    state.result = { ok: false, message: String(err) };
    state.doneUntil = Date.now() + 5000;
  } finally {
    state.busy = null;
    state.busyWhat = "";
    render();
  }
}

$(".ts-show").addEventListener("click", () => {
  if (state.result?.output) invoke("pdf_reveal", { path: state.result.output });
});
$(".ts-clear").addEventListener("click", () => {
  state.staged = [];
  state.result = null;
  render();
});

function renderTools() {
  const staged = state.staged;
  buildToolGrid(toolLayout());
  document.querySelectorAll("[data-tool]").forEach((btn) => {
    const t = btn.dataset.tool;
    const ok = fits(t, staged);
    btn.classList.toggle("fits", staged.length > 0 && ok);
    btn.classList.toggle("dim", staged.length > 0 && !ok);
    btn.classList.toggle("busy", state.busy === t);
  });

  const box = $(".tool-status");
  const r = state.result;
  let icon = "", html, canShow = false, canClear = false;
  if (state.picking) {
    const name = toolById[state.busy]?.label || "";
    html = `Pick files for <b>${escapeHtml(name)}</b> in the window that opened`;
  } else if (state.busy) {
    const what = state.busyWhat ? ` <b>${escapeHtml(state.busyWhat)}</b>` : "";
    html = escapeHtml(toolById[state.busy]?.busy || "Working…").replace(/…$/, "") + what + "…";
  } else if (state.dragging) {
    html = "Drop to add";
  } else if (staged.length) {
    const what = staged.length === 1 ? baseName(staged[0]) : `${staged.length} files`;
    html = `What should I do with <b>${escapeHtml(what)}</b>?`;
    canClear = true;
  } else if (r && r.ok) {
    icon = "✓";
    html = `<b>${escapeHtml(r.message)}</b>${r.detail ? " · " + escapeHtml(r.detail) : ""}`;
    canShow = !!r.output;
    canClear = true;
  } else if (r) {
    icon = "!";
    html = escapeHtml(r.message);
    canClear = true;
  } else {
    html = "Drop PDFs or pictures here, or pick a tool";
  }
  box.querySelector(".ts-icon").textContent = icon;
  box.querySelector(".ts-clear").textContent = staged.length && !state.busy ? "Cancel" : "✕";
  box.querySelector(".ts-text").innerHTML = html;
  box.classList.toggle("ok", !!(r && r.ok) && !staged.length && !state.busy);
  box.classList.toggle("err", !!(r && !r.ok) && !staged.length && !state.busy);
  box.classList.toggle("can-show", canShow);
  box.classList.toggle("can-clear", canClear);
}

// Files dragged from Explorer. Tauri sends these window events with the paths.
listen("tauri://drag-enter", () => {
  if (draggingOut) return;
  const modeBeforeDrop = mode();
  state.dragging = true;
  if (modeBeforeDrop !== "tools") state.tab = "clip";
  render();
});
listen("tauri://drag-leave", () => {
  state.dragging = false;
  render();
});
listen("tauri://drag-drop", (p) => {
  state.dragging = false;
  if (draggingOut) return;
  state.dropAt = Date.now();
  if (state.tab !== "tools" || (!state.hovering && !state.staged.length && !state.busy)) {
    state.tab = "clip";
    parkFiles(p?.paths || []);
    return;
  }
  const paths = (p?.paths || []).filter((f) => PDF_RE.test(f) || IMAGE_RE.test(f));
  state.result = null;
  if (paths.length) {
    // A mix of pictures and PDFs fits no tool; keep whichever kind came first.
    const pdfFirst = PDF_RE.test(paths[0]);
    state.staged = paths.filter((f) => PDF_RE.test(f) === pdfFirst);
  } else {
    state.result = { ok: false, message: "Only PDFs and pictures work here" };
  }
  render();
});

// ---------- Clip tab: screenshots + clipboard history ----------
// Rust watches the clipboard (src-tauri/src/clip.rs) and takes the
// screenshots (src-tauri/src/shot.rs). Here we only show and click.
listen("clipboard", (items) => {
  state.clips = items || [];
  render();
});
invoke("clip_list").then((items) => {
  if (items) {
    state.clips = items;
    render();
  }
});

function renderCapture() {
  const st = $(".shot-status");
  const r = state.shot;
  let html = "Save a screenshot, select an area or record video";
  if (state.shotBusy) html = "Taking screenshot…";
  else if (r && r.ok) html = `<b>${escapeHtml(r.message)}</b>${r.detail ? " · " + escapeHtml(r.detail) : ""}`;
  else if (r) html = "! " + escapeHtml(r.message);
  st.querySelector(".ss-text").innerHTML = html;
  st.classList.toggle("can-show", !!(r && r.output) && !state.shotBusy);
  document.querySelector('[data-shot="full"]').classList.toggle("busy", state.shotBusy);
}

// "2026-12-14 15.30.12" in local time (Windows file names can't have ":").
function stamp() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}.${p(d.getMinutes())}.${p(d.getSeconds())}`;
}

async function takeShot(kind) {
  if (state.shotBusy) return;
  if (kind === "snip" || kind === "record") {
    const record = kind === "record";
    try {
      // Both open Windows' own Snipping Tool overlay (shot.rs); record = video mode.
      await invoke("screenshot_snip", { record });
      state.shot = record
        ? { ok: true, message: "Drag a box, then Start", detail: "Snipping Tool saves the video" }
        : { ok: true, message: "Drag a box", detail: "the snip is copied to your clipboard" };
    } catch (err) {
      state.shot = { ok: false, message: String(err) };
    }
    render();
    return;
  }
  state.shotBusy = true;
  state.shot = null;
  render();
  try {
    const r = await invoke("screenshot_full", { stamp: stamp() });
    state.shot = { ok: true, ...r };
    if (!state.hovering) state.alert = { text: r.message, until: Date.now() + NOTE_MS, icon: "✓" };
  } catch (err) {
    state.shot = { ok: false, message: String(err) };
  } finally {
    state.shotBusy = false;
    render();
  }
}
document.querySelectorAll("[data-shot]").forEach((b) =>
  b.addEventListener("click", () => takeShot(b.dataset.shot))
);
$(".ss-show").addEventListener("click", () => {
  if (state.shot?.output) invoke("pdf_reveal", { path: state.shot.output });
});

// ---------- Timer tab: to-do list ----------
// Saved in localStorage (WebView2 keeps it between restarts). Newest on top,
// finished ones sink to the bottom. Max 50 so it never grows forever.
const TASKS_KEY = "notchy.tasks";
let tasks = [];
try { tasks = JSON.parse(localStorage.getItem(TASKS_KEY)) || []; } catch { tasks = []; }
function saveTasks() {
  try { localStorage.setItem(TASKS_KEY, JSON.stringify(tasks)); } catch {}
  renderTasks();
}
function renderTasks() {
  const list = $(".task-list");
  if (!tasks.length) { list.innerHTML = '<div class="task-empty">Nothing to do. Nice.</div>'; return; }
  const sorted = [...tasks.filter((t) => !t.done), ...tasks.filter((t) => t.done)];
  list.innerHTML = sorted.map((t) => `<div class="task${t.done ? " done" : ""}" data-id="${t.id}">
    <button class="task-check" title="${t.done ? "Not done" : "Done"}"><svg viewBox="0 0 12 12"><path d="M2 6.5l2.5 2.5L10 3"/></svg></button>
    <span class="task-text">${escapeHtml(t.text)}</span>
    <button class="task-del" title="Remove">×</button></div>`).join("");
}
// Typing: the notch window normally can't take the keyboard (so clicks never
// steal focus from your app). Clicking a text box asks Rust to allow it
// (guard.rs set_typing); leaving the box (click elsewhere, Esc) gives it back.
// The notch stays open while you type. Also used by Home's notepad (home.js).
function startTyping(el) {
  typedAt = Date.now();
  typedDone = false;
  if (state.typing) return;
  state.typing = true;
  invoke("set_typing", { on: true }).finally(() => el.focus());
  render();
}
function stopTyping() {
  if (!state.typing) return;
  state.typing = false;
  invoke("set_typing", { on: false });
  render();
}
// Mouse gone from the notch while a box has the keyboard: don't stay open for ever (owner's
// bug: after adding a task the notch sat open until you clicked somewhere else).
//  - task just added (Enter), then the mouse leaves: closes right away, like any other page
//  - nothing typed for 3 s: closes. Half-written text gets 10 s, and it's still there next time.
let mouseInside = false, typedAt = 0, typedDone = false, awayTimer = 0;
function letGoWhenAway(justLeft) {
  clearTimeout(awayTimer);
  if (!state.typing || mouseInside) return;
  const box = document.activeElement;
  // (The notepad saves every key, so its text is never "half-written".)
  const draft = !!box?.value?.trim() && !box.matches(".wn-text");
  const wait = justLeft && typedDone ? 0 : (draft ? 10000 : 3000) - (Date.now() - typedAt);
  awayTimer = setTimeout(() => {
    if (!state.typing || mouseInside) return;
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    stopTyping(); // in case the box had already lost the focus
  }, Math.max(0, wait));
}
document.addEventListener("input", () => {
  typedAt = Date.now();
  typedDone = false;
  letGoWhenAway(false);
}, true);
// You clicked into another app while a box had the keyboard: end typing, so the notch
// doesn't stay stuck open (owner's bug: it stayed open while Claude's question waited).
window.addEventListener("blur", () => {
  if (state.typing && document.activeElement instanceof HTMLElement) document.activeElement.blur();
});
for (const input of document.querySelectorAll(".task-input, .clip-bar input")) {
  input.addEventListener("pointerdown", () => startTyping(input));
  input.addEventListener("blur", stopTyping);
  input.addEventListener("keydown", (e) => { if (e.key === "Escape") input.blur(); });
}

$(".task-add").addEventListener("submit", (e) => {
  e.preventDefault();
  const text = $(".task-input").value.trim();
  if (!text) return;
  tasks.unshift({ id: Date.now(), text, done: false });
  tasks = tasks.slice(0, 50);
  $(".task-input").value = "";
  saveTasks();
  typedAt = Date.now();
  typedDone = true; // the box keeps the keyboard, so you can add the next one straight away
  letGoWhenAway(false);
});
// A coding agent added to-dos with Pipnotch's MCP tool add_tasks (mcp.rs): newest on top,
// with a short "Claude added 2 to-dos" pop-up.
listen("add-tasks", ({ titles, agent }) => {
  if (!titles?.length) return;
  titles.slice().reverse().forEach((text, i) => tasks.unshift({ id: Date.now() + i, text, done: false }));
  tasks = tasks.slice(0, 50);
  saveTasks();
  state.alert = { text: `${agent || "Agent"} added ${titles.length} to-do${titles.length > 1 ? "s" : ""}`, until: Date.now() + 4000, icon: "✓" };
  render();
});
$(".task-list").addEventListener("click", (e) => {
  const row = e.target.closest(".task");
  if (!row) return;
  const id = Number(row.dataset.id);
  if (e.target.closest(".task-del")) tasks = tasks.filter((t) => t.id !== id);
  else if (e.target.closest(".task-check")) tasks.forEach((t) => { if (t.id === id) t.done = !t.done; });
  else return;
  saveTasks();
});
renderTasks();

// ---------- AI usage tab ----------
// Rust (src-tauri/src/usage.rs) reads the Claude Code / Codex / OpenCode log
// files and returns { now, tools: [{ id, name, found, meters, block_tokens,
// week_tokens, week_cost, last_active }] }. We ask when the tab is showing
// and the numbers are more than a minute old.
// `again`: fresh Claude limits arrived while a read was still running; read once more after it.
const usage = { data: null, at: 0, loading: false, again: false, drawnAt: -1, drewAt: 0,
  // Per account ("claude"/"codex"): what the last Connect click is doing, so a redraw
  // keeps it. {kind: "wait"|"offer"|"dl"|"window"|"failed", text, mb?, pct?}. Cleared when the sign-in works.
  conn: {} };
setInterval(() => lastMode === "usage" && render(), 30000); // keep "resets in" fresh

function loadUsage() {
  if (usage.loading) { usage.again = true; return; }
  usage.loading = true;
  usage.again = false;
  invoke("usage_read")
    .then((d) => { if (d) usage.data = d; })
    .finally(() => {
      usage.loading = false;
      usage.at = Date.now();
      // The online Claude check can finish WHILE the logs are still being read: read again
      // so its fresh limits aren't lost.
      if (usage.again) { usage.at = 0; loadUsage(); }
      maybeNudgeConnect();
      render();
    });
}

// 1234567 -> "1.2M", 45200 -> "45K"
function shortNum(n) {
  if (n >= 1e9) return (n / 1e9).toFixed(1) + "B";
  if (n >= 1e6) return (n / 1e6).toFixed(1) + "M";
  if (n >= 1e3) return Math.round(n / 1e3) + "K";
  return String(n);
}
// seconds -> "2h 10m" / "3d 4h" / "12m"
function shortTime(s) {
  s = Math.max(0, Math.round(s));
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.floor((s % 3600) / 60);
  if (d) return `${d}d ${h}h`;
  if (h) return `${h}h ${m}m`;
  return `${Math.max(m, 1)}m`;
}

// Tiny pixel "buddies": one per tool, plus a ghost for "nothing found".
// Each is a 12x12 grid; every letter is a colour from PIX, "." is empty.
// "K" = eye pixels: same black, but grouped so CSS can make them blink.
// Drawn as an SVG of little squares so it stays sharp at any size.
const PIX = { o: "#f0a884", d: "#c4683f", b: "#8fb8ff", n: "#4f74b8", g: "#a6e3a1", e: "#5ea85a",
  w: "#f4f4f6", k: "#111114", K: "#111114", y: "#ffd25a", p: "#ff9fb8", l: "#cfe0ff" };
const BUDDIES = {
  claude: [ // little fox
    ".o........o.", ".oo......oo.", ".odo....odo.", ".oooooooooo.",
    "oooooooooooo", "ooKooooooKoo", "oooowwwwoooo", ".oowwkkwwoo.",
    "..owwwwwwo..", "...oooooo...", "...oo..oo...", "...dd..dd..."],
  codex: [ // round owl
    ".n........n.", ".nb......bn.", ".bbbbbbbbbb.", "bwwwbbbbwwwb",
    "bwKwbbbbwKwb", "bwwwbyybwwwb", ".bbbbyybbbb.", ".bllllllllb.",
    ".blllllllllb", ".bllllllllb.", "..bbbbbbbb..", "...yy..yy..."],
  opencode: [ // happy frog
    ".www....www.", "wKKw....wKKw", "wwKw....wKww", "gggggggggggg",
    "gggggggggggg", "gpgggggggpgg", "ggkggggggkgg", "gggkkkkkkggg",
    ".gggggggggg.", ".eggggggge..", "ee.gg..gg.ee", "............"],
  none: [ // sleepy ghost
    "....wwww....", "..wwwwwwww..", ".wwwwwwwwww.", ".wwKwwwwKww.",
    "wwwKwwwwKwww", "wwpwwwwwwpww", "wwwwwkkwwwww", "wwwwwwwwwwww",
    "wwwwwwwwwwww", "wwwwwwwwwwww", "ww.ww..ww.ww", "w...w..w...w"],
};
function buddySvg(id, cls = "us-buddy") {
  const rows = BUDDIES[id] || BUDDIES.none;
  let r = "", eyes = "";
  rows.forEach((row, y) => [...row].forEach((c, x) => {
    const px = `<rect x="${x}" y="${y}" width="1.02" height="1.02" fill="${PIX[c]}"/>`;
    if (c === "K") eyes += px;
    else if (PIX[c]) r += px;
  }));
  // Outer <span> moves (idle animation per buddy, see .us-buddy in styles.css),
  // the eyes blink on their own timer.
  return `<span class="${cls}" data-b="${id}"><svg viewBox="0 0 12 12" shape-rendering="crispEdges" aria-hidden="true">${r}<g class="eye">${eyes}</g></svg></span>`;
}

// Claude Code's status line just sent fresh REAL limits (approvals.rs /statusline):
// re-read now if the tab is open, otherwise on the next open.
listen("claude-limits", () => {
  usage.at = 0;
  // Also re-read while the first automatic checks are still running (startup), so the
  // "connect" dot on the tab and the setup screen know the real answer.
  if (lastMode === "usage" || usage.loading || !usageSettled()) loadUsage();
});

// A sign-in finished (Claude or Codex, browser or the in-app window; cli_login.rs):
// say so in the notch, so you know it worked without opening the tab.
// Payload {who: "claude"|"codex", ok: true when the live limits came through}.
listen("account-connected", (p) => {
  if (p && p.who) delete usage.conn[p.who];
  usage.at = 0;
  loadUsage();
  const name = p && p.who === "codex" ? "Codex" : "Claude";
  state.alert = p && p.ok
    ? { text: `${name} connected · live limits on`, until: Date.now() + 4000, icon: "✓" }
    : { text: `${name} signed in · couldn't read limits yet`, until: Date.now() + 4000, icon: "!" };
  render();
});

// A sign-in did NOT work (console closed, failed or timed out; cli_login.rs). Show why on
// the account's row with a "Try again" button, and briefly in the notch.
listen("account-connect-failed", (p) => {
  if (!p || !p.who) return;
  usage.conn[p.who] = { kind: "failed", text: p.text || "Sign-in didn't finish" };
  usage.drawnAt = -1;
  state.alert = { text: p.text || "Sign-in didn't finish", until: Date.now() + 5000, icon: "!" };
  render();
});

// The official Codex CLI is downloading (codex_setup.rs): {who, pct} (-1 = unknown).
// (Claude has no download: without Claude Code it signs in with the email window.)
listen("cli-download", (p) => {
  if (!p || !p.who) return;
  const c = usage.conn[p.who];
  if (!c || c.kind !== "dl") return;
  c.pct = p.pct;
  c.text = p.pct >= 100 ? "Checking the download…"
    : `Downloading Codex's official sign-in tool${p.pct >= 0 ? ` · ${p.pct}%` : "…"}`;
  usage.drawnAt = -1;
  render();
});

// ---------- Connecting accounts (live % for Claude + Codex) ----------
// Order: 1) try the automatic way first (Claude app login on this PC,
// Codex's own auth.json); 2) only if that fails, ask the user to connect.
// Each account tool on this PC gets one of: "live", "checking", "connect", "offline".
function connState(t, d) {
  if (t.id === "claude") {
    if (d.login === "desktop" || d.login === "ok") return "live";
    return d.login ? "connect" : "checking"; // "" = first check still running
  }
  if (t.id === "codex") {
    const c = d.codex_login;
    if (c === "live") return "live";
    if (c === "failed") return "offline"; // network hiccup: signing in won't help
    return c ? "connect" : "checking";
  }
  return null; // OpenCode: no account limits to connect
}
// Claude + Codex rows that are on this PC.
function usageAccounts() {
  const d = usage.data;
  if (!d) return [];
  return d.tools.filter((t) => t.found && connState(t, d)).map((t) => ({ t, st: connState(t, d) }));
}
// Have the automatic checks answered for every account on this PC?
function usageSettled() {
  return !!usage.data && usageAccounts().every((a) => a.st !== "checking");
}
// The "connect your accounts" screen shows (instead of the bars) while NO account is live
// yet, until the user picks "Use estimates". One live account = show its bars; the other
// one keeps a small Connect button on its row (it must never hide numbers we have).
const SETUP_SKIP = "notchy.connectSkipped";
function usageSetup() {
  const acc = usageAccounts();
  if (!acc.some((a) => a.st === "connect") || acc.some((a) => a.st === "live")) return null;
  if (localStorage.getItem(SETUP_SKIP) === "1") return null;
  return acc;
}
// Small dot on the AI usage tab icon while the setup screen waits there.
function usageNeedsDot() {
  return !!state.settings.limits_ok && !!usageSetup();
}
// What the status line under an account says on the setup screen.
function connText(t, st, d) {
  if (st === "live") return "Connected · live %";
  if (usage.conn[t.id]) return usage.conn[t.id].text;
  if (st === "checking") return "Checking automatically…";
  if (st === "offline") return "Couldn't reach OpenAI · will retry";
  // "locked" (the Claude app holds its cookie file) is only a silent bonus path: no special text.
  if (t.id === "claude") return { expired: "Login expired",
    failed: "Couldn't check automatically" }[d.login] || "Not connected yet";
  return d.codex_login === "expired" ? "Login expired" : "Not signed in yet";
}
function connButton(t, st, d) {
  if (st !== "connect") return "";
  // After a click: waiting, "tool not found" (Get it / email window) or "Try again".
  const c = usage.conn[t.id];
  const name = t.id === "claude" ? "Claude Code" : "Codex";
  if (c && c.kind === "wait") return `<button class="us-link" disabled title="${escapeHtml(c.text)}">Waiting…</button>`;
  // Claude without Claude Code (e.g. only the Microsoft Store app): "Sign in" = Pipnotch's
  // small email sign-in window (claude_connect.rs). No big download.
  if (c && c.kind === "email") {
    return `<button class="us-link" data-email title="Opens a small Pipnotch window at claude.ai: type your email, then the code you get. Google sign-in needs Claude Code.">Sign in</button>`;
  }
  // Codex not on this PC: offer OpenAI's OFFICIAL Codex CLI (codex_setup.rs; it's also what
  // "Approve in Codex" needs). Size is shown first; nothing downloads before the click.
  if (c && c.kind === "offer") {
    if (c.page) return `<button class="us-link" data-get="${t.id}" title="Opens OpenAI's official Codex page in your browser">Get Codex</button>`;
    return `<button class="us-link" data-get="${t.id}" title="Downloads the official Codex CLI from OpenAI (GitHub), checks it, then opens your browser">Download${c.mb ? ` · ${c.mb} MB` : ""}</button>`;
  }
  if (c && c.kind === "dl") return `<button class="us-link" disabled title="${escapeHtml(c.text)}">${c.pct >= 0 && c.pct < 100 ? c.pct + "%" : "Wait…"}</button>`;
  // Email window open: clicking again brings it back (or reopens it if you closed it).
  if (c && c.kind === "window") return `<button class="us-link alt" data-email title="${escapeHtml(c.text)}">Open window</button>`;
  if (c && c.kind === "failed") return `<button class="us-link" data-connect="${t.id}" title="${escapeHtml(c.text)}">Try again</button>`;
  const again = (t.id === "claude" && d.login === "expired") || (t.id === "codex" && d.codex_login === "expired");
  // Claude: Claude Code's browser sign-in when installed, else a small sign-in window.
  const tip = t.id === "claude" ? "Opens your browser to sign in to Claude" : "Opens your browser to sign in to Codex";
  return `<button class="us-link" data-connect="${t.id}" title="${tip}">${again ? "Reconnect" : "Connect"}</button>`;
}

// One click handler for every Connect button (setup screen, rows) + "Use estimates".
$(".view.usage").addEventListener("click", async (e) => {
  if (e.target.closest(".us-skip")) {
    localStorage.setItem(SETUP_SKIP, "1");
    usage.drawnAt = -1;
    render();
    return;
  }
  // Codex "Download · N MB": fetch the official CLI, check it, then its browser sign-in starts
  // (Rust emits cli-download progress, then account-connected / -failed like normal).
  const g = e.target.closest("[data-get]");
  if (g) {
    const who = g.dataset.get;
    if (!usage.conn[who]?.page) showConn(who, "dl", "Downloading Codex's official sign-in tool…");
    usage.conn[who].pct = -1;
    try {
      await invoke("codex_download");
      showConn(who, "wait", "Finish in your browser (the black window has the link too)");
    } catch (err) {
      showConn(who, "failed", String(err));
    }
    return;
  }
  // Claude without Claude Code: Pipnotch's small email sign-in window. Every failure ends in
  // "Try again" with a reason: the window can't be made (Err), the user closes it or 1 h
  // passes (Rust emits account-connect-failed), or opening hangs (20 s guard below).
  const em = e.target.closest("[data-email]");
  if (em) {
    em.disabled = true;
    em.textContent = "Opening…";
    try {
      await Promise.race([
        invoke("claude_connect_window"),
        new Promise((_, no) => setTimeout(() => no("The sign-in window didn't open"), 20000)),
      ]);
      showConn("claude", "window", "Sign in in the Pipnotch window: email, then type the code");
    } catch (err) {
      showConn("claude", "failed", String(err));
    }
    return;
  }
  const b = e.target.closest("[data-connect]");
  if (!b) return;
  const who = b.dataset.connect;
  b.disabled = true;
  b.textContent = "Opening…";
  try {
    // "browser" = the tool's own login started (console + your normal browser);
    // "nocli" = no command-line tool (even outside PATH).
    const where = await invoke(who === "claude" ? "claude_connect" : "codex_connect");
    if (where === "connected") {
      // The sign-in saved on this PC already works: "account-connected" does the rest.
      delete usage.conn[who];
    } else if (where === "nocli" && who === "claude") {
      // Claude: email sign-in window (button "Sign in"); no download.
      showConn("claude", "email", CLAUDE_EMAIL_TEXT);
    } else if (where === "nocli") {
      // Codex: ask GitHub how big the official CLI is (no download yet).
      const offer = await invoke("codex_offer");
      // Store version: no download by Pipnotch, only a button to OpenAI's page.
      showConn(who, "offer", offer.page ? "Codex isn't on this PC" : "Needs its sign-in tool (once)");
      usage.conn[who].mb = offer.size_mb;
      usage.conn[who].page = offer.page;
      usage.drawnAt = -1;
      render();
    } else {
      showConn(who, "wait", "Finish in your browser (the black window has the link too)");
    }
  } catch (err) {
    // The console couldn't even start: say why, with Try again.
    showConn(who, "failed", String(err));
  }
});
// Status line under Claude when Claude Code isn't on this PC (button "Sign in").
const CLAUDE_EMAIL_TEXT = "Sign in with your email code (Google sign-in needs Claude Code)";
// Remember what Connect is doing for this account and redraw the tab.
function showConn(who, kind, text) {
  usage.conn[who] = { kind, text };
  usage.drawnAt = -1;
  render();
}

// First start: ask from the beginning. Read once a few seconds after launch (after the
// automatic login checks), so the tab dot + a one-time hint can appear without opening it.
setTimeout(() => { if (!usage.data && !demo) loadUsage(); }, 6000);
const NUDGED = "notchy.connectNudged";
function maybeNudgeConnect() {
  // Said "Not now" (or not asked yet): don't push the AI usage tab.
  if (!state.settings.limits_ok) return;
  if (demo || localStorage.getItem(NUDGED) || !usageSettled() || !usageNeedsDot()) return;
  if (localStorage.getItem(SETUP_SKIP) === "1") return;
  localStorage.setItem(NUDGED, "1");
  const names = usageAccounts().filter((a) => a.st === "connect").map((a) => (a.t.id === "claude" ? "Claude" : "Codex"));
  state.alert = { text: `Connect ${names.join(" & ")} for live limits · AI usage tab`, until: Date.now() + 7000, icon: "◔" };
  render();
}

// One bar row: label, bar (width set later from data-w, so it can animate), value.
function meterHtml(cls, tip, label, pct, val) {
  return `<div class="us-meter${cls}" title="${escapeHtml(tip)}">
    <span class="us-lbl">${escapeHtml(label)}</span>
    <div class="us-bar"><i data-w="${pct}"></i></div>
    <span class="us-val">${val}</span></div>`;
}
let wasUsage = false;
function renderUsage(m) {
  const showing = m === "usage";
  if (showing && !usage.loading && Date.now() - usage.at > 60000) loadUsage();
  // Bars grow from 0 each time the tab opens (the "fill up" animation).
  const opened = showing && !wasUsage;
  wasUsage = showing;
  $(".tabs [data-tab='usage']").classList.toggle("needs", usageNeedsDot());
  if (!showing || !usage.data) {
    if (!usage.data) $(".us-list").innerHTML = '<div class="us-none">Reading logs…</div>';
    return;
  }
  // render() runs often (clock ticks, hover); only redraw the rows when the
  // tab just opened, new numbers came in, or every 30 s for the countdowns.
  const fresh = usage.drawnAt !== usage.at;
  if (!opened && !fresh && Date.now() - usage.drewAt < 30000) return;
  usage.drewAt = Date.now();
  $(".us-list").classList.toggle("anim", opened);
  const d = usage.data;
  // Setup screen: "See your real limits" with a Connect button per account
  // (only shown when the automatic way failed; see usageSetup()).
  const setup = usageSetup();
  $(".view.usage").classList.toggle("setup", !!setup);
  if (setup) {
    // Claude without Claude Code: say the token numbers already work; sign-in only adds limits.
    const sub = usage.conn.claude && usage.conn.claude.kind === "email"
      ? "Token numbers already work from this PC's logs · sign-in only adds live limits"
      : "Live % from your accounts: counts this PC, web and cloud";
    $(".us-list").innerHTML = `<div class="us-head"><b>See your real limits</b>
        <span>${sub}</span></div>` +
      setup.map(({ t, st }) => `<div class="us-row us-crow ${st}" data-id="${escapeHtml(t.id)}">
        <div class="us-who">${buddySvg(t.id)}<div class="us-txt">
          <div class="us-name">${t.id === "claude" ? "Claude" : "Codex"}${st === "live" ? '<span class="us-tag">live</span>' : ""}</div>
          <div class="us-sub">${escapeHtml(connText(t, st, d))}</div></div></div>
        <div class="us-act">${connButton(t, st, d)}</div></div>`).join("");
    $(".us-foot").innerHTML = `<button class="us-skip">Use estimates for now</button> · your login stays on this PC`;
    usage.drawnAt = usage.at;
    return;
  }
  // Footer: where the numbers come from.
  const accs = usageAccounts();
  $(".us-foot").textContent = accs.some((a) => a.st === "live")
    ? "Live % from your accounts · updates every 2 min"
    : accs.some((a) => a.st === "checking") ? "Checking your logins…" : "Estimates from logs on this PC";
  const passed = (Date.now() - usage.at) / 1000; // time since Rust measured
  const nowSec = d.now + passed;
  // Only tools that are actually installed get a row. If none are, show
  // one friendly "nothing here" card with the ghost instead of three grey rows.
  const found = d.tools.filter((t) => t.found);
  if (!found.length) {
    $(".us-list").innerHTML = `<div class="us-empty">${buddySvg("none", "us-ghost")}
      <div><div class="us-name">No AI coding tools found</div>
      <div class="us-sub">Install Claude Code, Codex or OpenCode and they'll show up here.</div></div></div>`;
    usage.drawnAt = usage.at;
    return;
  }
  $(".us-list").innerHTML = found
    .map((t) => {
      const live = t.last_active && nowSec - t.last_active < 180;
      let sub;
      if (!t.week_tokens) sub = connState(t, d) === "connect" ? "Not signed in" : "No use in the last 7 days"; // (short: a button sits next to it)
      else {
        sub = `${shortNum(t.week_tokens)} tokens · 7d`;
        if (t.week_cost) sub += ` · $${t.week_cost.toFixed(2)}`;
      }
      let meters = t.meters
        .map((mt) => {
          let pct = Math.max(0, Math.min(100, mt.pct));
          const left = mt.resets_in != null ? mt.resets_in - passed : null;
          // Claude with little history (usage.rs "kind"):
          //  "time": bar = how much of the 5h window has passed, + time left
          //  "learning": week bar, empty, needs 2 weeks of logs
          if (mt.kind === "time" || mt.kind === "learning") {
            if (mt.kind === "time") pct = left > 0 ? Math.min(100, 100 - (left / 18000) * 100) : 0;
            const val = mt.kind === "time"
              ? (left > 0 ? `<b>${shortNum(mt.tokens)}</b> · ${shortTime(left)}` : "idle")
              : `<b>${shortNum(mt.tokens)}</b> · learning`;
            const tip = mt.kind === "time"
              ? "How much of this 5-hour window has passed. A % estimate shows after a few sessions."
              : "This week's tokens. A % estimate shows after 2 weeks of history.";
            return meterHtml(" " + mt.kind, tip, mt.label, pct, val);
          }
          // Our own estimate (Claude) is marked with "~" and a tip.
          const val = mt.real ? `<b>${Math.round(pct)}%</b>` : `<b>~${Math.round(pct)}%</b>`;
          const when = left != null && left > 0 ? ` · ${shortTime(left)}` : "";
          const cls = (mt.real ? "" : " guess") + (mt.real && pct >= 90 ? " full" : mt.real && pct >= 75 ? " warn" : "");
          const tip = mt.real
            ? `Used ${pct.toFixed(1)}% of the ${mt.label} limit` + (when ? `, resets in ${shortTime(left)}` : "")
            : (mt.label === "week" ? "Estimate: last 7 days compared with your busiest earlier week" : "Estimate: this 5-hour block compared with your busiest earlier block");
          return meterHtml(cls, tip, mt.label, pct, val + when);
        })
        .join("");
      if (!meters) {
        // No bar to show. Claude Code: too little history to guess the limit
        // yet (usage.rs MIN_PAST), so show this block's tokens + reset time.
        // OpenCode: no limits on disk, show what was used recently instead.
        let txt = t.block_tokens ? shortNum(t.block_tokens) + " tokens in the last 5h" : "No limits reported";
        if (t.id === "claude") {
          const left = t.block_resets_in != null ? t.block_resets_in - passed : 0;
          txt = t.block_tokens
            ? `${shortNum(t.block_tokens)} tokens this 5h` + (left > 0 ? ` · ${shortTime(left)} left` : "")
            : "Idle";
        }
        // Connect was clicked on this row: say how it's going (the button alone doesn't).
        if (usage.conn[t.id]?.text && connState(t, d) === "connect") txt = usage.conn[t.id].text;
        const hint = t.id === "claude" ? `<div class="us-hint">Learning your limit after a few sessions…</div>` : "";
        meters = `<div class="us-none" title="Claude doesn't save its real limit on your PC. After a few sessions Pipnotch can estimate it.">${escapeHtml(txt)}${hint}</div>`;
      }
      // Is this tool's % coming live from its account (covers PC + cloud + web + phone)?
      // Claude: the login check (footer has its Connect button). Codex: codex_login.rs.
      const st = connState(t, d);
      let tag = "";
      if (st === "live") tag = `<span class="us-tag" title="Live % from your account: counts this PC, web and cloud">live</span>`;
      else if (st === "offline") tag = `<span class="us-tag off" title="Couldn't reach OpenAI just now, trying again soon">offline</span>`;
      // Connect button goes on the 2nd line (the name line is too narrow for it).
      const btn = st === "connect" ? connButton(t, st, d) : "";
      return `<div class="us-row${live ? " live" : ""}" data-id="${escapeHtml(t.id)}">
        <div class="us-who">${buddySvg(t.id)}<div class="us-txt"><div class="us-name"><span class="us-dot"></span>${escapeHtml(t.name)}${tag}</div>
        <div class="us-sub">${btn}${escapeHtml(sub)}</div></div></div>
        <div class="us-meters">${meters}</div></div>`;
    })
    .join("");
  // Set bar widths after the rows exist so the width transition plays.
  const bars = document.querySelectorAll(".us-bar i");
  const fill = () => bars.forEach((b) => (b.style.width = b.dataset.w + "%"));
  if (opened || fresh) requestAnimationFrame(() => requestAnimationFrame(fill));
  else bars.forEach((b) => { b.style.transition = "none"; fill(); });
  usage.drawnAt = usage.at;
}

// ---------- Phone tab: send files/text from a phone ----------
// The receiver (src-tauri/src/phone.rs) starts the first time this tab opens.
let phoneStarting = false;
let renderedQr = null, renderedList = null; // what renderPhone() last drew
async function startPhone() {
  if (phoneStarting || (state.phone && !state.phone.error)) return;
  phoneStarting = true;
  try {
    state.phone = await invoke("phone_start");
  } catch (err) {
    state.phone = { error: String(err) };
  } finally {
    phoneStarting = false;
    render();
  }
}

listen("phone-received", (r) => {
  state.received = [r, ...state.received].slice(0, 20);
  const text = r.kind === "text" ? "Text from phone copied" : `Got ${r.name}`;
  state.alert = { text, until: Date.now() + NOTE_MS, icon: "📱" };
  render();
});

function renderPhone() {
  const qr = $(".qr");
  const p = state.phone;
  if (renderedQr !== p) {
    renderedQr = p;
    qr.classList.toggle("err", !!p?.error);
    if (!p) qr.textContent = "Starting…";
    else if (p.error) qr.textContent = p.error;
    else qr.innerHTML = p.qr; // an <svg> made by Rust from our own address
  }
  // The tray: one row per thing received. Rebuilt only when the list changes.
  const tray = $(".ph-tray");
  tray.classList.toggle("has-items", state.received.length > 0);
  if (renderedList !== state.received) {
    renderedList = state.received;
    $(".ph-list").innerHTML = state.received
      .map((r, i) => {
        const isText = r.kind === "text";
        // Badge: file extension (JPG, PDF…) or "Aa" for text.
        const ext = isText ? "Aa" : (r.name?.split(".").pop() || "").slice(0, 4).toUpperCase() || "FILE";
        const open = r.output ? " can-open" : "";
        return `<button class="ph-item${open}" data-i="${i}">
          <span class="pi-ic">${escapeHtml(ext)}</span>
          <span class="pi-txt"><div class="pi-name">${escapeHtml(isText ? "Text from phone" : r.name || "File")}</div>
          <div class="pi-sub">${escapeHtml(r.detail || "")}</div></span>
          ${open ? '<span class="pi-open">Show</span>' : ""}</button>`;
      })
      .join("");
  }
}
// Click a row → open Explorer with that file selected.
$(".ph-list").addEventListener("click", (e) => {
  const r = state.received[e.target.closest(".ph-item")?.dataset.i];
  if (r?.output) invoke("pdf_reveal", { path: r.output });
});

// ---------- Helpers ----------
// Shown when the app gives no album art: a plain graphite record (grey, so it suits every theme).
const NO_ART = "record.svg";
function fmt(ms) {
  const s = Math.floor(ms / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}
function prettyApp(id = "") {
  return id.replace(/\.exe$/i, "").split(/[\\/!]/).pop();
}
function baseName(p) {
  return p.split(/[\\/]/).pop();
}
function escapeHtml(s) {
  return s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}

// ---------- Browser preview ----------
// ---------- Agents tab ----------
// Live coding-agent sessions from Rust (agents.rs). Rust sends the whole list as the
// `agents` event whenever a hook arrives; nothing here polls. The only timer is a 1 s
// tick for the "elapsed" clocks, and it runs only while the tab is open AND an agent
// is working, so idle CPU stays ~0.
const agents = { list: [], tick: 0, key: "", sel: "", peek: "", drafts: {}, shown: "", hint: null, open: {}, later: 0, laterAt: 0,
  quiz: { id: 0, page: 0, answers: {}, picks: [] } };
// quiz = your answers so far to the open AskUserQuestion of the shown session (see renderQuiz).
// open = per session: "steps" (step list) or "more" (whole answer) while opened.
// sel = session shown in the big card. drafts = what you typed per session (the box is shared).
// shown = the session the reply box is showing now. hint = short note after Send {text, until}.
// peek = a finished session shrunk to a chip that you clicked open again. later/laterAt = the
// one-off timer that shrinks / drops finished sessions on time (no polling).
const replyBox = { form: $(".ag-reply"), input: $(".ag-input"), hint: $(".ag-hint"), send: $(".ag-send") }; // reply box (below)
const AGENT_DONE_TTL = 10 * 60 * 1000; // same as DONE_TTL_MS in agents.rs
const AGENT_CHIP_AFTER = 2 * 60 * 1000; // a finished session shrinks to a small chip after this
const agentFinishedAt = (a) => (a.state === "done" || a.state === "idle") && !agentHeld(a) ? a.until || a.updated : 0;
// Finished over 2 min ago: only a chip on top (✕ to drop it), unless you clicked it open.
const agentChipOnly = (a) => { const f = agentFinishedAt(a); return !!f && Date.now() - f > AGENT_CHIP_AFTER && a.key !== agents.peek; };
// Rows worth showing: Rust drops old sessions only when the next event comes, so hide
// "done"/"idle" ones older than 10 min here too.
function agentRows() {
  const now = Date.now();
  return agents.list.filter((a) => a.state === "working" || a.state === "waiting" || now - a.updated < AGENT_DONE_TTL)
    // "Needs you" past its give-up time with no news (answered somewhere we never heard
    // about): show it as working, so no "!" gets stuck by the pill (agents.rs wait_until).
    .map((a) => a.state === "waiting" && a.wait_until && a.wait_until < now && !a.ask ? { ...a, state: "working" } : a);
}
// Codex cards never show a question or its chips (owner, v0.1.5): Rust gives Codex no
// ask_user any more; this drops one that would still slip through, so nothing looks clickable.
const agentsIn = (list) => (list || []).map((a) => a.agent === "Codex" && (a.ask || a.quiz) ? { ...a, ask: null, quiz: null } : a);
listen("agents", (list) => {
  agents.list = agentsIn(list);
  // A "needs you" alert whose session WAS waiting and has moved on (you answered in its own
  // window): drop just that one. Alerts never seen waiting (e.g. "waiting for your input"
  // after a finished turn) simply time out as before.
  for (const a of [state.alert, ...alertQueue]) {
    if (a?.kind !== "waiting") continue;
    const s = agents.list.find((x) => x.key === a.key);
    if (s?.state === "waiting") a.sawWaiting = true;
    else if (s && a.sawWaiting) dropAlert(a.key, true);
  }
  render();
});
invoke("agents_list").then((list) => { if (list) { agents.list = agentsIn(list); render(); } });

// 75 s -> "1:15", 3725 s -> "1:02:05"
function agentElapsed(a) {
  const s = Math.max(0, Math.floor(((a.until || Date.now()) - a.since) / 1000));
  const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, sec = String(s % 60).padStart(2, "0");
  return h ? `${h}:${String(m).padStart(2, "0")}:${sec}` : `${m}:${sec}`;
}
const AGENT_LABEL = { working: "Working", waiting: "Needs you", done: "Done", idle: "Ready" };

// "0:42" left until `until` (unix ms), "" when over.
function agentLeft(until) {
  const s = Math.ceil((until - Date.now()) / 1000);
  return s > 0 ? `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}` : "";
}
const agentHeld = (a) => a && a.hold_until > Date.now();

// Which session the big block shows: the one you clicked, else the first that needs you,
// else the first working one, else the newest.
// Sessions shrunk to a chip are never picked by themselves (all shrunk = no block, null).
function agentSelected(rows = agentRows()) {
  const big = rows.filter((a) => !agentChipOnly(a));
  return big.find((a) => a.key === agents.sel)
    || big.find((a) => a.state === "waiting") || big.find((a) => a.state === "working") || big[0] || null;
}
// An approval card (approvals.rs) for the session the Agents block shows: its
// Allow/Always/Deny then sit in the block's bottom row instead of taking over the notch.
function agentApproval(a) {
  return a ? state.approvals.find((c) => c.key && c.key === a.key) : null;
}
// Agents tab height (styles.css explains the numbers): 158 empty; 186 when only shrunk chips
// are left ("No agents running" + chips); 170 one session, +28 for the chips row with
// several; +54 while "Show more" or the steps list is open.
function agentsHeight() {
  const rows = agentRows();
  if (!rows.length) return 158;
  const sel = agentSelected(rows);
  if (!sel) return 186;
  // No buttons and no reply box: the bottom row goes (30 + 6 gap).
  const base = 170 + (rows.length > 1 ? 28 : 0) - (agentFootless(sel) ? 36 : 0);
  // An open question adds the options row (28 + 6 gap); it replaces "Show more"/steps.
  if (sel.quiz) return base + 34;
  return base + (agents.open[sel.key] ? 54 : 0);
}
// The reply box shows ONLY when what you type really reaches the agent (owner: a box that
// quietly queued "2 to send" looked broken): a question it asked you, a finished Claude turn
// whose wake hook waits, or a turn held open for your reply.
const REPLY_LIVE = ["ask", "quiz", "wake", "held"];
// Nothing for the bottom row: no Allow/Deny, no quick answers, no reply box.
function agentFootless(a) {
  // (kept for the 2.5 s "Answered"/"Sent" note right after you used the box)
  const note = agents.hint && agents.hint.until > Date.now() && agents.shown === a.key;
  return !agentApproval(a) && !a.ask && !note && !REPLY_LIVE.includes(replyMode(a));
}
// One timer for the next moment a finished session shrinks to a chip (2 min) or goes away
// (10 min), so the tab changes on time without a ticking clock. Only while the tab shows.
function agentsLater(showing, rows) {
  let next = 0;
  // Always (the "!" mark shows while the notch is closed): the moment a "needs you" expires.
  for (const a of rows) if (a.state === "waiting" && a.wait_until > Date.now() && (!next || a.wait_until < next)) next = a.wait_until;
  if (showing) for (const a of rows) {
    const f = agentFinishedAt(a);
    if (!f) continue;
    for (const at of [f + AGENT_CHIP_AFTER, a.updated + AGENT_DONE_TTL]) if (at > Date.now() && (!next || at < next)) next = at;
  }
  if (next === agents.laterAt) return;
  clearTimeout(agents.later);
  agents.laterAt = next;
  agents.later = next ? setTimeout(() => { agents.laterAt = 0; render(); }, next - Date.now() + 50) : 0;
}
// 61234 -> "61.2K", 1.5e6 -> "1.5M"
function agentTokens(n) {
  return n >= 1e6 ? (n / 1e6).toFixed(1) + "M" : n >= 1e3 ? (n / 1e3).toFixed(1) + "K" : String(n);
}
// How many steps the "≡ 5" button counts: finished ones + the current real step.
function agentStepCount(a) {
  return (a.steps || []).length + (["Ready", "Thinking…", "Finished", "Stopped"].includes(a.step) ? 0 : 1);
}

function renderAgents(m) {
  const showing = m === "agents";
  const rows = agentRows();
  const live = rows.some((a) => a.state === "working" || a.state === "waiting");
  // Small dot on the tab icon while something runs, so you notice from other tabs.
  $(".tabs [data-tab='agents']").classList.toggle("live", live);
  // The 1 s ticker (elapsed clocks, reply countdowns): on only while it's needed.
  const ticking = live || rows.some(agentHeld) || (agents.hint && agents.hint.until > Date.now());
  if (showing && ticking && !agents.tick) agents.tick = setInterval(render, 1000);
  if ((!showing || !ticking) && agents.tick) { clearInterval(agents.tick); agents.tick = 0; }
  renderAgentMark(m, rows);
  agentsLater(showing, rows);
  if (!showing) return;
  const a = agentSelected(rows);
  const appr = agentApproval(a);
  // Rebuild only when something visible changed (render() runs on every hover/tick). The
  // running time is NOT in the key: rebuilding every second restarted the spinner and the
  // pulsing dots (a visible hitch), so the 1 s tick only rewrites the time text below.
  const key = JSON.stringify([a?.key, a && agents.open[a.key], appr?.id, rows.map((r) => [r.key, r.state, r.step,
    r.steps, r.prompt, r.folder, r.added, r.removed, r.until, r.ask?.id, agentHeld(r), r.answer, r.tokens,
    r.plan_done, r.plan_total, agentChipOnly(r), r.wake_until > 0, r.quiz?.id, r.quiz?.live]), agents.quiz]);
  renderReplyBox(a);
  if (key === agents.key) {
    const el = $(".ag-elapsed");
    if (el && a) el.textContent = agentClock(a);
    return;
  }
  agents.key = key;
  const view = $(".view.agents");
  view.classList.toggle("empty", !a);
  // Small chips to pick a session (needs-you first, Rust sorts them): with several sessions,
  // or when the only ones left have shrunk. Finished ones get a ✕ (forget it now).
  $(".ag-chips").innerHTML = rows.length < 2 && a ? "" : rows.map((r) => `<button class="ag-chip${r === a ? " on" : ""}${agentChipOnly(r) ? " old" : ""}"
      data-key="${escapeHtml(r.key)}" data-state="${r.state}" title="${escapeHtml(r.agent + " · " + (r.prompt || r.folder) + " · " + AGENT_LABEL[r.state])}">
      <span class="ag-dot"></span><span>${escapeHtml(agentName(r))}</span>${agentFinishedAt(r)
        ? `<span class="ag-x" data-x="${escapeHtml(r.key)}" title="Dismiss">${X_ICON}</span>` : ""}</button>`).join("");
  if (!a) {
    $(".ag-empty-box").innerHTML = `<div class="us-empty ag-empty">${buddySvg("none", "us-ghost")}<div>
      <div class="us-name">No agents running</div>
      <div class="us-sub">${rows.length ? "Finished earlier: click one above to see its answer."
        : "Start Claude Code, Codex or Antigravity: each session shows up here live."}</div></div></div>`;
    return;
  }

  const card = $(".ag-card");
  const open = a.quiz ? "" : agents.open[a.key] || "";
  card.dataset.state = appr || a.ask || a.quiz ? "waiting" : a.state;
  card.toggleAttribute("data-open", !!open);
  card.toggleAttribute("data-quiz", !!a.quiz);
  card.toggleAttribute("data-held", agentHeld(a));
  // Row 1: buddy + agent + state dot + your prompt (accent); muted numbers on the right.
  const count = agentStepCount(a);
  const tokTip = a.context_max ? `${Math.round((100 * a.tokens) / a.context_max)}% of the ${agentTokens(a.context_max)} context`
    : "How much the conversation holds now";
  const meta = [
    a.added || a.removed ? `<span title="Lines added / removed"><span class="ag-add">+${a.added}</span> <span class="ag-del">−${a.removed}</span></span>` : "",
    a.tokens ? `<span title="${tokTip}">${agentTokens(a.tokens)} tokens</span>` : "",
    a.plan_total ? `<span title="To-do list: done / all">Plan ${a.plan_done}/${a.plan_total}</span>` : "",
    count && !a.quiz ? `<button class="ag-steps-btn${open === "steps" ? " on" : ""}" data-open="steps" title="Steps in this turn">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.6" stroke-linecap="round"><path d="M4 6h16M4 12h16M4 18h16"/></svg>${count}<span aria-hidden="true">${open === "steps" ? "⌃" : "⌄"}</span></button>` : "",
  ].join("");
  const title = a.prompt || a.folder || a.agent;
  $(".ag-head").innerHTML = `${buddySvg(agentBuddy(a), "ag-buddy")}
    <span class="ag-who">${escapeHtml(a.agent)}</span><span class="ag-dot" title="${AGENT_LABEL[a.state] || ""}"></span>
    <span class="ag-title" title="${escapeHtml(title + (a.folder ? " · " + a.folder : ""))}">${escapeHtml(title)}</span>
    <span class="ag-meta">${meta}</span>${agentFinishedAt(a)
      ? `<button class="ag-close" data-x="${escapeHtml(a.key)}" title="Dismiss (it comes back if the agent starts again)">${X_ICON}</button>` : ""}`;

  // Row 2: steps list (opened) / question / current step (working) / final answer (done).
  const nowIcon = { working: `<span class="ag-spin"></span>`, waiting: `<span class="ag-ask">!</span>`,
    done: `<span class="ag-ok"></span>`, idle: `<span class="ag-dot"></span>` }[a.state] || "";
  const time = a.state === "idle" ? "" : `<span class="ag-elapsed">${agentClock(a)}</span>`;
  let body;
  if (open === "steps") {
    body = `<ul class="ag-steps">${(a.steps || []).map((t) => `<li><span class="ag-ok"></span><span>${escapeHtml(t)}</span></li>`).join("")}
      ${count > (a.steps || []).length ? `<li class="now">${nowIcon}<span>${escapeHtml(a.step)}</span></li>` : ""}</ul>`;
  } else if (a.quiz) {
    body = quizBody(a.quiz);
  } else if (a.ask) {
    body = `<p class="ag-q">${escapeHtml(a.ask.question)}</p>`;
  } else if (appr) {
    // Same words as the big card: "wants to run" + the command in a soft chip.
    const [verb, thing] = approvalWords(appr.summary);
    body = `<div class="ag-now ag-appr" title="${escapeHtml(appr.summary)}"><span class="ag-ask">!</span><span class="ag-verb">${verb}</span>${thing
      ? `<code class="ask-chip">${escapeHtml(thing)}</code>` : ""}${time}</div>`;
  } else if (a.state === "done" && a.answer) {
    // "Show more" only when the answer won't fit in 2 lines (rough: ~95 characters a line).
    const long = a.answer.length > 170 || a.answer.split("\n").length > 2;
    // "Done" tag first, so a finished answer never looks like a step still running.
    body = `<p class="ag-answer"><span class="ag-qtag ag-donetag">Done</span>${agentMarkdown(a.answer)}</p>${long ? `<button class="ag-more" data-open="more">${open ? "Show less" : "Show more"}</button>` : ""}`;
  } else {
    const nowText = a.state === "waiting" ? `Needs you: ${a.step}` : a.step;
    // Working: under the current step, the one it just finished (dim, ticked), so you see
    // it moving without opening the steps list.
    const prev = a.state === "working" && (a.steps || []).length ? a.steps[a.steps.length - 1] : "";
    body = `<div class="ag-now">${nowIcon}<span>${escapeHtml(nowText)}</span>${time}</div>${prev
      ? `<div class="ag-prev"><span class="ag-ok"></span><span>${escapeHtml(prev)}</span></div>` : ""}`;
  }
  $(".ag-body").innerHTML = body;

  // Row 3 (left of the reply box): Allow/Always/Deny for an approval, or quick answers.
  $(".ag-btns").innerHTML = appr
    ? `<button class="ag-dec deny" data-dec="deny" data-id="${appr.id}">Deny</button>
       <button class="ag-dec ag-termlink" data-dec="terminal" data-id="${appr.id}" title="Leave it to the agent's own prompt">${
         appr.agent === "Antigravity" ? "In Antigravity" : "In terminal"}</button>
       ${appr.can_always ? `<button class="ag-dec second" data-dec="always" data-id="${appr.id}">Always</button>` : ""}
       ${appr.can_edits ? `<button class="ag-dec second" data-dec="edits" data-id="${appr.id}" title="Allow, and let Claude edit files without asking for the rest of this session (commands still ask)">All edits</button>` : ""}
       <button class="ag-dec allow" data-dec="allow" data-id="${appr.id}">Allow</button>`
    : a.ask ? a.ask.options.map((o) => `<button class="ag-opt" data-id="${a.ask.id}" title="${escapeHtml(o)}">${escapeHtml(o)}</button>`).join("")
    : "";
  $(".ag-opts").innerHTML = a.quiz ? quizButtons(a.quiz) : "";
}
// Countdown while it waits for your answer (ask_user / a live question), else elapsed time.
function agentClock(a) {
  if (a.ask) return agentLeft(a.ask.until);
  if (a.quiz?.live) return agentLeft(a.quiz.until);
  return agentElapsed(a);
}

// ---------- Claude's own questions (AskUserQuestion, src-tauri/src/question.rs) ----------
// 1–4 questions, shown one at a time ("Color · 1 of 3"). Click an option = that page's
// answer (multi-select: toggle, then Next). Typing in the reply box = a free "other" answer.
// After the last page all answers go to Claude at once (`agent_quiz`). Read-only (live false:
// the notch stopped waiting, or "Ask me in the notch" is off): answer in Claude's window.
function quizState(quiz) {
  if (agents.quiz.id !== quiz.id) agents.quiz = { id: quiz.id, page: 0, answers: {}, picks: [] };
  const page = Math.min(agents.quiz.page, quiz.items.length - 1);
  return { q: quiz.items[page], page, st: agents.quiz };
}
function quizBody(quiz) {
  const { q, page } = quizState(quiz);
  const n = quiz.items.length;
  const tag = [q.header, n > 1 ? `${page + 1} of ${n}` : "", q.multi ? "pick any" : ""].filter(Boolean).join(" · ");
  const back = page > 0 && quiz.live ? `<button class="ag-qback" data-qback title="Back">‹</button>` : "";
  return `<p class="ag-q">${back}${tag ? `<span class="ag-qtag">${escapeHtml(tag)}</span>` : ""}${escapeHtml(q.question)}</p>`;
}
function quizButtons(quiz) {
  const { q, st } = quizState(quiz);
  const picked = q.multi ? st.picks : [st.answers[q.question]];
  const btns = q.options.map((o, i) => `<button class="ag-opt${picked.includes(o.label) ? " on" : ""}" data-qi="${i}"
      ${quiz.live ? "" : "disabled"} title="${escapeHtml(o.description || o.label)}">${escapeHtml(o.label)}</button>`).join("");
  const last = st.page >= quiz.items.length - 1;
  const next = q.multi && quiz.live
    ? `<button class="ag-dec allow ag-qnext" data-qnext ${st.picks.length ? "" : "disabled"}>${last ? "Send" : "Next"}</button>` : "";
  return btns + next;
}
// One page answered: next page, or send everything after the last one.
function quizAnswer(quiz, text) {
  const { q, st } = quizState(quiz);
  st.answers[q.question] = text;
  st.picks = [];
  if (st.page < quiz.items.length - 1) {
    st.page++;
    const nq = quiz.items[st.page];
    if (nq.multi && st.answers[nq.question]) st.picks = st.answers[nq.question].split(", ");
    render();
    return;
  }
  if (tauri) invoke("agent_quiz", { id: quiz.id, answers: st.answers });
  replyFlash("Answered");
}
$(".ag-opts").addEventListener("click", (e) => {
  const a = agentSelected();
  const quiz = a?.quiz;
  if (!quiz?.live) return;
  const { q, st } = quizState(quiz);
  if (e.target.closest("[data-qnext]")) { if (st.picks.length) quizAnswer(quiz, st.picks.join(", ")); return; }
  const b = e.target.closest("[data-qi]");
  if (!b) return;
  const label = q.options[Number(b.dataset.qi)].label;
  if (!q.multi) { quizAnswer(quiz, label); return; }
  // Multi-select: keep Claude's option order, joined ", " (what Claude expects).
  const on = new Set(st.picks);
  on.has(label) ? on.delete(label) : on.add(label);
  st.picks = q.options.map((o) => o.label).filter((l) => on.has(l));
  render();
});
// Closed notch: the busy agent's buddy beside the pill (pulsing dot = working, "!" = needs
// you). Only rebuilt when the agent or its state changes; hidden while the notch is open.
const markBusy = (rows = agentRows()) => rows.find((a) => a.state === "waiting") || rows.find((a) => a.state === "working");
const markSmall = (m) => SIZES[m][1] < 60 && !["alert", "charge"].includes(m);
function agentMarkShown(m) { return markSmall(m) && !!markBusy(); }
// Width the mark adds to the hover zone, on the pill's left: its own 24 px bubble
// (8 + 14 buddy + 5 + 12 badge + 8 ≈ 47) + the 6 px gap.
const AGENT_MARK_W = 54;
function renderAgentMark(m, rows) {
  const busy = markBusy(rows);
  const small = markSmall(m);
  const el = $(".agent-pill");
  el.classList.toggle("show", !!busy && small);
  el.dataset.key = busy?.key || "";
  if (!busy || !small) return;
  el.style.setProperty("--x", SIZES[m][0] / 2 + 6 + "px");
  const k = busy.agent + busy.state;
  if (el.dataset.k === k) return;
  el.dataset.k = k;
  el.innerHTML = buddySvg(agentBuddy(busy), "ag-buddy")
    + (busy.state === "waiting" ? `<span class="ag-ask">!</span>` : `<span class="ag-dot"></span>`);
}
// Hover (or click) the mark: the notch opens on the Agents tab with that session's card.
$(".agent-pill").addEventListener("pointerenter", (e) => {
  const key = e.currentTarget.dataset.key;
  if (!key) return;
  state.tab = "agents";
  agents.sel = key;
  render();
});
const X_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>`;
// ✕ on a finished session (chip or block): forget it now (Rust drops it and ends any wait
// for a reply; it comes back if the agent sends news). Shown locally at once.
function agentDismiss(key) {
  agents.list = agents.list.filter((a) => a.key !== key);
  if (agents.peek === key) agents.peek = "";
  dropAlert(key); // its pop-up goes too (only its own)
  if (tauri) invoke("agent_dismiss", { key });
  render();
}
// Click a chip to show that session in the big block (a shrunk one opens again until
// you pick another).
$(".ag-chips").addEventListener("click", (e) => {
  const x = e.target.closest("[data-x]");
  if (x) { agentDismiss(x.dataset.x); return; }
  const item = e.target.closest(".ag-chip");
  if (!item) return;
  agents.sel = item.dataset.key;
  agents.peek = item.classList.contains("old") || agents.peek === item.dataset.key ? item.dataset.key : "";
  render();
});

// The agent's final answer as simple text (it writes markdown): [text](link) → text (a
// button that shows the file in Explorer only for links to files in that project, checked
// again by Rust `agent_reveal`; web links stay plain text), `code` → monospace, **bold** →
// bold, headings / quotes / list markers / code fences dropped. Everything else is escaped.
function agentMarkdown(text) {
  let fence = false;
  const out = [];
  for (const raw of String(text || "").split("\n")) {
    if (/^\s*(```|~~~)/.test(raw)) { fence = !fence; continue; }
    if (fence) { out.push(`<code>${escapeHtml(raw)}</code>`); continue; }
    const line = raw.trim().replace(/^#{1,6}\s+/, "").replace(/^(>\s?)+/, "").replace(/^[-*+]\s+(\[[ xX]\]\s+)?/, "");
    if (!line || /^([-*_]\s*){3,}$/.test(line)) continue; // empty / horizontal rule
    out.push(agentInline(line));
  }
  return out.join("\n");
}
const agentFileLink = (u) => !/^[a-z][a-z0-9+.-]*:/i.test(u) && !u.startsWith("#") || /^file:/i.test(u) || /^[a-z]:[\\/]/i.test(u);
function agentInline(line) {
  const re = /`([^`]+)`|\[([^\]]+)\]\(<?([^()\s>]+(?:\([^()\s]*\)[^()\s>]*)?)>?(?:\s+"[^"]*")?\)|\*\*(.+?)\*\*|__(.+?)__/g;
  let html = "", last = 0, m;
  while ((m = re.exec(line))) {
    html += escapeHtml(line.slice(last, m.index));
    last = re.lastIndex;
    if (m[1] != null) html += `<code>${escapeHtml(m[1])}</code>`;
    else if (m[2] != null) {
      const label = escapeHtml(m[2].replace(/\*\*|`/g, ""));
      html += agentFileLink(m[3])
        ? `<button type="button" class="ag-link" data-path="${escapeHtml(m[3])}" title="Show in folder">${label}</button>` : label;
    } else html += `<b>${escapeHtml(m[4] ?? m[5])}</b>`;
  }
  return html + escapeHtml(line.slice(last));
}
// "≡ 5 ⌄" (steps list) and "Show more": open/close, one at a time per session.
$(".ag-card").addEventListener("click", (e) => {
  const x = e.target.closest("[data-x]");
  if (x) { agentDismiss(x.dataset.x); return; }
  const link = e.target.closest(".ag-link");
  if (link) {
    const k = agentSelected()?.key;
    if (k && tauri) invoke("agent_reveal", { key: k, path: link.dataset.path }).catch(() => replyFlash("Can't open that file"));
    return;
  }
  if (e.target.closest("[data-qback]")) {
    agents.quiz.page = Math.max(0, agents.quiz.page - 1);
    const a = agentSelected(), q = a?.quiz?.items[agents.quiz.page];
    agents.quiz.picks = q?.multi && agents.quiz.answers[q.question] ? agents.quiz.answers[q.question].split(", ") : [];
    render();
    return;
  }
  const b = e.target.closest("[data-open]");
  if (!b || b === e.currentTarget) return;
  const k = agentSelected()?.key;
  if (!k) return;
  agents.open[k] = agents.open[k] === b.dataset.open ? "" : b.dataset.open;
  render();
});

// Pixel buddy of an agent ("Claude chat" uses Claude's).
const agentBuddy = (a) => a.agent.toLowerCase().split(" ")[0];
// Row name: the folder, else the first words of your prompt (desktop-app chats have no
// project folder), else just the agent.
function agentName(a) {
  if (a.folder) return a.folder;
  const words = (a.prompt || "").split(/\s+/).filter(Boolean).slice(0, 4).join(" ");
  return words || a.agent;
}

// ---------- Reply from the notch (src-tauri/src/reply.rs) ----------
// One box under the card, for the chosen session. Where your text goes:
// - it asked you (ask_user card): your answer;
// - its finished turn is held open (countdown): it keeps going with your text;
// - it's working: queued, it gets it at its next step (or when it stops);
// - it already finished (Claude Code 2.1.345+): its background wake hook waits up to 10 min,
//   and your reply starts its next turn (reply.rs `on_wake`); Claude isn't held meanwhile;
// - finished without that (Codex, older Claude): too late (box off), unless you were typing
//   when it finished (held up to 30 s) or Settings → Agents → "Wait for a reply".
// Typing makes the notch take the keyboard only while the box is used (startTyping), and
// tells Rust you're drafting, so a turn ending right then waits up to 60 s for your Send.
function replyMode(a) {
  if (!a) return "off";
  if (a.agent === "Antigravity") return "agy";
  // Codex (owner, v0.1.5): no reply box and no question chips. It asks in its own chat,
  // can't be woken after a turn, and its Stop is never held (reply.rs). "off" = no box.
  if (a.agent === "Codex") return "off";
  if (a.quiz) return a.quiz.live ? "quiz" : "quizro";
  if (a.ask) return "ask";
  if (agentHeld(a)) return "held";
  if (a.state === "working" || a.state === "waiting") return "busy";
  if (a.wake_until > Date.now()) return "wake";
  return "late";
}
function renderReplyBox(a) {
  const { form, input, hint, send } = replyBox;
  const key = a?.key || "";
  if (key !== agents.shown) {
    // Other session chosen: keep each one's draft.
    if (agents.shown) agents.drafts[agents.shown] = input.value;
    input.value = agents.drafts[key] || "";
    agents.shown = key;
  }
  const mode = replyMode(a);
  const who = a?.agent || "the agent";
  input.placeholder = {
    ask: "Type your answer…", quiz: "Something else… (type your own answer)", quizro: `Answer in ${who}'s window`,
    held: `Reply to keep ${who} going…`, busy: `Message ${who}…`,
    wake: `Reply · ${who} starts again with it`,
    agy: "Reply in Antigravity", late: `${who} finished · reply in its window`, off: "",
  }[mode];
  const note = agents.hint && agents.hint.until > Date.now() ? agents.hint.text : "";
  const live = REPLY_LIVE.includes(mode);
  // Not live = no box at all (and the card loses its bottom row, see agentFootless).
  form.hidden = !live && !note;
  $(".ag-card").toggleAttribute("data-footless", !!a && agentFootless(a));
  input.disabled = !live && !input.value;
  send.disabled = !live || !input.value.trim();
  form.classList.toggle("live", live);
  hint.textContent = note || (mode === "held" ? agentLeft(a.hold_until) : "");
}
function replyFlash(text) {
  agents.hint = { text, until: Date.now() + 2500 };
  render();
}
replyBox.input.addEventListener("pointerdown", () => {
  startTyping(replyBox.input);
  if (agents.shown) invoke("agent_drafting", { key: agents.shown, on: true });
});
replyBox.input.addEventListener("input", () => {
  agents.drafts[agents.shown] = replyBox.input.value;
  replyBox.send.disabled = !replyBox.input.value.trim() || ["agy", "late", "off", "quizro"].includes(replyMode(agents.list.find((a) => a.key === agents.shown)));
});
replyBox.input.addEventListener("keydown", (e) => { if (e.key === "Escape") replyBox.input.blur(); });
replyBox.input.addEventListener("blur", () => {
  stopTyping();
  // Left empty = not replying: a turn held for you can stop now. With text we keep the
  // hold (you may come back to press Send); it still ends by itself after 60 s.
  if (agents.shown && !replyBox.input.value.trim()) invoke("agent_drafting", { key: agents.shown, on: false });
});
// Pressing Send must not take the focus away first (that would end a held turn).
replyBox.send.addEventListener("pointerdown", (e) => e.preventDefault());
replyBox.form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const key = agents.shown, text = replyBox.input.value.trim();
  if (!key || !text) return;
  // An open question: the text answers it (this page), it is not a queued message.
  const quiz = agents.list.find((a) => a.key === key)?.quiz;
  if (quiz?.live) {
    replyBox.input.value = "";
    agents.drafts[key] = "";
    invoke("agent_drafting", { key, on: false });
    replyBox.input.blur(); // give the keyboard back so the notch can close again
    quizAnswer(quiz, text);
    return;
  }
  const sent = tauri ? await invoke("agent_send", { key, text }) : "queued";
  if (sent === "late") { replyFlash("Too late"); return; }
  replyBox.input.value = "";
  typedDone = true; // sent: the notch may close as soon as the mouse leaves
  letGoWhenAway(false);
  agents.drafts[key] = "";
  invoke("agent_drafting", { key, on: false });
  if (sent === "answered") replyBox.input.blur(); // done here: let the notch close again
  replyFlash({ sent: "Sent", answered: "Answered", queued: "Next step", woken: "Sent · starting" }[sent] || "Sent");
});
// Quick answers on an ask_user card, and Allow/Always/Deny for an approval.
$(".ag-btns").addEventListener("click", (e) => {
  const b = e.target.closest(".ag-opt");
  if (b) {
    invoke("agent_answer", { id: Number(b.dataset.id), text: b.textContent });
    replyFlash("Answered");
    return;
  }
  const d = e.target.closest(".ag-dec");
  if (!d) return;
  const id = Number(d.dataset.id);
  state.approvals = state.approvals.filter((c) => c.id !== id);
  invoke("resolve_approval", { id, decision: d.dataset.dec });
  render();
});

// Open src/index.html in a normal browser with ?demo=<state> (list in CLAUDE.md, Home ones
// in home.js) to see each state without running the app.
const params = new URLSearchParams(location.search);
const demo = params.get("demo");
// ?theme=frost|champagne|sorbet (+ &snow=0, &companion=octo) previews a theme without Rust.
if (!tauri && params.get("theme")) {
  applyTheme({ theme: params.get("theme"), snow: params.get("snow") !== "0", companion: params.get("companion") });
}
if (!tauri && demo) {
  document.body.style.background = "linear-gradient(160deg,#9ec5ff,#2f6fd6)";
  if (demo !== "idle") {
    state.media = {
      track_id: "x", title: "Midnight Drive", artist: "Neon Harbour", app: "Spotify.exe",
      playing: true, position_ms: 62000, duration_ms: 214000, updated_at_ms: Date.now(), can_seek: true,
    };
  }
  // The open tab for this demo (Home demos: home.js).
  const tab = { expanded: "media", lyrics: "media", stopwatch: "timer" }[demo]
    || ["tools", "timer", "clip", "phone", "usage", "agents"].find((t) => demo.startsWith(t));
  if (tab) { state.hovering = true; state.tab = tab; }
  if (tab === "usage") usage.at = Date.now();
  if (demo === "charge") {
    state.media = null;
    state.battery = { percent: 64, charging: true, plugged: true };
    state.charge = { until: Date.now() + 9e9 };
  }
  if (["lyrics", "pill-lyrics", "home-lyrics"].includes(demo)) {
    lyr.key = "demo";
    lyr.lines = parseLrc("[00:58.00] Streetlights painting the road in gold\n[01:03.00] Engine humming the songs we know\n[01:08.00] Midnight drive, never letting go");
  }
  if (demo === "timer" || demo === "stopwatch") {
    clocks.kind = demo;
    if (demo === "stopwatch") {
      clocks.stopwatch = { running: true, elapsedMs: 0, startAt: Date.now() - 83000 };
    }
  }
  if (demo === "clip" || demo === "clip-full") {
    state.clips = [
      { id: 3, text: "https://example.com/docs/getting-started" },
      { id: 2, text: "cargo check --target x86_64-pc-windows-gnu" },
      { id: 1, text: "Meeting moved to 3:30 tomorrow, same room" },
    ];
    // ?demo=clip-full: enough items that the list must scroll.
    if (demo === "clip-full") for (let i = 4; i <= 12; i++) state.clips.unshift({ id: i, text: "Copied line number " + i });
    state.shot = { ok: true, message: "Screenshot saved", detail: "2560×1440 · 1.8 MB · copied", output: "x" };
  }
  if (demo === "phone" || demo === "phone-empty") {
    state.phone = {
      url: "http://192.168.1.23:47822/3f9a…/",
      qr: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#fff"/><path d="M1 1h3v3H1zM6 1h3v3H6zM1 6h3v3H1zM5 5h1v1H5zM7 6h1v2H7z"/></svg>',
    };
    if (demo === "phone") // ?demo=phone-empty shows the empty tray
      state.received = [
        { kind: "file", name: "IMG_2041.jpg", detail: "3.2 MB · Downloads › Pipnotch", output: "x" },
        { kind: "text", detail: "copied to clipboard" },
        { kind: "file", name: "Lecture notes week 4.pdf", detail: "880 KB · Downloads › Pipnotch", output: "y" },
      ];
  }
  if (demo === "usage-empty") {
    usage.data = { now: Math.floor(Date.now() / 1000), tools: [
      { id: "claude", name: "Claude Code", found: false, meters: [] },
      { id: "codex", name: "Codex", found: false, meters: [] },
      { id: "opencode", name: "OpenCode", found: false, meters: [] },
    ] };
  }
  if (demo === "usage-new") {
    usage.data = { now: Math.floor(Date.now() / 1000), tools: [
      { id: "claude", name: "Claude Code", found: true, block_tokens: 69000, block_resets_in: 15660,
        week_tokens: 69000, last_active: Math.floor(Date.now() / 1000) - 30, meters: [
          { label: "5h", kind: "time", tokens: 69000, resets_in: 15660 },
          { label: "week", kind: "learning", tokens: 69000 }] },
    ] };
  }
  if (demo === "usage-setup" || demo === "usage-setup1") {
    localStorage.removeItem(SETUP_SKIP);
    const now = Math.floor(Date.now() / 1000);
    usage.data = { login: "locked", codex_login: demo === "usage-setup" ? "none" : "", now, tools: [
      { id: "claude", name: "Claude Code", found: true, meters: [] },
      { id: "codex", name: "Codex", found: demo === "usage-setup", meters: [] },
    ] };
  }
  // usage-nocli: Connect clicked but Claude Code isn't on this PC ("Sign in" = email window)
  // and Codex sign-in failed. usage-dl: no Codex CLI → downloading.
  if (demo === "usage-nocli" || demo === "usage-dl") {
    localStorage.removeItem(SETUP_SKIP);
    usage.data = { login: "none", codex_login: "none", now: Math.floor(Date.now() / 1000), tools: [
      { id: "claude", name: "Claude Code", found: true, meters: [] },
      { id: "codex", name: "Codex", found: true, meters: [] },
    ] };
    usage.conn = { claude: { kind: "email", text: CLAUDE_EMAIL_TEXT },
      codex: { kind: "failed", text: "The Codex sign-in window closed before you finished" } };
    if (demo === "usage-dl") usage.conn = { claude: { kind: "failed", text: "The sign-in window closed before you finished" },
      codex: { kind: "dl", pct: -1, text: "Downloading Codex's official sign-in tool…" } };
  }
  // The notch pill right after a browser sign-in worked (cli_login.rs → account-connected).
  if (demo === "usage-connected") {
    state.alert = { text: "Claude connected · live limits on", until: Date.now() + 600000, icon: "✓" };
    state.hovering = false; // show the closed notch with the pill, as after a real sign-in
  }
  if (demo === "usage" || demo === "usage-connect") {
    localStorage.setItem(SETUP_SKIP, "1");
    const now = Math.floor(Date.now() / 1000);
    usage.data = { login: demo === "usage-connect" ? "none" : "desktop",
      codex_login: demo === "usage-connect" ? "expired" : "live", now, tools: [
      { id: "claude", name: "Claude Code", found: true, block_tokens: 2.1e6, week_tokens: 48.3e6, last_active: now - 20,
        meters: [{ label: "5h", pct: 62, real: false, resets_in: 7800 }, { label: "week", pct: 55, real: false }] },
      { id: "codex", name: "Codex", found: true, block_tokens: 3.2e5, week_tokens: 4.1e6, last_active: now - 4000,
        meters: [{ label: "5h", pct: 81, real: true, resets_in: 2700 }, { label: "week", pct: 34, real: true, resets_in: 302400 }] },
      { id: "opencode", name: "OpenCode", found: true, block_tokens: 0, week_tokens: 6.5e5, week_cost: 1.84, last_active: now - 90000,
        meters: [{ label: "5h", kind: "time", tokens: 0 }, { label: "week", pct: 40, real: false, tokens: 6.5e5 }] },
    ] };
  }
  // Agents demos: agents (working, 3 sessions), agents-needs (approval in the block),
  // agents-done (final answer, 1 session), agents-more (answer opened), agents-steps
  // (step list opened), agents-reply (ask_user question), agents-held (reply to a held turn).
  if (demo.startsWith("agents") && demo !== "agents-empty") {
    const t = Date.now();
    const base = { steps: [], until: 0, updated: t, added: 0, removed: 0, queued: [], hold_until: 0, ask: null,
      answer: "", tokens: 0, context_max: 0, plan_done: 0, plan_total: 0 };
    const answer = "The battery widget now shows minutes left beside the level, and its tests pass.\n" +
      "I also moved the time maths into system.rs so the tray tooltip can use it.\n" +
      "Nothing else changed; run cargo test to see the 3 new tests.";
    const claude = { ...base, key: "Claude:1", agent: "Claude", folder: "notchy", prompt: "Show minutes left on the battery widget",
      step: "Edit hover.rs", steps: ["Read main.js", "Read system.rs", "Edit system.rs", "Run: cargo test"],
      state: "working", since: t - 754000, added: 12, removed: 3, tokens: 61200, plan_done: 2, plan_total: 3 };
    const codex = { ...base, key: "Codex:2", agent: "Codex", folder: "api-server", prompt: "Make the login tests pass",
      step: "Run: cargo test --workspace", steps: ["Edit auth.rs"], state: "waiting", since: t - 95000,
      tokens: 42000, context_max: 272000, added: 18, removed: 4 };
    const site = { ...base, key: "Claude:3", agent: "Claude", folder: "website", prompt: "Fix the pricing page layout",
      step: "Finished", steps: ["Read pricing.html", "Edit pricing.css"], state: "done", since: t - 400000,
      until: t - 120000, updated: t - 120000, added: 42, removed: 9, tokens: 23800, answer: "The pricing cards now wrap on small screens." };
    if (demo === "agents") { agents.list = [claude, codex, site]; agents.sel = "Claude:1"; }
    if (demo === "agents-pill") { agents.list = [claude]; state.hovering = false; }
    if (demo === "agents-needs") {
      agents.list = [codex, claude];
      state.approvals = [{ id: 7, key: "Codex:2", agent: "Codex", project: "api-server", tool: "Bash",
        summary: "Run: cargo test --workspace", can_always: false }];
    }
    if (["agents-done", "agents-more", "agents-steps"].includes(demo)) {
      agents.list = [{ ...claude, state: "done", step: "Finished", steps: [...claude.steps, "Edit hover.rs"], until: t - 5000,
        plan_done: 3, answer }];
      if (demo !== "agents-done") agents.open["Claude:1"] = demo === "agents-more" ? "more" : "steps";
    }
    // agents-wake: finished Claude turn whose wake hook waits; markdown in the answer; ✕.
    if (demo === "agents-wake") {
      agents.list = [{ ...claude, state: "done", step: "Finished", until: t - 20000, updated: t - 20000, wake_until: t + 580000,
        answer: "## Done\nThe **battery** widget now shows `12 min left` (see [system.rs](src-tauri/src/system.rs:40)).\n" +
          "- Tests: `cargo test battery` pass\n- Docs: [Tauri](https://tauri.app) <b>not</b> changed" }];
    }
    // agents-chip: finished 3 min ago → shrunk to a chip, nothing else running.
    if (demo === "agents-chip") {
      agents.list = [{ ...site, until: t - 180000, updated: t - 180000 },
        { ...claude, key: "Claude:4", folder: "notchy", state: "done", until: t - 240000, updated: t - 240000, answer }];
    }
    if (demo === "agents-reply" || demo === "agents-held") {
      agents.list = [
        { ...claude, state: "waiting", step: "Thinking…", since: t - 312000,
          ask: { id: 1, question: "Should the reply box also show on the small pill when a turn finishes?",
            options: ["Yes, show it", "No, tab only", "Ask me later"], until: t + 97000 } },
        { ...codex, key: "Claude:5", agent: "Claude", step: "Finished", steps: ["Edit auth.rs", "Run: cargo test"], state: "done", until: t - 3000,
          hold_until: t + 42000, answer: "All 14 login tests pass now. The expired-token case returns 401." },
        { ...site, key: "Claude:3", folder: "", prompt: "Summarise yesterday's meeting notes", step: "Read notes.md",
          state: "working", since: t - 41000, until: 0, queued: ["Keep it under 10 lines"], answer: "" },
      ];
      if (demo === "agents-held") { agents.sel = "Claude:5"; agents.drafts["Claude:5"] = "Now add a test for the expired token"; }
    }
  }
  // agents-question: Claude's own multiple-choice question (AskUserQuestion), 1 of 3, live.
  // agents-question-ro: the same, read-only (answer in Claude's window).
  if (demo === "agents-question" || demo === "agents-question-ro") {
    const t = Date.now();
    const opt = (label, description) => ({ label, description });
    agents.list = [{ key: "Claude:q", agent: "Claude", folder: "", prompt: "Ask me three quick questions",
      step: "Question: What's your favorite color?", steps: [], state: "waiting", since: t - 25000, until: 0, updated: t,
      added: 0, removed: 0, queued: [], hold_until: 0, wake_until: 0, ask: null, answer: "", tokens: 18400, context_max: 0,
      plan_done: 0, plan_total: 0,
      quiz: { id: 5, live: demo === "agents-question", until: demo === "agents-question" ? t + 284000 : 0, items: [
        { question: "What's your favorite color?", header: "Color", multi: false,
          options: [opt("Blue", "Calm and cool"), opt("Red", "Bold and warm"), opt("Green", "Fresh"), opt("Purple", "Rich")] },
        { question: "Which seasons do you enjoy?", header: "Seasons", multi: true,
          options: [opt("Spring", ""), opt("Summer", ""), opt("Autumn", ""), opt("Winter", "")] },
        { question: "Tea or coffee?", header: "Drink", multi: false, options: [opt("Tea", ""), opt("Coffee", "")] },
      ] } }];
  }
  if (demo === "counting" || demo === "counting-both") {
    clocks.timer = { running: true, setMs: 1500000, leftMs: 0, endAt: Date.now() + 754000 };
  }
  if (demo === "counting-both") clocks.stopwatch = { running: true, elapsedMs: 0, startAt: Date.now() - 83000 };
  if (demo === "tools-staged") state.staged = ["C:\\Users\\me\\Downloads\\invoice.pdf"];
  if (demo === "tools-staged-images") state.staged = ["C:\\Users\\me\\a.jpg", "C:\\Users\\me\\b.png"];
  if (demo === "tools-more") state.toolsMore = true;
  if (demo === "line") {
    state.media = { playing: true, title: "x", artist: "y", track_id: "t" };
  }
  if (demo === "tools-picking") {
    state.busy = "compress";
    state.picking = true;
  }
  if (demo === "tools-working") {
    state.busy = "compress";
    state.busyWhat = "invoice.pdf";
  }
  if (demo === "tools-done") {
    state.result = {
      ok: true, message: "Saved invoice-compressed.pdf",
      detail: "2.4 MB → 610 KB (−75%)", output: "x",
    };
  }
  if (demo === "alert") state.alert = { text: "api-server · Finished", until: Date.now() + 9e9 };
  // alert-long: a very long project + Claude's long wording → one line, ends in "…".
  if (demo === "alert-long") state.alert = { until: Date.now() + 9e9, lead: "Claude · my-really-long-project-folder-name-2026",
    text: alertWords("Claude needs your permission to use AskUserQuestion") };
  // Agent alert pill: own mark + colour per agent; -long drops the detail (too long for one
  // line); -both = two agents finishing together → shown one after the other, never mixed.
  if (demo === "agents-pill-claude") showAlert(agentAlert({ kind: "done", agent: "Claude", key: "Claude:1", detail: "Fix the login bug" }));
  if (demo === "agents-pill-codex") showAlert(agentAlert({ kind: "waiting", agent: "Codex", key: "Codex:2", message: "Codex needs your permission to use Bash" }));
  if (demo === "agents-pill-long") showAlert(agentAlert({ kind: "done", agent: "Claude", key: "Claude:3",
    detail: "Refactor the whole payment module and add tests for every edge case" }));
  if (demo.startsWith("agents-pill-")) state.hovering = false;
  if (demo.startsWith("agents-pill-") && demo !== "agents-pill-both") state.alert.until = Date.now() + 9e9;
  if (demo === "agents-pill-both") {
    pushAgentAlert(agentAlert({ kind: "done", agent: "Claude", key: "Claude:1", detail: "Fix the login bug" }));
    pushAgentAlert(agentAlert({ kind: "done", agent: "Codex", key: "Codex:2", detail: "Update the README" }));
  }
  if (demo === "welcome") showWelcome(["Claude Code", "Codex", "Antigravity"]);
  if (demo === "welcome-app") showWelcome(["the Claude app"]);
  if (demo.startsWith("usage")) state.settings.limits_ok = true;
  if (demo === "approval") {
    state.approvals.push({
      id: 1, project: "api-server", tool: "Bash",
      summary: "Run: cargo test --workspace", can_always: true,
    });
  }
  if (demo === "approval-edits") {
    state.approvals.push({
      id: 1, agent: "Claude", project: "notchy", tool: "Edit",
      summary: "Edit main.js", can_always: false, can_edits: true,
    });
  }
  if (demo === "approval-agy") {
    state.approvals.push({
      id: 1, agent: "Antigravity", project: "web-shop", tool: "run_command",
      summary: "Run: npm run build && npm test", can_always: false,
    });
  }
}
render();

// Everything is drawn: now Rust can show the window (no white flash).
// App start: play the soft "pill eases in" once (styles.css html.intro), then drop the class.
document.documentElement.classList.add("intro");
setTimeout(() => document.documentElement.classList.remove("intro"), 900);
requestAnimationFrame(() => invoke("ready"));
