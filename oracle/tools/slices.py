#!/usr/bin/env python3
"""slices.py MAP REC START NEXT OUTDIR BOT=.. [SRC= START=: another recording and its start of the level] [W=8] [N=32] [BEAM=4] [SLICE=10] [FROM=0]: one level again, in slices of SLICE seconds.

REC is a finished run of the level (START..NEXT). In every slice many ways to fight and move are tried from the best BEAM runs so far; what counts is the
lead over REC: the time REC needed to get to the same place with the same keys, levers and items, KW (2.5) s for every monster more or less, a little for health."""
import bisect, glob, json, os, random, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor
m, rec, S, X, out = sys.argv[1], os.path.abspath(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), os.path.abspath(sys.argv[5]); opt = dict(a.split('=', 1) for a in sys.argv[6:])
W, N, BEAM, SL = (int(opt.get(k, v)) for k, v in (('W', 8), ('N', 32), ('BEAM', 4), ('SLICE', 10))); KW = float(opt.get('KW', 2.5)); KO = float(opt.get('KO', 4)); BOT = os.path.abspath(opt['BOT']); ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); os.makedirs(out, exist_ok=True); R = random.Random(int(opt.get('SEED', 1)))
SP = {'P_HOLD': [0, 100, 150, 200, 250, 300, 350, 400, 500, 700, 900], 'P_RLOOK': [140, 180, 220, 260, 320], 'P_DIV': [4, 5, 6, 7], 'P_LEDGE': [5, 7, 9, 12], 'P_PLAN': [35, 50, 70, 105, 140], 'P_SGDIST': [300, 500, 700, 900], 'P_DODGE': [10, 18, 26, 40], 'P_KEEP': [40, 60, 100, 160, 260],
      'P_NEARK': [0, 300, 700, 1000, 1500, 2500], 'P_NEARI': [50, 100, 250, 500, 800, 1200], 'P_ROCKET': [180, 250, 400, 99999, 99999, 99999, 99999], 'P_LOWHP': [25, 35, 45, 60], 'P_EVADEHP': [20, 60, 400, 1000, 1000]}
PLAN = next((f for f in (f'{ROOT}/oracle/plans/{n}e{m[0]}m{m[1]}.txt' for n in ('route_', 'nc_', '')) if os.path.exists(f)), None)
NET = json.load(open(opt['ROUTE'])) if 'ROUTE' in opt else None; V = float(opt.get('V', 400))      # ROUTE=<json of route.py>: what counts is how much of the route is left
if NET: PLAN = opt['PLAN']
def ahead(o, k, t):
    """lead of a run over the plan in s: planned length - what is left from here (400 units a second), - time, - KW s for every monster alive (and KO s for everything left that could be taken)"""
    q = re.search('^route:(.*)', o, re.M); w = [(int(a), int(b)) for a, b in (z.split(':') for z in q[1].split())] if q else []; leg = lambda d: min(d, 5000) if d >= 0 else 5000; w = [z for z in w if z[0] < len(NET['tokens'])]
    rem = leg(w[0][1]) + sum(leg(NET['D'][a][b]) for (a, _), (b, _) in zip(w, w[1:])) + leg(NET['dexit'][w[-1][0]]) if w else 0
    return (min(NET['cost'], 10 ** 6) - rem) / V - (t - S2) / 35 - KW * k, len(NET['tokens']) - len(w)
def play(src, frm, end, base, x):
    e = dict(os.environ, **({'DG_BOT_PLAN': PLAN} if PLAN else {}), DG_BOT_LEFT='1', DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_MAP=m, DG_BOT_REPLAY=src, DG_BOT_FROM=str(frm), DG_TICS=str(end), DG_BOTOUT=base + '.txt', DG_BOT_EVENTS=base + '.ev', **{k: str(v) for k, v in x.items()})
    if m[0] != '1': e['DG_BOT_EPISODE'] = m[0]
    if m in ('13', '25', '36'): e['DG_BOT_SECRET'] = '1'
    o = subprocess.run(['nice', BOT, '-iwad', os.path.expanduser('~/Downloads/' + ('Doom1.WAD' if m[0] == '1' else 'DOOM.WAD'))], env=e, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace').stdout
    q = re.search('nc: (.*)', o); r = dict(k.split('=') for k in q[1].split()) if q else {}; r['owed'] = len(re.findall('owed=1', o)); r['out'] = o if NET and end < 10 ** 8 else ''; return r
def track(f, last=False, S=S):
    """per second: (tic, x, y, kills, items, cards, tags moved)"""
    k = i = c = hp = ar = 0; tags = set(); r = []
    for l in open(f):
        w = l.split(); t = int(w[0])
        if t < S: continue
        if w[1] == 'level' and t > S + 100: break
        if w[1] == 'kill': k = int(w[2])
        elif w[1] == 'item': i = int(w[2])
        elif w[1] == 'card': c = int(w[2])
        elif w[1] == 'line': tags.add(w[8])
        elif w[1] == 'pos' or w[1] == 'stop' and last:
            if w[1] == 'pos': hp, ar = int(w[4]), int(w[5])
            r.append((t, int(w[2]), int(w[3]), k, i, c, frozenset(tags), hp, ar))
    return r
play(rec, 10 ** 9, X + 2, out + '/ref', {}); REF = track(out + '/ref.ev'); KT, IT = REF[-1][3], REF[-1][4]
def lead(tr, T0):
    """best place of REC that corresponds to the end of this run -> (index in REC, lead in s)"""
    t, x, y, k, i, c, tg = tr[-1][:7]; best = None
    for j in range(max(0, T0 - 3), min(len(REF), T0 + 120)):
        q = REF[j]
        if q[4] > i or q[5] > c or q[3] > k + 4 or not q[6] <= tg: break        # not ahead of the kills either: no running to the exit past monsters
        d = ((q[1] - x) ** 2 + (q[2] - y) ** 2) ** .5
        if d > 400: continue
        v = (q[0] - S) / 35 - d / 300 + KW * (k - q[3]) + .8 * (i - q[4])
        if best is None or v > best[1]: best = (j, v)
    if best is None: best = (T0, (REF[T0][0] - S) / 35 - 3 + KW * (k - REF[T0][3]) + .8 * (i - REF[T0][4]))
    return best[0], best[1] - (t - S2) / 35
S2 = int(opt.get('START', S)); frm = int(opt.get('FROM', 0)); beam = [(0, os.path.abspath(opt.get('SRC', rec)), S2 + frm * 35, int(opt.get('T0', frm)), {})]; n = 0; done = []; t0 = time.time()
def score(l, hp, ar): return l + min(hp, 120) * .03 + min(ar, 150) * .01 - max(0, 60 - hp) * .06
while beam:
    jobs = []
    for q in range(N):
        b = beam[q % len(beam)]; x = dict(b[4]) if R.random() < .5 else {}
        for k in R.sample(list(SP), R.choice([1, 2, 3])): x[k] = R.choice(SP[k])
        if 'P_HOLD' not in x: x['P_HOLD'] = R.choice(SP['P_HOLD'])
        n += 1; jobs.append((b, x, f'{out}/s{n}'))
    def go(j):
        b, x, f = j; r = play(b[1], b[2], b[2] + SL * 35 + 700, f, dict(x, DG_BOT_STOPAT=b[2] + SL * 35))
        if r.get('result') not in ('timeout',): return None
        tr = track(f + '.ev', True, S2); end = tr[-1][0]; T, l = (0, 0) if NET else lead(tr, b[3]); hp, ar = int(r['health']), int(r['armor']); alldone = r['kills'].split('/')[0] == r['kills'].split('/')[1] and r['items'].split('/')[0] == r['items'].split('/')[1]
        if NET: q = r['kills'].split('/'); o = r.pop('out'); l, T = ahead(o, int(q[1]) - int(q[0]), end); l -= KO * r['owed'] + KO / 4 * o.count('left item')      # what is not taken on the way costs a second tour at the end
        return score(l, hp, ar), f + '.txt', end, T, x, l, r, alldone
    with ThreadPoolExecutor(W) as p: res = [r for r in p.map(go, jobs) if r]
    if 'SRC' not in opt and not NET:        # REC itself at this moment takes part: a bad stretch never costs more than what was won before
        T = next((j for j, q in enumerate(REF) if q[0] >= beam[0][2] + SL * 35), len(REF) - 1); q = REF[T]
        res.append((score(0, q[7], q[8]), rec, q[0], T, {}, 0.0, {'kills': f'{q[3]}/{KT}', 'items': f'{q[4]}/{IT}', 'health': q[7], 'armor': q[8]}, (q[3], q[4]) == (KT, IT)))
    res.sort(key=lambda r: -r[0]); keep = []; seen = set()
    for r in res:
        k = (round(r[5]), r[6]['kills'], r[6]['items'], int(r[6]['health']) // 15)
        if k in seen: continue
        seen.add(k); keep.append(r)
        if len(keep) == BEAM: break
    if not keep: print('all dead: back is not possible, more tries'); N *= 2; beam = beam if N < 300 else []; continue
    b = keep[0]; print(time.strftime('%H:%M:%S'), f'{(b[2] - S2) // 35}s lead {b[5]:.1f} ref {b[3]}s kills {b[6]["kills"]} items {b[6]["items"]} health {b[6]["health"]}/{b[6]["armor"]} of {len(res)}', {k: v for k, v in b[4].items()}, flush=True)
    done += [r for r in res if r[7]][:12]; old = {q[1] for q in beam}; beam = [r[:5] for r in keep if not r[7]]; hold = {r[1] for r in keep}
    for f in glob.glob(out + '/s*.txt'):
        if f not in hold and f not in {r[1] for r in done}: os.remove(f)
    for f in glob.glob(out + '/s*.ev'): os.remove(f)
    if done or (beam and beam[0][2] - S2 > X - S): break
    hist = globals().setdefault('HIST', []); hist.append((b[6]['kills'], b[6]['items'], b[3])); 
    if len(hist) > 6 and len(set(hist[-7:])) == 1: print('no progress any more'); break
print('everything done:', [((r[2] - S2) // 35, r[6]['health'], r[6]['armor']) for r in done]); fin = []
def end(j):
    r, x, f = j; q = play(r[1], r[2], r[2] + 8000, f, x); return q, f
for q, f in ThreadPoolExecutor(W).map(end, [(r, {'P_TAIL': tl, 'P_RLOOK': v, 'P_HOLD': 300}, f'{out}/e{i}_{tl}_{v}') for i, r in enumerate(done[:6]) for tl in (1500, 6000) for v in (180, 260)]):
    if q.get('result') == 'exit' and int(q['next']): fin.append((q['owed'], int(q['next']), f, q['health'], q['armor'], q['rw'], q))
fin.sort(key=lambda q: q[:3]); json.dump([{'next': q[1], 'start': S2, 'owed': q[0], 'file': q[2] + '.txt', 'end': {k: v for k, v in q[6].items() if k != 'out'}} for q in fin], open(out + '/result.json', 'w'))
for q in fin[:6]: print('finished', q[1] - S2, 'tics', f'{(q[1] - S2) // 35 // 60}:{(q[1] - S2) // 35 % 60:02d}', 'owed', q[0], 'health', q[3], q[4], 'weapon', q[5], q[2])
