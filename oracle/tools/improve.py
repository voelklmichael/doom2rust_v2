#!/usr/bin/env python3
"""improve.py OUTDIR BOT=.. [W=9] [HOURS=8] [SEED=0] [AT=from,to] REC1=.. REC2=.. REC3=..

Makes whole-episode recordings faster, level by level, and never worse. A level that starts with the same fingerprint
(DG_BOT_EVENTS "start .. sig=") plays the same with the same keys, so every level is improved on its own from its place in the
existing recording: take a random moment, let the bot play on from there with other settings, keep it when the next level starts
earlier with every kill and counted item, not more left behind, and a player in about the same shape.
Doom II: REC0=<recording> ONLY=<10 + map> [OWED=n] [ITEMS=n] for levels where some items can never be taken; DG_WARP and DG_START_HEALTH
must be set as for the recording.
AT=from,to: go on only from moments between these tics of the level (with ONLY=<map>), to work on one bad stretch.
OUTDIR/<map>/<n>.txt: the accepted recordings (keys up to the next level), .json what is known about them. Join them with join.py."""
import glob, json, os, random, re, subprocess, sys, threading, time
from concurrent.futures import ThreadPoolExecutor
out = os.path.abspath(sys.argv[1]); opt = dict(a.split('=', 1) for a in sys.argv[2:]); BOT = os.path.abspath(opt['BOT']); W = int(opt.get('W', 9)); END = time.time() + 3600 * float(opt.get('HOURS', 8))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); rnd = random.Random(opt.get('SEED', '0')); lock = threading.Lock(); AT = [int(q) for q in opt['AT'].split(',')] if 'AT' in opt else None
SP = {'P_RLOOK': [140, 180, 220, 260, 320], 'P_DIV': [4, 5, 6, 7], 'P_LEDGE': [5, 7, 9, 12], 'P_RELAX': [0, 100, 200, 350, 600], 'P_PLAN': [20, 35, 50, 70, 105, 140], 'P_HOLD': [200, 350, 500, 700, 900],
      'P_KPREF': [.4, .7, 1, 1.5, 2.5], 'P_LOWHP': [25, 35, 45, 60], 'P_SGDIST': [300, 500, 800], 'P_DODGE': [10, 18, 26], 'P_KEEP': [100, 160, 260, 400], 'P_PLASMA': [150, 400, 1000], 'P_BIGROCKET': [150, 200, 300, 99999],
      'P_EVADEHP': [400, 1000, 1000], 'P_EVADELOW': [0, 35, 50], 'P_BFG': [0, 300, 500, 800], 'P_TAIL': [0, 200, 600, 1500], 'P_NEARI': [100, 250, 500, 900], 'P_NEARK': [300, 700, 1000, 1500, 2500], 'P_TOUCH': [200, 450, 900, 1500]}
OWED = {'25': 14, '37': 8, '39': 2, '16': 2, '27': 1}      # usable things the first recordings left behind; all others: none
AMMO = ('bullets', 'shells', 'cells', 'rockets')
D2 = 'REC0' in opt; OWED = {opt.get('ONLY', ''): int(opt.get('OWED', 0))} if D2 else OWED      # Doom II: REC0=the recording; levels are 11 (MAP01) .. 42 (MAP32)
def NAME(m): return f'map{int(m) - 10:02d}' if D2 else f'E{m[0]}M{m[1]}'
def log(*a):
    s = time.strftime('%d %H:%M:%S ') + ' '.join(map(str, a)); print(s, flush=True); open(out + '/log.txt', 'a').write(s + '\n')
def play(m, rec, frm, end, base, extra):
    """m '13' = episode 1 map 3 (Doom II, with REC0: 10 + map); replay rec up to frm, then the bot -> result dict"""
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_MAP=str(int(m) - 10) if D2 else m, DG_BOT_REPLAY=rec, DG_BOT_FROM=str(frm), DG_TICS=str(end), DG_BOTOUT=base + '.txt', DG_BOT_EVENTS=base + '.ev', **{k: str(v) for k, v in extra.items()})
    if not D2 and m[0] != '1': e['DG_BOT_EPISODE'] = m[0]
    if m in (('25', '41') if D2 else ('13', '25', '36')): e['DG_BOT_SECRET'] = '1'
    for n in ('route_', 'nc_', ''):
        f = f'{ROOT}/oracle/plans/{n}map{int(m) - 10:02d}.txt' if D2 else f'{ROOT}/oracle/plans/{n}e{m[0]}m{m[1]}.txt'
        if os.path.exists(f):
            e['DG_BOT_PLAN'] = f; q = open(f).read()
            if 'S+@' in q and extra and random.random() < .6: q = re.sub(r'S\+@', lambda _: random.choice(['S@', 'S@', 'S+@']), q); e['DG_BOT_PLAN'] = base + '.plan'; open(base + '.plan', 'w').write(q)      # special routes not only at the very end
            break
    try: o = subprocess.run(['nice', BOT, '-iwad', os.path.expanduser('~/Downloads/' + ('DOOM2.WAD' if D2 else 'Doom1.WAD' if m[0] == '1' else 'DOOM.WAD'))], cwd=out, env=e, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace', timeout=900).stdout
    except subprocess.TimeoutExpired: return None
    x = re.search(r'nc: (.*)', o)
    if not x: return None
    r = dict(q.split('=') for q in x[1].split()); r['owed'] = len(re.findall(r'owed=1', o)); return r
def events(f, m, start):
    """progress and places of a level in an events file: [(tic, count, x, y)]"""
    n = 0; r = []
    for l in open(f):
        w = l.split(); t = int(w[0])
        if t < start: continue
        if w[1] == 'start' and w[2] != m: break
        if w[1] in ('kill', 'item'): n += 1; r.append((t, n, int(w[4]), int(w[5])))
        elif w[1] == 'line': r.append((t, n, int(w[-2]), int(w[-1])))
    return r
class Level:
    def __init__(s, m, rec, start, nxt, want):
        s.m, s.start, s.want = m, start, want; s.dir = f'{out}/{m}'; os.makedirs(s.dir, exist_ok=True); s.tries = s.hits = s.uid = 0
        old = sorted(glob.glob(s.dir + '/[0-9]*.json'), key=lambda f: (json.load(open(f))['owed'], json.load(open(f))['next']))
        if old: s.load(old[0][:-5]); s.first = json.load(open(s.dir + '/0.json'))['next']; s.uid = max(int(os.path.basename(f)[:-5]) for f in old); return
        # the recording itself: played by the bot from its last tic before the exit is not needed, its data come from the replay
        b = s.dir + '/0'; open(b + '.txt', 'w').writelines(l for l in open(rec) if l.strip() and l[0] != '#' and int(l.split()[0]) < nxt)
        play(m, rec, 10 ** 9, nxt + 5, b + 'r', {}); os.replace(b + 'r.ev', b + '.ev'); os.remove(b + 'r.txt')
        json.dump({'next': nxt, 'start': start, 'owed': OWED.get(m, 0), 'end': want}, open(b + '.json', 'w')); s.load(b); s.first = nxt
    def load(s, b):
        d = json.load(open(b + '.json')); s.base, s.next, s.owed = b, d['next'], d['owed']; s.start = d['start']; s.ev = events(b + '.ev', s.m, s.start)
        s.last = s.ev[-1][0] if s.ev else s.start; s.ref = b + '.ref'; open(s.ref, 'w').writelines(f'{t} {n}\n' for t, n, _, _ in s.ev)
    def good(s, r):
        if not r or r['result'] != 'exit' or not int(r['next']) or r['owed'] > s.owed or int(r['next']) >= s.next + 400 * (s.owed - r['owed']): return False      # taking along what was left may cost a little
        if D2 and (int(r['untouched']) or int(r['mhp'])): return False      # raised monsters count twice, so look at what is still alive
        if int(r['kills'].split('/')[0]) < int(r['kills'].split('/')[1]) or int(r['items'].split('/')[0]) < int(opt.get('ITEMS', r['items'].split('/')[1])): return False
        w = s.want
        return (w['health'] - int(r['health'])) + (w['armor'] - int(r['armor'])) / 2 <= max(5, w['slack'] - 15) and all(int(r[a]) >= (.9 if D2 else .6) * w[a] for a in AMMO) and int(r['rw']) == w['weapon']
    def attempt(s):
        with lock:
            s.uid += 1; s.tries += 1; b = f'{s.dir}/t{os.getpid()}_{s.uid}'; rec, nxt, ref = s.base + '.txt', s.next, s.ref; r = rnd
            t = r.randrange(s.start, max(s.last, s.start + 1)) if r.random() < .85 else r.randrange(max(s.start, s.last - 1500), nxt - 60)
            if AT: t = min(s.start + r.randrange(*AT), nxt - 60)
            x = {k: r.choice(SP[k]) for k in r.sample(list(SP), r.choice([1, 2, 3, 5]))}; later = [e for e in s.ev if e[0] > t + 300]
            if later and r.random() < .6: x['DG_BOT_BIAS'] = ';'.join(f'{e[2]},{e[3]},{r.choice([.2, .4, .6, 2, 4])}' for e in r.sample(later, min(len(later), r.choice([1, 1, 2, 3]))))
            x.update(DG_BOT_STATEEVERY=10 ** 8, DG_BOT_STATEOUT=b, DG_BOT_REF=ref, DG_BOT_REFLAG=r.choice([600, 1000, 1500, 2500]))
        res = play(s.m, rec, t, nxt + 1 + 400 * s.owed, b, x)
        with lock:
            if s.good(res):
                n = f'{s.dir}/{s.uid}'; os.replace(b + '.txt', n + '.txt'); os.replace(b + '.ev', n + '.ev'); json.dump({'next': int(res['next']), 'start': s.start, 'owed': res['owed'], 'from': t, 'set': x, 'end': res}, open(n + '.json', 'w'))
                gain = s.next - int(res['next']); s.load(n); s.hits += 1
                log(f"{NAME(s.m)} -{gain} -> {s.next - s.start} tics (first {s.first - s.start}) health {res['health']} armour {res['armor']} owed {res['owed']} from {t - s.start} try {s.tries}")
        for f in glob.glob(b + '.*') + glob.glob(b): os.remove(f)
        return res
def main():
    os.makedirs(out, exist_ok=True); L = []
    for ep in '0' if D2 else '123':
        rec = opt.get('REC' + ep)
        if not rec: continue
        rec = os.path.abspath(rec); play('11' if D2 else ep + '1', rec, 10 ** 9, int(open(rec).read().split('\n')[-2].split()[0]) + 60, f'{out}/rec{ep}', {'DG_BOT_EVHP': 1}); st = []
        for l in open(f'{out}/rec{ep}.ev'):
            w = l.split()
            if w[1] == 'start': st.append((w[2], int(w[0]), {k: int(v, 16) if k == 'owned' else int(v) for k, v in (q.split('=') for q in w[4:])} | {'slack': 200}))
            elif w[1] == 'low' and st: st[-1][2]['slack'] = int(w[2])      # a run that starts on a later map logs its health before the first start
        for a, b in zip(st, st[1:]): L.append(Level(a[0], rec, a[1], b[1], b[2]))
    if opt.get('ONLY'): L = [l for l in L if l.m in opt['ONLY'].split(',')]
    log('levels', [(l.m, l.next - l.start, 'slack', l.want['slack']) for l in L])
    def worker(_):
        while time.time() < END and not os.path.exists(out + '/stop'):
            with lock: l = rnd.choices(L, [(q.next - q.start) * (1 + 3 * q.hits / (q.tries + 20)) / (1 + q.tries / 400) for q in L])[0]
            try: l.attempt()
            except Exception as e: log('error', l.m, repr(e)); time.sleep(5)
    def report():
        while time.time() < END and not os.path.exists(out + '/stop'):
            time.sleep(900); log('sum', *(f"ep{e} {sum(l.first - l.start for l in L if l.m[0] == e)} -> {sum(l.next - l.start for l in L if l.m[0] == e)} tries {sum(l.tries for l in L if l.m[0] == e)};" for e in '123'))
    threading.Thread(target=report, daemon=True).start()
    with ThreadPoolExecutor(W) as p: list(p.map(worker, range(W)))
    log('done')
main()
