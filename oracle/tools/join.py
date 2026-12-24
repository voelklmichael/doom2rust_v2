#!/usr/bin/env python3
"""join.py EP DIR REC OUT BOT=.. [W=8] [TRIES=6000]: the best levels of improve.py (DIR/<map>/) and the last level of REC -> one recording.

The next level must start with the fingerprint its recording was made with. That depends on the random number position at the exit, so the last
seconds of every level are played again in many ways (firing into the air for a while) until it fits: DG_BOT_ENDS splits one running game into them.
HA=<file with lines "<map> start <health>/<armour>">: what the levels really start with, when that is not what their own recordings had.
SWEEP=1: DIR/<map>/best.{json,txt} instead (one best run per level); every level must then start as in its own recording, and an end that does not fit is an error."""
import glob, json, os, re, subprocess, sys
ep, d, rec, out = sys.argv[1], os.path.abspath(sys.argv[2]), os.path.abspath(sys.argv[3]), os.path.abspath(sys.argv[4]); opt = dict(a.split('=', 1) for a in sys.argv[5:]); BOT = os.path.abspath(opt['BOT']); W = int(opt.get('W', 8)); TRIES = int(opt.get('TRIES', 6000))
WAD = os.path.expanduser('~/Downloads/' + ('Doom1.WAD' if ep == '1' else 'DOOM.WAD')); tmp = out + '.tmp'; os.makedirs(tmp, exist_ok=True)
HA = {l.split()[0]: l.split()[2].replace('/', ',') for l in open(opt['HA']) if len(l.split()) > 2} if 'HA' in opt else {}      # health/armour every level really starts with
def bot(m, r, frm, end, base, x):
    e = dict(os.environ, DG_BOT_NOCHEAT='1', DG_BOT_FAST='1', DG_BOT_KILL='1', DG_NORENDER='1', DG_BOT_MAP=m, DG_BOT_REPLAY=r, DG_BOT_FROM=str(frm), DG_TICS=str(end), DG_BOTOUT=base + '.txt', DG_BOT_EVENTS=base + '.ev', **{k: str(v) for k, v in x.items()})
    if ep != '1': e['DG_BOT_EPISODE'] = ep
    if m in HA and 'SWEEP' in opt: e['DG_BOT_START'] = f'{m},{HA[m]}'
    o = subprocess.run(['nice', BOT, '-iwad', WAD], env=e, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors='replace').stdout; q = re.search('nc: (.*)', o)
    r = dict(k.split('=') for k in q[1].split()) if q else {}; r['owed'] = len(re.findall('owed=1', o)); return r
def starts(f): return [(w[2], int(w[0]), dict(q.split('=') for q in w[3:])) for w in map(str.split, open(f)) if w[1] == 'start']
def keys(f, a, b): return [(int(w[0]) - a, w[1], w[2]) for w in map(str.split, open(f)) if w and w[0][0] != '#' and a <= int(w[0]) < b]
def held(f, t):         # keys that are down when the level starts: its recording was played with them, so the joined one has to hold them too
    h = set()
    for x, a, k in sorted(keys(f, 0, t), key=lambda q: q[0]): (h.add if a == 'down' else h.discard)(k)
    return h
bot(ep + '1', rec, 10 ** 9, keys(rec, 0, 10 ** 9)[-1][0] + 60, tmp + '/rec', {}); st = starts(tmp + '/rec.ev')
if 'SWEEP' in opt:      # start tic and wanted state of every level from its own recording
    for i, (m, _, _) in enumerate(st[:-1]):
        j = json.load(open(f'{d}/{m}/best.json')); bot(m, f'{d}/{m}/best.txt', 10 ** 9, j['start'] + 5, f'{tmp}/s{m}', {}); q = [z for z in starts(f'{tmp}/s{m}.ev') if z[0] == m and z[1] == j['start']]
        if not q: sys.exit(f'E{ep}M{m[1]}: its recording has no start at {j["start"]}')
        st[i] = q[0]
# keys left over from the level before go up 3 tics early: one more event on the first tic would delay the first step
res = keys(rec, 0, st[0][1]); at = st[0][1]; lost = 0; carry = held(rec, at)
for (m, s0, _), (nm, n0, want) in zip(st, st[1:]):
    fs = [f'{d}/{m}/best.json'] if 'SWEEP' in opt else sorted(glob.glob(f'{d}/{m}/[0-9]*.json'), key=lambda f: (json.load(open(f))['owed'], json.load(open(f))['next'])); b = fs[0][:-5]; j = json.load(open(b + '.json')); nx = j['next']; ev = f'{tmp}/e{m}.ev' if 'SWEEP' in opt else b + '.ev'
    if 'SWEEP' in opt: bot(m, b + '.txt', 10 ** 9, nx + 5, f'{tmp}/e{m}', {}); same = [z for z in starts(f'{tmp}/e{m}.ev') if z[0] == nm and z[2]['sig'] == want['sig']]
    done = max([int(l.split()[0]) for l in open(ev) if l.split()[1] in ('kill', 'item') and int(l.split()[0]) >= s0] or [s0])
    if b.endswith('/0') or 'SWEEP' in opt and same: best = (nx, b + '.txt')
    else:
        best = None; seen = set(); f = f'{tmp}/{m}'; key = str(int(want['weapon']) + 1)
        for walk, A, more, back in (True, '4', 0, 660), (True, '3', 0, 660), (True, '4', 0, 2500), (True, '3', 0, 2500), (False, '4', 0, 400), (False, '3', 0, 400), (False, '3', 200, 400), (False, '4', 200, 1200), (False, '3', 200, 1200):      # the recorded way to the exit with other shots; if nothing fits the bot walks there itself (slower)
            t = max(done + 2, nx - back); span = max(5, nx - 60 - t) + more; x = {'DG_BOT_ENDS': f'{t},{TRIES if walk else TRIES // 5},{span},{W}' + (f',{A},{key}' if key != A else ''), 'DG_BOT_ENDSOUT': f + '.ends'}
            bot(m, b + '.txt', 10 ** 9 if walk else t - 1, nx + (20 if walk else 300 + 2 * more), f, x); fit = []
            for l in open(f + '.ends') if os.path.exists(f + '.ends') else []:
                r = dict(q.split('=') for q in l.split()); seen.add(r['sig'])
                if r['result'] == 'exit' and r['sig'] == want['sig'] and r['rw'] == want['weapon'] and int(r['owed']) <= j['owed'] and all(int(r[a]) >= .5 * int(want[a]) for a in ('bullets', 'shells', 'cells', 'rockets')): fit.append((int(r['next']), -int(r['bullets']), r['shoot']))
            for n, _, sh in sorted(fit)[:5]:        # once more, with the keys written down
                bot(m, b + '.txt', n if walk else t - 1, n + 2, f, {'DG_BOT_SHOOT': sh}); q = [z for z in starts(f + '.ev') if z[1] == n and z[0] == nm]
                if q and q[0][2]['sig'] == want['sig']: os.replace(f + '.txt', f + '.best'); best = (n, f + '.best'); break
            if best: break
        if not best and 'SWEEP' in opt: sys.exit(f'E{ep}M{m[1]}: no end fits ({len(seen)} different ones)')
        if not best: print(f'E{ep}M{m[1]}: no end fits ({len(seen)} different ones), the old level stays'); best = (n0, f'{d}/{m}/0.txt')
    ks = keys(best[1], s0, best[0]); h = held(best[1], s0); down = set(h); res += [(at - 3, 'up', k) for k in sorted(carry - h)] + [(at - 3, 'down', k) for k in sorted(h - carry)]
    for _, a, k in ks: (down.add if a == 'down' else down.discard)(k)
    res += [(t + at, a, k) for t, a, k in ks] ; carry = down; at += best[0] - s0; lost += best[0] - nx
    print(f'E{ep}M{m[1]}: {n0 - s0} -> {best[0] - s0} tics (fitting the end {best[0] - nx:+d})', flush=True)
h = held(rec, st[-1][1]); res += [(at - 3, 'up', k) for k in sorted(carry - h)] + [(at - 3, 'down', k) for k in sorted(h - carry)] + [(t + at, a, k) for t, a, k in keys(rec, st[-1][1], 10 ** 9)]; res.sort(key=lambda q: q[0]); open(out, 'w').writelines(f'{t} {a} {k}\n' for t, a, k in res); print('whole recording', keys(rec, 0, 10 ** 9)[-1][0], '->', res[-1][0], 'fitting cost', lost)
for f in glob.glob(tmp + '/*'): os.remove(f)
os.rmdir(tmp)
