# Restricted capabilities: justification (paste into Partner Center → Submission options)

## runFullTrust
Pipnotch is a desktop (Win32) app built with Tauri/WebView2. It needs full trust to: draw an
always-on-top notch window, read the system's media session and battery/CPU stats, take
screenshots, use the clipboard, register global keyboard shortcuts, and run a small local
server on 127.0.0.1 that local AI coding tools (installed by the user) call to show their
status and ask the user to approve commands.

## unvirtualizedResources (desktop6:FileSystemWriteVirtualization = disabled)
When the user turns on "Claude chat app" in Pipnotch's Settings → Agents, Pipnotch adds one entry
("notchy") to that app's own configuration file at
%APPDATA%\Claude\claude_desktop_config.json, so the user's chat app can talk to Pipnotch. With
file-system write virtualization on, this write would go to Pipnotch's private copy of AppData,
the other app would never see it, and the feature would silently not work. Pipnotch only edits
its own entry in that file (other settings are kept, a backup is made first) and the user can
remove it with the same switch.
Pipnotch asks before it connects to any other app: on the first start it shows "Connect your AI
agents?" with Connect / Not now, and changes nothing before the user clicks Connect. After that it
adds its own entries to the settings files those tools keep in the user's profile folder
(.claude, .codex, .gemini; these are not virtualized). It writes no system-wide locations.
