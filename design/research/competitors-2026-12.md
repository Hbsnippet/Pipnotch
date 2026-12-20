# Competitor look (2026-12-20): two notch apps from the owner's screen recordings

Source: the owner's two screen recordings of the sites (a Mac notch app with an owl logo and a
cat mascot, and a Windows "dynamic island" app with pixel birds). Names left out on purpose.

## The big gap: live coding agents in the notch
Both sell this as THE headline feature. Notchy only does approvals + "finished" alerts today.

Mac app ("Claude Code / Codex. Live in the notch"), 4 promises:
1. See each step as it works (card shows agent, project folder, the prompt, current step
   e.g. "Read BatteryWidgetView.swift").
2. Allow or deny from the notch (we have this).
3. Reply without switching apps (type an answer in the notch, it goes to the agent).
4. Lines changed, tokens used (per session summary).

Windows app ("Agents work. You watch."): an Agents page with 3 steps
"Copy the prompt → Paste it into your agent → Watch it work here", status
"Running on 127.0.0.1:<port>". Connects over MCP (the agent calls the app's tools to post
status). Works with any agent that speaks MCP, not just ones with hooks.

### How Notchy could do it (Windows-possible)
- Claude Code: add http hooks `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `SessionStart`,
  `SessionEnd` (non-blocking, return at once) → a per-session list: agent, folder, prompt,
  current step, elapsed time, state working / waiting for you / done.
- Lines changed: count from PostToolUse Edit/Write payloads. Tokens: the transcript path in the
  hook payload (usage.rs already reads those logs).
- Codex / Antigravity: same idea through their existing hook routes.
- Reply from notch: the Stop hook can answer `{"decision":"block","reason":"<your text>"}`,
  which makes Claude keep going with that text. Only works while the Stop hook is held open, so
  "Reply" = hold Stop for a short window (e.g. 60 s) when the user opens the card. Needs testing.
- Optional later: a tiny MCP server (same port) for agents without hooks.

## Other features worth noting
Mac app: tasks with voice ("just say it, it sorts itself"), focus timer (big 25:00 card),
notepad, week calendar with drag tasks, "join meeting" button, screenshot tray ("every
screenshot one click away"), bookmarks (Option+B), "look back" insights chart, keep awake,
a notch on external monitors, "let Claude plan it" (agent adds tasks), keyboard shortcut to open.
Phone side uses Apple Reminders/iCloud: NOT possible on Windows the same way. Notchy already has
phone → PC over LAN (phone.rs). PC → phone task sync would need an account/cloud: skip.

Windows app: drag-and-drop widget layout (Customise Home), live synced lyrics under the
player, clipboard with filters (Pinned, Links, Text, Code, Colors, Images, Files, Work) and a
preview pane, file shelf (drop a file on the island, drag it out later), per-app volume,
camera mirror, notification history, translation, 4 performance levels, 17 languages.

## Look and motion
- Mac app: light, Apple-like site, big two-tone headlines ("Black line. Grey line."), soft
  gradient wallpapers, a black cat mascot whose eyes follow/react. Pastel task cards
  (green / lilac / yellow / blue). Logo: round red-pink owl face.
- Windows app: dark site, condensed serif headings, pixel-art sky, pixel birds (penguin,
  flamingo, eagle) as buddies that sit on the island, a mini "buddy hop" game in the footer,
  circling orbit hero ("Put an island on your screen"). $10 once, 2 PCs.
- Both: one demo video per feature in a 2-column card grid, testimonials, pay once.

## Suggested order (one per session)
1. Agents live view (the gap above).
2. Timer tab polish inspired by the Mac app's focus card (big digits, scale).
3. Clipboard filters + file shelf.
4. Lyrics (needs a lyrics source; check licensing first).
