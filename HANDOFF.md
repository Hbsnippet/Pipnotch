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

## Verified
- `cargo check` for Windows: clean, no warnings.
- Browser screenshots of all 5 states look right.
- Hook server on Linux: `/health` ok, `/notify` 200, `/permission` waits for a decision.

## Not verified yet (needs the owner's Windows PC)
- Whether the first GitHub Actions build succeeds.
- Real music reading/controls, hover + click-through feel, DPI/multi-monitor placement.
- Clicking Allow/Deny/Always in a real Claude Code session.

## Ideas for next
1. Timer / stopwatch / alarm (like the reference screenshots).
2. Hide the notch when a full-screen app or game is running.
3. Start with Windows (autostart) + a small settings panel.
4. File shelf (drop files on the notch, drag them back out).
5. Keyboard shortcuts for approvals (careful: the notch window isn't focused).
6. AI usage meter (Claude/Codex limits).

## Known quirks
- Approvals wait up to 590 s, then fall back to the terminal prompt.
- Port 47821 is fixed; if something else uses it, approvals won't work (logged to stderr).
