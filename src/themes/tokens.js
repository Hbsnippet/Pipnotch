// Token contract: CSS variables EVERY theme file must set (tests/themes.py checks this).
// Names follow Pipnotch's existing variables, which components already use everywhere.
// THEME_SPEC.md's card tokens (--card-*, --ink, --row-*, ...) are Sorbet-only here:
// in the other themes cards use the core surfaces, so they don't need them.
const THEME_TOKENS = [
  "--bg", "--s1", "--s2", "--s3", "--s4", "--hair",   // surfaces
  "--t1", "--t2", "--t3",                             // text
  "--a1", "--a2", "--a3", "--a-ink",                  // one accent family
  "--warn", "--danger", "--tint",
  "--agent-claude", "--agent-codex",                  // alert pill: which agent
];
// Shared defaults in theme.css (a theme may override): --fg, --font-ui, --grain*.
// Optional: --font-dot (timer digits; falls back to the normal font).
const SORBET_TOKENS = [
  "--card-tasks", "--card-focus", "--card-notes", "--card-calendar", "--card-media",
  "--card-system", "--card-toggles", "--card-clipboard", "--card-insights",
  "--ink", "--ink-2", "--ink-3", "--divider", "--row-bg", "--row-bg-hover", "--row-selected",
  "--btn-dark-bg", "--btn-dark-fg", "--toggle-on", "--bar-fill", "--grain", "--font-dot",
];
