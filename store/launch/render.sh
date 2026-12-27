#!/usr/bin/env bash
# The 18 s Pipnotch launch film -> store/out/launch/pipnotch-launch.mp4 (not in git). Needs node 22 + playwright, python3 + numpy + pillow, ffmpeg,
# and the owner's song at assets/music.mp4 (not in git: this repo is public and the song is not ours to give away).
#   ./render.sh          everything: pictures, sound, film (about 7 minutes on 4 cores)
#   ./render.sh assets   only the pictures and the sound (then look at frames with: node sheet.js out.jpg 0-1089/40)
set -e; cd "$(dirname "$0")"; mkdir -p assets/fonts assets/ui assets/win ../out/launch
cp ../../src/fonts/inter.woff2 assets/fonts/; cp ../../src/fonts/geist-mono-latin-500-normal.woff2 assets/fonts/geist-mono.woff2; cp ../../src/companions.js assets/
node cards.js
python3 -c "import glob; from PIL import Image
for f in glob.glob('assets/ui/*.png'): i=Image.open(f).convert('RGBA'); i.crop(i.split()[3].point(lambda v: 255*(v>200)).getbbox()).save(f)"   # cut each screen to the notch itself
node art/render-art.js; python3 music.py
[ "$1" = assets ] && exit
export HYPERFRAMES_NO_TELEMETRY=1 DO_NOT_TRACK=1   # HyperFrames sends usage notes unless told not to
npx -y hyperframes@0.10.75 render . --fps 60 --quality high --workers 4 --no-browser-gpu -o ../out/launch/film.mp4
# Smaller file with settings every site takes (H.264 High, bt709, AAC 48 kHz).
ffmpeg -nostdin -v error -y -i ../out/launch/film.mp4 -c:v libx264 -preset medium -crf 17 -maxrate 30M -bufsize 60M -profile:v high -pix_fmt yuv420p -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 320k -ar 48000 -movflags +faststart ../out/launch/pipnotch-launch.mp4
