#!/usr/bin/env python3
"""evolve.py EP OUTDIR [W=10] [EVALS=80] [FROM=0] [TO=9] BOT=... : make the no-cheat episode recordings faster.

A genome is a route: the order of the plan (levers, manoeuvres), "earlier/later" areas (DG_BOT_BIAS) and the tunables. Each genome
plays the whole level from the same start in one go; after a death it goes on from a checkpoint with other tactics. The fastest
genomes are kept and changed a little. A genome is dropped once it is behind the best run. Levels where the boss ends the game
are left to episode.py. OUTDIR has the same files as with episode.py, plus genes_<map>.json."""
import sys, os, random, subprocess, re, json, time, threading, glob
from concurrent.futures import ThreadPoolExecutor
ep = int(sys.argv[1]); out = os.path.abspath(sys.argv[2]); opt = dict(a.split('=', 1) for a in sys.argv[3:])
W, EVALS, FROM, TO, SEG = (int(opt.get(k, v)) for k, v in (('W', 10), ('EVALS', 80), ('FROM', 0), ('TO', 9), ('SEG', 1000)))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); BOT = os.path.abspath(opt['BOT'])
WAD = os.path.expanduser('~/Downloads/Doom1.WAD' if ep == 1 else '~/Downloads/DOOM.WAD')
ORDER = {1: [1, 2, 3, 9, 4, 5, 6, 7, 8], 2: [1, 2, 3, 4, 5, 9, 6, 7, 8], 3: [1, 2, 3, 4, 5, 6, 9, 7, 8]}[ep]; SECRET = {1: 3, 2: 5, 3: 6}[ep]
SP = {'P_RLOOK': [140, 180, 220, 260, 320], 'P_DIV': [4, 5, 6, 7], 'P_LEDGE': [5, 7, 9, 12], 'P_RELAX': [0, 100, 200, 350, 600], 'P_PLAN': [20, 35, 50, 70, 105, 140], 'P_HOLD': [200, 350, 500, 700, 900],
      'P_KPREF': [.4, .7, 1, 1.5, 2.5], 'P_LOWHP': [35, 45, 60], 'P_SGDIST': [300, 500, 800], 'P_DODGE': [10, 18, 26], 'P_KEEP': [100, 160, 260, 400], 'P_PLASMA': [150, 400, 1000], 'P_BIGROCKET': [150, 200, 300, 99999],
      'P_EVADE': [0, 1, 1, 3], 'P_EVADEHP': [150, 400, 1000, 1000], 'P_EVADELOW': [0, 35, 50], 'P_BFG': [0, 300, 500, 800], 'P_TAIL': [200, 600, 1500]}
os.makedirs(out, exist_ok=True); lock = threading.Lock(); rnd = random.Random(opt.get('SEED', '0')); HINTS = json.load(open(ROOT + '/oracle/plans/hints.json')); uid = 0
def log(*a):
    s = time.strftime('%H:%M:%S ') + ' '.join(map(str, a)); print(s, flush=True); open(out + '/log.txt', 'a').write(s + '\n')
def frac(s): return tuple(map(int, s.split('/')))
def rm(f):
    for x in glob.glob(f + '.*'): os.remove(x)
def job(m, prefix, start, lim, g, par, f, st=None):
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_TICS=str(start + lim), DG_BOT_MAP=f'{ep}{m}', DG_BOT_EPISODE=str(ep), DG_BOTOUT=f + '.txt', DG_BOT_STATEOUT=f + '.state', **{k: str(v) for k, v in par.items()})
    if ep == 1: del e['DG_BOT_EPISODE']
    if g['plan']: e['DG_BOT_PLAN'] = g['file']
    if g['bias']: e['DG_BOT_BIAS'] = ';'.join('%d,%d,%d' % tuple(b) for b in g['bias'])
    if m == SECRET: e['DG_BOT_SECRET'] = '1'
    if prefix: e['DG_BOT_REPLAY'] = prefix; e['DG_BOT_FROM'] = str(start)
    if st: e['DG_BOT_STATEIN'] = st
    e['DG_BOT_STATEEVERY'] = '250'
    if REF: e['DG_BOT_REF'] = REF
    try: o = subprocess.run(['nice', BOT, '-iwad', WAD], cwd=out, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=900).stdout
    except subprocess.TimeoutExpired: return None
    x = re.search(r'nc: (.*)', o)
    if not x: return None
    r = dict(t.split('=') for t in x.group(1).split()); r['f'] = f; r['now'] = start + lim; r['owed'] = o.count('owed=1'); r['left'] = re.findall(r'left item type=\d+ spr=(\d+)', o)
    y = re.search(r'items (\d+)/(\d+) kills', o); r['touched'] = int(y.group(1)) if y else 0; r['pos'] = re.findall(r'(?:missed item type=\d+ at|alive type=\d+ at) (-?\d+),(-?\d+)', o)
    return r
def cost(r, start):      # of a finished level: time, and what the next levels will miss
    return int(r['exit']) - start + r['owed'] * 20000 + max(0, 90 - int(r['health'])) * 25 + max(0, 100 - int(r['armor'])) * 5 + max(0, 40 - int(r['shells'])) * 10
def value(r):
    return frac(r['kills'])[0] * 25 + frac(r['items'])[0] * 8 + r['touched'] * 3 - int(r['mhp']) * .06 + min(int(r['health']), 100) * 1.2 - max(0, 60 - int(r['health'])) * 3 + min(int(r['armor']), 100) * .4
def done(r): return r['result'] == 'exit' and frac(r['kills'])[0] >= frac(r['kills'])[1] and frac(r['items'])[0] >= frac(r['items'])[1]
def play(m, prefix, start, g, best):
    """one genome, whole level without a stop; after a death on from a checkpoint -> (cost, result) or (1e9, why)"""
    global uid
    with lock: uid += 1; me = uid
    base = f'{out}/v_{me}'; g['file'] = base + '.plan'; open(g['file'], 'w').write(' '.join(g['plan']) + '\n'); r1 = random.Random(me); limit = min(best[0] if best else LIM, LIM); p, t, st = prefix, start, None; back = 700
    try:
        for k in range(int(opt.get('LIVES', 10))):
            par = dict(g['par'])
            if k:
                for q in r1.sample(list(SP), 4): par[q] = r1.choice(SP[q])
            f = f'{base}_{k}'; r = job(m, p, t, int(start + limit - t), g, par, f, st)
            if not r: return 1e9, 'crash'
            if r['pos']: g['pos'] = r['pos'] if len(r['pos']) > 3 else g.get('pos', [])
            if done(r):
                if not int(r['next']): return 1e9, 'next'
                r['par'] = par; r['deaths'] = k; r['keep'] = True; g['vals'] = f'{out}/best_{ep}{m}_{me}.prog'
                old = open(progs[-1]).read().split('\n') if (progs := g.get('progs')) else []
                open(g['vals'], 'w').write('\n'.join([l for l in old if l and int(l.split()[0]) <= t] + open(f + '.state.prog').read().split('\n'))); os.replace(f + '.txt', base + '.done.txt'); r['f'] = base + '.done'
                return cost(r, start), r
            if r['result'] != 'dead': return 1e9, r['result'] if r['result'] == 'exit' else 'slow'
            d = int(r['exit']); back = 700 if not k or d > lastd + 300 else back * 2; lastd = d
            states = [(int(x.split('.')[-1]), x) for x in glob.glob(base + '_*.state.[0-9]*') if int(x.split('.')[-1]) <= d - back]
            own = [x for x in states if int(x[1].split('/')[-1].split('_')[2].split('.')[0]) == k]; hist = [x for x in states if x[0] <= t]
            c = max(own or hist or [(start, None)]); g.setdefault('progs', []).append(f + '.state.prog')
            if c[1] is None: p, t, st = prefix, start, None
            else: p, t, st = c[1].split('.state')[0] + '.txt', c[0], c[1]
        return 1e9, 'dead'
    finally:
        g.pop('progs', None); g.pop('file', None)
        for x in glob.glob(base + '_*') + [base + '.plan']: os.remove(x)
def mutate(g, m):
    c = {'plan': g['plan'][:], 'bias': [b[:] for b in g['bias']], 'par': dict(g['par'])}; h = HINTS.get(f'e{ep}m{m}', []); pos = g.get('pos') or POS
    for _ in range(rnd.choice([1, 1, 2, 3])):
        x = rnd.random(); pl = c['plan']; mv = [i for i, t in enumerate(pl) if not t.startswith('!')]
        if x < .25 and len(mv) > 1:
            t = pl.pop(rnd.choice(mv)); pl.insert(rnd.randint(0, len(pl)), t)
        elif x < .4 and h:
            t = str(rnd.choice(h)); pl[:] = [q for q in pl if q != t]; pl.insert(rnd.randint(0, max(0, len(pl) // 2)), t)
        elif x < .7 and pos:
            a, b = rnd.choice(pos); c['bias'].append([int(a), int(b), rnd.choice([-1, 1, 1]) * rnd.choice([300, 700, 1500, 4000])]); c['bias'] = c['bias'][-12:]
        elif x < .78 and c['bias']: c['bias'].pop(rnd.randrange(len(c['bias'])))
        else: q = rnd.choice(list(SP)); c['par'][q] = rnd.choice(SP[q])
    return c
POS = []; REF = None; LIM = int(opt.get('LIM', 45000))
def level(n, m, prefix, start):
    global POS, REF
    REF = None
    toks = []
    for q in (f'nc_e{ep}m{m}', f'e{ep}m{m}'):
        if os.path.exists(f'{ROOT}/oracle/plans/{q}.txt'): toks = open(f'{ROOT}/oracle/plans/{q}.txt').read().split(); break
    pop = []; base = {'plan': toks, 'bias': [], 'par': {}}; best = None; tried = 0; why = {}; f = out + '/v_pos'
    r = job(m, prefix, start, 120, dict(base, plan=[]), {}, f); POS = r['pos'] if r else []; rm(f)
    old = f'{out}/genes_e{ep}m{m}.json'; seeds = [base]
    if os.path.exists(old): seeds.append(json.load(open(old)))
    for q in opt.get('GENES', '').split(','):
        if q and os.path.exists(f'{q}/genes_e{ep}m{m}.json'): seeds.append(json.load(open(f'{q}/genes_e{ep}m{m}.json')))
    def one(i):
        nonlocal best, tried
        with lock:
            if i < len(seeds): g = dict(seeds[i])
            elif len(pop) < 3: g = mutate(rnd.choice(seeds), m)
            else: g = mutate(pop[min(int(rnd.expovariate(.6)), len(pop) - 1)][1], m)
            bb = best
        c, r = play(m, prefix, start, g, bb)
        with lock:
            tried += 1
            if not isinstance(r, dict): why[r] = why.get(r, 0) + 1; return
            pop.append((c, g, r)); pop.sort(key=lambda q: q[0])
            for q in pop[6:]: rm(q[2]['f'])
            del pop[6:]
            if best is None or c < best[0]: best = (c, r); REF = g['vals']; log(f'  E{ep}M{m} run {tried}: cost {c} tics {int(r["exit"]) - start} health {r["health"]} armour {r["armor"]} owed {r["owed"]} deaths {r["deaths"]}')
    with ThreadPoolExecutor(W) as ex: list(ex.map(one, range(EVALS)))
    if not pop: log(f'E{ep}M{m} no complete run', why); return None
    c, g, r = pop[0]; keep = f'{out}/{n}_e{ep}m{m}'; os.replace(r['f'] + '.txt', keep + '.txt'); r['tics'] = int(r['exit']) - start
    json.dump(r, open(keep + '.json', 'w')); json.dump({k: g[k] for k in ('plan', 'bias', 'par')}, open(old, 'w'))
    for q in pop: rm(q[2]['f'])
    for q in glob.glob(f'{out}/best_{ep}{m}_*'): os.remove(q)
    log(f'E{ep}M{m} BEST tics {r["tics"]} exit {r["exit"]} health {r["health"]} armour {r["armor"]} kills {r["kills"]} items {r["items"]} owed {r["owed"]}; other runs {[int(q[0]) for q in pop[1:4]]} dropped {why}')
    return keep + '.txt', int(r['next'])
prefix, start = None, 0
for n, m in enumerate(ORDER):
    keep = f'{out}/{n}_e{ep}m{m}'
    if n < FROM: prefix, start = keep + '.txt', int(json.load(open(keep + '.json'))['next']); continue
    if n >= TO or m == 8: break
    x = level(n, m, prefix, start)
    if not x: sys.exit(1)
    prefix, start = x
log('done')
