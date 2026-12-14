# Handoff

_Last updated: 2026-12-14 (v0.5.1 click/stuck-mouse fix)_

## Done
### v0.1
- Notch window: transparent, always on top, top-center, click-through except the pill, tray Quit.
- States: clock (idle), music playing (art + animated bars), alert ("Claude finished"),
  expanded on hover (date/time, art, title, artist, progress, prev/play/next), approval card.
- Music via Windows GSMTC: title, artist, art, position, controls.
- Claude Code approvals over http hooks: Allow / Always (saves the suggested rule) / Deny /
  Terminal. Queue with "+N more". Notification + Stop hooks show a 5 s alert.
- GitHub Actions builds the Windows installer (first two runs on `main` succeeded).

## v0.2: fixes for common notch-app annoyances (`src-tauri/src/guard.rs`)
- Hides while a full-screen app/game/video is in front (unless an approval is waiting).
- 150 ms hover delay so the notch doesn't pop open by accident.
- Clicks don't steal focus (WS_EX_NOACTIVATE); not in Alt+Tab (WS_EX_TOOLWINDOW).
- Re-centers on resolution/scaling/monitor changes; re-asserts always-on-top every 2 s.
- Single instance (tauri-plugin-single-instance).
- Window shown only after the page has drawn (`ready` command): no white flash.

## v0.3: settings + start with Windows (`src-tauri/src/settings.rs`, `src/settings.*`)
- Tray menu: Settings… / Quit. Launching Notchy again also opens Settings.
- Options: Start with Windows (default on, tauri-plugin-autostart), Hide in full screen,
  Hover delay (0/150/350/600 ms), Music on/off, Claude alerts on/off.
- Saved to %APPDATA%\dev.notchy.app\settings.json; changes apply instantly (`settings` event).

## v0.4: PDF tab (`src-tauri/src/pdf.rs`)
- Expanded notch now has tabs: **Media | PDF**.
- PDF tab: Images → PDF, Merge, Split, Compress, Rotate. All offline (`src-tauri/src/pdf.rs`).
- Click a tool → Windows file picker → result saved next to the input
  (`name-compressed.pdf`, `name-merged.pdf`, `name-pages/` folder, ...). Never overwrites.
- Or drag files from Explorer onto the notch: matching tools light up, click one.
- "Show" opens Explorer at the result. If the mouse is away, a small "✓ Saved ..." pill shows.

## v0.5: Timer tab (frontend only, `src/main.js` "Timer + stopwatch")
- Tabs are now Media | Timer | PDF.
- Timer: presets 1/5/10/25 min, +1 min, start/pause, reset. Stopwatch: start/pause/reset.
- While running and the mouse is away, the small pill shows ⏱ and the time left.
- When the timer ends: "⏱ Time's up" pill for 12 s and a 3-beep chime (made in code).
- Not saved: closing Notchy forgets a running timer.

## v0.5.1: fix for clicks/tabs/timer not working (`hover.rs`, `main.js` render)
- Bug: any mode change (e.g. clicking the Timer tab) called `set_pinned(false)`, which made the
  window click-through while the mouse was still on it, so later clicks went to the desktop
  (no pointer, "stuck" mouse, tabs/timer dead). Also, while an approval was open, Rust re-set
  click-through 25x/sec, and each Tauri call wipes our Win32 styles (NOACTIVATE/TOOLWINDOW).
- Fix: only the hover thread turns click-through on/off, only when it changes, then re-applies
  our window styles. `set_pinned` just stores a flag; main.js sends it only when it changes.
- Verified here: Windows `cargo check` clean; browser test clicking tabs + starting timer ok.
- NOT verified: real feel on Windows (owner must test: click tabs, start timer, approvals).

## Verified
- `cargo check` for Windows: clean, no warnings.
- Browser screenshots of all 5 states look right.
- Hook server on Linux: `/health` ok, `/notify` 200, `/permission` waits for a decision.
- GitHub Actions Windows build: v0.1 passed.
- v0.3 Windows `cargo check` clean; settings page screenshot ok, no JS errors.
- v0.2 Windows `cargo check` clean; Linux run ok. Single instance NOT testable here (no D-Bus).

- v0.4 PDF: `cargo test --release pdf` passes; outputs checked with pdfinfo/pdftoppm.
- v0.5 Timer: browser test with a fake clock: count-down, +1m, pill while away, "Time's up".
- Branch `claude/epic-bohr-6a7ejv` has main merged in; Windows `cargo check` clean.

## Not verified yet (needs the owner's Windows PC)
- v0.5: the chime is audible in the real app (WebView2 sound).
- v0.3: Start with Windows survives a reboot; settings persist; toggles apply live.
- v0.2: full-screen hiding (games, F11 browser, YouTube full screen), no focus steal on click,
  absent from Alt+Tab, second launch does nothing, re-center after changing resolution.
- Real music reading/controls, hover + click-through feel, DPI/multi-monitor placement.
- Clicking Allow/Deny/Always in a real Claude Code session.

## Ideas for next
1. Alarm at a clock time (timer tab), remember timer across restarts.
2. File shelf (drop files on the notch, drag them back out).
3. Keyboard shortcuts for approvals (careful: the notch window isn't focused).
4. AI usage meter (Claude/Codex limits).
5. Auto-update.
6. Volume/brightness display, battery + Bluetooth levels, clipboard history, themes.
7. More PDF tools: PDF → images (needs a renderer, e.g. pdfium), page numbers,
   extract/delete pages, password protect/unlock, reorder files before merging.

## Known quirks
- PDF: password-protected PDFs are refused; merge drops bookmarks; a mixed drop
  (pictures + PDFs) keeps only the kind of the first file.
- Approvals wait up to 590 s, then fall back to the terminal prompt.
- Port 47821 is fixed; if something else uses it, approvals won't work (logged to stderr).
- Password-protected PDFs are refused with a message.
- Merge drops bookmarks (outlines) of the input PDFs.
- Mixed drop (pictures + PDFs): only the kind of the first file is kept.
