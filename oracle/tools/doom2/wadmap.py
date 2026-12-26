#!/usr/bin/env python3
"""Render every map of a Doom IWAD as an annotated 2D PNG + a JSON/markdown summary.
usage: wadmap.py IWAD OUTDIR [--skill N]   (skill 1..3: 1=ITYTD/HNTR 2=HMP 3=UV/NM, default 2 => 'hurt me plenty')
"""
import struct, sys, re, json, math, os, collections
import numpy as np
from PIL import Image, ImageDraw, ImageFont

def load_wad(path):
    d = open(path, 'rb').read()
    ident, n, off = struct.unpack_from('<4sii', d, 0)
    lumps = []
    for i in range(n):
        p, s, name = struct.unpack_from('<ii8s', d, off + 16 * i)
        lumps.append((name.rstrip(b'\0').decode('ascii').upper(), d[p:p + s]))
    return lumps

def maps_of(lumps):
    out = {}
    for i, (n, _) in enumerate(lumps):
        if re.fullmatch(r'E\dM\d|MAP\d\d', n) and i + 1 < len(lumps) and lumps[i + 1][0] == 'THINGS':
            out[n] = {nm: dat for nm, dat in lumps[i + 1:i + 11]}
    return out

def rec(data, fmt):
    sz = struct.calcsize(fmt)
    return [struct.unpack_from(fmt, data, i) for i in range(0, len(data) - sz + 1, sz)]

# ---------------- line specials -----------------
KEY = {  # special -> key colour
    26: 'blue', 32: 'blue', 99: 'blue', 133: 'blue',
    27: 'yellow', 34: 'yellow', 136: 'yellow', 137: 'yellow',
    28: 'red', 33: 'red', 134: 'red', 135: 'red'}
MANUAL_DOOR = {1, 26, 27, 28, 31, 32, 33, 34, 117, 118}
REMOTE_DOOR = {2, 3, 4, 16, 29, 42, 46, 50, 61, 63, 75, 76, 86, 90, 99, 103, 105, 106, 107, 108, 109, 110,
               111, 112, 113, 114, 115, 116, 133, 134, 135, 136, 137}
LIFT = {10, 21, 62, 88, 120, 121, 122, 123}
EXIT = {11, 51, 52, 124}
TELE = {39, 97, 125, 126}
SWITCH = {7, 9, 11, 14, 15, 18, 20, 21, 23, 29, 33, 41, 42, 43, 45, 49, 50, 51, 55, 60, 61, 62, 63, 64, 66, 67,
          68, 69, 70, 71, 78, 99, 101, 102, 103, 111, 112, 113, 114, 115, 116, 118, 122, 123, 127, 131, 132,
          133, 134, 135, 136, 137, 138, 139, 140}
HAZARD_SEC = {4, 5, 7, 11, 16}
SECRET_SEC = {9}

# ---------------- things ------------------------
ENEMY = {3004: 'Z', 9: 'S', 3001: 'I', 3002: 'D', 58: 'P', 3006: 'L', 3005: 'C', 3003: 'B', 69: 'K', 65: 'H',
         66: 'R', 67: 'M', 68: 'A', 64: 'V', 71: 'E', 84: 'W', 7: 'X', 16: 'Y', 72: 'k'}
ENEMY_NAME = {3004: 'zombieman', 9: 'shotgun guy', 3001: 'imp', 3002: 'demon', 58: 'spectre', 3006: 'lost soul',
              3005: 'cacodemon', 3003: 'baron', 69: 'hell knight', 65: 'chaingunner', 66: 'revenant',
              67: 'mancubus', 68: 'arachnotron', 64: 'arch-vile', 71: 'pain elemental', 84: 'wolf SS',
              7: 'spider mastermind', 16: 'cyberdemon', 72: 'commander keen'}
BOSSES = {7, 16, 3003, 69}
KEYS = {5: 'blue', 40: 'blue', 6: 'yellow', 39: 'yellow', 13: 'red', 38: 'red'}
SKULL = {38, 39, 40}
WEAPON = {2001, 2002, 2003, 2004, 2005, 2006, 82}
AMMO = {2007, 2008, 2010, 2047, 2048, 2049, 2046, 17, 8}
HEALTH = {2011, 2012, 2014}
ARMOR = {2015, 2018, 2019}
POWER = {2013, 83, 2022, 2023, 2024, 2025, 2026, 2045}
BARREL = 2035
COL = dict(blue=(70, 120, 255), yellow=(255, 225, 40), red=(255, 50, 50))

MAPNAMES = {}
for n, t in enumerate("""Hangar|Nuclear Plant|Toxin Refinery|Command Control|Phobos Lab|Central Processing|Computer Station|Phobos Anomaly|Military Base
Deimos Anomaly|Containment Area|Refinery|Deimos Lab|Command Center|Halls of the Damned|Spawning Vats|Tower of Babel|Fortress of Mystery
Hell Keep|Slough of Despair|Pandemonium|House of Pain|Unholy Cathedral|Mt. Erebus|Limbo|Dis|Warrens
Hell Beneath|Perfect Hatred|Sever the Wicked|Unruly Evil|They Will Repent|Against Thee Wickedly|And Hell Followed|Unto the Cathedral|Fear""".replace('\n', '|').split('|')):
    MAPNAMES[f'E{n // 9 + 1}M{n % 9 + 1}'] = t
for n, t in enumerate("""Entryway|Underhalls|The Gantlet|The Focus|The Waste Tunnels|The Crusher|Dead Simple|Tricks and Traps|The Pit|Refueling Base|Circle of Death
The Factory|Downtown|The Inmost Dens|Industrial Zone|Suburbs|Tenements|The Courtyard|The Citadel|Gotcha!|Nirvana|The Catacombs|Barrels o' Fun|The Chasm|Bloodfalls|The Abandoned Mines|Monster Condo|The Spirit World|The Living End|Icon of Sin|Wolfenstein|Grosse""".replace('\n', '|').split('|')):
    MAPNAMES[f'MAP{n + 1:02d}'] = t

def font(sz):
    for p in ('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', '/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf'):
        if os.path.exists(p):
            return ImageFont.truetype(p, sz)
    return ImageFont.load_default(sz)

def sector_fill(img, edges, bbox, color, alpha=1.0, hatch=False):
    """even-odd fill of edge set (pixel coords) into numpy img"""
    H, W, _ = img.shape
    x0 = max(int(math.floor(bbox[0])) - 1, 0); x1 = min(int(math.ceil(bbox[2])) + 1, W - 1)
    y0 = max(int(math.floor(bbox[1])) - 1, 0); y1 = min(int(math.ceil(bbox[3])) + 1, H - 1)
    h, w = y1 - y0 + 1, x1 - x0 + 2
    tog = np.zeros((h, w), np.int32)
    for (ax, ay, bx, by) in edges:
        if ay == by: continue
        if ay > by: ax, ay, bx, by = bx, by, ax, ay
        r0 = int(math.ceil(ay - 0.5)); r1 = int(math.ceil(by - 0.5))
        if r1 <= r0: continue
        rows = np.arange(r0, r1)
        xs = ax + (rows + 0.5 - ay) * (bx - ax) / (by - ay)
        cols = np.ceil(xs - 0.5).astype(int)
        ok = (rows >= y0) & (rows <= y1)
        rows, cols = rows[ok], np.clip(cols[ok], x0, x1 + 1)
        np.add.at(tog, (rows - y0, cols - x0), 1)
    mask = (np.cumsum(tog, axis=1) % 2).astype(bool)[:, :w - 1]
    if hatch:
        yy, xx = np.mgrid[y0:y1 + 1, x0:x1 + 1]
        mask &= ((xx + yy) % 8) < 3
    sub = img[y0:y1 + 1, x0:x1 + 1]
    c = np.array(color, np.float32)
    sub[mask] = (sub[mask] * (1 - alpha) + c * alpha).astype(np.uint8)

def liquid_of(flat):
    if flat.startswith('NUKAGE'): return 'nukage', (60, 200, 60)
    if re.match(r'SLIME(0[1-4]|09|1[0-2])', flat): return 'slime', (150, 170, 50)
    if flat.startswith('LAVA'): return 'lava', (240, 110, 20)
    if flat.startswith('BLOOD'): return 'blood', (150, 20, 20)
    if flat.startswith('FWATER'): return 'water', (40, 90, 200)
    return None, None

def render(name, m, outdir, skill_flag, iwad_name):
    V = [(x, y) for x, y in rec(m['VERTEXES'], '<hh')]
    L = rec(m['LINEDEFS'], '<7H')
    SD = rec(m['SIDEDEFS'], '<hh8s8s8sH')
    SE = rec(m['SECTORS'], '<hh8s8shhh')
    TH = rec(m['THINGS'], '<hhhhh')
    xs = [v[0] for v in V]; ys = [v[1] for v in V]
    minx, maxx, miny, maxy = min(xs), max(xs), min(ys), max(ys)
    dim = max(maxx - minx, maxy - miny)
    sc = min(1.0, 2600 / dim)
    M = 40
    W = int((maxx - minx) * sc) + 2 * M; H = int((maxy - miny) * sc) + 2 * M + 30
    P = lambda x, y: ((x - minx) * sc + M, (maxy - y) * sc + M + 30)
    img = np.zeros((H, W, 3), np.uint8); img[:] = (8, 8, 12)

    def tex(b): return b.rstrip(b'\0').decode('ascii', 'replace').upper()
    front = lambda l: SD[l[5]][5] if l[5] != 0xFFFF else None
    back = lambda l: SD[l[6]][5] if l[6] != 0xFFFF else None

    # tags targeted by remote actions
    door_tag = {}; lift_tags = set()
    for l in L:
        if l[4] in REMOTE_DOOR and l[6] != 0xFFFF or l[3] in REMOTE_DOOR:
            if l[3] in REMOTE_DOOR and l[4]: door_tag[l[4]] = KEY.get(l[3], 'none')
        if l[3] in LIFT and l[4]: lift_tags.add(l[4])

    # ---- sector fills
    sec_edges = collections.defaultdict(list)
    for l in L:
        f, b = front(l), back(l)
        if f is None: continue
        if b is not None and b == f: continue
        a = P(*V[l[0]]); c = P(*V[l[1]])
        sec_edges[f].append((a[0], a[1], c[0], c[1]))
        if b is not None: sec_edges[b].append((a[0], a[1], c[0], c[1]))
    liquids = collections.Counter()
    for si, s in enumerate(SE):
        ed = sec_edges.get(si)
        if not ed: continue
        bb = (min(min(e[0], e[2]) for e in ed), min(min(e[1], e[3]) for e in ed),
              max(max(e[0], e[2]) for e in ed), max(max(e[1], e[3]) for e in ed))
        light = 20 + int(s[4] / 255 * 22)
        sector_fill(img, ed, bb, (light, light, light + 6))
        flat = tex(s[2]); lname, lcol = liquid_of(flat)
        if lname: sector_fill(img, ed, bb, lcol, 0.55); liquids[lname] += 1
        if s[5] in HAZARD_SEC: sector_fill(img, ed, bb, (255, 60, 60), 0.9, hatch=True)
        if s[5] in SECRET_SEC: sector_fill(img, ed, bb, (255, 200, 80), 0.35)
        if s[6] in lift_tags: sector_fill(img, ed, bb, (60, 190, 190), 0.45)
    pil = Image.fromarray(img); dr = ImageDraw.Draw(pil)

    # ---- lines
    layers = collections.defaultdict(list)
    counts = collections.Counter()
    switches = []
    for li, l in enumerate(L):
        a = P(*V[l[0]]); c = P(*V[l[1]]); seg = (a, c)
        fs = SE[SD[l[5]][5]] if l[5] != 0xFFFF else None
        bs = SE[SD[l[6]][5]] if l[6] != 0xFFFF else None
        sp = l[3]
        sw = any(tex(SD[s][i]).startswith(('SW1', 'SW2')) for s in (l[5], l[6]) if s != 0xFFFF for i in (2, 3, 4))
        if fs and bs:
            fl, cl = max(fs[0], bs[0]), min(fs[1], bs[1])
            opening = cl - fl; step = abs(fs[0] - bs[0])
            midtex = tex(SD[l[5]][4]) != '-' or tex(SD[l[6]][4]) != '-'
            closed = (fs[1] <= fs[0]) or (bs[1] <= bs[0])
            tagsec = [s for s in (fs, bs) if s[6] in door_tag and s[1] <= s[0] + 1]
            if sp in MANUAL_DOOR:
                layers['door'].append((seg, COL.get(KEY.get(sp), (230, 150, 50)), 4)); counts['door:' + KEY.get(sp, 'plain')] += 1
            elif tagsec:
                k = door_tag[tagsec[0][6]]
                layers['door'].append((seg, COL.get(k, (200, 120, 40)), 4)); counts['door:remote'] += 1
            elif closed:
                layers['door'].append((seg, (150, 100, 50), 3))
            elif l[2] & 0x20:
                layers['secret'].append((seg, (255, 130, 255), 3)); counts['secret_line'] += 1
            elif midtex or opening < 56:
                layers['window'].append((seg, (90, 230, 255), 3)); counts['window'] += 1
            elif step > 24:
                layers['ledge'].append((seg, (110, 130, 180), 2)); counts['ledge'] += 1
            else:
                layers['pass'].append((seg, (55, 55, 70), 1))
        elif fs:
            if l[2] & 0x20: layers['secret'].append((seg, (255, 130, 255), 3)); counts['secret_line'] += 1
            else: layers['wall'].append((seg, (225, 225, 225), 2))
        # specials
        if sp in EXIT: layers['exit'].append((seg, (40, 255, 90), 5)); counts['exit'] += 1
        elif sp in TELE: layers['tele'].append((seg, (190, 90, 255), 3)); counts['teleporter_line'] += 1
        elif (sp in SWITCH or sw) and sp not in MANUAL_DOOR:
            layers['switch'].append((seg, COL.get(KEY.get(sp), (255, 60, 220)), 5)); counts['switch'] += 1
            if l[4]: switches.append((seg, l[4]))
        elif sp and sp not in MANUAL_DOOR:
            layers['trigger'].append((seg, (200, 140, 40), 1)); counts['walk_trigger'] += 1
    for k in ('pass', 'trigger', 'ledge', 'wall', 'window', 'door', 'secret', 'tele', 'exit', 'switch'):
        for (a, c), col, w in layers[k]:
            w = w if w <= 1 else max(2, round(w * max(sc, 0.5)))
            dr.line([a, c], fill=col, width=w)
    # switch -> target sector link lines
    for (a, c), tag in switches:
        mid = ((a[0] + c[0]) / 2, (a[1] + c[1]) / 2)
        for si, s in enumerate(SE):
            if s[6] == tag and sec_edges.get(si):
                ed = sec_edges[si]
                cx = sum(e[0] + e[2] for e in ed) / (2 * len(ed)); cy = sum(e[1] + e[3] for e in ed) / (2 * len(ed))
                dr.line([mid, (cx, cy)], fill=(255, 60, 220), width=1)
                dr.ellipse([cx - 3, cy - 3, cx + 3, cy + 3], outline=(255, 60, 220))

    # ---- things
    fI = font(11); fS = font(15)
    tc = collections.Counter(); ec = collections.Counter(); keys_found = []; starts = []
    for (x, y, ang, t, fl) in TH:
        if fl & 16: continue            # multiplayer only
        if not (fl & skill_flag): continue
        px, py = P(x, y); r = 6
        if t in ENEMY:
            ec[ENEMY_NAME[t]] += 1
            col = (255, 40, 40) if t not in BOSSES else (255, 120, 0)
            rr = r + (3 if t in BOSSES else 0)
            dr.ellipse([px - rr, py - rr, px + rr, py + rr], fill=col, outline=(0, 0, 0))
            dr.text((px, py), ENEMY[t], fill=(255, 255, 255), font=fI, anchor='mm')
        elif t in KEYS:
            c = COL[KEYS[t]]; keys_found.append((KEYS[t], 'skull' if t in SKULL else 'card', x, y))
            rr = r + 4
            dr.polygon([(px, py - rr), (px + rr, py), (px, py + rr), (px - rr, py)], fill=c, outline=(255, 255, 255))
            if t in SKULL: dr.text((px, py), 's', fill=(0, 0, 0), font=fI, anchor='mm')
        elif t in (1, 2, 3, 4):
            starts.append((t, x, y)); dr.polygon([(px + 10 * math.cos(math.radians(ang)), py - 10 * math.sin(math.radians(ang))),
                (px + 7 * math.cos(math.radians(ang + 140)), py - 7 * math.sin(math.radians(ang + 140))),
                (px + 7 * math.cos(math.radians(ang - 140)), py - 7 * math.sin(math.radians(ang - 140)))], fill=(255, 255, 255), outline=(0, 0, 0))
        elif t == 14:
            dr.ellipse([px - 7, py - 7, px + 7, py + 7], outline=(190, 90, 255), width=2); tc['teleport destination'] += 1
        elif t in WEAPON:
            dr.rectangle([px - 5, py - 5, px + 5, py + 5], fill=(255, 150, 0), outline=(0, 0, 0)); tc['weapon'] += 1
        elif t in AMMO:
            dr.rectangle([px - 3, py - 3, px + 3, py + 3], fill=(170, 170, 170)); tc['ammo'] += 1
        elif t in HEALTH:
            dr.line([(px - 4, py), (px + 4, py)], fill=(60, 255, 100), width=3); dr.line([(px, py - 4), (px, py + 4)], fill=(60, 255, 100), width=3); tc['health'] += 1
        elif t in ARMOR:
            dr.rectangle([px - 4, py - 4, px + 4, py + 4], outline=(80, 160, 255), width=2); tc['armor'] += 1
        elif t in POWER:
            dr.regular_polygon((px, py, 7), 5, fill=(255, 80, 255), outline=(255, 255, 255)); tc['powerup'] += 1
        elif t == BARREL:
            dr.ellipse([px - 3, py - 3, px + 3, py + 3], fill=(150, 90, 30)); tc['barrel'] += 1

    # ---- title + legend
    dr.text((10, 6), f'{name}  {MAPNAMES.get(name, "")}   [{iwad_name}, things for skill flag {skill_flag}]', fill=(255, 255, 255), font=fS)
    LW = 270
    out = Image.new('RGB', (W + LW, max(H, 560)), (8, 8, 12)); out.paste(pil, (0, 0))
    d2 = ImageDraw.Draw(out); x0 = W + 12; y = 10
    def lg(col, label, kind='line'):
        nonlocal y
        if kind == 'line': d2.line([(x0, y + 7), (x0 + 28, y + 7)], fill=col, width=4)
        elif kind == 'box': d2.rectangle([x0 + 6, y + 1, x0 + 20, y + 14], fill=col)
        elif kind == 'circle': d2.ellipse([x0 + 6, y, x0 + 20, y + 14], fill=col)
        elif kind == 'diamond': d2.polygon([(x0 + 13, y), (x0 + 22, y + 7), (x0 + 13, y + 15), (x0 + 4, y + 7)], fill=col)
        d2.text((x0 + 40, y), label, fill=(220, 220, 220), font=fI); y += 19
    lg((225, 225, 225), 'solid wall'); lg((55, 55, 70), 'passable sector border'); lg((110, 130, 180), 'ledge (step > 24)')
    lg((90, 230, 255), 'window / grate / low gap'); lg((230, 150, 50), 'door'); lg(COL['blue'], 'blue door/switch'); lg(COL['yellow'], 'yellow door/switch')
    lg(COL['red'], 'red door/switch'); lg((255, 60, 220), 'switch / lever (+ link to target)'); lg((255, 130, 255), 'secret wall (flag)')
    lg((190, 90, 255), 'teleporter line'); lg((40, 255, 90), 'level exit'); lg((200, 140, 40), 'walk trigger (thin)')
    lg((60, 200, 60), 'nukage', 'box'); lg((150, 170, 50), 'slime', 'box'); lg((240, 110, 20), 'lava', 'box'); lg((150, 20, 20), 'blood (harmless)', 'box'); lg((40, 90, 200), 'water (harmless)', 'box')
    lg((255, 60, 60), 'damaging sector (hatched)', 'box'); lg((255, 200, 80), 'secret sector', 'box'); lg((60, 190, 190), 'lift (tagged)', 'box')
    y += 6
    lg((255, 40, 40), 'enemy (letter = type)', 'circle'); lg((255, 120, 0), 'boss-class', 'circle'); lg(COL['blue'], 'key (s=skull)', 'diamond')
    lg((255, 150, 0), 'weapon', 'box'); lg((170, 170, 170), 'ammo', 'box'); lg((60, 255, 100), 'health', 'box'); lg((80, 160, 255), 'armor', 'box')
    lg((255, 80, 255), 'powerup', 'box'); lg((150, 90, 30), 'barrel', 'circle'); lg((255, 255, 255), 'player start', 'circle')
    y += 6
    for nme, n in ec.most_common():
        d2.text((x0, y), f'{n:3d}  {nme}', fill=(255, 150, 150), font=fI); y += 14
    os.makedirs(outdir, exist_ok=True)
    out.save(os.path.join(outdir, f'{name}.png'), optimize=True)
    return dict(map=name, title=MAPNAMES.get(name, ''), enemies=dict(ec), enemy_total=sum(ec.values()),
                keys=keys_found, items=dict(tc), lines=dict(counts), liquids=dict(liquids),
                secret_sectors=sum(1 for s in SE if s[5] in SECRET_SEC), starts=starts)

if __name__ == '__main__':
    wad, outdir = sys.argv[1], sys.argv[2]
    skill = 2
    if '--skill' in sys.argv: skill = int(sys.argv[sys.argv.index('--skill') + 1])
    flag = {1: 1, 2: 2, 3: 4}[skill] if skill in (1, 2, 3) else 4
    maps = maps_of(load_wad(wad))
    summ = []
    for n in sorted(maps):
        r = render(n, maps[n], outdir, flag, os.path.basename(wad)); summ.append(r); print(n, r['enemy_total'], flush=True)
    json.dump(summ, open(os.path.join(outdir, 'summary.json'), 'w'), indent=1)
