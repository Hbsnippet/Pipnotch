// Notchy frontend. Plain JavaScript, no framework.
//
// The Rust side sends us events:
//   "hover"            -> true/false, cursor entered/left the notch
//   "media"            -> what's playing (or null)
//   "approval"         -> Claude Code wants permission
//   "approval-closed"  -> that request was answered/expired
//   "claude-alert"     -> Claude is waiting / finished
//   "tauri://drag-*"   -> files dragged onto the notch (PDF tab)
//   "clipboard"        -> clipboard history changed (Clip tab)
//   "phone-received"   -> a file/text arrived from the phone (Phone tab)
// The AI usage tab asks Rust ("usage_read") instead of listening.
// and we call Rust "commands" with invoke().

const WIN_W = 560; // must match WIN_W in src-tauri/src/lib.rs

// Same sizes as styles.css, so we can tell Rust where the notch is
// without waiting for the animation to finish.
const SIZES = {
  line: [120, 8], // "auto-hide": just a thin line until you hover
  idle: [190, 32],
  playing: [250, 32],
  alert: [320, 32],
  expanded: [460, 140],
  tools: [460, 164], // grows when "More" shows all tools (see toolLayout)
  timer: [460, 200], // timer left + to-do list right
  clip: [460, 184],
  phone: [460, 196],
  usage: [460, 200],
  counting: [210, 32],
  approval: [480, 124],
};

const tauri = window.__TAURI__;
const invoke = (cmd, args) => (tauri ? tauri.core.invoke(cmd, args) : Promise.resolve(null));
const listen = (evt, fn) => tauri && tauri.event.listen(evt, (e) => fn(e.payload));

const $ = (sel) => document.querySelector(sel);
const notch = $("#notch");

// ---------- App state ----------
const state = {
  hovering: false,
  media: null, // latest MediaState from Rust
  art: {}, // track_id -> data URL
  approvals: [], // queue of cards; first one is shown
  alert: null, // { text, until }
  tab: "media", // which expanded tab: "media", "timer", "clip", "phone", "usage" or "tools"
  dragging: false, // files are being dragged over the notch
  staged: [], // dropped file paths waiting for a tool
  busy: null, // tool id while picking/working
  toolsMore: false, // Convert tab shows all tools instead of the chosen 4
  picking: false, // the file picker is open (nothing is being worked on yet)
  result: null, // { ok, message, detail, output } from the last job
  dropAt: 0, // when files were last dropped (to ignore the drop's own mouse-up)
  doneUntil: 0, // keep the notch open to show a finished job until then
  clips: [], // clipboard history from Rust, newest first: { id, text }
  copiedId: null, // entry just clicked (flashes green)
  shotBusy: false, // full-screen screenshot being taken
  typing: false, // typing in the Timer tab to-do box (notch takes the keyboard, stays open)
  shot: null, // { ok, message, detail, output } from the last screenshot
  phone: null, // { url, qr } once the phone receiver runs, or { error }
  received: [], // things from the phone, newest first (max 20): { kind, name, detail, output }
  // Defaults until Rust sends the saved settings.
  settings: { auto_hide: true, hover_delay_ms: 150, show_music: true, claude_alerts: true, clipboard_history: true,
    notch_tools: DEFAULT_NOTCH_TOOLS },
};

// The music to show, or null if there's none or Music is turned off.
const music = () => (state.settings.show_music ? state.media : null);

function applySettings(s) {
  if (!s) return;
  state.settings = s;
  render();
}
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
function mode() {
  if (state.approvals.length) return "approval";
  if (state.hovering || state.dragging || state.shotBusy || state.typing || stayOpen()) {
    return state.tab === "media" ? "expanded" : state.tab;
  }
  if (state.alert && Date.now() < state.alert.until) return "alert";
  // Auto-hide: shrink to a thin line so the notch never covers browser tabs
  // or close buttons. Hover it to open. Plain black, no colors.
  if (state.settings.auto_hide) return "line";
  if (activeClock()) return "counting";
  if (music()) return "playing";
  return "idle";
}

// ---------- Smooth size changes (v0.9.4) ----------
// The notch used to animate width/height in CSS. That makes the browser re-do the layout
// every frame, so whenever the page was busy (new usage numbers, music update…) the notch
// froze for a few frames and then jumped. Now:
//   1. #notch gets its size at once (inline style; growing = the new size, shrinking =
//      stays big until the animation ends, so old content doesn't squash);
//   2. the black shape (.bg) starts scaled to look like the OLD size and animates
//      transform: scale to the NEW size. Transforms run on the GPU compositor, at the
//      screen's refresh rate, without waiting for JavaScript.
let shape = null; // { w, h, r } = the layout size #notch has right now
let shapeTimer = 0;
let sizeAnim = ""; // "growing" / "shrinking" while the shape animates (CSS uses it)
const RESIZE_MS = 420; // same as the 0.42s in the transition below
let shapeToken = 0;
// `ready` = promise that resolves once Rust has made room for the new size (window
// region, hover.rs). The grow animation starts only then, so it's never cut off.
function resizeNotch(w, h, r, ready) {
  const bg = notch.querySelector(".bg");
  const set = (sw, sh, sr) => {
    notch.style.width = sw + "px";
    notch.style.height = sh + "px";
    notch.style.setProperty("--r", sr + "px");
    shape = { w: sw, h: sh, r: sr };
  };
  clearTimeout(shapeTimer);
  if (!shape) { set(w, h, r); return; } // first draw: no animation
  // What the user sees right now (mid-animation included).
  const box = bg.getBoundingClientRect();
  const vw = Math.max(1, box.width), vh = Math.max(1, box.height);
  // Layout box for the animation: big enough for both old and new looks.
  const lw = Math.max(vw, w), lh = Math.max(vh, h);
  const grows = lw === w && lh === h;
  set(Math.round(lw), Math.round(lh), grows ? r : shape.r);
  // Going down to a small pill: hide the new small content until the shape is small.
  // growing: content waits a moment so it doesn't stick out of the still-small shape.
  // shrinking to a small pill: new small content waits until the shape is small.
  notch.classList.remove("growing", "shrinking");
  sizeAnim = grows ? "growing" : h <= 40 ? "shrinking" : "";
  if (sizeAnim) notch.classList.add(sizeAnim);
  // Start: looks exactly like the old size (no visible change yet).
  bg.style.transition = "none";
  bg.style.transform = `scale(${vw / shape.w}, ${vh / shape.h})`;
  const token = ++shapeToken;
  const lw2 = shape.w, lh2 = shape.h;
  const go = () => {
    if (token !== shapeToken) return; // a newer resize took over
    bg.getBoundingClientRect(); // apply the start size before animating
    bg.style.transition = `transform ${RESIZE_MS}ms var(--ease)`;
    bg.style.transform = `scale(${w / lw2}, ${h / lh2})`;
    shapeTimer = setTimeout(finish, RESIZE_MS + 20);
  };
  // Growing: wait for Rust (a few ms; give up waiting after 60 ms). Shrinking: go now.
  if (grows && ready) {
    let started = false;
    const once = () => { if (!started) { started = true; go(); } };
    ready.then(once, once);
    setTimeout(once, 60);
  } else go();
  function finish() {
    // Animation done: real size = target size, no scale.
    bg.style.transition = "none";
    bg.style.transform = "none";
    set(w, h, r);
    sizeAnim = "";
    notch.classList.remove("growing", "shrinking");
  }
}

let lastMode = null;
let lastRect = "";
let lastPinned = null;
function render() {
  const m = mode();
  notch.className = m;
  if (sizeAnim) notch.classList.add(sizeAnim); // className just wiped it
  notch.classList.toggle("is-playing", !!music()?.playing);
  notch.classList.toggle("no-media", !music());
  notch.classList.toggle("dragging", state.dragging);
  notch.classList.toggle("tm-stopwatch", clocks.kind === "stopwatch");
  notch.classList.toggle("tm-running", shownClock().running);
  notch.classList.toggle("choosing", state.staged.length > 0 && !state.busy);
  // "working" (sliding bar) only once files are chosen, not while the
  // file picker is still open.
  notch.classList.toggle("working", !!state.busy && !state.picking);
  notch.classList.toggle("picking", state.picking);
  notch.classList.toggle("clock-running", !!activeClock());

  // While asking for approval or a PDF choice (or working on one), stay
  // clickable even if the mouse is away.
  const pinned = m === "approval" || (m === "tools" && stayOpen()) || state.typing;
  // Convert tab: "More" closes again once the notch closes.
  if (m !== "tools") state.toolsMore = false;
  // Convert tab height: one row of big buttons, or a taller grid of all tools.
  SIZES.tools[1] = toolLayout().height;
  notch.style.setProperty("--tl-h", SIZES.tools[1] + "px");
  // AI usage tab: height fits the tools actually found (1 tool = short notch,
  // no big empty gap). Each row is 40px + 6px gap; 64px = top tabs + footer.
  // No tools found -> the tall "nothing found" card, so keep 200.
  const found = usage.data ? usage.data.tools.filter((t) => t.found).length : 0;
  SIZES.usage[1] = found ? Math.min(200, 64 + 46 * found) : 200;
  notch.style.setProperty("--us-h", SIZES.usage[1] + "px");
  if (m !== lastMode || SIZES[m].join() !== lastRect) {
    lastMode = m;
    lastRect = SIZES[m].join();
    const [w, h] = SIZES[m];
    // Tell Rust which rectangle is "the notch" (hover + the window's clickable/drawn
    // area), then animate to the new size (waits for Rust when growing).
    const ready = invoke("set_hit_rect", { rect: { x: (WIN_W - w) / 2, y: 0, w, h } });
    resizeNotch(w, h, m === "line" ? 6 : h <= 40 ? 14 : 26, ready);
  }
  {
    // Only tell Rust when it actually changes (not on every tab switch).
    if (pinned !== lastPinned) {
      lastPinned = pinned;
      invoke("set_pinned", { pinned });
    }
  }

  renderMedia();
  renderApproval();
  renderTools();
  renderClocks();
  renderClip();
  renderPhone();
  renderUsage(m);
  if (state.alert) {
    const icon = state.alert.icon || "✳";
    $(".alert-text").innerHTML = `<b>${icon}</b>${escapeHtml(state.alert.text)}`;
  }
}

// ---------- Clock ----------
function tickClock() {
  const now = new Date();
  const time = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  $(".compact-time").textContent = time;
  $(".big-time").textContent = time;
  $(".date").textContent = now.toLocaleDateString([], {
    weekday: "short", day: "numeric", month: "short",
  });
  // Alerts expire on their own.
  if (state.alert && Date.now() >= state.alert.until) {
    state.alert = null;
    render();
  }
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
  clearTimeout(collapseTimer);
  clearTimeout(expandTimer);
  if (inside) {
    // Wait a moment before opening, so flicking the mouse up to a browser
    // tab or a close button doesn't pop the notch open by accident.
    expandTimer = setTimeout(() => {
      state.hovering = true;
      render();
    }, state.settings.hover_delay_ms);
  } else {
    // Small delay so a mouse wiggle at the edge doesn't flicker.
    collapseTimer = setTimeout(() => {
      state.hovering = false;
      render();
    }, 250);
  }
});

// ---------- Music ----------
function setMedia(m) {
  // Keep only the current track's art. Keeping every track's art (each a big
  // base64 picture) grew memory forever. Rust resends art on every track change.
  if (m && m.art) state.art = { [m.track_id]: m.art };
  state.media = m;
  render();
}
listen("media", setMedia);
invoke("get_media").then((m) => m && setMedia(m));

function renderMedia() {
  const m = music();
  if (!m) return;
  const art = state.art[m.track_id] || NO_ART;
  for (const img of [$(".art"), $(".mini-art")]) {
    if (img.getAttribute("src") !== art) img.src = art;
  }
  $(".title").textContent = m.title;
  $(".artist").textContent = m.artist || prettyApp(m.app);
}

// The progress bar moves smoothly between the once-a-second updates.
function tickProgress() {
  const m = state.media;
  if (m && m.duration_ms > 0) {
    let pos = m.position_ms;
    if (m.playing && m.updated_at_ms > 0) pos += Date.now() - m.updated_at_ms;
    pos = Math.min(Math.max(pos, 0), m.duration_ms);
    $(".fill").style.width = `${(pos / m.duration_ms) * 100}%`;
    $(".pos").textContent = fmt(pos);
    $(".dur").textContent = fmt(m.duration_ms);
  }
  requestAnimationFrame(tickProgress);
}
requestAnimationFrame(tickProgress);

document.querySelectorAll("[data-media]").forEach((btn) =>
  btn.addEventListener("click", () => {
    const action = btn.dataset.media;
    // Flip the icon right away; the next update from Windows confirms it.
    if (action === "toggle" && state.media) {
      state.media.playing = !state.media.playing;
      render();
    }
    invoke("media_control", { action });
  })
);

// ---------- Claude Code approvals ----------
listen("approval", (card) => {
  state.approvals.push(card);
  render();
});
listen("approval-closed", (id) => {
  state.approvals = state.approvals.filter((c) => c.id !== id);
  render();
});

function renderApproval() {
  const card = state.approvals[0];
  if (!card) return;
  // card.agent = "Claude" or "Codex" (both send approvals to Notchy).
  $(".ask-agent").textContent = card.agent || "Claude";
  $(".ask-project").textContent = card.project;
  $(".ask-summary").textContent = card.summary;
  $(".ask-summary").title = card.summary;
  const more = state.approvals.length - 1;
  $(".ask-more").textContent = more > 0 ? `+${more} more` : "";
  $(".always").classList.toggle("hidden", !card.can_always);
}

document.querySelectorAll("[data-decision]").forEach((btn) =>
  btn.addEventListener("click", () => {
    const card = state.approvals.shift();
    if (!card) return;
    invoke("resolve_approval", { id: card.id, decision: btn.dataset.decision });
    render();
  })
);

// "Claude finished" / "Claude needs you" pops up for a few seconds.
listen("claude-alert", (a) => {
  if (!state.settings.claude_alerts) return;
  const text = a.kind === "done" ? `${a.project} · Finished` : `${a.project} · ${a.message}`;
  state.alert = { text, until: Date.now() + 5000 };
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

function renderClocks() {
  const showing = clocks.kind === "timer" ? clockText(timerLeft(), true) : clockText(stopwatchElapsed());
  $(".tm-display").textContent = showing;
  document.querySelectorAll("[data-kind]").forEach((b) =>
    b.classList.toggle("on", b.dataset.kind === clocks.kind)
  );
  const a = activeClock();
  if (a) {
    $(".count-time").textContent =
      a === "timer" ? clockText(timerLeft(), true) : clockText(stopwatchElapsed());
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
//  - normally:      the 4 tools chosen in Settings + "More"
// Up to 5 buttons: one row of big buttons (164px, like before).
// More than 5: a grid of small tiles, 5 per row. Each row is 46px + 6px gap;
// 84px = tabs on top + status line + padding. Must match styles.css.
function toolLayout() {
  let ids;
  if (state.staged.length) ids = TOOLS.filter((t) => fits(t.id, state.staged)).map((t) => t.id);
  else if (state.toolsMore) ids = [...TOOLS.map((t) => t.id), "less"];
  else ids = [...notchTools(state.settings.notch_tools), "more"];
  const compact = ids.length > 5;
  const height = compact ? 84 + 52 * Math.ceil(ids.length / 5) : 164;
  return { ids, compact, height };
}

// Rebuild the buttons only when the list changes (keeps hover states calm).
let gridKey = "";
function buildToolGrid({ ids, compact }) {
  const key = ids.join() + compact;
  if (key === gridKey) return;
  gridKey = key;
  const grid = $(".tool-grid");
  grid.classList.toggle("compact", compact);
  grid.innerHTML = ids.map((id) => {
    const t = toolById[id] || MORE_BUTTONS[id];
    return `<button data-tool="${id}" title="${escapeHtml(t.title)}">` +
      `<svg viewBox="0 0 24 24">${t.icon}</svg><span>${escapeHtml(t.label)}</span></button>`;
  }).join("");
}

document.querySelectorAll("[data-tab]").forEach((btn) =>
  btn.addEventListener("click", () => {
    state.tab = btn.dataset.tab;
    state.toolsMore = false;
    if (state.tab === "phone") startPhone();
    render();
  })
);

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
    state.doneUntil = Date.now() + 5000; // keep it open to show the result
    // Mouse is away (it went to the file picker): say it in the small pill too.
    if (!state.hovering) {
      state.alert = { text: r.message, until: Date.now() + 5000, icon: "✓" };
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
  state.dragging = true;
  state.tab = "tools";
  render();
});
listen("tauri://drag-leave", () => {
  state.dragging = false;
  render();
});
listen("tauri://drag-drop", (p) => {
  state.dragging = false;
  state.dropAt = Date.now();
  state.tab = "tools";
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

let renderedClips = null;
function renderClip() {
  const box = $(".clips");
  const off = !state.settings.clipboard_history;
  box.classList.toggle("off", off);
  box.classList.toggle("empty", off || !state.clips.length);
  $(".clip-empty").textContent = off
    ? "Clipboard history is off (Settings)"
    : "Copy some text and it shows up here";
  // Only rebuild the list when it changed (keeps the scroll position).
  if (renderedClips !== state.clips) {
    renderedClips = state.clips;
    const list = $(".clip-list");
    list.textContent = "";
    for (const item of state.clips) {
      const b = document.createElement("button");
      // One line, spaces squashed; the full text is in the tooltip.
      b.textContent = item.text.replace(/\s+/g, " ").trim();
      b.title = item.text.length > 400 ? item.text.slice(0, 400) + "…" : item.text;
      b.dataset.id = item.id;
      list.append(b);
    }
  }
  document.querySelectorAll(".clip-list button").forEach((b) =>
    b.classList.toggle("copied", +b.dataset.id === state.copiedId)
  );

  const st = $(".shot-status");
  const r = state.shot;
  let html = "Copy text and it lands in the list · click one to copy it again";
  if (state.shotBusy) html = "Taking screenshot…";
  else if (r && r.ok) html = `<b>${escapeHtml(r.message)}</b>${r.detail ? " · " + escapeHtml(r.detail) : ""}`;
  else if (r) html = "! " + escapeHtml(r.message);
  st.querySelector(".ss-text").innerHTML = html;
  st.classList.toggle("can-show", !!(r && r.output) && !state.shotBusy);
  document.querySelector('[data-shot="full"]').classList.toggle("busy", state.shotBusy);
}

// Click an entry: copy it again (it moves to the top).
$(".clip-list").addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (!b) return;
  const id = +b.dataset.id;
  invoke("clip_copy", { id }).then(() => {
    state.copiedId = id;
    render();
    setTimeout(() => {
      if (state.copiedId === id) state.copiedId = null;
      render();
    }, 900);
  });
});
$(".clips-clear").addEventListener("click", () => invoke("clip_forget", { id: null }));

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
    if (!state.hovering) state.alert = { text: r.message, until: Date.now() + 4000, icon: "✓" };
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
// steal focus from your app). Clicking the box asks Rust to allow it
// (guard.rs set_typing); leaving the box (click elsewhere, Esc) gives it back.
// The notch stays open while you type.
const taskInput = $(".task-input");
taskInput.addEventListener("pointerdown", () => {
  if (state.typing) return;
  state.typing = true;
  invoke("set_typing", { on: true }).finally(() => taskInput.focus());
  render();
});
taskInput.addEventListener("blur", () => {
  if (!state.typing) return;
  state.typing = false;
  invoke("set_typing", { on: false });
  render();
});
taskInput.addEventListener("keydown", (e) => { if (e.key === "Escape") taskInput.blur(); });

$(".task-add").addEventListener("submit", (e) => {
  e.preventDefault();
  const text = $(".task-input").value.trim();
  if (!text) return;
  tasks.unshift({ id: Date.now(), text, done: false });
  tasks = tasks.slice(0, 50);
  $(".task-input").value = "";
  saveTasks();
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

$(".ss-show").addEventListener("click", () => {
  if (state.shot?.output) invoke("pdf_reveal", { path: state.shot.output });
});

// ---------- AI usage tab ----------
// Rust (src-tauri/src/usage.rs) reads the Claude Code / Codex / OpenCode log
// files and returns { now, tools: [{ id, name, found, meters, block_tokens,
// week_tokens, week_cost, last_active }] }. We ask when the tab is showing
// and the numbers are more than a minute old.
const usage = { data: null, at: 0, loading: false, drawnAt: -1, drewAt: 0 };
setInterval(() => lastMode === "usage" && render(), 30000); // keep "resets in" fresh

function loadUsage() {
  if (usage.loading) return;
  usage.loading = true;
  invoke("usage_read")
    .then((d) => { if (d) usage.data = d; })
    .finally(() => { usage.loading = false; usage.at = Date.now(); render(); });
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
  if (lastMode === "usage") loadUsage();
});

let wasUsage = false;
function renderUsage(m) {
  const showing = m === "usage";
  if (showing && !usage.loading && Date.now() - usage.at > 60000) loadUsage();
  // Bars grow from 0 each time the tab opens (the "fill up" animation).
  const opened = showing && !wasUsage;
  wasUsage = showing;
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
  // Footer says where Claude's % comes from (claude_login.rs asks Anthropic with
  // your Claude Code login; everything else is read from log files on this PC).
  $(".us-foot").textContent = {
    ok: "Claude % live from your Claude login · rest from logs on this PC",
    expired: "Claude login expired · open Claude Code once to renew it",
    none: "Log in to terminal Claude Code once for the real Claude %",
    failed: "Couldn't reach Claude for live % · showing estimates",
  }[d.login] || "From logs on this PC";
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
      if (!t.found) sub = "Not found on this PC";
      else if (!t.week_tokens) sub = "No use in the last 7 days";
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
            return `<div class="us-meter ${mt.kind}" title="${tip}">
              <span class="us-lbl">${escapeHtml(mt.label)}</span>
              <div class="us-bar"><i data-w="${pct}"></i></div>
              <span class="us-val">${val}</span></div>`;
          }
          // Our own estimate (Claude) is marked with "~" and a tip.
          const val = mt.real ? `<b>${Math.round(pct)}%</b>` : `<b>~${Math.round(pct)}%</b>`;
          const when = left != null && left > 0 ? ` · ${shortTime(left)}` : "";
          const cls = (mt.real ? "" : " guess") + (mt.real && pct >= 90 ? " full" : mt.real && pct >= 75 ? " warn" : "");
          const tip = mt.real
            ? `Used ${pct.toFixed(1)}% of the ${mt.label} limit` + (when ? `, resets in ${shortTime(left)}` : "")
            : (mt.label === "week" ? "Estimate: last 7 days compared with your busiest earlier week" : "Estimate: this 5-hour block compared with your busiest earlier block");
          return `<div class="us-meter${cls}" title="${escapeHtml(tip)}">
            <span class="us-lbl">${escapeHtml(mt.label)}</span>
            <div class="us-bar"><i data-w="${pct}"></i></div>
            <span class="us-val">${val}${when}</span></div>`;
        })
        .join("");
      if (!t.found) meters = "";
      else if (!meters) {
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
        const hint = t.id === "claude" ? `<div class="us-hint">Learning your limit after a few sessions…</div>` : "";
        meters = `<div class="us-none" title="Claude doesn't save its real limit on your PC. After a few sessions Notchy can estimate it.">${escapeHtml(txt)}${hint}</div>`;
      }
      return `<div class="us-row${live ? " live" : ""}${t.found ? "" : " missing"}" data-id="${escapeHtml(t.id)}">
        <div class="us-who">${buddySvg(t.id)}<div class="us-txt"><div class="us-name"><span class="us-dot"></span>${escapeHtml(t.name)}</div>
        <div class="us-sub">${escapeHtml(sub)}</div></div></div>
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
  state.alert = { text, until: Date.now() + 5000, icon: "📱" };
  render();
});

let renderedQr = null;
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
let renderedList = null;
// Click a row → open Explorer with that file selected.
$(".ph-list").addEventListener("click", (e) => {
  const r = state.received[e.target.closest(".ph-item")?.dataset.i];
  if (r?.output) invoke("pdf_reveal", { path: r.output });
});

// ---------- Helpers ----------
// Shown when the app gives no album art: a music note on dark grey.
const NO_ART =
  "data:image/svg+xml," +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><rect width="48" height="48" fill="#232327"/>' +
      '<path d="M20 14v14.5a5 5 0 1 0 2 4V20h10v-6z" fill="#6b6b72"/></svg>'
  );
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
// Open src/index.html in a normal browser with
// ?demo=idle|playing|expanded|approval|alert|tools|tools-more|tools-staged|
//       tools-staged-images|tools-done|tools-working|timer|stopwatch|counting|clip|phone|usage
// to see each state without running the app.
const demo = new URLSearchParams(location.search).get("demo");
if (!tauri && demo) {
  document.body.style.background = "linear-gradient(160deg,#9ec5ff,#2f6fd6)";
  if (demo !== "idle") {
    state.media = {
      track_id: "x", title: "Midnight Drive", artist: "Neon Harbour", app: "Spotify.exe",
      playing: true, position_ms: 62000, duration_ms: 214000, updated_at_ms: Date.now(),
    };
  }
  if (demo === "expanded") state.hovering = true;
  if (demo.startsWith("tools")) {
    state.hovering = true;
    state.tab = "tools";
  }
  if (demo === "timer" || demo === "stopwatch") {
    state.hovering = true;
    state.tab = "timer";
    clocks.kind = demo;
    if (demo === "stopwatch") {
      clocks.stopwatch = { running: true, elapsedMs: 0, startAt: Date.now() - 83000 };
    }
  }
  if (demo === "clip" || demo === "clip-full") {
    state.hovering = true;
    state.tab = "clip";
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
    state.hovering = true;
    state.tab = "phone";
    state.phone = {
      url: "http://192.168.1.23:47822/3f9a…/",
      qr: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#fff"/><path d="M1 1h3v3H1zM6 1h3v3H6zM1 6h3v3H1zM5 5h1v1H5zM7 6h1v2H7z"/></svg>',
    };
    if (demo === "phone") // ?demo=phone-empty shows the empty tray
      state.received = [
        { kind: "file", name: "IMG_2041.jpg", detail: "3.2 MB · Downloads › Notchy", output: "x" },
        { kind: "text", detail: "copied to clipboard" },
        { kind: "file", name: "Lecture notes week 4.pdf", detail: "880 KB · Downloads › Notchy", output: "y" },
      ];
  }
  if (demo === "usage-empty") {
    state.hovering = true;
    state.tab = "usage";
    usage.at = Date.now();
    usage.data = { now: Math.floor(Date.now() / 1000), tools: [
      { id: "claude", name: "Claude Code", found: false, meters: [] },
      { id: "codex", name: "Codex", found: false, meters: [] },
      { id: "opencode", name: "OpenCode", found: false, meters: [] },
    ] };
  }
  if (demo === "usage-new") {
    state.hovering = true;
    state.tab = "usage";
    usage.at = Date.now();
    usage.data = { now: Math.floor(Date.now() / 1000), tools: [
      { id: "claude", name: "Claude Code", found: true, block_tokens: 69000, block_resets_in: 15660,
        week_tokens: 69000, last_active: Math.floor(Date.now() / 1000) - 30, meters: [
          { label: "5h", kind: "time", tokens: 69000, resets_in: 15660 },
          { label: "week", kind: "learning", tokens: 69000 }] },
    ] };
  }
  if (demo === "usage") {
    state.hovering = true;
    state.tab = "usage";
    const now = Math.floor(Date.now() / 1000);
    usage.at = Date.now();
    usage.data = { now, tools: [
      { id: "claude", name: "Claude Code", found: true, block_tokens: 2.1e6, week_tokens: 48.3e6, last_active: now - 20,
        meters: [{ label: "5h", pct: 62, real: false, resets_in: 7800 }, { label: "week", pct: 55, real: false }] },
      { id: "codex", name: "Codex", found: true, block_tokens: 3.2e5, week_tokens: 4.1e6, last_active: now - 4000,
        meters: [{ label: "5h", pct: 81, real: true, resets_in: 2700 }, { label: "week", pct: 34, real: true, resets_in: 302400 }] },
      { id: "opencode", name: "OpenCode", found: true, block_tokens: 0, week_tokens: 6.5e5, week_cost: 1.84, last_active: now - 90000,
        meters: [{ label: "5h", kind: "time", tokens: 0 }, { label: "week", pct: 40, real: false, tokens: 6.5e5 }] },
    ] };
  }
  if (demo === "counting") {
    clocks.timer = { running: true, setMs: 1500000, leftMs: 0, endAt: Date.now() + 754000 };
  }
  if (demo === "tools-staged") state.staged = ["C:\\Users\\me\\Downloads\\invoice.pdf"];
  if (demo === "tools-staged-images") state.staged = ["C:\\Users\\me\\a.jpg", "C:\\Users\\me\\b.png"];
  if (demo === "tools-more") state.toolsMore = true;
  if (demo === "line") {
    state.media = { playing: true, title: "x", artist: "y", track_id: "t" };
  }
  if (demo === "tools-picking") {
    state.hovering = true;
    state.tab = "tools";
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
  if (demo === "approval") {
    state.approvals.push({
      id: 1, project: "api-server", tool: "Bash",
      summary: "Run: cargo test --workspace", can_always: true,
    });
  }
  render();
}
render();

// Everything is drawn: now Rust can show the window (no white flash).
requestAnimationFrame(() => invoke("ready"));
