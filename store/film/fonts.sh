#!/bin/bash
# Fetches the film's typeface (Roboto Flex, SIL Open Font License) and gsap (free "no charge" licence) into store/out/film/,
# plus sharp (picture maths for the motion blur) and ten Pixabay sound effects out of the hyperframes repo (allowed inside a video, never commit them).
set -e; cd "$(dirname "$0")"; O=../out/film; mkdir -p $O/fonts $O/gsap
U=$(curl -s -A "Mozilla/5.0 Chrome/143 Safari/537.36" "https://fonts.googleapis.com/css2?family=Roboto+Flex:opsz,wdth,wght@8..144,25..151,100..1000" | awk '/\/\* latin \*\//{f=1} f&&/src/{print}' | grep -o 'https[^)]*' | tail -1); curl -s -o $O/fonts/flex.woff2 "$U"
T=$(mktemp -d); (cd $T && npm pack --silent gsap@3.15.1 >/dev/null && tar xzf gsap-*.tgz); for f in gsap CustomEase MorphSVGPlugin DrawSVGPlugin MotionPathPlugin; do cp $T/package/dist/$f.min.js $O/gsap/; done; rm -r "$T"
npm install --silent --no-audit --no-fund --prefix $O sharp@0.35.6
[ -e $O/sfx ] || { T=$(mktemp -d); git clone -q --depth 1 --filter=blob:none --sparse https://github.com/heygen-com/hyperframes $T/h && git -C $T/h sparse-checkout set skills/media-use/audio/assets/sfx && cp -r $T/h/skills/media-use/audio/assets/sfx $O/sfx; rm -rf "$T"; }
