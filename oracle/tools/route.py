#!/usr/bin/env python3
"""route.py MAP REC START NEXT OUT BOT=.. [SECS=20] [KEEP=1: use the measured distances again] [WRITE=plan file]: a short order for everything in a level, from a finished run (REC, START..NEXT).

The bot measures (DG_BOT_NET) what can be reached before every key and lever of the run and all walking distances. From that: what every stop
needs, then an order of all stops (counted items, keys, weapons, armour, monsters far from everything else, needed levers, exit) by local search.
Prints the order; with WRITE= the route stops are added to the plan of the level."""
import json, os, random, re, subprocess, sys, time
m, rec, S, X, out = sys.argv[1], os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), os.path.abspath(sys.argv[5]); opt = dict(a.split('=', 1) for a in sys.argv[6:]); BOT = os.path.abspath(opt['BOT']); ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
D2 = m.startswith('map')      # Doom II: MAP is map01 .. map32
NAME = m if D2 else f'e{m[0]}m{m[1]}'
PLAN = next((f for f in (f'{ROOT}/oracle/plans/{n}{NAME}.txt' for n in ('nc_', '')) if os.path.exists(f)), None)
def bot(**x):
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_MAP=str(int(m[3:])) if D2 else m, DG_BOT_REPLAY=rec, DG_BOT_FROM='1000000000', DG_TICS=str(X + 2), **x)
    if not D2 and m[0] != '1': e['DG_BOT_EPISODE'] = m[0]
    if PLAN: e['DG_BOT_PLAN'] = PLAN
    subprocess.run(['nice', BOT, '-iwad', os.path.expanduser('~/Downloads/' + ('DOOM2.WAD' if D2 else 'Doom1.WAD' if m[0] == '1' else 'DOOM.WAD'))], env=e, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
bot(DG_BOT_EVENTS=out + '.ev')
KEYS = {'BKEY', 'YKEY', 'RKEY', 'BSKU', 'YSKU', 'RSKU'}; LIFT = {10, 21, 53, 54, 62, 87, 88, 89, 95, 120, 121, 122, 123}
SPR = re.findall(r'SPR_(\w+)', open(ROOT + '/doomgeneric/doomgeneric/info.h').read().split('typedef enum')[1])
HAND = json.load(open(ROOT + '/oracle/plans/hand.json')).get(m, {}) if os.path.exists(ROOT + '/oracle/plans/hand.json') else {}      # rules made by hand: "add" stops, "need" [a, b]: a needs b, "glue" [a, b]: b directly after a
evs = []; seen = set(); cards = 0      # lines shot at from far away count only when a hand rule asks for them ("add")
for l in open(out + '.ev'):
    w = l.split(); t = int(w[0])
    if t < S or t >= X - 5: continue
    if w[1] == 'line' and (float(w[3][2:]) < 130 or 'l' + w[2] in HAND.get('add', []) or 'l' + w[2] in HAND.get('same', {})) and w[2] not in seen: seen.add(w[2]); evs.append((t, 'l', int(w[2]), int(w[10]), int(w[11])))
    elif w[1] == 'card' and int(w[2]) > cards: cards = int(w[2]); evs.append((t, 'c', cards, int(w[4]), int(w[5])))
for a, (b, x, y) in HAND.get('same', {}).items(): evs = [(e[0], 'l', b, x, y) if e[1] == 'l' and 'l%d' % e[2] == a else e for e in evs]      # "same": {"l1": [2, x, y]}: line 2, used from x,y, does what line 1 did in the run
ts = sorted({t for e in evs for t in (e[0] - 1, e[0] + 110) if S + 5 < t < X - 80} | {S + 5, X - 75}); ts = [t for i, t in enumerate(ts) if not i or t - ts[i - 1] > 8 or t == X - 75]
open(out + '.net', 'w').write(f's {S + 2}\n' + ''.join(f'l {e[2]}\n' for e in evs if e[1] == 'l') + ''.join(f't {t}\n' for t in ts))
if not ('KEEP' in opt and os.path.exists(out + '.dist')): bot(DG_BOT_NET=out + '.net', DG_BOT_NETOUT=out + '.dist')
P = {}; R = []; D = {}
for l in open(out + '.dist'):
    w = l.split()
    if w[0] == 'P': P[int(w[1])] = (w[2], int(w[3]), int(w[4]), int(w[5]), int(w[6]), int(w[7]))
    elif w[0] == 'R': R.append((int(w[1]), int(w[2]), {int(a): int(b) for a, b in (q.split(':') for q in w[3:])}))
    elif w[0] == 'D':
        d = D.setdefault(int(w[1]), {})
        for q in w[2:]:
            a, b = q.split(':'); a = int(a); b = int(b)
            if b < d.get(a, 10 ** 9): d[a] = b
name = lambda i: SPR[P[i][5]] if P[i][0] in 'iu' else P[i][0] + str(P[i][5] if P[i][0] in 'lx' else P[i][1]); line = {P[i][5]: i for i in P if P[i][0] == 'l'}
keyat = lambda e: min((i for i in P if P[i][0] == 'u' and name(i) in KEYS), key=lambda i: abs(P[i][2] - e[3]) + abs(P[i][3] - e[4]), default=None)
stop = {}; [stop.setdefault(k, line.get(e[2]) if e[1] == 'l' else keyat(e)) for k, e in enumerate(evs)]
need = {}; first = {}
for t, dr, q in R:
    for i in q: first.setdefault(i, (t, dr))
def seg(x, y, a, b):
    dx, dy = b[1] - a[1], b[2] - a[2]; u = max(0, min(1, ((x - a[1]) * dx + (y - a[2]) * dy) / max(1, dx * dx + dy * dy))); return ((a[1] + u * dx - x) ** 2 + (a[2] + u * dy - y) ** 2) ** .5
walked = [(int(w[0]), int(w[2]), int(w[3])) for w in map(str.split, open(out + '.ev')) if w[1] == 'pos' and S < int(w[0]) < X]; got = {}; hidden = []
gain = [int(w[0]) for w in map(str.split, open(out + '.ev')) if w[1] in ('item', 'card') and S + 5 < int(w[0]) < X]      # when the run took something
for i in P:                         # what the run had at some moment cannot need anything that came later
    if P[i][0] == 'i' or P[i][0] == 'u' and name(i) in KEYS:
        t = min((b[0] for a, b in zip(walked, walked[1:]) if b[0] - a[0] < 80 and seg(P[i][2], P[i][3], a, b) < 60 and any(a[0] - 1 <= g <= b[0] + 1 for g in gain)), default=None); got[i] = t      # really walked over it
        if t and (i not in first or first[i][0] > t + 40):
            if i not in first or i not in D: hidden.append(i)
            first[i] = (t, 1)
for k, e in enumerate(evs):
    if stop[k] is not None and first.get(stop[k], (10 ** 9,))[0] > e[0]: first[stop[k]] = (e[0], 1)
for i, (t, dr) in first.items():
    b = [k for k, e in enumerate(evs) if e[0] < t]
    if b and stop[b[-1]] is not None and stop[b[-1]] != i: need[i] = stop[b[-1]]
for k in range(1, len(evs)):        # two levers shortly after each other: probably both are needed for what opens then
    if evs[k][1] == evs[k - 1][1] == 'l' and evs[k][0] - evs[k - 1][0] < 525 and None not in (stop[k], stop[k - 1]) and stop[k] != stop[k - 1]: need[stop[k]] = stop[k - 1]
HAND = json.load(open(ROOT + '/oracle/plans/hand.json')).get(m, {}) if os.path.exists(ROOT + '/oracle/plans/hand.json') else {}      # rules made by hand: "add" stops, "need" [a, b]: a needs b, "glue" [a, b]: b directly after a
def pt(q): return line[int(q[1:])] if q[0] == 'l' and q[1:].isdigit() else next(i for i in P if P[i][0] == 'm' and f'm{P[i][2]},{P[i][3]}' == q) if q[0] == 'm' and ',' in q else next(i for i in P if P[i][0] in 'iu' and f'{name(i)}@{P[i][2]},{P[i][3]}' == q)
HAND['drop'] = [q for q in HAND.get('drop', []) if not (q[0] == 'l' and q[1:].isdigit() and int(q[1:]) not in line)]      # the run does without this lever already
glue = [(pt(a), pt(b)) for a, b in HAND.get('glue', [])]; need.update({pt(a): pt(b) for a, b in HAND.get('need', [])}); need = {a: b for a, b in need.items() if b not in {pt(q) for q in HAND.get('drop', [])} and a not in {pt(q) for q in HAND.get('drop', [])}}      # "drop": lines the run only happened to walk over
WANT = KEYS | {'ARM1', 'ARM2', 'BPAK', 'SOUL', 'MEGA', 'SGN2', 'SHOT', 'MGUN', 'LAUN', 'PLAS', 'BFUG', 'CSAW', 'PINV', 'PSTR', 'PINS'}
st = [i for i in P if (P[i][0] == 'i' or P[i][0] == 'u' and (name(i) in WANT or D2)) and i in first and i in D]      # Doom II: every item is to be touched
ex = [i for i in P if P[i][0] == 'x' and i in first]; exi = ex[-1] if ex else None
if len(ex) > 1: ex.sort(key=lambda i: first[i][0]); lp = [l.split() for l in open(out + '.ev') if ' pos ' in l and S < int(l.split()[0]) < X]; lx, ly = int(lp[-1][2]), int(lp[-1][3]); exi = min(ex, key=lambda i: abs(P[i][2] - lx) + abs(P[i][3] - ly))
for a in list(D):       # a door that shut again, a teleporter: the way back is taken to be as long as the way there
    for b in list(D):
        if a != b and b not in D[a] and a in D[b]: D[a][b] = D[b][a] + 1500
dd = lambda a, b: D.get(a, {}).get(b, 30000); start = {}
for t, dr, q in R: 
    if t == R[0][0]: start.update({i: min(q[i], start.get(i, 10 ** 9)) for i in q})
sd = lambda i: start.get(i, 3000 + min((dd(j, i) + start[j] for j in list(start)[:40]), default=10 ** 6) // 2)
mons = [i for i in P if P[i][0] == 'm' and i in first and i in D]; reps = []
for i in mons:
    if min((max(dd(j, i), dd(i, j)) for j in st + reps), default=10 ** 6) > 450: reps.append(i)
def close(q):
    q = set(q)
    while True:
        n = {need[i] for i in q if i in need} - q
        if not n: return q
        q |= n
for i in {pt(q) for q in HAND.get('add', [])} | {i for g in glue for i in g}:
    if i in D and i in first: st += [i] * (i not in st)
    else: hidden.append(i); first.setdefault(i, (S + 6, 1))      # not reachable on foot: beside the closest stop
st = sorted(close(st + reps + ([exi] if exi is not None else [])) - {exi}); 
def cost(o):
    c = sd(o[0]) if o else 0; pos = {i: k for k, i in enumerate(o)}
    for a, b in zip(o, o[1:]): c += dd(a, b)
    if exi is not None and o: c += dd(o[-1], exi)
    return c + sum(20000 for a, b in glue if pos.get(b, 0) != pos.get(a, 0) + 1) + sum(20000 for i in o if i in need and need[i] in pos and pos[need[i]] > pos[i])
def search(o, secs, rnd):
    t0 = time.time(); c = cost(o); best = (c, o[:]); T = 600.
    while time.time() - t0 < secs:
        T = 600 * (1 - (time.time() - t0) / secs) ** 2 + 1; n = len(o); a = rnd.randrange(n); l = min(n - a, rnd.choice((1, 1, 1, 2, 3, 5, 8, 13))); seg = o[a:a + l]; rest = o[:a] + o[a + l:]; b = rnd.randrange(len(rest) + 1)
        if rnd.random() < .3: seg = seg[::-1]
        q = rest[:b] + seg + rest[b:]; k = cost(q)
        if k <= c or rnd.random() < 2.718 ** ((c - k) / T): o, c = q, k
        if c < best[0]: best = (c, o[:])
    return best
its = [l.split() for l in open(out + '.ev') if S < int(l.split()[0]) < X]; near = lambda i: next((int(w[0]) for w in its if w[1] == 'pos' and abs(int(w[2]) - P[i][2]) < 200 and abs(int(w[3]) - P[i][3]) < 200 and int(w[0]) >= first.get(i, (0,))[0] - 120), 10 ** 9)
old = sorted(st, key=near); c0 = cost(old); c, o = min(search(old, float(opt.get('SECS', 20)) / 2, random.Random(k)) for k in range(2))
if opt.get('ORDER') == 'run': c, o = c0, old[:]        # the order of the run itself: only the fights and what is picked up on the way change
for i in sorted(set(mons) - set(o), key=lambda i: min(dd(j, i) for j in o)):      # every other monster right after the stop it stands next to, but not before what opens the way to it
    k0 = max([o.index(need[i])] if need.get(i) in o else [-1]); k = min(range(max(k0, 0), len(o)), key=lambda k: dd(o[k], i) + dd(i, o[k + 1] if k + 1 < len(o) else exi if exi is not None else o[k]) + (10 ** 6 if k + 1 < len(o) and (o[k], o[k + 1]) in glue else 0)); o.insert(k + 1, i)
for i in sorted(hidden, key=lambda i: first[i][0]):       # not reachable by walking alone: next to the closest stop, after what the run needed for it
    if i in o: continue
    k0 = o.index(need[i]) if need.get(i) in o else 0; k = min(range(k0, len(o)), key=lambda k: abs(P[o[k]][2] - P[i][2]) + abs(P[o[k]][3] - P[i][3])); o.insert(k + 1, i)
walk = 0; pp = None
for w in its:
    if w[1] == 'pos':
        if pp: walk += ((int(w[2]) - pp[0]) ** 2 + (int(w[3]) - pp[1]) ** 2) ** .5
        pp = int(w[2]), int(w[3])
print(f'{NAME} run {(X - S) // 2100}:{(X - S) // 35 % 60:02d}, walked {walk:.0f}; order of the run {c0}, best order {c}; {len(o)} stops with {len(mons)} monsters, exit {exi is not None and name(exi)}')
miss = [i for i in P if (P[i][0] == 'i' or name(i) in WANT) and i not in st]; print('  never reachable by walking:', ' '.join(f'{name(i)}@{P[i][2]},{P[i][3]}' for i in miss) or '-', '| placed by hand rule:', ' '.join(f'{name(i)}@{P[i][2]},{P[i][3]}' for i in hidden if i in o) or '-', '| monsters:', ' '.join(f'{P[i][2]},{P[i][3]}' for i in P if P[i][0] == 'm' and i not in first) or '-')
print('  needs:', ' '.join(f'{name(a)}@{P[a][2]},{P[a][3]}<-' + '/'.join(sorted({name(i) + (f'@{P[i][2]},{P[i][3]}' if P[i][0] != 'l' else '') for i in need if need[i] == a and i in st + [exi]})[:9]) for a in sorted(set(need.values()), key=lambda a: first.get(a, (0,))[0]) if any(need[i] == a for i in st + [exi] if i in need)))
tok = [('Rl%d' % P[i][5]) if P[i][0] == 'l' else ('Rm%d,%d' if P[i][0] == 'm' else 'Ri%d,%d') % P[i][2:4] for i in o]; print('  route:', ' '.join(f'{a}({name(i)})' for a, i in zip(tok, o)))
STEP = {pt(q): k for q, k in HAND.get('step', {}).items()}; tok = [f'Rk{STEP[i]}' if i in STEP else t for t, i in zip(tok, o)]      # "step": {"l511": 0}: this lever or item is reached by manoeuvre 0 (S token) of the plan
for l, before in HAND.get('insert', []):        # "insert": ["l195", ["m928,800", ..]]: a line the run never used, crossed or pressed before the first of these stops
    k = min((k for k, i in enumerate(o) if f'{P[i][0]}{P[i][2]},{P[i][3]}' in before), default=None)
    if k is not None: tok.insert(k, 'R' + l); o = list(o); o.insert(k, o[k])
json.dump({'tokens': tok, 'xy': [P[i][2:4] for i in o], 'names': [name(i) for i in o], 'exit': P[exi][2:4] if exi is not None else None, 'cost': cost(o), 'was': c0, 'walked': walk, 'D': [[min(dd(a, b), 10 ** 6) for b in o] for a in o], 'dexit': [min(dd(a, exi), 10 ** 6) if exi is not None else 0 for a in o]}, open(out + '.json', 'w'))
if 'WRITE' in opt:      # the plan's manoeuvres and levers stay, an older route in it goes
    keep = [t for t in open(PLAN).read().split() if t[0] != 'R'] if PLAN else []; open(opt['WRITE'], 'w').write(' '.join(keep + tok) + '\n')
