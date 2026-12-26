# Launch film (18.17 s, 1920x1080, 60 fps)

Same clock and same kinds of effects as the reference clip the owner sent (glyph shader, bent CRT glass, tracking boxes,
tilt-shift close-ups, dot letters, light bars). Our own words, pictures and sound: nothing from the reference is in here.

> Tab 26. "Where did that window go?" Music here. Timer there. Agents somewhere. BUT you only have two eyes.
> look: everything you need lives in a Tiny Notch, and all your AI agents report to one small pill. meet Pipnotch.

| Time | Beat (`film.js`) | What carries it |
|---|---|---|
| 0.00 | `tab` | number wheel rolls to 26 |
| 0.63 | `track` | letters bend, boxes and dashed paths lock on |
| 1.10 | `shatter` | sunset in glyphs, then an app, then glyphs again |
| 1.45 | `where` | one sentence typed across 15 app cuts |
| 3.13 | `wall` | glyph wall goes white, calm line |
| 4.23 | `pile` | 12 windows land on the words |
| 5.47 | `but` | blobs become the word |
| 6.32 | `eyes` | the same window pile, mirrored in an eye |
| 7.10 | `look` | dot letters, the two o's get pupils |
| 7.73 | `everything` | 7 close-ups of the real app |
| 8.65 | `lives` | companions made of letters |
| 9.13 | `a` | grows, then we dive through it |
| 9.62 / 10.53 | `tiny`, `notch` | the notch as a lamp, eyes look at the word |
| 11.67 | `agents` | two eyes of light, a working ring, eight companions |
| 12.95 | `report` | the eye again, dark |
| 13.47 | `pill` | real agent pills and cards; the last one answers the `npm test` question from the pile |
| 15.17 | `meet` | the box locks on the name |
| 16.47 | `end` | Pip, the notch drops in, Pip looks up |

- `fx.js` = the shaders, `film.js` = the beats, `index.html` = the HyperFrames composition, `sound.py` = the music (all synthesised),
  `cards.js` = cutouts of the real app, `art/` = the made-up desktop windows (no real brands).
- Change words, times or colours in `film.js`, look with `node sheet.js out.jpg 0-1089/40`, then `./render.sh`.
- `tests`: none; every frame depends only on its number, so any frame can be drawn alone.
