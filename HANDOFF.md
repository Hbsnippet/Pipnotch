# Handoff

_Last updated 2027-01-02 (main = 0.1.16; the Microsoft Store still has 0.1.15 until the owner submits the update)_

## v0.1.16 (2027-01-02, approved by the owner, merged to main): AI usage tab without Codex
- Owner installed 0.1.15 from the Store (works). Bug in the screenshot: Claude "Connected · live %" but no numbers, because the
  connect screen stayed while Codex wasn't signed in; and Codex (not on that PC, only an old `~/.codex`) asked for a ~200 MB download.
- Fix: `usageSetup()` (main.js) shows only while NO account is live. `codex_left_over()` (usage.rs): sign-in not live + no use in
  2 days + no Codex program = no row. Store build: `Offer.page` = button "Get Codex" opens OpenAI's page, no size. Tab dot only with the connect screen.
- New `tests/usage.py`. Windows check clean. **Owner must test on the PC**: AI usage tab shows Claude's 5h + week %, no Codex row.
- CI on main green: run 53298096122 (`pipnotch-msix` + `pipnotch-windows`). Next (owner): `pipnotch-msix` → Partner Center "Start update" → Packages: new .msix in, old one out → submit. GitHub release v0.1.16 = owner.

## Microsoft Store: PASSED (2026-12-28)
- Microsoft's mail of 2026-12-28 says the resubmitted package (0.1.15) is processed; the age rating is live too. Product ID 9NJDVL89B0TQ,
  page: https://apps.microsoft.com/detail/9NJDVL89B0TQ (not opened from here, that host is blocked; the owner checks it).
- The owner merged the working branch into main (pull request 4), so the film files (`store/film*`) are on main now.
- README has the Store button + Store install steps (2027-01-02, owner's OK). Uninstalling the Store version can't clean the agents'
  files (msix.rs point 2), so the README tells people to turn the agents off first.
- GitHub release v0.1.15 is published by the owner (2027-01-02), .exe attached by CI and downloads fine.
- Next: owner opens the Store page once and installs from there; X launch post; new trailer as a Store update.

## README rewrite (2026-12-28, approved by the owner, merged to main)
- Old one was a bare list. New: icon, notch-shaped download button, 18 s calm demo loop (cut from the Store trailer, `docs/readme/demo.webp`),
  picture table, install with the "Windows protected your PC" steps, shortcuts, agents table, privacy, questions, build. Pictures = Store
  screenshots at 1600 px in `docs/readme/`. The owner's launch film moved to the end, folded (it flashes and is 10 MB).
  Rendered here in light, dark and phone width; no broken links. Checked against the code: shortcuts, 40 clips, 5 min approval limit, agents table.
- GitHub release v0.1.15: this session may not create releases (403). The owner got a filled-in link; CI attaches the .exe after "Publish".
- Small bug found: Settings → Agents → "Reply from the notch" says it works with Codex, but Codex cards have no reply box since 0.1.5. Fix the text.

## Launch film (2026-12-26, branch claude/vibrant-franklin-dqvvud, no app code changed)
- Owner sent an 18 s reference clip and asked for the same design, timing and effects for Pipnotch. Made in `store/launch/`
  (README.md there = beat table, how to change words). 18.17 s, 1080p60, own words and pictures (nothing copied from the clips).
  `./render.sh` → `store/out/launch/pipnotch-launch.mp4` (not in git, sent in chat).
- Version 2 (same day): owner disliked the made-up music and gave a song. `music.py` cuts ONE unbroken piece of it (a singer: no joins),
  `SYNC` in film.js puts every cut on its 136 BPM beat. New from the owner's music clip: window switcher, colour-split hits, negative
  flashes, live song bars, Pip peeking. **The song is somebody else's and NOT in git (public repo)**: a new session needs the file
  again at `store/launch/assets/music.mp4`. Owner must have the right to use it before posting (else mute / takedown).
- Tools: HyperFrames 0.10.75 renders it (telemetry off), Cinetic used as direction rules only. Neither is added to the app.
- Timing to the song checked by measurement, not by ear. The film flashes fast: post it with a flashing warning.
- Last line says "Free for Windows 10 and 11" (same as the Store listing). Real app cutouts name Claude / Codex / OpenCode, as in the Store trailer.
- Next: owner's notes on the film; maybe a 9:16 cut for phones; X post once the Store page is live.

## v0.1.14 (2026-12-26, approved by the owner, merged to main): approval card stays put, notch closes after the answer
- 2026-12-26, owner's bug on 0.1.13: the approval card popped up, but as soon as the mouse came to press Allow it turned
  into the Agents tab, and after Allow the last open tab (AI usage, Agents) stayed open. Cause: `mode()` (main.js) shows
  the request inside the Agents tab whenever the mouse is on the notch and the last tab was Agents. Fix: `askPopup` = the
  card came out of a CLOSED notch → it stays a card, and `approvalGone()` closes the notch after the last answer. A tab
  that was already open still stays / comes back. New `tests/approval.py` (fails on 0.1.13, passes now); all other UI tests pass.
  Windows build of main: green, run 51922906097 (artifact `pipnotch-windows`). Not in the Store yet.
  **Owner tested on Windows 11 (2026-12-26): works, no issue.** GitHub release v0.1.14 is live
  (published by the owner; this kind of session may not create releases), .exe attached by CI. After the Store certification of 0.1.13: new submission
  with 0.1.14 (MSIX = artifact `pipnotch-msix` of the same run) + the new launch film as trailer. X teaser post now, main post when the Store page is live.

## Own skill "thirteen-clicks" + 13 s film (2026-12-27, session branch, NOT for main until "approve")
- The owner wanted their own film skill, not a copy of cinetic / hyperframes / viral-hook-launch, strict 13 s, for any product
  (also ones without access, e.g. "make one for Google AI, mock"). Format: one shape, 13 clicks with growing gaps, 780 frames at 60 fps,
  music written by the clicks, tiny counter in a corner. It lives in its OWN GitHub repo (`thirteen-clicks`), not here.
  Finished and tested from an empty folder (install, checks, draft render). Pushed 2026-12-27 to github.com/Hbsnippet/thirteen-clicks (main), install from GitHub tested.
  Real test done 2026-12-27: an unofficial OpenAI concept film ("the dot": one white dot stays in the middle for 13 s and becomes the O).
  Its files are in no repo (sent to the owner as mp4 + zip). First try was a drawn cartoon cart: the owner REJECTED it.
  Look the owner wants for launch films: sleek product film like viral-hook-launch, one mark fixed in the centre, black + white + one
  colour, real devices / textures / light. No cartoons, no flat bright illustration colours.
  DONE 2026-12-27 (owner said yes): this look is now the skill's default (`references/look.md`, `kit/photo.js` = own rendered
  deserts/water/rooms/clouds/skies, `kit/props.js` = phone, laptop, dials, voice bars; `pinned` mark checked by check.js) and the sample
  film is now "Nil" (made-up noise app, one orange bar that becomes the i), pushed to the skill repo's main, version 1.1.0.
  Lesson: a ": " inside the description line of SKILL.md breaks `npx skills add`; always test the install from GitHub after a push.
  Owner still has to add the About text + topics on the skill's GitHub page (this session can't).
  Owner's rules: commits there in the owner's name, no Claude lines; no Google film and no Pipnotch film in that repo.
- Films made with it: Nil (the sample now; Tansy, the old drawn one, is gone from the repo), OpenAI concept, and Pipnotch (real screens). Sources of the second: `store/film13/`.
- Not checked: how it sounds (measured only), and running the kit on Windows.

## Launch film "Just look up." (2026-12-26, session branch, store/film/)
- Owner asked for a "crazy launch video" made with the skills of github.com/Leonxlnx/cinetic (launch direction) and
  github.com/heygen-com/hyperframes (motion rules, sounds). 32.2 s, 1080p60, 8 scenes, own music. Storyboard + rules: `store/film/BRIEF.md`.
- `./make.sh` (all, ~7 min) · `./make.sh draft` (~30 s) · `./make.sh music files` (only those scenes again) → `store/out/film/pipnotch-film.mp4`.
  freeze.js freezes the real app screens; engine.js + scenes/ = the film as a pure function of time; render.js = real motion blur;
  music.py + mix.py = sound from the scenes' cue lists. Fonts, gsap, sharp and the Pixabay sounds are fetched, never committed.
- 2026-12-26: final film rendered and sent to the owner in chat with a thumbnail (`pipnotch-film-thumbnail.png` = the frame at 31 s).
- Checked here with stills, seam strips and measured loudness (-14 LUFS). Nobody has listened to it yet: the owner should.
- The agent scene shows the real card, so the name "Claude" is visible; owner was asked whether that is fine.
- Store: the submission in certification has the older 52 s trailer. Swap only in a NEW submission after this one is through.

## v0.1.13 (2026-12-24, merged to main): new name Pipnotch + ask before connecting
- Owner chose **Pipnotch** (a free Mac app is already called Notchy). Renamed everywhere people see it, in the
  repo files, CI artifacts (`pipnotch-windows`, `pipnotch-msix`) and Store texts. Hidden ids keep `notchy`
  (CLAUDE.md "The name"). Older parts of this file still say Notchy.
- Installer (hooks.nsh `NSIS_HOOK_PREINSTALL`) quietly uninstalls the old "Notchy" .exe first; settings stay.
  Compiled here with makensis, the old-app removal itself is UNTESTED on Windows.
- First start: notch state `welcome` "Connect your AI agents?" (agent_setup.rs `agents_intro` / `agents_answer`).
  Settings `agents_asked`, `limits_ok` (Settings → Agents → Live plan limits; claude_login::allow). Before a yes:
  no agent file changed, no saved sign-in used. Not now = also removes what an older version added. People who
  update are asked once too. Tests: `cargo test consent`, tests/welcome.py; also clicked in the real app on Linux.
- Phone files now go to Downloads\Pipnotch.
- Windows build of the branch: green, run 51556200466 (artifacts `pipnotch-windows`, `pipnotch-msix`).
- GitHub repo renamed by the owner: **Hbsnippet/Pipnotch** (old links forward).
- About text now says Windows 10 and 11.
- Final build of main: green, run 51579813534. Store file = `Pipnotch_0.1.13.0_x64.msix` in artifact `pipnotch-msix`.
- Partner Center: owner reserved "Pipnotch - Dynamic Notch" (2026-12-24) and is filling in the first submission.
- 2026-12-26: package accepted (Validated). All 6 sections Complete (Store listings with
  the new pictures + trailer, Submission options). **SUBMITTED 2026-12-26**, status
  "In certification" (publishes by itself when it passes; result comes by email, up to 3 business days). Not confirmed:
  whether the owner tested the 0.1.13 msix on their PC. If rejected: read the report, fix, new submission. While waiting:
  don't press "Cancel certification"; next = X post once the Store page is live.
- **2026-12-28: first review FAILED, one reason only:** policy 10.6.3, the capability `unvirtualizedResources` was refused ("remove it and
  resubmit"). Nothing else was criticised. **Fixed in 0.1.15** (approved 2026-12-28, merged to main without the film files): capability and
  `desktop6:FileSystemWriteVirtualization` are out of the manifest; msix.rs point 5 = the Store build edits the Claude chat app's config in
  place, never creates it (Windows 10 1903+ changes an existing AppData file for real; new files go to a private copy).
  Verified here: 102 tests, Windows clippy. NOT verified (needs a PC): the "Claude chat app" switch from the installed MSIX.
  Build: green, run 52245036552 (branch), artifact `pipnotch-msix`. The artifact itself couldn't be opened here (its host is blocked).
  Next: owner tests `test\Install.cmd` if they want, then the
  owner opens the draft submission: Packages (remove 0.1.13, add the 0.1.15 msix), Submission options (the capability box should be gone; paste
  the new certification-notes.md), Properties (Website + Support filled in), nothing else (the trailer swap waits for a later update), then "Resubmit for certification".
- 2026-12-26: owner didn't like the first pictures/trailer → NEW set in `store/media/` (scripts + sample art, in git):
  9 screenshots (4K), trailer (52 s, 1080p60, own music made by `music.py`), thumbnail, 16:9 banner. Look: flat pastel per
  feature, the icon's wave, our companions, big Inter headline, real app cutouts. `./render.sh pictures|trailer` → `store/out/media/out/`.
  Thumbnail, banner, 9:16 poster, 1:1 box art = `art.js` (the app icon's sunset hills + companions on the notch); tile icons too.
  These replace everything sent before (all sent in chat 2026-12-26). The music was only checked by its levels here, not by ear.
- GitHub release v0.1.13 is public (tag on c9029ba, same code as the Store package; CI attached the .exe). The owner merged
  this branch into main as PR 1 (docs + store/media only, no app code) and updated the repo description.
- Repo stays public with NO licence on purpose (all rights reserved; paid Pro later). Don't make it private: the Store's
  privacy policy link and the .exe download live here.
- Next: owner uploads to the Store, from the newest green `Build Windows` run on main: the
  UNSIGNED `.msix` + forms (store/README.md). Partner Center must have the name "Pipnotch - Dynamic Notch" reserved.
- Small thing seen: on the Phone tab all rows fade in again each time a new file arrives (list is rebuilt).

## v0.1.12 (2026-12-24, MERGED to main, owner asked): Store build
- main now has everything since 0.1.7: Store MSIX, snappy pause, shorter pop-ups, bigger Convert page, lighter
  at rest, companion switch, graphite cover, widget colours.
- Fixed: the notch stayed open after adding a task (the box kept the keyboard). main.js `letGoWhenAway`: mouse gone
  → closes at once after Enter / Send, after 3 s when nothing is typed, after 10 s with half-written text (kept).
  Test: tests/home.py.
- Next: owner uploads the UNSIGNED `.msix` from `notchy-msix` to Partner Center (store/README.md has the steps),
  screenshots, launch video. Later: auto-update for the .exe, port 47821 clash, first-run intro.

## v0.1.11 test build (2026-12-24, merged with 0.1.12): lighter
Owner's Task Manager: 238 MB, 10 processes, 3% CPU. Measured here (whole browser, % of one core, software
drawing, so only old vs new counts): resting 34.5 → 3.0, music pill 46 → 16, agent working 39.5 → 9, toggle off 0.6.
- Companion moves in 10 s moments (CSS `steps()`), then sits still 15-25 s (companion.js `moment`). New setting
  `companion_motion` (Appearance → Companion animation); off = class `still`.
- Music pill: bars ~20x/s (`PILL_FRAME_MS`, `set_level_watch {on, pill}`), the frame loop stops on pages without music.
- hover.rs / audio_level.rs ask Win32 directly (guard.rs `cursor_in_window`, `is_shown`) instead of 4 main-thread
  round trips every 30 ms.
- memory.rs `set_resting`: WebView2 memory target Low after 20 s closed, Normal on open (Microsoft's own API).
- RAM of the live agents part (Linux, stress: 12 sessions, 2880 updates): Rust +2.5 MB, page data +0.4 MB, engine cache
  up to +50 MB then flat (no leak). Usage tab reading 61 MB of logs: +0.4 MB, 0.45 s (debug build).
- No-cover picture (`src/record.svg`): plain graphite record, no sparkle (owner: looked AI-made).
- Fixed: Home widget colours were lost (empty battery at 49%, Focus button, today, ticked tasks, Frost/Champagne
  cards): `--w` is a registered length (notch width). Widgets now use `--wc`.
- UNVERIFIED on Windows: how many MB `set_resting` saves, and that opening after a long rest feels instant.
  Still unknown: what the 10 processes are (ask for Task Manager with the Notchy row opened). `--claude-wake`
  (≤10 min after each Claude turn) and `--mcp-stdio` are counted there too.

## v0.1.10 test build (2026-12-23, merged with 0.1.12, branch claude/zen-darwin-slds7y = store-msix + this)
- Snappy play/pause: the button changes on click (main.js `togglePlay`/`playHold`), quick clicks queue,
  and the real state is re-read 1.5 s later. media.rs `check_soon` polls fast for 1.5 s after a click.
- Convert page closed itself when opened from Shortcuts (smaller page = mouse outside). Now two rows of
  tools (234px) + `sendHitRect` keeps the old hover zone until the mouse reaches the new page (Phone too).
- Pop-ups are shorter: finished 2.5 s, screenshot/phone/convert 2 s, "needs you" still 5 s; they end on
  time (`armAlertEnd`) instead of on the next 1 s clock tick.
- Store texts: no "everything stays on your PC" claim; privacy policy names the cookie read + config edits.
- Next: owner tests the MSIX (install, agents, phone, start with Windows), then says approve → merge.
- Owner's launch video (one take, pastel wallpaper) still to arrive: cut + zoom + edit with ffmpeg.

## Microsoft Store MSIX build (2026-12-22, branch `claude/store-msix`, NOT merged)
Goal: launch FREE on the Microsoft Store. CI now also makes artifact `notchy-msix` (NSIS `notchy-windows`
unchanged). Everything is in `store/` (README there = files + Partner Center steps) and `src-tauri/src/msix.rs`.
1. **Package** (store/AppxManifest.xml, store/build-msix.ps1, run in build.yml with Windows PowerShell):
   Identity Hbsnippet.Notchy-DynamicNotch / CN=EE4006E5-5A72-4BA1-B009-B4936CF38109, DisplayName
   "Notchy - Dynamic Notch", PublisherDisplayName Hbsnippet, version = app version + ".0", x64, full trust,
   MinVersion 10.0.17763.0 (1809: oldest that knows desktop6; WebView2 needs 1803+). Logos in store/assets
   (make_assets.py from the app icon; scale-100/200/400 + targetsize/unplated) → one resources.pri (makepri,
   packaging split removed) → makeappx pack (also schema-checks the manifest). Output: unsigned
   `Notchy_<ver>_x64.msix` (Store upload) + `test/` = copy signed with a self-signed cert made in CI (same
   Publisher CN; private key deleted, only .cer shipped) + Install.cmd / Install-Notchy-Test.ps1 / README.txt.
2. **Runs differently only when packaged** (`msix::packaged()` = GetCurrentPackageFullName):
   - Exe path in configs = alias `%LOCALAPPDATA%\Microsoft\WindowsApps\notchy.exe` (manifest
     uap3:AppExecutionAlias), not the WindowsApps folder that changes every update: Claude `--claude-wake`
     (claude_hooks), Claude chat `--mcp-stdio` (mcp.rs; new `chat_refresh` at startup rewrites an existing
     entry's path, also for NSIS moves). Startup already rewrote the other two.
   - Antigravity: hook = `cmd /d /c ~\.gemini\config\notchy-hook.cmd pretool|stop` (msix.rs `agy_wrapper`).
     The .cmd runs the alias if it exists, else prints the same "carry on" JSON and exits 0 → after an MSIX
     uninstall (no uninstaller hook!) Antigravity never blocks commands. The .cmd stays behind (harmless).
   - Other leftovers after MSIX uninstall (documented in test README; turn agent switches off first to clean):
     Claude http hooks + curl status line → fail quietly (non-blocking); wake hook → alias missing = a
     non-blocking hook error; Codex curl hooks → "no answer" = normal; Codex/Claude MCP entry → "server failed
     to start" notice only; AGENTS.md block asks Codex to call post_status → it fails, harmless.
   - Start with Windows: HKCU Run is virtualized in a package → StartupTask "NotchyStartup" (manifest,
     Enabled=false; settings.rs `apply_autostart` → `msix::set_startup`). Default setting is ON, so the app
     turns it on at first start (same as NSIS). If the user disabled it in Task Manager, Windows refuses (logged).
   - Codex CLI download (codex_setup.rs `download`): packaged → opens github.com/openai/codex/releases/latest
     in the browser and returns a message instead. **Policy risk**: the NSIS build still downloads it.
   - AppData: `desktop6:FileSystemWriteVirtualization=disabled` (rescap unvirtualizedResources) so
     %APPDATA%\Claude\claude_desktop_config.json is the REAL file. Side effect: Notchy's own settings/WebView
     data in AppData also stay after uninstall (same as NSIS). Justification text: store/capability-justification.md.
     Home-dir files (~/.claude*, ~/.codex, ~/.gemini) are never virtualized; reads of other apps' AppData are fine.
   - Network: internetClient, internetClientServer, privateNetworkClientServer + desktop2 firewall rule
     TCP 47822 inbound, private networks only (phone tab).
   - No self-update exists in the app (checked: no updater plugin) → nothing to turn off.
3. **Store texts** (owner pastes): store/listing.md, store/privacy-policy.md (verified from code: no telemetry;
   online only for lyrics lrclib.net, album art search, AI usage via the user's own saved sign-in to
   Anthropic/OpenAI, sign-in pages, Codex download page), store/capability-justification.md.
   **Review risks to know**: reading the Claude desktop app's cookie file for usage (claude_desktop.rs) and
   editing other apps' config files may get questions in certification; the listing says "not affiliated".
   WebView2 must be on the PC (Win 11 has it; old Win 10 might not: MSIX can't bundle the bootstrapper).
Checks here: cargo test --lib 97 pass (new msix_* + antigravity_store_wrapper_command); Windows clippy 0
warnings; themes/motion/agents/seek pass; manifest well-formed (xmllint); CI makeappx/makepri/signtool OK
(CI run 51163542460: notchy-windows + notchy-msix, single resources.pri, test copy signed).
NOT verified (needs the real PC): installing the test MSIX; alias stdin/stdout piping for hooks; StartupTask;
firewall rule; Claude chat config write going to the real file.
Owner test (Win 11 + Win 10): uninstall normal Notchy → artifact notchy-msix → test\Install.cmd → open
"Notchy - Dynamic Notch". Check: notch shows; Settings → Start with Windows on → reboot → starts; Agents: a
Claude Code task (Allow/Deny + finish pill), Codex, Antigravity run_command (approve in notch); Claude chat
app switch → restart chat app → tools show; Phone tab: QR → send a photo from phone; Convert: merge 2 PDFs;
Codex Connect without Codex → browser opens download page. Then uninstall the MSIX → Antigravity commands
still run (no block).

_Last updated 2026-12-22 (branch `claude/agent-alert`, based on main; NOT merged)_

## Alert pill: right agent, right colour, never mixed (2026-12-22, branch `claude/agent-alert`, NOT merged)
Owner: when an agent finishes, the small alert pill must say "Claude finished" / "Codex finished" with the
agent's mark + colour, then what it finished only if it fits on one line (else drop it, no "…"). Two agents
alerting together mixed them. Done:
1. **Backend** (agents.rs `alert` / `alert_json`): every `claude-alert` now carries `agent`, `key` (session,
   or "<Agent>:?" if unknown) and `detail` (that session's last prompt, ≤80 chars). All 6 emit sites
   (approvals.rs /notify, /stop, /codex/stop, /agy/stop, AskUserQuestion, own-dialog; reply.rs ask_user) use it.
2. **Pill** (main.js `renderAgentAlert`, styles.css "Agent alert"): [mark] **Agent** finished · detail.
   Waiting = "needs you · run a command" ("wants to" dropped to fit). Detail measured against the pill's
   fixed text room (`ALERT_TEXT_W` = 290 − 28), so the grow animation can't fool it; too long → removed.
   Size unchanged (SIZES.alert 290×24).
3. **Marks**: our own small SVGs (`AGENT_MARKS`), NOT the real logos (CLAUDE.md no branding): soft rounded
   4-point sparkle = Claude, rounded `< >` brackets = Codex, dot = others (Antigravity, accent colour).
4. **Colours**: new tokens `--agent-claude` (warm orange) / `--agent-codex` (blue) in tokens.js, base.css and
   all 3 themes. Mark + agent name use them; detail uses --t2.
5. **No mixing** (main.js `pushAgentAlert` / `nextAlert` / `dropAlert`): an alert from another session while
   one shows → queued (one per session, newest wins); the shown one keeps ≥2.5 s, then the next gets its own
   5 s. Each alert is drawn only from its own data. ✕ on a card drops only that session's alert. A "needs you"
   whose session was seen waiting and moved on (answered in its own window) is dropped; others untouched.
   Non-agent alerts (timer, clips…) work as before.
Demos: agents-pill-claude, agents-pill-codex, agents-pill-long, agents-pill-both. Screenshots:
`design/alert-pill-themes.png` (rows sorbet/frost/champagne; claude, codex needs-you, long → detail dropped),
`design/alert-pill-both-codex.png` (the "both" demo after Claude's turn: Codex alone).
Checks here: cargo test --lib 94 pass (new agents_alert_carries_its_own_agent_and_session); Windows clippy 0
warnings; themes.py, motion.py, seek.py, agents.py (new pill block: mark+colour per agent, long dropped and
inside the pill, two alerts queued never mixed, dismiss clears only its own) pass; 22 alert/agents/approval
demos × 3 themes: 0 JS errors.
NOT verified (needs the real PC): real hooks from Claude + Codex finishing at the same moment.
Owner test (Windows): run a Claude Code task and a Codex task; when each ends, the pill shows its own mark +
colour ("Claude finished · <your prompt>" orange, "Codex finished · …" blue). Finish both close together → one
after the other, never mixed. A very long prompt → just "Claude finished". Ask for a shell command →
"Codex needs you · run a command" (blue).

_Last updated 2026-12-21 (branch `claude/codex-no-ask`, based on main; NOT merged)_

## Codex asks in its own chat, not the notch (2026-12-21, branch `claude/codex-no-ask`, NOT merged)
Owner test (v0.1.5): "ask me something" in Codex → Codex called Notchy's ask_user → question ONLY in the notch,
Codex chat just "Posting status update". Owner: Codex must behave like Claude (ask in its chat; notch shows it
as the Done answer), else drop the reply/ask path for Codex. Done:
1. **Codex never sees ask_user / read_messages** (mcp.rs). Two signals, either is enough: Codex's config.toml url
   is now `http://127.0.0.1:47821/mcp?agent=codex` (`url_agent`; approvals.rs routes `/mcp?…` too; startup
   rewrites our table, so existing users get it), and the MCP clientInfo name ("codex-mcp-client" → "Codex").
   The url flag wins even with a session id we no longer know (Notchy restarted). tools/list for Codex =
   post_status + add_tasks; a call to the removed tools anyway → isError "ask the user in your own chat".
   Codex gets its own MCP `instructions` (no ask_user). AGENTS.md block: "Ask me questions in this chat as usual;
   use notchy post_status only for status" + put a final question in the done summary.
2. **post_status description**: done text = final answer; a question asked in the chat goes there too → the
   notch shows it read-only as the Done answer.
3. **Codex cards**: main.js `replyMode` → "off" for Codex (no reply box, no question chips; `agentsIn` drops any
   ask/quiz on a Codex row). Allow/Deny (hooks), steps, Done + summary unchanged.
4. **Codex Stop "typing hold" removed** (reply.rs `on_stop_with` → None for Codex; `send` → Late). With no box
   it could only make Codex look stuck. Settings "Wait for a reply" now says Claude only.
5. Claude unchanged (ask_user, AskUserQuestion, reply after finish). Demo `agents-held` now uses a Claude card.
Checks here: cargo test --lib 93 pass (new: mcp_codex_gets_no_ask_user, reply_codex_never_held_or_sent;
mcp_codex_config_add_remove checks the new url); Windows clippy 0 warnings; themes.py, motion.py pass;
tests/agents.py (new Codex block: no reply box/chips in done/working/held/wake/ask states, Allow/Deny still shows);
16 agents/approval demos × 3 themes: 0 JS errors.
NOT verified (needs the real PC): Codex keeping the `?agent=codex` query on its POSTs (rmcp HTTP client; the
clientInfo name is the backup either way); Codex actually putting its question in the done summary.
Owner test (Windows): update, start Notchy once (rewrites ~/.codex/config.toml + AGENTS.md). Fully quit and
reopen Codex (it reads MCP tools at start). New chat: "ask me something" → question appears in Codex's own chat,
the notch card shows it under "Done" (no "Type your answer…" box). Codex card never has a reply box. Claude
Code: "ask me something" still works as before.

_Last updated 2026-12-21 (branch `claude/codex-polish`, based on main; NOT merged)_

## Codex polish after the v0.1.4 Windows test (2026-12-21, branch `claude/codex-polish`, NOT merged)
Owner test: Codex desktop app (Local, hooks trusted, "Approve for me" ON) shows in Agents (good). Fixed:
1. **Notchy asked Allow/Deny for its OWN tool** ("Codex wants to use post_status"). Codex names MCP tools
   `mcp__<server>__<tool>` in hooks, like Claude (codex-rs core/src/tools/handlers/mcp.rs `hook_tool_name_for`).
   - approvals.rs `is_own_tool`: `mcp__notchy__*` → instant allow, no card, card not "waiting" (Claude + Codex).
   - Codex config: our `[mcp_servers.notchy]` table now has `default_tools_approval_mode = "approve"`
     (codex config/src/mcp_types.rs; present in 0.140+, Approve variant in 0.120+; serde ignores unknown keys).
     Startup rewrites our table, so existing users get it.
   - MCP tools carry `annotations` (destructiveHint/openWorldHint false) → Codex "auto" mode skips approval too.
   - Claude: `permissions.allow` gets `"mcp__notchy"` in ~/.claude/settings.json (claude_hooks `allow_own_tools`,
     removed by uninstall / `--unhook-all`; user's own rules untouched). Caveat: if the user had typed that
     exact rule themselves, uninstall removes it too.
2. **Ghost cards** "This is an app-generated request for a suggested next user message…": the Codex app's hidden
   background turns. No flag in the hook payload (UserPromptSubmit input = ids, cwd, model, prompt only; app is
   closed source), so agents.rs matches the prompt start (`HIDDEN_PROMPTS`, Codex only). That session is
   remembered in `Agents.hidden` (10 min): its tools/Stop are ignored, /codex/stop sends no pop-up, no reply hold.
3. **Stopped Codex kept "Thinking… 1:01"**: Codex has an `Interrupt` hook event (codex-rs hooks/src/events/
   interrupt.rs, Codex ≥ 0.170). New 7th Codex hook → /codex/event → card "Stopped" (done, ✕, no timer), open
   Allow/Deny card dropped. NEW hook = Codex asks to trust it once (Settings shows "6 of 7"). Safety net:
   Codex/MCP-only card "Thinking…" with no event for 60 s → "Stopped" (one sleeping thread only while some card
   thinks, `arm_quiet_check`; no ticking). Any later event resumes the same turn (timer kept). Claude untouched.
   main.js: "Stopped" not counted as a step.
Checks here: cargo test --lib 91 pass (new: agents_claude_and_codex_interleaved, agents_codex_app_hidden_turns_never_show, agents_codex_interrupt_stops_the_card,
agents_quiet_thinking_codex_marked_stopped, approvals_notchys_own_tools_never_ask, hooks_allow_notchys_own_tools_only;
extended codex_trust_read_from_config, mcp_codex_config_add_remove, mcp_handshake_and_tools_over_http);
Windows clippy 0 warnings; themes.py, motion.py, agents.py (new Codex "Stopped" card check) pass;
16 agents/approval demos × 3 themes: 0 JS errors.
Regression pass (parent's ask, both agents): Rust `agents_claude_and_codex_interleaved` (2 Claude + 2 Codex +
ghost + MCP-only card, events interleaved: own prompt/folder/steps/answer per card, two "!" cleared by Allow /
Interrupt, late permission_prompt no "!", Claude thinking never auto-stopped, Codex running tool never cut off);
tests/agents.py 4-session block (own chips/states, each chip shows only its card, no "!" after). Live app
(xvfb, hook server): mcp__notchy__* → allow in <1 ms for /permission and /codex/permission; ghost prompt/stop/
permission → empty, no card; real Bash / Codex shell → held (card shown); settings.json gets mcp__notchy.
A ghost turn's PermissionRequest → empty reply (Codex decides), never a card.
NOT verified (needs the real PC): the exact ghost prompt text beyond the owner's quote; Interrupt reaching us
from the Codex desktop app; the 60 s guess (a very long silent think shows "Stopped", then comes back).
Owner test (Windows): update, start Notchy once. Settings → Agents → Codex says "6 of 7" → "Approve in Codex" →
trust the new hook → "trusted ✓". Codex app: new chat → no post_status Allow/Deny card; no "app-generated
request" cards. Start a task, press Stop in Codex → card shows "Stopped" at once (or within ~60 s if the new
hook isn't trusted yet). Ask for a shell command with "Approve for me" OFF → Allow/Deny still shows.
Claude Code: same as before (its own MCP tools no longer ask either).

_Last updated 2026-12-21 (branch `claude/no-claude-download`, based on main; NOT merged)_

## No more 322 MB Claude download (2026-12-21, branch `claude/no-claude-download`, NOT merged)
Owner: downloading 322 MB just to sign in is too heavy. Replaced it:
- `claude_setup.rs` deleted (with its tests). `cli_offer`/`cli_download` gone; Codex has its own
  `codex_offer`/`codex_download` in codex_setup.rs (same official GitHub download, button shows size).
- Claude, no CLI found ("nocli"): button **Sign in** → email-code window (`claude_connect_window`).
  Row text: "Sign in with your email code (Google sign-in needs Claude Code)". Setup header line:
  "Token numbers already work from this PC's logs · sign-in only adds live limits".
- No silent fail / endless wait: window can't be made → Err shown; user closes window before signing in
  or 1 h passes → `account-connect-failed` → "Try again" + reason; JS 20 s guard if opening hangs.
- CLI found → browser flow unchanged. A claude.exe left by v0.1.3's download (`<app local data>\claude-cli`)
  is still used if present (claude_connect.rs `old_download`).
- Demos: `usage-nocli` = Sign in (picture design/usage-nocli.png updated); `usage-dl` = Codex downloading.
Checks here: cargo test --lib 85 pass (2 claude_setup tests removed); Windows clippy 0 warnings;
themes.py + motion.py pass; usage/-empty/-new/-nocli/-dl/-connect/-setup + Settings × 3 themes: 0 JS errors.
NOT verified: real Windows 10/11 run of the email window.
Owner test (PC with no Claude Code): AI usage → Claude Connect → "Sign in" → small window → email → type
code → "Claude connected". Also: open it then close it → "Try again" + "window closed" text.

_Last updated 2026-12-21 (branch `claude/connect-browser`, based on main; NOT merged)_

## Connect always ends in the browser, also with NO claude CLI (2026-12-21, branch `claude/connect-browser`, NOT merged)
Problem (v0.1.2): Windows 10 PC with only the Store Claude app → no CLI → "Open Claude app" → cookie read
failed/locked → stuck. Owner: "the browser way is good, do that on Windows 10 as well".
- New `claude_setup.rs`. Connect → `claude_connect`: CLI found (cli_login::find) OR Notchy's own downloaded
  copy → `auth login --claudeai` in a console → browser (unchanged). Else "nocli" → JS asks `cli_offer` {who}
  (size only) → button **Download · 322 MB** (+ Email sign-in as 2nd) → `cli_download` {who}: fetch, check,
  then the SAME console/browser flow → "Connected ✓" or "Try again" with the reason.
- Claude source = Anthropic's official release bucket (what claude.ai/install.ps1 uses; install.ps1 now
  302s to downloads.claude.ai/claude-code-releases/bootstrap.ps1). Bases tried in order:
  `downloads.claude.ai/claude-code-releases` (blocked in this container, layout ASSUMED same), then
  `storage.googleapis.com/claude-code-dist-86c565f3-…/claude-code-releases` (checked live here:
  `/stable` = "2.1.352", `/<v>/manifest.json` → platforms["win32-x64"] = {binary:"claude.exe", checksum
  sha256, size 321807008}, `/<v>/win32-x64/claude.exe` HEAD 200, same size). Only those 2 hosts, https only,
  SHA-256 must match the manifest or the file is deleted. Stored `<app local data>\claude-cli\claude.exe`.
  Progress event `cli-download` {who, pct}; tab shows "42%" + "Downloading … · 42%".
- Codex: same buttons; `cli_offer`/`cli_download` use codex_setup.rs (GitHub release, digest-checked;
  new `latest_offer`, `download_own`), then `codex_login::connect_with` → `codex login` → browser.
- Removed "Open Claude/Codex app" + "Check again" (cli_login `app_login`, `open_desktop_app`, `app_id_ok`,
  `open_in_browser`). The desktop-app cookie read (claude_desktop.rs) stays a silent automatic bonus only;
  "locked" no longer shows any text.
- No OAuth inside Notchy: it only runs Anthropic's/OpenAI's own tool.
- Demos: `?demo=usage-nocli` (Download button, picture design/usage-nocli.png), new `?demo=usage-dl` (42%).
Checks here: cargo test --lib 87 pass (new `claude_setup_picks_checked_official_file`,
`claude_setup_version_text`); Windows cargo check + clippy 0 warnings; themes.py + motion.py pass;
usage/usage-empty/usage-new/usage-nocli/usage-dl/usage-connect/usage-setup + Settings × 3 themes: 0 JS errors.
NOT verified: the real 322 MB download + run (the ignored test `cargo test --lib claude_setup_download_for_real
-- --ignored` does it for this OS; not run here), downloads.claude.ai layout, that the standalone claude.exe
(not `claude install`ed) runs `auth login` fine on Windows 10, real Windows run of the buttons.
Owner test (PC WITHOUT any claude CLI): install the new build → AI usage tab → Claude **Connect** →
"Download · ~322 MB" → click → % counts up → black window opens + browser → sign in → "Claude connected ·
live limits on". File at `%LOCALAPPDATA%\<app id>\claude-cli\claude.exe`. Second Connect later = no download.

_Last updated 2026-12-21 (branch `claude/codex-mcp-baseline`, based on main; NOT merged)_

## Codex "Basic" level with no terminal (2026-12-21, branch `claude/codex-mcp-baseline`, NOT merged)
Goal: Codex shows live status even if the user never approves hooks in a terminal. Claude's flow unchanged.
- Source check (openai/codex `codex-rs/codex-home/src/instructions/mod.rs`): CLI AND app-server
  (desktop app / IDE) read `$CODEX_HOME/AGENTS.override.md` if it has text, else `AGENTS.md`, as global
  instructions. Confirmed with real Codex 0.179: `codex debug prompt-input` shows our block.
- Codex switch (Settings → Agents → AI agents) now also adds: `[mcp_servers.notchy]` in config.toml
  (no trust step needed) + a short block between `<!-- notchy:start -->`/`<!-- notchy:end -->` in the
  global AGENTS.md (or the override file when that has the user's text). Off / `--unhook-all` remove
  both; a file that held only our block is deleted. User text stays byte for byte (`mcp_codex_agents_md_block`).
  Startup adds them too when the switch is on (existing users get Basic after updating).
  The separate "Codex" row in the MCP list is gone (the switch owns it); Claude + chat app rows stay.
- MCP: INSTRUCTIONS + post_status/ask_user descriptions ask for post_status at start, each major
  step, and `done: true` + summary at the end. New `done` arg → card "Done" + answer (like Stop).
  MCP-only cards are `Codex:mcp:<folder>` (one per project) and get the folder name. An MCP-only card
  silent 10 min counts as finished (`MCP_QUIET_MS`, applied on the next agents event).
- Settings → Codex: "Basic: live status ✓ (no terminal needed)" + "Full: Allow/Deny + every step:
  needs a one-time approval in Codex (n of 6 done)" + "Approve in Codex" button → "Full ✓ …" when
  trusted. No warning colour when only Basic works. Picture `design/codex-levels.png`.
- Checks here: cargo test --lib 82 pass (new `reply_post_status_mcp_only_card`,
  `mcp_codex_agents_md_block`); Windows cargo check + clippy clean; themes/motion/agents/seek.py pass;
  38 demos + Settings × 3 themes: no JS errors. Manual helper: `CODEX_HOME=dir cargo test --lib
  mcp_codex_setup_for_real -- --ignored` (NOTCHY_OFF=1 removes).
  NOT verified: Codex model actually calling post_status by itself (no OpenAI login here,
  api.openai.com blocked). Owner must test.
- Owner test (Windows): update Notchy, start it once. Settings → Agents → Codex shows "Basic ✓".
  Open `%USERPROFILE%\.codex\AGENTS.md`: the notchy block is at the end, your text untouched.
  Codex desktop app → NEW chat → ask for a small task → Agents tab shows a Codex card with the
  folder name, steps, then "Done" + summary. Switch Codex off → the block and MCP entry are gone.
- Open items: a rival notch app also uses port 47821 → moving Notchy's port is a future task
  (hooks, MCP URLs, curl commands all carry it via PORT_MARK). With hooks trusted too, Codex may
  post steps both ways (hook steps + post_status lines on the same card): fine, watch for noise.


_Last updated 2026-12-21 (branch `claude/login-fix`, based on main; NOT merged)_

## Claude "Connect" didn't open the browser on Windows 10 (2026-12-21, branch `claude/login-fix`, NOT merged)
Root causes (cli_login.rs / claude_connect.rs):
1. Notchy only looked for `claude` on ITS OWN PATH (`where claude`). The Claude row only shows when
   `~/.claude/projects` exists, so Claude Code WAS used on that PC, just not findable: native
   installer's `~/.local/bin` added to PATH after Notchy started, npm `%APPDATA%\npm`, or only the copy
   inside VS Code/Cursor or the Claude app. → Notchy thought "not installed" and opened its in-app
   claude.ai window instead of the browser (and Google sign-in can't work there).
2. If that window failed to build (WebView2 trouble), the error was only logged: button said
   "Sign in there…" and nothing appeared. No end state for a failed/closed console either.
Fix:
- `cli_login::find(exe)`: own PATH → registry user+system PATH (`reg query`, %VARS% expanded) →
  `~/.local/bin`, `%APPDATA%\npm`, WinGet Links, pnpm, `~/.claude/local`, scoop, bun, `~/.npm-global/bin`
  → (claude only) newest `~/.vscode|.vscode-insiders|.cursor|.windsurf/extensions/anthropic.claude-code-*/
  resources/native-binary/claude.exe`. `.exe` before `.cmd`. `on_path` = old `where` check.
- `cli_login::start`: runs `"<full path>" auth login --claudeai` (Claude; checked `claude auth login
  --help` on 2.1.353) / `login` (Codex) in a NEW visible console (CREATE_NEW_CONSOLE, `cmd /s /c`
  raw line, PATH = ours + registry + tool folder so npm shims find node). On failure the console
  stays open (pause) and exits 1. Watch thread ends in `account-connected` OR `account-connect-failed`
  {who, text} (console closed early / failed / 10 min timeout).
- Desktop-app-only users (owner + friend: Claude/Codex from the Microsoft Store, NO CLI). Docs
  (code.claude.com/docs/en/setup): "the Desktop app also writes to ~/.claude/", so the usage numbers
  already show with no login. Live % needs a login:
  1. `find` also looks for the Code tab's own claude.exe in `%APPDATA%\Claude\claude-code\<ver>\` and
     `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude\claude-code\<ver>\`. GUESSED path, not
     documented. If it's there, Connect = browser sign-in as above.
  2. Otherwise `claude_connect`/`codex_connect` return "nocli" (no console). The tab shows "Sign in to the
     Claude app first" + **Open Claude app** (`cli_login::app_login` → PowerShell `Get-StartApps` app id →
     `explorer shell:AppsFolder\<id>`; not found → claude.ai in the browser) + **Email sign-in** (old in-app
     window, `claude_connect_window`, now returns errors). Codex: **Open Codex app** (else chatgpt.com/codex).
     Then it re-checks the login every 3 s for 5 min (claude_desktop.rs cookie / ~/.codex/auth.json).
  3. login "locked" (the Claude app keeps its cookie file locked while running): "Quit the Claude app
     once, then Check again" + **Check again** (`app_login` open=false).
  NOT verified: whether the Codex Store app writes ~/.codex/auth.json (the openai docs host was blocked
  here). If it does, Codex is live with no click at all.
- Usage tab keeps the state per account (`usage.conn`): Waiting… / Get… / Open window / Try again,
  failure also as a notch alert. Demo `?demo=usage-nocli`, picture `design/usage-nocli.png`.
- Note: if Claude Code's browser doesn't open, its console shows a link; signing in there shows a code
  to PASTE into the black window (that's Claude Code's own manual flow).
Checks here: cargo test --lib 83 pass (new `cli_login_*`), Windows cargo check+clippy clean, Linux
clippy no new warnings, themes.py + motion.py pass, usage/usage-empty/usage-new/usage-setup/
usage-connect/usage-nocli + Settings × 3 themes: no JS errors. NOT tested here: real Windows run.
Owner test (Windows):
- PC WITH Claude Code (best: one where `claude` works only in a new terminal, or installed after Notchy
  started): AI usage tab → Connect → black "Connect Claude" window + browser open → sign in →
  notch says "Claude connected · live limits on". Close the black window early → row says
  "…closed before you finished" + Try again.
- PC with ONLY the Claude Store app (owner/friend): AI usage → Connect → either the browser sign-in
  (if Notchy found the app's own claude.exe) or "Sign in to the Claude app first" + Open Claude app →
  app opens → if signed in, within ~5 s "Claude connected". If it says "Quit the Claude app once":
  tray → Quit Claude → Check again → connected → reopen Claude. Same with Codex (Open Codex app).
  Please send back: which of these happened, and the path of any claude.exe under
  %LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude (so we can confirm the guess).

## Codex one-click approve (2026-12-21, branch `claude/codex-connect`, NOT merged)
Problem: Codex skips Notchy's hooks until approved once in Codex's own review screen.
Research (openai/codex source): that screen is in the Codex TERMINAL app (tui
`startup_hooks_review.rs`: "Hooks need review → Review hooks / Trust all and continue"; also `/hooks`).
The desktop app is closed source: its only deep link in the source is `codex://threads/new`, no
hooks/settings link found; its codex.exe is inside WindowsApps (package `OpenAI.Codex_2p2nqsd0c76g0`,
AUMID `OpenAI.Codex_…!App`), no public `codex` alias. So the button uses path 3:
- `codex_setup.rs`: "Approve in Codex" → if `codex` is on PATH, open it in a new console (home folder);
  else tell the size and, only after "Download", fetch the latest `codex-<arch>-pc-windows-msvc.exe.zip`
  from github.com/openai/codex releases (URL must start with that repo's download path), check
  SHA-256 against GitHub's `digest`, unpack with Windows' own tar.exe into
  `%LOCALAPPDATA%\<app id>\codex-cli\`, open `codex-<arch>.exe` in a console. Never writes trust.
- Settings → Agents → Codex: short warn note + button (`fix` in agent_setup Row), download ask with
  size, "Codex is open: pick Trust all and continue", re-check on focus (turns "trusted ✓").
  Tip line: turn off "Approve for me" in Codex. Pictures `design/codex-approve-*.png`.
- Checks here: cargo test --lib 79 pass (new `codex_setup_*`), Windows cargo check + clippy clean,
  themes/motion/agents.py pass, 38 demos × 3 themes + Settings click flow: no JS errors.
  NOT tested here: real download/launch (Windows only).
- Owner test (Windows): Settings → Agents → Codex → "Approve in Codex" → "Download" (~size shown) →
  a black Codex window opens (may ask to sign in / trust folder first) → "Trust all and continue"
  → close it, click back on Settings → "trusted ✓". Then Codex app with "Approve for me" OFF →
  run a command → Allow/Deny in the notch.
- Not done: the downloaded copy isn't removed by the uninstaller unless app data is deleted.

## v0.1.7 (2026-12-22)
- Merged claude/agent-alert (agents::alert with agent+session+detail, pushAgentAlert queue, own SVG marks,
  --agent-claude/--agent-codex tokens). Owner publishes v0.1.7 on github.com.

## v0.1.6 (2026-12-21)
- Merged claude/codex-no-ask (Codex MCP gets only post_status + add_tasks via /mcp?agent=codex or
  clientInfo; no reply box/chips/hold for Codex). Owner publishes v0.1.6 on github.com.

## v0.1.5 (2026-12-21)
- Merged claude/codex-polish (is_own_tool auto-allow, Codex ghost prompts hidden, Codex Interrupt hook
  + 60 s safety net, interleaved Claude+Codex tests). Owner publishes v0.1.5 on github.com.
- Open: port 47821 clash with a rival app; ghost prompt wording only known from one example.

## v0.1.4 (2026-12-21)
- Merged claude/no-claude-download: the 322 MB Claude download is gone (owner: too heavy). No CLI →
  email-code sign-in window. Codex download kept. Owner publishes v0.1.4 on github.com.

## v0.1.3 (2026-12-21)
- Merged claude/connect-browser (claude_setup.rs downloads Anthropic's official claude.exe when no CLI is
  found, SHA-256 from manifest.json, then `auth login --claudeai` → browser; app_login removed).
- Unverified: the real 322 MB download + login on Windows 10; downloads.claude.ai layout (falls back to
  the GCS bucket, checked live). Owner publishes the v0.1.3 release on github.com.

## v0.1.2 (2026-12-21)
- Merged claude/codex-mcp-baseline (Codex Basic over MCP + AGENTS.md block, Full via hooks) and
  claude/login-fix (cli_login::find, app_login, never-silent Connect). Version 0.1.2 everywhere.
- Owner publishes the v0.1.2 release on github.com. Open: port 47821 clashes with a rival app (future);
  the guessed path of the Claude app's bundled claude.exe needs confirming on a real PC.

## v0.1.1 (2026-12-21)
- Merged claude/codex-connect (one-click "Approve in Codex", codex_setup.rs). Version 0.1.1 in
  package.json, package-lock.json, tauri.conf.json, Cargo.toml. RELEASE_NOTES.md has v0.1.1 notes.
- Owner publishes the release on github.com (cloud sessions can't): tag v0.1.1 on main, not pre-release.
- Owner test: Settings → Agents → Codex → Approve in Codex → Download → "Trust all and continue"
  → "trusted ✓"; Codex app with "Approve for me" OFF → Allow/Deny in the notch.

## Releases (2026-12-21)
- Everything above is on main. v0.1.0 release prepared: notes in `RELEASE_NOTES.md`.
- `build.yml` now also runs when a GitHub Release is published and attaches the `.exe` to it.
- Cloud sessions can't create releases or push tags (403). The owner publishes on github.com:
  Releases → Draft a new release → tag `v0.1.0` (create on main) → paste RELEASE_NOTES.md → Publish.
  The build then attaches the installer (~10 min).

## Approval card, Codex trust, Agents pass (2026-12-21, merged to main c6e70bf, build success)
B. Approval card redesign (big card + the approval row inside the Agents card, all agents):
   agent mark (pixel buddy) + agent name + "· project" (+N more pill); one line "wants to run"
   + the command in a soft mono chip ("wants to edit main.js", "wants to use <tool>"…, from
   `approvalWords()` in main.js, which splits Rust's summary); big rounded buttons: Deny (left,
   red text), small text link "Answer in terminal" / "Answer in Antigravity", Always or All edits
   (grey secondary), Allow (coloured main). SIZES.approval 124 → 128 (styles.css comment adds it
   up). Sorbet pastel card: Deny = ink with an outline. Pictures: `design/approval-{sorbet,frost,
   champagne}.png`, `approval-edits.png`, `approval-agy.png`, `approval-agents-{3 themes}.png`.
   The Agents row also got the "In terminal" link (it was missing there: dead end before).
C. Codex: (1) Settings → Agents → Codex now shows "Hooks installed · trusted ✓" or, in warning
   colour, "Hooks need approving once (n of 6 done): open a terminal, run codex, approve Notchy's
   hooks". It READS `config.toml` `[hooks.state."<…hooks.json>:<event>:<group>:<handler>"]`
   `trusted_hash` (key format from openai/codex `hooks/src/lib.rs hook_key`); never writes it.
   Re-checked when the Settings window gets focus. `codex_hooks::trust_from`, test
   `codex_trust_read_from_config`. (2) Permission reply checked against the current Codex source
   (`permission-request.command.output.schema.json`, `additionalProperties: false`;
   updatedPermissions/updatedInput/interrupt = hook FAILS): `approvals::permission_answer` never
   sends those to Codex, whatever is clicked; empty body = Codex asks itself. Test
   `approvals_codex_answer_matches_codex_schema`.
D. Agents tab pass: every button checked (chips, ✕, steps, Show more, file links, quick answers,
   quiz, Allow/Deny, reply). Fixes: working card shows the step it just finished under the current
   one (dim, ticked); a finished answer starts with a "Done" tag; approval row has the terminal
   link; demo Codex no longer shows "Always" (real Codex never gets it).
- Checks here: cargo test --lib 77 pass; Windows cargo check + clippy clean; themes.py,
  motion.py, agents.py, seek.py pass; 43 demos × 3 themes + Settings: no JS errors.
- Owner tests on Windows:
  1. Claude asks to run a command → new card: buddy, "wants to run [dir]", Deny / Always / Allow,
     small "Answer in terminal" link (click it → Claude's own prompt asks instead).
  2. Settings → Agents → Codex line: says trusted ✓, or tells you to approve. If it says approve:
     open a terminal, run `codex`, approve Notchy's hooks, come back to Settings → it turns ✓.
  3. Codex desktop app, Local chat, **"Approve for me" OFF**: ask it to run a command → Allow/Deny
     in the notch; click Allow → Codex runs it; Deny → Codex says it was denied.
  4. Agents tab while Claude works: current step + the last finished step under it; when done,
     "Done" + the answer.
- Next: tests/clip.py still expects old tab count; "Open" button idea.

## Round 2 on the same branch (parent relayed more owner bugs, 2026-12-21)
Done (each its own commit):
1. Stuck "!" mark: `Session.wait_until` = when "needs you" expires (310 s = approval give-up);
   past it with no news main.js shows it as working (one setTimeout, no ticking). A LATE
   `permission_prompt` Notification no longer re-marks. A pending approval card is dropped when
   Claude reports PostToolUse for the SAME tool+input (answered in its window) or on
   UserPromptSubmit/SessionEnd (approvals.rs `drop_finished`). Hovering the mark (now part of the
   hover zone, +54 px left) opens that session's card. Tests: `agents_needs_you_clears`,
   `approvals_answered_elsewhere_drops_only_that_card`, tests/agents.py.
2. Cherry-picked 35bfc4d (Codex live status hooks) from claude/agents-desktop.
3. Alert pill: one line always; project name shrinks with "…", the message stays
   ("Claude · notchy · asks a question", "wants to run a command"; `alertWords` in main.js).
   Demo `?demo=alert-long`, pictures `design/alert-long-*.png`.
4. Reply box only when a reply really reaches the agent (`REPLY_LIVE`: question, wake, held);
   otherwise hidden and the card drops its bottom row (`agentFootless`, 118→82 card, tab −36).
   No more silent "2 to send". (Rust queue kept: MCP read_messages still uses it.)
NOT done yet (next session):
- B. Approval card redesign (reference design/research/agents-card-reference.png on branch
  claude/agents-ref + competitors-2026-12.md): agent mark + project, "wants to run `dir`" in a
  code chip, big rounded Deny / Allow (main) / Always-or-All-edits (secondary), "terminal" as a
  small text link. Tokens only, 3 themes.
- Codex desktop app showing nothing. Research (openai/codex source, codex-rs): hooks.json IS read
  by the app-server too (same code as CLI); `[features] hooks` is on by default; commands run via
  the session shell (PowerShell: `powershell -NoProfile -Command`, or cmd /c), stdin = JSON, so
  curl.exe should work. MAIN SUSPECT: trust. Untrusted or changed hooks are SKIPPED SILENTLY.
  Trust lives in `%USERPROFILE%\.codex\config.toml` as
  `[hooks.state."C:\Users\<you>\.codex\hooks.json:stop:0:0"]` with `trusted_hash = "..."`.
  The 4 new /codex/event hooks (35bfc4d) need trusting once too. Notchy only ADDS Codex hooks,
  never edits them, so it doesn't break trust itself. Owner check below. Idea for next session:
  Settings → Agents shows "Codex hooks: not trusted yet" by reading those keys; maybe a
  `notchy.exe --codex-hook <event>` command later (would need trusting again, so not now).
- Owner checks (Windows): see the message to the parent (Q1–Q4 + R1–R4 below).
  R1. Make Claude ask for permission, answer in Claude's window → the "!" by the pill goes away
      (at once, or at most ~5 min if Claude sends nothing).
  R2. Alert pill stays one line with a long folder name.
  R3. While Claude works, no reply box; after it finishes (Code tab) the box shows and works.
  R4. Codex: open %USERPROFILE%\.codex\hooks.json → entries with 127.0.0.1:47821/codex/... ;
      open %USERPROFILE%\.codex\config.toml → `[hooks.state."...hooks.json:stop:0:0"]` with
      `trusted_hash`. Missing = never trusted: run `codex` once in a terminal and approve the hooks
      in its review screen, then try the app again.

## Claude's own questions in the notch (2026-12-21, merged to main 5435a6b, build success)
Owner's bug (Claude desktop Code tab, local): Claude's built-in AskUserQuestion showed only a
"!" + "AskUserQuestion"; typing "blue" said "2 to send" (queued); the notch stayed open.
- How it answers (docs + tried with real Claude Code 2.1.353 here): the PermissionRequest hook
  replies allow + `updatedInput` = Claude's own input + `"answers": {question text: label}`.
  Multi-select = labels joined ", ". Any other text = typed "other" answer. Claude shows its own
  dialog AT THE SAME TIME; answering there sends PostToolUse(AskUserQuestion) while our hook is
  still held → `question::done` lets it go and the question leaves the notch.
- New `src-tauri/src/question.rs` (Quiz on the session, waits ≤5 min like approvals, command
  `agent_quiz`). PreToolUse already shows it read-only; the PermissionRequest makes it clickable.
  No click in 5 min, or Settings "Ask me in the notch" off → read-only: "Answer in Claude's
  window". Cleared on PostToolUse(AskUserQuestion) / Stop / new prompt / SessionEnd / ✕.
- Card (main.js `quizBody`/`quizButtons`/`quizAnswer`, styles.css `.ag-opts`): tag "Color · 1 of 3",
  question, one button per option (row under it, card 152 tall, tab +34), multi-select = toggle +
  Next/Send, ‹ back. Reply box = "Something else…": typed text answers that page (never queued).
  All answers go to Claude together after the last page. Rust fallback: `reply::send` answers a
  one-question quiz too.
- Not pinned: no big approval card, notch closes on mouse-out like other states; the pill shows
  the "!" agent mark. Likely cause of "stuck open": the reply box kept the keyboard after Send.
  Now the box lets go after answering, and a window blur (click into another app) ends typing.
- Checks here: cargo test 72 pass (new question_* tests); Windows clippy clean; themes.py,
  motion.py pass; tests/agents.py extended (click flow, multi, back, typed answer → agent_quiz
  not agent_send, not pinned + "!" mark, read-only); 37 demos × 3 themes no JS errors.
  Real end-to-end: Notchy debug build (xvfb) + real Claude Code in tmux: answered via Notchy →
  Claude said "blue-ish teal"; answered in Claude's window → Notchy released it, nothing queued.
  Demos `?demo=agents-question` / `agents-question-ro`; pictures `design/agents-question-*.png`.
- Owner tests on Windows (Claude desktop → Code tab, local session):
  Q1. "Ask me 3 questions with AskUserQuestion (one multi-select)" → notch shows question +
      buttons, "1 of 3"; click through → Claude gets all answers.
  Q2. Same, type "blue" in the box → counts as the answer (not "2 to send").
  Q3. Move the mouse away while it waits → notch closes, small "!" by the pill.
  Q4. Answer in the Claude window instead → the question leaves the notch.
  Unknown: whether the desktop app's own dialog also closes when the notch answers (the
  terminal's did). Tell me if it stays.

## Codex live status (2026-12-21, cherry-picked into claude/ask-question, now on main)
- Owner's test: Codex desktop app working ("Approve for me" on) → Agents tab "No agents
  running". Cause: Notchy only had Codex PermissionRequest + Stop hooks, so a working Codex sent
  nothing (and with Approve-for-me it never asks).
- Fix: codex_hooks.rs adds SessionStart, UserPromptSubmit, PreToolUse, PostToolUse → curl →
  `/codex/event` (approvals.rs, answered at once, never decides). `summarize` knows Codex shell
  tool names (shell / exec_command / local_shell, command as a list). Tests: 69 pass, clippy 0.
- Owner must: restart Notchy (writes the new hooks), then in Codex TRUST the changed hooks once
  (Codex won't run new/changed hooks until trusted; if the app never asks, run `codex` once in a
  terminal → hooks review). Only LOCAL Codex chats can be seen: a chat running in Codex's cloud
  environment ("Edit environment" button in the owner's screenshot) runs on OpenAI's machines,
  where no hook on the PC can see it.
- Not verified: Codex isn't installed here; exact Codex hook field names for prompt/tool come
  from its source (same as Claude's).

## Merged to main (2026-12-21, "merge agents-desktop to main")
- claude/agents-desktop (section below): reply after a finished Claude turn (wake hook), ✕ +
  chips, markdown answers, Claude chat app MCP bridge, "All edits". main had no new commits, so
  the merged tree = the tested branch (68 Rust tests, Windows clippy 0, 35 demos × 3 themes).
- Owner to test on Windows: tests A–F below. The installer build runs on this push to main.

## Agents for the desktop apps (2026-12-21, branch `claude/agents-desktop`, merged)
Owner's ask: Notchy must work great with the Claude DESKTOP app (Code tab + chat) and the Codex
desktop app, not just terminals; the finished card felt "stuck".
1. Reply after a Claude turn FINISHED (built, verified here with real Claude Code 2.1.353):
   - Claude Code's `asyncRewake` hook option: a command hook that runs in the BACKGROUND; exit
     code 2 + text wakes Claude with that text. Notchy adds a 2nd Stop entry to
     ~/.claude/settings.json: `{"type":"command","command":"<notchy.exe>","args":["--claude-wake"],
     "asyncRewake":true,"timeout":660}` (`args` = no shell, so bash/PowerShell quoting can't break it;
     path follows Notchy if moved). `reply::wake_cli` posts the hook JSON to `/wake` and waits
     ≤10 min (`WAKE_WAIT`); reply from the notch → `Sent::Woken` → stderr + exit 2.
     Released on UserPromptSubmit / SessionEnd / ✕ / the next Stop. Claude is never held.
   - Box text: "Reply · Claude starts again with it"; after Send "Sent · starting".
   - Sessions whose wake hook was seen are never held by the http Stop any more. The old
     "typing while it finishes" hold (Codex, older Claude) is now 30 s (was 60).
   - Safety: AI_AGENT says Claude Code < 2.1.345 → helper exits at once (an old Claude would run
     it as a blocking hook). Risk left: a Claude that knows asyncRewake but not `args` would run
     notchy.exe with no args (opens Settings). Not seen; tell the owner if Settings pops up.
   - Real test here: Notchy (fake HOME) + `claude -p --input-format stream-json` with Notchy's own
     installed settings → "Hello." → `/debug/send` (debug builds only) → "woken" → Claude said the
     reply word. Wake hook also tested on its own (script) twice.
2. Finished card: ✕ (block head + chips; `agent_dismiss` drops it in Rust and ends any wait).
   Finished > 2 min → only a chip (dimmer); all shrunk → "No agents running" + chips (186 tall).
   Click a shrunk chip → its block opens again. One setTimeout for the next 2-min/10-min moment
   (`agentsLater`), no ticking. Heights: main.js `agentsHeight` + styles.css comment.
3. Answer as simple text: Rust keeps markdown now (cut at 1200 chars); `agentMarkdown` in main.js:
   `code`, **bold**, [text](link) (file links = button → `agent_reveal`, Rust allows only existing
   files INSIDE the session's cwd, shown selected in Explorer, never run; web links = plain text),
   headings / quotes / bullets / fences dropped, rest escaped.
4. Allow/Deny in the desktop Code tab: docs say Code tab local sessions use ~/.claude/settings.json
   hooks and ~/.claude.json MCP; whether its permission prompts fire PermissionRequest hooks is NOT
   documented → owner test (below). No code change needed if they do.
5. Claude CHAT app: Settings → Agents → "Claude chat app" → Add Notchy writes
   `mcpServers.notchy = {command: <notchy.exe>, args: ["--mcp-stdio"]}` into
   %APPDATA%\Claude\claude_desktop_config.json (+ Store version under
   %LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude). `mcp::stdio_cli` passes each
   stdin line to /mcp (keeps Mcp-Session-Id), answers on stdout; Notchy closed → polite error.
   Client "claude-ai" → agent "Claude chat" (own row, Claude's buddy); ask_user waits 50 s there.
   Only our entry is touched, broken file left alone, `--unhook-all` removes it. Verified: the
   bridge by hand and with real Claude Code as a stdio MCP client ("Shown."). Chat app itself not
   run here (Windows/mac app). No hooks exist in the chat app: only ask_user / post_status /
   add_tasks / read_messages, and only when Claude decides to call them.
6. Codex desktop app (research in openai/codex source, docs site unreachable): the app runs
   `codex app-server`, same engine as the CLI: it reads ~/.codex/hooks.json (hooks are stable and
   on by default now; new hooks need trusting once) and config.toml `mcp_servers` (url servers
   too). So Notchy's existing Codex hooks (PermissionRequest → Allow/Deny, Stop → held reply) and
   MCP entry should work there unchanged. Codex hooks are command-only, no asyncRewake → reply
   after a Codex turn only while you were typing (30 s hold). "Always" stays off for Codex
   (updatedPermissions makes Codex refuse). Unknown: how the app shows the trust prompt.
7. "All edits" button (parent's extra; idea from the old branch agents-reply-1797805167, NOT
   its code): shown instead of "Always" only when CLAUDE asks to Edit/Write/MultiEdit/NotebookEdit
   (`can_edits`), on the big card and in the Agents block. Answer = allow + `updatedPermissions`
   `addRules` for exactly those 4 tools, `destination: "session"` (memory only, ends with the
   session). Deliberately NOT `acceptEdits` mode (that also auto-approves mkdir/mv/cp commands).
   Never for Codex/Antigravity/shell. Test `approvals_all_edits_only_edit_tools`, demo
   `?demo=approval-edits` (`design/approval-edits.png`). Owner test F below.
- Checks: `cargo test -- --test-threads=1` 68 pass (new: reply_wakes_finished_turn,
  reply_wake_released_and_timed_out, reply_claude_version, hooks_wake_path_follows_notchy,
  mcp_chat_config_add_remove, agents_linked_file_stays_in_project); Windows cargo check + clippy
  clean; themes.py + motion.py pass; new `tests/agents.py` (markdown cases, ✕, chip at 2 min on
  time, reply-after-finish box, 3 themes); 34 demos × 3 themes + Settings page, no JS errors.
  Pictures: `design/agents-wake-{sorbet,frost,champagne}.png`, `design/agents-chip-*.png`.
- Owner tests on Windows: see the "Owner tests" list sent to the parent session (same as below).
  A. Claude desktop → Code tab (local): ask something small; when it finishes, type in the
     notch box ("Reply · Claude starts again") → Claude answers in the app within seconds.
     Then type a new prompt in the app instead → the box goes back to "reply in its window".
  B. Same tab: ask it to run a command (e.g. "run dir") → Allow/Always/Deny in the notch?
     If nothing shows, tell me (then the Code tab doesn't fire PermissionRequest hooks).
  C. ✕ on a finished card; wait 2 min → chip; click chip → answer; links to files open Explorer.
  D. Settings → Agents → Claude chat app → Add Notchy → quit Claude from the tray, reopen →
     in a chat: "use notchy ask_user to ask me yes or no" → buttons in the notch.
  E. Codex app: approve once if it asks to trust hooks; a command needing approval → Allow/Deny
     in the notch; Settings → Agents → Codex → Add Notchy → "use notchy post_status".
  F. Claude asks to edit a file → "All edits" → later edits in THAT session don't ask; a shell
     command still asks; a new session asks again.
- Next: `tests/clip.py` still fails on main (expects 14 tab buttons); "Open" button idea.

## Merged to main (2026-12-21, "approve seek merge")
- claude/media-seek: drag/click the song bar to jump (Media tab + Home card). Checked on merged
  main: seek/themes/motion tests, 61 Rust tests, all demos × 3 themes no errors, Windows check.
- Owner to test on Windows: YouTube in Chrome/Edge, Spotify, letting go outside the notch.
- Known: tests/clip.py fails (expects 14 tab buttons, finds 10) since the tab changes; the app
  is fine, the test needs updating. Open: Agents "Open" button.

## Merged to main (2026-12-21, "approve agents merge")
- claude/agents-reply: reply box + held Stop, MCP server (ask_user, post_status, read_messages,
  add_tasks), Agents tab redesign (wide block per session, tokens, plan, steps, final answer),
  5-min approval give-up, Settings → Agents switches, --unhook-all uninstall, agent mark by the pill.
  Checked on merged main: 61 Rust tests, themes + motion, all demos × 3 themes no errors, Windows check.
- Still open: "Open" button (bring the agent's window forward), Codex context size vs a real file.
- claude/media-seek: built (see next section), NOT merged.

## Drag the song bar to jump (2026-12-21, branch `claude/media-seek`, NOT merged)
- Owner chose drag/click only (no ±10 s buttons). Works on the Media tab bar (`.progress`) and the
  Home music card bar (`.wm-bar`, shows a small time label above the thumb while dragging).
- media.rs: `MediaState.can_seek` (GSMTC `Controls().IsPlaybackPositionEnabled()`), command
  `media_seek(position_ms)` → `TryChangePlaybackPositionAsync` (StartTime + ms × 10 000 ticks),
  error "This player can't jump" if the player says no; wakes the poller. Non-Windows stub.
- main.js "Drag (or click) the song bar": pointer capture; `seek.drag` keeps the notch open
  (mode()) and clickable (set_pinned) even off the bar; thumb + time follow the pointer, Rust's
  1 s updates don't fight it; ONE seek on release. Then `seek.hold`: the new spot shows at once,
  stale "old spot" updates are ignored for 2.5 s (browsers are slow). Lyrics re-sync by themselves.
- No `can_seek` (or no length) → class `can-seek` off → bar exactly as before.
- styles.css: `.seek-hit` (invisible taller grab area), hover/drag thumb grows 1.25×, `.seek-tip`.
  now-playing.js: `.elapsed` stays the first child of the bar.
- Test: `python tests/seek.py` (mocked Tauri: drag, off-bar, past end, stale update, click,
  can't-seek, Home bar; + `?demo=expanded` in 3 themes). Also passed: motion, themes, playing,
  home, `cargo test -- --test-threads=1` (61), Windows `cargo check` + clippy clean.
- Known, NOT from this branch: `tests/clip.py` fails on main too (expects 14 items, finds 10);
  `cargo test` in parallel sometimes fails `pdf::tests::picture_tools` (shared temp folder).
- Owner must test on Windows: YouTube in Chrome and in Edge (drag, click, lyrics follow), Spotify,
  dragging off the notch and letting go outside it, a player that can't seek (bar acts as before).

## Agents redesign + owner's queue (2026-12-21, branch `claude/agents-reply`, NOT merged)
- Agents tab = ONE wide block (530 px) for the chosen session; with several sessions, chips on
  top pick one (needs-you first). Row 1: pixel buddy, agent, state dot, prompt as accent title;
  right, muted: `+12 −3`, "61.2K tokens", "Plan 2/3", steps button "≡ 5 ⌄" (opens the step list).
  Row 2: current step + time while working; final answer when done (2 lines + "Show more").
  Row 3: reply box (round send); Allow/Always/Deny or ask_user chips sit left of it.
  Heights: 158 empty, 170 one session, +28 chips, +54 opened (`agentsHeight()` main.js =
  styles.css comment = tests/motion.py). Pictures: `design/agents-card-{sorbet,frost,champagne}.png`.
- Approvals in the Agents tab: while you look at the tab and the approval's session is shown,
  Allow/Deny are in its block (not the big card). Card now carries `key` (approvals.rs).
- agents.rs: `answer` (Stop's `last_assistant_message`, else last text of `transcript_path`),
  `tokens` (LAST usage in the transcript = how much the chat holds now; Codex `token_count`),
  `context_max` (Codex), `plan_done/plan_total` (TodoWrite), up to 30 steps. Transcript: only
  its last 512 KB, read at PostToolUse/Stop, outside the lock.
- Approval cards give up after 5 min (was 590 s) → the question goes back to the agent's window.
- `agent_setup.rs` (new): Settings → Agents → "AI agents" switch per agent (Claude Code / Codex
  / Antigravity) removes/adds its hooks (+ MCP entry when off); off is remembered in Settings
  `agent_hooks_off`, so starting Notchy doesn't add them back. "Ask me in the notch"
  (`approvals_in_notch`, default on; off = approvals answered in the agent's own window).
  `--unhook-all` (main.rs → antigravity_hooks::cli; `--agy-unhook` does the same) removes
  ONLY Notchy's entries: Claude settings.json hooks + our status line, Codex hooks.json,
  Antigravity hooks.json, MCP entries. Uninstaller (hooks.nsh) now runs `--unhook-all`.
  Tests: install → uninstall = original JSON (Claude 3 cases, Codex 2), broken file untouched.
- Closed notch: small agent mark LEFT of the pill while an agent works (buddy + pulsing dot,
  "!" when it needs you). Demo `?demo=agents-pill`.
- MCP tool `add_tasks(titles)` → Notchy's to-do list (Timer tab / Tasks widget), pop-up
  "Claude added 2 to-dos". Tool list now: ask_user, post_status, read_messages, add_tasks.
- Verified here: `cargo test --release` 61 pass; Windows clippy 0 warnings; themes.py +
  motion.py pass; 32 demos × 3 themes no JS errors (new: agents-needs, agents-done,
  agents-more, agents-steps, agents-pill); settings page no errors (`design/settings-agents.png`);
  real `notchy --unhook-all` on Linux with a fake home: all 5 files cleaned, user entries kept.
- Owner must test on Windows: (1) Agents tab with a real Claude Code session: title, tokens,
  Plan, steps list, final answer after it finishes, Show more. (2) An approval while the Agents
  tab is open → Allow in the block works. (3) Leave an approval 5 min → it goes back to the
  terminal. (4) Settings → Agents → switch Claude Code off → `~/.claude/settings.json` has no
  127.0.0.1:47821 entries; on → back; restart Notchy → stays as set. (5) Uninstall → agents'
  files clean, Antigravity still runs commands. (6) Agent mark beside the closed pill.
  (7) Ask Claude "add 'test the notch' to my to-dos with notchy add_tasks" (MCP added).

## Reply from the notch: two-way Agents card (2026-12-21, branch `claude/agents-reply`, NOT merged)
- Owner's goal: act from the notch (reply, answer questions, steer) without the terminal.
- UI: reply box under the live card (text field + round Send, Enter sends, Esc leaves). Uses the
  existing `startTyping`/`set_typing` trick, so the notch takes the keyboard only while you're in
  the box. Ask cards: "CLAUDE ASKS · 1:37" + question + up to 4 answer chips. Held turns: countdown
  in the box. Agents height 206 → 242 (SIZES + styles.css + tests/motion.py).
- `reply.rs` (new): where a message goes: open `ask_user` question → its answer; held Stop → Claude/
  Codex continue with it ({"decision":"block","reason":…}); busy → queued, handed over at Claude's
  next PostToolUse (`additionalContext`), at Stop, or via `read_messages`; finished → "Too late".
  Stop is held ONLY while you type in that session's box (up to 60 s) or if Settings → Agents →
  "Wait for a reply" (Off default / 15 / 30 / 60 s). Leaving the box empty lets it stop at once.
  Antigravity: its Stop can only say "stop" → box says "Reply in Antigravity".
- `mcp.rs` (new): MCP server on the same port, `/mcp` (JSON POST; GET 405). Tools `ask_user`
  (waits 110 s, then "no answer yet"), `post_status`, `read_messages`. Settings → Agents page:
  "Add Notchy" for Claude Code (writes `~/.claude.json` mcpServers.notchy with "timeout": 300000)
  and Codex (`[mcp_servers.notchy]` in `~/.codex/config.toml`, tool_timeout_sec 300), plus a
  "Tell your agent" line with Copy. Uninstaller (`--agy-unhook`) removes both.
- Hook time limits: Claude + Codex Stop 5 s → 90 s (`STOP_TIMEOUT`); existing installs are
  upgraded (Claude: number only; Codex: our entry replaced → Codex asks to trust it once again).
- Owner's bug fixes (agents.rs): prompt showed "<system-reminder>" → `clean_prompt` drops leading
  <tag>…</tag> blocks (slash command → "/review"; nothing left → keeps the old prompt). Rows named
  "Claude": folder from worktree paths (`.claude/worktrees/x`, `.claude-worktrees/repo/x`), other
  payload fields; no folder → the row is named after the first words of the prompt. Last
  SessionStart/UserPromptSubmit field names + cwd go to `%TEMP%\notchy-agents-debug.json`
  (no prompt text): if a row still says just "Claude", ask the owner for that file.
- Verified here: `cargo test --release` 57 pass (new: reply_* 7, mcp_* 5, agents prompt/folder,
  hook upgrades); Windows `cargo check` + clippy 0 warnings; themes.py + motion.py pass; demos
  `agents-reply`, `agents-held`, `agents`, `agents-empty` × 3 themes, no JS errors
  (`design/agents-reply-*.png`, `design/agents-held.png`, `design/settings-agents.png`).
  REAL Claude Code 2.1.353 against the real handler code (`mcp_serve_for_real`): `claude mcp list`
  → "√ Connected"; post_status → "Shown."; ask_user answered after 70 s → "The user answered: Yes"
  (needs the 300 s timeout: without it Claude cuts the call at 60 s, seen and fixed); Stop http
  hook held, reply sent after 3 s → Claude continued with the text, the next stop went through.
- NOT verified (owner's Windows PC): typing focus in the box and giving focus back; Codex (not
  installed here: Stop block is confirmed in Codex's source, MCP over HTTP not run); Settings
  buttons writing the real files; uninstaller removing them.
- Next ideas: Codex PreToolUse/PostToolUse hooks (live steps + mid-task steering for Codex);
  reply from the small "Finished" pill.
- QUEUED owner requests: items 1, 2, 3 (mark), 5, 6, 7, 8 are BUILT (section above). Still open:
  4. "Open" button: bring the agent's terminal / VS Code window forward. NOT built: finding the
     right window on Windows (by process tree / cwd) can't be tested here and would often pick
     the wrong window; needs a Windows session (EnumWindows + process parent chain of the hook's
     curl/claude.exe) and the owner's PC to try.
  - Codex context size: shown only when its rollout file has `model_context_window` (hover the
    tokens). Not checked against a real Codex file here (Codex isn't installed).

## Merged to main (2026-12-21, second batch, owner said "approve all three")
- browser-login (Claude/Codex Connect via `claude auth login` / `codex login` in the normal
  browser), pill-no-bolt, smoothness. Checked on merged main: 41 Rust tests, themes + motion
  tests, 25 demos × 3 themes no errors, Windows cargo check.
- Owner to test on Windows: Reconnect → browser → Google → LIVE (Claude and Codex); no bolt in
  the small pill; Agents spinner smooth.
- NEXT idea: reply from the notch in the Agents card: BUILT on `claude/agents-reply` (top).

## Browser sign-in for Claude + Codex (2026-12-20, branch `claude/browser-login`, NOT merged)
- Owner's problem: Claude "Reconnect" opened Notchy's own window (typing email + code; Google
  refused inside app windows; window opened centred, its title bar/X hidden behind the notch).
- New `cli_login.rs` (shared): `installed(exe)` (`where`), `start_in_console` (visible console,
  stays open with "pause" only if the command fails), `watch(file)` (every 2 s, max 10 min, stops
  on change) and `emit_connected` → event `account-connected` {who, ok} (replaces
  `claude-connected`). Pill: "Claude connected · live limits on" / "Codex connected · …".
- Claude (`claude_connect.rs`): Claude Code on PATH → runs `claude auth login` (opens the NORMAL
  browser, Google works) and watches `.credentials.json` (CLAUDE_CONFIG_DIR or ~/.claude), then
  `claude_login::refresh` (source 2). Command now returns "browser" | "window".
  No Claude Code → old in-app window, now placed BELOW the notch area (`window_spot`, test
  `connect_window_below_notch`), hint: use email code; Google may not work; install Claude Code.
- Codex (`codex_login.rs`): same helper with `codex login`; now 10 min wait (was 5) and the pill.
- Button tip/text: "Opens your browser to sign in…" → "Sign in in browser…" (or "Sign in there…"
  for the window). Preview `?demo=usage-connected` (pill). Pictures:
  `design/browser-login-setup.png`, `design/browser-login-connected.png`.
- Never reads browser cookies or passwords (the tools save their own login files).
- Verified here: Windows `cargo check` + clippy clean (0 warnings), `cargo test --release` 41 pass,
  Chromium usage-setup/usage-connect/usage/usage-connected: no JS errors, button click text OK.
- NOT verified (owner's PC, Windows only): Claude Code installed → click Connect/Reconnect on the
  Claude row → console "Connect Claude" + browser opens → sign in with Google → console closes →
  notch says "Claude connected · live limits on" → bars get LIVE. Same for Codex. Without Claude
  Code: window opens below the notch with title bar + X visible. `claude auth login` is the
  documented command; if the console stays open with an error, send a photo of it.
- NEXT: owner tests, then says "approve" to merge to main.

## Smoothness pass (2026-12-21, branch `claude/smoothness`)
- Agents tab rebuilt its whole HTML every second (elapsed time was in the change key), which
  restarted the spinner + pulsing dots each second (hitch). Now the tick only rewrites
  `.ag-elapsed`; a full rebuild happens only when a session really changes.
- `tests/motion.py` now also covers the Agents tab (158 empty, 206 with a session).
- Checked: motion test passes; all 25 demos × 3 themes load with no JS errors / 404s.
  Owner: check on Windows that the Agents spinner turns smoothly.

## Merged to main (2026-12-21, owner said "merge all four")
- battery-bolt, sorbet-default-tabs, logo-cleanup, agents-tab are on main; GitHub Actions builds
  the installer. Owner to test on Windows: bolt at 100%, Sorbet default + 3 themes, new logo in
  Settings, Agents tab with a NEW Claude Code session (steps appear, clicking sessions works).
- Old mixed branch `claude/zen-darwin-slds7y`: do NOT merge (everything is on main now).
- NEXT (fresh session): "Reply from the notch" in the Agents card (Stop hook returns
  {"decision":"block","reason": text}; hold Stop briefly while the reply box is open). Test on Windows.

## Design samples: Agents + AI usage tabs (2026-12-21)
- `design/samples/agents-usage.html` (+ PNGs agents-a/b/c, usage-a/b/c). Pictures only, Sorbet.
  Agents A pastel cards / B live feed + reply / C compact rows + Pip. Usage A rings / B meters +
  look-back chart / C dot-matrix numbers.
- Owner picked **Agents B** and said keep AI usage as it is. BUILT on `claude/agents-tab`:
  left = session buttons (click to choose), right = live card (agent · elapsed, prompt up to 2
  lines, last 3 finished steps ticked, current step with spinner / "!" when it needs you, +/-).
  Rust: `Session.steps` (MAX_STEPS 3, cleared on a new prompt; test `agents_keep_last_steps`).
  Sorbet paints `.ag-card` powder blue; other themes use `--card`. Size: agents 206 tall with
  sessions, 158 empty. Reply box NOT built yet (Stop-hook trick, needs testing on Windows).
- Checked: `cargo test --lib agents`, Windows cargo check, Chromium screenshots in sorbet,
  frost, champagne + clicking a session. Preview `design/agents-preview.png`.

## Agents tab (2026-12-21, prompt 05 steps 1–3)
- New tab (terminal icon, between AI usage and Convert; on by default, can be turned off in
  Settings → Tabs). One row per session: agent buddy, folder · last prompt, state
  (Working / Needs you / Done / Ready), current step ("Edit hover.rs", "Run: cargo test"),
  elapsed time, +lines −lines. Up to 3 rows, then it scrolls. Pulsing dot on the tab icon
  and the companion's `is-working` mood while an agent works.
- Rust: `agents.rs` (in-memory map, dropped 10 min after done / 60 min silent). Claude Code
  sends 5 new NON-blocking http hooks to `/event` (empty reply at once, never a decision);
  `/permission`, `/notify`, `/stop` also update it. Codex: waiting on permission, done on stop.
  Antigravity: one row per folder (no session id), waiting on run_command card, done on stop.
- Hooks: added to `claude_hooks.rs` (auto install, only adds) and `hooks/claude-settings.json`.
- JS: `renderAgents` in main.js, reacts to the `agents` event only; 1 s ticker only while the
  tab is open and something works. All 10 tabs on → slimmer tab buttons (`.tabs.many`).
- Verified here: `cargo test --release` (38 pass, incl. agents_*), Windows `cargo check` clean,
  Linux run: `/event` answers 200 empty in ~1 ms, demo screenshots in all themes
  (`design/agents-preview.png`, `?demo=agents`, `?demo=agents-empty`).
- NOT verified (owner's PC): real Claude/Codex/Antigravity sessions showing up, that Claude
  doesn't feel slower, lines counts on real edits. A NEW Claude session is needed after Notchy
  adds the hooks.
- Next (step 4, ask owner first): reply from the notch via Stop hook; tokens per session.
- Note: headless Linux run panics in tao's event loop (no D-Bus) even without these changes.


## Competitor research (2026-12-20)
- Owner sent recordings of two rival notch sites. Notes: `design/research/competitors-2026-12.md`.
- Prompt 05 (live Agents view): steps 1–3 DONE (see Agents tab below); step 4 waits for owner.
- Biggest gap: a LIVE agents view (each step, lines changed, tokens, reply from notch). Both
  rivals sell it as their headline. Proposed as the next feature; waiting for owner's OK.
- Phone task sync like the Mac rival (Apple Reminders) is not doable on Windows; our LAN
  phone upload already covers "drop from phone".

## No bolt in the resting pill (2026-12-21, branch `claude/pill-no-bolt`)
- Owner found the always-on bolt in the closed pill annoying: removed (`.idle-bolt` svg, CSS,
  `is-charging` class; pill stays 110 px). Kept: plug-in "Charging 64%" pop-up, header battery
  bolt and Home widget bolt while plugged in. Checked in Chromium.

## Plugged-in bolt (2026-12-20)
- Owner: at 100% with the charger in, the bolt vanished (Windows stops "charging" when full).
  Now the bolt (pill, header, Home battery widget) follows `plugged`; the charging colours and
  glow animations still follow `charging`. Checked in Chromium (`?demo=home`); owner to confirm
  on Windows at 100%.
## Sorbet default + default tabs (2026-12-21, branch `claude/sorbet-default-tabs`)
- Branches now: one per feature off main, each approved/merged on its own:
  `claude/battery-bolt`, `claude/agents-tab` (+ competitor notes, prompt 05), this one.
- Graphite removed as a choice; Sorbet is the default (Rust default, JS fallback `themeId`,
  first paint `<html data-theme="sorbet">`). Saved "graphite"/"ember" → Sorbet on load.
  Graphite's values live on as `src/themes/base.css` (`:root` base every theme builds on;
  frost/champagne rely on it for tokens like `--bg`). Don't delete it.
- New installs show tabs Home, Music, Timer, Clip, AI usage (+ Agents once that branch merges);
  Phone, Capture, Convert are hidden (behind the grid button). Existing users keep their choice.
- Checked: `python tests/themes.py`, Windows `cargo check`, Chromium screenshot.
- NEXT: design samples (pictures only) for Agents + AI usage tabs, rival-inspired; owner picks.
## Old "N" logo removed (2026-12-21, branch `claude/logo-cleanup`)
- `src/notchy.svg` (Settings page, bottom-left brand mark) was the old teal "N"; now a copy of
  `design/logo/logo.svg` (sunset waves + Pip). Tray/app/installer icons already used the new one.
  If the logo changes again: copy logo.svg over src/notchy.svg and re-render src-tauri/icons.

## Side bubble (2026-12-21)
- When the timer AND stopwatch both run, the small "counting" pill shows the timer and a
  separate little pill (`.side-pill`, outside #notch, index.html) slides out on the right
  with the stopwatch (own icon). Hidden while the notch is open. Display only (not
  clickable: the native hit rect is just the main pill). Demo `?demo=counting-both`,
  preview `design/side-bubble-preview.png`. Owner must check it on Windows.

## Logo (2026-12-21)
- FINAL: owner picked **v3 A · Sunset waves** (layered purple/pink/peach hills, Pip looking
  up at a top-edge notch showing music bars + mini Pip). Master file `design/logo/logo.svg`
  (= `v3-A-waves.svg`); earlier rejected rounds: `concept-*`, `v2-*`, other `v3-*`
  (B = logo + name lockup for website/X banner). App icons in `src-tauri/icons/` (32, 128,
  256, 512 PNG + multi-size .ico 16–256) are rendered fresh at each size from logo.svg.
- Launch plan still to do, one per session: website, launch video (owner records clips),
  selling (free + Pro licence keys, code-signing cert), X launch thread.

## Notch motion
- **Anti-shake fix (2026-12-21).** Owner's video showed the whole notch content flipping ~1 px
  left/right every frame while the pill resized between tabs (WebView2 pixel snapping: the box's
  own width animated, so its left edge sat on half pixels). Now `#notch` is always window-wide and
  never moves; only `clip-path: inset(... round --r)` animates (`--w`/`--r` via `@property`,
  set in `sizeNotch`). Shadow + drag ring moved to a `drop-shadow` on `body` (a box-shadow would be
  clipped). Right-click menu clamps to the visible pill (`home.js`). Headless Chromium never showed
  the flicker even before, so **the owner must confirm on Windows** that tab switches are steady.
- The shell resizes over 320 ms without overshoot. The shared header stays centered at 460 px
  even on the wider Clip tab. Startup fades in and track changes no longer scale the whole pill.
- `SIZES` in main.js drives panel size, shell size and the native hover rectangle. Outgoing views
  keep their geometry during the fade, including the clock, charging chip and compact music.
- `python tests/motion.py` samples Chromium frames at 125% scaling during tab switches, rapid
  reversals and hover changes. Playwright also passed clip, home, playing and themes.
- Still to check on Windows with WebView2 and real pointer input, especially at fractional DPI.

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

## v0.6: Clip tab + Phone tab (`clip.rs`, `shot.rs`, `phone.rs` + `phone.html`)
- Tabs are now Media | Timer | Clip | Phone | PDF (tab padding/date width shrunk to fit).
- **Clip tab** = screenshots + clipboard history.
  - Full screen: GDI grab of all monitors → `Pictures\Screenshots\Screenshot <date>.png`,
    also copied to the clipboard. "Show" opens it in Explorer.
  - Snip area: opens Windows' own snipping overlay (`ms-screenclip:`), result → clipboard.
  - The notch hides itself from captures for a moment (SetWindowDisplayAffinity
    WDA_EXCLUDEFROMCAPTURE, needs Win10 2004+).
  - History: last 20 TEXT copies, memory only. Click to copy again, Clear forgets all.
    Uses GetClipboardSequenceNumber so we don't keep the clipboard open. Skips copies that
    password managers mark private. Setting "Clipboard history" (default on).
- **Phone tab** = send files/text from an Android (any phone) to the PC over Wi-Fi.
  - Opening the tab starts a server on `0.0.0.0:47822` and shows a QR code.
    URL has a random 32-hex secret, new each launch; anything else gets 404.
  - Phone page (`phone.html`): pick files (uploaded one by one, progress bars) or send text.
  - Files → `Downloads\Notchy\` (never overwrites, half uploads deleted). Text → PC clipboard.
  - Notch shows "📱 Got photo.jpg" pill; Phone tab shows the last item + Show.

## v0.6.1: dropping files on the notch asks what to do (`main.js` PDF tools)
- Bug: after a drop, letting go of the mouse could "click" the tool under the cursor, so a
  tool started by itself; and the notch could close while working, so you saw nothing.
- Now: drop → notch stays open (pinned clickable) and asks "What should I do with X?",
  showing only the tools that fit + Cancel. Clicks in the first 700 ms after a drop are
  ignored; buttons can't be clicked while dragging. While working: other tools fade, a bar
  slides, "Compressing invoice.pdf…". After finishing: stays open 5 s with the result.
  Unpicked drops are forgotten 30 s after the drop if the mouse is away.
- Verified here: browser test (fake drop, early click ignored, later click runs, stays open),
  screenshots `?demo=tools-staged` / `tools-working`. NOT verified: real drag from Explorer.

## v0.6.2: owner's bug reports from their PC
- **Drag & drop showed "not allowed"**: the window is click-through except over the pill, and
  Windows only offers a drop to a window that takes the mouse. Now, while the left mouse button
  is held, a 460×90 zone at top-center takes the mouse (`hover.rs` DROP_ZONE, `guard::left_button_down`
  = GetAsyncKeyState). File drags get Tauri's drag-enter → PDF tab "What should I do with X?".
- **Progress bar while the file picker was still open**: new `state.picking`; the bar
  ("working") shows only after files are chosen. Picker open = "Pick files for Compress…".
- **Notch covered browser tabs/close buttons**: new setting **Auto-hide** (default on). When
  nothing urgent, the notch is a small plain black 120×8 notch (no colored line, owner's wish);
  hover it to open. Alerts and approvals still show full. Mode `line` in main.js/styles.css.
- **Notch over full-screen YouTube**: Chrome/Edge/Brave stay "maximized" in video full screen
  and only drop the title bar; we skipped all maximized windows. Now maximized counts as
  full screen if it has no title bar (WS_CAPTION) and covers the monitor (`guard.rs`).
- Verified here: Windows `cargo check` clean; browser screenshots `?demo=line|tools-picking`.
  NOT verified (owner's PC): real drag from Explorer, YouTube full screen hides it, line hover feel.

## v0.6.3: icon tabs + nicer Phone tab (frontend only)
- Tabs are small icons (music, timer, clipboard, phone, document). The name shows in a little
  tip under the icon after 0.25 s hover (`data-tip` + `.tabs button::after` in styles.css).
- Phone tab is two cards: left = QR + "Scan to send" with a breathing dot; right = a tray.
  Empty tray says "Phone drop / Scan the code…". Each received file/text becomes a row
  (badge JPG/PDF/Aa, name, size); click a file row → Explorer. Keeps the last 20 (memory only).
  URL text and the old "✓ Got …" line are gone. Phone notch is now 460×196.
- Verified here: browser screenshots `?demo=phone`, `?demo=phone-empty`, tab tip hover, no JS errors.
  NOT verified: real look/hover on the owner's PC.

## v0.7: AI usage tab (`src-tauri/src/usage.rs`, `renderUsage` in `main.js`)
- New tab (gauge icon, between Phone and PDF): one card each for Claude Code, Codex, OpenCode.
  All offline: only reads the log files those tools already write. Refreshes when the tab
  shows and the data is >60 s old; countdowns redraw every 30 s.
- Claude Code (`~/.claude/projects/**/*.jsonl`, or `CLAUDE_CONFIG_DIR`): its real plan % is
  NOT on disk, so the bar is an ESTIMATE ("~62%"): current 5-hour block tokens vs your
  busiest block in the last 8 days. Shows time until the block resets + tokens in 7 days.
- Codex (`~/.codex/sessions/**/rollout-*.jsonl`, or `CODEX_HOME`): REAL limit % from the
  newest `token_count` line (5h + week bars, reset times). Orange at 75 %, red at 90 %.
- OpenCode (`~/.local/share/opencode/storage/message/**.json`): tokens + $ cost for 7 days,
  "No limits reported" (it doesn't store any). Tools not installed show "Not found on this PC".
- Animations: rows slide in, bars grow from 0 when the tab opens, light sweeps across
  bars, the dot breathes while that tool was active in the last 3 min.
- Verified here: `cargo test --release usage` (fake log files) passes; Windows `cargo check`
  clean; screenshot `?demo=usage`, no JS errors.
- NOT verified (owner's PC): real log files. Codex/OpenCode file formats change between
  versions (newer OpenCode may use a database instead of JSON files → would show 0 tokens).

## v0.7.1: AI usage tab buddies (`main.js` BUDDIES/buddySvg, `styles.css` .us-buddy/.us-empty)
- Tools that aren't installed are now hidden (no more grey "Not found on this PC" rows).
- Each installed tool has a small pixel buddy (fox = Claude Code, owl = Codex, frog = OpenCode);
  it bobs while that tool is active right now.
- If none are installed: one card with a floating ghost, "No AI coding tools found".
- Preview: `index.html?demo=usage` and `?demo=usage-empty`. Verified here in Chromium only.
- Fix: Claude's "~100%" on a first session was fake (the guess compares this 5h block with your
  busiest block, and with one session that's itself). Now the bar only shows once there are
  3+ finished blocks (`MIN_PAST` in usage.rs); before that: "69K tokens this 5h · 4h left /
  Learning your limit…". Test `usage_first_session_has_no_guess`. Preview `?demo=usage-new`.
- v0.7.2: Claude now always has 2 bars. 5h: % guess once 3 finished blocks exist, before that
  the bar = time passed in the 5h window ("69K · 4h 21m"). week: last 7 days vs busiest earlier
  7 days (Claude logs read 35 days back), needs 2 weeks of logs, before that "learning".
  `Meter.kind` = ""/"time"/"learning", `Meter.tokens`. Tests: `cargo test --release usage`.
- v0.7.3: ALL tools now get the same 2 bars (5h + week) via `guess_meters` in usage.rs.
  Codex's real limits (from its logs) replace the guess for the matching window.
  All logs read 35 days back (`HISTORY`).
- Buddies animate (fox sways, owl tilts, frog hops, all blink; bounce while live). Bars use
  softer per-tool colours, weaker sweep, no glow.
- Next idea: share the app with friends via GitHub Releases (repo is private, so Actions
  artifacts need a GitHub login with repo access).
- Owner confirmed on Windows: Claude Code row shows once a LOCAL Code session has run
  (cloud sessions leave no logs on the PC).

## v0.7.2: memory leak check
- Fixed: album art for EVERY track was kept forever in `state.art` (main.js), so memory grew
  with each song/video. Now only the current track's art is kept.
- media.rs no longer copies the (big) art string into the cache every second.
- shot.rs no longer makes an extra full-screen copy when saving a screenshot.
- Cleared all 8 clippy warnings (style only). Windows `cargo clippy`: 0 warnings/errors;
  `cargo test --release`: all pass; demo pages load with no JS errors.
- Checked and OK: GDI handles, clipboard, threads, timers/listeners, approvals map, unsafe code.
- Left for later (small): approval card can stay up to 590 s if Claude Code is killed;
  progress bar redraws 60x/s even when collapsed (CPU only); phone server handles one
  upload at a time with no timeout.

## v0.7.3: usage tab height fits the tools found
- `render()` in main.js sets `SIZES.usage` height = 64 + 46 per found tool (max 200) and the
  CSS var `--us-h`, so with only Claude Code there's no empty gap. Hit rect updates too
  (`lastRect`). Verified in Chromium demo (1 tool = 110px, none = 200px). Owner: check on PC.

## v0.8: Convert tab (was "PDF"): 13 offline tools, pick 4, "More" grid
- Tool list lives in ONE place: `src/tools.js` (id, label, icon, what files it takes).
  Used by the notch (`main.js`) and the settings page. Ids must match `run_tool` in `pdf.rs`.
- New tools in `pdf.rs` (pure Rust, next to the input, never overwrite):
  To JPG / To PNG / To WebP (WebP is lossless: the pure-Rust encoder can't do lossy),
  Resize 50% / 25% (`-half`, `-quarter`), Max 1280 px (`-1280px`), Shrink image (JPEG q70,
  `-small`, skipped if not smaller), PDF → Images (copies pictures stored in the PDF into
  `<name>-images/`; JPEGs byte for byte). Picture tools take many files at once.
- PDF → Images does NOT draw text pages: that needs a full PDF renderer (not in pure Rust).
  Scans work (each page is a picture). Idea: Windows' built-in `Windows.Data.Pdf` could
  render real pages (Windows-only, untestable from Linux).
- Notch: 4 chosen tools + "More" (same 164px row). "More" shows all 13 + "Less" as small
  tiles, 5 per row; notch grows to 84 + 52×rows px (240px), via `--tl-h` like the usage tab.
  Dropped files: only the tools that fit (many → small grid). "More" closes when the notch closes.
- Settings: "Convert tab → Tools shown in the notch": click chips, exactly 4 (others lock at
  4/4). `Settings.notch_tools` (default images, merge, compress, rotate). Fewer than 4 picked
  → notch fills with defaults. Settings window now 420×640 (page scrolls).
- Verified here: `cargo test --release` (9 pass, new `picture_tools` test + pdf-images in
  `all_tools`), clippy 0 warnings (Windows target + Linux), Chromium demos `?demo=tools`,
  `tools-more`, `tools-staged`, `tools-staged-images`, More/Less clicks, settings chips.
- NOT verified (owner's PC): real file pickers for picture tools, drag-drop of pictures,
  settings change updating the notch live, WebView2 look of the 5-column grid.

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

- v0.6: Windows `cargo check` clean; browser screenshots of Clip/Phone tabs + phone page ok.
  `cargo test phone` passes. Linux run with `NOTCHY_PHONE_START=1` (prints the phone URL):
  real phone page in Chromium uploaded 2×5 MB files byte-identical (second saved as "(2)"),
  text send ok, wrong secret → 404, `../../evil.exe` name stays inside Downloads\Notchy.
  NOT tested here: screenshots + clipboard watcher (Windows-only code paths).

## Not verified yet (needs the owner's Windows PC)
- v0.6: Windows Firewall prompt on first Phone tab open (must allow "Private networks");
  scanning the QR from the phone; upload of big videos; text arriving on the clipboard;
  full-screen screenshot correct on multi-monitor/DPI; notch absent from screenshots;
  Snip area overlay opens; clipboard history fills while copying in other apps.
- v0.5: the chime is audible in the real app (WebView2 sound).
- v0.3: Start with Windows survives a reboot; settings persist; toggles apply live.
- v0.2: full-screen hiding (games, F11 browser, YouTube full screen), no focus steal on click,
  absent from Alt+Tab, second launch does nothing, re-center after changing resolution.
- Real music reading/controls, hover + click-through feel, DPI/multi-monitor placement.
- Clicking Allow/Deny/Always in a real Claude Code session.

## Ideas for next
0. Convert tab follow-ups: real page rendering for PDF → Images (Windows.Data.Pdf), lossy
   WebP, custom resize width in Settings.
1. Alarm at a clock time (timer tab), remember timer across restarts.
2. File shelf (drop files on the notch, drag them back out).
3. Keyboard shortcuts for approvals (careful: the notch window isn't focused).
4. DONE in v0.7 (follow-ups: real Claude plan %, OpenCode database, alert at 90 %). Old notes: Owner will describe
   the look (subtle animations). Plan: read each tool's local files (all offline, no logins):
   - Claude Code: `%USERPROFILE%\.claude\projects\**\*.jsonl` has per-message token usage
     → tokens/cost per 5-hour block and per week. The real plan "% used" is only via an
     undocumented login-token endpoint (may break; check before relying on it).
   - Codex CLI: `%USERPROFILE%\.codex\sessions\YYYY\MM\DD\rollout-*.jsonl`; recent versions
     log token counts and rate-limit % + reset times (verify on a real file).
   - OpenCode: local storage under `%USERPROFILE%\.local\share\opencode` (tokens + cost per
     message). Plan limits only if its provider reports them. Live status via its plugins.
   - Live "agent working/done" already works for Claude via hooks; Codex has a `notify` setting.
5. Auto-update.
6. Volume/brightness display, battery + Bluetooth levels, themes.
7. More PDF tools: PDF → images (needs a renderer, e.g. pdfium), page numbers,
   extract/delete pages, password protect/unlock, reorder files before merging.
8. Clip/Phone follow-ups: PC → phone sending, images in clipboard history, screenshot
   hotkey, pin favourite clips, stop the phone server after a while.

## Known quirks
- Phone: PC and phone must be on the same network. With a VPN on, the QR may show the VPN
  address (we pick the address the PC would use for the internet). Guest Wi-Fi often blocks
  devices from seeing each other. Server stays on until Notchy quits once the tab is opened.
- Clipboard history is text only; pictures you copy aren't listed.
- PDF: password-protected PDFs are refused; merge drops bookmarks; a mixed drop
  (pictures + PDFs) keeps only the kind of the first file.
- Approvals wait up to 590 s, then fall back to the terminal prompt.
- Port 47821 is fixed; if something else uses it, approvals won't work (logged to stderr).
- Password-protected PDFs are refused with a message.
- Merge drops bookmarks (outlines) of the input PDFs.
- Mixed drop (pictures + PDFs): only the kind of the first file is kept.

## v0.7.4: Claude hooks set up automatically (`src-tauri/src/claude_hooks.rs`)
- Owner rule: users must NEVER edit Claude's settings.json by hand. At every start Notchy adds
  its 3 hooks (PermissionRequest/Notification/Stop → 127.0.0.1:47821) to
  `%USERPROFILE%\.claude\settings.json` (or `CLAUDE_CONFIG_DIR`). Only adds; skips a hook that
  already points at :47821; leaves broken JSON alone; backs up the original once to
  `settings.json.notchy-backup`; atomic write. Tests: `cargo test --release hooks` (3 pass).
- Claude reads hooks when a session starts → already-open Claude sessions need a restart.
- Note: Claude's multiple-choice QUESTIONS (A/B/"Something else") are not permission
  requests; they never reach the hook, so they can't show Allow/Deny.
- NOT verified: real Windows run (does the desktop app's Claude also pick up these hooks?).
- Next ideas from owner: (1) real live Claude quota % via Claude Code's status line (it gets
  5h/week % + reset times; forward to Notchy). (2) Notch feels "dead": more life/motion in UI.
  (3) Maybe: no uninstall yet (removing Notchy leaves the hooks; harmless, they just fail fast).

## v0.8.1: REAL Claude plan limits via Claude Code's status line (owner's next idea #1)
- Claude Code gives its status line command the real plan limits (`rate_limits.five_hour` /
  `seven_day`: `used_percentage`, `resets_at` unix secs; Pro/Max only, after the first reply).
- `claude_hooks.rs` now also adds `"statusLine": {"type":"command","command":
  "curl.exe -s -m 2 --data-binary \"@-\" http://127.0.0.1:47821/statusline"}` (curl on Linux),
  ONLY if the user has no status line of their own (theirs is never replaced).
- `approvals.rs` `/statusline`: stores the limits (`usage::set_live`, memory only), emits
  `claude-limits` (main.js re-reads the usage tab), replies with the text Claude shows under its
  prompt: "Opus · 5h 24% · week 41%". Notchy not running → empty status line.
- `usage.rs`: real numbers replace Claude's guessed 5h/week bars (`apply_live`, shared
  `put_real` with Codex). A window past its reset time is ignored (guess shown instead).
- Verified here: `cargo test --release` 14 pass (new `usage_claude_live_limits`,
  `hooks_keep_users_own_status_line`); clippy clean (Windows + Linux); Linux run: the exact
  curl command from settings.json returned "Opus · 5h 24% · week 41%".
- NOT verified (owner's PC): Windows runs the status line via Git Bash (or PowerShell without
  it); stdin forwarding under PowerShell is untested. Test: restart Notchy, start a NEW
  Claude Code session, send one message → status line shows %, AI usage tab shows real
  Claude bars (no "~").
- Limits: memory only (after a Notchy restart, guesses until Claude's next reply). If the user
  deletes our statusLine, it comes back at next start (same "only add" rule as hooks).
- Owner's PC result: Notchy wrote the statusLine into settings.json fine. BUT the owner has no
  terminal `claude` (uses Claude Code only inside the Claude desktop app), and the desktop app
  doesn't seem to run the status line → still guesses. Open choice for the owner: install terminal
  Claude Code, or read the real % from the unofficial OAuth usage endpoint (undocumented, goes
  online, reads the login token; breaks the tab's "nothing is sent" promise), or leave it.
- Owner checked: NO `%USERPROFILE%\.claude\.credentials.json` (desktop app only). Owner wants
  real % "whatever the way". Researched what a popular open-source usage app does for Claude:
  (a) `GET https://api.anthropic.com/api/oauth/usage` with `Authorization: Bearer <accessToken
  from .credentials.json claudeAiOauth>` + `anthropic-beta: oauth-2025-04-20` → `five_hour` /
  `seven_day` {utilization, resets_at}; (b) claude.ai browser cookies; (c) `claude /usage`.
  PLAN (next session): owner installs terminal Claude Code once + logs in (creates the
  credentials file), then Notchy does (a) every ~2 min when the usage tab is open, refreshes
  the token when expired (check how CLI does it; never write the file if unsure), falls back
  to status line / guesses. Change the tab's "nothing is sent anywhere" footer.
- VERIFIED on owner's PC (terminal Claude Code 2.1.346, Pro): status line shows
  "Opus 5.5 · 5h 26% · week 11%". So the curl command + /statusline work on Windows.
- Owner's PC: usage tab week bar became real (11%), but 5h stayed the "time" bar. Guess: the
  5h `resets_at` wasn't a whole number. Now `reset_time()` accepts decimals, ms, text dates,
  or none. The last `rate_limits` JSON is saved to `%TEMP%\notchy-limits.json` for checking.
  NOT yet re-tested on the PC.
- Pop-ups: desktop-app chat folders "scratch-2026-…" and the home folder now show as "Claude"
  (`project_name` in approvals.rs). Finished pop-up confirmed working on the PC. Allow/Deny card
  NOT yet seen: the desktop app's auto mode allowed the file creation without asking.
- Clip tab fix: a long clipboard list grew below the notch (cut off, no scrollbar). Grid row is
  now `minmax(0,1fr)` + `.clips{min-height:0}`, so the list scrolls; visible 6px scrollbar.
  Preview `?demo=clip-full` (12 items). Verified in Chromium (list 70px tall, scrolls).
- Owner confirmed on PC: the Allow/Deny approval card shows up and works.

## v0.9: real Claude % from your login (`src-tauri/src/claude_login.rs`) + subtle motion
- Usage tab now asks Anthropic directly: reads `accessToken` from `~/.claude/.credentials.json`
  (made when terminal Claude Code logs in), `GET https://api.anthropic.com/api/oauth/usage`
  (`anthropic-beta: oauth-2025-04-20`) via curl.exe, token sent through stdin (`-K -`), no
  console window. At most every 2 min (10 min after an error), only while the usage tab is open.
  Result goes through `usage::set_live` (same path as the status line). UNOFFICIAL endpoint.
- Never refreshes the token (refresh tokens are single-use: doing it without saving would log
  Claude Code out). Expired → footer "Claude login expired · open Claude Code once to renew it".
- Footer (`renderUsage`) shows the source: ok / expired / no login / failed (`Usage.login`).
- Motion/UI (CSS only, end of styles.css "v0.9 polish"): gentler spring, views slide+unblur in,
  sliding pill behind the active tab, auto-hide line grows under the mouse, button press,
  calmer approval colours, ✳ slowly turns while waiting, buttons rise in one by one, alert ✳
  twists in, paused album art shrinks a bit. All off with Windows "reduce motion" (animation effects off).
- Verified here: `cargo test --release` 16 pass (`login_*` tests), Windows clippy clean,
  Chromium demos (tabs pill in every tab, approval, usage), no JS errors.
- NOT verified (owner's PC): real call to Anthropic (blocked from this cloud). Test: open the AI
  usage tab → footer should say "Claude % live from your Claude login" and bars have no "~".
  If it says "failed": the endpoint may need other headers (check with curl by hand).
- Ideas next: token refresh that saves back to the file safely; idle "breathing"; themes.

## v0.9.1: to-do list in the Timer tab + screen Record button
- Timer tab (460×200): timer on the LEFT (214px grid: kinds / time + buttons / presets),
  to-do list on the RIGHT (owner wanted side by side, not stacked; 270px tall was also taller
  than the 260px window). To-do list: type + Enter to add, circle to tick
  (done ones sink, struck through), × to remove. Max 50. Saved in WebView localStorage
  (`notchy.tasks`, "Tasks" section in main.js), survives restarts.
- Typing: the notch window has WS_EX_NOACTIVATE (never takes the keyboard). Clicking the box
  calls `guard::set_typing(true)`: drops NOACTIVATE + focuses the window; blur/Esc gives it back.
  Notch stays open + clickable while typing (`state.typing`).
- Clip tab: third button **Record** → Windows' own Snipping Tool in video mode
  (`ms-screenclip://capture/video?enabledModes=RecordVideo&user-agent=Notchy`, `screenshot_snip`
  with `record: true`). Couldn't read Microsoft's docs from the cloud: URI from memory.
- Verified here: Chromium (add 4 tasks, tick one, reload keeps them, no JS errors; Clip tab
  shows Record), clippy clean (Windows + Linux).
- NOT verified (owner's PC): typing really reaches the box (focus), focus returns properly
  after clicking elsewhere, Record opens the recorder. If Record shows an error or the normal
  snip overlay: use the video switch in the overlay toolbar, and tell Claude what you saw.

## v0.9.2: Codex approvals + "Codex finished" pop-ups (`codex_hooks.rs`, `approvals.rs`)
- Codex CLI has hooks like Claude Code (events `PermissionRequest`, `Stop`; no Notification
  event), but only "command" hooks (no http type). At start, if `~/.codex` (or `CODEX_HOME`)
  exists, Notchy adds to `hooks.json` a curl command per event that forwards stdin to
  `127.0.0.1:47821/codex/permission` / `/codex/stop` (`commandWindows` uses `curl.exe`).
  Same "only add / backup / leave broken files alone" rules as Claude (shared `load_json`/`save_json`).
- Approval card now says who asks ("Codex · project", `ApprovalCard.agent`). Codex gets no
  "Always" (Codex treats `updatedPermissions` as deny). Deny/Allow reply format = Claude's.
  Codex file edits (`apply_patch`) show "Edit main.rs". Pop-up: "Codex · project · Finished".
- Notchy not running → curl fails → Codex counts the hook as failed and asks normally.
- Verified here: `cargo test --release` 18 pass; Windows clippy clean; Linux run with a fake
  `~/.codex`: hooks.json written, exact Stop command returns, permission request is held open.
- NOT verified (owner's PC): real Codex. Owner doesn't have Codex yet; free ChatGPT plan may
  or may not include Codex. To test: `npm i -g @openai/codex`, `codex` → sign in, then
  RESTART Notchy (it only adds hooks if `.codex` exists), start a new Codex session, approve
  Notchy's 2 hooks in Codex's "review hooks" screen (Codex requires this once), ask it to run a
  command. Risk: Codex on Windows runs the hook via PowerShell; stdin forwarding to curl.exe
  there is untested (same open question as Claude's status line under PowerShell).

## v0.9.3: fixes for the owner's report on the v0.9.2 installer (first install with v0.9–0.9.2)
- **Record opened the Documents folder**: Microsoft's docs (launch-snipping-tool.md) say
  `ms-screenclip://capture/video` needs a Store-packaged app + `redirect-uri`; explorer didn't
  understand it and opened Documents. Now Record presses **Win+Shift+R** (Snipping Tool's own
  record shortcut) with SendInput (`shot.rs` `press_win_shift_r`). Notch is kept out of
  captures for 30 min after Record (3 s after Snip).
- **Laggy animations**: v0.9 "motion polish" put `filter: blur(3px)` on every view (costly in
  the transparent WebView2 window) + a forever-spinning ✳ + box-shadow transition. Removed;
  notch size easing/timing back to the old 0.42 s springy feel. Hidden views (opacity 0) kept
  running infinite animations (phone dot, buddies) → now paused unless that view shows.
- **Usage tab slow to load**: `usage_read` waited for the online Claude % check (curl, up to
  10 s). Now it returns the log numbers at once; the check runs on a thread and emits
  `claude-limits` when done (tab re-reads). `claude_login::last()/due()`.
- Verified here: tests 18 pass, Windows clippy clean, Chromium: hidden animations paused,
  no JS errors. NOT verified (owner's PC): smoothness, Win+Shift+R starts recording (needs an
  up-to-date Windows 11 Snipping Tool), usage tab speed.

## v0.9.4: smooth open/close (owner's video: notch froze half-open, then jumped)
- Cause: the notch animated `width`/`height` in CSS = page layout every frame on the main
  thread; any busy moment (usage data arriving, events) froze it, then it jumped.
- Now (`resizeNotch` in main.js, `.bg` in index.html/styles.css): #notch gets its size at
  once (inline style), the black shape `.bg` animates `transform: scale` from old to new size
  (GPU compositor, runs even if JS is busy). Shrinking keeps the big layout until the end.
  Classes `growing` (content fades in 0.17 s later so it doesn't stick out) and `shrinking`
  (small content hidden until the shape is small). #notch no longer clips; each `.view` clips.
  CSS width/height per class are only the first-draw fallback; JS sizes win.
- Removed the "line grows on hover" effect (it was a width/height change).
- Verified here: Chromium video, open stays smooth even with a 150 ms main-thread block;
  all demos render, no JS errors. NOT verified: feel on the owner's PC (WebView2).

## v0.9.5: flicker on hover = Windows click-through toggle (owner: "still flickering")
- Owner's 2nd video showed NO notch at all: v0.9.3 hid the notch from screen captures for
  30 min after Record. Now Record doesn't hide it (Snip still hides it for 3 s).
- Real cause of freeze/flicker: every hover in/out called Tauri `set_ignore_cursor_events`.
  In tao 0.38 (windows/window_state.rs) that toggles WS_EX_LAYERED|WS_EX_TRANSPARENT, rewrites
  all styles and calls SetWindowPos(SWP_FRAMECHANGED) → Windows rebuilds the window's drawing
  surface exactly when the open/close animation starts.
- Now on Windows (`hover.rs`): never toggled. The window gets a region (SetWindowRgn) = the
  pill rect (+18 px margin for big panels, 0 for small pills); outside it, clicks go to the
  apps below. Region changes only when the pill's size changes; when shrinking the old size
  is kept 480 ms (animation). File drags: region grows to the drop zone while the left button
  is held. `set_pinned` not needed on Windows. Linux keeps the old toggle (tests only).
- `guard.rs`: re-apply our styles after every show/hide (Tauri rewrites them there).
- `.bg` shadow made small (0 4px 12px) so the region doesn't cut it.
- Verified here: Windows + Linux clippy clean, 18 tests pass, Linux app starts.
  NOT verified (owner's PC): smoothness, clicks pass through outside the pill, file drop.
  If clicks outside the notch are blocked or the notch is invisible → region bug in hover.rs.
- v0.9.5b: `set_hit_rect` sets the region at once on Windows (`update_region`, shared with the
  hover thread), and `resizeNotch` waits for that call (max 60 ms) before starting a GROW, so
  the growing pill is never clipped by the old region. Closing: old content fades in 0.12 s.
  Chromium test: open → close at 200 ms → reopen at 330 ms → close: size changes every frame,
  no snapping, no JS errors.

## v0.9.6: old smooth animation back (owner: "not smooth at all, earlier it was peak")
- Owner's video (v0.9.5b): on every tab switch the content blanked out ~200 ms; open/close
  popped instead of growing. Both from the v0.9.4 GPU-scale `.bg` trick (+ `growing`/`shrinking`
  delays, view slide-in). Scaling also stretched the round corners.
- Undone: `resizeNotch`, `.bg`, `growing`/`shrinking`, view slide-in. Back to the pre-v0.9 way:
  CSS transition on #notch width/height/radius (0.42s springy), views cross-fade (0.18s).
- KEPT: Windows window region from v0.9.5 (hover.rs, fixes the click-through flicker; shrink
  keeps the old region 480 ms, matching the 0.42s animation), blur removed, hidden-view
  animations paused, tab pill, to-do, approval colours.
- Verified here: Chromium demos render, no JS errors, size changes every frame with overshoot.
  NOT verified: feel on the owner's PC. If it's still not smooth, next suspect = the window
  region (try a build of 471ac56/13b97aa^ frontend vs now to compare).

## v0.9.7: fully back to the v0.8 notch behaviour (owner: v0.9.6 still opened badly + "few lines")
- Last build the owner liked = v0.8.x (8426ec3). Everything after it that touched motion or
  the window was an experiment that felt worse on the real PC. Now restored to 8426ec3:
  - `hover.rs` = exact 8426ec3 copy: click-through toggling again, NO window region
    (SetWindowRgn on the see-through WebView2 window = likely cause of the cut-off "lines"
    and the ugly opening).
  - styles.css: old #notch shadow (0 8px 24px), old tab highlight (no sliding pill), no
    approval button rise, no ✳ twist, no album-art scale. (Kept: approval colours, to-do,
    paused hidden animations, no blur.)
- guard.rs keeps re-applying our window styles after show/hide (harmless, needed by set_typing).
- RULE for later: don't touch the notch animation/hover code again without the owner asking,
  and then compare against a video of 8426ec3.
- Verified here: Windows cargo check clean, Chromium demos render, no JS errors.
  NOT verified: feel on the owner's PC.


## v0.9.8: why the animation "died" since v0.9 (owner's 6th video), DECIDED: keep as is
- Video: notch went line → fully open in ONE frame, no motion at all.
- Cause: styles.css `@media (prefers-reduced-motion: reduce)` (added v0.9, 2c79aa2) turns all
  transitions off when Windows "Animation effects" is OFF. The owner's PC had it off.
  v0.9.3–v0.9.7 changed animation code for nothing; the code was fine.
- Owner turned Animation effects ON (Settings > Accessibility > Visual effects) → works.
- OWNER'S DECISION (v0.9.8): keep following the Windows setting. REVERSED in v0.15: the owner now
  wants all motion always, whatever the Windows setting. All reduced-motion rules are removed.
- Possible next feature: Settings option "Animations: Follow Windows / Always on"
  (default Follow Windows). If the owner says "no animation" again: check that Windows setting first.

## v0.9.9: Convert tab micro-animations + premium label font (frontend only)
- Owner: "all features work". Asked for subtle hover animations ONLY on the Convert tab icons,
  and a smaller, premium, non-Inter/non-SF font ONLY for the tool labels.
- Icons in `src/tools.js` are now split into parts (`i-pic`, `i-doc`, `i-l`, `i-r`, `i-at`,
  `i-ring`, ...). CSS "Tool icon micro-animations" in `styles.css` moves them on hover:
  Images→PDF = picture shrinks away, a page rises and its text lines write in (PDF→Images =
  reverse); Merge = two pages slide into one; Split = page tears apart; Compress = chevrons
  press in, page squashes; Rotate = arrow spins a full turn, inner page turns 90°;
  To JPG/PNG/WebP, Resize, Max 1280, Shrink = small arrow nudges. A busy tool holds the
  "after" pose (and still pulses). Hidden "after" parts have `opacity="0"` so the Settings
  page (no hover CSS) still shows the plain icon.
- Labels: Geist Mono 500 (OFL, `src/fonts/` + licence), 9.5px uppercase tracked; 8.5px in the
  "More" grid. Only latin is bundled; "→" falls back to Segoe (looks fine).
- Verified here: Playwright screenshots of `?demo=tools` / `tools-more`, hover before/after,
  no console errors. No Rust changed.
- NOT verified: real feel on Windows (owner: hover each Convert tool; check Settings → tools
  list icons still look right).
- Known nit: Shrink image's little arrow sits on top of the picture (same colour), so it's
  barely visible; was already like that before.

## v0.9.10: "Allow" on computer-use requests did nothing (`approvals.rs` `needs_own_dialog`)
- Owner's bug: Claude desktop app asked "Claude wants to use File Explorer" (tool
  `mcp__computer-use__request_access`); notch showed Allow, but clicking it didn't help, the
  app's own picker still waited. Reason: that tool's real answer is *which apps + access level*,
  picked in the app's own dialog; a hook can only say "the tool may run".
- Now: `request_access` tools and `AskUserQuestion` get no Allow/Deny card. The hook answers
  "no decision" at once and the notch shows a pop-up "Wants File Explorer · answer in Claude".
- Verified here: `cargo test --release approvals` passes, Windows `cargo check` clean.
- NOT verified (owner's PC): the exact `tool_input` shape of request_access (app names guessed
  from `apps`; falls back to "Wants your computer"). Test: ask Claude to use an app.

## v0.9.11: approval buttons restyled (`styles.css` "Owner's pick")
- Owner picked from a 16-style gallery: "developer mono" look. Lowercase Geist Mono labels,
  6 px corners, white `allow`, outlined `terminal`/`always`, `deny` in a frosted pinkish-red.
  One card for Claude and Codex, so both get it. Old "calmer colours" override removed.
- Verified here: `?demo=approval` screenshot in Chromium, no JS errors. NOT verified: real PC look.

## v0.9.12: Google Antigravity approvals + "Antigravity finished" pop-ups (`antigravity_hooks.rs`)
- Research (Dec 2026, docs antigravity.google/docs/hooks + LiteNotch/antigravity-notifier source):
  Antigravity (desktop app 2.0, IDE and `agy` CLI) reads hooks from ONE global file,
  `%USERPROFILE%\.gemini\config\hooks.json`, only at START. Format: `{ "<name>": { event: [...] } }`.
  Events: SessionStart, PreInvocation, PreToolUse, PostToolUse, Stop. No permission/notification
  event, only "command" hooks, camelCase JSON on stdin, `{"decision": ...}` on stdout.
- Notchy adds a "notchy" entry (only if `.gemini\antigravity`, `antigravity-ide` or
  `antigravity-cli` exists): PreToolUse with matcher `run_command` (terminal commands only) + Stop.
- TRAP: PreToolUse is fail-closed (a failing hook BLOCKS the command). So the hook is NOT curl
  (would block everything when Notchy is closed). It runs Notchy's own exe:
  `notchy.exe --agy-hook pretool|stop` (main.rs → `antigravity_hooks::cli`, before any window).
  It forwards stdin to the running Notchy; if Notchy is closed it prints the safe answer itself
  (`allow` / `stop`) and always exits 0. Path with spaces → Windows short 8.3 path.
- Uninstall: NSIS hook `src-tauri/windows/hooks.nsh` runs `notchy.exe --agy-unhook` first, so a
  removed Notchy can't leave a hook that blocks Antigravity. (`tauri.conf.json` installerHooks.)
- Card: "Antigravity · project", Run: <command>. allow → `auto_approve` (runs, no prompt),
  deny → `deny`, "in app" button (was "terminal") / 590 s no click → `allow` (Antigravity's own
  prompt or auto-run setting). No "always". Stop with `fullyIdle` true → "Finished" pop-up.
- Also fixed: Codex/Antigravity cards said the agent twice ("Codex · Codex · api").
- Verified here: `cargo test --release` 22 pass; Windows clippy clean; Linux end-to-end with a
  fake `~/.gemini/antigravity`: hooks.json written, hook prints safe answers with Notchy closed,
  run_command is held while the card waits, other tools pass instantly, `--agy-unhook` removes it;
  `?demo=approval-agy` screenshot, no JS errors.
- NOT verified (owner's PC): real Antigravity. Test: install the new Notchy, start it once,
  check `%USERPROFILE%\.gemini\config\hooks.json` has "notchy", RESTART Antigravity, ask the
  agent to run a terminal command → card in the notch. Risks: (1) a forum post says the IDE/app
  may not run PreToolUse yet (CLI `agy` does), then only the CLI gets cards; (2) unknown whether
  Antigravity runs the hook via cmd or PowerShell on Windows (we avoid quotes for that reason);
  (3) if Antigravity also shows its own prompt after "allow", tell me.
- Next ideas: Antigravity in the AI usage tab (`agy usage --json` gives real quota groups,
  or the local language server's `RetrieveUserQuotaSummary`; tokens in
  `.gemini\antigravity*\brain\<id>\.system_generated\logs\transcript_full.jsonl`).

## v0.9.13: usage tab shows the real Claude % without fiddling (owner's bug report)
- Bug (owner's PC, screenshot): after starting the PC the usage tab said "From logs on this PC",
  5h "idle", week "learning" = guesses, the live % never came in.
- Cause: opening the tab starts the online check AND the log reading at once. If the check
  finished first, its `claude-limits` signal hit `loadUsage()` while it was busy and was
  dropped; then `usage.at` was set to now, so no re-read for 60 s / until the tab reopened.
- Fix: `loadUsage()` remembers a dropped request (`usage.again`) and reads once more.
  New `claude_login::at_startup` (thread from lib.rs setup): checks 5 s after Notchy starts,
  retries every 30 s for ~5 min if offline (Wi-Fi not up yet after sign-in), then emits
  `claude-limits`. Footer while the first check runs: "Checking your Claude login…".
- Verified here: Windows `cargo check` clean, `cargo test --release` 22 pass.
- NOT verified (owner's PC): restart PC → open usage tab → footer "Claude % live…", real bars.
  If the footer says "Log in to terminal Claude Code once…", the credentials file is missing.

## v0.10: "dynamic island" look + Home tab + right-click menu (owner's request, inspo screenshots)
- **Island look** (styles.css `#notch`, main.js `SIZES`/`TOP`): the notch is now a floating black
  capsule 8 px below the screen edge, round on all corners, no border. Resting = EMPTY capsule
  124×34 (no clock text, like a phone). Auto-hide ("line") now looks the same as idle. Open panels
  use radius 36. Hover area starts at the screen edge (hit rect y=0, h+8) so flicking up still opens.
- **Music live activity**: art left, 6-bar waveform right, coloured from the album art
  (`pickAccent` in main.js), each bar on its own rhythm; art "beats" softly; island bounces on a
  new song (`bump`, CSS `scale`). Paused = bars settle to dots.
- **Live activities** setting (default ON): with auto-hide on, playing music / running timer still
  show the pill. Off = old behaviour (only the resting island).
- **Home tab** (new first tab, default when hovering): `src/widgets.js` (list, shared with settings)
  + `src/home.js` (loaded after main.js). 3 slots per row; widgets: Music (wide), System (CPU/RAM/net),
  Battery, Notepad (localStorage `notchy.note`, typing like the to-do box), Tasks (Timer tab's list),
  Focus (25 min, uses the Timer tab's countdown), Calendar, Clock, Quote of the day. Coloured cards
  with a pixel grass strip. Live parts refresh 1×/s ONLY while Home is open.
- `src-tauri/src/system.rs`: `sys_stats` (sysinfo 0.40 for CPU/RAM/net, GetSystemPowerStatus for
  battery), `open_settings`, `quit_app`. Called every ~1.5 s only while Home shows a System/Battery widget.
- **Right-click the open notch** → menu inside the notch: Customise Home / Settings / Quit Notchy.
  Customise = picker over the Home row (click order = widget order, Reset, Done), saved to
  `Settings.home_widgets`. Settings window: "Home tab" widget chips + "Tabs" switches
  (`Settings.hidden_tabs`) + "Live activities".
- Previews: `?demo=home|home-edit|home-menu|home-all|home-more|home-empty|playing|counting`.
- Verified here: Windows `cargo check`/clippy (only an old approvals.rs doc warning), `cargo test
  --release` 23 pass (`pdf::picture_tools` failed once, passed on rerun: flaky), Chromium screenshots
  of all demos + settings page, no JS errors.
- NOT verified (owner's PC): real CPU/RAM/net/battery numbers, notepad typing focus, right-click
  menu (WebView2 menu must not appear), album-art colour on real art, bounce feel, island position.
- Ideas next (from the inspo): file shelf (drop files, drag out), weather, GitHub heatmap,
  markets, Bluetooth device batteries, Alt+Space search, dev servers list, calendar events.

## v0.11: REAL Claude + Codex limits for normal users (owner: "people use the Claude desktop app and Codex")
- Owner's screenshot (old build): Claude "login expired", Codex bars were guesses ("learning").
- Research (open-source usage meters' source + openai/codex source) → three live sources now:
  1. **Claude desktop app login** (`claude_desktop.rs`, Windows): `%APPDATA%\Claude\Network\Cookies`
     (or `Cookies`, or Store-app package folder) copied to %TEMP%, `sessionKey` cookie for claude.ai,
     decrypted with the AES key from `Local State` (`os_crypt.encrypted_key`, DPAPI) → AES-256-GCM.
     Then `GET claude.ai/api/organizations` (org with "chat" capability) → `/organizations/{uuid}/usage`.
     Key kept in memory only. If the app holds the file locked → footer "Claude app is busy…".
  2. **Terminal Claude Code login** (`claude_login.rs`): `api/oauth/usage?cedar_ember=1` (+ fallback
     without), and now RENEWS an expired token: POST `https://platform.claude.com/v1/oauth/token`
     (form: grant_type=refresh_token, refresh_token, client_id 9d1c250a-…) and writes the new
     accessToken/refreshToken/expiresAt back into `.credentials.json` (temp file + rename, rest kept).
  3. status line → log guesses (unchanged).
- **Codex** (`codex_login.rs`): `GET https://chatgpt.com/backend-api/wham/usage` with
  `tokens.access_token` + `ChatGPT-Account-Id: tokens.account_id` from `~/.codex/auth.json` →
  `rate_limit.primary_window/secondary_window {used_percent, reset_at, limit_window_seconds}`.
  These win over the rollout log numbers. Codex counts as installed if auth.json exists.
- Shared `claude_login::curl(config)` (stdin config, no console window) + `safe()` value check.
- Both checked every 2 min while the usage tab is open (10 min after errors) and once at startup.
- Verified here: Windows `cargo check`/clippy clean (old approvals.rs doc warning only),
  `cargo test --release` 26 pass (cookie decrypt, org pick, token renewal parse, Codex parse).
- NOT verified (owner's PC, network blocked here): all real calls. Test: open usage tab with the
  Claude desktop app logged in → footer "Live % from your Claude app login", bars without "~";
  Codex logged in → real 5h/week %. Risks: (a) the app may lock its cookie file while running
  (then it works after a Claude app restart while Notchy runs, or if Notchy starts first);
  (b) Cloudflare may block curl to claude.ai (would show "Couldn't reach Claude…");
  (c) token renewal racing with a running Claude Code could log the CLI out (rare).

## v0.11.1: owner's test of v0.11 (thick island, no gear, Claude still "expired")
- Island short + thin (owner picked): resting 120×24, playing 200×24, timer 170×24, alert 290×24.
- Header right side: battery % (laptops only, replaces the time there) + **gear button** → same
  menu as right-click (Customise Home / Settings / Quit). Battery polled once a minute while open.
- Claude desktop login: likely cause found: Electron apps usually DON'T encrypt cookies, so the
  `sessionKey` sits in the plain `value` column; v0.11 read only `encrypted_value`. Now reads both.
- Diagnostics: `%TEMP%\notchy-claude-debug.txt` (no secrets: paths, row counts, HTTP codes for
  claude.ai / oauth usage / renewal). Ask the owner for this file if Claude still shows no live %.
- Codex live % CONFIRMED working on the owner's PC (2% · 9h 23m / 2% · 6d 7h).

## v0.12: waveform in sync with the sound + synced lyrics
- `audio_level.rs` (Windows): default speakers' peak meter (IAudioMeterInformation::GetPeakValue,
  loudness only, nothing recorded) ~30×/s → `level` event, ONLY while the page asks
  (`set_level_watch`: music playing and pill/Media/Home showing). Device re-looked-up every 3 s.
  main.js `drawLevel`: fast-attack/slow-decay + per-bar wobble; class `live-level` turns the fake
  CSS wave off. No level events (preview) → CSS wave as before.
- `lyrics.rs`: `lyrics_get` → lrclib.net `/api/get` (title, artist, duration), fallback `/api/search`
  (prefers synced + length within 4 s). Title cleaned ("- Remastered", "(Official Video)").
  main.js "Lyrics": LRC parsed, line picked from play position (+250 ms), shown in the Media tab
  (grows 140→176) and the Home music widget, in the album-art colour; slides in on change.
  Setting `lyrics` (default on; sends title + artist to lrclib.net). Preview `?demo=lyrics`.
- Verified here: Windows clippy clean, tests pass, `?demo=lyrics` screenshot, no JS errors.
- NOT verified (owner's PC): real peak meter, lrclib reachable/timing feel. lrclib.net is blocked in
  the cloud sandbox, so the real lookup is untested.

## v0.11.2: Claude usage still "expired" on owner's PC — debug log showed the real cause
- Owner's %TEMP%\notchy-claude-debug.txt showed, every check:
  - "found app data: …\AppData\Roaming\Claude" ✓ (desktop app IS detected)
  - "Network\Cookies: can't copy (… being used by another process. os error 32)" → Miss::Locked
  - "terminal Claude Code login renewal: HTTP 429" (rate-limited; refresh token is single-use)
- Fix 1 (`claude_desktop.rs`): the Claude app holds its cookie DB with an EXCLUSIVE lock, so
  `std::fs::copy` fails. Now `shared_copy()` opens it with CreateFileW + FILE_SHARE_READ|WRITE|DELETE
  (how all Chromium cookie readers do it) and also copies the `-wal` sidecar (newest rows).
- Fix 2 (`claude_login.rs`): on Expired, back off to 10 min (AFTER_ERROR) instead of 2 min — each
  renewal spends the single-use refresh token (429, and could log the terminal CLI out). Once the
  desktop login works (fix 1), the terminal renewal path isn't needed for desktop-app users.
- Verified here: Windows cargo check/clippy clean, `cargo test --release` 27 pass.
- NOT verified (owner's PC, cloud can't reach claude.ai): that shared_copy reads the locked DB and
  the sessionKey cookie decrypts. NEXT debug log should show "claude.ai organizations: HTTP 200"
  then "claude.ai usage: HTTP 200", footer "Live % from your Claude app login". If it shows
  "sessionKey row: value N chars…" lines instead, the cookie layout differs — send that log.

## v0.11.3: "Connect Claude" button + hover fix + settings guard (owner's bugs)
- **Hover too eager** ("notch opens when I get close"): the small resting pill's hover zone
  included the 8px gap above it + 6px slop. Now small pills (line/idle/playing/counting) have
  NO top gap in the hit rect (`main.js` set_hit_rect: y=top, h=h for small), and `hover.rs`
  SLOP 6→2. Big open panels still include the top gap so a flick to the edge opens them.
- **Connect Claude** (new, `claude_connect.rs`): the usage-tab footer now shows a "Connect Claude"
  button whenever there's no live login (locked/expired/none/failed). It opens a claude.ai sign-in
  window; Rust reads the `sessionKey` cookie with Tauri's own `cookies_for_url` (no file copying,
  so the Claude-app-locked-file problem doesn't matter), saves it DPAPI-encrypted to
  `%APPDATA%\dev.notchy.app\claude_session.bin` (survives restart), then refreshes. This is the
  reliable fallback the owner OK'd. `claude_desktop::{set_session,load_saved,forget}` +
  `claude_login::force_soon`. Codex isn't connectable this way (it uses a bearer token in
  auth.json, not a cookie) — it already works when Codex is installed + logged in.
- **Settings window blank/white on the owner's PC**: COULD NOT reproduce here (loads clean in
  Chromium, all JS `node --check` passes, capabilities list "settings", CSP allows self scripts).
  Added a small guard (`if (tauri && tauri.event)` before listen). STILL UNDIAGNOSED — need from
  the owner: does the tray-icon "Settings…" also open blank, or only the notch gear? Any error if
  they right-click the blank window → Inspect? Everything in Settings is also reachable from the
  notch (right-click → Customise Home for widgets).
- Verified here: Windows cargo check/clippy clean, `cargo test --release` 27 pass, `?demo=usage-connect`
  shows the button. NOT verified (owner's PC): the sign-in window grabs the cookie, saved login
  survives restart, hover feels right, settings still blank or not.

## v0.11.4: white "Sign in to Claude" window froze + couldn't close; notch opens when passing by
- ROOT CAUSE of BOTH blank windows (Sign in to Claude AND Settings from the notch gear): the
  commands `claude_connect` and `open_settings` were normal (sync) Tauri commands that build a
  new window. On Windows that deadlocks (known Tauri/WebView2 issue): window stays white, can't
  be closed, taskbar icon stuck. Now both are `async fn`. RULE: any command that opens a window
  must be `async`. (Tray "Settings…" was never affected: it isn't a command.)
- Hover "opens when I go close": the 120×24 pill sits over the browser tab strip, so the mouse
  sweeps across it. `hover.rs` `counts_as_inside`: the small pill only counts as hovered when
  the mouse moves < 14 px per 30 ms tick (slowing down on it), then the normal 150 ms delay.
  Big open panels skip the check. Test `hover_intent`.
- Codex has NO connect button on purpose: it reads Codex's own login file (`~/.codex/auth.json`)
  and is already live (owner confirmed). Claude needs the button only because the Claude app
  locks its login file.
- Verified here: Windows cargo check/clippy clean, `cargo test --release` 28 pass, JS parses.
- NOT verified (owner's PC): sign-in window loads claude.ai and closes itself after login;
  gear → Settings opens normally; hover feel. Sign-in tip: Google login may be refused inside an
  app window (Google's rule); use email. If the email sends a LINK only (opens in Chrome, not in
  Notchy's window), report it: next step would be a "paste code"/other route.

## v0.11.5: "Google didn't open" in the Connect Claude window
- v0.11.4 fixed the freeze: owner's screenshot shows claude.ai loading. But "Continue with Google"
  said "Google didn't open": Tauri (wry) DENIES every pop-up unless `on_new_window` is set.
- `claude_connect.rs`: `.on_new_window` → `Allow` (WebView2's own pop-up, linked to the opener) for
  https google.com / apple.com / claude.ai / anthropic.com (+ subdomains) only. Test `connect_popups`.
- Verified here: Windows clippy clean, 29 tests pass. NOT verified (owner's PC): Google may still
  refuse sign-in inside an app ("browser may not be secure"); Apple or email should work.
- Owner asked: "can't it log in through my normal browser?" Possible via Claude's OAuth (the
  browser opens, you click Authorize, it comes back to Notchy, then `api/oauth/usage`, which
  claude_login.rs already uses). Caveat: there's no public OAuth app for third parties; it would
  reuse Claude Code's login app id, which Anthropic's terms may not allow for other products.
  Reading Chrome's cookies instead is blocked by Chrome's app-bound encryption. Not built yet.

## v0.11.6: Codex "live" tag + Connect Codex button (owner: "where is Codex connected?")
- Usage tab: Claude and Codex rows show a green LIVE tag when the % comes from the account
  (that % covers PC + cloud + web + phone; logs-only guesses miss cloud use).
- `codex_login.rs`: `status()` = "" / live / none (no auth.json) / expired (HTTP 401/403) /
  failed; sent as `Usage.codex_login`. none/expired → "Connect"/"Reconnect" button on the Codex
  row → `codex_connect` (async) runs Codex's OWN `codex login` in a console window (`where codex`
  first; not installed → button says "Not installed"). That opens the normal browser (ChatGPT
  sign-in); we watch auth.json and fetch the live % when it changes.
- Fixed the "Connect Claude" footer button being huge (invalid `font: … inherit` shorthand).
- Verified here: Windows clippy clean, 29 tests pass, Chromium `?demo=usage` / `usage-connect`
  screenshots, no JS errors. NOT verified (owner's PC): the real `codex login` window/browser.

## v0.11.7: "See your real limits" setup screen (owner: auto first, then ask to connect)
- Order: automatic first (Claude app login on the PC, Codex's auth.json). Only if that FAILS,
  the AI usage tab shows a setup screen: "See your real limits", one row per account found on
  the PC (Claude / Codex) with status ("Checking automatically…", "Couldn't read the Claude app
  login", "Not signed in yet", "Connected · live %") + Connect/Reconnect button, and
  "Use estimates for now" (localStorage `notchy.connectSkipped`). Disappears when all are live.
- Asked from the start: 6 s after launch the usage data is read once (no need to open the tab);
  orange dot on the AI usage tab icon while an account needs connecting; ONE-TIME pill
  "Connect Claude & Codex for live limits · AI usage tab" (`notchy.connectNudged`).
- main.js "Connecting accounts": `connState` (live/checking/connect/offline), `usageSetup`,
  one click handler for all `[data-connect]` buttons. Normal rows: Connect button on the 2nd line,
  LIVE tag on the name line. `claude-limits` re-reads while checks are unsettled.
- Previews: `?demo=usage-setup` (Claude+Codex), `usage-setup1` (Claude only), `usage-connect`.
- Verified here: Chromium screenshots + click test (Connect, skip), no JS errors.
  NOT verified (owner's PC): first-start pill + dot timing with real logins.

## v0.11.8: smoother "Connect Claude" sign-in (owner: window hid, needed 2 tries)
- Window opened BEHIND other apps (notch never takes focus, Windows blocks focus stealing):
  now starts always-on-top + focus, drops on-top after 1.5 s (`bring_to_front`).
- "Reconnect" grabbed the OLD dead sessionKey still in the window, closed it in 2 s, failed:
  `claude_desktop::was_rejected` remembers the key claude.ai refused; the watcher skips it and,
  if a new key is also refused, keeps the window open.
- No more 4-minute limit (window closed while fetching the email code). Polls every 1 s.
- Hint bar on claude.ai/login: type the email CODE here (the link signs in your browser instead).
- Success → `claude-connected` event → notch pill "Claude connected · live limits on".
- Verified here: Windows clippy clean (only the old approvals.rs doc warning).
  NOT verified (owner's PC): Reconnect flow end to end.
- Google sign-in may still be refused inside an app window (Google's rule), can't fix here.

## v0.11.9: Quote widget removed (owner's wish)
- Gone from widgets.js, home.js, styles.css. A saved "quote" in `home_widgets` is dropped by
  `fitWidgets` (unknown ids), so old settings are fine. Chromium `?demo=home-edit|home-more`: no errors.
- Owner asked next: "polished" lyrics. Lyrics exist since v0.12 (lrclib.net, 2 lines in Media tab +
  Home music widget). Ask the owner what they see on their PC before changing it.

## v0.11.10: lyrics never showed on the owner's PC → smarter lookup + debug log (`lyrics.rs`)
- Likely causes (lrclib is blocked in the cloud, so not confirmed): YouTube titles
  ("Artist - Song (Official Video)" from channel "ArtistVEVO"/"Artist - Topic"), extra bits
  ("[4K]", "| Movie", "ft. X"), or songs with no SYNCED lyrics (plain ones aren't shown).
- Now: `clean_title`/`clean_artist`, `guesses()` tries (title, artist) and the "Artist - Song"
  split (first when the left side matches the channel), each with exact `/api/get` then
  `/api/search`; last a free-text `/api/search?q=`. Stops at the first synced result.
- Log: `%TEMP%\notchy-lyrics-debug.txt` (song, duration, each request's HTTP code, outcome).
  NEXT: ask the owner for this file if lyrics still don't show. Watch for "(0 s)": then the
  player gives no timeline, and main.js `tickProgress` never calls `showLyric` (needs duration).
- Verified here: `cargo test --lib lyrics` passes (new cases), Windows clippy clean.
- After lyrics work: owner wants them "polished" (idea: full scrolling lyrics view).

## v0.11.11: smooth lyrics + album art fix (owner: lyrics WORK now on the PC, Brave + YouTube)
- Lyrics animation (`swapLine` in main.js, "Smooth lyric lines" in styles.css): old line floats
  up + fades, new line rises in (clipped box + soft edge mask), and a karaoke highlight sweeps
  across the line until the next line starts (`--d`, capped 12 s; paused with the music via
  `#notch.ly-paused`). Media tab + Home music widget. Reduced motion → plain text.
- Album art stuck on the old picture / browser logo after "next" from the notch: browsers send
  the new title first and the thumbnail seconds later. `media.rs` now re-reads the art every 1 s
  for 10 s after a song change, then every 10 s, and sends it when it changes.
- Verified here: Windows clippy clean, Chromium `?demo=lyrics` frames (slide + sweep), no JS errors.
  NOT verified (owner's PC): thumbnail now updates after next/prev; animation smoothness in WebView2.
- NEXT (owner asked, new session): Home "quick settings" (Wi-Fi, Bluetooth toggles, most-used
  windows/apps). Windows: WinRT `Windows.Devices.Radios` (Radio.SetStateAsync) for Wi-Fi/BT on/off.
## Home shortcuts and Windows playback controls
- Both music players use the same command. Windows can complete a GSMTC request with
  false. In that case or on a failed request, send the matching Windows media key once.
  On success, wake the media poller for fresh metadata. A delayed title never triggers
  another automatic skip. After 3 seconds with the same track, show a queue hint.
- Home is 460 × 244. The new footer leaves all three widget slots available.
  Wi-Fi and Bluetooth show Windows connection details and open their respective Settings
  pages. Home queries them independently on open and every 5 seconds while visible.
  Windows privacy controls can limit the names shown. No permission changes are requested.
- Recent apps shows up to four open executables. The existing 500 ms guard loop records
  foreground window handles in memory. The current desktop fills gaps at startup.
  Icons use Windows thumbnails with initials as a fallback. Windows may deny focus.
- Chromium checks in tests/home.py use mocked Tauri commands. Run with Python Playwright
  and Chromium. Windows cargo check --tests passed for x86_64-pc-windows-gnu on Linux.
  Also checked 14 demo states in Chromium including the AI setup and approval cards.
- Still needs Windows hardware testing. Try Next in both views with a queued playlist
  and at its end. Check connected, disconnected and disabled radios, switch to a
  minimized app and close an app while the row is visible.
- Built an unsigned Windows x64 test ZIP with WebView2Loader.dll. GNU ld hit its
  export limit on the extra cdylib, so the test build used a scratch copy with
  crate-type = ["rlib"], tauri/custom-protocol, opt-level 0, LTO off and 16 codegen
  units. App sources match the checkout. The normal Windows installer workflow is unchanged.

## Background artwork, radio switches and visual refresh
- Integrated main through f4c3aa1 including karaoke lyrics and the delayed art retries.
  Art reads now verify player and track. artwork.js checks images, filters transparent
  browser placeholders, caches six covers in memory and allows late Windows art to win.
  If Windows never publishes a thumbnail, the local record illustration is shown.
- Settings → Widgets → Find missing covers is opt-in. After 3.5 seconds without artwork,
  artwork.rs can look up title and artist via Apple music search and fetch a matching
  album cover. This cannot guarantee the video's exact thumbnail.
- Settings → Home shortcuts controls Wi-Fi, Bluetooth, recent apps and power switches.
  Clicking a label opens Windows Settings. A switch requests Windows radio permission
  from the UI thread and waits off-thread for confirmation. Access depends on device policy.
- New Notchy vector mark, tray and installer icons, Home and Media styling.
- Verified Windows cargo check --tests, Chromium tests/home.py with mocked Tauri, and
  desktop-sized previews. Test real background Brave playback, radio access and switching
  on Windows. Build Windows on GitHub Actions produces the notchy-windows artifact.

## Clip file shelf and hover shortcuts
- Continued from 9697e24 on codex/notchy-home-controls, the last successful test
  installer. App changes in 7fd3d44. Playback, lyrics, radio controls and theme unchanged.
- Default main row is Home, Music, Timer, Clip and Shortcuts. Hover the grid for
  240 ms or click it. Audio opens the Windows volume mixer, Camera launches the
  system camera, Calculator opens the system calculator and Capture holds full
  screen, snip and record. Settings → Main tabs moves optional items between the
  row and grid. Capture is always available in the grid. Older settings retain
  existing opt-outs and initially tuck Phone, AI usage, Convert and Capture away.
- Clip uses src/clip.js and clip.css. Search, scroll both rows with the wheel,
  click to copy, right-click or use ••• for pin, details, remove and categories.
  Private hides items from other filters only. It has no password or encryption.
  Clear unpinned includes Private. The two-click confirmation expires after 2.5 s.
- src-tauri/src/clip.rs keeps up to 40 entries in RAM including pins. No persistence.
  History skips private clipboard markers, text over 20k characters and images over
  48 MiB of RGBA. Total image budget 96 MiB. Only thumbnails go to the UI.
  Turning off history clears monitored copies including pins, leaving manual drops.
- Drag from Explorer onto the collapsed notch or Clip to park file paths. Drag a
  file card out to copy via Windows OLE (drag crate), or click it to copy via
  CF_HDROP. Originals must remain accessible. Removing entries never deletes files.
  Open Convert before dropping to use the old PDF and picture workflow.
- Checked cargo check --locked --tests --target x86_64-pc-windows-gnu and Chromium
  tests/home.py and tests/clip.py with mocked Tauri. Also checked Settings changes,
  both tab visibility extremes, private filtering, details and Convert PDF staging.
- Still needs a real Windows 11 check for Explorer drag in/out and cancellation,
  clipboard image and file round trips, camera, mixer, calculator and recording.
- Isolated Rust checks passed for duplicate parking, pin retention at capacity,
  thumbnail serialization and image eviction with five 4K copies.
- [Build Windows 50407485890](https://github.com/Hbsnippet/notchy/actions/runs/50407485890)
  succeeded for 7fd3d44. GitHub reports notchy-windows artifact 17275987392
  (3,373,537 bytes). Storage host returned HTTP 403 here, so the installer was
  not extracted or run. Follow-up changes are tests and handoff only.

## Little Companion and music animations
- Design 11 from the idle gallery is live in both resting modes (110 × 24).
  The mint SVG floats, blinks, glances around and occasionally sends up a heart.
  The time stays still. Pausing music returns to the companion when collapsed.
- During playback, the cover and 6 level bars frame a single lyric phrase.
  Synced tracks get 252 × 24. Without synced lyrics or a duration, the 200 × 24
  pill shows the track title. Blank cues and long gaps also show the title.
  src/now-playing.js measures text, splits long lines at word or grapheme
  boundaries and estimates phrase times within each synced line from playback
  position. No word timestamps. The existing Lyrics and Live activities
  settings apply. Media and Home keep their previous karaoke presentation.
- Both players share a playhead, accent-colored played section and two tapered
  SVG waves. Height uses the existing Windows output peak meter, with a motion
  fallback if no level events arrive. It is a stylized visualization of output
  loudness. No changes to audio capture, playback commands or Rust.
- Browser previews: ?demo=idle, pill-lyrics, playing, lyrics and home-lyrics.
  python tests/playing.py covers resting modes, lyric cues, seeking, fallback,
  disabling lyrics, both wave displays, pausing and unknown duration. Passed
  in Chromium along with tests/home.py and tests/clip.py using mocked events.
  Windows PC checks still needed for actual WebView2 motion, output meter and
  timing with live players.
- [Windows build 50415488702](https://github.com/Hbsnippet/notchy/actions/runs/50415488702)
  succeeded for 6a44bed on codex/notchy-home-controls. GitHub lists artifact
  notchy-windows (17278937925, 3,375,913 bytes). Follow-up is documentation only.
  Recorded a 20-second browser preview with sample lyrics and simulated levels
  in /workspace/Notchy-Motion.mp4 outside the app. Checked clock fit at 1×,
  1.25×, 1.5× and 2× plus multilingual text measurement in Chromium.

## Orbiting Little Companion
- Replaced the resting heart and bob with a little flight path in src/companion.js.
  The ghost blinks and glances, banks around a tilted ellipse, grows toward the
  front and recedes at the back. Two curved air trails and a dot fade at turns.
  Random speed, width and tilt per lap. Direction reverses every 1–3 laps.
- Only active in idle and line, using the existing frame callback at up to
  ~30 updates per second. Resting size remains 110 × 24. No music or Clip changes.
- Passed tests/playing.py, tests/home.py and tests/clip.py in Chromium. Checked
  sampled motion over 480 steps, including depth, trails and steady clock position.
  The older Notchy-Motion.mp4 preview shows the superseded heart animation.

## v0.13: themes (branch `claude/intelligent-brahmagupta-p2r3cr`, built on top of `codex/notchy-home-controls`)
- Owner: the visual refresh looked "AI-ish"/rainbow (mint Wi-Fi, blue Bluetooth, green/yellow/red
  stats, a different colour per widget). Wanted premium, ONE colour family per theme, only 4 themes.
- `src/theme.css` (loaded first by index.html AND settings.html): all colours are variables.
  Surfaces `--s1..--s4`, text `--t1/--t15/--t2/--t3`, accent family `--a1/--a2/--a3` (+ `--a-ink` for
  text on accent), `--warn`/`--danger` only for real warnings. Derived: `--a-soft`, `--a-line`,
  `--card`, `--edge`. `<html data-theme="...">` picks: **graphite** (default, silver), **ember**
  (cherry→coral→amber), **frost** (ice blue, winter, optional snowfall), **champagne** (gold/cream).
- styles.css + clip.css: every hard-coded colour replaced by those variables. Widgets/usage rows/
  launchers use a1/a2/a3 shades. Music colour `--tone` = album colour pulled 65% toward the theme accent.
  The Little Companion now wears the theme too (was always mint). Fallback record art is greyed.
- Premium touches: spotlight glow following the cursor on cards (`.w`, `.us-row`, `.ph-card`;
  main.js pointermove sets --mx/--my), glassy 1px top edge on cards, snowfall layer `.snow`
  (transform-only animation, shown only open + Frost + setting on).
- Settings: new `theme` (String, "graphite") and `snow` (bool, true) in settings.rs. Settings window
  has an Appearance section with 4 preview cards; the Settings window follows the theme too.
- Preview without Rust: `src/index.html?demo=expanded&theme=ember`, `src/settings.html?theme=frost`.
- Verified here: Chromium screenshots of every tab in all 4 themes + Settings, no JS errors, theme
  click saves + repaints. NOT verified: the real look on the owner's Windows PC.
- Merged to main after the owner said "merge it" (rule: merge only on their OK).

## v0.13: Settings layout + global keyboard shortcuts
- Settings window is now 780×540: sidebar (search box + pages General, Appearance, Media, Home,
  Tabs & tools, Shortcuts, About), page on the right with grouped cards, footer (version, Reset,
  "Saved" status). Layout follows the owner's reference screenshot, styled with our themes.
  Search shows matching rows from every page. Reset = defaults (DEFAULTS in settings.js, keep in
  step with Settings::default()), theme kept. Still saves instantly; no Apply/Save buttons.
- `hotkeys.rs` (tauri-plugin-global-shortcut): `Settings.shortcuts` action → keys. Defaults
  Ctrl+Alt+ N home, V clip, L usage (AI limits), T timer, M media, C convert, P play/pause,
  S snip. Re-registered on every settings save; combos another app owns are reported by
  `hotkey_status` ("In use by another app"). main.js `hotkey` event: tab actions open the notch
  on that tab for 8 s (pinned clickable); same combo again or mouse in-and-out closes it.
- Settings → Shortcuts: click a box, press keys (Ctrl/Alt/Win + letter, digit, F1–F12, Space);
  Backspace = off, Esc = cancel; a combo moves away from any other action that had it.
- Verified here: Windows cargo check --tests, Chromium test of the Settings page (record, move,
  clear, search, reset, all themes). NOT verified: real shortcuts on Windows (owner must test,
  especially Ctrl+Alt+letter on keyboards where Ctrl+Alt = AltGr).

## Next (owner's list from the Codex prompt, one feature per session)
1. Companion styles: 3–4 cute companions (same motion, different looks) + companion colours.
2. Fonts: a few font choices in Appearance.
3. Claude limit shown on the pill at rest (optional, customisable).
4. Performance: animation level (Full / Medium / Light).

## v0.13.1: calmer Ember + Settings (owner: the orange Settings looked "very ugly")
- Ember muted (terracotta #e0775c family, near-neutral surfaces, tint 4%); Champagne tint 5%.
- Settings chrome is neutral now: no coloured sidebar glow or gradient, plain cards, grey page
  icons, switches use a softened accent. Accent only for what is ON or selected.
- On the branch; NOT merged to main yet (waiting for the owner's OK).

## Design pack (2026-12-19): `design/` folder
- Owner's design pack added as `design/` (themes spec + Sorbet theme, 13 companions, preview.html,
  4 prompts). CLAUDE.md has a "Design source of truth" section. Work order, one per session:
  01 Spotify art fix → 02 remove shiny + Ember → 03 theme files + Sorbet → 04 companions.
- Note for 03: the pack says `src/themes/index.ts`/`tokens.ts`, but Notchy has no bundler/TS;
  use plain `.js` + one `<link>` per theme file instead (discuss with owner first).
- Note for 04: current companion orbits (src/companion.js); pack says no rotation/orbit.

### 01 Spotify art fix: DONE on branch, NOT merged (waiting for owner's "approve")
- Cause: on a song change the frontend showed the vinyl at once, then swapped (flash/jump), and
  Spotify can give the OLD picture with the new title for a moment while we re-checked only 1x/s.
- media.rs: art tries at 0/150/400/900/1800 ms after a song change, then 1x/s to ~11 s, then every
  10 s (`art_try_at`; the poll loop sleeps less while a quick try is due). `read_art` returns
  `ArtRead::Got/NotReady(reason)`, loops until the whole picture is read, sniffs PNG/JPEG/WebP bytes
  (`sniff_mime`), and checks the full song key. Song key now includes the album.
- Debug log: `%TEMP%\notchy-media-debug.txt`, one line per quick try: song key, try n, ms, bytes,
  type or "no art yet: reason", "(same as last song)" when Spotify re-sent the old picture. 64 KB cap.
- artwork.js: `artFor(m)` = own art, else the previous picture for up to 2 s (HOLD_MS), else vinyl.
  New art is decoded (validCover) before it's shown. Cover cache 6 → 12. `.mini-art` flex: none.
  No 30-entry Rust art cache (would cost MBs of memory).
- Verified here: Windows `cargo check --tests` clean; schedule + MIME unit tests (standalone rustc);
  Chromium test of hold → swap → vinyl after 2 s → cached replay; tests/playing.py + home.py pass.
  (Linux `cargo test` needs the GTK dev libs; tests/*.py need `chromium` on PATH.)
- NOT verified: real Spotify on Windows. Owner test: (1) skip tracks fast in Spotify, (2) play a
  podcast, (3) play a local file, (4) pause/resume, (5) switch Spotify → YouTube in the browser.
  If a picture is still wrong, send the matching lines from notchy-media-debug.txt.

### 02 Remove "shiny" + Ember: DONE
- Ember theme deleted (theme.css block, picker entry, THEMES list). Saved `ember` → `graphite`
  in settings.rs `load()` and in JS (`themeId()`). Graphite/Frost/Champagne unchanged.
- There was no layout literally called "shiny". Removed the closest thing: the cursor-following
  "spotlight" shine on cards (.w/.us-row/.ph-card ::after + the pointermove listener in main.js).
  The 1px top edge on cards stays (THEME_SPEC allows it, it isn't shine).

### 03 Theme files + Sorbet: DONE
- `src/theme.css` = shared defaults (--fg, --font-ui, --grain) + derived helpers + @font-face.
  `src/themes/{graphite,frost,champagne,sorbet}.css` = one file per theme, linked AFTER
  styles.css. `src/themes/index.js` = registry (THEME_LIST/THEME_IDS/themeId, premium flag);
  `src/themes/tokens.js` = required tokens. Plain .js, not .ts (no bundler in Notchy).
- Kept Notchy's existing token names (--s1.., --t1.., --a1..) as the contract instead of renaming
  every component to THEME_SPEC's names; Sorbet sets the spec's card tokens too.
- All hard-coded whites in styles.css/settings.css → `color-mix(var(--fg) N%)` (still pure white in
  the old themes). Only the phone QR code keeps #fff on purpose.
- Sorbet: dark shell; Home widgets, Media player card, to-do panel, usage rows, phone card, clip
  cards, Convert tiles and launchers are matte pastel cards by role with dark ink. Each card
  re-defines the text/surface/accent tokens, so content inside turns dark-on-pastel by itself.
  Grain = static PNG `src/themes/grain.png` (rendered from the pack's SVG noise), blended with
  background-blend-mode: no pseudo-element, no animation, no backdrop-filter. Timer + Focus
  digits use Doto. Inter + Doto bundled in src/fonts (variable, Latin, 48 KB + 5 KB, OFL).
  Settings shows a pastel preview card and a "Premium" tag (a label, nothing is locked).
- Champagne kept (the spec's final list doesn't mention it; the prompts only said remove Ember).
- Verified here: pixel diff of 27 screenshots before/after the split (graphite/frost/champagne,
  9 tabs): only the clock, live CPU numbers and the waveform differ. `tests/themes.py` passes.

### 04 Companions: DONE
- Old orbiting ghost removed (SVG in index.html, flight code, CSS). 13 new companions in
  `src/companions.js` (SVG text inlined so CSS can animate .c-body/.c-eyes and file:// previews
  work). `src/companion-motion.css` copied from the pack unchanged.
- Moods on `.companion-wrap`: is-working (timer/stopwatch/conversion running), is-done (hop on
  timer end, conversion success, "Claude finished"; 900 ms), is-sleepy (10 min without hover).
- Animations paused when the companion isn't shown (open notch, music, hidden window via
  visibilitychange) and in the picker except the picked/hovered tile. No JS animation loop now.
- Settings → Appearance → Companion: 13 tiles, picked = dark rounded tile, hover = bob, caption
  "All 13 included. Switch anytime." `Settings.companion` (default "pip"; unknown/old → Pip).
  Reset keeps theme and companion. Preview: `index.html?demo=idle&companion=octo`.
- Left alone: the pixel "buddies" in the AI usage tab (they stand for Claude/Codex/OpenCode).
- Verified here: Windows `cargo check --tests`; tests/themes.py, home.py, playing.py pass
  (playing.py now checks the new companion: breathes, no rotate keyframes, clock still).
- Pre-existing: tests/clip.py fails at a `Locator.check` timeout, same on the commit before
  today's work (not caused by this). Worth a look in a later session.
- NOT verified on Windows: real look of Sorbet + fonts in WebView2, companion motion smoothness,
  CPU at rest (should be lower than the old 30 fps JS orbit). Owner: check Task Manager at rest.

## Next
- Owner tests the installer: Spotify art (5 steps above), Sorbet in every tab, companion picker,
  moods (start a timer → bobbing; timer ends → hop; leave 10 min → sleepy eyes).
- Ideas left from before: fonts choice in Appearance, Claude limit on the pill, animation level.

## v0.14 polish pass (2026-12-20), branch `claude/kind-babbage-xfrw95`, NOT merged (wait for "approve")
- **Companion hidden while music plays**: bug, companion-motion.css (loaded after styles.css)
  set `.companion-wrap { display: inline-block }` everywhere, so it showed in the music pill.
  Now `#notch .companion-wrap { display: none }` except idle/line. Music pill = cover only.
- **More companion life** (styles.css, after the pause rule): slow 1-2 px wander, a tiny hop
  every ~13 s, double blink, short glance up. translate/scale only, NO rotation (tests check).
- **"Premium" tag removed** from Sorbet in Settings (settings.js/css, themes/index.js flag gone).
- **Waves** (now-playing.js `ribbon`): several crests ~26 px apart roll toward the playhead,
  2 layers with different spacing/speed, a bit taller (owner: "Samsung reference, a lil more").
- **Charging** (`system.rs start_power_watch`): thread checks GetSystemPowerStatus every 2 s and
  emits `power` only on change. Page: tiny bolt in the resting pill while charging (pill 110→122),
  plug-in pop-up mode `charge` (178×24, 4.5 s: battery fills, bolt pops, light drifts across,
  "Charging 64%"), bolt in the header battery, gradient + drifting light in the Home battery
  widget. All colours from --a1/--a2/--fg/--bg, so each theme tints it. Preview `?demo=charge`,
  `?demo=idle&charging=1`, `?demo=home-all&charging=1`. (No shadcn site access from the cloud;
  designed here in that spirit.)
- **Smooth open/close** (styles.css "Smooth open/close"): same springy width/height animation,
  but every big view now has its FINAL size from frame 1 (centred, the pill uncovers it), so
  content isn't re-laid-out every frame. `--hw` = header width, set by main.js on open only.
  `sys_stats` is now `async` (was on the main thread right as Home opens). Home waits 450 ms
  (end of the animation) before asking for stats/Wi-Fi/Bluetooth/apps. App start: pill eases in
  once (`html.intro`).
- Verified here: Windows clippy clean (old approvals.rs doc warning only); tests/playing.py,
  home.py, themes.py pass (tests updated for the new companion animation names + intro);
  clip.py still fails at the same place as before this work. Screenshots of every tab: same
  as before except the intended changes.
- NOT verified (owner's PC): open/close smoothness in WebView2, real plug/unplug pop-up
  (laptop only), companion motion feel, waves with real music.
- v0.14b **gliding long text in the pill** (owner, MERGED to main 2026-12-20 on "merge it all"): a lyric phrase or song title wider than the
  pill no longer ends in "…": it waits, glides left to the end at 28 px/s, waits, glides back,
  with a 16 px fade at both edges (now-playing.js `fitMarquee` + ResizeObserver, styles.css
  ".phrase .marquee"). Checked in Chromium with a long YouTube-style title; playing.py passes.
  Owner saw screenshots and approved; v0.14 + v0.14b merged to main (Build Windows run 50662620433).

## v0.15 smooth open/close, Settings in front, beat-synced waves (2026-12-20), branch only
Owner: "opening/closing is laggy", "Settings gets stuck in the taskbar", "notch should close when
I click Settings", "all motion even if Windows animations are off", "waves synced with the music".
- **Reasons found for the lag** and fixes:
  1. Every hover in/out called Tauri `set_ignore_cursor_events`, which rewrites all window styles
     + `SetWindowPos(SWP_FRAMECHANGED)` (tao 0.38 window_state.rs), right as the open starts.
     Now `guard::set_clickable` flips only WS_EX_LAYERED|WS_EX_TRANSPARENT with SetWindowLongPtr
     (same bit states as before, no frame change). Tauri is told once at start that the resting
     state is click-through; guard re-checks the bits every 0.5 s (Tauri rewrites them on show/hide).
  2. The whole growing pill (all widgets, text, art) was re-painted every frame. Now every big
     view is its own GPU layer (`will-change: opacity`) at its final size, so it's drawn once and
     only clipped/revealed. Shadow blur smaller (it's re-drawn each frame). `#notch` has contain.
  3. Open waits at least 90 ms after the mouse arrives (the style flip happens then).
  Same springy CSS width/height animation as v0.8 (owner's favourite): unchanged.
- **Reduced motion**: every `prefers-reduced-motion` rule removed (styles.css, companion-motion.css).
- **Settings**: menu → Settings closes the notch (`dismissNotch`, stays closed until the mouse
  leaves and returns). Settings window: always-on-top 1.5 s + AttachThreadInput/SetForegroundWindow
  (`guard::bring_to_front`, also used by Connect Claude). Fixes "opens in the taskbar only".
- **Waves**: progress waves roll faster and grow with loudness, and each beat (loudness jumps above
  its average) sends a ripple from the playhead backwards (now-playing.js `ripples`, `WAVE_H` 13).
  Pill bars: loudness enters the left bar and travels right (45 ms per bar), = a propagating meter.
  Preview has a fake 128 bpm pulse.
- Verified here: Windows clippy clean, tests playing/home/themes pass, Chromium: open animation
  still springs (200→465→460 px), waves/ripples screenshots.
- NOT verified (owner's PC, needed!): smoothness; that clicks still pass through the empty area
  next to the notch and work on it (new click-through code); Settings comes to the front.
  If clicks break: revert `guard::set_clickable` to `window.set_ignore_cursor_events(!on)`.
- v0.15.1 (owner: "navbar jitters when switching Clip ↔ AI usage"): the header jumped to the new
  tab's width at once (date + battery/gear leapt 35 px while the pill slid). Now `.header` is
  `width: 100%; min-width: 460px`, centred with translate: its ends glide with the pill, the tab
  icons never move. `--hw` removed. Measured per frame in Chromium: date/gear move smoothly,
  icons fixed. NOT verified on the owner's PC.

## v0.16 cleanup + bug fixes (2026-12-21), MERGED to main on owner's "final merge"
- Owner asked to "delete half the code, keep everything working". Honest result: 12,521 → 12,282
  lines (832 removed, 594 added incl. fixes). Almost all code is real features; what was cut is
  duplicates (shared DEFAULT_SETTINGS in widgets.js, startTyping/stopTyping, clockOf, meterHtml,
  system::debug_log, system::quiet_command, shared hook helpers), dead CSS rules/keyframes/vars,
  merged "vX polish" override sections, and long history comments.
- Bugs fixed: waveform thread panic if Notchy starts <60 s after boot (audio_level.rs); phone server
  froze on one stalled upload (now a thread per request); phone QR kept the first IP; local hook
  server now refuses requests with an `Origin` header (web pages could fake approval cards);
  level meter stops while the notch is hidden; settings.json saved atomically; Rust tests compile
  again (async sys_stats); "Claude connected" alert never showed (e.payload); progress frame loop
  ran 60 fps forever when idle (now stops); lyrics retried after 30 s / 60 s on an empty answer;
  Capture tab pulse was always paused; tests/clip.py fixed (opened the wrong Settings page).
- Verified here: Windows clippy clean, `cargo test --release` 34 pass, node --check all JS,
  tests playing/home/themes/clip pass, visual safety net = 81 screens identical (frozen motion;
  home-menu is random), open animation still springs.
- NOT verified (owner's PC): approvals still arrive (Origin check), full screen stops the meter,
  phone QR after Wi-Fi change, real lyrics retry.
- Then fixed (owner: "fix that too"): (1) hotkeys.rs `types_letter`: a Ctrl+Alt+key combo that
  types a letter with AltGr on the current layout is skipped (status "letter"), shortcuts of
  hidden tabs aren't registered, `hotkey_status` = map action→reason. (2) approvals.rs: cards
  remember "Agent:session_id"; a new request or /stop from the same session closes older cards
  (`drop_session`, test `approvals_drop_stale_session`). Antigravity has no session id. Codex
  stop's session_id assumed. (3) styles.css: 12 buttons got their intended font weight/size back.
  Owner to test: AltGr letters on a PL/DE layout; Esc in Claude Code closes the card.
- NEXT FEATURE (owner asked): notch pop-up for CLOUD Claude sessions. Cloud sessions run no local
  hooks; the Claude desktop app only shows a Windows toast. Idea: read Windows notifications
  (WinRT UserNotificationListener, user grants access once) and pop "Claude · Finished · <text>"
  when the Claude app posts one. Unknown: whether an unpackaged (NSIS) app may use the listener.
  Research (2026-12-20): Microsoft says Windows notification APIs need "package identity"; Notchy's
  NSIS install has none, so the listener will almost surely refuse (APPMODEL_ERROR_NO_PACKAGE).
  Ways round it, owner must pick before coding:
  A) "Sparse package" (identity package next to the NSIS install): official, but must be signed
     with a certificate Windows trusts → needs a code-signing cert + installer changes. Big.
  B) Read Windows' own notification list file (%LOCALAPPDATA%\Microsoft\Windows\Notifications\
     wpndatabase.db, SQLite) every ~2 s, pick rows from the Claude app, pop the text. Works with
     no identity, but the format is undocumented (could change in a Windows update) + adds SQLite.
  C) Skip it. Nothing coded yet.
  DECIDED (owner, 2026-12-20): SKIP for now; revisit at the official launch (signed release →
  option A becomes easy). Nothing coded.
