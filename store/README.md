# Microsoft Store (MSIX) build

CI (`.github/workflows/build.yml`) makes two artifacts on every build: `notchy-windows` (the
normal NSIS installer, unchanged) and `notchy-msix` (made by `build-msix.ps1`):
- `Notchy_<ver>_x64.msix`: **unsigned**, the one to upload to Partner Center (the Store signs it).
- `test/`: the same package signed with a throw-away test certificate + `Install.cmd`, to try
  it on your own PC first (steps in `test-install/README.txt`).

Files here:
| File | What |
|---|---|
| `AppxManifest.xml` | Package manifest. Identity = the app reserved in Partner Center. `@VERSION@` = app version + `.0`. |
| `assets/` | Store logos, made from the app icon by `make_assets.py` (re-run if the icon changes). |
| `build-msix.ps1` | CI: makepri → makeappx (unsigned) → test-signed copy. |
| `test-install/` | Copied into the artifact's `test/` folder. |
| `listing.md` | Store listing text to paste. |
| `privacy-policy.md` | Privacy policy (needs a public URL, see below). |
| `capability-justification.md` | Text for the two restricted capabilities. |

What is different when Notchy runs from the package: `src-tauri/src/msix.rs` (top comment).

## BEFORE the first submission (open, found 2026-12-24)
The app does these at the FIRST START without asking, but the privacy policy says "when you turn
this on" / "and connect them":
- adds Notchy's hooks to Claude Code / Codex / Antigravity settings (`agent_setup::at_startup`;
  Claude's file is even made when Claude isn't installed);
- reads the saved Claude / Codex sign-in and asks their servers for the limits
  (`claude_login::at_startup`; also the Claude desktop app's cookie).
Proposed to the owner: a first-start card "Connect your AI agents?" (Connect / Not now), nothing
touched before a yes, then 0.1.13. If the owner says no: correct the policy + capability text instead.

## Submitting in Partner Center (first time)
1. Apps and games → **Notchy - Dynamic Notch** → Start your submission.
2. **Pricing and availability**: Free; markets: all (or pick); visibility: Public.
3. **Properties**: Category Productivity. "Accesses, collects or transmits personal information?"
   → **Yes** (song titles go to the lyrics service, saved AI sign-ins are used for the limits).
   Privacy policy URL: https://github.com/Hbsnippet/notchy/blob/main/store/privacy-policy.md
   Website: https://github.com/Hbsnippet/notchy · Support: https://github.com/Hbsnippet/notchy/issues
   (so no private email is shown). Leave the product declarations as they are.
4. **Age ratings**: app type = utility / productivity; no violence, no chat or content sharing
   between users, no location sharing, no purchases, no web browser.
5. **Packages**: upload `Notchy_<ver>_x64.msix` from the `notchy-msix` artifact (unzip first).
   Partner Center checks it; the Identity must match exactly (it does).
6. **Store listings** → English: paste from `listing.md`; add 1–5 screenshots.
7. **Submission options** → "Restricted capabilities": paste `capability-justification.md`
   (runFullTrust + unvirtualizedResources).
8. Submit. Certification usually takes 1–3 days.
Next versions: bump the version in `tauri.conf.json` (+ Cargo.toml), push to main, upload the
new `.msix` in a new submission. The Store version must always go up.
