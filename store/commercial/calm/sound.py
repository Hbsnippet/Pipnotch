"""Sound for the calm version: soft effects on top, music low underneath.
  FILM=calm node render.js --cues | python3 calm/sound.py OUT_DIR     -> film.wav (music + effects), effects.wav (effects only)
The music is a slow bed made here, or your own song: SONG=/path/song.mp3 SONG_AT=42.5 (start at that second of the song),
SONG_DB=-9 (how far the song sits under the normal level). Never put the song file in git.
120 BPM felt at half speed: the kick on 1, the snap on 3. Needs numpy + scipy."""
import json, os, subprocess, sys
import numpy as np
from scipy.signal import butter, sosfilt, fftconvolve
from scipy.io import wavfile

SR, OUT = 48000, sys.argv[1]
cue = json.load(sys.stdin); DUR = cue["dur"]; N = int(DUR * SR); rng = np.random.default_rng(11)
bus = {k: np.zeros((N, 2)) for k in ("mus", "drum", "fx", "mroom", "froom")}
hz = lambda m: 440 * 2 ** ((m - 69) / 12)
T = lambda d: np.arange(int(d * SR)) / SR
def filt(x, lo=None, hi=None, order=2):
    if lo: x = sosfilt(butter(order, lo, "hp", fs=SR, output="sos"), x, axis=0)
    if hi: x = sosfilt(butter(order, hi, "lp", fs=SR, output="sos"), x, axis=0)
    return x
def put(name, t, x, g=1.0, pan=0.0, room=0.0):
    if x.ndim == 1: a = (pan + 1) * np.pi / 4; x = np.outer(x, [np.cos(a), np.sin(a)]) * 1.2
    i = int(round(t * SR)); x = x[max(0, -i):]; i = max(0, i); x = x[: max(0, N - i)] * g
    bus[name][i:i + len(x)] += x
    if room: bus["froom" if name == "fx" else "mroom"][i:i + len(x)] += x * room

# ---------- instruments ----------
def pad(notes, d):                                       # wide, slightly out of tune, slow to arrive
    t = T(d); x = np.zeros((len(t), 2))
    for m in notes:
        for c, det in ((0, -.09), (1, .09), (0, .03), (1, -.04)):
            f = hz(m + det); ph = 2 * np.pi * f * t + 1.6 * np.sin(2 * np.pi * .23 * t + c + m); x[:, c] += sum(np.sin(k * ph + k * c) / k ** 1.5 for k in range(1, 8))
    return filt(x, 140, 1100) * (np.clip(t / .9, 0, 1) * np.clip((d - t) / .9, 0, 1))[:, None] / len(notes)
def glass(m, d=2.4, v=1.0):                              # soft bell with a little tape wobble
    t = T(d); ph = 2 * np.pi * hz(m) * t + .5 * np.sin(2 * np.pi * 4.6 * t) * np.minimum(1, t / .4)
    return np.sin(ph + .9 * v * np.exp(-t * 5) * np.sin(3 * ph)) * np.exp(-t * 2.1) * np.minimum(1, t / .008) * np.clip((d - t) / .3, 0, 1)
def sub(m, d):
    t = T(d); return np.tanh(1.3 * np.sin(2 * np.pi * hz(m) * t + 1.2 * (1 - np.exp(-t * 30)))) * np.minimum(1, t / .01) * np.exp(-t * .7) * np.clip((d - t) / .12, 0, 1)
def kick():
    t = T(.4); return np.sin(2 * np.pi * (46 * t + 3.6 * (1 - np.exp(-t * 30)))) * np.exp(-t * 8) * np.minimum(1, t / .002)
def snap():
    t = T(.3); return filt(rng.normal(size=len(t)), 1100, 5200) * (np.exp(-t * 26) * .6 + np.exp(-t * 160))
def hat(d): t = T(.14); return filt(rng.normal(size=len(t)), 7000, 12500) * np.exp(-t / d)
def air(d, lo, hi, peak=.5):                             # a breath of moving air for the glides
    n = int(d * SR); x = rng.normal(size=n); out = np.zeros(n); p = np.linspace(0, 1, n); K = 8
    for k in range(K): c = lo * (hi / lo) ** (k / (K - 1)); out += filt(x, c * .7, c * 1.4) * np.exp(-((p * (K - 1) - k) / 1.6) ** 2)
    return out * np.where(p < peak, p / peak, (1 - p) / (1 - peak)) ** 2
def click(f=1500): t = T(.05); return np.sin(2 * np.pi * f * t) * np.exp(-t * 190) * .5 + filt(rng.normal(size=len(t)), 2200, 6500) * np.exp(-t * 300) * .5
def drop(m): t = T(.25); f = hz(m); return np.sin(2 * np.pi * (f * t + f * .35 * (1 - np.exp(-t * 40)) / 40)) * np.exp(-t * 18) * np.minimum(1, t / .003)
def soft(f=58, d=.45): t = T(d); return np.sin(2 * np.pi * (f * t + 1.6 * (1 - np.exp(-t * 24)))) * np.exp(-t * 9) * np.minimum(1, t / .003)

# ---------- music: Dbmaj9, Bbm9, Gbmaj9, Ab6, two seconds each ----------
CH = [(37, [56, 60, 63, 65]), (34, [56, 61, 60, 65]), (30, [58, 61, 65, 68]), (32, [56, 60, 63, 65])]
def bar_of(t): return CH[int(round(t / 2)) % 4]
for b in np.arange(0, 32, 2.0): put("mus", b - .25, pad(bar_of(b)[1], 2.95), .16 if 4 <= b < 8 else .25, room=.35)
put("mus", 31.0, pad([49, 56, 60, 63, 65], 4.2), .3, room=.4)
MEL = [(0, 3, 12), (.75, 2, 12), (1.25, 1, 12), (1.75, 0, 12)], [(.25, 2, 12), (1, 3, 12), (1.5, 1, 12)]
for b in np.arange(0, 31, 2.0):
    for s, i, o in MEL[int(b / 2) % 2]:
        if (b < 4 and s > .8) or 4 <= b < 5: continue
        put("mus", b + s, glass(bar_of(b)[1][i] + o, 2.4, .8), .042, (-.4, .4, -.15, .2)[i], .8)
for i, w in enumerate(sorted(cue["wins"], key=lambda w: w["out"])): put("mus", w["out"], glass([61, 63, 65, 68, 70, 73, 75, 77][i], 1.4), .05, (-.4, .4)[i % 2], .7)
def beat(a, z, full=True):
    for b in np.arange(a, z, 2.0):
        for s, g in ((0, 1), (1.25, .75)) if full else ((0, 1),):
            if b + s < z: put("drum", b + s, kick(), .3 * g); put("mus", b + s, sub(bar_of(b)[0] + (12 if bar_of(b)[0] < 32 else 0), .95 if s == 0 else .7), .17 * g)
        if b + 1 < z: put("drum", b + 1, snap(), .09, .05, .5)
        if full:
            for s in range(8):
                if b + s * .25 < z: put("drum", b + s * .25 + (.014 if s % 2 else 0), hat(.03 if s % 2 else .02), .034 if s % 2 else .02, .25)
            for s in (1.75, 1.8125, 1.875) if int(b / 2) % 2 else (): put("drum", b + s, hat(.012), .016, -.3)
beat(8, 10, False); beat(10, 23); beat(24, 28)                                   # out for the request at 23 s, out again for "room"
for i, t in enumerate(cue["buddies"]): put("mus", t, glass([77, 80, 82, 85][i], 1.6), .055, (-.3, .3)[i % 2], .8)
for i, m in enumerate((37, 49, 56, 63, 65, 72)): put("mus", 31.72 + i * .02, sub(m, 2.6) if m < 50 else glass(m, 3), .12 if m < 50 else .07, (i - 3) / 6, .7)
for t, m in ((32.25, 77), (32.5, 80), (32.75, 84)): put("mus", t, glass(m, 2.2), .035, .2, .9)

# ---------- effects ----------
for w in cue["wins"]:
    p = {"l": -.6, "r": .6}.get(w["side"][-1], 0); put("fx", w["t"] - .1, air(.45, 350, 1500, .3), .17, p, .2); put("fx", w["t"] + .1, soft(), .15, p * .4, .15)
    put("fx", w["out"] - .4, air(.45, 400, 2600, .8), .12, p * .5, .25); put("fx", w["out"], drop(61), .07, 0, .3)
put("fx", cue["pill"], soft(50, .6), .32, 0, .3); put("fx", cue["pill"], click(800), .12, 0, .3)
for t in cue["glides"]: put("fx", t - .05, air(1.0, 220, 1300, .35), .2, 0, .3)
for i, t in enumerate(cue["chips"]): put("fx", t + .05, drop(68 + i * 2), .055, (-.5, -.3, -.4, .5, .3, .4)[i], .4)
for t in cue["clicks"]: put("fx", t, click(1700), .3, 0, .08); put("fx", t + .08, click(1250), .14, 0, .08)
put("fx", cue["paste"], drop(65), .16, .4, .3); put("fx", cue["paste"], soft(80, .25), .15, .3, .1)
for i, t in enumerate(cue["photos"]): put("fx", t - .5, air(.55, 500, 2400, .75), .15, .4, .2); put("fx", t, drop((68, 72, 75)[i]), .17, -.2, .35)
put("fx", cue["drop"], soft(75, .3), .2, .3, .1); put("fx", cue["drop"], drop(61), .12, .3, .3)
put("fx", cue["pdf"], glass(80, 1.4), .07, .2, .6); put("fx", cue["pdf"], air(.6, 700, 2600, .4), .13, -.1, .2)
for t, m in ((23.14, 72), (23.3, 77), (25, 77), (25.14, 84)): put("fx", t, glass(m, 1.4), .07, 0, .6)    # "needs you" and "finished"
put("fx", 31.7, soft(48, .8), .3, 0, .4)

# ---------- mix ----------
def room(x):
    t = T(2.6); ir = filt(rng.normal(size=(len(t), 2)), 250, 3800) * np.exp(-t * 2.6)[:, None]; ir /= np.sqrt((ir ** 2).sum(0)); return np.stack([fftconvolve(x[:, c], ir[:, c])[:N] for c in (0, 1)], 1)
tt = np.arange(N) / SR
if os.environ.get("SONG"):                               # your song, cut from SONG_AT, brought to a set level, a touch quieter under the lonely line and the request
    raw = subprocess.run(["ffmpeg", "-v", "error", "-ss", os.environ.get("SONG_AT", "0"), "-t", str(DUR), "-i", os.environ["SONG"], "-f", "f32le", "-ac", "2", "-ar", str(SR), "-"], stdout=subprocess.PIPE, check=True).stdout
    song = np.frombuffer(raw, np.float32).reshape(-1, 2)[:N]; assert len(song) > N * .98, "the song ends before the film does: choose an earlier SONG_AT"
    song = np.pad(song.astype(float), ((0, N - len(song)), (0, 0))); song *= 10 ** ((float(os.environ.get("SONG_DB", "-9")) - 14) / 20) / np.sqrt((song ** 2).mean())
    music = 2 * song * np.interp(tt, [0, 4, 4.3, 5.7, 6.1, 22.9, 23.2, 24.4, 24.7], [1, 1, .7, .7, 1, 1, .75, .75, 1])[:, None]
else:
    hush = np.interp(tt, [0, 3.9, 4.15, 5.6, 6.6, 22.9, 23.2, 24, 24.6], [1, 1, .4, .4, 1, 1, .7, .7, 1])[:, None]
    music = filt((bus["mus"] + bus["drum"] + room(bus["mroom"]) * .45), None, 7500) * hush
eff = bus["fx"] + room(bus["froom"]) * .45
fade = (np.clip(tt / .25, 0, 1) * np.clip((DUR - tt) / 1.6, 0, 1))[:, None]
rms = lambda x: 20 * np.log10(np.sqrt((x ** 2).mean()) + 1e-9)
print("music %.1f dB, effects %.1f dB" % (rms(music), rms(eff)), file=sys.stderr)
for name, x in (("film", music * .5 + eff), ("effects", eff)):
    x = filt(x, 28) * fade; x = x / np.abs(x).max() * .9
    wavfile.write(f"{OUT}/{name}.wav", SR, (x * 32767).astype(np.int16))
