#!/usr/bin/env bash
# ./render.sh          both films (wide 1920x1080, tall 1080x1920), with and without music -> store/out/inside/
# ./render.sh sound    only new sound on the finished pictures.   Needs node + playwright, ffmpeg, python3 with numpy + scipy.
set -e; cd "$(dirname "$0")"; O=${OUT:-../out/inside}; mkdir -p "$O"; [ -f assets/shots.json ] || node shots.js > /dev/null
python3 sound.py "$O"; D=$(node film.js | grep -o '"dur":[0-9.]*' | cut -d: -f2)
if [ "$1" != sound ]; then for F in ${FORMATS:-wide tall}; do FORMAT=$F node render.js "$O/$F"
  ffmpeg -nostdin -v error -y -framerate 60 -i "$O/$F/%04d.jpg" -t "$D" -vf "scale=in_range=pc:out_range=tv:in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p" -c:v libx264 -preset medium -crf 18 -profile:v high -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv "$O/$F.mp4"; done; fi
loud() { M=$(ffmpeg -nostdin -hide_banner -i "$O/$1.wav" -af loudnorm=I=$2:TP=-1.5:print_format=json -f null - 2>&1 | grep -A12 '^{'); v() { echo "$M" | grep "\"$1\"" | cut -d'"' -f4; }; echo "loudnorm=I=$2:TP=-1.5:LRA=11:measured_I=$(v input_i):measured_TP=$(v input_tp):measured_LRA=$(v input_lra):measured_thresh=$(v input_thresh):offset=$(v target_offset):linear=true"; }
A=$(loud film -14); B=$(loud effects -22)
mux() { ffmpeg -nostdin -v error -y -i "$O/$1.mp4" -i "$O/$2.wav" -map 0:v -map 1:a -c:v copy -af "$3" -c:a aac -b:a 320k -ar 48000 -shortest -movflags +faststart "$O/$4.mp4"; }
for F in ${FORMATS:-wide tall}; do mux $F film "$A" pipnotch-launch-v3-$F; mux $F effects "$B" pipnotch-launch-v3-$F-no-music; done
