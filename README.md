<div align="center">

<img src="docs/readme/icon.png" width="96" alt="">

# Pipnotch

**A little notch at the top of your Windows screen. Hover it and it opens.**

Music, timers, clipboard, files from your phone, PDF tools and your AI coding agents, in one small place.<br>
Free. No account, no ads, no tracking.

<a href="https://apps.microsoft.com/detail/9NJDVL89B0TQ"><img src="docs/readme/store.png" height="52" alt="Get Pipnotch from the Microsoft Store"></a>
&nbsp;
<a href="https://github.com/Hbsnippet/Pipnotch/releases/latest"><img src="docs/readme/download.png" height="52" alt="Download the Pipnotch .exe"></a>

Windows 10 and 11 · about 5 MB

<img src="docs/readme/demo.webp" width="860" alt="The closed notch shows a small companion and the time. The mouse moves onto it and it opens: music with live lyrics, then an AI agent asking to run a command.">

</div>

## What it does

At rest it is a tiny black pill with the time and a companion of your choice. Move the mouse onto it and it opens.
Move away and it closes again.

<table>
<tr>
<td width="50%" valign="top"><img src="docs/readme/music.webp" alt="Music page with album art, song bar and lyrics"><br>
<b>Music.</b> See what's playing in any app, play, pause, skip and drag the song bar. Synced lyrics run along in the closed notch.</td>
<td width="50%" valign="top"><img src="docs/readme/agents.webp" alt="An agent asks to run npm test, with Deny, Always and Allow buttons"><br>
<b>AI agents.</b> See what your coding agents are doing, allow or deny their commands, and get a small alert when one finishes or needs you.</td>
</tr>
<tr>
<td valign="top"><img src="docs/readme/clipboard.webp" alt="Clipboard page with search and copied items"><br>
<b>Clipboard.</b> Your last 40 copies: text, links, code, pictures and files. Click one to copy it again. Drop files on the notch to park them there.</td>
<td valign="top"><img src="docs/readme/phone.webp" alt="QR code in the notch and the upload page on a phone"><br>
<b>Phone.</b> Scan the QR code and send photos, files or text to your PC over your own Wi-Fi. Nothing to install on the phone.</td>
</tr>
<tr>
<td valign="top"><img src="docs/readme/convert.webp" alt="Ten PDF and picture tools"><br>
<b>Convert.</b> Make, merge, split, compress and rotate PDFs. Turn pictures into JPG, PNG or WebP, resize or shrink them. All offline.</td>
<td valign="top"><img src="docs/readme/themes.webp" alt="The Home page in the Frost, Sorbet and Champagne themes"><br>
<b>Your look.</b> Three themes, 13 companions that blink and nap, and a Home page you put together yourself.</td>
</tr>
</table>

There is also:

- **Timer, stopwatch and to-do list.** A running timer stays visible in the closed notch.
- **AI usage.** How much of your Claude or Codex limit is left, plus token counts for Claude Code, Codex and OpenCode.
- **Capture.** Full-screen screenshot, snip an area or record the screen.
- **Home widgets.** Music, system load, battery, notepad, tasks, focus timer, calendar and clock.
- **Quick switches.** Wi-Fi, Bluetooth and your recent apps.

It hides by itself while a game or video is in full screen, and clicking it doesn't take the keyboard away from the app you are typing in.

## Install

**From the Microsoft Store (easiest).** [Open Pipnotch in the Store](https://apps.microsoft.com/detail/9NJDVL89B0TQ) and install it.
Microsoft signs and checks this version, and the Store keeps it up to date.

**With the .exe.** Download it from the [latest release](https://github.com/Hbsnippet/Pipnotch/releases/latest) and run it.

> [!NOTE]
> **With the .exe, Windows may say "Windows protected your PC".** That installer isn't code-signed yet, so Windows doesn't know it.
> Click **More info**, then **Run anyway**. The Store version doesn't show this.

The notch appears at the top of your main screen. Hover it to open it. For Settings, click the gear in the open notch or the
tray icon near the clock. Install only one of the two versions, otherwise you get two notches.

**You need** Windows 10 (version 1809 or newer) or Windows 11, 64-bit.

**Update:** the Store does it for you. With the .exe, download the new version and run it over the old one. Your settings stay.

**Uninstall:** Windows Settings → Apps → Pipnotch. The .exe version also takes out everything it added to your AI tools. With the
Store version, first turn your agents off in Settings → Agents.

## Good to know on day one

- **Right-click the open notch** to choose and order your Home widgets.
- **Phone, Convert and Capture** sit behind the grid button at first. Give them their own tab in Settings → Tabs & tools.
- **Want less movement?** Settings → Appearance → Companion animation.
- **Opens too quickly or too slowly?** Change the hover delay in Settings.

### Keyboard shortcuts

They work from any app. Change or switch them off in Settings → Shortcuts.

| Keys | What happens |
| --- | --- |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>N</kbd> | Open Home |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>M</kbd> | Open Music |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>P</kbd> | Play or pause |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>V</kbd> | Open Clipboard |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>T</kbd> | Open Timer |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>C</kbd> | Open Convert |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>L</kbd> | Open AI usage |
| <kbd>Ctrl</kbd> <kbd>Alt</kbd> <kbd>S</kbd> | Snip the screen |

## AI agents

If one of these tools is on your PC, Pipnotch asks once: **Connect** or **Not now**. Nothing is changed before you click
Connect, and you can turn each one off again in Settings → Agents.

| | Live status | Allow / Deny | Finished alert | Reply from the notch | Usage |
| --- | :---: | :---: | :---: | :---: | :---: |
| Claude Code | ✓ | ✓ | ✓ | ✓ | ✓ |
| Codex | ✓ | ✓ ¹ | ✓ | | ✓ |
| Antigravity | ✓ | terminal commands | ✓ | | |
| OpenCode | | | | | ✓ |

¹ Codex asks you once to trust Pipnotch: Settings → Agents → Codex → **Approve in Codex**.

If you don't answer within five minutes, the question goes back to the agent's own window, so nothing gets stuck.

## Privacy

Nothing is sent to us: no account, no analytics, no telemetry. What you copy is kept in memory only and is gone when you quit.
Files you convert never leave your PC.
Pipnotch goes online only for:

- **Lyrics:** song title and artist go to lrclib.net. You can turn this off.
- **Missing album covers:** off unless you turn it on.
- **AI limits:** only after you connect. It asks Anthropic or OpenAI with the sign-in already on your PC.

The full text is in the [privacy policy](store/privacy-policy.md).

## Questions

<details>
<summary><b>Will it slow down my PC?</b></summary><br>

It is made to rest. While the notch is closed, animations mostly stand still and Pipnotch asks Windows to take back memory it isn't using.
</details>

<details>
<summary><b>I have more than one screen. Where does it show up?</b></summary><br>

At the top centre of your main screen. If you change the main screen or the resolution, it moves along.
</details>

<details>
<summary><b>My phone can't open the page behind the QR code.</b></summary><br>

Phone and PC have to be on the same Wi-Fi. The first time, Windows may ask whether Pipnotch can use the network: allow
<b>private networks</b>. Guest Wi-Fi often blocks devices from seeing each other.
</details>

<details>
<summary><b>Is there a Mac or Linux version?</b></summary><br>

No, only Windows for now.
</details>

<details>
<summary><b>Is it open source?</b></summary><br>

You can read all the code here and check what the app does. There is no open-source licence yet, so please ask before you reuse it.
</details>

<details>
<summary><b>What happened to Notchy?</b></summary><br>

Same app, new name since version 0.1.13. The new installer removes the old one and keeps your settings.
</details>

Something broken or missing? [Open an issue](https://github.com/Hbsnippet/Pipnotch/issues) and say which Windows version you have.

## Launch film

[Watch it with sound](docs/launch.mp4) (18 seconds, 1080p).

<details>
<summary>Play it here (fast cuts and flashing pictures)</summary><br>

![Pipnotch launch film](docs/launch.webp)
</details>

## Build it yourself

You need Windows, [Rust](https://rustup.rs) and Node 20 or newer.

```sh
npm install
npm run dev     # run the app
npm run build   # make the installer
```

Built with [Tauri 2](https://tauri.app): Rust behind, plain HTML, CSS and JavaScript in front. To see the interface without
building anything, open `src/index.html?demo=playing` in a browser. How the code is laid out: [CLAUDE.md](CLAUDE.md).

---

Pipnotch is an independent app. It is not affiliated with or endorsed by the companies whose tools it works with.
