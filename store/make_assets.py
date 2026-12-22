"""Make the Store logos (store/assets/*.png) from src-tauri/icons/icon.png.

Run from the repo root:  python store/make_assets.py   (needs Pillow). The PNGs are committed,
so CI doesn't need Pillow; re-run only when the app icon changes.
Names follow MSIX resource rules: Name.scale-200.png, Name.targetsize-32_altform-unplated.png.
CI's makepri builds resources.pri so Windows picks the right size.
"""
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = Image.open(ROOT / "src-tauri/icons/icon.png").convert("RGBA")
OUT = ROOT / "store/assets"
OUT.mkdir(exist_ok=True)

def canvas(w, h, icon_frac):
    """Transparent w×h with the icon centred, icon side = icon_frac × the shorter side."""
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    s = max(1, round(min(w, h) * icon_frac))
    ic = SRC.resize((s, s), Image.LANCZOS)
    im.paste(ic, ((w - s) // 2, (h - s) // 2), ic)
    return im

# name: (base w, base h, icon fraction, scales)
TILES = {
    "StoreLogo": (50, 50, 1.0, (100, 200, 400)),
    "Square44x44Logo": (44, 44, 1.0, (100, 200, 400)),
    "Square71x71Logo": (71, 71, 0.66, (100, 200, 400)),
    "Square150x150Logo": (150, 150, 0.6, (100, 200, 400)),
    "Wide310x150Logo": (310, 150, 0.66, (100, 200, 400)),
    "Square310x310Logo": (310, 310, 0.6, (100, 200)),
}
for name, (w, h, f, scales) in TILES.items():
    for sc in scales:
        canvas(round(w * sc / 100), round(h * sc / 100), f).save(OUT / f"{name}.scale-{sc}.png")

# Taskbar / Start list / file icons: exact pixel sizes, plated (default) and unplated.
for t in (16, 24, 32, 48, 256):
    im = canvas(t, t, 1.0)
    im.save(OUT / f"Square44x44Logo.targetsize-{t}.png")
    im.save(OUT / f"Square44x44Logo.targetsize-{t}_altform-unplated.png")
print("wrote", len(list(OUT.glob("*.png"))), "files to", OUT)
