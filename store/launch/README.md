# Launch film (18.17 s, 1920x1080, 60 fps)

Same length and same kinds of effects as the reference clip the owner sent (glyph shader, bent CRT glass, tracking boxes,
tilt-shift close-ups, dot letters, light bars), plus ideas from the owner's music clip (window switcher, colours that tear apart
on a hit, negative flashes, live music bars, a little character watching). Our own words and pictures.

**The song is the owner's pick, by somebody else.** It is not in git (this repo is public). To render, put the file at
`assets/music.mp4`. Posting the film needs the right to use the song.

> Tab 26. "Where did that window go?" Music here. Timer there. Agents somewhere. BUT you only have two eyes.
> look: everything you need lives in a Tiny Notch, and all your AI agents report to one small pill. meet Pipnotch.

| Time | Song beat | Part (`film.js`) | What carries it |
|---|---|---|---|
| 0.00 | -7 | `tab` | number wheel rolls to 26 (first frame = a kick) |
| 0.45 | -6 | `track` | letters bend, boxes and dashed paths lock on |
| 0.89 | -5 | `shatter` | sunset in glyphs, then an app, then glyphs again |
| 1.33 | -4 | `where` | one sentence typed across 15 app cuts, one per sixteenth note |
| 3.10 | 0 = the drop | `wall` | glyph wall goes white, bars of the real song |
| 3.98 | 2 | `pile` | 12 windows land in time, Pip peeks in, the window switcher runs (4.87) |
| 5.31 | 5 / 6 | `but` | blobs become the word, clean on the next kick |
| 6.19 | 7 | `eyes` | the same window pile, mirrored in an eye; it opens on the new phrase |
| 6.87 | 8.5 | `look` | dot letters, the two o's get pupils |
| 7.52 | 10 | `everything` | 7 close-ups of the real app |
| 8.40 | 12 | `lives` | companions made of letters |
| 8.84 | 13 | `a` | grows, then we dive through it |
| 9.28 / 10.17 | 14 / 16 | `tiny`, `notch` | the notch as a lamp; an orange sheet is pulled off on the new phrase |
| 11.49 | 19 | `agents` | two eyes of light, a working ring, eight companions |
| 12.75 | 22 | `report` | the eye again |
| 13.70 | 24 | `pill` | real agent pills and cards; the last one answers the `npm test` question from the pile (click = kick 27) |
| 15.46 | 28 | `meet` | the song stops, only the singer: the box locks on the name, red bars = the voice |
| 16.35 | 30 | `end` | Pip and the last line; the notch lands when the song comes back (32) |

- The parts in `film.js` are written on the reference clip's clock; `SYNC` at the bottom moves every cut onto the song.
- `fx.js` = the shaders, `film.js` = the beats, `index.html` = the HyperFrames composition, `music.py` = cuts the song (one unbroken piece, so no sung word is broken) and measures the bars,
  `cards.js` = cutouts of the real app, `art/` = the made-up desktop windows (no real brands).
- Change words, times or colours in `film.js`, look with `node sheet.js out.jpg 0-1089/40`, then `./render.sh`.
- `tests`: none; every frame depends only on its number, so any frame can be drawn alone.
