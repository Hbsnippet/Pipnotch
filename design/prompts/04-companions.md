# Prompt 4: replace companions + add gentle motion

---

Replace the current companion set with the 13 in `design/companions/` (`companions.json` + `svg/*.svg`). Remove the old companions and their assets; migrate a saved old companion id to `pip`.

- Render each SVG inline (not `<img>`) so CSS can animate `.c-body` and `.c-eyes`. Keep the `data-id`, `c-body`, `c-eyes` hooks. Gradient ids are already unique per companion.
- Add `design/companions/companion-motion.css`. Motion is breathe + blink + small eye glance only. **No rotation, no circular/orbit movement** (remove the current circular animation entirely).
- States on the wrapper: `is-idle` (default), `is-working` (something running: timer, file conversion, agent task), `is-done` (one hop when a task/conversion finishes; remove the class after 900 ms), `is-sleepy` (no interaction for 10 min).
- Picker in Settings → Appearance: horizontal row of tiles, selected tile has a dark rounded background (like the Mote picker reference), hover = little bob. Caption: "All 13 included. Switch anytime."
- Respect `prefers-reduced-motion`.
- Pause companion animations when the notch is collapsed/hidden (`animation-play-state: paused`) so idle CPU stays near zero.
