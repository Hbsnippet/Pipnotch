#!/usr/bin/env python3
"""The film's own track: 69 beats at 128.57 BPM (1 beat = 28 frames = 22400 samples), A-flat major, 32.2 s.

Real recordings do the drums (Sonic Pi samples, all CC0: apt install sonic-pi-samples), a sampled piano/marimba/guitar/bass
plays the parts (FluidR3 GM, MIT: apt install fluidsynth fluid-soundfont-gm), numpy adds synth bass, saw chords, plucks, risers.
The whole tune hangs on one 1-bar motif (MOTIF): hinted at "psst", played in both drops, and on a bell at the end.

Usage: python3 music.py [outdir]   ->  <outdir>/music.wav (+ stems/ for checking). Needs: numpy scipy soundfile pedalboard
"""
import os, struct, subprocess, sys, tempfile
import numpy as np, soundfile as sf
from math import gcd
from scipy.signal import butter, lfilter, resample_poly, sosfilt, sosfiltfilt
from pedalboard import Chorus, Compressor, Distortion, Gain, HighpassFilter, HighShelfFilter, Limiter, LowpassFilter, LowShelfFilter, Pedalboard, PeakFilter, Reverb

SR, BEAT, BEATS = 48000, 22400, 69
N = BEAT * BEATS
SP = os.environ.get('SONIC_PI_SAMPLES', '/usr/share/sonic-pi/samples')
SF2 = os.environ.get('SOUNDFONT', '/usr/share/sounds/sf2/FluidR3_GM.sf2')
rng = np.random.default_rng(7)
B = lambda b: int(round(b * BEAT))                      # beat -> sample
hz = lambda m: 440 * 2 ** ((m - 69) / 12)
db = lambda d: 10 ** (d / 20)
buf = lambda: np.zeros((2, N + SR * 4))                 # a little room for tails; cut at the end of the film


# ---------- helpers ----------
def add(b, x, beat, gain=0., pan=0., ms=0.):
    """Put a mono or stereo sound on the grid. gain in dB, pan -1..1 (equal power)."""
    x = np.atleast_2d(x); x = np.vstack([x, x]) if len(x) == 1 else x
    i = B(beat) + int(ms * SR / 1000); s = max(0, -i); i = max(0, i); n = min(x.shape[1] - s, b.shape[1] - i)
    if n <= 0: return
    a = (pan + 1) * np.pi / 4; b[:, i:i + n] += x[:, s:s + n] * db(gain) * np.array([[np.cos(a)], [np.sin(a)]]) * 2 ** .5

def fade(x, a=.5, r=8):
    """Short fades so no sound starts or ends with a click (ms)."""
    x = x.copy(); n, m = int(a * SR / 1000), min(int(r * SR / 1000), x.shape[-1])
    if n: x[..., :n] *= np.linspace(0, 1, n)
    if m: x[..., -m:] *= np.linspace(1, 0, m) ** 1.5
    return x

_c = {}
def smp(name, semis=0., length=None, hp=None, lp=None, rev=False, start=0.):
    """A Sonic Pi sample at 48 kHz, tuned, its first real attack moved to sample 0, peak 1."""
    k = (name, semis, length, hp, lp, rev, start)
    if k in _c: return _c[k]
    x, sr = sf.read(f'{SP}/{name}.flac', always_2d=True); x = x.T; f = round(sr * 2 ** (semis / 12)); g = gcd(SR, f)
    x = resample_poly(x, SR // g, f // g, axis=1) if f // g < 4000 else np.stack([np.interp(np.arange(int(x.shape[1] * SR / f)) * f / SR, np.arange(x.shape[1]), c) for c in x])
    m = np.abs(x).max(0); x = x[:, max(0, np.argmax(m > .08 * m.max()) - 12) + int(start * SR):]
    if start: x = fade(x, 1.5, 0)
    if length: x = x[:, :int(length * SR)]
    if hp: x = sosfilt(butter(4, hp, 'hp', fs=SR, output='sos'), x)
    if lp: x = sosfilt(butter(4, lp, 'lp', fs=SR, output='sos'), x)
    x = fade(x, 0, 12 if length is None else min(60, length * 400)); x = x / np.abs(x).max()
    if rev: x = x[:, ::-1]
    _c[k] = x; return x

def sweep(x, cut, kind='lp', q=2, block=128):
    """Filter whose cutoff moves (cut = one value per sample)."""
    y = np.zeros_like(x); z = None
    for i in range(0, x.shape[1], block):
        c = float(np.clip(cut[min(i, len(cut) - 1)], 25, 20000)); s = butter(q, [c * .75, min(c * 1.33, 22000)] if kind == 'bp' else c, kind, fs=SR, output='sos')
        if z is None: z = np.zeros((s.shape[0], x.shape[0], 2))
        y[:, i:i + block], z = sosfilt(s, x[:, i:i + block], axis=1, zi=z)
    return y

def fx(x, *p): return Pedalboard(list(p))(x.astype(np.float32), SR).astype(np.float64)

def ramp(points):
    """Automation line from [(beat, value), ...]; one value per sample."""
    return np.interp(np.arange(N + SR * 4) / BEAT, [p[0] for p in points], [p[1] for p in points])

def midi(prog, notes, name=''):
    """Play notes [(beat, length in beats, midi note, velocity)] on the sound font; one dry stereo stem."""
    ev = []; T = 960
    for b, l, n, v in notes: ev += [(round(b * T), 1, n, int(v)), (round((b + l) * T) - 2, 0, n, 0)]
    vl = lambda n: bytes([*( [0x80 | (n >> s) & 127 for s in (21, 14, 7) if n >> s] ), n & 127]); t = 0
    d = vl(0) + b'\xff\x51\x03' + (466667).to_bytes(3, 'big') + vl(0) + bytes([0xC0, prog])
    for e in sorted(ev): d += vl(e[0] - t) + bytes([0x90, e[2], e[3]]); t = e[0]
    d += vl(T * 4) + b'\xff\x2f\x00'
    with tempfile.TemporaryDirectory() as td:
        open(td + '/a.mid', 'wb').write(b'MThd' + struct.pack('>IHHH', 6, 0, 1, T) + b'MTrk' + struct.pack('>I', len(d)) + d)
        subprocess.run(['fluidsynth', '-ni', '-q', '-R', '0', '-C', '0', '-g', '0.6', '-r', str(SR), '-O', 'float', '-T', 'wav', '-F', td + '/a.wav', SF2, td + '/a.mid'], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        x = sf.read(td + '/a.wav', always_2d=True)[0].T
    i = B(min(e[0] for e in notes)); m = np.abs(x[:, i:i + 2880]).max(0); m = np.convolve(m, np.ones(24) / 24, 'same'); late = min(int(np.argmax(m > .2 * m.max())), 600) # recorded attacks start a few ms late: pull the part forward
    x = x[:, late:]; b = buf(); n = min(b.shape[1], x.shape[1]); b[:, :n] = x[:, :n]; return b


# ---------- harmony ----------
# Voicings (midi). Everything sits in A-flat major; the motif is pentatonic, so it fits over all of them.
CH = {'Db': (37, [60, 63, 65, 68, 72]), 'Eb': (39, [58, 61, 65, 67, 72]), 'Cm': (36, [58, 63, 65, 67, 70]), 'Fm': (41, [60, 63, 67, 68, 72]),
      'Bbm': (34, [61, 65, 68, 72, 73]), 'Ebs': (39, [61, 65, 68, 70, 73]), 'Ab': (32, [60, 63, 67, 70, 75]), 'DbA': (32, [61, 63, 65, 68, 72]), 'Ab9': (32, [60, 63, 68, 70, 75])}
SONG = [(8, 4, 'Bbm'), (12, 3.5, 'Ebs'), (16, 2, 'Db'), (18, 2, 'Eb'), (20, 2, 'Cm'), (22, 2, 'Fm'), (24, 2, 'Db'), (26, 2, 'Eb'), (28, 2, 'Cm'), (30, 2, 'Fm'), (32, 2, 'Bbm'), (34, 2, 'Ebs'),
        (44, 2, 'Db'), (46, 2, 'Eb'), (48, 2, 'Cm'), (50, 2, 'Fm'), (52, 2, 'Db'), (54, 2, 'Eb'), (56, 2, 'Bbm'), (58, 2, 'Ebs')]
at = lambda b: next((c for s, l, c in SONG if s <= b < s + l), None)
# The motif: (16th step, note). Three quick rising notes ("pip-pip-PIP"), an answer from the top.
MOTIF = [(0, 75), (2, 77), (3, 80), (6, 77), (8, 84), (10, 82), (11, 80), (14, 77)]
TURN = [(0, 75), (2, 77), (3, 80), (6, 82), (8, 84), (10, 87), (11, 84), (14, 82)]


# ---------- synth voices ----------
def pluck(m, l=.5, bright=1., det=4):
    """Bright start that closes fast, like a filtered saw pluck, built from sine partials (no aliasing)."""
    n = int((l + .25) * SR); t = np.arange(n) / SR; out = np.zeros((2, n))
    for ch, d in ((0, -det), (1, det)):
        f = hz(m + d / 100)
        for k in range(1, min(28, int(15000 / f)) + 1): out[ch] += np.sin(2 * np.pi * f * k * t + k * .7 + ch * .3) / k ** .95 * np.exp(-t * (3.2 + 2.6 * (k - 1) / bright))
    e = np.minimum(1, t / .0012) * np.where(t < l, 1, np.exp(-(t - l) * 22)); return fade(out * e * .5)

def saws(m, n, voices=7, spread=14, hmax=15000):
    """Detuned saw stack for one note (band limited with a per-note wavetable)."""
    f = hz(m); K = max(1, int(hmax / f)); p = np.arange(4096) / 4096; tab = sum(np.sin(2 * np.pi * k * p) / k for k in range(1, K + 1)); tab = np.append(tab, tab[0]); out = np.zeros((2, n)); t = np.arange(n) / SR
    for i in range(voices):
        d = (i / (voices - 1) * 2 - 1); ph = (t * f * 2 ** (d * spread / 1200) + rng.random()) % 1 * 4096; j = ph.astype(int); s = tab[j] + (tab[j + 1] - tab[j]) * (ph - j); a = (d * (.85 if i % 2 else -.85) + 1) * np.pi / 4; out += s * np.array([[np.cos(a)], [np.sin(a)]])
    return out / voices ** .5 * .35

def bass(m, l, drive=1.):
    """Round synth bass: sine floor + a few quickly closing harmonics."""
    n = int((l + .06) * SR); t = np.arange(n) / SR; f = hz(m); x = np.sin(2 * np.pi * f * t) * 1.
    for k in range(2, 16): x += np.sin(2 * np.pi * f * k * t) / k * .95 * np.exp(-t * (4 + 1.7 * k)) * drive
    e = np.minimum(1, t / .003) * np.where(t < l, 1 - .25 * np.minimum(1, t / .5), .75 * np.exp(-(t - l) * 70)); return fade(np.tanh(x * e * 1.3) * .62, 0, 10)

def subdrop(m, l=1.6, top=2.2):
    """The floor falling away under a drop: a sine that lands on the root."""
    t = np.arange(int(l * SR)) / SR; f = hz(m) * (1 + top * np.exp(-t * 14)); return fade(np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 2.4), 1, 60)

def noise(n, seed=3): return np.random.default_rng(seed).standard_normal((2, n)) * .2


# ---------- the arrangement ----------
def arrange():
    S = {k: buf() for k in 'kick drums tops hits bass chords pads motif lead air'.split()}; K = []
    kick = np.zeros((2, int(.42 * SR))); a = smp('bd_klub'); kick[:, :min(a.shape[1], kick.shape[1])] += a[:, :kick.shape[1]] * .95; c = smp('bd_haus', hp=140); kick[:, :c.shape[1]] += c * .5; c = smp('bd_tek', length=.05, hp=1200); kick[:, :c.shape[1]] += c * .22; kick = fade(np.tanh(kick * 1.25) * np.interp(np.arange(kick.shape[1]) / SR, [0, .10, .30, .42], [1, .92, .18, 0]), 0, 30)
    clap = np.zeros((2, int(.32 * SR)))
    for nm, g, d, h in (('perc_snap', .75, 0, 500), ('perc_snap2', .5, 9, 700), ('sn_dub', .55, 0, 220), ('sn_dolf', .33, 0, 900)): c = smp(nm, hp=h, length=.28); i = int(d * SR / 1000); m = min(c.shape[1], clap.shape[1] - i); clap[:, i:i + m] += c[:, :m] * g
    clap = fade(clap, 0, 40)
    def K4(b, g=0.): add(S['kick'], kick, b, g); K.append((b, db(g)))

    # -- 0-5: windows. Each hit is hard, dry and cut off, each in another colour of the chord, so it sounds like zapping through apps.
    hits = [(0, 'Db', 0), (1, 'Eb', 0), (2, 'Cm', 0), (3, 'Fm', 0), (3.5, 'Fm', 0), (4, 'Db', 5)] + [(4.2 + .8 * (k / 8) ** (1 / 2.3), 'Db', 5 + k) for k in range(1, 8)] # the last seven run away, like the windows (scenes/10-tabs.js)
    for i, (b, c, up) in enumerate(hits):
        l = .20 if b < 3 else .13 if b <= 4 else .035; k5 = l < .1; n = int(l * SR); st = sum(saws(m + (up if up in (0, 12) else 0), n, 5, 11) for m in CH[c][1][:4]) * .8; t = np.arange(n) / SR
        st = sweep(st, 700 + (5200 + 700 * i) * np.exp(-t * (9 + i))); add(S['hits'], fade(st, 1, 6), b, -8 - k5 * 4)
        add(S['hits'], smp('perc_door', length=l * .8, semis=i * .7, start=.105), b, -10 - k5 * 5, (-.3, .3)[i % 2]); add(S['hits'], smp(('sn_dolf', 'drum_tom_lo_hard', 'sn_zome', 'drum_tom_mid_hard')[i % 4], length=min(.13, l)), b, -8 - k5 * 4)
        add(S['hits'], smp('elec_flip', semis=i), b, -9, (.4, -.4)[i % 2]); m = int(l * SR); add(S['kick'], kick[:, :m] * np.linspace(1, 0, m) ** .7, b, -1 - k5 * 6); add(S['bass'], bass(CH[c][0] + (12 if k5 else 0), l * .8), b, -6 - k5 * 3)
    # -- 5-8: stop. Two tiny motif notes ("psst"), then everything breathes in upwards.
    for b, m, g in ((5.5, 89, -15), (5.75, 92, -13)): add(S['motif'], pluck(m, .12, .6), b, g, .15)
    n = B(2); t = np.arange(n) / n; up = sweep(noise(n, 11), 250 * 2 ** (t * 5.4), 'bp', 1); add(S['air'], fade(up * t ** 2.2, 5, 25), 6, 0)
    rv = sum(saws(m, B(1.5), 7, 16) for m in CH['Bbm'][1]) * np.exp(-np.arange(B(1.5)) / SR * 4); rv = fx(np.pad(rv, ((0, 0), (0, SR))), LowpassFilter(3800), Reverb(.85, .3, 1, 0, 1))[:, ::-1]; add(S['pads'], fade(rv[:, -B(2):] * np.linspace(0, 1, B(2)) ** 2, 5, 12), 6, -5)
    add(S['drums'], smp('drum_splash_soft', rev=True, length=.8), 8 - .8 * SR / BEAT, -12)

    # -- 8-15.5: the build. Chords open up like a curtain, claps get closer together.
    for b in np.arange(8, 14): K4(b, -7 + (b - 8) * .5)
    for b in [9, 11, 13, 14, 14.5, 15, 15.25]: add(S['drums'], clap, b, -11 + (b - 9) * .8, .05)
    for i, b in enumerate(np.arange(12, 15.5, .25)): add(S['tops'], smp('drum_snare_soft', hp=300, semis=i * .35), b, -21 + i * .75, (-.2, .2)[i % 2])
    for b in np.arange(8.5, 15.5, 1): add(S['tops'], smp('drum_cymbal_open', length=.11), b, -19 + (b - 8) * .6, .1)
    for b0 in (8, 10, 12, 13, 14, 14.75): # the three-note call, closer and closer
        for s, m in MOTIF[:3]: add(S['motif'], pluck(m, .16, .5 + (b0 - 8) * .12), b0 + s / 4, -13 + (b0 - 8) * .7, (-.25, .1, .3)[s % 3])
    for s, l, c in SONG[:2]:
        for m in CH[c][1]: add(S['pads'], fade(saws(m, B(l), 7, 15), 12, 12), s, -13)
        for x in np.arange(s, s + l, .5): add(S['bass'], bass(CH['Ebs'][0], .15), x, -11)
    n = B(3.5); t = np.arange(n) / n; r = sweep(noise(n, 5), 500 * 2 ** (t * 4.6), 'hp', 2) * t ** 1.8; f = hz(63) * 2 ** (t * 2); r += np.sin(2 * np.pi * np.cumsum(f) / SR) * t ** 2.5 * .10; add(S['air'], fade(r, 5, 6), 12, -3.5)
    add(S['drums'], smp('drum_cymbal_hard', rev=True, length=1.1), 15.5 - 1.1 * SR / BEAT, -13)

    # -- the groove (both drops share it) --
    def groove(a, z, lvl):
        """lvl 1 = first drop, 0 = lighter variation, 2 = second drop, 3 = the dense end"""
        for b in np.arange(a, z): K4(b)
        for b in np.arange(a + 1, z, 2): add(S['drums'], clap, b, -4.5)
        for i, b in enumerate(np.arange(a, z, .25)):
            s = i % 4; v = (-19, -23.5, -99, -21)[s] + (2.5 if lvl >= 2 else 0) + (0 if lvl else -1) + rng.uniform(-1, 1)
            if v > -60: add(S['tops'], smp('drum_cymbal_closed', length=(.05, .035, .05, .045)[s], semis=rng.uniform(-.4, .4), hp=5000), b, v, (.28, -.3)[i % 2])
        for b in np.arange(a + .5, z): add(S['tops'], smp('drum_cymbal_open', length=.16, hp=4000), b, -12.5 if lvl else -15, .06)
        if lvl != 0: # a real drummer under the machine: a break cut in 16ths and put back on the grid, only its top end
            x = smp('loop_breakbeat', hp=900); q = x.shape[1] / 16; m = int(q) + 300
            for i, b in enumerate(np.arange(a, z, .25)): j = int((i % 16) * q); g = x[:, j:j + m]; add(S['tops'], fade(g, 1.5, 6), b, (-13, -11, -10)[lvl - 1])
        for s, l, c in SONG:
            if not a <= s < z: continue
            r, v = CH[c]; hi = r + 12
            for st, m, ln in ((2, r, .34), (3.5, hi, .12), (6, r, .30), (7, hi if lvl else r + 7, .16)): add(S['bass'], bass(m if m >= 34 else m + 12, ln * BEAT / SR, 1.15 if lvl >= 2 else .95), s + st / 4, -4.5)
            for st, ln, g in ((0, .55, 0), (3, .4, -1.5), (6, .42, -.5)) + (((7, .2, -4),) if lvl == 3 else ()):
                n = int(ln * BEAT) + 600; t = np.arange(n) / SR; x = sum(saws(m, n, 7, 13) * .7 for m in v + ([v[-1] + 12] if lvl >= 2 else [])); x = sweep(x, (1700 if lvl else 800) + (9500 if lvl else 3600) * np.exp(-t * 7)); add(S['chords'], fade(x, 2, 14), s + st / 4, (-7 if lvl else -13) + g)
            if lvl >= 2:
                for m in v[1:]: add(S['pads'], fade(saws(m + 12, B(l), 7, 18), 25, 30), s, -24)
    groove(16, 28, 1); groove(28, 36, 0); groove(44, 52, 2); groove(52, 60, 3)
    crash = smp('drum_splash_hard'); big = smp('drum_cymbal_hard')
    for b, g in ((16, -9), (28, -14), (44, -8), (52, -10), (56, -13), (60, -7)): add(S['drums'], crash, b, g, .2); add(S['drums'], big, b, g - 3, -.25)
    for b, m, g in ((16, 37, -3), (36, 37, -4), (44, 37, -2), (60, 32, -2.5)): add(S['bass'], subdrop(m if m > 33 else m + 12, 1.1 if b in (16, 44) else 2.2), b, g)
    # fills: toms into 28, claps into 36, snare 16ths into 52 and 60
    for i, b in enumerate((27, 27.25, 27.5, 27.75)): add(S['drums'], smp(('drum_tom_hi_hard', 'drum_tom_hi_hard', 'drum_tom_mid_hard', 'drum_tom_lo_hard')[i]), b, -10, (-.4, -.1, .2, .4)[i])
    for i, b in enumerate((35, 35.25, 35.5, 35.75)): add(S['drums'], clap, b, -9 + i * .8)
    for a in (51, 59):
        for i in range(4): add(S['drums'], smp('drum_snare_hard', hp=180, semis=i * .6), a + i / 4, -12 + i * 1.5, (-.15, .15)[i % 2])
    for i, b in enumerate(np.arange(55, 56, .25)): add(S['drums'], smp(('drum_tom_hi_hard', 'drum_tom_mid_hard', 'drum_tom_mid_hard', 'drum_tom_lo_hard')[i]), b, -10, (-.4, -.1, .2, .4)[i])

    # -- melody --
    def play(b0, notes, g, bright=1., oct=0, st='motif', l=.24):
        for i, (s, m) in enumerate(notes): add(S[st], pluck(m + oct, l, bright), b0 + s / 4, g + (1.2 if s in (0, 3, 8) else 0), (-.22, .22)[i % 2])
    for b, nt in ((16, MOTIF), (20, TURN), (24, MOTIF)): play(b, nt, -9.5)
    for b, nt in ((44, MOTIF), (48, TURN), (52, MOTIF), (56, TURN)): play(b, nt, -9, 1.35); play(b, nt, -18, 1.1, 12)
    for b, nt in ((44, MOTIF), (48, TURN), (52, MOTIF), (56, TURN)): # second drop: a singing saw lead doubles the motif
        for i, (s, m) in enumerate(nt): nx = nt[i + 1][0] if i + 1 < len(nt) else 16; n = int((nx - s) / 4 * BEAT * .92); x = saws(m, n + 900, 5, 9); t = np.arange(x.shape[1]) / SR; x = sweep(x, 1500 + 5200 * np.exp(-t * 5)); add(S['lead'], fade(x, 3, 22), b + s / 4, -16.5)
    # 52-60: running 16ths underneath
    for i, b in enumerate(np.arange(52, 60, .25)): v = [68, 72, 75, 80, 84, 80, 75, 72]; add(S['lead'], pluck(v[i % 8] + (12 if i % 16 > 11 else 0), .09, .8), b, -20, np.sin(i * .8) * .6)

    # -- played parts from the sound font --
    ep, mar, gtr, fb, bell, str_ = [], [], [], [], [], []
    for s, l, c in SONG:
        r, v = CH[c]
        if s >= 16:
            for st, ln, q in ((0, .7, 86), (3, .45, 74), (6, .45, 80)): ep += [(s + st / 4, ln, m, q) for m in v[:4]]
            for st, q in ((2, 58), (3, 40), (5, 52), (7, 62)): gtr += [(s + st / 4, .13, m + 12, q) for m in v[1:4]]
            for st, m, ln in ((2, r, .3), (3.5, r + 12, .12), (6, r, .28), (7, r + 12, .16)): fb.append((s + st / 4, ln, m, 100))
        else: ep += [(s + x, .95, m, 52 + 5 * (s + x - 8)) for x in np.arange(0, l, 1) for m in v[:4]]
    for b, nt in ((16, MOTIF), (20, TURN), (24, MOTIF), (44, MOTIF), (48, TURN), (52, MOTIF), (56, TURN)): mar += [(b + s / 4, .4, m, 104 if s in (0, 3, 8) else 88) for s, m in nt]
    # 28-36: the answer. Same rhythm turned round, lower, played on marimba only.
    for b, nt in ((28, [(0, 72), (3, 75), (4, 77), (6, 80), (10, 79), (12, 77), (14, 75)]), (32, [(0, 73), (3, 77), (4, 80), (6, 84), (10, 82), (12, 80), (14, 77)])): mar += [(b + s / 4, .4, m, 100 if s in (0, 4, 6) else 84) for s, m in nt]; play(b, nt, -15, .5)
    # 36-44: waiting. The motif slows down to single notes over a low floor; the last one stays open.
    slow = [(36.5, 75, 62), (37.5, 77, 58), (38, 80, 66), (40, 75, 56), (41, 77, 54), (41.5, 82, 62)]; ep += [(b, 1.6, m, v) for b, m, v in slow]; ep += [(36, 3.6, m, 44) for m in (56, 60, 65)] + [(40, 2.6, m, 42) for m in (55, 61, 65)]
    # 60-69: home. Big A-flat, one sigh over D-flat, then the motif on a bell.
    ep += [(60, 2, m, 104) for m in CH['Ab'][1]] + [(62, 1.9, m, 72) for m in CH['DbA'][1]] + [(64, 4, m, 78) for m in CH['Ab9'][1]] + [(60, 2, 44, 90), (64, 4, 44, 76)]
    str_ += [(60, 2, m, 92) for m in (56, 63, 72, 75)] + [(62, 2, m, 74) for m in (56, 65, 73, 77)] + [(64, 3.2, m, 76) for m in (56, 63, 70, 72)]
    bell += [(64 + s / 4 * (1 if s < 8 else 1), 1.6, m + 12, 92 if s in (0, 3, 8) else 76) for s, m in MOTIF[:4]] + [(66, 2.8, 96, 84)]
    P = {n: midi(p, x) for n, p, x in (('ep', 4, ep), ('mar', 12, mar), ('gtr', 28, gtr), ('fb', 33, fb), ('bell', 9, bell), ('cel', 8, bell), ('str', 48, str_), ('cel2', 11, [(b, .8, m, 60) for b, m, _ in slow[:3]]))}
    S['ep'] = fx(P['ep'] * 3.1, HighpassFilter(120), PeakFilter(900, 1.5, .7), Chorus(.7, .18, 7, 0, .25)); S['chords'] += fx(P['gtr'] * 2.2, HighpassFilter(500), HighShelfFilter(4000, 2)); S['bass'] += fx(P['fb'] * 1.6, HighpassFilter(70), LowpassFilter(2600)); S['motif'] += fx(P['mar'] * 3.4, HighpassFilter(250), HighShelfFilter(3500, 3))
    S['bells'] = fx(P['bell'] * 1.9 + P['cel'] * 2.6 + P['cel2'] * .9, HighpassFilter(300)); S['pads'] += fx(P['str'] * 2.2, HighpassFilter(140))

    # break: a low floor, a clock (two different ticks), nothing on the last beat but one breath
    n = B(7); t = np.arange(n) / SR; dr = sum(np.sin(2 * np.pi * hz(m) * t + p) * g for m, p, g in ((37, 0, .5), (37.05, 1, .3), (49, .5, .16), (56, .2, .07), (61, 2, .035))); e = np.interp(np.arange(n) / BEAT, [0, 1, 4, 6, 7], [0, 1, .9, .55, 0]); add(S['pads'], np.vstack([dr, np.roll(dr, 260)]) * e, 36, -9)
    g = smp('ambi_glass_hum', semis=-1, length=3.2); add(S['air'], fade(g, 250, 900), 36, -25)
    for i, b in enumerate(np.arange(36, 43, .5)): add(S['drums'], smp(('elec_tick', 'drum_cymbal_pedal')[i % 2], length=.05, hp=700), b, (-19, -27)[i % 2] + i * .12, (-.18, .18)[i % 2]); 
    for b in (36, 38, 40, 42): add(S['drums'], smp('elec_wood', length=.06, semis=-1), b, -22, -.1)
    n = B(1); t = np.arange(n) / n; add(S['air'], fade(sweep(noise(n, 21), 400 * 2 ** (t * 4), 'bp', 1) * t ** 3, 5, 4), 43, -13)
    # ending: the saw chord opens once and closes slowly
    n = B(4.6); t = np.arange(n) / SR; x = sum(saws(m, n, 7, 14) for m in CH['Ab'][1] + [44, 56]); add(S['pads'], fade(sweep(x, 500 + 7500 * np.exp(-t * 1.5)) * np.exp(-t * .95), 2, 300), 60, -13.5); K4(60, 1); add(S['drums'], clap, 60, -6)
    add(S['bass'], bass(44, 1.7, .5), 60, -7); add(S['bass'], bass(44, 1.6, .25), 64, -13)
    x = smp('perc_bell', semis=-.88); add(S['bells'], x, 64, -27, .3)
    return S, K


def mix(S, K):
    """Sidechain, space, balance, one gentle master chain."""
    t = np.arange(N + SR * 4); duck = np.ones(len(t))
    for b, g in K: i = B(b); m = min(int(.40 * SR), len(t) - i); s = np.arange(m) / SR; duck[i:i + m] = np.minimum(duck[i:i + m], 1 - min(1, g) * .82 * np.exp(-(s / .16) ** 2.4))
    duck = np.convolve(duck, np.hanning(97) / np.hanning(97).sum(), 'same'); side = lambda x, a: x * (1 - a + a * duck)
    gate = ramp([(0, 1), (4.93, 1), (5.0, 0), (5.03, .1), (5.35, .1), (5.48, 1), (15.5, 1), (15.52, 0), (15.98, 0), (15.985, 1), (35.95, 1), (69, 1)]) # hard stop at 5, half a beat of nothing before the drop
    cut = ramp([(0, 20000), (8, 380), (12, 1100), (15.4, 9000), (15.6, 20000), (69, 20000)]); lo, hi = B(8), B(15.6)
    for k in ('pads', 'chords', 'ep', 'bass'): S[k][:, lo:hi] = sweep(S[k][:, lo:hi], cut[lo:hi] * (1 if k != 'bass' else .6))
    kc = ramp([(0, 20), (8, 260), (13.9, 90), (14, 20), (69, 20)]); S['kick'][:, lo:hi] = sweep(S['kick'][:, lo:hi], kc[lo:hi], 'hp')
    S['chords'] = side(fx(S['chords'], HighpassFilter(190), PeakFilter(350, -2, .8), HighShelfFilter(6000, 2)), .85); S['pads'] = side(S['pads'], .75); S['ep'] = side(S['ep'], .6); S['bass'] = side(S['bass'], .9); S['motif'] = side(S['motif'], .25); S['lead'] = side(fx(S['lead'], HighpassFilter(300)), .4); S['tops'] = side(fx(S['tops'], HighpassFilter(700)), .3)
    mono = S['bass'].mean(0); lows = sosfiltfilt(butter(2, 130, 'lp', fs=SR, output='sos'), mono); S['bass'] = S['bass'] - sosfiltfilt(butter(2, 130, 'lp', fs=SR, output='sos'), S['bass']) + lows # lows in the middle
    send = lambda d: sum(S[k] * db(g) for k, g in d.items())
    room = fx(send(dict(hits=-17, drums=-15, chords=-16, ep=-14, motif=-12, tops=-22)), HighpassFilter(300), Reverb(.32, .45, 1, 0, 1)) # short, glued
    hall = fx(send(dict(motif=-13, lead=-13, bells=-6, pads=-13, ep=-16, drums=-24)), HighpassFilter(350), Reverb(.86, .35, 1, 0, 1), LowpassFilter(9000)) * ramp([(0, .5), (5, .9), (15.5, .9), (16, .6), (36, .9), (43, .5), (44, .7), (59, .8), (60, 1), (69, 1)])
    d = send(dict(motif=-15, lead=-19, bells=-13)); D = B(.75); echo = np.zeros_like(d)
    for i, g in ((1, 1), (2, .5), (3, .25)): echo[:, i * D:] += (d if i % 2 else d[::-1])[:, :-i * D] * g
    echo = fx(echo, HighpassFilter(500), LowpassFilter(5000))
    lv = dict(kick=-5, drums=1, tops=6, hits=-2, bass=-1.5, chords=-3.5, pads=-3.5, ep=-12, motif=-9, lead=0, bells=-3, air=-3)
    y = sum(S[k] * db(g) for k, g in lv.items()) + room + hall + echo; y = y * gate * 10 ** (ramp([(0, 2.5), (5, 2.5), (5.4, 1), (6, -3), (7.9, -1), (8, -7), (12, -4), (15.5, -.5), (16, 0), (28, 0), (28.01, -1.5), (35.9, -1.5), (36, -4), (43, -6.5), (43.95, -3), (44, 0), (52, .4), (60, .5), (61, -.5), (62, -3.5), (64, -7), (69, -9)]) / 20)
    y = fx(y, HighpassFilter(28), LowShelfFilter(90, .5), PeakFilter(300, -1.5, .7), PeakFilter(900, -1.5, .6), PeakFilter(3000, 2, .7), HighShelfFilter(9000, 1), Compressor(-14, 1.6, 15, 120))
    y = y[:, :N]; y[:, -B(1.5):] *= np.cos(np.linspace(0, np.pi / 2, B(1.5))); y[:, :24] *= np.linspace(0, 1, 24)
    y = np.tanh(y / np.abs(y).max() * 1.25) / np.tanh(1.25) # soft clip: rounds only the loudest peaks (mix.py sets the final loudness)
    return y * .84, {k: S[k][:, :N] * db(lv[k]) for k in lv}


if __name__ == '__main__':
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), '../out/film/audio'); os.makedirs(out + '/stems', exist_ok=True)
    y, stems = mix(*arrange()); sf.write(out + '/music.wav', y.T, SR, subtype='PCM_24')
    for k, x in stems.items(): sf.write(f'{out}/stems/{k}.wav', x.T, SR, subtype='FLOAT')
    print('music.wav', y.shape[1] / SR, 's, peak', round(20 * np.log10(np.abs(y).max()), 2), 'dBFS')
