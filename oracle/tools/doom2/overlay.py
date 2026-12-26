#!/usr/bin/env python3
"""overlay.py WAD MAP BOTLOG OUT.png [tic0 tic1]: draw bot trajectory (colour = time) over the map render."""
import sys, struct, os
sys.path.insert(0, os.path.dirname(__file__))
import wadmap
from PIL import Image, ImageDraw
wad, name, log, out = sys.argv[1:5]
t0 = int(sys.argv[5]) if len(sys.argv) > 5 else 0
t1 = int(sys.argv[6]) if len(sys.argv) > 6 else 10**9
m = wadmap.maps_of(wadmap.load_wad(wad))[name]
V = wadmap.rec(m['VERTEXES'], '<hh')
xs = [v[0] for v in V]; ys = [v[1] for v in V]
dim = max(max(xs) - min(xs), max(ys) - min(ys)); sc = min(1.0, 2600 / dim); M = 40
P = lambda x, y: ((x - min(xs)) * sc + M, (max(ys) - y) * sc + M + 30)
base = os.path.join(os.path.dirname(wad) if False else os.environ.get('MAPS',os.path.expanduser('~/doom_maps/shareware')), name + '.png')
img = Image.open(base).convert('RGB'); d = ImageDraw.Draw(img)
pts = []; marks = []
for ln in open(log):
    if ln.startswith('#'):
        p = ln.split()
        if 'stuck' in ln: marks.append((int(p[1]), float(p[6]), float(p[7]), (255, 255, 0)))
        continue
    t, x, y, a = ln.split(); t = int(t)
    if t0 <= t <= t1: pts.append((t, x and float(x), float(y)))
n = len(pts)
for i in range(1, n):
    f = i / max(1, n - 1)
    col = (int(255 * f), int(200 * (1 - abs(2 * f - 1))), int(255 * (1 - f)))
    d.line([P(pts[i-1][1], pts[i-1][2]), P(pts[i][1], pts[i][2])], fill=col, width=3)
for t, x, y, c in marks:
    if t0 <= t <= t1:
        px, py = P(x, y); d.ellipse([px-7, py-7, px+7, py+7], outline=c, width=2)
img.save(out)
print(n, 'points')
