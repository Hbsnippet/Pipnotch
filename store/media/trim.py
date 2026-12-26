# Cuts each capture to the notch itself, and prints the sizes slides.js needs.
import glob, json, os
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../out/media'))
from PIL import Image
import numpy as np
sz={}
for f in sorted(glob.glob('cut/*.png')):
    im=Image.open(f).convert('RGBA'); a=np.array(im)[:,:,3]
    ys,xs=np.where(a>200)
    if len(xs)==0: print('EMPTY',f); continue
    im=im.crop((xs.min(),ys.min(),xs.max()+1,ys.max()+1)); im.save('cut/t_'+f.split('/')[-1]) if '/t_' not in f else None
    sz[f.split('/')[-1][:-4]]=[im.width/6,im.height/6]
print(json.dumps(sz))
