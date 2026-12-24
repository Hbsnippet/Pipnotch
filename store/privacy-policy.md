# Pipnotch privacy policy

_Last updated: 2026-12-24_

Pipnotch is a free Windows app made by Hbsnippet. This policy explains what Pipnotch does with
your data. Short version: **Pipnotch has no account, no ads, no analytics and no telemetry.
Nothing is sent to us.** A few
features (lyrics, album art, AI limits) ask other online services; they are listed below.

## What stays on your PC
- **Settings** are saved in a file on your PC.
- **Clipboard history** is kept in memory only and is gone when Pipnotch closes.
- **Files you convert** (PDF and picture tools) are processed on your PC, offline. Results are
  saved next to the original file.
- **Screenshots** are saved to your Pictures\Screenshots folder.
- **AI usage**: Pipnotch reads the log files that AI coding tools (for example Claude Code,
  Codex and OpenCode) already keep on your PC, to show how much you have used. It only reads
  them; nothing from them is sent anywhere.
- **AI agents**: on the first start, if you have such a tool on this PC, Pipnotch asks "Connect
  your AI agents?". Only if you click Connect (or turn an agent on in Settings), Pipnotch adds small entries to those tools' settings
  files on your PC so they can tell Pipnotch what they are doing and ask you for approval. This
  changes files that belong to those tools (for example Claude Code, the Claude desktop app,
  Codex and Antigravity). It talks to Pipnotch over `127.0.0.1` (your own PC only). You can remove the entries any time in
  Pipnotch → Settings → Agents.

## Local network (Phone tab)
When you open the Phone tab, Pipnotch runs a small server on your home network (port 47822)
so your phone can send files or text to this PC. The address includes a random secret shown
only in the QR code. Files go to Downloads\Pipnotch, text goes to your clipboard. Nothing passes
through the internet or any cloud service.

## When Pipnotch goes online
Pipnotch only connects to the internet for these features, and only sends what is needed:
- **Song lyrics** (can be turned off in Settings): the song title and artist are sent to
  lrclib.net to find lyrics.
- **Album art search** (off unless you turn it on in Settings): the song title and artist are
  sent to Apple's public music search (itunes.apple.com) to find the cover picture.
- **AI plan limits** (only after you click Connect, or turn on "Live plan limits" in Settings →
  Agents, where you can also turn it off again): Pipnotch uses
  the sign-in that those tools already saved on your PC (including, when needed, the Claude
  desktop app's saved claude.ai sign-in cookie, which Pipnotch only reads) to ask *their own* servers
  (Anthropic / OpenAI) for your usage numbers. The sign-in is sent only to those services and
  is never sent to us or anyone else.
- **Sign-in buttons** open the tool's own sign-in page in your browser or a small sign-in
  window.
These services have their own privacy policies.

## Children
Pipnotch does not collect personal information from anyone, including children.

## Changes
If this policy changes, the new version will be posted at this same address.

## Contact
Questions: use the support contact on Pipnotch's Microsoft Store page.
