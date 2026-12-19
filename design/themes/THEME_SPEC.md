# OkayNotchy theme system

## Final theme list
| id | status | notes |
|---|---|---|
| `graphite` | keep | current dark theme, port existing values into `themes/graphite.css` unchanged |
| `frost` | keep | current light/glass theme, port existing values into `themes/frost.css` unchanged |
| `sorbet` | NEW, premium | black shell + matte pastel grain cards (`themes/sorbet.css`) |
| `ember` | REMOVE | delete files, tokens, settings entry; migrate saved `ember` to `graphite` |

## Folder layout (one file per theme, nothing theme-specific inside components)
```
src/themes/
  tokens.ts        // TokenName union = the list of CSS variable names below
  index.ts         // registry: [{ id, label, premium, file }]
  graphite.css
  frost.css
  sorbet.css
```
Theme switch = set `document.documentElement.dataset.theme = id` + save to settings.
Components only use `var(--token)`. Any hardcoded hex in a component is a bug.

## Token contract (every theme must define all of these)
shell: `--shell-bg --shell-border --shell-radius --shell-shadow`
pills: `--pill-bg --pill-border --pill-icon --pill-icon-active --pill-active-bg`
cards: `--card-radius --card-pad --card-gap --card-tasks --card-focus --card-notes --card-calendar --card-media --card-system --card-toggles --card-clipboard --card-insights`
text: `--ink --ink-2 --ink-3 --divider`
rows: `--row-bg --row-bg-hover --row-selected`
buttons: `--btn-dark-bg --btn-dark-fg --btn-dark-hover --btn-soft-bg --toggle-on --toggle-off --toggle-knob`
bars: `--bar-track --bar-fill`
accents: `--accent-high --event-chip-bg --event-chip-fg`
texture: `--grain --grain-opacity --grain-blend` (graphite/frost set `--grain: none`)
type: `--font-ui --font-display --font-dot --fs-* --fw-*`
motion: `--ease --dur-fast --dur`

Each card sets its role color: `<div class="card" style="--card-color: var(--card-media)">`.
In graphite/frost all `--card-*` roles can point at the same surface color.

## Sorbet design rules (from the references)
1. Shell is near-black, cards float inside with 8px gaps. Cards never touch the shell edge.
2. Every card is a different pastel by role, all at similar lightness so none shouts.
3. Matte, not glossy: grain overlay + 1px inner top highlight only. No gradients, no shine sweep, no glass blur on cards.
4. Ink text is dark charcoal on pastel, never white (except on dark pill buttons and the highlighted calendar event chip).
5. Primary actions are dark translucent pills (`Start`, `Join Meet`), secondary are soft white pills.
6. Timer digits use a dot-matrix font (Doto). Big, centered, with a small "Ready" label under.
7. Top bar: left = app mark + icon toolbar pill, right = tab pill + close button.
8. Small drag handle (24×3px, `--ink-3`) centered at the top of each card.
9. Corner radius: shell 26, card 20, rows 12, pills 999.

## Fonts to bundle (offline, no CDN)
- Inter (UI), Doto (timer). Both OFL licensed, ship the .woff2 inside the app.
