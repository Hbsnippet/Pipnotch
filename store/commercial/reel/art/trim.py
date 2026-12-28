import glob, sys
from PIL import Image
for f in glob.glob(sys.argv[1] + "/n-*.png"): a = Image.open(f).convert("RGBA"); a.crop(a.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox()).save(f)
