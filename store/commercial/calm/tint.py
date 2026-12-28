"""Quieter copies of the made-up desktop windows: less colour, a little lilac mist, plus an out-of-focus copy.
  python3 tint.py ../assets/win ../assets/win-calm"""
import glob, os, sys
from PIL import Image, ImageEnhance, ImageFilter
src, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
for f in glob.glob(src + "/w*.png"):
    im = Image.open(f).convert("RGBA"); a = im.getchannel("A"); rgb = ImageEnhance.Color(im.convert("RGB")).enhance(.42)
    rgb = Image.blend(rgb, Image.new("RGB", im.size, (236, 231, 248)), .42); n = os.path.basename(f)[:-4]
    s = rgb.copy(); s.putalpha(a); s.save(f"{out}/{n}.png")
    pad = Image.new("RGBA", (im.width + 160, im.height + 160), (226, 220, 243, 0)); pad.paste(s, (80, 80), s)
    small = pad.resize((pad.width // 4, pad.height // 4)); small.convert("RGBa").filter(ImageFilter.GaussianBlur(6)).convert("RGBA").save(f"{out}/{n}-soft.png")
