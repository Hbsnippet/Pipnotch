"""Turns the raw 3D renders into oil paintings (brush strokes, canvas, cracked varnish).  python3 paint.py RAW_DIR OUT_DIR"""
import os, sys
from multiprocessing import Pool
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter as gf, uniform_filter as uf, map_coordinates as mc
from scipy.spatial import cKDTree
RAW, OUT = sys.argv[1:3]; W, H = 1920, 1080; os.makedirs(OUT, exist_ok=True)
NAMES = {1: "fallen", 3: "creation", 4: "angel", 5: "cherubs", 6: "horn", 7: "flying", 8: "hands", 13: "eye", 14: "back"}
def kuwahara(a, r):                                      # keeps edges, melts everything else into dabs of paint
    g = a @ np.float32([.3, .59, .11]); best = np.full(g.shape, 1e9, np.float32); out = a.copy(); s = r // 2 + 1
    for dy in (-s, s):
        for dx in (-s, s):
            m = np.roll(uf(g, r + 2), (dy, dx), (0, 1)); v = np.roll(uf(g * g, r + 2), (dy, dx), (0, 1)) - m * m; k = v < best; best = np.where(k, v, best)
            for c in range(3): q = np.roll(uf(a[..., c], r + 2), (dy, dx), (0, 1)); out[..., c][k] = q[k]
    return out
def cracks(rng, n, w):
    p = rng.random((n, 2)) * [H + 80, W + 80] - 40; yy, xx = np.mgrid[0:H, 0:W].astype(np.float32); wob = [gf(rng.normal(size=(H, W)).astype(np.float32), 7) * 70 for _ in (0, 1)]
    d, _ = cKDTree(p).query(np.stack([yy + wob[0], xx + wob[1]], -1).reshape(-1, 2), k=2, workers=1); return np.clip(1 - (d[:, 1] - d[:, 0]).reshape(H, W) / w, 0, 1).astype(np.float32)
def paint(n):
    rng = np.random.default_rng(n); a = np.asarray(Image.open(f"{RAW}/s{n}.png").convert("RGB").resize((W, H), Image.LANCZOS), np.float32) / 255
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32); f = lambda s: gf(rng.normal(size=(H, W)).astype(np.float32), s) * s
    dy, dx = yy + f(5) * 5, xx + f(5) * 5; a = np.stack([mc(a[..., c], (dy, dx), order=1, mode="nearest") for c in range(3)], -1)
    a *= 1 + .10 * f(14)[..., None]; a += f(22)[..., None] * np.float32([.05, .02, -.02])                      # uneven pigment
    a = kuwahara(kuwahara(np.clip(a, 0, 1), 6), 3)
    g = gf(a @ np.float32([.3, .59, .11]), 5); gy, gx = np.gradient(g); th = np.arctan2(gy, gx) + np.pi / 2; mag = np.hypot(gx, gy); flat = np.exp(-mag * 260); ang = f(60) * 2.2
    vx, vy = np.cos(th) * (1 - flat) + np.cos(ang) * flat, np.sin(th) * (1 - flat) + np.sin(ang) * flat; L = np.hypot(vx, vy) + 1e-4; vx, vy = vx / L, vy / L
    noise = gf(rng.normal(size=(H, W)).astype(np.float32), 1.1); lic = np.zeros((H, W), np.float32)                 # bristle marks that follow the shapes
    for k in range(-9, 10): lic += mc(noise, (yy + vy * k * 1.7, xx + vx * k * 1.7), order=1, mode="wrap")
    lic /= lic.std(); ey, ex = np.gradient(gf(lic, .6)); a *= (1 + .085 * (ex + ey) + .028 * lic)[..., None]
    weave = np.sin(xx * 1.55) * np.sin(yy * 1.55); a *= (1 + .018 * weave)[..., None]
    lum = a @ np.float32([.3, .59, .11]); ck = np.maximum(cracks(rng, 1500, 1.5), .7 * cracks(rng, 7000, 1.3)) * np.clip(f(40) * 1.6 + .55, 0, 1) * np.clip(lum * 1.8, .15, 1); a *= (1 - .42 * ck)[..., None]
    a = np.clip((a - .5) * 1.12 + .5, 0, 1); Image.fromarray((a * 255 + .5).astype(np.uint8)).save(f"{OUT}/{NAMES[n]}.jpg", quality=93)
def cut(n, name):                                        # things that stand in front of other things keep their transparency
    im = Image.open(f"{RAW}/s{n}.png").convert("RGBA"); im.convert("RGBa").resize((W, H), Image.LANCZOS).convert("RGBA").save(f"{OUT}/{name}.png")
if __name__ == "__main__":
    with Pool(4) as p: p.map(paint, NAMES)
    for n in (3, 7): a = Image.open(f"{OUT}/{NAMES[n]}.jpg"); a.putalpha(Image.open(f"{RAW}/s{n}.png").convert("RGBA").resize((W, H), Image.LANCZOS).getchannel("A")); a.save(f"{OUT}/{NAMES[n]}-cut.png")
    cut(9, "marble"); cut(11, "plant"); Image.open(f"{RAW}/s10.png").convert("RGB").resize((W, H), Image.LANCZOS).save(f"{OUT}/room.png")
