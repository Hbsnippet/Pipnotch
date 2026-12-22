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

## Submitting in Partner Center (first time)
1. Apps and games → **Notchy - Dynamic Notch** → Start your submission.
2. **Pricing and availability**: Free; markets: all (or pick); visibility: Public.
3. **Properties**: Category Productivity. Privacy policy URL: put `privacy-policy.md` somewhere
   public (e.g. a GitHub Pages page or a public gist) and paste its link. Support contact: an
   email or web page you own.
4. **Age ratings**: fill the questionnaire (no user content sharing, no ads, no purchases).
5. **Packages**: upload `Notchy_<ver>_x64.msix` from the `notchy-msix` artifact (unzip first).
   Partner Center checks it; the Identity must match exactly (it does).
6. **Store listings** → English: paste from `listing.md`; add 1–5 screenshots.
7. **Submission options** → "Restricted capabilities": paste `capability-justification.md`
   (runFullTrust + unvirtualizedResources).
8. Submit. Certification usually takes 1–3 days.
Next versions: bump the version in `tauri.conf.json` (+ Cargo.toml), push to main, upload the
new `.msix` in a new submission. The Store version must always go up.
