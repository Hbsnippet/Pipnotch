# Effects: settings, helpers, recipes

A scene paints two flat canvases, then returns settings:
- `S` goes through the glyph shader, `O` is clean and laid on top. Both then go through lens and screen.
- Order: S → glyph → (+ O) → lens → screen. With `top: 1`, O skips all of it and stays razor sharp.

## Settings (all optional)
| Group | Setting | What it does |
|---|---|---|
| `glyph` | `cell: [w, h]` | size of one symbol; 10-16 fine, 20-33 bold, 64 huge |
| | `set` | 0 symbols ( / x o box ), 1 letters, 2 upright light bars, 3 wire mesh with dots |
| | `gain`, `cut` | brightness in; how dark a cell may be before it is empty |
| | `seed` | change it to make the symbols flicker: `Math.floor(fr / 6)` calm, `fr` wild |
| | `white` | 0 keeps the picture's colour, 1 = white symbols |
| | `keep` | lets some of the real picture shine through (0.5 for glows) |
| `lens` | `k` | bulge like old glass (.05-.2). Fills the frame by itself |
| | `zoom`, `rot`, `off`, `c` | camera; `c` is the middle it turns and bulges around |
| | `bend`, `fan`, `swirl` | text on an arc, spreading, whirlpool |
| | `th` | melts everything into blobs (6-9) |
| | `blur`; `tR` + `tx`, `ty`, `band` | blur all; or blur only the right side/top/bottom, with `band: [y, half height]` kept sharp for text |
| `crt` | `bloom`, `rgb`, `lines`, `vig`, `grain`, `dirt` | glow, colour split in pixels, scan lines, dark corners, noise, tilt of the lines |
| | `inv`, `tone`, `tint` | negative, grey, colour multiply |
| `eye` | `zoom, open, look, pos, refl, dark, cool` | a huge painted eye; what you draw on S is mirrored in it (`refl` 0-1) |

Set lens `edge: [r, g, b]` (0-1) to the background colour if black corners show.

## Helpers (`lib.js`)
Easing on 0-1: `out` (fast then soft), `expo`, `io`, `inn`; `cl(x)` clamps, `at(t, start, dur)` = progress, `mix(a, b, p)`.
Type: `centre(c, str, y, px, colour, weight, maxWidth, fullText)` (shrinks to fit; pass the full text while typing so it doesn't slide),
`say`, `wide`, `typed(str, time, start, duration)`, `blockText` (words made of squares).
Things: `img(c, name, x, y, width)`, `pill`, `fill`, `glow`, `lamp` (white pill with eyes and a light cone), `bars` (the real song), `wipe`.
Tracker look: `brackets`, `coord` (x/y label), `dot`, `orbit` (dashed arrow path).

`n` counts beats from the start of the scene, so `cl(n)` is done exactly on the next kick and `Math.floor(n * 4)` steps on sixteenths.

## Recipes (names = scenes to search for in pipnotch-film.js)
- **Word from blobs** (`'but'`): start one beat early with a big cell, `th`, `zoom` 2.7 and `rot`; ease all to rest at `n = 1`.
- **One sentence over many screens** (`'where'`): keep the typed line fixed, swap the background every quarter beat, blur the right side.
- **Lock on** (`'track'`): boxes round each letter from `measureText`, coordinates, dashed arrows, a slight `bend`.
- **Window pile** (`pile`): windows drop in on sixteenths with a small overshoot, each a little tilted, with a shadow.
- **Window switcher** (`switcher`): grid of everything, a white frame hopping too fast to follow.
- **Eye** (`'eyes'`, `'report'`): draw the previous scene on S and return `eye: { refl: .7 }`. The blink hides a change of look.
- **Close-ups of the product** (`'everything'`): real screens far larger than the frame, fading to black where the text stands.
- **Light bars** (`'agents'`): soft blurred shapes on S, `set: 2`, `bloom` .5, `rgb` up to 12 while it arrives.
- **Proof with a cursor** (`'pill'`): the card on O, the pointer glides in for .2 s, the click and its ring sit on a kick.
- **The voice** (`'meet'`): nearly empty scene, `bars(O, fr, …, true, 14)` under the name while only the singer is left.
- **Colour sheet** (`wipe`): `if (n < .42) wipe(O, n / .42, colour)` at the start of a scene on a new phrase.

## Pictures
List them in `IMAGES`. Product screens: capture with Playwright at `deviceScaleFactor: 3`, crop to the element, keep transparency.
Other apps' windows should be made up (HTML + screenshot), without real brands. SVGs work directly when they have a width and height.
