#!/usr/bin/env python3
"""Check a finished film: python3 check.py out/film.mp4   (inside the film folder, after sheet.js wrote assets/plan.json)
Length, frozen or black stretches, loudness, sound in step with the picture, and every cut on its planned frame. Exit 1 if something is wrong."""
import json, re, subprocess, sys
import numpy as np
V = sys.argv[1] if len(sys.argv) > 1 else 'out/film.mp4'; bad = []; song = json.load(open('assets/song.json')); plan = json.load(open('assets/plan.json'))
run = lambda *a: subprocess.run(['ffmpeg', '-nostdin', '-hide_banner', *a], capture_output=True)
v = np.frombuffer(run('-v', 'error', '-i', V, '-vf', 'scale=96:54,format=gray', '-f', 'rawvideo', '-').stdout, np.uint8).reshape(-1, 54, 96).astype(float)
print('frames', len(v), 'planned', song['frames']); len(v) == song['frames'] or bad.append('wrong length')
err = run('-i', V, '-vf', 'freezedetect=n=0.0003:d=0.25,blackdetect=d=0.05:pix_th=0.05', '-af', 'ebur128=peak=true', '-f', 'null', '-').stderr.decode()
print('frozen from:', re.findall(r'freeze_start: ([\d.]+)', err) or 'nowhere', '  black:', re.findall(r'black_start:([\d.]+) black_end:([\d.]+)', err) or 'nowhere', ' (look at these: fine only if meant)')
print('loudness', re.findall(r'I:\s+(-?[\d.]+|-inf) LUFS', err)[-1], 'LUFS   true peak', err.rsplit('Peak:', 1)[1].split()[0], 'dBFS')
S = lambda p: np.frombuffer(run('-v', 'error', '-i', p, '-vn', '-ac', '1', '-ar', '24000', '-f', 'f32le', '-').stdout, np.float32).astype(float)
a, b = S(V), S('assets/sound.wav')
if abs(b).max() > 1e-4:
    n = 1 << int(np.ceil(np.log2(len(a) + len(b)))); c = np.fft.irfft(np.fft.rfft(a, n) * np.conj(np.fft.rfft(b, n)), n); k = int(c.argmax()); k = k if k < n // 2 else k - n
    print(f'sound is {k / 24:.1f} ms off the picture'); abs(k / 24) < 9 or bad.append('sound out of step')
d = abs(np.diff(v, axis=0)).mean((1, 2))
for s in plan[1:]:
    f = s['frame']; near = d[max(0, f - 4):f + 3]; ok = f <= len(d) and d[f - 1] >= .5 * near.max() and d[f - 1] > .5
    print(f"  {'ok ' if ok else '?? '} {s['name']:<12} beat {s['beat']:<6} frame {f}" + ('' if ok else '  no clear cut here: look at it with sheet.js')); ok or bad.append('cut ' + s['name'])
print('PROBLEMS: ' + ', '.join(bad) if bad else 'ALL GOOD'); sys.exit(bool(bad))
