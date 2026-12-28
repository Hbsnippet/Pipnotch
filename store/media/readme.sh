#!/usr/bin/env bash
# README pictures (docs/readme/) from the finished Store pictures and trailer. Run ./render.sh pictures and trailer first.
set -e; cd "$(dirname "$0")"; IN=../out/media/out; OUT=../../docs/readme; mkdir -p $OUT
python3 - <<'PY'
from PIL import Image
for k, v in {'3-music': 'music', '4-agents': 'agents', '5-phone': 'phone', '6-clipboard': 'clipboard', '7-convert': 'convert', '8-themes': 'themes'}.items():
    Image.open(f'../out/media/out/pipnotch-{k}.png').convert('RGB').resize((1600, 900), Image.LANCZOS).save(f'../../docs/readme/{v}.webp', quality=86, method=6)
PY
# The loop at the top: Meet Pipnotch, music, agents (first three scenes of the trailer, no sound)
ffmpeg -nostdin -v error -y -ss 1.35 -t 18.2 -i $IN/pipnotch-trailer.mp4 -an -vf "fps=20,scale=1000:-2:flags=lanczos" -c:v libwebp_anim -quality 88 -compression_level 5 -loop 0 $OUT/demo.webp
