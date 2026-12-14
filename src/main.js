// Notchy frontend. Plain JavaScript, no framework.
//
// The Rust side sends us events:
//   "hover"            -> true/false, cursor entered/left the notch
//   "media"            -> what's playing (or null)
//   "approval"         -> Claude Code wants permission
//   "approval-closed"  -> that request was answered/expired
//   "claude-alert"     -> Claude is waiting / finished
//   "tauri://drag-*"   -> files dragged onto the notch (PDF tab)
// and we call Rust "commands" with invoke().

const WIN_W = 560; // must match WIN_W in src-tauri/src/lib.rs

// Same sizes as styles.css, so we can tell Rust where the notch is
// without waiting for the animation to finish.
const SIZES = {
  idle: [190, 32],
  playing: [250, 32],
  alert: [320, 32],
  expanded: [460, 140],
  tools: [460, 164],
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
  tab: "media", // which expanded tab: "media" or "tools"
  dragging: false, // files are being dragged over the notch
  staged: [], // dropped file paths waiting for a tool
  busy: null, // tool name while picking/working
  result: null, // { ok, message, detail, output } from the last job
  // Defaults until Rust sends the saved settings.
  settings: { hover_delay_ms: 150, show_music: true, claude_alerts: true },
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
// an approval beats everything, then hover, then alerts, then music.
// While a PDF job runs (or its file picker is open) the notch stays open,
// even though the mouse has moved away to the picker.
function mode() {
  if (state.approvals.length) return "approval";
  if (state.hovering || state.dragging || state.busy) {
    return state.tab === "tools" ? "tools" : "expanded";
  }
  if (state.alert && Date.now() < state.alert.until) return "alert";
  if (music()) return "playing";
  return "idle";
}

let lastMode = null;
function render() {
  const m = mode();
  notch.className = m;
  notch.classList.toggle("is-playing", !!music()?.playing);
  notch.classList.toggle("no-media", !music());
  notch.classList.toggle("dragging", state.dragging);

  if (m !== lastMode) {
    lastMode = m;
    const [w, h] = SIZES[m];
    // Tell Rust which rectangle is "the notch" (for hover + click-through).
    invoke("set_hit_rect", { rect: { x: (WIN_W - w) / 2, y: 0, w, h } });
    // While asking for approval, stay clickable even if the mouse is away.
    invoke("set_pinned", { pinned: m === "approval" });
  }

  renderMedia();
  renderApproval();
  renderTools();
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
  if (m && m.art) state.art[m.track_id] = m.art;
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

// ---------- PDF tools ----------
// Rust does the work (src-tauri/src/pdf.rs). Here we only pick files,
// show progress and show the result.
const IMAGE_RE = /\.(jpe?g|png|webp|bmp|gif|tiff?)$/i;
const PDF_RE = /\.pdf$/i;
const BUSY_TEXT = {
  images: "Making PDF…", merge: "Merging…", split: "Splitting…",
  compress: "Compressing…", rotate: "Rotating…",
};

// Can this tool use these files as they are?
function fits(tool, paths) {
  if (!paths.length) return false;
  const pdfs = paths.every((p) => PDF_RE.test(p));
  if (tool === "images") return paths.every((p) => IMAGE_RE.test(p));
  if (tool === "merge") return pdfs && paths.length >= 2;
  return pdfs && paths.length === 1;
}

document.querySelectorAll("[data-tab]").forEach((btn) =>
  btn.addEventListener("click", () => {
    state.tab = btn.dataset.tab;
    render();
  })
);

document.querySelectorAll("[data-tool]").forEach((btn) =>
  btn.addEventListener("click", () => runTool(btn.dataset.tool))
);

async function runTool(tool) {
  if (state.busy) return;
  state.busy = tool;
  state.result = null;
  render();
  try {
    // Use the dropped files if they fit this tool, otherwise ask for files.
    let paths = fits(tool, state.staged) ? state.staged : null;
    if (!paths) {
      paths = (await invoke("pdf_pick", { tool })) || [];
      if (!paths.length) return; // cancelled
    }
    const r = await invoke("pdf_run", { tool, paths });
    state.staged = [];
    state.result = { ok: true, ...r };
    // Mouse is away (it went to the file picker): say it in the small pill too.
    if (!state.hovering) {
      state.alert = { text: r.message, until: Date.now() + 5000, icon: "✓" };
    }
  } catch (err) {
    state.result = { ok: false, message: String(err) };
  } finally {
    state.busy = null;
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
  if (state.busy) {
    html = escapeHtml(BUSY_TEXT[state.busy] || "Working…");
  } else if (state.dragging) {
    html = "Drop to add";
  } else if (staged.length) {
    const what = staged.length === 1 ? baseName(staged[0]) : `${staged.length} files`;
    html = `<b>${escapeHtml(what)}</b> ready · pick a tool`;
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
// ?demo=idle|playing|expanded|approval|alert|tools|tools-staged|tools-done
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
  if (demo === "tools-staged") state.staged = ["C:\\Users\\me\\Downloads\\invoice.pdf"];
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
