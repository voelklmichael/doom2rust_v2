#!/usr/bin/env python3
"""endroom.py OUTDIR CHECKPOINT TIC BOT [N=96] [BEAM=8] [STEP=50] [W=8]: clear the end room of E1M8 without cheats.
CHECKPOINT is a recording that stands right before the room. Entries are tried first, then a beam search in small steps
over random tactics (position, target order, weapon). Writes OUTDIR/endroom_best.txt when all monsters are dead."""
import sys, os, random, subprocess, re, glob
from concurrent.futures import ThreadPoolExecutor
out, cp, tic, BOT = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2]), int(sys.argv[3]), os.path.abspath(sys.argv[4]); opt = dict(a.split('=') for a in sys.argv[5:])
N, BEAM, STEP, W = (int(opt.get(k, v)) for k, v in (('N', 96), ('BEAM', 8), ('STEP', 50), ('W', 8))); rnd = random.Random(opt.get('SEED', '0'))
WAD = os.environ.get('DG_WAD', os.path.expanduser('~/Downloads/Doom1.WAD')); os.makedirs(out, exist_ok=True); cnt = 0
def run(a):
    prefix, start, lim, par, n, stop = a; f = f'{out}/x_{n}'
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_TICS=str(start + lim), DG_BOT_MAP='18', DG_BOTOUT=f + '.txt', DG_BOT_REPLAY=prefix, DG_BOT_FROM=str(start), DG_BOT_STATEOUT=f + '.state', DG_BOT_STATEIN=prefix[:-4] + '.state', **{k: str(v) for k, v in par.items()})
    if stop: e['DG_BOT_STOPEND'] = '1'
    try: o = subprocess.run([BOT, '-iwad', WAD], cwd=out, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=400).stdout
    except subprocess.TimeoutExpired: return None
    x = re.search(r'nc: (.*)', o)
    if not x: return None
    r = dict(t.split('=') for t in x.group(1).split()); r['file'] = f + '.txt'; r['par'] = par; m = re.search(r'endroom entered (\d+)', o); r['now'] = int(m.group(1)) if m else start + lim; r['entered'] = bool(m); return r
def tactic():
    p = {'P_ENDROCKET': rnd.choice([0, 0, 0, 50, 80, 120, 99999]), 'P_ENDDIST': rnd.choice([0, .3, .6, 1]), 'P_ENDTURN': rnd.choice([.5, 1, 2, 3, 5]), 'P_ENDSEED': rnd.randrange(10000), 'P_ENDNOISE': rnd.choice([0, 0, 60, 200, 500]), 'P_ENDDODGE': rnd.choice([8, 18, 40, 9999])}
    if rnd.random() < .75: p['P_ENDX'] = rnd.randrange(500, 735, 8); p['P_ENDY'] = rnd.randrange(6310, 6655, 8)
    return p
def val(r):
    k, n = map(int, r['kills'].split('/')); return int(r['health']) + min(int(r['armor']), int(r['health'])) * .8 - int(r['mhp']) * .25 - (n - k) * 7
def batch(jobs):
    with ThreadPoolExecutor(W) as ex: return [r for r in ex.map(run, jobs) if r]
def drop(rs, keep):
    for r in rs:
        if r['file'] not in keep:
            for x in ('.txt', '.state'):
                if os.path.exists(r['file'][:-4] + x): os.remove(r['file'][:-4] + x)
if tic == 0:      # CHECKPOINT is a directory with entry_<health>_<tic>.txt files from episode.py (DG_BOT_STOPEND=1)
    ent = [{'file': f, 'now': int(f[:-4].split('_')[-1]), 'health': f[:-4].split('_')[-2], 'par': {}} for f in glob.glob(cp + '/entry_*.txt')]
    ent.sort(key=lambda r: -int(r['health'])); ent = ent[:int(opt.get('ENTRIES', 12))]; print('entries', [(r['now'], r['health']) for r in ent], flush=True)
jobs = []
for i in range(0 if tic == 0 else int(opt.get('ENTRIES', 16))): cnt += 1; jobs.append((cp, tic, 4000, {'P_LEDGE': rnd.choice([5, 7, 9, 12]), 'P_PLAN': rnd.choice([35, 50, 70, 105]), 'P_RLOOK': rnd.choice([180, 220, 260])} if i else {}, cnt, True))
if tic: ent = [r for r in batch(jobs) if r['entered']]; ent.sort(key=lambda r: -int(r['health'])); print('entries', [(r['now'], r['health'], r['armor'], r['mhp']) for r in ent], flush=True)
for rnd_no in range(int(opt.get('ROUNDS', 6))):
    beam = ent[:]; allr = []
    for step in range(30):
        jobs = []
        for i in range(N): b = beam[i % len(beam)]; cnt += 1; jobs.append((b['file'], b['now'], STEP, tactic() if i >= len(beam) or not step else b['par'], cnt, False))
        res = batch(jobs); full = [r for r in res if int(r['mhp']) == 0]; live = [r for r in res if r['result'] == 'timeout']; live.sort(key=val, reverse=True)
        b = (full or live or res)[0]; print(f'round {rnd_no} step {step}: live {len(live)} left {sum(r["result"] == "exit" for r in res)}; health {b["health"]} armour {b["armor"]} monsters {b["mhp"]} kills {b["kills"]} {b["par"]}', flush=True)
        if full:
            full.sort(key=lambda r: -int(r['health'])); b = full[0]
            for x in ('.txt', '.state'): os.replace(b['file'][:-4] + x, f'{out}/endroom_best{x}')
            print('CLEARED', b['now'], b['health'], b['kills'], flush=True); sys.exit(0)
        if not live: drop(res, ()); break
        beam2 = []; per = {}
        for r in live:       # keep the beam diverse: at most three children per parent
            k = r['file']; beam2.append(r)
            if len(beam2) >= BEAM: break
        drop(res, {r['file'] for r in beam2}); drop([r for r in beam if r not in ent], ()); beam = beam2
sys.exit(1)
