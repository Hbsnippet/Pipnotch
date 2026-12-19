// Theme registry: the ONE list of themes, shared by the notch (main.js) and Settings
// (settings.js). Plain <script> (Notchy has no bundler, so no .ts). Each theme's colours live
// in its own CSS file; the HTML pages link every file listed here (see index.html).
// To add a theme: make src/themes/<id>.css (set every token in tokens.js), add it here,
// and add a <link> in index.html and settings.html.
// premium: shown with a "Premium" tag in Settings. Nothing is locked; it's a label.
const THEME_LIST = [
  { id: "graphite", label: "Graphite", mood: "Silver on black", file: "themes/graphite.css" },
  { id: "frost", label: "Frost", mood: "Ice blue, winter", snow: true, file: "themes/frost.css" },
  { id: "champagne", label: "Champagne", mood: "Gold and cream", file: "themes/champagne.css" },
  { id: "sorbet", label: "Sorbet", mood: "Matte pastel cards", premium: true, file: "themes/sorbet.css" },
];
const THEME_IDS = THEME_LIST.map((t) => t.id);
// Saved ids that no longer exist (removed themes) fall back to the default.
const themeId = (id) => (THEME_IDS.includes(id) ? id : "graphite");
