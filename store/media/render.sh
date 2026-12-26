#!/usr/bin/env bash
# Makes every Store picture and the trailer into store/out/media (not in git). Needs node + playwright, python3 + numpy + pillow, ffmpeg.
#   ./render.sh pictures      9 screenshots (4K), trailer thumbnail, 16:9 banner, 9:16 poster, 1:1 box art, tile icons
#   ./render.sh trailer       the 52 s trailer, 1920x1080, 60 fps, with music (about 5 minutes on 4 cores)
#   DRAFT=1 ./render.sh trailer   a small, quick version to look at
set -e; cd "$(dirname "$0")"; O=../out/media; mkdir -p $O/cut $O/out
if [ "$1" = pictures ]; then node cut.js; python3 trim.py > $O/sizes.json; node slides.js; node art.js
  # Store display images: the app icon in the three sizes Partner Center asks for.
  python3 -c "from PIL import Image; i=Image.open('../../src-tauri/icons/icon.png').convert('RGBA'); [i.resize((s, s), Image.LANCZOS).save(f'$O/out/pipnotch-tile-{s}.png') for s in (300, 150, 71)]"; exit; fi
if [ "$1" != join ]; then # "join" = only put the finished scenes and the music together again
[ -n "$DRAFT" ] && export SCALE=.5 STEP=15 || true
node trailer.js agents end & node trailer.js home timer buddies & node trailer.js music phone & node trailer.js convert looks clip & wait
fi
python3 music.py; for n in home music agents phone clip convert timer looks buddies end; do echo "file 'tr_$n.mp4'"; done > $O/list.txt
# Hard cuts (the wave covers them). The scene files are bt601 / tv range; the Store wants bt709. H.264 High, 2 B-frames, closed GOP, AAC 48 kHz stereo: what Partner Center asks for.
ffmpeg -nostdin -v error -y -f concat -safe 0 -i $O/list.txt -i $O/music.wav -map 0:v -map 1:a -vf "scale=1920:1080:in_color_matrix=bt601:out_color_matrix=bt709:in_range=tv:out_range=tv:flags=lanczos,format=yuv420p" -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
  -c:v libx264 -preset medium -crf 14 -profile:v high -bf 2 -flags +cgop -g 30 -r 60 -af volume=-2.5dB -c:a aac -b:a 384k -ar 48000 -ac 2 -movflags +faststart -t 52 $O/out/pipnotch-trailer.mp4
