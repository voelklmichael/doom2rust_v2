#!/usr/bin/env python3
"""sweep.py DIR BOT=.. [JOBS=5] [W=2] [HOURS=8] [PASSES=3] [ONLY=16,25] [ROUTES=dir PLANS=dir: the orders of route.py]: slices.py for all levels, longest first, again and again from the best run so far.

DIR/<map>/best.json + best.txt is the best run of the level (start, next, owed, end). A new run is taken when it is shorter, has all kills and items,
leaves no more usable things behind and the player is fit for the next level (health and armour not much below the old run, at most 100 is asked for)."""
import json, os, random, shutil, subprocess, sys, threading, time
D = os.path.abspath(sys.argv[1]); opt = dict(a.split('=', 1) for a in sys.argv[2:]); BOT = os.path.abspath(opt['BOT']); H = os.path.dirname(os.path.abspath(__file__)); T0 = time.time(); LOCK = threading.Lock()
def load(m): return json.load(open(f'{D}/{m}/best.json'))
def ok(new, old):
    e, o = new['end'], old['end']; full = lambda s: s and s.split('/')[0] == s.split('/')[1]
    return full(e['kills']) and full(e['items']) and new['owed'] <= old['owed'] and int(e['health']) >= min(100, int(o['health'])) - 10 and int(e['armor']) >= min(100, int(o['armor'])) - 15
def one(m, n):
    b = load(m); out = f'{D}/{m}/p{n}'; shutil.rmtree(out, ignore_errors=True); os.makedirs(out); a = [f'BOT={BOT}', f"W={opt.get('W', 2)}", 'N=40', 'BEAM=6', f'KW={random.choice((1.5, 1.5, 2.5))}', f'SEED={random.randrange(10**6)}']
    if 'src' in b: a += [f"SRC={b['src']}", f"START={b['src_start']}"]
    if 'ROUTES' in opt and os.path.exists(f"{opt['ROUTES']}/{m}.json"): shutil.copy(f"{opt['ROUTES']}/{m}.json", out + '/plan.json'); shutil.copy(f"{opt['PLANS']}/{m}.txt", out + '/plan.txt'); a += [f'ROUTE={out}/plan.json', f'PLAN={out}/plan.txt']      # an own copy: a new plan does not disturb this search
    with open(f'{D}/{m}/p{n}.log', 'w') as l: rc = subprocess.run([sys.executable, H + '/slices.py', m, f'{D}/{m}/best.txt', str(b['start']), str(b['next']), out] + a, stdout=l, stderr=l, stdin=subprocess.DEVNULL).returncode
    r = json.load(open(out + '/result.json')) if os.path.exists(out + '/result.json') else []; good = sorted((q['next'] - q['start'], i) for i, q in enumerate(r) if ok(q, b)); was = b['next'] - b['start']; txt = f'FAILED with code {rc}' if rc else 'no better run'
    if good and good[0][0] < was or good and 'src' in b:
        q = r[good[0][1]]; shutil.copy(q['file'], f'{D}/{m}/new.txt'); os.replace(f'{D}/{m}/new.txt', f'{D}/{m}/best.txt'); f = b.get('first', was); json.dump(dict(q, first=f, file=''), open(f'{D}/{m}/best.json', 'w')); t = good[0][0]; txt = f"{was // 2100}:{was // 35 % 60:02d} -> {t // 2100}:{t // 35 % 60:02d} health {q['end']['health']}/{q['end']['armor']} owed {q['owed']}"
    elif r: q = r[0]; txt += f" (finished {len(r)}, best {q['next'] - q['start']} owed {q['owed']} health {q['end']['health']}/{q['end']['armor']} against {was})"
    if not txt.startswith('no') : shutil.rmtree(out, ignore_errors=True)       # a search that brought nothing is kept to see why
    print(time.strftime('%d %H:%M:%S'), f'E{m[0]}M{m[1]} pass {n}', txt, flush=True)
ms = [m for m in sorted(os.listdir(D)) if os.path.exists(f'{D}/{m}/best.json') and ('ONLY' not in opt or m in opt['ONLY'].split(','))]; todo = [(n, m) for n in range(1, int(opt.get('PASSES', 3)) + 1) for m in sorted(ms, key=lambda m: load(m)['start'] - load(m)['next'])]; busy = set()
def worker():
    while time.time() - T0 < float(opt.get('HOURS', 8)) * 3600:
        with LOCK:
            j = next((j for j in todo if j[1] not in busy), None)
            if j: todo.remove(j); busy.add(j[1])
            elif not todo: return
        if not j: time.sleep(5); continue
        try: one(j[1], j[0])
        except Exception as e: print(j, 'failed', repr(e), flush=True)
        with LOCK: busy.discard(j[1])
w = [threading.Thread(target=worker) for _ in range(int(opt.get('JOBS', 5)))]; [t.start() for t in w]; [t.join() for t in w]; print('end', flush=True)
