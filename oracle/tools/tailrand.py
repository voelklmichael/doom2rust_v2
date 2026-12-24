#!/usr/bin/env python3
"""tailrand.py MAP N [W=4] [FROM=second] [SUF=x] [TAG=x] [SEED=n] [GO=1]: better endings of a level (no cheats), by small steps. Run it in the working directory of the search:
sweep/<map>/best.{json,txt} the best run, plans/<map>.txt its plan, tt/f<episode>.txt the health/armour every level starts with, bot_B15 the bot; writes tr/<map><SUF>/result.json.
A good run is replayed up to a random moment after the last counted thing (or after FROM), then the bot finishes with random settings and another order of the leftovers
(plan tokens Ri/Rl, DG_BOT_SKIP for those that may stay) or likes and dislikes for places (DG_BOT_BIAS). The fastest complete runs are kept and changed further. Runs that only
count as incomplete because first-aid packs could be taken again (health below 100 at the exit) are kept too: another timing of the last seconds is often enough."""
import json, os, random, re, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
R = os.getcwd() + '/'; ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); m, N = sys.argv[1], int(sys.argv[2]); o = dict(a.split('=') for a in sys.argv[3:]); W = int(o.get('W', 4)); D = R + 'tr/' + m + o.get('SUF', ''); os.makedirs(D, exist_ok=True)
b = json.load(open(R + f'sweep/{m}/best.json')); BASE = R + f'sweep/{m}/best.txt'; SLACK = int(o.get('SLACK', 0))
if 'BASE' in o: BASE = os.path.abspath(o['BASE']); b.update(start=int(o['START']), next=int(o['START']) + b['next'] - b['start'])      # an episode joined so far, in which this level goes wrong after DEAD seconds: finish it with what the player really has
S = b['start']; ha = [l.split()[2] for l in open(R + f'tt/f{m[0]}.txt') if l.split()[:1] == [m]][-1].replace('/', ','); ha = o.get('HA', ha); rnd = random.Random(int(o.get('SEED', 5))); lock = threading.Lock()
T = open(ROOT + '/oracle/tools/slices.py').read(); k = T.index("{'P_"); SP = eval(T[k:T.index('}', k) + 1]); SP['P_TAIL'] = [300, 700, 1000, 1400, 1500, 2500]
WAD = os.path.expanduser('~/Downloads/' + ('Doom1.WAD' if m[0] == '1' else 'DOOM.WAD')); plan = open(R + f'plans/{m}.txt').read(); open(D + '/noroute.txt', 'w').write(' '.join(t for t in plan.split() if not re.match(r'R[a-z]', t)) + '\n')
def play(src, frm, out, par, bias, pl, ev=None, skip='', tics=None):
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_LEFT='1', DG_BOT_MAP=m, DG_BOT_PLAN=pl, DG_BOT_REPLAY=src, DG_BOT_FROM=str(frm), DG_BOT_START=f'{m},{ha}', DG_TICS=str(tics or b['next'] + 100 + SLACK), DG_BOTOUT=out, **par)
    if m[0] != '1': e['DG_BOT_EPISODE'] = m[0]
    if m in ('13', '25', '36'): e['DG_BOT_SECRET'] = '1'
    if bias: e['DG_BOT_BIAS'] = bias
    if ev: e['DG_BOT_EVENTS'] = ev
    if skip: e['DG_BOT_SKIP'] = skip
    p = subprocess.run(['nice', '-n', '15', R + 'bot_B15', '-iwad', WAD], env=e, stdin=subprocess.DEVNULL, capture_output=True); t = (p.stdout + p.stderr).decode(errors='replace')
    q = re.search('nc: (.*)', t); return (dict(x.split('=') for x in q[1].split() if '=' in x) if q else {}), (len(re.findall('owed=1', t)), len(re.findall(r'spr=6[89] at \S+ owed=1', t))), [(int(x), int(y)) for x, y in re.findall(r'left item type=\d+ spr=\d+ at (-?\d+),(-?\d+) owed=1', t)]
full = lambda s: s.split('/')[0] == s.split('/')[1]
play(BASE, 99999999, D + '/x.txt', {}, '', R + f'plans/{m}.txt', D + '/base.ev'); L = 0; pos = []
for w in map(str.split, open(D + '/base.ev')):
    if len(w) > 2 and S <= int(w[0]) < b['next']:
        if w[1] in ('kill', 'item'): L = int(w[0])
        elif w[1] == 'pos': pos.append((int(w[0]), int(w[2]), int(w[3])))
TAG = o.get('TAG', ''); F0 = S + int(o['FROM']) * 35 if 'FROM' in o else L - 350; pos = [p for p in pos if p[0] >= F0]; best = [dict(b, file=BASE)]; old = json.load(open(D + '/result.json')) if o.get('GO') and os.path.exists(D + '/result.json') else []; best += [q for q in old if S < q['next'] < b['next'] and os.path.exists(q['file'])]; best.sort(key=lambda q: q['next']); print(m, 'last counted', (L - S) // 35, 'exit', (b['next'] - S) // 35, 'owed', b['owed'], flush=True); st = [0, 0]
L0 = max(S + 5, F0) if 'FROM' in o else L; _, _, LEFT = play(BASE, L0 + 2, D + '/x.txt', {}, '', R + f'plans/{m}.txt', tics=L0 + 5)
LV = {}; pp = (0, 0)       # levers and lines the saved ending used, with the place where the player stood
for w in map(str.split, open(D + '/base.ev')):
    if len(w) > 2 and w[1] == 'pos': pp = (int(w[2]), int(w[3]))
    elif len(w) > 2 and w[1] == 'line' and L0 <= int(w[0]) < b['next']: LV[f'Rl{w[2]}'] = pp
XY = {**{f'Ri{x},{y}': (x, y) for x, y in LEFT}, **LV, **{k: tuple(map(int, k[2:].split(','))) for k in o.get('EXTRA', '').split(';') if k}};      # EXTRA=Rm<x>,<y>;..: more stops, such as a monster that is better left until there is health and ammo
HEAD = ' '.join(t for t in plan.split() if not re.match(r'R[a-z]', t)); P0, P1 = pos[0][1:], pos[-1][1:]; print(m, 'leftovers', len(LEFT), 'levers', len(LV), flush=True)
STEP = {tuple(map(int, a.split('@')[1].split(','))): v for a, v in json.load(open(ROOT + '/oracle/plans/hand.json')).get(m, {}).get('step', {}).items() if '@' in a}
def tour():       # a short way over all leftovers from the last counted thing to the exit, on distances with noise
    q = [k for k in XY if k[1] in 'im' or rnd.random() < .3]; n = {k: rnd.uniform(-1, 1) * 500 for k in q}; g = lambda a, c: ((a[0] - c[0]) ** 2 + (a[1] - c[1]) ** 2) ** .5; pt = {k: (XY[k][0] + n[k], XY[k][1] + rnd.uniform(-1, 1) * 500) for k in q}; rnd.shuffle(q)
    c = lambda o: sum(g(u, v) for u, v in zip([P0] + [pt[k] for k in o], [pt[k] for k in o] + [P1])); z = c(q)
    for _ in range(3000):
        a, e = sorted((rnd.randrange(len(q) + 1), rnd.randrange(len(q) + 1))); o2 = q[:a] + q[a:e][::-1] + q[e:]; y = c(o2)
        if y < z: q, z = o2, y
    return q
def change(q):
    q = q[:]; 
    if len(q) > 1:
        a = rnd.randrange(len(q)); l = rnd.choice((1, 1, 2, 3)); g = q[a:a + l]; del q[a:a + l]; k = rnd.randrange(len(q) + 1); q[k:k] = g if rnd.random() < .7 else g[::-1]
    return q
def one(i):
    with lock:
        s = best[min(int(rnd.expovariate(.7)), len(best) - 1)]; frm = rnd.randint(F0, max(F0 + 1, S + int(o['DEAD']) * 35 if 'DEAD' in o and s['file'] == BASE else s['next'] - 200)); par = {k: str(rnd.choice(v)) for k, v in SP.items() if rnd.random() < .35}
        c = [rnd.choice(pos) for _ in range(rnd.choice((0, 1, 1, 2, 3)))]; bias = ';'.join(f'{x},{y},{rnd.choice((-4000, -1500, -600, 600, 1500, 4000))}' for _, x, y in c); pl = rnd.choice((R + f'plans/{m}.txt', D + '/noroute.txt'))
    perm, skip = None, s.get('skip', [])
    if s.get('soft') and rnd.random() < .7: perm = s.get('perm'); skip = s.get('skip', []); frm = rnd.randint(max(F0, s['next'] - 700), s['next'] - 60)      # only the way to the exit again, with other timing
    elif LEFT and i % 4:
        with lock:
            perm = change(s['perm']) if s.get('perm') and rnd.random() < .6 else tour(); bias = ''
            if s.get('perm') is None or rnd.random() < .3: skip = rnd.sample(LEFT, min(len(LEFT), rnd.randint(0, b['owed'])))
        perm = [k for k in perm if XY[k] not in [tuple(q) for q in skip]]; 
        if s.get('perm') is None: frm = rnd.randint(F0, L0 + 350)
    if perm: pl = f'{D}/p{TAG}{i % 64}.txt'; open(pl, 'w').write(HEAD + ' ' + ' '.join(f'Rk{STEP[XY[k]]}' if k[1] == 'i' and XY[k] in STEP else k for k in perm) + '\n')
    f = f'{D}/r{TAG}{i}.txt'; r, owed, _ = play(s['file'], frm, f, par, bias, pl, skip=';'.join(f'{x},{y}' for x, y in skip)); owed, aid = owed; ok = r.get('result') == 'exit' and int(r.get('next', 0)) > S and full(r['kills']) and full(r['items']) and owed - aid <= b['owed']; soft = ok and owed > b['owed']
    with lock:
        st[0] += 1; st[1] += ok and not soft
        if ok and all(int(r[k]) >= int(v) for k, v in zip(('health', 'armor'), o.get('MIN', '0,0').split(','))) and int(r['next']) < b['next'] + SLACK - 100 * soft and (int(r['next']), soft) not in [(q['next'], q.get('soft', False)) for q in best]:
            if int(r['next']) < min([q['next'] for q in best if q.get('soft', False) == soft and not ('DEAD' in o and q['file'] == BASE)] or [10 ** 9]): print('   nearly:' if soft else '', f"{i} {(int(r['next']) - S) / 35:.1f} owed {owed} health {r['health']} from {(frm - S) // 35} {'order' if perm else 'bias'}", flush=True)
            best.append(dict(next=int(r['next']), start=S, owed=owed, file=f, end=r, par=par, perm=perm, skip=skip, soft=soft)); best.sort(key=lambda q: q['next'] + 200 * q.get('soft', False) + 10 ** 6 * ('DEAD' in o and q['file'] == BASE))
            for q in best[12:]:
                if q['file'].startswith(D): q['dead'] = 1
            del best[12:]
        elif os.path.exists(f): os.remove(f)
        json.dump([q for q in best if q['file'].startswith(D) and not q.get('soft')], open(D + '/result.json', 'w'))
list(ThreadPoolExecutor(W).map(one, range(N))); print(m, 'tried', st[0], 'complete', st[1], 'best', round((min([q['next'] for q in best if not q.get('soft')] or [b['next']]) - S) / 35, 1), 'was', round((b['next'] - S) / 35, 1))
