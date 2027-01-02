"""Sound for "Inside the icon", made from scratch (no samples, no licence needed): python3 sound.py OUT_DIR -> film.wav, effects.wav
120 BPM, F minor ending in A flat major. All times come from film.js, so a moved scene moves its sound too.
The click on "next" changes the tune, the timer strips it down to ticking, and the agent's question stops it until Allow."""
import json, os, subprocess, sys, numpy as np
from scipy.signal import butter, sosfilt, fftconvolve
from scipy.io import wavfile
Q = json.loads(subprocess.run(["node", os.path.dirname(os.path.abspath(__file__)) + "/film.js"], capture_output=True, check=True, text=True).stdout)
SR, DUR, OUT = 48000, Q["dur"], sys.argv[1]; N = int(SR * DUR); rng = np.random.default_rng(11)
bus = {k: np.zeros((N, 2)) for k in ("mus", "drm", "fx", "mr", "fr")}
hz = lambda m: 440 * 2 ** ((m - 69) / 12); T = lambda d: np.arange(int(d * SR)) / SR
def filt(x, lo=None, hi=None):
    if lo: x = sosfilt(butter(2, lo, "hp", fs=SR, output="sos"), x, axis=0)
    if hi: x = sosfilt(butter(2, hi, "lp", fs=SR, output="sos"), x, axis=0)
    return x
def put(b, t, x, g, pan=0., room=0.):
    if x.ndim == 1: a = (np.clip(pan, -1, 1) + 1) * np.pi / 4; x = np.outer(x, [np.cos(a), np.sin(a)]) * 1.2
    i = int(round(t * SR)); x = x[:max(0, N - i)] * g
    if len(x): bus[b][i:i + len(x)] += x; bus["fr" if b == "fx" else "mr"][i:i + len(x)] += x * room
noise = lambda d: rng.normal(size=int(d * SR)); atk = lambda t, a=.003: np.minimum(1, t / a); rel = lambda t, d, r=.04: np.clip((d - t) / r, 0, 1)
# instruments
def keys(ns, d, br=1.):                                                                   # soft electric piano chord
    t = T(d); x = np.zeros((len(t), 2))
    for i, m in enumerate(ns):
        p = 2 * np.pi * hz(m) * t; y = np.sin(p + 1.5 * br * np.exp(-t * 6) * np.sin(p)) + .16 * br * np.sin(4 * p) * np.exp(-t * 20); pan = (i / max(1, len(ns) - 1) - .5) * .9; x += np.outer(y, [1 - pan, 1 + pan])
    return x * (np.exp(-t * 1.7) * atk(t, .004) * rel(t, d, .08))[:, None] / len(ns)
def pad(ns, d):
    t = T(d); x = np.zeros((len(t), 2))
    for m in ns:
        for c, det in ((0, -.08), (1, .08)): p = 2 * np.pi * hz(m + det) * t; x[:, c] += sum(np.sin(k * p + k * c) / k ** 1.5 for k in range(1, 7))
    return filt(x, 180, 1500) * (atk(t, .25) * rel(t, d, .4))[:, None] / len(ns)
def mallet(m, d=.9): t = T(d); p = 2 * np.pi * hz(m) * t; return (np.sin(p) * np.exp(-t * 6) + .35 * np.sin(3.93 * p) * np.exp(-t * 22) + .12 * np.sin(9.2 * p) * np.exp(-t * 60)) * atk(t, .002)
def low(m, d, slide=0): t = T(d); f = hz(m) * 2 ** (slide * np.exp(-t * 22) / 12); p = 2 * np.pi * np.cumsum(f) / SR; return filt(np.tanh(2.1 * np.sin(p) + .3 * np.sin(2 * p)), None, 900) * atk(t, .005) * np.exp(-t * 1.6) * rel(t, d, .03)
def kick(): t = T(.34); return np.tanh(1.5 * np.sin(2 * np.pi * (47 * t + 4.2 * (1 - np.exp(-t * 38)))) * np.exp(-t * 9.5)) * atk(t, .001)
def clap(): t = T(.24); e = sum(np.where(t >= s, np.exp(-(t - s) * 95), 0) for s in (0, .01, .021)) + .55 * np.exp(-t * 21); return filt(noise(.24), 1000, 6000) * e * .5
def hat(k=60): t = T(.2); return filt(noise(.2), 7200, 14000) * np.exp(-t * k)
def rim(): t = T(.07); return (np.sin(2 * np.pi * 1720 * t) + .6 * np.sin(2 * np.pi * 830 * t)) * np.exp(-t * 80)
# the tune: [second, bass note, chord]
F, Ab, Eb, Db, Bb = (29, [56, 60, 63, 67]), (32, [56, 60, 63, 67]), (27, [55, 58, 62, 65]), (25, [56, 60, 63, 65]), (34, [56, 61, 63, 65])
CH = [(.5, *F), (3, *Db), (4.5, *F), (5.5, *Ab), (6.5, *Eb), (7, *Db), (8.5, *Eb), (9.5, *F), (10.5, *Ab), (11.5, *Eb), (12, *Db), (13, *Eb), (14, *F), (15, *Ab), (16, *Bb), (17, *Db), (17.5, *Eb), (18.5, *F), (19.5, *Db), (20.5, *Eb), (22.2, 32, [56, 60, 63, 67, 70, 75])]
FULL = [(4.5, 7), (9.5, 16), (17, 20.5)]; full = lambda t: any(a <= t < b for a, b in FULL); SW = .03
for (t, b, ns), nx in zip(CH, [c[0] for c in CH[1:]] + [DUR]):
    d = nx - t; put("mus", t, pad(ns, d + .25), .16 if not full(t) else .09, room=.5)
    if t not in (.5, 20.5): put("mus", t, keys(ns, min(d, 1.6) if t < 22 else 2.7), .36, room=.35)
    if full(t):
        for s in (.375 + SW, .75):
            if s < d: put("mus", t + s, keys(ns, .3, .7), .26, room=.3)
        for s, n, l, g in ((0, 0, .34, 1), (.375 + SW, 0, .12, .8), (.625 + SW, 12, .12, .7), (.75, 7, .2, .8)):
            if s < d: put("mus", t + s, low(b + 12 + n, l, 7 if s == 0 else 0), .3 * g)
    elif t in (.5, 3, 7, 8.5): put("mus", t, low(b + 12, min(d, 1.4), 5), .24)
# hook in two versions: the second one starts when the mouse presses "next"
H1 = [(0, 72), (.25, 75), (.375, 72), (.75, 67), (1, 70), (1.25, 72)]; H2 = [(0, 79), (.125, 77), (.25, 75), (.5, 72), (.75, 75), (.875, 77), (1, 75), (1.25, 70)]
def hook(h, t0, stop, g=.13):
    for s, m in h:
        if t0 + s < stop: put("mus", t0 + s + (SW if (s * 4) % 1 else 0), mallet(m), g, .35 * np.sin(s * 5), .55)
hook(H1, .5, 3, .1); hook(H1[:4], 2, 3, .09); hook(H1, 4.5, 5.5, .15); hook(H2, 5.5, 7, .15)
for k, t in enumerate(np.arange(7.5, 9.2, .25)): put("mus", t, mallet([68, 72, 75, 72][k % 4]), .05 + .012 * k, .4 * (-1) ** k, .6)
for t, h in ((9.5, H2), (11, H1), (12.5, H2), (14, H1), (15, H2), (17, H1), (18.5, H2), (19.5, H1)): hook(h, t, 16 if t < 16 else 20.25, .14)
# drums
for t in np.arange(3, 20.5, .125):
    if 16 <= t < 17 or not (full(t) or 3 <= t < 4.5): continue
    s = round((t % 1) * 8); f = full(t)
    if s in (0, 4): put("drm", t, kick(), .55 if f else .38)
    if s == 7 and f: put("drm", t + SW, kick(), .3)
    if s == 4 and f: put("drm", t, clap(), .36, .05, .25)
    if s % 2 == 0: put("drm", t, hat(), .07, .3)
    elif f: put("drm", t + SW, hat(80), .035, .3)
    if s in (2, 6) and f: put("drm", t, hat(16), .05, -.25)
    if s in (3, 5) and f: put("drm", t + SW, rim(), .05, -.4, .2)
for i, t in enumerate(np.arange(20.0, 20.5, .0625)): put("drm", t, clap(), .05 + .02 * i, 0, .2)

# ---- effects, each on the frame where the thing happens
def air(d, lo, hi, pk=.4, turn=0):
    n = int(d * SR); x = rng.normal(size=n); o = np.zeros(n); p = np.linspace(0, 1, n)
    for k in range(8): c = lo * (hi / lo) ** (k / 7); o += filt(x, c * .7, c * 1.4) * np.exp(-((p * 7 - k) / 1.6) ** 2)
    o *= np.where(p < pk, p / pk, (1 - p) / (1 - pk)) ** 2; a = (np.sin(p * turn * 2 * np.pi) * .8 + 1) * np.pi / 4; return np.stack([o * np.cos(a), o * np.sin(a)], 1) * 1.2
def click(f=1500): t = T(.05); return np.sin(2 * np.pi * f * t) * np.exp(-t * 190) * .6 + filt(noise(.05), 2000, 7000) * np.exp(-t * 300) * .5
def thump(f=54): t = T(.4); return np.sin(2 * np.pi * (f * t + 1.9 * (1 - np.exp(-t * 26)))) * np.exp(-t * 10) * atk(t)
def bloop(a, b, d=.16): t = T(d); return np.sin(2 * np.pi * np.cumsum(a * (b / a) ** (t / d)) / SR) * np.sin(np.pi * t / d) ** .7
def bell(m, d=1.6): t = T(d); p = 2 * np.pi * hz(m) * t; return (np.sin(p) + .5 * np.sin(2.76 * p) * np.exp(-t * 6) + .2 * np.sin(5.4 * p) * np.exp(-t * 14)) * np.exp(-t * 3.2) * atk(t, .002)
t = T(Q["hit"] - .02); put("fx", 0, np.sin(2 * np.pi * np.cumsum(1500 - 1000 * (t / t[-1]) ** 2) / SR) * (t / t[-1]) ** 1.3 * rel(t, t[-1], .02), .09, 0, .3)   # the ball falls
put("fx", Q["hit"], thump(), .6, 0, .3); put("fx", Q["hit"], bloop(240, 620, .2), .2, 0, .3); put("fx", Q["hit"] + .03, air(1, 200, 1800, .3, 1), .16, 0, .4)
put("fx", Q["hit"] + .85, bloop(700, 420, .09), .1, 0, .2)
for h in Q["heads"]: put("fx", h, air(.5, 600, 2600, .35), .045, -.3, .2)
put("fx", Q["open"], bloop(260, 560, .2), .2, 0, .2)
for c in Q["clicks"]: put("fx", c, click(), .34, .1, .08); put("fx", c + .07, click(2100), .12, .1, .08)
for c, d in ((Q["media"], .6), (Q["next"], .7), (Q["timer"], .5), (Q["clip"], .9), (Q["phone"] - .15, .6), (Q["tools"], .5), (Q["ask"], .5), (Q["allow"], .8), (Q["pals"], 1), (Q["gather"], .5), (Q["back"], 1)): put("fx", c, air(d, 260, 2000, .4, 1), .15, 0, .3)
for c in ("media", "next", "timer", "clip", "phone", "tools", "ask", "pals"): put("fx", Q[c], thump(60), .2)
a, b = Q["run"]
for i in range(1, 61):                                                                    # one tick each time the hand passes a mark, same curve as film.js
    x = np.linspace(0, 1, 2000); y = .5 * x * x * (3 - 2 * x) + .5 * x; put("fx", a + (b - a) * np.interp(i / 60, y, x), click(1900 if i % 5 else 1300), .05 if i % 5 else .1, .25 * (-1) ** i, .05)
for m in (80, 87): put("fx", b, bell(m), .11, 0, .5)
put("fx", Q["pick"] + .03, mallet(84, .5), .14, -.2, .4); put("fx", Q["pick"] + .1, mallet(91, .5), .12, -.1, .4)
for i, f in enumerate(Q["fly"]): put("fx", f, air(.45, 500, 2600, .5), .11, (-.6, .6, -.6)[i], .2); put("fx", f + Q["land"], mallet(75 + (0, 4, 7)[i], .6), .15, .2, .4)
for i in range(3): put("fx", Q["tools"] + .07 + i * .06, bloop(380 + 90 * i, 640 + 90 * i, .09), .11, (i - 1) * .5, .15)
put("fx", Q["page"] - .14, air(.2, 900, 3000, .7), .12); put("fx", Q["page"], thump(70), .24); put("fx", Q["page"], filt(noise(.12), 1500, 7000) * np.exp(-T(.12) * 40), .12, 0, .2)
for s, m in ((0, 75), (.14, 72)): put("fx", Q["ask"] + .04 + s, bell(m, 1), .12, 0, .5)
for s, m in ((0, 72), (.09, 77), (.18, 84)): put("fx", Q["done"] + s, bell(m, 1.2), .11, 0, .5)
for i in range(8): put("fx", Q["pals"] + .15 + i * .1875, bloop(420 * 2 ** ([0, 3, 7, 10, 12, 10, 7, 12][i] / 12), 560 * 2 ** ([0, 3, 7, 10, 12, 10, 7, 12][i] / 12), .08), .13, np.sin(i) * .5, .25)
put("fx", Q["pip"] + .25, bloop(170, 420, .3), .26, 0, .3); put("fx", Q["pip"] + .12, air(.85, 700, 2800, .6, 1.2), .1, 0, .3)
put("fx", Q["ball"], bell(84, 2), .2, 0, .6); put("fx", Q["ball"], bloop(900, 1300, .07), .12)
put("fx", Q["name"], thump(44), .45, 0, .5); put("fx", Q["name"] + .05, bell(87, 2.4), .07, .3, .7)
for s, m in ((.25, 80), (.5, 84), (.75, 87)): put("mus", Q["name"] + s, mallet(m, 1.4), .11, 0, .7)

def room(x): t = T(1.6); ir = filt(rng.normal(size=(len(t), 2)), 260, 5000) * np.exp(-t * 4)[:, None]; ir /= np.sqrt((ir ** 2).sum(0)); return np.stack([fftconvolve(x[:, c], ir[:, c])[:N] for c in (0, 1)], 1)
duck = np.ones(N)                                                                         # the tune breathes with the kick
for t in np.arange(4.5, 20.5, .5):
    if full(t): i = int(t * SR); e = 1 - .45 * np.exp(-T(.4) * 11); duck[i:i + len(e)] = np.minimum(duck[i:i + len(e)], e)
mus = (bus["mus"] + room(bus["mr"]) * .45) * duck[:, None] + bus["drm"]; fx = bus["fx"] + room(bus["fr"]) * .4
mus *= 10 ** (-18 / 20) / np.sqrt((mus ** 2).mean()); db = lambda x: 20 * np.log10(np.sqrt((x ** 2).mean()) + 1e-9); tt = np.arange(N) / SR; fade = np.clip((DUR - .02 - tt) / .8, 0, 1)[:, None]
fx *= 10 ** ((-26 - db(fx)) / 20)
print("music %.1f dB, effects %.1f dB" % (db(mus), db(fx))); print("per second:", " ".join("%.0f" % db((mus + fx)[i * SR:(i + 1) * SR]) for i in range(int(DUR))))
for n, x in (("film", np.tanh((mus + fx) * 1.1)), ("effects", fx)): x = filt(x, 30) * fade; wavfile.write(f"{OUT}/{n}.wav", SR, (x / np.abs(x).max() * .9 * 32767).astype(np.int16))
