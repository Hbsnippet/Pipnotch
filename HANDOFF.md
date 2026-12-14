# Handoff

_Last updated: 2026-12-14_

## Done
### v0.1
- Notch window: transparent, always on top, top-center, click-through except the pill, tray Quit.
- States: clock (idle), music playing (art + animated bars), alert ("Claude finished"),
  expanded on hover (date/time, art, title, artist, progress, prev/play/next), approval card.
- Music via Windows GSMTC: title, artist, art, position, controls.
- Claude Code approvals over http hooks: Allow / Always (saves the suggested rule) / Deny /
  Terminal. Queue with "+N more". Notification + Stop hooks show a 5 s alert.
- GitHub Actions builds the Windows installer (first two runs on `main` succeeded).

### PDF tools (this session, branch `claude/epic-bohr-6a7ejv`)
- Expanded notch now has tabs: **Media | PDF**.
- PDF tab: Images → PDF, Merge, Split, Compress, Rotate. All offline (`src-tauri/src/pdf.rs`).
- Click a tool → Windows file picker → result saved next to the input
  (`name-compressed.pdf`, `name-merged.pdf`, `name-pages/` folder, ...). Never overwrites.
- Or drag files from Explorer onto the notch: matching tools light up, click one.
- "Show" opens Explorer at the result. If the mouse is away, a small "✓ Saved ..." pill shows.

## Verified (in the Linux cloud)
- `cargo check --target x86_64-pc-windows-gnu`: clean, no warnings.
- `cargo test --release pdf`: all 5 tools run on generated files; outputs open in an
  independent PDF reader (pdfinfo/pdftoppm) and render correctly. Compress: 992 KB → 163 KB.
- App starts on Linux with the dialog plugin; hook server `/health` ok.
- Browser screenshots of the Media/PDF tabs, staged files, and result line look right.

## Not verified yet (needs the owner's Windows PC)
- Dragging files from Explorer onto the notch (window is click-through until hovered;
  should work because hovering turns clicks on, but must be tried).
- File picker opening/closing while the notch stays open.
- "Show" button opening Explorer with the file selected.
- Compress on real-world PDFs (scans, phone photos). Only RGB/gray pictures are shrunk;
  CMYK pictures and text-only PDFs may say "Already as small as it gets".
- From v0.1: music controls, hover feel, DPI/multi-monitor, real Claude approvals.

## Ideas for next (one per session)
1. Timer / stopwatch / alarm.
2. Hide the notch when a full-screen app or game is running.
3. Start with Windows (autostart) + a small settings panel.
4. File shelf (drop files on the notch, drag them back out).
5. Keyboard shortcuts for approvals (careful: the notch window isn't focused).
6. AI usage meter (Claude/Codex limits).
7. More PDF tools: PDF → images (needs a renderer, e.g. pdfium), page numbers,
   pick pages to extract/delete, unlock/protect with password, reorder merge files.

## Known quirks
- Approvals wait up to 590 s, then fall back to the terminal prompt.
- Port 47821 is fixed; if something else uses it, approvals won't work (logged to stderr).
- Password-protected PDFs are refused with a message.
- Merge drops bookmarks (outlines) of the input PDFs.
- Mixed drop (pictures + PDFs): only the kind of the first file is kept.
