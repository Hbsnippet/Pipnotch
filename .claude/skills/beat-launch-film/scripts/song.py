#!/usr/bin/env python3
"""Find the beat of a song and cut it to the film.
  song.py look SONG                         tempo, the kicks, how loud each beat is, likely drops and quiet bars
  song.py cut SONG --drop SEC --lead BEATS --dur SEC [--size 1080x1920]     (run inside the film folder)
  song.py silent --bpm 120 --lead 4 --dur 8 [--size ...]                    a beat grid without a song
cut writes assets/sound.wav, assets/song.json, assets/bars.json, and the size and length in index.html.
It always takes ONE unbroken piece: joins cut sung words in half."""
import argparse, json, os, re, subprocess, sys, wave
import numpy as np
R, FPS = 48000, 60

def load(p):
    r = subprocess.run(['ffmpeg', '-v', 'error', '-i', p, '-vn', '-ac', '2', '-ar', str(R), '-f', 'f32le', '-'], capture_output=True)
    if r.returncode or not r.stdout: sys.exit(f'cannot read sound from {p}: {r.stderr.decode()[:300]}')
    return np.frombuffer(r.stdout, np.float32).reshape(-1, 2).astype(float)

def grid(x):
    """-> (seconds per beat, time of beat 0's attack, spread in s). One steady tempo is assumed; `look` prints how well it fits."""
    m = x[:len(x) // 2 * 2].mean(1).reshape(-1, 2).mean(1); r = R // 2; h, n = 96, 1024                  # 24 kHz, 4 ms steps
    w = np.hanning(n); M = np.lib.stride_tricks.sliding_window_view(m, n)[::h]
    S = np.concatenate([np.log1p(10 * np.abs(np.fft.rfft(M[i:i + 2000] * w))) for i in range(0, len(M), 2000)])
    d = np.maximum(0, np.diff(S, axis=0)).sum(1); d /= d.max(); T = (np.arange(len(d)) * h + n / 2) / r
    z = d - d.mean(); ac = np.fft.irfft(np.abs(np.fft.rfft(z, 2 * len(z))) ** 2)[:len(z)]; lag = np.arange(len(ac)) * h / r
    ok = (lag > 60 / 185) & (lag < 60 / 78); pref = np.exp(-.5 * (np.log2(np.maximum(lag, 1e-6) / .47) / .7) ** 2); b0 = lag[np.argmax(np.where(ok, ac * pref, -1e9))]
    wide3 = np.maximum.reduce([np.roll(d, -2), np.roll(d, -1), d, np.roll(d, 1), np.roll(d, 2)]); best = (-1, b0, 0.)
    for b in np.arange(b0 * .98, b0 * 1.02, b0 * .00025):
        c = np.arange(0, b, .004)[:, None] + np.arange(int((T[-1] - b) / b)) * b; v = np.interp(c, T, wide3).mean(1); q = int(v.argmax())
        if v[q] > best[0]: best = (v[q], b, c[q, 0])
    _, b, ph = best
    # A loud hi-hat can win over the kick: of the two halves of the beat, keep the one where the bass gets louder.
    F = np.fft.rfft(m); lo = np.fft.irfft(F * (np.fft.rfftfreq(len(m), 1 / r) < 130), len(m)) ** 2; cs = np.r_[0, np.cumsum(lo)]
    def thump(o): q = int(b / 2 * r); z = int(.02 * r); c = ((o + np.arange(int((T[-1] - 2 * b) / b)) * b + b / 2) * r).astype(int); c = c[c > q]; return np.mean(np.sqrt((cs[c + z + q // 2] - cs[c + z]) / q) - np.sqrt((cs[c - q // 4] - cs[c - q // 4 - q // 2]) / q))
    base = ph - b / 2
    if thump(base + b / 2) > thump(base) * 1.15 + 1e-4: ph = (ph + b / 2) % b
    # The grid is right to a few hundredths. Now find the true attack: the average jump in loudness around all beats, for a few tempos close by.
    m2 = x.mean(1); e = np.sqrt(np.add.reduceat(m2 ** 2, np.arange(0, len(m2) - 48, 48)) / 48 + 1e-9); e = np.log(e + .02 * e.max()); u = np.arange(-.06, .06, .001); best = (-9, b, ph, 0)
    j = np.convolve(e, np.r_[np.ones(8), -np.ones(8)] / 8, 'same')                                       # loudness of the next 8 ms against the last 8 ms, every 1 ms
    for bb in np.arange(b * .9985, b * 1.0015, b * .0001):
        g = ph + (b - bb) * 0 + np.arange(int((len(e) / 1000 - ph - .1) / bb)) * bb; mid = len(g) / 2 * (b - bb); g = g + mid; idx = np.clip(np.round((g[:, None] + u) * 1000).astype(int), 0, len(j) - 1); v = np.minimum(j[idx], .8).mean(0); v = np.convolve(v, np.ones(5) / 5, 'same'); q = int(v.argmax())
        if v[q] > best[0]: best = (v[q], bb, ph + mid + u[q], q)
    _, b, ph, _ = best; near = []
    for c in np.arange(ph, len(e) / 1000 - .1, b):
        i = int(round(c * 1000)); seg = j[max(0, i - 40):i + 40]; near.append((max(0, i - 40) + seg.argmax()) / 1000 - c)
    near = np.array(near); return float(b), float(ph % b), float(np.median(np.abs(near - np.median(near))))

def levels(x, b, ph):
    m = x.mean(1); F = np.fft.rfft(m); f = np.fft.rfftfreq(len(m), 1 / R); lo, hi = np.fft.irfft(F * (f < 120), len(m)), np.fft.irfft(F * ((f > 300) & (f < 4000)), len(m)); out = []
    for k in range(int((len(m) / R - ph) / b)):
        i, j = int((ph + k * b) * R), int((ph + (k + 1) * b) * R); out.append((ph + k * b, *(20 * np.log10(np.sqrt((z[i:j] ** 2).mean()) + 1e-5) for z in (lo, hi))))
    return np.array(out)

def look(a):
    x = load(a.song); b, ph, e = grid(x); L = levels(x, b, ph)
    print(f'length {len(x) / R:.2f} s   tempo {60 / b:.2f} BPM   one beat {b:.5f} s   first beat {ph:.4f} s   beats sit within {e * 1000:.0f} ms of a straight grid')
    if e > .015: print('! The beat is not steady (or was not found). Check it against the numbers below, or give --beat and --drop by hand.')
    top = np.percentile(L[:, 1], 80); quiet = L[:, 1] < top - 9
    print('beat  time   bass  voice/melody (dB; q = the bass is gone)')
    for k, (t, l, h) in enumerate(L): print(f'{k:4d} {t:7.3f} {l:6.0f} {h:6.0f} {"q" if quiet[k] else ""}')
    runs, k = [], 0
    while k < len(L):
        if quiet[k]:
            j = k
            while j < len(L) and quiet[j]: j += 1
            runs.append((k, j)); k = j
        else: k += 1
    print('quiet stretches (beats):', runs or 'none'); print('the bass comes back at:', [f'beat {j} = {L[j, 0]:.3f} s' for i, j in runs if j < len(L)] or 'no quiet stretch: pick the drop by ear or from a new section')

def page(dur, size):
    s = open('index.html').read(); w, h = size
    s = re.sub(r'data-duration="[\d.]+"', f'data-duration="{dur:.6f}"', s); s = re.sub(r'data-width="\d+" data-height="\d+"', f'data-width="{w}" data-height="{h}"', s)
    s = re.sub(r'window\.SIZE = \[\d+, \d+\]', f'window.SIZE = [{w}, {h}]', s); s = re.sub(r'<canvas id="screen" width="\d+" height="\d+"', f'<canvas id="screen" width="{w}" height="{h}"', s); open('index.html', 'w').write(s)

def bars(out, frames, n=4096, B=48):
    mono = np.pad(out.mean(1), (n // 2, n)); f = np.fft.rfftfreq(n, 1 / R); e = np.geomspace(60, 9000, B + 1); w = np.hanning(n)
    S = np.array([np.abs(np.fft.rfft(mono[int(k * R / FPS):][:n] * w)) for k in range(frames)]); i = np.searchsorted(f, e)
    V = 20 * np.log10(np.array([S[:, p:max(q, p + 1)].max(1) for p, q in zip(i, i[1:])]).T + 1e-6); lo, hi = np.percentile(V, 12, axis=0), np.percentile(V, 99, axis=0); V = np.clip((V - lo) / np.maximum(hi - lo, 1), 0, 1)
    for k in range(1, frames): V[k] = np.maximum(V[k], V[k - 1] - .07)      # fall slowly, like a real player
    return (V * 99).round().astype(int).tolist()

def cut(a, silent=False):
    if not os.path.exists('index.html'): sys.exit('run this inside the film folder (the copy of template/)')
    os.makedirs('assets', exist_ok=True); frames = round(a.dur * FPS); dur = frames / FPS; N = round(dur * R); t = np.arange(N) / R; size = tuple(map(int, a.size.split('x')))
    if silent: b = 60 / a.bpm; out = np.zeros((N, 2)); zero = a.lead * b; start = 0; gain = 0
    else:
        x = load(a.song); b, ph, e = grid(x); b = a.beat or b; drop = a.drop if a.exact else ph + round((a.drop - ph) / b) * b
        # The film may start a hair before a kick, never after it, so that the first frame is a hit.
        zero = round((a.lead * b + .008) * FPS) / FPS; start = drop - zero
        if start < 0: sys.exit(f'only {drop:.2f} s of song before the drop: use --lead {int(drop / b)} or less')
        i0 = round(start * R); out = x[i0:i0 + N].copy()
        if len(out) < N: sys.exit(f'the song ends {(N - len(out)) / R:.2f} s too early: use a shorter --dur, a bigger --lead or an earlier --drop')
        # Fade out before a kick that would be chopped by the end of the film.
        last = dur; k = (dur - zero) / b
        if (k % 1) * b < .30: last = zero + int(k) * b - .012
        out *= np.minimum(1, t / .004)[:, None]; out *= np.cos(np.clip((t - (last - .30)) / .30, 0, 1) * np.pi / 2)[:, None] ** 1.5
        # Only turned down, never squashed, until the true peak is safe for MP4 sound.
        m = subprocess.run(['ffmpeg', '-f', 'f32le', '-ar', str(R), '-ac', '2', '-i', '-', '-af', 'ebur128=peak=true', '-f', 'null', '-'], input=out.astype('<f4').tobytes(), capture_output=True).stderr.decode()
        gain = min(0, -1.8 - float(m.rsplit('Peak:', 1)[1].split()[0])); out *= 10 ** (gain / 20)
    with wave.open('assets/sound.wav', 'wb') as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(R); w.writeframes((np.clip(out, -1, 1) * 32767).round().astype('<i2').tobytes())
    json.dump({'beat': b, 'zero': zero, 'frames': frames, 'songStart': start}, open('assets/song.json', 'w')); json.dump(bars(out, frames), open('assets/bars.json', 'w'), separators=(',', ':')); page(dur, size)
    print(f'{dur:.3f} s, {frames} frames, {size[0]}x{size[1]}. Beat 0 is at {zero:.3f} s. The film runs from beat {-zero / b:.2f} to {(dur - zero) / b:.2f}, one beat = {b:.4f} s = {b * FPS:.1f} frames. Song from {start:.3f} s, {gain:.1f} dB.')

p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); s = p.add_subparsers(dest='do', required=True)
q = s.add_parser('look'); q.add_argument('song')
for n in ('cut', 'silent'):
    q = s.add_parser(n); q.add_argument('--lead', type=int, default=4, help='beats before beat 0'); q.add_argument('--dur', type=float, required=True); q.add_argument('--size', default='1920x1080')
    if n == 'cut': q.add_argument('song'); q.add_argument('--drop', type=float, required=True, help='second in the song that becomes beat 0 (moved to the nearest beat)'); q.add_argument('--beat', type=float, help='seconds per beat, if look got it wrong'); q.add_argument('--exact', action='store_true', help='use --drop as it is')
    else: q.add_argument('--bpm', type=float, default=120)
a = p.parse_args(); look(a) if a.do == 'look' else cut(a, a.do == 'silent')
