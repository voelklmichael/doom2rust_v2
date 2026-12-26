# planmap.py MAP JSON OUT : the planned order of stops drawn on the level map
import sys, os, json
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
from PIL import Image, ImageDraw, ImageEnhance
m, js, out = sys.argv[1:4]; d0 = json.load(open(js)); name = f'E{m[0]}M{m[1]}'
V = wadmap.rec(wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM.WAD')))[name]['VERTEXES'], '<hh'); xs = [v[0] for v in V]; ys = [v[1] for v in V]
sc = min(1.0, 2600 / max(max(xs) - min(xs), max(ys) - min(ys))); P = lambda x, y: ((x - min(xs)) * sc + 40, (max(ys) - y) * sc + 70)
base = Image.open(os.path.expanduser(f'~/doom_maps/full/{name}.png')).convert('RGB'); base = base.crop((0, 0, base.width - 270, base.height)); base = ImageEnhance.Brightness(ImageEnhance.Color(base).enhance(.3)).enhance(.6); d = ImageDraw.Draw(base); f = wadmap.font
pts = [P(*q) for q in d0['xy']] + ([P(*d0['exit'])] if d0['exit'] else []); n = len(pts)
def col(g):
    c = [(70, 150, 255), (70, 220, 200), (250, 210, 70), (255, 110, 50)]; g *= 3; i = min(2, int(g)); return tuple(int(c[i][k] + (c[i + 1][k] - c[i][k]) * (g - i)) for k in range(3))
for i in range(n - 1): d.line([pts[i], pts[i + 1]], fill=col(i / n), width=4)
for i, (x, y) in enumerate(pts):
    nm = d0['names'][i] if i < n - 1 or not d0['exit'] else 'EXIT'; c = (255, 90, 90) if nm[0] == 'm' else (255, 220, 60) if nm[0] == 'l' and nm[1:].isdigit() else (255, 120, 255) if nm.endswith('KEY') or nm.endswith('SKU') else (120, 255, 150)
    d.ellipse([x - 15, y - 15, x + 15, y + 15], fill=c, outline=(0, 0, 0)); d.text((x, y), str(i + 1), fill=(0, 0, 0), font=f(17), anchor='mm')
d.text((20, 10), f'{name}: planned order, {d0["cost"]} units (run so far: {d0["was"]})', fill=(255, 255, 255), font=f(34)); base.save(out, optimize=True)
