#!/usr/bin/env bash
# Makes every Store picture and the trailer into store/out/media (not in git). Needs node + playwright, python3 + numpy + pillow, ffmpeg.
#   ./render.sh pictures      9 screenshots, the trailer thumbnail and the 16:9 banner (4K)
#   ./render.sh trailer       the 52 s trailer, 1920x1080, 60 fps, with music (about 10 minutes on 4 cores)
#   DRAFT=1 ./render.sh trailer   a small, quick version to look at
set -e; cd "$(dirname "$0")"; O=../out/media; mkdir -p $O/cut $O/out
if [ "$1" = pictures ]; then node cut.js; python3 trim.py > $O/sizes.json; node slides.js; exit; fi
[ -n "$DRAFT" ] && export SCALE=.5 STEP=15
node trailer.js agents end & node trailer.js home timer buddies & node trailer.js music phone & node trailer.js convert looks clip & wait
python3 music.py; for n in home music agents phone clip convert timer looks buddies end; do echo "file 'tr_$n.mp4'"; done > $O/list.txt
# Hard cuts (the wave covers them). H.264 High, 2 B-frames, closed GOP, AAC 48 kHz stereo: what Partner Center asks for.
ffmpeg -nostdin -v error -y -f concat -safe 0 -i $O/list.txt -i $O/music.wav -map 0:v -map 1:a -vf "scale=1920:1080:in_range=full:out_range=tv:flags=lanczos,format=yuv420p" -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
  -c:v libx264 -preset medium -crf 14 -profile:v high -bf 2 -flags +cgop -g 30 -r 60 -af volume=-2.5dB -c:a aac -b:a 384k -ar 48000 -ac 2 -movflags +faststart -t 52 $O/out/pipnotch-trailer.mp4
