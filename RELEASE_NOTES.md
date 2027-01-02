# Pipnotch v0.1.16

## Fixed
- AI usage tab: a connected account shows its limits at once. Before, Claude's numbers stayed hidden until Codex was connected too.
- No Codex on this PC? Then the tab no longer asks you to connect or download it.
- Microsoft Store version: "Get Codex" opens OpenAI's page. It no longer shows a download size first.

---

# Pipnotch v0.1.15

## Changed
- The Microsoft Store version no longer asks Windows for a special permission (it was only there for the "Claude chat app" switch).
- If the "Claude chat app" switch in Settings → Agents can't be turned on, the row now says why.

---

# Pipnotch v0.1.14

## Fixed
- The Allow/Deny card stays put when you move the mouse onto it, and the notch closes after your answer.

---

# Pipnotch v0.1.13

## Notchy is now Pipnotch
New name, same app. Installing this version removes the old Notchy by itself and keeps your settings.

## New
- Pipnotch asks before it connects to your AI tools: "Connect your AI agents?" with Connect or Not now.
- Settings → Agents → Live plan limits: turn the use of your saved sign-ins on or off.
- Settings → Appearance → Companion animation: on or off.
- Convert page shows more tools at once.

## Fixed
- The notch closes when you move the mouse away after adding a task.
- Play/pause reacts at once; pop-ups are shorter; the Convert page no longer closes under the mouse.
- Uses much less CPU while closed.

---

# Notchy v0.1.7

## New
- The finish pill shows who finished: an orange mark for "Claude finished", a blue mark for "Codex finished"
  (and "needs you" alerts the same way). What it finished is added only when it fits on one line.
- Two agents finishing together no longer mix on the pill: their alerts show one after the other.

---

# Notchy v0.1.6

## Changed
- Codex now asks its questions in its own chat, like Claude. Its card in the notch shows live status,
  steps, Allow/Deny and "Done" with its last message (read-only, no reply box).
- Claude is unchanged: questions, reply box and Allow/Deny all work from the notch.
- After updating, quit and reopen the Codex app once.

---

# Notchy v0.1.5

## Fixed
- Notchy no longer asks Allow/Deny for its own status tool; real commands and file edits still ask.
- No more "app-generated request" cards from the Codex app's background work.
- Pressing Stop in Codex marks its card "Stopped" (new Stop hook: Settings → Agents → Codex →
  Approve in Codex once more).
- Claude and Codex sessions running at the same time stay on separate cards.

---

# Notchy v0.1.4

## Changed
- **No big download to sign in.** Without Claude Code on your PC, AI usage → Connect → **Sign in**
  opens a small window where you sign in with your email code. With Claude Code installed, you keep
  the browser + Google sign-in.
- Token numbers already work from this PC's logs; signing in only adds the live limits.
- Sign-in never fails silently: closing the window or any error shows a message and "Try again".

---

# Notchy v0.1.3

## Fixed
- **Connect = browser sign-in on every PC** (Windows 10 too). If Claude's official sign-in tool isn't
  on your PC, AI usage → Connect offers "Download" (Anthropic's own tool, checked against its official
  checksum, ~322 MB, once). Then your browser opens to sign in, like it already did on Windows 11.
  Codex works the same way.
- No more endless "waiting for the Claude app": every attempt ends in "Connected ✓" or a clear message
  with "Try again".

---

# Notchy v0.1.2

## New
- **Codex with no terminal (Basic):** Notchy sets Codex up by itself. Codex shows its live status,
  steps and a final "Done" answer in the Agents tab, the desktop app included. Settings → Agents →
  Codex shows "Basic ✓". For Allow/Deny too (Full), click "Approve in Codex" once.
- **Connect works for Claude/Codex app users:** no more silent fail when you only have the Claude or
  Codex desktop app. Notchy finds Claude Code wherever it's installed, opens the browser sign-in in a
  visible window, or asks you to open the app and sign in, then connects by itself. Every attempt ends
  with "Connected" or a clear message with a "Try again" button.
- Usage numbers show without any login if you've used Claude's Code tab; login is only for live limits.

---

# Notchy v0.1.1

## New
- **Codex in one click:** Settings → Agents → Codex → **Approve in Codex**. Notchy gets OpenAI's
  official Codex tool (only after you click; checked against GitHub's checksum) and opens its
  "review hooks" screen. Choose **Trust all and continue**, and Codex shows live in the notch with
  Allow/Deny. No terminal, no npm.
- Tip: turn **off "Approve for me"** in the Codex app to get Allow/Deny in the notch.

---

# Notchy v0.1.0

A notch for Windows 11 that sits at the top of your screen.

## What's inside
- **Home, Music, Timer, Clip, AI usage, Agents** tabs (more behind the grid: Phone, Capture, Convert).
- **Music**: now playing for any app, drag the bar to seek.
- **Agents**: watch Claude Code and Codex work live, Allow/Deny from the notch, answer Claude's
  questions, reply after it finishes. Works for sessions running on your own PC.
- **AI usage**: see your Claude / Codex limits; sign in with your browser.
- **Convert**: PDF and picture tools, all offline.
- Three themes: Sorbet (default), Frost, Champagne.

## Install
Download the `Notchy_x.y.z_x64-setup.exe` below and run it. Windows may show a SmartScreen
warning because the app isn't signed yet: click "More info" → "Run anyway".

**Codex users:** run `codex` once in a terminal and approve Notchy's hooks, and turn
"Approve for me" off to get Allow/Deny in the notch.
