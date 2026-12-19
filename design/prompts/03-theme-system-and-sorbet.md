# Prompt 3: split themes into separate files + add Sorbet

Put the `design/` folder (this pack) in the repo root first.

---

Read `design/themes/THEME_SPEC.md` and `design/themes/sorbet.css`. Also look at `design/preview.html` in a browser for the target look.

Step 1 (refactor, no visual change): move theme values out of components into `src/themes/graphite.css` and `src/themes/frost.css`, following the token contract in THEME_SPEC.md. Add `src/themes/index.ts` registry and `tokens.ts`. Replace hardcoded colors in components with `var(--token)`. Screenshot-check graphite and frost look identical before vs after. Stop and show me.

Step 2: add `sorbet` from `design/themes/sorbet.css`. Mark it `premium: true` in the registry. Give each card its role color (`--card-color: var(--card-media)` etc.). Bundle Inter and Doto as local .woff2 files (no CDN). Timer digits use `--font-dot`.

Step 3: make sure the grain overlay is cheap: it's a static background image, no animation, no `backdrop-filter` on cards. Check memory/CPU stay where they were (app is under 8 MB and <1% memory, keep it that way).

Rules: matte only, no gradients or shine on Sorbet cards. Dark ink text on pastel cards. Don't touch features, only theming.
