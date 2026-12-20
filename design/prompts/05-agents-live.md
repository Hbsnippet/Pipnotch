# 05: Live Agents view ("watch your agents work in the notch")

Start by reading `HANDOFF.md`, then `design/research/competitors-2026-12.md` (why we build this).
Follow CLAUDE.md. Explain the plan in plain words BEFORE editing; small diffs; no merge to main
until the owner says "approve".

## Goal
Both rival notch apps sell this as their headline: you can see your coding agents working,
live, without opening the terminal. Notchy today only shows approval cards and "finished" alerts.

## What to build (this session = steps 1–3; 4 only if time and owner agrees)
1. **Live events (Rust, `approvals.rs`)**: new NON-blocking Claude Code http hooks
   `SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `SessionEnd` (Stop/notify
   already exist). Each replies at once with an empty body (must never block or change Claude's
   behaviour; PreToolUse must NOT answer a permission decision). Keep a small in-memory map
   `session_id → {agent, folder (cwd), last prompt (short), current step, state, started,
   lines_added, lines_removed}` and emit an `agents` event. Step text examples:
   "Read main.js", "Edit hover.rs", "Run: cargo test". Lines: count from PostToolUse
   Edit/MultiEdit/Write payloads. Drop finished sessions after ~10 min. Add the hooks to
   `hooks/claude-settings.json` and wherever Notchy installs hooks. `cargo test` for the parser.
2. **Codex/Antigravity**: feed the same map from their existing routes where the payload allows
   (at least working/done). Don't add new risk to their blocking hooks.
3. **UI**: an "Agents" view (new state or inside an existing tab: propose which) listing sessions:
   agent icon, folder name, current step, elapsed time, state dot (working / waiting for you /
   done), +lines/−lines. The collapsed pill can show a tiny "working" indicator (companion mood
   `is-working` already exists). Colours only from theme variables; idle CPU ~0 (no polling in
   JS, only react to events; one 1 s ticker for elapsed time only while a session is working).
   Add a `?demo=agents` preview, screenshot it in all themes.
4. **Later / ask first**: "Reply from the notch" via the Stop hook returning
   `{"decision":"block","reason":"<text>"}` (hold Stop open briefly while the reply box is open);
   tokens per session from the transcript (reuse usage.rs). Needs real testing on Windows.

## Done means
- Windows `cargo check --target x86_64-pc-windows-gnu` passes, `cargo test` passes, demo
  screenshots look right, `HANDOFF.md` updated, pushed to the session branch (NOT main).
- Tell the owner exactly what to test on their Windows PC (start a NEW Claude Code session after
  updating hooks; watch steps appear; check nothing slows Claude down).
