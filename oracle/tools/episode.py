#!/usr/bin/env python3
"""episode.py EP OUTDIR [N=8] [W=5] [FROM=level index]: record one continuous run of an episode without cheats.

Every level is played by N variants of the bot (random tunables) that all start from the same state: the recording so
far is replayed (a fraction of a second without rendering), then the bot takes over. The best complete variant becomes
the prefix of the next level. Complete = exit reached, kill and item counter full, nothing left that could be picked up.
OUTDIR/<i>_<map>.txt is the recording up to the start of the level after <map>, OUTDIR/log.txt the history."""
import sys, os, random, subprocess, re, json
from concurrent.futures import ThreadPoolExecutor
ep = int(sys.argv[1]); out = os.path.abspath(sys.argv[2]); opt = dict(a.split('=') for a in sys.argv[3:])
N = int(opt.get('N', 8)); W = int(opt.get('W', 5)); FROM = int(opt.get('FROM', 0)); LIM = int(opt.get('LIM', 40000)); SEED = opt.get('SEED', '0')
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BOT = opt.get('BOT', ROOT + '/doomgeneric/doomgeneric/doomgeneric_bot')
WAD = os.environ.get('DG_WAD', os.path.expanduser('~/Downloads/Doom1.WAD' if ep == 1 else '~/Downloads/DOOM.WAD'))
ORDER = {1: [1, 2, 3, 9, 4, 5, 6, 7, 8], 2: [1, 2, 3, 4, 5, 9, 6, 7, 8], 3: [1, 2, 3, 4, 5, 6, 9, 7, 8]}[ep]   # secret level after its secret exit
SECRET = {1: 3, 2: 5, 3: 6}[ep]
sp = {'P_RLOOK': [140, 180, 220, 260, 320], 'P_DIV': [4, 5, 6, 7], 'P_LEDGE': [5, 7, 9, 12], 'P_RELAX': [100, 200, 350, 600], 'P_PLAN': [35, 50, 70, 105, 140], 'P_HOLD': [350, 500, 700, 900],
      'P_KPREF': [0.7, 1, 1.5, 2.5], 'P_LOWHP': [35, 45, 60, 75], 'P_SGDIST': [300, 500, 800], 'P_DODGE': [10, 18, 26], 'P_KEEP': [100, 160, 260]}
os.makedirs(out, exist_ok=True)
def log(*a):
    s = ' '.join(map(str, a)); print(s, flush=True); open(out + '/log.txt', 'a').write(s + '\n')
def run(m, prefix, start, i):
    rnd = random.Random(f'{ep}{m}-{i}-{SEED}'); par = {k: rnd.choice(v) for k, v in sp.items() if i and rnd.random() < .5}
    par.update({k: v for k, v in opt.items() if k.startswith('P_')})
    f = f'{out}/t_{m}_{i}'
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_TICS=str(start + LIM), DG_BOT_MAP=f'{ep}{m}', DG_BOTOUT=f + '.txt', DG_BOTLOG=f + '.log', **{k: str(v) for k, v in par.items()})
    plan = f'{ROOT}/oracle/plans/nc_e{ep}m{m}.txt'
    if not os.path.exists(plan): plan = f'{ROOT}/oracle/plans/e{ep}m{m}.txt'
    if os.path.exists(plan): e['DG_BOT_PLAN'] = plan
    if m == SECRET: e['DG_BOT_SECRET'] = '1'
    if ep > 1: e['DG_BOT_EPISODE'] = str(ep)
    if prefix: e['DG_BOT_REPLAY'] = prefix; e['DG_BOT_FROM'] = str(start)
    try: o = subprocess.run(['nice', BOT, '-iwad', WAD], cwd=out, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=1500).stdout
    except subprocess.TimeoutExpired: o = ''
    open(f + '.out', 'w').write(o)
    x = re.search(r'nc: (.*)', o); r = dict(t.split('=') for t in x.group(1).split()) if x else {'result': 'crash'}
    r['i'] = i; r['par'] = par; r['file'] = f; r['left'] = re.findall(r'left item type=\d+ spr=(\d+)', o)
    return r
def frac(s): a, b = map(int, s.split('/')); return a, b
def full(r):
    if r.get('result') != 'exit': return False
    k, i = frac(r['kills']), frac(r['items']); return k[0] >= k[1] and i[0] >= i[1]
def score(r, start):       # smaller is better
    if r.get('result') == 'crash': return (3, 0)
    k, i = frac(r['kills']), frac(r['items'])
    if not full(r): return ({'exit': 1}.get(r['result'], 2), -(k[0] + i[0]))
    hp = int(r['health']); t = int(r['exit']) - start
    return (0, t + max(0, 80 - hp) * 30 + max(0, 100 - int(r['armor'])) * 4 + max(0, 30 - int(r['shells'])) * 20)
prefix, start = None, 0
for n, m in enumerate(ORDER):
    keep, meta = f'{out}/{n}_e{ep}m{m}.txt', f'{out}/{n}_e{ep}m{m}.json'
    if n < FROM: prefix, start = keep, int(json.load(open(meta))['next']); continue
    with ThreadPoolExecutor(W) as ex: res = list(ex.map(lambda i: run(m, prefix, start, i), range(N)))
    res.sort(key=lambda r: score(r, start)); b = res[0]; ok = full(b)
    log(f'E{ep}M{m}', 'COMPLETE' if ok else 'INCOMPLETE', f'{sum(map(full, res))}/{N} complete, {sum(r.get("result") == "dead" for r in res)} died;', *(f'{k}={b.get(k)}' for k in ('result', 'exit', 'health', 'armor', 'bullets', 'shells', 'rockets', 'kills', 'items', 'secrets')), f'left={len(b["left"])}', f'tics={int(b.get("exit", 0)) - start}', b['par'])
    if not ok:
        for r in res[1:4]: log('   ', *(f'{k}={r.get(k)}' for k in ('result', 'exit', 'health', 'kills', 'items', 'file')))
        log('stopped; best try', b['file']); sys.exit(1)
    os.replace(b['file'] + '.txt', keep); json.dump(b, open(meta, 'w')); prefix, start = keep, int(b['next'])
    for r in res:
        for x in ('txt', 'log', 'out'):
            if os.path.exists(f'{r["file"]}.{x}'): os.remove(f'{r["file"]}.{x}')
log(f'episode {ep} complete: {prefix}')
