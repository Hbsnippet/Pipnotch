#!/usr/bin/env bash
# The finished film -> out/film.mp4. Needs node 22+, ffmpeg and a Chromium that Playwright/HyperFrames can find.
# About 25 s of rendering per second of film on 4 cores without a graphics card.
set -e; cd "$(dirname "$0")"; mkdir -p out
[ -f assets/sound.wav ] || { echo "No assets/sound.wav: run song.py cut (or silent) first"; exit 1; }
export HYPERFRAMES_NO_TELEMETRY=1 DO_NOT_TRACK=1   # HyperFrames sends usage notes unless told not to
npx -y hyperframes@0.10.75 render . --fps 60 --quality high --workers "${WORKERS:-4}" --no-browser-gpu -o out/raw.mp4
# Settings every site takes: H.264 High, bt709, AAC 48 kHz.
ffmpeg -nostdin -v error -y -i out/raw.mp4 -c:v libx264 -preset medium -crf 17 -maxrate 30M -bufsize 60M -profile:v high -pix_fmt yuv420p -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 320k -ar 48000 -movflags +faststart out/film.mp4
rm out/raw.mp4; ls -la out/film.mp4
