# Restricted capability: justification (paste into Partner Center → Submission options)

The box takes about 500 characters (longer text is cut off without a warning), so use this short version.
The certification notes don't go here: they have their own page, the "Additional Testing Information" link.

## runFullTrust
```
Pipnotch is a desktop (Win32) app built with Tauri and WebView2. It needs full trust to draw an always-on-top notch window, read the system media session and battery/CPU status, take screenshots, use the clipboard, register global keyboard shortcuts, and run a small local server on 127.0.0.1. AI coding tools the user installed call that server to show their status and ask the user to approve commands.
```

# The long version (if Microsoft asks for more detail)

## runFullTrust
Pipnotch is a desktop (Win32) app built with Tauri/WebView2. It needs full trust to: draw an
always-on-top notch window, read the system's media session and battery/CPU stats, take
screenshots, use the clipboard, register global keyboard shortcuts, and run a small local
server on 127.0.0.1 that local AI coding tools (installed by the user) call to show their
status and ask the user to approve commands.

Pipnotch asks before it connects to any other app: on the first start it shows "Connect your AI
agents?" with Connect / Not now, and changes nothing before the user clicks Connect. After that it
adds its own entries to the settings files those tools keep in the user's profile folder
(.claude, .codex, .gemini; these are not virtualized). It writes no system-wide locations.

## unvirtualizedResources: gone
Refused by Microsoft on 2026-12-28 (policy 10.6.3) and removed in 0.1.15. Pipnotch now only edits the Claude chat app's
config file when it already exists, which Windows allows without this capability (src-tauri/src/msix.rs, point 5).
