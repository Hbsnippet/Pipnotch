// Every widget the Home tab can show, in one list. Used by the notch (home.js)
// and the settings page (settings.js), so both always agree.
//   slots: how much room it takes. The Home tab has HOME_SLOTS slots in a row,
//          so e.g. Music (2) + one small widget (1) fills it.
//   icon:  SVG drawn with stroke (24x24 box), like the tab icons.
const HOME_SLOTS = 3;
const WIDGETS = [
  { id: "music", label: "Music", slots: 2, title: "What's playing, with controls",
    icon: '<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>' },
  { id: "stats", label: "System", slots: 1, title: "CPU, memory and network speed",
    icon: '<rect x="4" y="4" width="16" height="16" rx="2"/><path d="M9 9h6v6H9zM9 1v3M15 1v3M9 20v3M15 20v3M1 9h3M1 15h3M20 9h3M20 15h3"/>' },
  { id: "battery", label: "Battery", slots: 1, title: "Battery level and charging",
    icon: '<rect x="2" y="7" width="17" height="10" rx="2"/><path d="M22 11v2M6 10v4M9.5 10v4"/>' },
  { id: "notes", label: "Notepad", slots: 1, title: "A quick note, saved on this PC",
    icon: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6M8 13h8M8 17h5"/>' },
  { id: "tasks", label: "Tasks", slots: 1, title: "Your to-do list (same as the Timer tab)",
    icon: '<path d="M9 6h11M9 12h11M9 18h11"/><path d="M3.5 6l1 1 2-2M3.5 12l1 1 2-2M3.5 18l1 1 2-2"/>' },
  { id: "focus", label: "Focus", slots: 1, title: "Start a 25-minute focus timer",
    icon: '<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M9 2h6"/>' },
  { id: "calendar", label: "Calendar", slots: 1, title: "This month, today marked",
    icon: '<rect x="3" y="4" width="18" height="18" rx="2"/><path d="M16 2v4M8 2v4M3 10h18"/>' },
  { id: "clock", label: "Clock", slots: 1, title: "Big clock with the date",
    icon: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>' },
];
const DEFAULT_HOME_WIDGETS = ["music", "stats"]; // = 3 slots, full row

// Keep only known widgets, no doubles, and only as many as fit.
function fitWidgets(ids) {
  const out = [];
  let used = 0;
  for (const id of ids || []) {
    const w = WIDGETS.find((x) => x.id === id);
    if (!w || out.includes(id) || used + w.slots > HOME_SLOTS) continue;
    out.push(id);
    used += w.slots;
  }
  return out;
}

// Tabs that can be turned off in Settings (Home always stays).
const OPTIONAL_TABS = [
  { id: "media", label: "Media" },
  { id: "timer", label: "Timer + to-do" },
  { id: "clip", label: "Clip · clipboard and file shelf" },
  { id: "capture", label: "Capture · screenshot, snip and record" },
  { id: "phone", label: "Phone" },
  { id: "usage", label: "AI usage" },
  { id: "agents", label: "Agents · live coding agents" },
  { id: "tools", label: "Convert" },
];

// Default settings, the same values as Settings::default() in settings.rs. The notch uses
// them until Rust sends the saved settings; the settings page for the browser preview and Reset.
const DEFAULT_SETTINGS = {
  launch_at_startup: true, hide_in_fullscreen: true, auto_hide: true, hover_delay_ms: 150,
  show_music: true, claude_alerts: true, clipboard_history: true,
  notch_tools: DEFAULT_NOTCH_TOOLS, home_widgets: DEFAULT_HOME_WIDGETS, hidden_tabs: ["phone", "tools", "capture"],
  live_activities: true, companion_motion: true, lyrics: true, cover_search: false,
  show_wifi: true, show_bluetooth: true, show_recent: true, radio_controls: true,
  theme: "sorbet", snow: true, companion: "pip", tabs_configured: true, agents_asked: false, limits_ok: false, agent_reply_wait: 0,
  shortcuts: { home: "Ctrl+Alt+N", clip: "Ctrl+Alt+V", usage: "Ctrl+Alt+L", timer: "Ctrl+Alt+T",
    media: "Ctrl+Alt+M", tools: "Ctrl+Alt+C", playpause: "Ctrl+Alt+P", snip: "Ctrl+Alt+S" },
};
