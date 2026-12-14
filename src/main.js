// Notchy frontend. Plain JavaScript, no framework.
//
// The Rust side sends us events:
//   "hover"            -> true/false, cursor entered/left the notch
//   "media"            -> what's playing (or null)
//   "approval"         -> Claude Code wants permission
//   "approval-closed"  -> that request was answered/expired
//   "claude-alert"     -> Claude is waiting / finished
// and we call Rust "commands" with invoke().

const WIN_W = 560; // must match WIN_W in src-tauri/src/lib.rs

// Same sizes as styles.css, so we can tell Rust where the notch is
// without waiting for the animation to finish.
const SIZES = {
  idle: [190, 32],
  playing: [250, 32],
  alert: [320, 32],
  expanded: [460, 140],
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
function mode() {
  if (state.approvals.length) return "approval";
  if (state.hovering) return "expanded";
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
  if (state.alert) {
    $(".alert-text").innerHTML = `<b>✳</b>${escapeHtml(state.alert.text)}`;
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
function escapeHtml(s) {
  return s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}

// ---------- Browser preview ----------
// Open src/index.html in a normal browser with ?demo=idle|playing|expanded|approval|alert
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
