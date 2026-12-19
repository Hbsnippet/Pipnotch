# How to hand this to Claude Code so it goes well

1. Copy this whole folder into your repo as `design/`. Commit it first (`git commit -m "add design pack"`), so every change after is a clean diff.
2. Add this to your `CLAUDE.md`:
   ```
   ## Design source of truth
   - Theme rules: design/themes/THEME_SPEC.md. Themes live one-per-file in src/themes/.
   - Companions: design/companions/. Motion = breathe/blink/glance only, never rotation.
   - Never hardcode colors in components. Keep idle CPU ~0 and memory where it is.
   - Explain the plan before editing. Small diffs. I review each step.
   ```
3. One prompt per session, in this order: **01 Spotify fix → 02 remove shiny + ember → 03 themes → 04 companions**. Bug fixes first so the theme refactor doesn't hide them. Run `/clear` between prompts.
4. Use plan mode (Shift+Tab twice) for 01 and 03. Read the plan, ask "why" on anything you don't get, then approve.
5. After each prompt: build, test by hand, commit. If something breaks, `git diff` tells you exactly what.
6. Let Codex review each commit (`review this diff for bugs and leftover references`), same two-AI check you already do.
7. Screenshot your app after 03 and compare with `design/preview.html` side by side; send Claude the screenshot plus "match spacing/sizes to preview" if it's off.
