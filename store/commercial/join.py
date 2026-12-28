"""Frames -> video. Pictures of the same frame (f00012_0.jpg, f00012_1.jpg, ...) are averaged: that is the motion blur.
  python3 join.py FRAMES_DIR OUT.mp4"""
import glob, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
import numpy as np
from PIL import Image
D, OUT = sys.argv[1:3]
groups = {}
for f in sorted(glob.glob(D + "/f*.jpg")): groups.setdefault(f.rsplit("_", 1)[0], []).append(f)
def one(fs):
    if len(fs) == 1: return Image.open(fs[0]).convert("RGB").tobytes()
    s = np.zeros((1080, 1920, 3), np.uint16)
    for f in fs: s += np.asarray(Image.open(f).convert("RGB"))
    return ((s + len(fs) // 2) // len(fs)).astype(np.uint8).tobytes()
ff = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "1920x1080", "-r", "60", "-i", "-", "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
    "-c:v", "libx264", "-preset", "medium", "-crf", "15", "-profile:v", "high", "-g", "60", "-bf", "2", "-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", OUT], stdin=subprocess.PIPE)
L = [groups[k] for k in sorted(groups)]
with ThreadPoolExecutor(3) as ex:
    for i in range(0, len(L), 24):
        for b in ex.map(one, L[i:i + 24]): ff.stdin.write(b)
ff.stdin.close(); sys.exit(ff.wait())
