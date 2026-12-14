# Handoff

_Last updated: 2026-12-14_

## Done (v0.1)
- Notch window: transparent, always on top, top-center, click-through except the pill, tray Quit.
- States: clock (idle), music playing (art + animated bars), alert ("Claude finished"),
  expanded on hover (date/time, art, title, artist, progress, prev/play/next), approval card.
- Music via Windows GSMTC: title, artist, art, position, controls.
- Claude Code approvals over http hooks: Allow / Always (saves the suggested rule) / Deny /
  Terminal. Queue with "+N more". Notification + Stop hooks show a 5 s alert.
- GitHub Actions builds the Windows installer.

## v0.2: fixes for common notch-app annoyances (`src-tauri/src/guard.rs`)
- Hides while a full-screen app/game/video is in front (unless an approval is waiting).
- 150 ms hover delay so the notch doesn't pop open by accident.
- Clicks don't steal focus (WS_EX_NOACTIVATE); not in Alt+Tab (WS_EX_TOOLWINDOW).
- Re-centers on resolution/scaling/monitor changes; re-asserts always-on-top every 2 s.
- Single instance (tauri-plugin-single-instance).
- Window shown only after the page has drawn (`ready` command): no white flash.

## Verified
- `cargo check` for Windows: clean, no warnings.
- Browser screenshots of all 5 states look right.
- Hook server on Linux: `/health` ok, `/notify` 200, `/permission` waits for a decision.

- v0.2 Windows `cargo check` clean; Linux run ok. Single instance NOT testable here (no D-Bus).

## Not verified yet (needs the owner's Windows PC)
- v0.2: full-screen hiding (games, F11 browser, YouTube full screen), no focus steal on click,
  absent from Alt+Tab, second launch does nothing, re-center after changing resolution.
- Whether the first GitHub Actions build succeeds.
- Real music reading/controls, hover + click-through feel, DPI/multi-monitor placement.
- Clicking Allow/Deny/Always in a real Claude Code session.

## Ideas for next
1. Timer / stopwatch / alarm (like the reference screenshots).
3. Start with Windows (autostart) + a small settings panel.
4. File shelf (drop files on the notch, drag them back out).
5. Keyboard shortcuts for approvals (careful: the notch window isn't focused).
6. AI usage meter (Claude/Codex limits).

## Known quirks
- Approvals wait up to 590 s, then fall back to the terminal prompt.
- Port 47821 is fixed; if something else uses it, approvals won't work (logged to stderr).
