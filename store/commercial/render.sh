#!/usr/bin/env bash
# The 35 s Pipnotch commercial -> store/out/commercial/pipnotch-commercial.mp4 (not in git).
# Needs node + playwright, python3 with numpy + scipy + pillow, ffmpeg.
#   FILM=calm ./render.sh   version 2 (pale, one colour world) -> store/out/commercial-calm/pipnotch-commercial-calm.mp4
#   ./render.sh          everything            ./render.sh sound    only the sound, put under the pictures again
set -e; cd "$(dirname "$0")"; O=../out/commercial${FILM:+-$FILM}; NAME=pipnotch-commercial${FILM:+-$FILM}; PY=${PY:-python3}
LOUD=-14; [ "$FILM" = calm ] && LOUD=${LOUD_CALM:--17}   # the calm film is mixed quieter
mkdir -p $O assets/win
if [ "$1" != sound ]; then
  (cd ../launch/art && node render-art.js w01 w02 w03 w04 w05 w06 w09 w10); cp ../launch/assets/win/w*.png assets/win/   # the made-up desktop windows
  if [ "$FILM" = calm ]; then $PY calm/tint.py assets/win assets/win-calm; fi
  rm -rf $O/frames; node render.js $O/frames; $PY join.py $O/frames $O/picture.mp4
fi
node render.js --cues | $PY ${FILM:+$FILM/}sound.py $O
norm() { # two passes: measure, then set the loudness without squashing the music
  M=$(ffmpeg -nostdin -hide_banner -i $1 -af loudnorm=I=$LOUD:TP=-1.5:LRA=11:print_format=json -f null - 2>&1 | grep -A12 '^{'); v() { echo "$M" | grep "\"$1\"" | cut -d'"' -f4; }
  echo "loudnorm=I=$LOUD:TP=-1.5:LRA=11:measured_I=$(v input_i):measured_TP=$(v input_tp):measured_LRA=$(v input_lra):measured_thresh=$(v input_thresh):offset=$(v target_offset):linear=true"; }
mux() { ffmpeg -nostdin -v error -y -i $O/picture.mp4 -i $O/$1.wav -map 0:v -map 1:a -c:v copy -af "$2" -c:a aac -b:a 320k -ar 48000 -movflags +faststart $O/$3.mp4; }
mux film "$(norm $O/film.wav)" $NAME; mux effects "volume=${FX_DB:--5}dB" $NAME-no-music
