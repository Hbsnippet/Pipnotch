# Launch film, version 3 (25 s, 60 fps, wide 1920x1080 and tall 1080x1920)

The notch stays in the centre of white paper covered in dots. The dots stream out of it, and waves of pink, ink and yellow run through them in a
shape that melts into a new one about every second (star, gear, flower, square). Ribbons, bubbles and shape-shifting bits fly round it. A pink ball drops in, becomes the
record, then the timer. At the end the notch opens into the app icon and the ball lights up on Pip's antenna.
All code. The notch pages are photographs of the REAL app with sample data.

Older versions are in git: version 1 (night sky and waves) is commit 844d392, version 2 (lime frame tunnel) is commit 3d3e50c.

| Time | Shown | Words |
|---|---|---|
| 0.5 | the ball hits, the notch pops out | Your PC got a notch. |
| 3.0 | hover opens Home | Hover. It opens. |
| 4.5 | a record spins behind it, "next" swaps song, record and tune | Play your music. |
| 7.0 | the record becomes a 25 minute timer (time lapse) | Stay focused. |
| 9.5 | copies circle the notch, a click copies one | Find what you copied. |
| 12.0 | a phone sends 3 photos | Get photos off your phone. |
| 14.0 | the same 3 photos become a PDF | Make them one PDF. |
| 16.0 | the agent asks, the music waits for Allow | Answer your AI. |
| 18.5 | 12 companions circle the notch | Pick a buddy. |
| 20.5 | the notch opens into the icon, Pip, the ball | Pipnotch. Free for Windows 10 and 11. On the Microsoft Store. |

## Change something
- Times `Q`, words `HEAD`, colours `C`: top of `film.js`. Background, ribbons and flying shapes: `tunnel.js` (`MOODS` = how it moves in each scene). The sound follows the times by itself.
- App pages: `node shots.js` (writes `assets/`, not in git; `render.sh` does it the first time).
- Quick look: `BLUR=1 node render.js /tmp/look --at 5,11.2` (`FORMAT=tall` for the tall one), or `index.html#play` from a local server.
- Everything: `./render.sh` (about 11 minutes) -> `store/out/inside/`. Only sound: `./render.sh sound`.
- Music and effects are made in `sound.py`, no samples, so there is nothing to license. Font: Gabarito (OFL, `fonts/`).

Checked by measuring: -14 LUFS, and never more than 3 big flashes in a second. Check again after making the dots faster (average over tiles bigger than a dot)
(`RUSH`, `MOODS`). The sound was not checked by ear.
