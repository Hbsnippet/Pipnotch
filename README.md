# Notchy

A live notch for Windows 11. A small black pill sits at the top of your screen and:

- shows the **time**
- shows **what's playing** (Spotify, YouTube in a browser, Apple Music, anything Windows knows about), with album art and play/pause/next/previous on hover
- shows **Claude Code permission requests**, so you can Allow / Always / Deny without switching to the terminal
- tells you when **Claude finishes** or is waiting for you

Hover the pill to expand it. Clicks anywhere else go straight through to your apps.

## Install (no coding setup needed)

1. Open the repo on GitHub, go to **Actions**, then the latest green **Build Windows** run.
2. Download **notchy-windows** under *Artifacts*, unzip it, run the `.exe` installer.
3. Notchy starts at the top of your screen. Quit it from the tray icon (bottom-right, near the clock).

## Connect Claude Code

Copy the `hooks` block from [`hooks/claude-settings.json`](hooks/claude-settings.json) into
`%USERPROFILE%\.claude\settings.json` (create the file if it doesn't exist; if it already has
a `"hooks"` section, merge them).

Now when Claude Code asks for permission, the notch expands with the request:

| Button | What it does |
| --- | --- |
| **Allow** | Allow this one time |
| **Always** | Allow, and save the rule Claude Code suggests (e.g. always allow `npm test` here) |
| **Deny** | Block it; Claude is told it was denied |
| **Terminal** | Answer in the terminal like normal |

If Notchy isn't running, Claude Code just asks in the terminal as usual.

## Develop

Needs [Rust](https://rustup.rs), Node 20+, and on Windows the WebView2 runtime (already on Windows 11).

```sh
npm install
npm run dev     # run the app with live reload
npm run build   # make the installer
```

Preview the UI in any browser without Rust: open `src/index.html?demo=playing`
(also `idle`, `alert`, `expanded`, `approval`).

## How it works

| File | Job |
| --- | --- |
| `src/index.html`, `styles.css`, `main.js` | The notch you see. Plain HTML/CSS/JS. |
| `src-tauri/src/lib.rs` | Creates the window at the top-center, tray icon, starts everything. |
| `src-tauri/src/hover.rs` | Click-through: the window ignores the mouse except over the pill. |
| `src-tauri/src/media.rs` | Reads "now playing" from Windows (GSMTC API) and controls playback. |
| `src-tauri/src/approvals.rs` | Tiny local web server (127.0.0.1:47821) that Claude Code's hooks talk to. |
