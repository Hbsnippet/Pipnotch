# Commercial: "Great ideas need room" (35 s, 1920x1080, 60 fps)

A sentence is being typed. Eight windows shove in and squeeze it until it can't be finished. The notch drops in, swallows
the windows, does each of their jobs, and the sentence finally gets its last word: room.

All code: no stock footage, no editing program, no samples. The notch on screen is the REAL app (`src/index.html`) running
in a frame on a virtual clock, with made-up sample data. The mouse really clicks it.

| Time | What happens | How it moves on |
|---|---|---|
| 0.0 | "Great ideas need r" is typed | |
| 1.5 to 3.75 | 8 windows land on the beat, each one takes room from the sentence | |
| 4.0 | Music stops. "Where was I?" in the gap that is left | |
| 6.0 | The notch drops in and swallows the windows, one note each | the notch grows until it is the whole screen |
| 8.0 | "Meet Pipnotch" | the screen shrinks back into the notch |
| 10.0 | "The small stuff lives up here." Hover opens Home | |
| 12.0 | "Skip a song." | the click floods the page with colour (every feature does this) |
| 14.0 | "Find what you copied." The copied card becomes the text | |
| 17.0 | "Catch photos from your phone." | the same 3 photos are used next |
| 20.0 | "Make them one PDF." | |
| 23.0 | "Your AI agent needs a yes." / "Yes." | |
| 26.0 | "Make it yours." 8 companions in 2 s | |
| 28.0 | "Great ideas need room." and the last word gets it | the notch becomes the screen again |
| 31.4 | Pipnotch, Free for Windows 10 and 11 | |

## Change something
- Words, times, colours, camera, mouse: `timeline.js` (the sound follows by itself).
- How things look and move: `stage.html`, `stage.js`. What the app does: `ACT` in `render.js`. Music and effects: `sound.py`.
- Quick look at a few seconds: `NOBLUR=1 node render.js --at 12.7,24.6 /tmp/look`
- Everything: `./render.sh`. Only the sound: `./render.sh sound`. Result in `store/out/commercial/` (not in git).
- `pipnotch-commercial-no-music.mp4` has only the effects, to put your own song under. The film is 120 BPM: a beat every 0.5 s.

The music was checked by measuring it, not by ear. No strobing: at most 2 light/dark changes back and forth per second.

## Version 2: calm (`calm/`)
The same story, clicks and 35 s, told quietly: one pale lilac world that only drifts between close neighbours, words that
arrive violet and soft and then sharpen, split screens, one gliding camera, and click glows instead of colour floods.
- Its own `calm/timeline.js`, `stage.html`, `stage.js`, `sound.py`; `render.js`, `join.py` and `render.sh` are shared.
- `calm/tint.py` makes the paler, out-of-focus copies of the desktop windows.
- Render: `FILM=calm ./render.sh` (or `FILM=calm ./render.sh sound`) -> `store/out/commercial-calm/`. Version 1 is not touched.
- The music is original, slow and low (-17 LUFS instead of -14). The `-no-music` file is for putting another song under it.
- Your own song: `FILM=calm SONG=/path/song.mp3 SONG_AT=42.5 SONG_DB=-12 ./render.sh sound` (`SONG_AT` = second of the song to
  start at, a lower `SONG_DB` = quieter song). Keep the song file out of git.

## Version 3: the reel (`reel/`)
30.5 s, 21 fast shots that follow a showreel the owner picked (with permission): same shot times, moves and beat (127 BPM,
beat n = 1.03 + n x 0.4724 s), but every picture is Pipnotch's own and drawn by code.
- `film.js` = the 21 shots and their times, `bake.js` = things drawn once (cards, desk, phone), `index.html#play` = quick preview.
- `art/` makes the paintings, the marble Pip and the app pictures into `assets/` (not in git, `ART=1` rebuilds them).
- Render: `REEL="/path/to/the reel.mp4" ./reel/render.sh` -> `store/out/commercial-reel/`. The sound is the reel's own track,
  copied unchanged, so never commit that file. Python needs numpy, scipy and pillow (`PY=/path/python`).
- A few stills: `cd reel && node render.js --at 9.5,16 /tmp/look`. At most 5 light/dark turns per second (limit 6).
