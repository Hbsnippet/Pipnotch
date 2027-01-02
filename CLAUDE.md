# Pipnotch: notes for Claude

## Who you're working with
- The owner is learning while building ("vibe coding"). Explain important changes in plain,
  simple words. Keep chat replies short; put details in code comments.
- They test on a real **Windows 11** PC. Cloud sessions run Linux and can't run the real app,
  so say clearly what was verified here and what they must test on their PC.

## Always do
- **Keep `HANDOFF.md` current.** Update it at the end of every task (what's done, what's
  half-done, what's next, open bugs) and commit it. A new session starts by reading it.
- When context use gets high (around 200k tokens; ~77k of that is fixed session setup, so 100k is still early) or a feature is finished, update
  `HANDOFF.md`, push, and suggest starting a fresh session.
- One feature per session. Small commits that work.
- Don't use real product names or branding (Perch, NotchBar, Apple, etc.) in the app.

## Work cheaply (context = cost)
- Start by reading `HANDOFF.md`; don't explore the whole repo. Open only files the task needs.
- Don't re-read a file you just wrote or already read this session.
- Short chat replies; no long summaries of code. Explain in code comments instead.
- Send big research or log reading to a subagent and keep only its short answer.
- Pipe long command output through `tail`/`grep`; never dump huge logs.
- One feature per session. At the end: update `HANDOFF.md`, commit, push, and tell the owner
  to start a fresh session for the next feature.
- Remind the owner (once) if they ask unrelated side questions mid-task: a separate chat is cheaper.

## Design source of truth
- Theme rules: design/themes/THEME_SPEC.md. Themes live one-per-file in src/themes/.
- Companions: design/companions/. Motion = breathe/blink/glance only, never rotation.
- Never hardcode colors in components. Keep idle CPU ~0 and memory where it is.
- Explain the plan before editing. Small diffs. I review each step.
- Order of work (one per session): design/prompts/01 → 02 → 03 → 04.

## The name
The app is **Pipnotch** (it was "Notchy" up to 0.1.12). Hidden ids keep the old word ON PURPOSE, so
nobody loses settings or hooks: `notchy.exe`, `dev.notchy.app` (settings folder), the MCP server /
hooks key `notchy`, `NotchyStartup`, the Store package Identity. Never show "Notchy" to users.
Agents: nothing is connected before the first-start question is answered (`welcome` state, agent_setup.rs).

## What it is
A notch for Windows 11 built with **Tauri 2** (Rust backend + plain HTML/CSS/JS frontend,
no framework, no bundler). A transparent always-on-top window sits top-center; only the
black pill is drawn and clickable.

## Layout
- `src/`: frontend. `main.js` picks the notch state: `idle`, `line`, `playing`, `alert`,
  `counting` (timer running, collapsed), `expanded` (Media tab), `timer` (Timer tab), `clip`
  (Clip tab), `phone` (Phone tab), `tools` (Convert tab: PDF + picture tools), `usage` (AI usage tab), `agents` (Agents tab) or `approval` (CSS classes on `#notch`). The sizes in `SIZES` (main.js) must match
  styles.css.
- `src-tauri/src/lib.rs`: window placement, tray icon (Quit), starts the threads below.
  `WIN_W`/`WIN_H` must match `tauri.conf.json` and `WIN_W` in main.js.
- `hover.rs`: polls the cursor every 40 ms. The window ignores the mouse except inside the
  rect the frontend sends (`set_hit_rect`). It emits `hover`. `set_pinned` keeps it clickable.
- `media.rs`: Windows GSMTC "now playing" (via the `windows` crate 0.61, same version as
  Tauri). Polls every 1 s and emits `media`. `media_seek` jumps (song bar drag, main.js), `can_seek` says if allowed. Album art is sent only when the track changes. After a click `check_soon` polls every 120 ms for 1.5 s; play/pause shows at once in main.js (`togglePlay`, `playHold`).
  Non-Windows builds have a stub.
- `approvals.rs`: tiny_http server on `127.0.0.1:47821`. Claude Code **http hooks** POST to
  `/permission` (held open until a click; the reply is `hookSpecificOutput.decision`),
  `/notify` and `/stop` (emit `claude-alert`). An empty reply sends the prompt back to the
  terminal. User config: `hooks/claude-settings.json`.
- `codex_hooks.rs`: adds Codex CLI hooks to `~/.codex/hooks.json` (curl commands → `/codex/permission`,
  `/codex/stop` on the same server). Codex asks the user once to trust new hooks;
  `codex_setup.rs` = Settings button "Approve in Codex" (opens / downloads the official Codex CLI).
  "Basic" level (no terminal): the Codex switch also adds the MCP server + a marked block in
  `~/.codex/AGENTS.md` asking Codex to call post_status (mcp.rs `md_edit`); "Full" = trusted hooks.
- `antigravity_hooks.rs`: adds a "notchy" entry to Antigravity's `~/.gemini/config/hooks.json`
  (PreToolUse on `run_command` + Stop). The hook runs Pipnotch's own exe (`notchy.exe --agy-hook
  pretool|stop`, handled in main.rs before the app starts) because Antigravity BLOCKS a tool when
  its hook fails; the uninstaller runs `--agy-unhook` (`src-tauri/windows/hooks.nsh`).
  Routes `/agy/pretool`, `/agy/stop` in approvals.rs.
- Alert pill (`claude-alert`, agents.rs `alert`): carries agent + session key + prompt; main.js
  `renderAgentAlert` = [own mark] "<Agent> finished/needs you" · detail only if it fits (else dropped,
  no "…"); `alertQueue` = one per session, shown in turn (never mixed); `dropAlert(key)` clears one.
  Marks are our own simple SVGs (no real logos); colours `--agent-claude` / `--agent-codex`.
- `src/home.js` + `src/widgets.js`: Home tab (state `home`) widgets, Customise picker, right-click
  menu. `system.rs`: `sys_stats` (CPU/RAM/net/battery), `open_settings`, `quit_app`.
- `src/tools.js`: the one list of Convert-tab tools (ids, labels, icons), shared by main.js and
  settings.js. Settings `notch_tools` = the 4 shown first; 5 more follow, the rest sit behind "More" (two rows, 234px).
- Hover zone: `sendHitRect` (main.js) keeps the old zone when a page shrinks away from the mouse.
- `pdf.rs`: Convert tab tools (PDF: images→PDF, merge, split, compress, rotate, PDF→images;
  pictures: to JPG/PNG/WebP, resize, shrink) with `lopdf` + `image`,
  all offline. Commands `pdf_pick` (file picker via tauri-plugin-dialog), `pdf_run`,
  `pdf_reveal`. Output goes next to the input with a suffix, never overwrites.
  Test: `cargo test --release pdf` (set `NOTCHY_TEST_OUT=dir` to keep the files).

- `cli_login.rs`: "Connect" buttons (usage tab) run the tool's own login (`claude auth login` /
  `codex login`) in a console → normal browser; `find` looks beyond PATH (registry PATH, ~/.local/bin,
  npm, editor extensions, the Claude app's own copy); emits `account-connected` / `account-connect-failed`.
  Not found → "nocli": Claude → **Sign in** = email-code window (`claude_connect_window`, claude_connect.rs;
  closing it / 1 h / 20 s no-open → "Try again"); no Claude download (322 MB was too heavy). Codex → **Download · N MB**
  (`codex_offer`/`codex_download`, codex_setup.rs, official GitHub release) → `codex login` in the browser.
- `clip.rs`: clipboard history thread (text, memory only) + `write_text`/`write_image` (arboard).
- `shot.rs`: screenshots (GDI full screen → Pictures\Screenshots, or Windows snip overlay).
- `phone.rs` + `phone.html`: LAN server on `0.0.0.0:47822` (random secret in the URL), QR code;
  the phone uploads files (→ Downloads\Pipnotch) or text (→ clipboard). `cargo test phone`.
- `pdf::allow_reveal` lets `pdf_reveal` open any file Pipnotch made (screenshots, uploads too).
- `settings.rs` + `src/settings.html/.css/.js`: settings window (opened from the tray). Add new
  options to the `Settings` struct (with a default), the settings page, and `applySettings` in main.js.
- `agents.rs`: live Agents tab. Claude Code non-blocking http hooks (SessionStart, UserPromptSubmit,
  PreToolUse, PostToolUse, SessionEnd → `/event`, empty reply) + the existing permission/notify/stop
  routes (Codex/Antigravity too) update an in-memory session map; emits `agents`, command
  `agents_list`. `renderAgents` in main.js. `cargo test agents`.
- `reply.rs`: two-way Agents card (reply box under the card). Held Stop hook → {"decision":"block",
  "reason": text} (Claude + Codex; only while you type, or Settings `agent_reply_wait`); typed while
  busy → queued → Claude PostToolUse `additionalContext` / Stop / `read_messages`. Commands
  `agent_send`, `agent_answer`, `agent_drafting`. `cargo test reply`.
  Reply AFTER a Claude turn finished: background Stop hook `notchy.exe --claude-wake` (`asyncRewake`,
  `args`, claude_hooks.rs) long-polls `/wake` ≤10 min; a reply → stderr + exit 2 wakes Claude.
  Agents card: ✕ (`agent_dismiss`), finished > 2 min → chip, answer markdown (`agentMarkdown`,
  file links → `agent_reveal`, only inside the project). Test: `python tests/agents.py`.
- Claude desktop CHAT app: `notchy.exe --mcp-stdio` (mcp.rs `stdio_cli`, stdio ↔ /mcp) in
  `%APPDATA%\Claude\claude_desktop_config.json` (Settings → Agents → "Claude chat app"; agent "Claude chat").
- `mcp.rs`: Pipnotch MCP server at `127.0.0.1:47821/mcp` (plain JSON POST): `ask_user`, `post_status`,
  `read_messages`. Settings → Agents adds/removes it in `~/.claude.json` (with "timeout": 300000,
  Claude's default is 60 s) and `~/.codex/config.toml` (url `/mcp?agent=codex`); uninstaller removes it.
  **Codex gets only post_status + add_tasks** (`url_agent` / clientInfo name): it asks in its own chat;
  Codex cards have no reply box (main.js `replyMode` "off") and its Stop is never held (reply.rs). `cargo test mcp`;
  real-client check: `cargo test --lib mcp_serve_for_real -- --ignored` + `claude mcp list`.
- `agent_setup.rs`: Settings → Agents → "AI agents" switches (hooks + MCP per agent, `agent_hooks_off`),
  `--unhook-all` (uninstaller, hooks.nsh) removes only Pipnotch's entries. MCP also has `add_tasks`.
- `usage.rs`: AI usage tab (`usage_read`): reads Claude Code/Codex/OpenCode log files. `cargo test usage`.
  One live account = bars show (no connect screen); leftover `~/.codex` without Codex = no row. Test: `python tests/usage.py`.
- `hotkeys.rs`: global keyboard shortcuts (tauri-plugin-global-shortcut), `Settings.shortcuts`
  action → keys; emits `hotkey`, handled at "Keyboard shortcuts" in main.js.
- `src/companions.js` (13 inline SVGs from design/companions/) + `src/companion.js` (mood classes
  is-idle/working/done/sleepy) + `src/companion-motion.css` (breathe/blink/glance, no rotation).
  Setting `companion` (default "pip"); picker in Settings → Appearance.
- Idle cost: endless CSS animations in the closed notch must use `steps()` (tests/playing.py checks). `memory.rs`
  `set_resting` = WebView2 low-memory mode while closed. Setting `companion_motion` = companion animation on/off.
- `guard.rs`: full-screen hiding, re-centering, always-on-top, Win32 window styles, `ready`.

## Build and check
- Windows type-check from Linux: `cd src-tauri && cargo check --target x86_64-pc-windows-gnu`
  (needs `rustup target add x86_64-pc-windows-gnu` and `mingw-w64`).
- Linux run (headless): needs `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`,
  then `cargo build` and `xvfb-run -a ./target/debug/notchy`. Test the hook server with
  `curl http://127.0.0.1:47821/health`.
- UI preview without Rust: open `src/index.html?demo=idle|playing|alert|alert-long|expanded|approval|tools|tools-more|tools-staged|tools-staged-images|tools-working|tools-done|timer|stopwatch|counting|counting-both|clip|clip-full|phone|phone-empty|usage|usage-empty|usage-new|usage-nocli|usage-dl|agents|agents-empty|agents-needs|agents-done|agents-more|agents-steps|agents-reply|agents-held|agents-pill|approval-agy|approval-edits|agents-wake|agents-chip|agents-question|agents-question-ro|agents-pill-claude|agents-pill-codex|agents-pill-long|agents-pill-both|welcome|welcome-app`
  in Playwright/Chromium and screenshot it. Add `&theme=frost|champagne|sorbet` (default sorbet) for a theme.
- Colours: only from variables. `src/theme.css` = shared defaults/helpers + bundled fonts; one file
  per theme in `src/themes/` (sorbet = default, frost, champagne), list in `src/themes/index.js`,
  required tokens in `src/themes/tokens.js` (`python tests/themes.py` checks). No stray hex.
- Microsoft Store: same CI run also makes artifact `pipnotch-msix` (store/build-msix.ps1, store/AppxManifest.xml;
  unsigned for the Store + a test-signed copy). Packaged-only behaviour (alias exe path, Antigravity wrapper,
  StartupTask, no Codex download) lives in `msix.rs`; check `msix::packaged()`. Store texts in store/.
- Installer: GitHub Actions `Build Windows` on push to `main`, which uploads the artifact
  `pipnotch-windows` (NSIS `.exe`).
