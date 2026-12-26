#!/usr/bin/env python3
"""pathmap.py WAD MAP POS EVENTS START END OUT.png t1,t2,..: the way taken (DG_POS), in slices ending at the given seconds, on dimmed maps"""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wadmap
from PIL import Image, ImageDraw, ImageEnhance
wad, name, pos, ev, a, b, out, cuts = sys.argv[1:9]; a, b = int(a), int(b); cuts = [0] + [int(float(c) * 35) for c in cuts.split(',')] + [b - a]
V = wadmap.rec(wadmap.maps_of(wadmap.load_wad(wad))[name]['VERTEXES'], '<hh'); xs = [v[0] for v in V]; ys = [v[1] for v in V]
sc = min(1.0, 2600 / max(max(xs) - min(xs), max(ys) - min(ys))); P = lambda x, y: ((x - min(xs)) * sc + 40, (max(ys) - y) * sc + 70)
base = Image.open(os.path.expanduser(f'~/doom_maps/full/{name}.png')).convert('RGB'); base = base.crop((0, 0, base.width - 270, base.height)); base.paste((8, 8, 12), (0, 0, base.width, 32)); base = ImageEnhance.Brightness(ImageEnhance.Color(base).enhance(.35)).enhance(.55)
pts = {}
for l in open(pos):
    w = l.split(); t = int(w[0]) - a
    if 0 <= t < b - a - 60: pts[t] = (int(w[1]), int(w[2]))
E = [(int(w[0]) - a, w[1], int(w[2]), int(w[4]), int(w[5])) for w in map(str.split, open(ev)) if w[1] in ('kill', 'item') and a <= int(w[0]) < b]
ts = sorted(pts); f1, f2 = wadmap.font(44), wadmap.font(30); tm = lambda t: f'{t // 35 // 60}:{t // 35 % 60:02d}'; tiles = []
for lo, hi in zip(cuts, cuts[1:]):
    im = base.copy(); d = ImageDraw.Draw(im); q = [t for t in ts if lo <= t <= hi]
    for u, v in zip(q, q[1:]):
        if abs(pts[u][0] - pts[v][0]) + abs(pts[u][1] - pts[v][1]) > 100: continue        # teleporter
        f = (v - lo) / max(1, q[-1] - lo); d.line([P(*pts[u]), P(*pts[v])], fill=(int(60 + 195 * f), int(170 + 40 * (1 - abs(2 * f - 1)) - 90 * f), int(255 * (1 - f) + 30)), width=5)
    k = [e for e in E if lo <= e[0] < hi]
    for t, kind, n, x, y in k:
        x, y = P(x, y)
        if kind == 'item': d.ellipse([x - 13, y - 13, x + 13, y + 13], fill=(60, 255, 120), outline=(0, 0, 0), width=2)
        else: d.ellipse([x - 5, y - 5, x + 5, y + 5], fill=(255, 60, 60))
    for t, col, s in ((q[0], (90, 170, 255), 'from'), (q[-1], (255, 90, 30), 'to')):
        x, y = P(*pts[t]); d.ellipse([x - 20, y - 20, x + 20, y + 20], outline=col, width=6); d.text((x + 24, y - 18), s, fill=(255, 255, 255), font=f2, stroke_width=4, stroke_fill=(0, 0, 0))
    ks = max([e[2] for e in E if e[1] == 'kill' and e[0] < hi] or [0]) - max([e[2] for e in E if e[1] == 'kill' and e[0] < lo] or [0]); it = max([e[2] for e in E if e[1] == 'item' and e[0] < hi] or [0]) - max([e[2] for e in E if e[1] == 'item' and e[0] < lo] or [0])
    d.text((40, 20), f'{tm(lo)} to {tm(min(hi, b - a))}', fill=(255, 255, 255), font=f1); d.text((40, 76), f'{ks} monsters, {it} counted items', fill=(210, 210, 215), font=f2); tiles.append(im)
w, h = tiles[0].size; H = 130; o = Image.new('RGB', (2 * w + 20, H + (h + 20) * ((len(tiles) + 1) // 2)), (8, 8, 12)); d = ImageDraw.Draw(o)
d.text((40, 24), f'{name} {wadmap.MAPNAMES[name]}: the way taken, {tm(b - a)}', fill=(255, 255, 255), font=wadmap.font(54)); d.text((40, 92), 'Line: blue = early, orange = late in each picture.  Green dot: counted item picked up.  Red dot: where the player stood at a kill.', fill=(210, 210, 215), font=f2)
for i, t in enumerate(tiles): o.paste(t, ((i % 2) * (w + 20), H + (i // 2) * (h + 20)))
o.resize((o.width * 2 // 3, o.height * 2 // 3), Image.LANCZOS).save(out, optimize=True)
