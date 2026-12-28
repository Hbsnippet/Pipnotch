# Pipnotch launch film: "Just look up." (32.2 s, 1920x1080, 60 fps)

**One idea:** you keep switching windows. Everything you were looking for is at the top of your screen. Just look up.
**One rule:** the black pill is the hero. It never leaves; it stretches, gulps, opens. The world changes around it, and the type stretches like it does.
Not a slideshow: no "title on top, screenshot below". Every second something real happens *because of* the pill or the cursor.

Time: 128.57 BPM, 1 beat = 28 frames. `B(n)` = beat n in seconds, `F(n)` = n frames. Hits land ON beats; cuts happen at the fastest frame.
Look: flat sunset colours of the app icon (`C.*`), paper-like layered hills, huge real UI, macro close-ups. Matte. No neon, glow blobs, sparkles, glass, lens flares, gradient text.
Type: Flex (Roboto Flex): `--wdth` 25..151, `--wght` 100..1000. One short line at a time, 120-260 px. Animate width like rubber. A landed line stays dead still and holds 0.5 s + 0.3 s per word.
Inside the pill: real app screens only (`H.ui(name, scale)`), their parts can be moved by class (look in ../out/film/ui/<name>.html).

| # | file / id | beats | world | what happens | words |
|---|---|---|---|---|---|
| 1 | 10-tabs `tabs` | 0-8 | night `C.night`/`C.plum` desktop | Frame 0 is already moving. Windows whip LEFT, one per beat, then faster and faster (song, clock, chat, file, terminal...: plain made-up windows, no brands). Beat 5: dead stop, silence. The tiny pill at the very top edge, Pip peeks out. Beats 6-8: camera whips UP and pushes into the pill | "Alt" "Tab" "Tab" "Tab" ... then small "psst." then "Look up." |
| 2 | 20-meet `meet` | 8-16 | indigo to `C.rose` dusk | Macro pill, Pip looks at you, blinks, glances. Pill stretches, the name stretches out inside it. Cursor drifts in (14), pill squeezes (15-16) | "Meet" + "Pipnotch" |
| 3 | 30-music `music` | 16-28 | rose to coral hills, then the song's own world | DROP. Pill bursts open into Home, cards land on 16ths. Then the album art takes over the whole world (mountains, layered); lyrics as giant karaoke type; the cursor drags the song bar and the sun moves with it: day to night | "Hover. It opens." / lyrics / "Live lyrics" |
| 4 | 40-files `files` | 28-36 | `C.cream` bright | Photos fly in on beats, the pill gulps each one (squash), IMAGES→PDF tile is clicked, a big PDF comes out | "Photos in." "PDF out." + small "Nothing leaves your PC." |
| 5 | 50-agent `agent` | 36-44.5 | plum/night, streaming code | BREAK. Code stops dead. The pill opens the real approval card. Quiet. Cursor walks to Allow. Click on beat 43, "42 passed" alone in the silence, then on 44 its tick's lavender floods the world, code runs again | "Your AI is waiting." |
| 6 | 60-phone `phone` | 44.5-52 | `C.lav` | A phone swings in, photos are flicked in arcs into the pill; the real Phone page counts them in | "Phone to PC." "No cable." |
| 7 | 70-montage `montage` | 52-60 | flat colour flips on every beat | Fast: dot-matrix timer full screen racing down, clipboard cards dealt like cards, three looks, then 13 companions in the macro pill on 16ths | "Focus." "Clipboard history." "Make it yours." |
| 8 | 80-end `end` | 60-69 | `C.peach` sunrise hills | Pull back from the macro pill to a calm desktop, one hand-over to the lockup. Last 1.5 s completely still | "Just look up." then "Pipnotch" + "A free notch for Windows." |

## Seams (both sides must draw exactly this on the cut frame)
`P0` = `H.rect(960, 70, 504, 110)`, empty black pill.
- **Cursor across 2|3:** `H.cursor` size 92, tip at (1120, 470) on both sides of the cut.
- **2|3, beat 16:** flat `C.rose` full frame + `H.rect(960, 444, 880, 192)`, empty, at rest (squeezed). Then it bursts.
- **3|4, beat 28** and **6|7, beat 52 (whip LEFT):** pill = P0, empty and still for the last 6 and first 6 frames. Everything else is one world layer: outgoing `x: 0 → -700` in the last 12 frames, ease `whipIn`; incoming `x: 1167 → 0` in the first 20 frames, ease `whipOut` (same speed on both sides). Base colour is full frame and does not move; shapes reach far past the edges.
- **5|6, beat 44.5:** flat `C.lav` full frame + P0, empty, still.
- **7|8, beat 60 (pull back):** flat `C.peach` + pill `H.rect(960, 411, 1180, 257)` holding `H.ui('pill', 10.73)`, SHRINKING through the cut: outgoing from 1.25x to 1x in the last 10 frames (`whipIn`), incoming goes on from 1x to its small size in ~26 frames (`whipOut`).
- 1|2 and 4|5 stay inside one author's hands.

## Rules
- Pure function of time: gsap `fromTo` tweens on `tl`, or `draw(t)`. No CSS animations, timers, Math.random (use `H.rand(seed)`), callbacks.
- Something meaningful moves at every moment, but one thing leads. No idle wobble, no breathing titles, no crossfades, no fade-and-slide-up as the default entrance.
- Companions may hop, squash, blink, glance; they never rotate.
- Nothing important within 60 px of the frame edge. No text over busy parts. No invented app screens.
- Sound: list `cues: [[localSeconds, name, {gain, pan}]]` for visible hits only. Names: tab stop psst blink whoosh whip riser boom pop tick click gulp stretch paper type thud clock shimmer swell flick.
- True claims only: photos→PDF is offline; phone works over your own Wi-Fi; live lyrics; timer; clipboard; 13 companions; 3 looks; free; Windows 10 and 11.

## Work
`node shot.js out.png <id> 0 .2 .5` or `every=4 from=1 to=2 cols=6 w=480 blur=1` · `node render.js x.mp4 scene=<id> scale=.5 blur=0 fps=30` · full: `./make.sh`
