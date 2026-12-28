# Microsoft Store (MSIX) build

CI (`.github/workflows/build.yml`) makes two artifacts on every build: `pipnotch-windows` (the
normal NSIS installer, unchanged) and `pipnotch-msix` (made by `build-msix.ps1`):
- `Pipnotch_<ver>_x64.msix`: **unsigned**, the one to upload to Partner Center (the Store signs it).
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
| `capability-justification.md` | Text for the restricted capability (runFullTrust). |
| `certification-notes.md` | Notes for Microsoft's testers. |

What is different when Pipnotch runs from the package: `src-tauri/src/msix.rs` (top comment).

The name: reserved first as "Notchy - Dynamic Notch", now **Pipnotch - Dynamic Notch** (Partner
Center → Product management → Manage app names). `DisplayName` in `AppxManifest.xml` (2 places) must
be EXACTLY a reserved name. The package Identity keeps the old word; nobody sees it, never change it.

Permission first (0.1.13): agent files and saved sign-ins are only touched after "Connect your AI
agents?" is answered with Connect. The privacy policy says so: keep code and policy in step.

## Submitting in Partner Center (first time)
1. Apps and games → **Pipnotch - Dynamic Notch** → Start your submission.
2. **Pricing and availability**: Free; markets: all (or pick); visibility: Public.
3. **Properties**: Category Productivity. "Accesses, collects or transmits personal information?"
   → **Yes** (song titles go to the lyrics service, saved AI sign-ins are used for the limits).
   Privacy policy URL: https://github.com/Hbsnippet/pipnotch/blob/main/store/privacy-policy.md
   Website: https://github.com/Hbsnippet/pipnotch · Support: https://github.com/Hbsnippet/pipnotch/issues
   (so no private email is shown). Product declarations: untick the
   OneDrive backup box (the app's folder can hold an encrypted saved sign-in, and the policy says data stays on the PC);
   leave the rest as it is. "Generative AI": not ticked, the app has no AI model and only shows what the user's own
   tools say (the certification notes say so openly). Display mode + System requirements: leave empty.
4. **Age ratings**: app type = "All Other App Types" (utilities and tools). Nothing in the package itself; no chat or
   content sharing between users, no location sharing, no purchases, no rewards/crypto, no web browser.
   Content that isn't in the download: **Yes** (song lyrics from lrclib.net, on by default, NOT filtered), and it can
   include violence, sexual references, strong language and drug references: **Yes** to each. If lyrics ever get a
   filter or go off/away, redo the questionnaire.
5. **Packages**: upload `Pipnotch_<ver>_x64.msix` from the `pipnotch-msix` artifact (unzip first).
   Partner Center checks it; the Identity must match exactly (it does).
6. **Store listings** → English: paste from `listing.md`. Pictures come from `store/media/` (`./render.sh pictures`, `./render.sh trailer`
   → `store/out/media/out/`): Screenshots → Desktop = `pipnotch-1` … `pipnotch-9`; Trailers = `pipnotch-trailer.mp4` +
   `pipnotch-trailer-thumbnail.png`, title "Meet Pipnotch"; 16:9 Super hero art = `pipnotch-banner-16x9.png`.
   Newer trailer (the launch film "Just look up.", 32 s, also for X): `film/make.sh` → `store/out/film/pipnotch-film.mp4`, storyboard in `film/BRIEF.md`.
   Store logos: 9:16 = `pipnotch-poster-9x16.png`, 1:1 = `pipnotch-box-1x1.png`; Store display images = `pipnotch-tile-300/150/71.png`.
7. **Submission options** → "Restricted capabilities": paste `capability-justification.md`
   (only runFullTrust; unvirtualizedResources was refused on 2026-12-28 and is gone since 0.1.15). "Notes for certification": the "Additional Testing Information" link, paste `certification-notes.md`.
8. Submit. Certification usually takes 1–3 days.
Next versions: bump the version in `tauri.conf.json` (+ Cargo.toml), push to main, upload the
new `.msix` in a new submission. The Store version must always go up.
