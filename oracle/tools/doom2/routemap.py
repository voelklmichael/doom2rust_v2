import sys, os
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
from PIL import Image, ImageDraw, ImageEnhance
pos, ev, a, b, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
V = wadmap.rec(wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM.WAD')))['E1M5']['VERTEXES'], '<hh'); xs = [v[0] for v in V]; ys = [v[1] for v in V]
sc = min(1.0, 2600 / max(max(xs) - min(xs), max(ys) - min(ys))); P = lambda x, y: ((x - min(xs)) * sc + 40, (max(ys) - y) * sc + 70)
base = Image.open(os.path.expanduser('~/doom_maps/full/E1M5.png')).convert('RGB'); w0 = base.width - 270; base = base.crop((0, 0, w0, base.height)); base.paste((8, 8, 12), (0, 0, w0, 32)); base = ImageEnhance.Brightness(ImageEnhance.Color(base).enhance(.3)).enhance(.5)
S = [((64, -48), '4 armour bonuses'), ((912, 368), 'Health bonus, drop into the slime'), ((1190, 100), 'Slime room: 3 armour bonuses, back west'), ((352, 288), 'Side room: 2 armour bonuses, 1 health'), ((688, 800), 'Yellow key'), ((-648, 832), 'Yellow door, then the ring in the west'), ((-1152, 832), 'Levers: closets and the east door open'), ((-1888, 832), 'West secret: suit, then soul sphere'), ((-992, 1260), 'North lift'), ((-800, 1504), 'Star room: 7 items'), ((1536, 640), 'East secret: map, 2 armour bonuses'), ((192, 1090), 'Blue key, 5 items'), ((112, 1430), 'Stairs: 2 armour bonuses, lever'), ((0, 1576), 'Blue door'), ((-416, 1472), 'Hidden room: light goggles'), ((-288, 2480), 'Exit')]
f = wadmap.font; W = 720; o = Image.new('RGB', (w0 + W, base.height), (8, 8, 12)); o.paste(base, (0, 0)); d = ImageDraw.Draw(o); pts = {}
for l in open(pos):
    w = l.split(); t = int(w[0]) - a
    if 0 <= t < b - a - 60: pts[t] = (int(w[1]), int(w[2]))
q = sorted(pts); T = q[-1]
def col(g):
    c = [(70, 150, 255), (70, 220, 200), (250, 210, 70), (255, 110, 50)]; g *= 3; i = min(2, int(g)); return tuple(int(c[i][k] + (c[i + 1][k] - c[i][k]) * (g - i)) for k in range(3))
for u, v in zip(q, q[1:]):
    if abs(pts[u][0] - pts[v][0]) + abs(pts[u][1] - pts[v][1]) < 100: d.line([P(*pts[u]), P(*pts[v])], fill=col(v / T), width=5)
for l in open(ev):
    w = l.split()
    if w[1] == 'item' and a <= int(w[0]) < b: x, y = P(int(w[4]), int(w[5])); d.ellipse([x - 8, y - 8, x + 8, y + 8], fill=(60, 255, 120), outline=(0, 0, 0))
tm = lambda t: f'{t // 35 // 60}:{t // 35 % 60:02d}'
x0 = w0 + 20; d.text((x0, 40), f'E1M5 Phobos Lab: my route, {tm(b - a)}', fill=(255, 255, 255), font=f(38)); d.text((x0, 96), 'First recording: 14:53', fill=(210, 210, 215), font=f(28)); y = 170; prev = 0
for i, ((x, yy), name) in enumerate(S, 1):
    r = 110; near = [t for t in q if t >= prev and abs(pts[t][0] - x) < r and abs(pts[t][1] - yy) < r]; t = near[0] if near else None
    if t is not None: prev = t
    px, py = P(x, yy); d.ellipse([px - 24, py - 24, px + 24, py + 24], fill=(250, 250, 250), outline=(0, 0, 0), width=3); d.text((px, py), str(i), fill=(0, 0, 0), font=f(28), anchor='mm')
    d.ellipse([x0, y, x0 + 44, y + 44], fill=(250, 250, 250)); d.text((x0 + 22, y + 22), str(i), fill=(0, 0, 0), font=f(26), anchor='mm'); d.text((x0 + 60, y + 6), name, fill=(235, 235, 235), font=f(27)); d.text((x0 + 60, y + 38), tm(t) if t is not None else '?', fill=(160, 160, 170), font=f(22)); y += 82
y += 20
for g in range(400): d.line([(x0 + g, y), (x0 + g, y + 18)], fill=col(g / 400))
d.text((x0, y + 26), 'start', fill=(210, 210, 215), font=f(24)); d.text((x0 + 350, y + 26), 'exit', fill=(210, 210, 215), font=f(24)); d.ellipse([x0, y + 70, x0 + 16, y + 86], fill=(60, 255, 120)); d.text((x0 + 28, y + 62), 'counted item picked up', fill=(210, 210, 215), font=f(24))
o.save(out, optimize=True)
