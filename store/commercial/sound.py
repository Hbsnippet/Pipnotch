"""Music and sound effects for the commercial, all made by this file (no samples, nobody else's song).
120 BPM, so a beat is 0.5 s and every hit in timeline.js falls on the music.
  node render.js --cues | python3 sound.py OUT_DIR     -> film.wav (music + effects), effects.wav (effects only, for your own song)
Needs numpy + scipy."""
import json, sys
import numpy as np
from scipy.signal import butter, sosfilt, fftconvolve
from scipy.io import wavfile

SR, OUT = 48000, sys.argv[1]
cue = json.load(sys.stdin); DUR = cue["dur"]; N = int(DUR * SR); rng = np.random.default_rng(7)
mus, fx, send = np.zeros((N, 2)), np.zeros((N, 2)), np.zeros((N, 2))   # send = what goes into the room (reverb)

hz = lambda m: 440 * 2 ** ((m - 69) / 12)
T = lambda d: np.arange(int(d * SR)) / SR
def filt(x, lo=None, hi=None, order=2):
    if lo: x = sosfilt(butter(order, lo, "hp", fs=SR, output="sos"), x)
    if hi: x = sosfilt(butter(order, hi, "lp", fs=SR, output="sos"), x)
    return x
def put(bus, t, x, g=1.0, pan=0.0, room=0.0):
    i = int(round(t * SR))
    if i < 0: x = x[-i:]; i = 0
    x = x[: max(0, N - i)]
    if not len(x): return
    a = (pan + 1) * np.pi / 4; st = np.outer(x, [np.cos(a), np.sin(a)]) * g * 1.2
    bus[i:i + len(x)] += st
    if room: send_for[id(bus)][i:i + len(x)] += st * room
fxsend = np.zeros((N, 2)); send_for = {id(mus): send, id(fx): fxsend}

# ---------- instruments ----------
def keys(m, d, v=1.0):                                   # warm electric piano
    t = T(d + .5); f = hz(m); e = np.exp(-t * (1.1 + m / 90)) * np.minimum(1, t / .004)
    x = np.sin(2 * np.pi * f * t + (1.5 * v) * np.exp(-t * 5) * np.sin(2 * np.pi * f * t)) + .22 * v * np.exp(-t * 16) * np.sin(2 * np.pi * f * 7 * t)
    return x * e * np.clip((d + .5 - t) / .4, 0, 1)
def marimba(m, v=1.0):
    t = T(.9); f = hz(m); return (np.sin(2 * np.pi * f * t) * np.exp(-t * 7) + .35 * np.sin(2 * np.pi * f * 3.93 * t) * np.exp(-t * 28) + .1 * np.sin(2 * np.pi * f * 9.2 * t) * np.exp(-t * 60)) * v * np.minimum(1, t / .002)
def bell(m, d=2.5):
    t = T(d); f = hz(m); return (np.sin(2 * np.pi * f * t + 1.2 * np.exp(-t * 4) * np.sin(2 * np.pi * f * 3.5 * t))) * np.exp(-t * 2.2) * np.minimum(1, t / .003)
def bass(m, d):
    t = T(d); f = hz(m); x = np.sin(2 * np.pi * f * t) + .35 * np.sin(4 * np.pi * f * t) * np.exp(-t * 6) + .12 * np.sin(6 * np.pi * f * t) * np.exp(-t * 9)
    return np.tanh(1.5 * x) * np.minimum(1, t / .006) * np.clip((d - t) / .05, 0, 1)
def pad(ms, d):
    t = T(d); x = np.zeros((len(t), 2))
    for m in ms:
        for c, det in ((0, -.07), (1, .07), (0, .02), (1, -.03)):
            f = hz(m + det); x[:, c] += sum(np.sin(2 * np.pi * f * k * t + k * c) / k ** 1.7 for k in range(1, 7))
    e = np.clip(t / .5, 0, 1) * np.clip((d - t) / .5, 0, 1); return np.stack([filt(x[:, c], 120, 1500) for c in (0, 1)], 1) * e[:, None] / len(ms)
def kick():
    t = T(.34); return np.tanh(1.6 * np.sin(2 * np.pi * (48 * t + 5.2 * (1 - np.exp(-t * 34)))) * np.exp(-t * 9)) + filt(rng.normal(size=len(t)), 2500) * np.exp(-t * 400) * .12
def clap():
    t = T(.28); e = sum(np.where(t > d, np.exp(-(t - d) * 130), 0) for d in (0, .011, .021)) * .6 + np.where(t > .028, np.exp(-(t - .028) * 24), 0); return filt(rng.normal(size=len(t)), 900, 7000) * e
def hat(d=.05):
    t = T(d * 4); return filt(rng.normal(size=len(t)), 7500, 15000) * np.exp(-t / d * 1.6)
def shaker():
    t = T(.09); return filt(rng.normal(size=len(t)), 5000, 11000) * np.sin(np.pi * np.clip(t / .09, 0, 1)) ** 2
def whoosh(d, lo, hi, peak=.7):                          # noise that sweeps up or down; loudest at `peak`
    n = int(d * SR); x = rng.normal(size=n); out = np.zeros(n); p = np.linspace(0, 1, n); K = 9
    for k in range(K):
        c = lo * (hi / lo) ** (k / (K - 1)); out += filt(x, c * .75, c * 1.33) * np.exp(-((p * (K - 1) - k) / 1.3) ** 2)
    return out * np.where(p < peak, (p / peak) ** 2.2, ((1 - p) / (1 - peak)) ** 1.5)
def key():                                               # one keyboard key: a soft tick and a small thock
    t = T(.07); f = rng.uniform(210, 290); return filt(rng.normal(size=len(t)), 1800, 6500) * np.exp(-t * 190) * .55 + np.sin(2 * np.pi * f * t) * np.exp(-t * 85) * .6
def tick(f=1900):
    t = T(.05); return np.sin(2 * np.pi * f * t) * np.exp(-t * 170) * .5 + filt(rng.normal(size=len(t)), 3000, 9000) * np.exp(-t * 330) * .7
def pop(m):
    t = T(.2); f = hz(m); return np.sin(2 * np.pi * (f * t + f * .5 * (1 - np.exp(-t * 45)) / 45)) * np.exp(-t * 24) * np.minimum(1, t / .002)
def thump(f=62, d=.4):
    t = T(d); return np.tanh(1.8 * np.sin(2 * np.pi * (f * t + 3.2 * (1 - np.exp(-t * 28)))) * np.exp(-t * 10))

# ---------- music ----------
CH = [(41, [57, 60, 64, 67]), (40, [55, 59, 62, 66]), (45, [55, 60, 64, 71]), (36, [55, 59, 64, 67])]   # Fmaj9, Em9, Am9, Cmaj9
duck = np.ones(N)
def groove(a, b, hats=True, claps=True, line=True, kicks=True):
    for bar in np.arange(a, b, 2.0):
        root, ch = CH[int(round(bar / 2)) % 4]
        for s, v, d in ((0, .9, .7), (.75, .6, .35), (1.25, .75, .6)):
            if bar + s < b: [put(mus, bar + s + i * .006, keys(m, d, v), .085 * v, (-.35, -.1, .15, .4)[i], .28) for i, m in enumerate(ch)]
        for s, d, o in ((0, .4, 0), (.5, .18, 0), (.875, .3, 12), (1.25, .3, 0), (1.625, .3, 7)):
            if bar + s < b: put(mus, bar + s, bass(root + o, d), .13)
        for s in range(16):
            t = bar + s * .125 + (.012 if s % 2 else 0)
            if t >= b: break
            if kicks and s % 4 == 0:
                put(mus, t, kick(), .42); i = int(t * SR); e = 1 - .5 * np.exp(-T(.3) * 11); duck[i:i + len(e)] = np.minimum(duck[i:i + len(e)], e[: N - i])
            if claps and s % 8 == 4: put(mus, t, clap(), .17, .05, .22)
            if hats: put(mus, t, hat(.09 if s % 4 == 2 else .035), .075 if s % 4 == 2 else .035, .3)
            if hats and s % 2: put(mus, t, shaker(), .05, -.4)
        if line:
            riff = [(0, 3, 12), (.375, 2, 12), (.75, 1, 12), (1.0, 3, 12), (1.5, 2, 12), (1.75, 0, 24)] if int(bar / 2) % 2 == 0 else [(0, 2, 12), (.5, 3, 12), (.875, 1, 12), (1.375, 3, 12), (1.625, 0, 24)]
            for s, i, o in riff:
                if bar + s < b: put(mus, bar + s, marimba(ch[i] + o), .085, .35 * (-1) ** i, .35)
def put_pad(t, ch, d, g):
    g *= .34; x = pad(ch, d)[: N - int(t * SR)]; i = int(t * SR); mus[i:i + len(x)] += x * g; send[i:i + len(x)] += x * g * .3

put_pad(0, [53, 57, 60, 64], 2.2, .22); [put(mus, t, keys(m, .5, .5), .07, 0, .4) for t, m in ((0, 69), (.5, 72), (1, 76))]
for i, w in enumerate(cue["wins"]):                      # every window adds a note that fits a little less
    put(mus, w["t"], keys([53, 54, 59, 60, 65, 66, 71, 72][i], max(.3, 4 - w["t"] - .45), 1.6), .10, (-.5, .5)[i % 2], .15)
for t in np.concatenate([np.arange(2, 3, .25), np.arange(3, 4, .125)]): put(mus, t, hat(.04), .05 + .06 * (t - 2) / 2, .2)
t = T(1.75); put(mus, 4.15, np.sin(2 * np.pi * hz(33) * t) * np.sin(np.pi * t / 1.75) ** 2, .10)            # the quiet: one low note
for t, m in ((4.9, 76), (5.4, 71)): put(mus, t, keys(m, .8, .4), .07, .1, .7)
for i, w in enumerate(sorted(cue["wins"], key=lambda w: w["out"])): put(mus, w["out"] - .02, marimba([60, 64, 67, 69, 72, 76, 79, 84][i], 1.2), .16, (-.4, .4)[i % 2], .35)
for t in np.arange(6, 7.6, .5): put(mus, t, kick(), .30)
groove(8, 10, hats=False, line=False); groove(10, 12, line=False); groove(12, 23)
put_pad(8, [57, 60, 64, 67], 4, .16); put_pad(12, [55, 59, 64], 11, .10)
put_pad(23, [57, 60, 64, 71], 1.7, .30); [put(mus, 23 + s, keys(m, .5, .5), .08, 0, .5) for s, m in ((0, 69), (.5, 72), (1, 76))]
groove(24.5, 26); groove(26, 28, line=False)
for i, t in enumerate(cue["buddies"]): put(mus, t, marimba([72, 76, 79, 81, 84, 88, 91, 96][i], 1.3), .17, (-.45, .45)[i % 2], .4)
put_pad(28, [53, 57, 60, 64], 2, .26); put_pad(29.5, [55, 59, 62, 66], 2, .26)                                # room at last: only air and keys
for t, m in ((28, 69), (28.5, 72), (29, 76), (29.5, 79), (30, 83), (30.5, 86)): put(mus, t, keys(m, 1.2, .6), .10, 0, .7)
END = 31.42
for i, m in enumerate((36, 48, 55, 59, 64, 67, 74)): put(mus, END + i * .018, keys(m, 3.2, .9), .13, (i - 3) / 6, .5)
put(mus, END, bass(36, 1.6) * np.exp(-T(1.6) * 1.4), .26); put(mus, END, kick(), .45); put_pad(END, [48, 55, 59, 64], 3.5, .28)
for t, m in ((END + .5, 79), (END + .75, 84), (END + 1, 88)): put(mus, t, bell(m), .05, .2, .8)

# ---------- effects ----------
for t in cue["keys"]: put(fx, t, key(), .16 * rng.uniform(.75, 1.1), rng.uniform(-.15, .15), .06)
for w in cue["wins"]:
    p = {"l": -.7, "r": .7}.get(w["side"][-1], 0); put(fx, w["t"] - .2, whoosh(.3, 400, 3500, .75), .30, p, .1); put(fx, w["t"] + .01, thump(), .34, p * .4, .08); put(fx, w["t"] + .01, tick(900), .25, p)
    put(fx, w["out"] - .3, whoosh(.34, 500, 5500, .85), .20, p * .5, .15); put(fx, w["out"] - .02, pop(60), .22)
put(fx, 3.55, whoosh(.45, 300, 7000, .96), .28, 0, .1); put(fx, 5.6, whoosh(.42, 5000, 500, .8), .25, 0, .1)
put(fx, cue["pill"] - .01, thump(52, .6), .60, 0, .25); put(fx, cue["pill"], tick(700), .4, 0, .2)
put(fx, 7.58, whoosh(.5, 150, 2600, .8), .5, 0, .2); put(fx, 8.02, thump(45, .7), .4, 0, .3); put(fx, 9.62, whoosh(.45, 3000, 250, .45), .35, 0, .15)
put(fx, 10.95, whoosh(.35, 500, 2600, .4), .20, 0, .15); put(fx, 10.96, pop(67), .2, 0, .2)
for t in cue["clicks"]: put(fx, t, tick(2100), .42, 0, .05); put(fx, t + .075, tick(1500), .20, 0, .05)
for t in cue["floods"]: put(fx, t + .02, whoosh(.7, 350, 2400, .42), .26, 0, .2)
put(fx, 15.3, whoosh(.24, 700, 3000, .8), .25); put(fx, cue["paste"], thump(95, .2), .30, 0, .1); put(fx, cue["paste"], pop(72), .2, 0, .2)
put(fx, 17.25, whoosh(.45, 300, 1800, .5), .22, .6)
for i, t in enumerate(cue["photos"]): put(fx, t - .42, whoosh(.44, 600, 3800, .8), .24, .5); put(fx, t, pop((72, 76, 79)[i]), .34, -.2, .25)
put(fx, 19.7, whoosh(.3, 500, 2200, .5), .2, -.7); put(fx, cue["drop"], thump(80, .22), .32, 0, .1); put(fx, cue["drop"], pop(64), .25)
put(fx, cue["pdf"], bell(84, 1.2), .10, .4, .4); put(fx, cue["pdf"], whoosh(.3, 1200, 5000, .3), .25, .5)
put(fx, 23.12, bell(76, 1), .10, 0, .4); put(fx, 23.27, bell(81, 1.2), .10, 0, .4)                              # "I need you"
put(fx, 25, bell(81, 1), .08, 0, .4); put(fx, 25.13, bell(88, 1.4), .08, 0, .4)                                # "finished"
put(fx, 27.95, whoosh(.55, 2800, 300, .3), .28, 0, .2); put(fx, 29.95, whoosh(1.1, 300, 1500, .4), .16, .5, .4)
put(fx, 30.98, whoosh(.5, 150, 2600, .8), .48, 0, .2)

# ---------- mix ----------
def room(x):
    t = T(1.9); ir = np.stack([filt(rng.normal(size=len(t)), 250, 5200) * np.exp(-t * 3.8) for _ in (0, 1)], 1); ir /= np.sqrt((ir ** 2).sum(0)); return np.stack([fftconvolve(x[:, c], ir[:, c])[:N] for c in (0, 1)], 1)
hole = np.ones(N); hole[int(4.02 * SR):int(4.12 * SR)] = np.linspace(1, 0, int(4.12 * SR) - int(4.02 * SR)); hole[int(4.12 * SR):int(4.15 * SR)] = 0   # the music stops dead at 4 s
music = (mus + room(send) * .34) * hole[:, None]; music *= duck[:, None]; eff = fx + room(fxsend) * .4
fade = np.clip((DUR - np.arange(N) / SR) / .8, 0, 1)[:, None] ** .7
for name, x in (("film", music + eff * .8), ("effects", eff)):
    x = np.stack([filt(x[:, c], 28) for c in (0, 1)], 1) * fade
    x = np.tanh(x / np.percentile(np.abs(x), 99.95) * .95)               # only the very tops are rounded off
    wavfile.write(f"{OUT}/{name}.wav", SR, (x * 32767).astype(np.int16))
