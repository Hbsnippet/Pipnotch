# Pipnotch

A small notch for the top of your Windows 10 or 11 screen. Hover it to open it.

![Pipnotch launch trailer, showing desktop tools and AI agents in one compact interface](./docs/launch.webp)

[Watch with sound · 1080p MP4](https://github.com/Hbsnippet/Pipnotch/raw/refs/heads/main/docs/launch.mp4)

- **Music**: what's playing, play/pause/skip, album art and synced lyrics
- **Timer and stopwatch**, plus a small to-do list
- **Clipboard history**, kept in memory only
- **Phone**: scan a QR code to send files or text to your PC over your own Wi-Fi
- **Convert**: PDF and picture tools that work offline
- **AI agents**: see what your coding agents are doing, Allow or Deny their commands, see your limits
- Three themes, 13 little companions, keyboard shortcuts

Free. No account, no ads, no tracking. [Privacy policy](store/privacy-policy.md)

## Install

Download the `.exe` from [Releases](https://github.com/Hbsnippet/pipnotch/releases/latest) and run it.
Coming soon to the Microsoft Store. Settings and Quit are in the tray icon (bottom right, near the clock).

Pipnotch was called Notchy before version 0.1.13. The new installer removes the old one and keeps your settings.

## Connect your AI agents

If Claude Code, Codex or Antigravity is on your PC, Pipnotch asks once: **Connect** or **Not now**.
Nothing is changed before you click Connect. Change it any time in Settings → Agents.

Pipnotch is an independent app, not affiliated with the companies whose tools it works with.

## Questions or bugs

[Open an issue](https://github.com/Hbsnippet/pipnotch/issues).

## Develop

Needs [Rust](https://rustup.rs) and Node 20+.

```sh
npm install
npm run dev     # run the app
npm run build   # make the installer
```

Preview the UI in any browser without Rust: open `src/index.html?demo=playing`.
Notes on how the code is laid out: [CLAUDE.md](CLAUDE.md).
