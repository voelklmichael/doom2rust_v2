#!/usr/bin/env python3
"""tail.py MAP RUN START DIST PLAN OUT BOT=.. [HA=health,armour] [W=3] [N=24]: a short end for a finished run of a level.

From the moment the last counted item and the last monster are done: the shortest walk after which nothing left in the level can be picked up any more
(ammo, health and armour are full), then the exit. DIST: the distances measured by route.py. Writes OUT/result.json like slices.py."""
import json, os, random, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
m, run, S, dist, plan, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4], sys.argv[5], sys.argv[6]; opt = dict(a.split('=', 1) for a in sys.argv[7:]); BOT = os.path.abspath(opt['BOT']); os.makedirs(out, exist_ok=True)
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); SPR = re.findall(r'SPR_(\w+)', open(ROOT + '/doomgeneric/doomgeneric/info.h').read().split('typedef enum')[1])
def bot(tics, frm, pl, **x):
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_MAP=m, DG_BOT_REPLAY=run, DG_BOT_FROM=str(frm), DG_TICS=str(tics), DG_BOT_PLAN=pl, **x)
    if m[0] != '1': e['DG_BOT_EPISODE'] = m[0]
    if m in ('13', '25', '36'): e['DG_BOT_SECRET'] = '1'
    if 'HA' in opt: e['DG_BOT_START'] = m + ',' + opt['HA']
    return subprocess.run(['nice', BOT, '-iwad', os.path.expanduser('~/Downloads/' + ('Doom1.WAD' if m[0] == '1' else 'DOOM.WAD'))], env=e, stdin=subprocess.DEVNULL, capture_output=True, text=True).stderr
X = max(int(l.split()[0]) for l in open(run) if l[:1].isdigit())
bot(X, 10 ** 9, plan, DG_BOT_EVENTS=out + '/run.ev'); T = max(int(w[0]) for w in map(str.split, open(out + '/run.ev')) if w[1] in ('kill', 'item') and S + 5 < int(w[0]) <= X) + 6
P, D = {}, {}
for w in map(str.split, open(dist)):
    if w[0] == 'P': P[int(w[1])] = (w[2], int(w[4]), int(w[5]))
    elif w[0] == 'D':
        d = D.setdefault(int(w[1]), {})
        for q in w[2:]: a, b = map(int, q.split(':')); d[a] = min(b, d.get(a, 10 ** 9))
at = {(p[1], p[2]): i for i, p in P.items() if p[0] in 'iu'}; ex = [i for i, p in P.items() if p[0] == 'x']
steps = [w for w in open(plan).read().split() if w[0] in 'ST']; left = lambda o: [(SPR[int(a)], int(b), int(c), int(d)) for a, b, c, d in re.findall(r'left item type=\d+ spr=(\d+) at (-?\d+),(-?\d+) owed=(\d)', o)]
L = left(bot(T + 3, T, plan)); open(out + '/all.plan', 'w').write(' '.join(steps + [f'Ri{x},{y}' for _, x, y, _ in L]))
o = bot(T + 3, T, out + '/all.plan', DG_BOT_LEFT='1'); I = {k: int(v) for k, v in re.findall(r'(health|armor|bullets|shells|cells|rockets)=(\d+)', o)}
far = {int(a): int(b) for a, b in re.findall(r'(\d+):(-?\d+)', (re.search('^route:(.*)', o, re.M) or ['', ''])[1])}
GIVE = {'CLIP': ('bullets', 10), 'AMMO': ('bullets', 50), 'SHEL': ('shells', 4), 'SBOX': ('shells', 20), 'ROCK': ('rockets', 1), 'BROK': ('rockets', 5), 'CELL': ('cells', 20), 'CELP': ('cells', 100), 'SHOT': ('shells', 8), 'MGUN': ('bullets', 20),
        'LAUN': ('rockets', 2), 'PLAS': ('cells', 40), 'STIM': ('health', 10), 'MEDI': ('health', 25)}
MAX = {'bullets': 400, 'shells': 100, 'cells': 600, 'rockets': 100, 'health': 100}; must = [k for k, (n, x, y, w) in enumerate(L) if n not in GIVE and w]; can = [k for k, (n, x, y, w) in enumerate(L) if n in GIVE and far.get(k, -1) >= 0 and (x, y) in at]
print(m, 'done at', f'{(T - S) // 35 // 60}:{(T - S) // 35 % 60:02d}', I, 'usable', sum(w for *_, w in L), 'must', [L[k][:3] for k in must]); must = [k for k in must if far.get(k, -1) >= 0 and L[k][1:3] in at]
def dd(a, b): return D.get(at[L[a][1:3]], {}).get(at[L[b][1:3]], 10 ** 6)
def end(a): return min([D.get(at[L[a][1:3]], {}).get(e, 10 ** 5) for e in ex] or [0])
def cost(t):      # what the walk t costs; everything still usable after it counts as very far
    s = dict(I); c = 0; got = set()
    for a, b in zip([None] + t, t):
        c += far[b] if a is None else dd(a, b); got.add(b)
        if L[b][0] in GIVE: q, n = GIVE[L[b][0]]; s[q] = min(MAX[q], s[q] + n) if s[q] < MAX[q] else s[q]
    return c + (end(t[-1]) if t else 0) + 20000 * sum(1 for k in range(len(L)) if k in can and k not in got and s[GIVE[L[k][0]][0]] < MAX[GIVE[L[k][0]][0]]) + 20000 * sum(k not in got for k in must)
sys.stdout.reconfigure(line_buffering=True); R = random.Random(int(opt.get('SEED', 1))); al = can + must; tours = []
for rnd in range(5 if al else 0):
    t = R.sample(al, len(al)) if rnd else sorted(al, key=lambda k: far[k]); b = cost(t); hot = 3000.0
    for n in range(5000):
        u = t[:]; q = R.random(); hot *= .9988
        if q < .35 and u: u.pop(R.randrange(len(u)))
        elif q < .6 and len(u) < len(al): u.insert(R.randrange(len(u) + 1), R.choice([k for k in al if k not in u]))
        elif q < .8 and len(u) > 1: k = u.pop(R.randrange(len(u))); u.insert(R.randrange(len(u) + 1), k)
        elif len(u) > 1: i, j = sorted((R.randrange(len(u)), R.randrange(len(u)))); u[i:j + 1] = u[i:j + 1][::-1]
        c = cost(u)
        if c <= b or R.random() < 2.718 ** ((b - c) / max(1, hot)): t, b = u, c
    if (b, t) not in tours: tours.append((b, t))
tours = sorted(tours)[:3] or [(0, [])]
for b, t in tours: print('walk', b, ' '.join(f'{L[k][0]}@{L[k][1]},{L[k][2]}' for k in t))
jobs = []
for n in range(int(opt.get('N', 24))):
    k = min(n % 4, len(tours) - 1) if n % 4 < 3 else 0; f = f'{out}/t{n}'; open(f + '.plan', 'w').write(' '.join(steps + [f'Ri{L[q][1]},{L[q][2]}' for q in tours[k][1]]))
    jobs.append((f, {'P_TAIL': '6000', 'P_NEARI': R.choice(['0', '60', '120']), 'P_RLOOK': R.choice(['140', '180', '220', '260', '300']), 'P_PLAN': R.choice(['35', '70', '105']), 'P_LEDGE': R.choice(['7', '12'])}))
def go(j):
    f, x = j; o = bot(T + 7500, T, f + '.plan', DG_BOTOUT=f + '.txt', **x); q = re.search('nc: (.*)', o); r = dict(k.split('=') for k in q[1].split()) if q else {}; r['owed'] = len(re.findall('owed=1', o)); return f, r
fin = [(r['owed'], int(r['next']), f, r) for f, r in ThreadPoolExecutor(int(opt.get('W', 3))).map(go, jobs) if r.get('result') == 'exit' and int(r['next'])]
fin.sort(key=lambda q: q[:3]); json.dump([{'next': n, 'start': S, 'owed': w, 'file': f + '.txt', 'end': r} for w, n, f, r in fin], open(out + '/result.json', 'w'))
for w, n, f, r in fin[:5]: print('finished', f'{(n - S) // 35 // 60}:{(n - S) // 35 % 60:02d}', 'owed', w, 'health', r['health'], r['armor'], f)
