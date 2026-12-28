#!/usr/bin/env python3
"""Sound effects + final mix. Puts one layered sound on every visible hit and sets the loudness for the web.

Usage: python3 mix.py cues.json [out.wav] [music=.../music.wav]      (render.js writes <film>.cues.json next to the picture)
Cue: {t: film seconds, name, gain, pan}. gain above 0 is a multiplier (1 = as designed, .5 = half), 0 or less is dB. pan -1..1.
The attack of every sound sits exactly on t. Moving sounds are fitted to the picture by plan(): a whoosh peaks just after t,
a whip exactly on the cut, a riser/swell starts at t and peaks on the next hit.

Sources: Sonic Pi samples (CC0), Pixabay effects shipped with HyperFrames (Pixabay Content License: fine inside a video, not to be
re-shared as files, so they are read from $SFX_DIR and never copied into this repo), and numpy.
"""
import json, os, subprocess, sys
import numpy as np, soundfile as sf, pyloudnorm as pyln
from scipy.signal import butter, resample_poly, sosfilt, sosfiltfilt
from pedalboard import HighpassFilter, HighShelfFilter, LowpassFilter, Reverb
from music import CH, SR, BEAT, N, at as chord, fade, fx, hz, noise, pluck, smp, subdrop, sweep, db

HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../out/film/audio')
SFX = os.environ.get('SFX_DIR', os.path.join(os.path.dirname(os.path.abspath(__file__)), '../out/film/sfx'))
_p = {}

def pix(name, semis=0., a=0., b=None, hp=None, lp=None):
    """A Pixabay effect, seconds a..b, tuned. Peak 1."""
    if name not in _p: _p[name] = np.frombuffer(subprocess.run(['ffmpeg', '-v', 'error', '-i', f'{SFX}/{name}.mp3', '-f', 'f32le', '-ac', '2', '-ar', str(SR), '-'], check=True, capture_output=True).stdout, np.float32).reshape(-1, 2).T.astype(float)
    x = _p[name][:, int(a * SR):int(b * SR) if b else None]
    if semis: n = int(x.shape[1] / 2 ** (semis / 12)); x = np.stack([np.interp(np.linspace(0, x.shape[1] - 1, n), np.arange(x.shape[1]), c) for c in x])
    if hp: x = sosfilt(butter(3, hp, 'hp', fs=SR, output='sos'), x)
    if lp: x = sosfilt(butter(3, lp, 'lp', fs=SR, output='sos'), x)
    x = fade(x, 1, 15); return x / np.abs(x).max()

def onset(x, k=.25):
    """Sample index of the attack: first point that reaches k of the peak."""
    m = np.abs(x).max(0); return int(np.argmax(m >= k * m.max()))

def crest(x):
    """Sample index of the loudest moment (20 ms window), for sounds that swell."""
    e = np.convolve((x ** 2).sum(0), np.ones(960), 'same'); return int(np.argmax(e))

def layer(*parts):
    """parts = (sound, gain dB, 'on' | 'peak' | 'end' | sample index, shift ms). Lines their anchors up; returns (sound, anchor)."""
    parts = [(np.vstack([x, x]) if np.ndim(x) == 1 else x, *r) for x, *r in parts]
    P = [(x, g, {'on': onset, 'peak': crest, 'end': lambda y: y.shape[1]}[a](x) if isinstance(a, str) else a, int(ms * SR / 1000)) for x, g, a, ms in parts]
    A = max(a - s for _, _, a, s in P); L = max(A - a + s + x.shape[1] for x, _, a, s in P); y = np.zeros((2, L))
    for x, g, a, s in P: i = A - a + s; y[:, i:i + x.shape[1]] += x * db(g)
    return y, A

def air(sec, f0, f1, peak=.6, seed=1, q=1, power=2.2):
    """A pass of air: noise whose colour glides, loudest at `peak` of its length."""
    n = int(sec * SR); t = np.arange(n) / n; c = f0 * (f1 / f0) ** t; e = np.where(t < peak, (t / peak) ** power, np.clip((1 - t) / (1 - peak), 0, 1) ** power); y = fade(sweep(noise(n, seed), c, 'bp', q) * e, 2, 8); return y / np.abs(y).max()

def tone(f0, f1, sec, curve=1., wob=0., dec=6., harm=.0):
    """A short gliding tone (gulps, rubber)."""
    n = int(sec * SR); t = np.arange(n) / n; f = f0 * (f1 / f0) ** (t ** curve) * (1 + wob * np.sin(2 * np.pi * 23 * t * sec)); ph = 2 * np.pi * np.cumsum(f) / SR; x = np.sin(ph) + harm * np.sin(2 * ph) + harm * .5 * np.sin(3 * ph); return fade(np.tile(x * np.minimum(1, t * sec / .004) * np.exp(-t * dec), (2, 1)), .5, 10)

# ---- one recipe per name. i = how many of this name came before: pitch, sample and side change, so nothing repeats exactly.
V = lambda i, *a: a[i % len(a)]
NOW = [0.]                                              # beat of the cue being made: deep sounds take the root of the chord under them
def root(): r = CH[chord(NOW[0]) or ('Db' if 36 <= NOW[0] < 44 else 'Ab')][0]; return r if r > 33 else r + 12
cutoff = lambda x, sec: fade(x[:, :int(sec * SR)], 0, sec * 550)
KEY = [0, 2, 4, 7, 9, 12, 14, 16]                       # steps of the major pentatonic: tuned effects stay in the music's key (A flat)
R = dict(
    tab=lambda i: layer((pix('key-press', V(i, 0, 2, -1.5, 3)), -3, 'on', 0), (smp(V(i, 'bd_ada', 'elec_wood', 'drum_tom_mid_soft', 'elec_hollow_kick'), semis=V(i, 7, 0, 5, 2), length=V(i, .1, .065, .13, .12)), -5, 'on', 1), (pix('whoosh-short', V(i, 5, 7, 3, 9)), -9, 'peak', -28)),
    stop=lambda i: layer((smp('perc_impact2', length=.22, lp=3500), -2, 'on', 0), (smp('vinyl_backspin', length=.2, semis=4, hp=300), -8, 'on', 0), (smp('drum_tom_lo_hard', semis=-3, lp=900, length=.2), -4, 'on', 0)),
    psst=lambda i: layer((np.hstack([fade(noise(int(.012 * SR), 41), .3, 6) * .8, np.zeros((2, 700)), fade(sosfilt(butter(2, [5200, 11000], 'bp', fs=SR, output='sos'), noise(int(.17 * SR), 42)) * np.hanning(int(.17 * SR)) ** .6 * 1.6, 4, 40), np.zeros((2, 500)), fade(sosfilt(butter(2, [3500, 9000], 'bp', fs=SR, output='sos'), noise(int(.05 * SR), 43)) * 1.4, .5, 30)]), 0, 0, 0)),
    blink=lambda i: layer((smp('elec_plip', semis=V(i, 5, 7)), -4, 'on', 0), (smp('elec_plip', semis=V(i, 9, 12)), -8, 'on', 62)),
    whoosh=lambda i: layer((pix('whoosh-cinematic', V(i, 5, 8, 3), 1.9, 3.3, hp=260), 0, 'peak', 0), (air(.7, V(i, 500, 900), V(i, 5200, 2600), .62, 50 + i), -5, 'peak', 0)),
    whip=lambda i: layer((pix('whoosh', V(i, 0, 3)), 0, 'peak', 0), (smp('perc_swash', semis=V(i, -2, 1)), -4, 'peak', 0), (air(.34, 2600, 700, .5, 60 + i, 1, 1.6), -3, 'peak', 0)),
    riser=lambda i: layer((air(1.9, 400, 9000, .995, 70 + i, 1, 2.4), 0, 'end', 0), (tone(hz(56), hz(80), 1.9, 1.2, 0, -1.2, .4) * np.linspace(0, 1, int(1.9 * SR)) ** 2, -10, 'end', 0)),
    boom=lambda i: layer((cutoff(pix(V(i, 'impact-bass-1', 'impact-bass-2'), V(i, 0, 1), hp=70), .5), 0, 'on', 0), (subdrop(root(), .8), -4, 0, 0), (smp('perc_impact1', length=.6), -8, 'on', 0), (smp('drum_splash_soft', length=1.2), -13, 'on', 0)),
    pop=lambda i: layer((pix('pop', V(i, 0, 3, 5, 2, 7, 4)), 0, 'on', 0), (smp('elec_pop', semis=.27 + V(i, 0, 3, 5, 8, 7, 12)), -10, 'on', 0)),
    tick=lambda i: layer((smp(V(i, 'elec_tick', 'drum_cymbal_closed', 'elec_tick'), semis=V(i, 0, 2, 3), length=.05, hp=500), 0, 'on', 0), (smp('elec_twip', semis=V(i, 3, 5, 7), hp=1200), -12, 'on', 0)),
    click=lambda i: layer((pix(V(i, 'click', 'click-soft'), V(i, 0, 1, -1)), 0, 'on', 0), (smp('elec_soft_kick', semis=V(i, 0, 2)), -5, 'on', 0), (smp('elec_tick', semis=3), -10, 'on', 74)),
    gulp=lambda i: layer((tone(hz(44 + KEY[i % 5]), hz(63 + KEY[i % 5]), .16, .75, 0, 3.2, .25), 0, 0, 0), (smp('elec_blup', semis=2 + KEY[i % 5], length=.3), -7, 'on', 45), (pix('pop', -3 + i % 3), -10, 'on', 105)),
    stretch=lambda i: layer((tone(hz(V(i, 56, 60, 63)), hz(V(i, 75, 72, 80)), .30, 1.4, .02, 2.2, .5), -4, 0, 0), (air(.34, 700, 3800, .4, 80 + i), -6, 0, 0)),
    paper=lambda i: layer((rustle(V(i, .24, .19, .3), 90 + i), 0, 'on', 0), (air(.2, V(i, 1800, 2600), 5200, .35, 95 + i), -8, 'on', 0)),
    type=lambda i: layer((pix('key-press', V(i, 0, 1.5, -1, 2.5, .7, -2), hp=250), 0, 'on', 0)),
    thud=lambda i: layer((smp('drum_tom_lo_hard', semis=V(i, -2, -4, -3), lp=1800, length=.3), 0, 'on', 0), (smp('perc_door', length=.2, lp=2500, start=.105), -5, 'on', 0), (smp('elec_soft_kick', semis=-3), -3, 'on', 0)),
    clock=lambda i: layer((smp(V(i, 'elec_wood', 'elec_tick'), semis=V(i, 7, 0), length=.045, hp=400), 0, 'on', 0), (smp('drum_cymbal_pedal', length=.04, hp=5000), -12, 'on', 0)),
    shimmer=lambda i: layer(*[(pluck(m, .5, .35), -4 - k * .8, 0, k * 38) for k, m in enumerate([87, 92, 96, 99, 104] if i % 2 == 0 else [84, 87, 92, 96, 99])], (pix('sparkle', 0, hp=3000), -13, 'on', 0)),
    swell=lambda i: layer((np.vstack([smp('ambi_swoosh', semis=3)]), 0, 'peak', 0), (sum(pluck(m, 1.1, .4)[:, ::-1] for m in (68, 75, 80)), -9, 'end', 0), (air(.9, 300, 3600, .85, 100 + i), -5, 'peak', 0)),
    flick=lambda i: layer((air(V(i, .16, .13, .19), V(i, 1500, 2400, 1900), V(i, 6500, 5200, 7500), .45, 110 + i, 1, 1.5), 0, 'peak', 0), (smp('perc_snap2', semis=V(i, 5, 7, 3), hp=1500), -9, 'on', 0)),
)
# How loud: (over the music bed in dB, quietest it may get = level when the music is almost silent). Big = also pushes the music down for a moment.
LEVEL = dict(tab=(1, -21), stop=(3, -20), psst=(4, -27), blink=(0, -33), whoosh=(1, -25), whip=(2.5, -22), riser=(1, -24), boom=(4, -17), pop=(2, -27), tick=(-1, -32), click=(5, -21), gulp=(4.5, -22), stretch=(1, -26), paper=(3, -25), type=(0, -30), thud=(3, -22), clock=(1, -28), shimmer=(1, -27), swell=(0, -27), flick=(1, -29))
PEAK = .85 # tallest an effect may stand (the music peaks around .5-.7): short clicks would otherwise make the final limiter squash the beat they sit on
DUCK = dict(boom=3.5, click=2.5, gulp=2.5, stop=3, thud=2, whip=2, whoosh=1.5)

def rustle(sec, seed):
    """Paper: many tiny dry crackles in a papery band."""
    g = np.random.default_rng(seed); n = int(sec * SR); e = np.zeros(n)
    for _ in range(int(sec * 260)): p = int(g.beta(1.2, 2.2) * (n - 400)); m = int(g.integers(60, 380)); e[p:p + m] = np.maximum(e[p:p + m], g.random() ** 2 * np.exp(-np.arange(m) / (m * .3)))
    y = fade(sosfilt(butter(2, [1400, 9500], 'bp', fs=SR, output='sos'), noise(n, seed) * e), 1, 25); return y / np.abs(y).max()

def kweight(x):
    """Loudness-weighted signal (what the ear hears), for comparing an effect with the music under it."""
    m = pyln.Meter(SR); y = x.T.copy()
    for f in m._filters.values():
        for c in range(y.shape[1]): y[:, c] = f.apply_filter(y[:, c])
    return y.T

def loud(k, w):
    """Loudest short moment (w seconds) of an already weighted sound, dB."""
    n = max(1, int(w * SR)); e = np.concatenate([[0], np.cumsum((k ** 2).sum(0))]); n = min(n, len(e) - 1); return 10 * np.log10((e[n:] - e[:-n]).max() / n + 1e-12)

def truepeak(x): return np.abs(resample_poly(x, 4, 1, axis=1)).max()

def limit(x, ceil):
    """Look-ahead limiter working on the 4x oversampled peak, so nothing sticks out after encoding either."""
    pk = np.abs(resample_poly(x, 4, 1, axis=1)).max(0)[:x.shape[1] * 4].reshape(-1, 4).max(1); need = np.minimum(1, ceil / np.maximum(pk, 1e-9)); w = 240
    from scipy.ndimage import minimum_filter1d; g = minimum_filter1d(need, 2 * w + 1); rel = np.exp(-1 / (.09 * SR)); out = np.empty_like(g); v = 1.
    for i, k in enumerate(g): v = k if k < v else 1 - (1 - v) * rel if 1 - (1 - v) * rel < k else k; out[i] = v
    h = np.hanning(2 * w + 1); return x * np.convolve(np.pad(out, w, 'edge'), h / h.sum(), 'valid')

HITS = {'boom', 'click', 'thud', 'pop', 'stop', 'gulp'}
SEAMS = [b * BEAT / SR for b in (8, 16, 28, 36, 44.5, 52, 60)] # where one scene becomes the next (BRIEF.md)
def plan(cues):
    """Fit moving sounds to the picture: returns cues with 'peak' (when it is loudest) and 'from' (nothing sounds before this)."""
    cs = [dict(c) for c in sorted(cues, key=lambda c: c['t'])]; out = []
    for c in cs:
        n, t = c['name'], c['t']; nxt = [d['t'] for d in cs if d['name'] in HITS | {'whip', 'whoosh'} and t + .08 < d['t'] < t + 1.3]
        if n == 'whip': c['peak'] = min(SEAMS, key=lambda s: abs(s - t)); c['peak'] = c['peak'] if abs(c['peak'] - t) < .26 else t
        elif n == 'whoosh': tied = any(abs(d['t'] - t) < .02 and d['name'] in HITS for d in cs); c['peak'] = t + (.14 if tied else .05); c['from'] = t - (.005 if tied else .35) # after a click the air answers, it doesn't warn
        elif n == 'riser': c['from'] = t; c['peak'] = t + c['len'] if c.get('len') else 15.5 * BEAT / SR if 8 * BEAT / SR < t < 15.2 * BEAT / SR else t + 1.2
        elif n == 'swell': c['from'] = t - .03; c['peak'] = nxt[0] if nxt else t + .45
        if n in ('whip', 'whoosh') and out and any(d['name'] == n and abs(d['peak'] - c['peak']) < .2 for d in out[-6:]): continue
        out.append(c)
    return out

def build(cues, music):
    bed = sf.read(music, always_2d=True)[0].T[:, :N]; bed = np.pad(bed, ((0, 0), (0, N - bed.shape[1]))); kb = kweight(bed); e = np.concatenate([[0], np.cumsum((kb ** 2).sum(0))])
    dry, wet, duck, seen, log = np.zeros((2, N + SR * 3)), np.zeros((2, N + SR * 3)), np.zeros(N), {}, []; last = {}
    for c in plan(cues):
        name = c['name']; r = R.get(name)
        if r is None: print('unknown sound:', name, '-> pop', file=sys.stderr); name, r = 'pop', R['pop']
        i = seen.get(name, 0); seen[name] = i + 1; NOW[0] = c['t'] * SR / BEAT + .01; x, a = r(i); g = c.get('gain', 1); g = 20 * np.log10(g) if g > 0 else g; at = int(round(c.get('peak', c['t']) * SR))
        if 'from' in c: q = max(0, a - at + int(c['from'] * SR)); x = fade(x[:, q:], min(60, max(3, (a - q) / SR * 500)), 0); a -= q
        lo, hi = max(0, at - int(.05 * SR)), min(N, at + int(.35 * SR)); under = 10 * np.log10((e[hi] - e[lo]) / max(1, hi - lo) + 1e-12); over, floor = LEVEL[name]; want = max(floor, under + over) + g
        gap = c['t'] - last.get(name, -9); last[name] = c['t']; want -= 3 * max(0, 1 - gap / .25) # quick rows of the same sound step back a little
        k = db(want - loud(kweight(x), .09)); k = min(k, 1.35 * PEAK / np.abs(x).max()); pan = float(c.get('pan', 0)) * .8; p = (pan + 1) * np.pi / 4; x = PEAK * np.tanh(x * k / PEAK) * np.array([[np.cos(p)], [np.sin(p)]]) * 2 ** .5
        s = at - a; cut = max(0, -s); x = x[:, cut:]; s = max(0, s); m = min(x.shape[1], dry.shape[1] - s); dry[:, s:s + m] += x[:, :m]; wet[:, s:s + m] += x[:, :m] * (.5 if name in ('boom', 'thud', 'stop') else 1)
        if name in DUCK: q = np.arange(N) - at; w = (q > -240) & (q < int(.45 * SR)); d = DUCK[name] * min(1.2, db(g)); duck[w] = np.maximum(duck[w], d * np.where(q[w] < 0, 1 + q[w] / 240, np.exp(-q[w] / (.13 * SR))))
        log.append((c['t'], c['name'], round(want, 1), round(under, 1), s, a))
    room = fx(wet * .16, HighpassFilter(350), Reverb(.38, .5, 1, 0, 1), LowpassFilter(9000)); eff = (dry + room)[:, :N]; eff[:, -SR // 5:] *= np.linspace(1, 0, SR // 5)
    return bed * 10 ** (-duck / 20), eff, log

def main():
    a = [x for x in sys.argv[1:] if '=' not in x]; o = dict(x.split('=', 1) for x in sys.argv[1:] if '=' in x); cues = json.load(open(a[0])); out = a[1] if len(a) > 1 else OUT + '/final.wav'
    bed, eff, log = build(cues, o.get('music', OUT + '/music.wav')); y = bed + eff; meter = pyln.Meter(SR); target, ceil = float(o.get('lufs', -14)), db(float(o.get('tp', -1.5)) - .1)
    for _ in range(4): y = y * db(target - meter.integrated_loudness(y.T)); y = limit(y, ceil)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True); sf.write(out, y.T, SR, subtype='PCM_24')
    if o.get('stems'): sf.write(out[:-4] + '.sfx.wav', eff.T, SR, subtype='FLOAT'); sf.write(out[:-4] + '.bed.wav', bed.T, SR, subtype='FLOAT'); json.dump(log, open(out[:-4] + '.log.json', 'w'))
    print(out, f'{y.shape[1] / SR:.2f} s, {len(cues)} effects, {meter.integrated_loudness(y.T):.2f} LUFS, true peak {20 * np.log10(truepeak(y)):.2f} dBTP')

if __name__ == '__main__': main()
