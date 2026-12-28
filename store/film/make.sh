#!/bin/bash
# Builds the launch film: store/out/film/pipnotch-film.mp4. Needs node + playwright, ffmpeg, python3 (numpy scipy soundfile pedalboard),
# apt: sonic-pi-samples fluid-soundfont-gm fluidsynth. Usage: ./make.sh [draft] [scene...]   (draft = half size, no motion blur, 30 fps)
set -e; cd "$(dirname "$0")"; O=../out/film; mkdir -p $O/ui $O/fonts $O/gsap $O/audio
[ -d $O/node_modules/sharp ] && [ -f $O/fonts/flex.woff2 ] || ./fonts.sh; [ -f $O/ui/sizes.json ] || node freeze.js
SC="tabs meet music files agent phone montage end"; V=picture; OPT=; [ "$1" = draft ] && { V=draft; OPT="scale=.5 blur=0 fps=30"; shift; }
mkdir -p $O/$V; for s in ${*:-$SC}; do node render.js $O/$V/$s.mp4 scene=$s $OPT; done # ./make.sh music files = only render these again, keep the rest
python3 - $O/$V $SC <<'PY'
import json, sys
d, *sc = sys.argv[1:]; open(d + '/list.txt', 'w').write(''.join(f"file '{s}.mp4'\n" for s in sc)); json.dump(sorted(sum((json.load(open(f'{d}/{s}.cues.json')) for s in sc), []), key=lambda c: c['t']), open(d + '/all.cues.json', 'w'), indent=1)
PY
ffmpeg -nostdin -v error -y -f concat -safe 0 -i $O/$V/list.txt -c copy $O/$V.mp4
[ -f $O/audio/music.wav ] || python3 music.py; python3 mix.py $O/$V/all.cues.json $O/audio/final.wav
# What Partner Center asks for: H.264 High, 2 B-frames, closed GOP, bt709, AAC 48 kHz stereo.
ffmpeg -nostdin -v error -y -i $O/$V.mp4 -i $O/audio/final.wav -map 0:v -map 1:a -c:v libx264 -preset slow -crf 13 -profile:v high -bf 2 -flags +cgop -g 30 -pix_fmt yuv420p -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 384k -ar 48000 -ac 2 -movflags +faststart -shortest $O/pipnotch-film$([ $V = draft ] && echo -draft).mp4
