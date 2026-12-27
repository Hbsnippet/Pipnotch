---
name: beat-launch-film
description: Make a short, punchy launch or promo video (about 6-40 s, 1080p60 or vertical 9:16) for an app, product, site or project, drawn entirely in code and cut to the beat of the user's own song, with glyph shaders, bent CRT glass, colour-split hits, tracking boxes, giant type and real product screens. Use this whenever the user wants a launch video, promo, teaser, trailer, hype edit, product film, reel or "a video like this one" with a reference clip, wants an earlier film re-cut, re-worded, made vertical or set to other music, or says things like "make another one like the Pipnotch video", even if they never say "skill" or "beat". Not for screen recordings, talking-head edits, subtitles or trimming existing footage.
compatibility: node 22+, Playwright with Chromium, python3 with numpy, ffmpeg, and network access to registry.npmjs.org for the render
---

# Beat launch film

A film here is one canvas drawn from the time alone: no video editor, no footage, no state between frames. That is why a single
frame can be checked in seconds, and why every cut can sit on an exact frame of the song.

`<skill>` below = the folder this file is in. If the user only pasted the GitHub link, clone the repo to a folder outside their
project first and work from there; nothing needs installing as a skill for it to work.

## 1. Get what you need
- **The product**: read its site, README or code. Use its real screens and real claims; invent neither features, numbers nor quotes.
- **A song file from the user** (or a video containing it). The music is always theirs: this skill ships none, and tempo, drop and
  cut times are measured from their file every time, never reused from an example or an earlier film. Do not compose one: made-up music was the one thing the first film's
  owner called "very bad". If there is none, build on a silent grid (`song.py silent`), say so, and ask for a song.
- **A reference clip**, if they have one. Make a sheet of it (`ffmpeg -i ref.mp4 -vf "fps=4,scale=320:-1,tile=6x8" -frames:v 1 ref.jpg`)
  and write down cut times and kinds of effect. Take rhythm and technique from it, never its words, footage, logos or characters.

Start working with sensible defaults (18 s, 1920x1080). Ask only for what cannot be guessed.

## 2. Set up
```bash
cp -r <skill>/template my-film && cd my-film && mkdir -p assets
python3 <skill>/scripts/song.py look song.mp3
python3 <skill>/scripts/song.py cut song.mp3 --drop SECONDS --lead BEATS --dur SECONDS      # add --size 1080x1920 for phones
```
`look` lists every beat with its bass and voice level, quiet stretches, and where the bass comes back. Beat 0 of the film is the
second you give as `--drop`. Choose the piece so that the drop falls about a sixth to a third in, a quiet bar falls near the end
(the best place for the name), and the last kick lands just before the film stops.

The cut is always one unbroken piece. A join almost always breaks a sung word, and it can be invisible in the numbers. If the song
comes from a lyric video, look at its frames to see when lines are sung. If `look` says the beat is not steady, pass `--beat` by hand.

## 3. Write the story before any scene
One idea, about 25 words in total, one short line per scene. A shape that works:

1. **The mess** the viewer knows (fast, small, many cuts), up to and just after the drop
2. **The turn**: one huge word that snaps clean on a kick
3. **The answer**, slower, in the product's own look
4. **The proof**: a real screen doing a real thing. Plant a detail in the mess and pay it off here; people rewatch for it
5. **The name**, in the quiet bar, nearly still
6. **Where to get it**, held for at least 1.3 s

## 4. Write the scenes in `film.js`
Each scene is `[beat, name, draw(S, O, n, t, fr)]`. Read `references/effects.md` first: it has every shader setting, the drawing
helpers and recipes by effect. `references/pipnotch-film.js` is the full 18-scene film these came from; search it for a recipe
rather than reading it whole (its scenes are timed in seconds, yours in beats, and its clock numbers fit only its own song). Replace the sample scenes completely, and give
the film the product's own colours and shapes, so it doesn't look like the last one.

What makes it feel cut to the music:
- Scenes start on whole beats, new phrases (every 8 or 16) get the biggest changes, inner cuts sit on quarters of a beat.
- The kick jump, colour tear and negative flash come from `BIG`, `NEGATIVE`, `QUIET`, `LAST_KICK`. Stillness in a quiet bar
  hits harder than any effect.
- Read time decides scene length: a line needs roughly 0.25 s plus 0.15 s per word *after* it is fully typed.
- Type that must be read goes on `O`, or outside the blur. Keep it 7 % away from the edges: the kick zoom pushes it outward.
- Dark scenes look darker in the video than you expect. If a scene lasts more than half a second, it needs a clear bright subject.

## 5. Look, fix, look again
```bash
node sheet.js sheet.jpg 0-1089/12 8 320        # many small frames (range/step, columns, width)
node sheet.js close.jpg 186,318,610 3 640      # single frames, larger
```
Open the sheets and really look. Check the first frames after each cut, the middle and the last frame. Common faults: a word cut off
before it can be read, text touching an edge, an effect covering the message, an empty scene, the payoff landing after the kick.
Expect two or three rounds; rendering before this is a waste of minutes.

## 6. Render and check
```bash
./render.sh                                    # out/film.mp4, about 25 s per second of film; run it in the background
python3 <skill>/scripts/check.py out/film.mp4
```
Fix every `??` or explain it (a flash right next to a cut can trigger it), then look at one sheet of the finished file itself.

## 7. Hand over
Send the video, then say briefly: the story, what was measured, and that you cannot hear, so they must listen once. Tell them if:
- the song is someone else's: sites can mute or remove the film unless they may use it. Keep the song file and the finished film
  out of public repos (`.gitignore` here already does)
- it flashes fast: it needs a flashing-lights warning, and `NEGATIVE` plus `inv` are the first things to cut for a calmer version

The fonts in `template/fonts` are open (OFL, licences beside them).
