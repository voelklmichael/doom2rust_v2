#!/usr/bin/env python3
"""sectorgraph.py WAD MAP : sector-level reachability with triggers (keys, levers, doors, lifts, raises, teleports).
Prints the unlock order (rounds) and what stays unreachable."""
import sys, os, collections
import struct, re
class w:   # minimal WAD reader (no imaging dependencies)
    @staticmethod
    def load_wad(path):
        d = open(path, 'rb').read(); ident, n, off = struct.unpack_from('<4sii', d, 0); lumps = []
        for i in range(n):
            p, sz, nm = struct.unpack_from('<ii8s', d, off + 16 * i); lumps.append((nm.rstrip(b'\0').decode('ascii').upper(), d[p:p + sz]))
        return lumps
    @staticmethod
    def maps_of(lumps):
        out = {}
        for i, (n, _) in enumerate(lumps):
            if re.fullmatch(r'E\dM\d|MAP\d\d', n) and i + 1 < len(lumps) and lumps[i + 1][0] == 'THINGS':
                out[n] = {nm: dat for nm, dat in lumps[i + 1:i + 11]}
        return out
    @staticmethod
    def rec(data, fmt):
        sz = struct.calcsize(fmt); return [struct.unpack_from(fmt, data, i) for i in range(0, len(data) - sz + 1, sz)]
wad, name = sys.argv[1:3]
m = w.maps_of(w.load_wad(wad))[name]
V = w.rec(m['VERTEXES'], '<hh'); L = w.rec(m['LINEDEFS'], '<7H'); SD = w.rec(m['SIDEDEFS'], '<hh8s8s8sH')
SE = w.rec(m['SECTORS'], '<hh8s8shhh'); TH = w.rec(m['THINGS'], '<5h')
SEG = w.rec(m['SEGS'], '<6h'); SS = w.rec(m['SSECTORS'], '<hh'); ND = w.rec(m['NODES'], '<12hHH') if False else None
import struct
ND = [struct.unpack_from('<4h8h2H', m['NODES'], i) for i in range(0, len(m['NODES']), 28)]
def sec_of_ss(i):
    cnt, first = SS[i]; sg = SEG[first]; l = L[sg[3]]; sd = l[5] if sg[4] == 0 else l[6]; return SD[sd][5]
def sector_at(x, y):
    n = len(ND) - 1
    while True:
        nd = ND[n]; dx, dy = x - nd[0], y - nd[1]
        side = 0 if dy * nd[2] < nd[3] * dx else 1
        ch = nd[12 + side]
        if ch & 0x8000: return sec_of_ss(ch & 0x7fff)
        n = ch
NS = len(SE)
floor0 = [s[0] for s in SE]; ceil0 = [s[1] for s in SE]; tag = [s[6] for s in SE]
flat = [s[3] for s in SE]
adj = collections.defaultdict(set); border = collections.defaultdict(list)
for i, l in enumerate(L):
    if l[6] != 0xFFFF and l[5] != 0xFFFF:
        a, b = SD[l[5]][5], SD[l[6]][5]
        if a != b: adj[a].add(b); adj[b].add(a); border[(a, b)].append(i); border[(b, a)].append(i)
def side_sec(l, k): sd = l[5 + k]; return SD[sd][5] if sd != 0xFFFF else None
KEYS = {5: 'blue', 40: 'blue', 6: 'yellow', 39: 'yellow', 13: 'red', 38: 'red'}
KEYDOOR = {26: 'blue', 32: 'blue', 99: 'blue', 133: 'blue', 27: 'yellow', 34: 'yellow', 136: 'yellow', 137: 'yellow', 28: 'red', 33: 'red', 134: 'red', 135: 'red'}
DOOR = {1,2,4,26,27,28,29,31,32,33,34,46,61,63,86,90,99,103,105,106,109,108,111,112,114,115,117,118,133,134,135,136,137}
LIFT = {10,21,62,88,120,121,122,123,53,87}
RAISE_NEXT = {18,20,22,47,68,69,95,119,128,129,130,131,132}
RAISE_CEIL = {5,24,64,91,101}
RAISE_N = {14:32,15:24,58:24,59:24,66:24,67:32,92:24,93:24,140:512}
RAISE_CRUSH = {55,56,65,94}
LOWER_LOW = {23,37,38,60,82,84}; LOWER_HIGH = {19,45,83,102}; LOWER_8 = {36,70,71,98}
STAIRS = {7,8,100,127}
TELE = {39, 97}
W = {2,3,4,5,6,8,10,12,13,16,17,19,22,25,30,35,36,37,38,39,40,44,52,53,54,56,57,58,59,72,73,74,75,76,77,79,80,81,82,83,84,86,87,88,89,90,91,92,93,94,95,96,97,100,104,105,106,107,108,109,110,119,120,121,124,125,126,128,129,130}
G = {24, 46, 47}
EXITS = {11, 51, 52, 124}
def is_walk(sp): return sp in W
def is_gun(sp): return sp in G
def is_manual_door(sp): return sp in {1,26,27,28,31,32,33,34,117,118}
floor = list(floor0); ceil = list(ceil0)
reach = set(); keys = set(); fired = set(); lifts_on = set(); notes = []
for t in TH:
    if t[3] == 1: start = sector_at(t[0], t[1])
items = collections.defaultdict(list)
PICK = {2001,2002,2003,2004,2005,2006,2007,2008,2010,2011,2012,2013,2014,2015,2018,2019,2022,2023,2024,2025,2026,2045,2046,2047,2048,2049,8,17,83,5,6,13,38,39,40}
for t in TH:
    if t[3] in PICK: items[sector_at(t[0], t[1])].append(t[3])
mons = collections.defaultdict(int)
MON = {3004,9,3001,3002,58,3003,3005,3006,16,7,64,65,66,67,68,69,71,72,84,88,89,3000,2035,2035}
for t in TH:
    if t[3] in MON: mons[sector_at(t[0], t[1])] += 1
tele_dest = collections.defaultdict(list)
for t in TH:
    if t[3] == 14: tele_dest[sector_at(t[0], t[1])].append(t)
def nbr_min_ceil(s): return min([ceil[n] for n in adj[s]] or [ceil[s]])
def passable(a, b, k):
    if ceil[a] - floor[b] < 56 and False: pass
    top = min(ceil[a], ceil[b]); bot = max(floor[a], floor[b])
    if top - bot < 56: return False
    if floor[b] - floor[a] > 24: 
        return False
    return True
def line_blocking(i): return L[i][2] & 1
def edges_ok(a, b):
    ls = [i for i in border[(a, b)] if not line_blocking(i)]
    return bool(ls) and passable(a, b, None)
def apply(i, sp, tg):
    l = L[i]; desc = ''
    secs = [s for s in range(NS) if tag[s] == tg] if tg else ([side_sec(l, 1)] if side_sec(l, 1) is not None else [])
    ch = False
    for s in secs:
        if sp in DOOR:
            nc = nbr_min_ceil(s) if False else max([ceil[n] for n in adj[s]] + [ceil[s]]) if False else min([ceil[n] for n in adj[s]] or [ceil[s]])
            if ceil[s] < nc: ceil[s] = nc; ch = True
        elif sp in RAISE_NEXT:
            hs = sorted({floor[n] for n in adj[s] if floor[n] > floor[s]})
            if hs: floor[s] = hs[0]; ch = True
        elif sp in RAISE_CEIL:
            nc = min([ceil[n] for n in adj[s]]); 
            if nc > floor[s]: floor[s] = nc; ch = True
        elif sp in RAISE_N: floor[s] += RAISE_N[sp]; ch = True
        elif sp in RAISE_CRUSH: floor[s] = ceil[s] - 8; ch = True
        elif sp in LOWER_LOW:
            lo = min([floor[n] for n in adj[s]]); 
            if lo < floor[s]: floor[s] = lo; ch = True
        elif sp in LOWER_HIGH:
            hi = max([floor[n] for n in adj[s]]);
            if hi < floor[s]: floor[s] = hi; ch = True
        elif sp in LOWER_8:
            hi = max([floor[n] for n in adj[s]]) + 8
            if hi < floor[s]: floor[s] = hi; ch = True
        elif sp in LIFT:
            if s not in lifts_on: lifts_on.add(s); ch = True
        elif sp in STAIRS:
            cur = s; h = floor[s]; seen = {s}
            while True:
                h += 8 if sp in (7, 8) else 16; floor[cur] = max(floor[cur], h); ch = True
                nxt = None
                for n in adj[cur]:
                    if n not in seen and flat[n] == flat[cur] and any(SD[L[j][5]][5] == cur for j in border[(cur, n)]): nxt = n; break
                if nxt is None: break
                seen.add(nxt); cur = nxt
        elif sp in TELE:
            for d in tele_dest.get(s, []): 
                if s not in reach: reach.add(s); ch = True
    return ch
tele = collections.defaultdict(set)   # teleporter lines work from the front side only
for i, l in enumerate(L):
    if l[3] in TELE and l[4]:
        d = [s for s in range(NS) if tag[s] == l[4] and tele_dest.get(s)]
        if d: tele[side_sec(l, 0)].add(d[0])
def nbrs(a): return adj[a] | tele[a]
def can_move(a, b):
    if b in tele[a]: return True
    if edges_ok(a, b): return True
    return b in lifts_on and a in lift_edges(b) and ceil[b] - floor[a] >= 56
def compute_safe():
    # sectors from which the start sector is still reachable (no one-way trap)
    safe = {start}; ch = True
    while ch:
        ch = False
        for a in reach:
            if a in safe: continue
            if any(b in safe and can_move(a, b) for b in nbrs(a)): safe.add(a); ch = True
    return safe
def lift_edges(s):
    out = []
    lo = min(floor[n] for n in adj[s])
    return [n for n in adj[s] if floor[n] <= lo + 24]
def trig_sectors(i):
    l = L[i]; return [x for x in (side_sec(l, 0), side_sec(l, 1)) if x is not None]
def simulate(banned=frozenset()):
    global floor, ceil, reach, keys, fired, lifts_on, notes, rounds, start, step
    floor = list(floor0); ceil = list(ceil0)
    reach = set(); keys = set(); fired = set(); lifts_on = set(); notes = []
    rounds = []
    reach.add(start); step = 0
    order = [(0, 'start', start)]
    strict = True
    while True:
        changed = True
        newly = []
        while changed:
            changed = False
            for a in list(reach):
                for b in nbrs(a):
                    if b in reach: continue
                    ok = b in tele[a] or edges_ok(a, b)
                    if not ok and b in lifts_on:
                        ok = a in lift_edges(b) and ceil[b] - floor[a] >= 56
                    if ok: reach.add(b); newly.append(b); changed = True
            for t in list(items):   # keys
                if t in reach:
                    for it in items[t]:
                        if it in KEYS and KEYS[it] not in keys: keys.add(KEYS[it]); notes.append(f'  got {KEYS[it]} key in sector {t}'); changed = True
        fires = []
        allow = compute_safe() if strict else reach
        for i, l in enumerate(L):
            sp = l[3]
            if not sp or i in fired or i in banned: continue
            ts = trig_sectors(i)
            if sp in KEYDOOR and KEYDOOR[sp] not in keys: continue
            can = False
            if is_walk(sp) or is_gun(sp): can = any(s in allow for s in ts)
            else:
                fs = side_sec(l, 0)
                can = fs in allow if fs is not None else False
            if sp == 48 or sp in TELE or not can: continue
            if sp in EXITS: fired.add(i); fires.append((i, sp, 'EXIT')); continue
            if sp in DOOR or sp in LIFT or sp in RAISE_NEXT or sp in RAISE_CEIL or sp in RAISE_N or sp in RAISE_CRUSH or sp in LOWER_LOW or sp in LOWER_HIGH or sp in LOWER_8 or sp in STAIRS or sp in TELE:
                before = (tuple(floor), tuple(ceil), len(lifts_on))
                if sp in TELE and l[4]:
                    for s in range(NS):
                        if tag[s] == l[4] and tele_dest.get(s) and s not in reach: reach.add(s); newly.append(s); fires.append((i, sp, 'tele')); 
                    fired.add(i); continue
                ch = apply(i, sp, l[4] if not is_manual_door(sp) else 0)
                fired.add(i)
                if ch: fires.append((i, sp, f'tag {l[4]}'))
        step += 1
        if not newly and not fires:
            if strict: strict = False; continue
            break
        if not strict and (newly or fires): strict = True
        rounds.append((step, newly, fires))

    return rounds

PREBAN = {int(x) for x in os.environ.get('BAN', '').split(',') if x}
rounds = simulate(frozenset(PREBAN))
base_reach = set(reach); base_fired = [(i, sp) for st, nw, fs in rounds for (i, sp, d) in fs]
good = lambda: {s for s in reach if items.get(s) or mons.get(s)} | {s for s in reach if False}
exit_secs = [trig_sectors(i)[0] for i, l in enumerate(L) if l[3] in (11,)]
target = {s for s in base_reach if items.get(s)}
need_exit = any(s in base_reach for s in exit_secs)
plan = [i for i, sp in base_fired]
banned = set(PREBAN)
for i in list(plan):
    simulate(banned | {i})
    ok = target <= reach and (not need_exit or any(s in reach for s in exit_secs))
    if ok: banned.add(i)
simulate(banned)
print(f'{name}: sectors {NS}, start sector {start}')
for step, newly, fires in rounds:
    print(f'-- round {step}')
    for i, sp, d in fires:
        a = L[i]; print(f'   fire line {i} special {sp} ({d}) at ({V[a[0]][0]},{V[a[0]][1]}) sector {trig_sectors(i)}')
    if newly:
        ni = sum(len(items.get(s, [])) for s in newly); nm = sum(mons.get(s, 0) for s in newly)
        print(f'   newly reachable: {len(newly)} sectors, {ni} items, {nm} monsters: {sorted(set(newly))[:40]}')
for n in notes: print(n)
un = [s for s in range(NS) if s not in reach]
print('unreachable sectors:', len(un), 'items there:', sum(len(items.get(s, [])) for s in un), 'monsters', sum(mons.get(s, 0) for s in un))
for s in un:
    if items.get(s): print(f'   sector {s} floor {floor[s]} ceil {ceil[s]} items {len(items[s])} tag {tag[s]} nbrs {sorted(adj[s])}')
print('unfired special lines whose trigger area is unreachable:')
for i, l in enumerate(L):
    if l[3] and i not in fired and l[3] != 48: print(f'   line {i} special {l[3]} tag {l[4]} sectors {trig_sectors(i)} at ({V[l[0]][0]},{V[l[0]][1]})')

print('\n== minimal plan (line, special, tag, sector, position) in firing order; RUSH = go at once after a lift trigger:')
prev_lift = False
lift_tags = {l[4] for l in L if l[3] in LIFT and l[4]}
for st, nw, fs in rounds:
    for i, sp, d in fs:
        if i in banned: continue
        a = L[i]
        rush = prev_lift and sp not in LIFT and any(tag[x] in lift_tags for x in trig_sectors(i))
        print(f'PLAN {"!" if rush else ""}{i} {sp} tag{a[4]} sec{trig_sectors(i)} ({V[a[0]][0]},{V[a[0]][1]})-({V[a[1]][0]},{V[a[1]][1]}) round {st}')
        prev_lift = (sp in LIFT) or rush

if len(sys.argv) > 3:
    goal = int(sys.argv[3]); par = {start: None}; dq = collections.deque([start])
    while dq:
        a = dq.popleft()
        for b in nbrs(a):
            if b not in par and can_move(a, b): par[b] = a; dq.append(b)
    ch = []; c = goal
    while c is not None and c in par: ch.append(c); c = par[c]
    print('PATH to', goal, ':')
    for s in reversed(ch):
        print(f'   sector {s} floor {floor[s]} (orig {floor0[s]}) ceil {ceil[s]} (orig {ceil0[s]}) tag {tag[s]} lift={s in lifts_on}')
