#!/usr/bin/env python3
"""episode.py EP OUTDIR [SEG=3000] [BEAM=3] [N=8] [W=5] [FROM=level index]: record one continuous run of an episode without cheats.

Every level is played by N variants of the bot (random tunables) that all start from the same state: the recording so
far is replayed (a fraction of a second without rendering), then the bot takes over. The best complete variant becomes
the prefix of the next level. Complete = exit reached, kill and item counter full, nothing left that could be picked up.
With SEG a level is played in stretches of SEG tics: every stretch is tried N times from each of the BEAM best states so
far (kills, items, health, armour, ammo), so that a death only costs the last stretch.
OUTDIR/<i>_<map>.txt is the recording up to the start of the level after <map>, OUTDIR/log.txt the history."""
import sys, os, random, subprocess, re, json
from concurrent.futures import ThreadPoolExecutor
ep = 0 if sys.argv[1] == "d2" else int(sys.argv[1]); out = os.path.abspath(sys.argv[2]); opt = dict(a.split('=') for a in sys.argv[3:])
N = int(opt.get('N', 8)); W = int(opt.get('W', 5)); FROM = int(opt.get('FROM', 0)); LIM = int(opt.get('LIM', 40000)); SEG = int(opt.get('SEG', 1500)); BEAM = int(opt.get('BEAM', 3)); SEED = opt.get('SEED', '0')
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
BOT = opt.get('BOT', ROOT + '/doomgeneric/doomgeneric/doomgeneric_bot')
WAD = os.environ.get('DG_WAD', os.path.expanduser({0: '~/Downloads/DOOM2.WAD', 1: '~/Downloads/Doom1.WAD'}.get(ep, '~/Downloads/DOOM.WAD')))
ORDER = {0: [*range(1, 16), 31, 32, *range(16, 31)], 1: [1, 2, 3, 9, 4, 5, 6, 7, 8], 2: [1, 2, 3, 4, 5, 9, 6, 7, 8], 3: [1, 2, 3, 4, 5, 6, 9, 7, 8]}[ep]   # secret level after its secret exit
SECRETS = {0: (15, 31), 1: (3,), 2: (5,), 3: (6,)}[ep]
def name(m): return f'e{ep}m{m}' if ep else f'map{m:02d}'
sp = {'P_RLOOK': [140, 180, 220, 260, 320], 'P_DIV': [4, 5, 6, 7], 'P_LEDGE': [5, 7, 9, 12], 'P_RELAX': [100, 200, 350, 600], 'P_PLAN': [35, 50, 70, 105, 140], 'P_HOLD': [350, 500, 700, 900],
      'P_KPREF': [0.7, 1, 1.5, 2.5], 'P_LOWHP': [35, 45, 60, 75], 'P_SGDIST': [300, 500, 800], 'P_DODGE': [10, 18, 26], 'P_KEEP': [100, 160, 260, 400, 600], 'P_PLASMA': [150, 400, 400, 1000], 'P_BIGROCKET': [150, 200, 300, 99999], 'P_EVADE': [0, 1, 1, 3], 'P_EVADEHP': [150, 400, 1000, 1000], 'P_EVADELOW': [0, 35, 50], 'P_BFG': [0, 300, 500, 800], 'P_TAIL': [300, 1500, 1500, 3000], 'P_TOUCH': [200, 450, 900, 1500]}
os.makedirs(out, exist_ok=True)
try: HINTS = json.load(open(ROOT + '/oracle/plans/hints.json'))
except OSError: HINTS = {}
def log(*a):
    s = ' '.join(map(str, a)); print(s, flush=True); open(out + '/log.txt', 'a').write(s + '\n')
def run(m, prefix, start, i, lim=None):
    rnd = random.Random(f'{ep}{m}-{start}-{i}-{SEED}'); par = {k: rnd.choice(v) for k, v in sp.items() if i and rnd.random() < .5}
    if ep == 1 and m == 8: par.update({k: rnd.choice(v) for k, v in {'P_ENDROCKET': [0, 0, 40, 70, 100], 'P_ENDDIST': [0, .3, .6, 1], 'P_ENDTURN': [1, 2, 3, 5], 'P_ENDDODGE': [8, 18, 40, 9999], 'P_ROCKET': [99999, 99999, 400]}.items()})
    par.update({k: v for k, v in opt.items() if k.startswith('P_')})
    f = f'{out}/t_{m}_{start}_{i}'
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_TICS=str(start + (lim or LIM)), DG_BOT_MAP=f'{ep}{m}' if ep else str(m), DG_BOTOUT=f + '.txt', DG_BOTLOG=f + '.log', **{k: str(v) for k, v in par.items()})
    plan = f'{ROOT}/oracle/plans/nc_{name(m)}.txt'
    if not os.path.exists(plan): plan = f'{ROOT}/oracle/plans/{name(m)}.txt'
    h = HINTS.get(name(m), []); toks = open(plan).read().split() if os.path.exists(plan) else []
    if h and i % 100 and rnd.random() < .65:      # levers that mattered in an earlier recording: some of them first, or anywhere earlier in the plan
        pick = [str(x) for x in rnd.sample(h, rnd.randint(1, min(4, len(h))))]; toks = [t for t in toks if t not in pick]
        for x in pick: toks.insert(0 if rnd.random() < .5 else rnd.randint(0, len(toks)), x)
        plan = f + '.plan'; open(plan, 'w').write(' '.join(toks) + '\n')
    if os.path.exists(plan): e['DG_BOT_PLAN'] = plan
    if m in SECRETS: e['DG_BOT_SECRET'] = '1'
    if ep > 1: e['DG_BOT_EPISODE'] = str(ep)
    e['DG_BOT_STATEOUT'] = f + '.state'
    if prefix and '/t_' in prefix: e['DG_BOT_STATEIN'] = prefix[:-4] + '.state'
    if prefix: e['DG_BOT_REPLAY'] = prefix; e['DG_BOT_FROM'] = str(start)
    try: o = subprocess.run(['nice', BOT, '-iwad', WAD], cwd=out, env=e, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=1500).stdout
    except subprocess.TimeoutExpired: o = ''
    open(f + '.out', 'w').write(o)
    x = re.search(r'nc: (.*)', o); r = dict(t.split('=') for t in x.group(1).split()) if x else {'result': 'crash'}
    r['start'] = start; r['i'] = i; r['par'] = par; r['file'] = f; y = re.search(r'items (\d+)/(\d+) kills', o); r['touched'] = int(y.group(1)) - int(y.group(2)) if y else 0; r['owed'] = len(re.findall(r'owed=1', o)); r['left'] = re.findall(r'left item type=\d+ spr=(\d+)', o)
    return r
def frac(s): a, b = map(int, s.split('/')); return a, b
def full(r):
    if r.get('result') != 'exit': return False
    k, i = frac(r['kills']), frac(r['items']); return k[0] >= k[1] and i[0] >= i[1] and (ep != 0 or not int(r['untouched']))
def score(r, start):       # smaller is better
    if r.get('result') == 'crash': return (3, 0)
    k, i = frac(r['kills']), frac(r['items'])
    if not full(r): return ({'exit': 1}.get(r['result'], 2), -(k[0] + i[0]))
    hp = int(r['health']); t = int(r['exit']) - start
    if ep == 0:     # ammunition is worth more later on: tics one is ready to spend for it
        t -= int(r['bullets']) * 3 + int(r['shells']) * 25 + int(r['rockets']) * 60 + int(r['cells']) * 12
    return (0, r['owed'] * 20000 + t + max(0, 80 - hp) * 30 + max(0, 100 - int(r['armor'])) * 4 + max(0, 30 - int(r['shells'])) * 20)
def progress(r):        # bigger is better: state at the end of a stretch
    if r.get('result') != 'timeout': return -1e9
    k, i = frac(r['kills']), frac(r['items'])
    if ep == 1 and frac(r['kills'])[1] == 27: return k[0] * 12 + i[0] * 8 + r['touched'] + int(r['health']) * 3 + int(r['armor']) * 2      # E1M8: arrive at the end room unhurt
    if ep == 0:
        return (k[0] * 25 + i[0] * 8 + r['touched'] * 6 + min(int(r['health']), 120) * 1.6 - max(0, 70 - int(r['health'])) * 3 + min(int(r['armor']), 200) * .5
                + int(r['shells']) * 3 + int(r['bullets']) * .5 + int(r['rockets']) * 6 + int(r['cells']) * 1.2)
    return -int(r.get('mhp', 0)) * .06 + k[0] * 25 + i[0] * 8 + r['touched'] * 6 + min(int(r['health']), 120) * 1.6 - max(0, 70 - int(r['health'])) * 3 + min(int(r['armor']), 200) * .5 + min(int(r['shells']), 50) * .8 + min(int(r['bullets']), 200) * .2
def clean(rs, keep=()):
    for r in rs:
        if r['file'] in keep: continue
        for x in ('txt', 'log', 'out', 'state', 'end', 'plan'):
            if os.path.exists(f'{r["file"]}.{x}'): os.remove(f'{r["file"]}.{x}')
def play(m, prefix, start):
    first = [(prefix, start)]
    if opt.get('RESUME'):      # RESUME=<checkpoint file t_<map>_*.txt>,<tic>: go on inside the first level
        f, t = opt.pop('RESUME').rsplit(',', 1); first = [(os.path.abspath(f), int(t))]
    cur = 125 if ep > 1 and m == 8 else SEG; calm = 0      # length of a stretch: shorter where many die
    hist = [first]; best = -1e9; stale = 0; tries = 0; backs = 0; again = 0; at = -1; last = []
    while len(hist) < int(opt.get('HIST', 400)):
        states = hist[-1]; tries += 1; n = max(2, N // len(states))
        end = states[0][0] and os.path.exists(states[0][0][:-4] + '.end'); seg = 100 if end else cur; n = n if cur == SEG else n * 2
        jobs = [(p, s, tries * 1000 + k * 100 + i) for k, (p, s) in enumerate(states) for i in range(n)]
        with ThreadPoolExecutor(W) as ex: res = list(ex.map(lambda j: run(m, j[0], j[1], j[2], seg), jobs))
        for r in res: r['now'] = r['start'] + seg
        got = [r for r in res if r.get('endroom') == '1']
        if os.environ.get('DG_BOT_STOPEND') and got:      # hand over to endroom.py
            for r in got:
                r['now'] = int(re.search(r'endroom entered (\d+)', open(r['file'] + '.out', errors='replace').read()).group(1)); b = f'{out}/entry_{r["health"]}_{r["now"]}'
                for x in ('txt', 'state'): os.replace(f'{r["file"]}.{x}', f'{b}.{x}')
                log('   end room entered', r['now'], 'health', r['health'], 'armour', r['armor'], 'kills', r['kills'], 'items', r['items'])
            res = [r for r in res if r not in got]
            if len(got) * 2 > len(states) * n or not res: sys.exit(0)
        fin = [r for r in res if full(r)]; alive = sorted((r for r in res if r.get('result') == 'timeout'), key=progress, reverse=True)
        dead = sum(r.get('result') == 'dead' for r in res); b = alive[0] if alive else fin[0] if fin else res[0]
        log(f'   {name(m)} {states[0][1] - start + seg}: {len(alive)} alive, {dead} dead, {len(fin)} finished; best', *(f'{k}={b.get(k)}' for k in ('result', 'health', 'armor', 'bullets', 'shells', 'kills', 'items', 'touched', 'mhp')))
        if fin:
            fin.sort(key=lambda r: score(r, start))
            for r in fin:       # the stretch ended before the next level began: play on through the intermission
                if int(r['next']): return [r] + fin, res
                q = run(m, r['file'] + '.txt', int(r['exit']) + 2, tries * 1000 + 999, 1500)
                if int(q.get('next', 0)): r['next'] = q['next']; r['file'] = q['file']; return [r] + fin, res
        ends = [r for r in res if r.get('result') == 'exit']
        if len(ends) * 2 > len(res) and not end:          # left the level incomplete: the state before is fine, try again from there
            t = max(ends, key=lambda r: frac(r['kills'])[0]); log('   incomplete exits, most kills', t['kills'], t['par']); again = again + 1 if len(hist) == at else 1; at = len(hist); clean(res)
            if again <= 15: continue
        if len(alive) * 4 < len(res):        # nearly all dead: go back, further each time
            backs += 1
            if backs > int(opt.get('BACKS', 25)): return [b], res
            cur = max(125, cur // 2); calm = 0; back = min(1 + backs // 2, 5); hist = hist[:max(1, len(hist) - back)]; log(f'   back {back} stretches'); clean(res); continue
        ins = sorted((r for r in alive if r.get('endroom') == '1'), key=lambda r: int(r['health']) + int(r['armor']) * .5 - int(r['mhp']) * .35, reverse=True)
        if ins and any(r.get('endroom') == '1' for r in alive[:BEAM + 3]) or (ins and end): alive = ins; b = ins[0]; log('   end room: health', b['health'], 'armour', b['armor'], 'monster health', b['mhp'], 'kills', b['kills'], b['par'])
        calm = calm + 1 if dead * 10 < len(res) else 0
        if calm >= 4 and cur < SEG and not (ep > 1 and m == 8): cur = min(SEG, cur * 2); calm = 0
        g = frac(b['kills'])[0] + frac(b['items'])[0] + b['touched'] * .2 - int(b.get('mhp', 0)) * .004
        stale = 0 if g > best else stale + seg / SEG; best = max(best, g)
        if stale >= int(opt.get('STALE', 10)): log('   no progress'); return [b], res
        new = alive[:BEAM]; clean(res, {r['file'] for r in new}); hist.append([(r['file'] + '.txt', r['now']) for r in new])
        for r in new:
            if r.get('endroom') == '1': open(r['file'] + '.end', 'w').close()
        if len(hist) > 14:
            for f, _ in hist[-14]: 
                if f and '/t_' in f: clean([{'file': f[:-4]}])
    return [b], []
prefix, start = None, 0; WARP = int(os.environ.get('DG_WARP', 0))      # DG_WARP=<map>: a run that starts on this map (with DG_START_HEALTH), not on the first
for n, m in enumerate(ORDER):
    if WARP and n < ORDER.index(WARP): continue
    keep, meta = f'{out}/{n}_{name(m)}.txt', f'{out}/{n}_{name(m)}.json'
    if n < FROM: prefix, start = keep, int(json.load(open(meta))['next']); continue
    if n >= int(opt.get('TO', 99)): break
    res, _ = play(m, prefix, start); b = res[0]; ok = full(b)
    log(name(m), 'COMPLETE' if ok else 'INCOMPLETE', f'{sum(map(full, res))}/{N} complete, {sum(r.get("result") == "dead" for r in res)} died;', *(f'{k}={b.get(k)}' for k in ('result', 'exit', 'health', 'armor', 'bullets', 'shells', 'rockets', 'kills', 'items', 'secrets', 'untouched', 'cells', 'weapons')), f'left={len(b["left"])}', f'owed={b["owed"]}', f'tics={int(b.get("exit", 0)) - start}', b['par'])
    if not ok:
        for r in res[1:4]: log('   ', *(f'{k}={r.get(k)}' for k in ('result', 'exit', 'health', 'kills', 'items', 'file')))
        log('stopped; best try', b['file']); sys.exit(1)
    os.replace(b['file'] + '.txt', keep); json.dump(b, open(meta, 'w')); prefix, start = keep, int(b['next'])
    import glob
    for g in glob.glob(f'{out}/t_{m}_*'): os.remove(g)
log(f'episode {ep} complete: {prefix}')
