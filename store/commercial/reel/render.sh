#!/usr/bin/env bash
# Version 3 (in the style of the owner's reference reel) -> store/out/commercial-reel/pipnotch-commercial-reel.mp4 (not in git). About 5 minutes.
#   REEL="/path/motion work.mp4" ./render.sh      REEL = the video whose sound goes under the film (the owner has permission; never commit it)
#   ART=1 also redraws the paintings and app pictures in assets/ (needed once on a new machine)
set -e; cd "$(dirname "$0")"; O=../../out/commercial-reel; PY=${PY:-python3}; mkdir -p $O assets
if [ -n "$ART" ] || [ ! -f assets/room.png ]; then node art/paint.js $O/raw 1,3,4,5,6,7,8,9,10,11,13,14 2; $PY art/paint.py $O/raw assets; node art/notch.js assets; $PY art/trim.py assets; fi
rm -rf $O/frames; node render.js $O/frames; $PY ../join.py $O/frames $O/picture.mp4
ffmpeg -nostdin -v error -y -i $O/picture.mp4 -i "$REEL" -map 0:v -map 1:a -c copy -shortest -movflags +faststart $O/pipnotch-commercial-reel.mp4
