#!/usr/bin/env python3
"""levers.py WAD MAP : list every special line: trigger, effect, tag -> target sectors (heights, bbox), position."""
import sys, os
sys.path.insert(0, os.path.dirname(__file__))
import wadmap as w
T = {}
def a(ids, trig, desc):
    for i in ids: T[i] = (trig, desc)
a([1], 'DR', 'door open-wait-close (use)'); a([26], 'DR', 'BLUE door'); a([27], 'DR', 'YELLOW door'); a([28], 'DR', 'RED door')
a([31], 'D1', 'door open stay'); a([32], 'D1', 'BLUE door open stay'); a([34], 'D1', 'YELLOW door open stay'); a([33], 'D1', 'RED door open stay')
a([117], 'DR', 'turbo door'); a([118], 'D1', 'turbo door open stay')
a([2], 'W1', 'door open stay'); a([3], 'W1', 'door close'); a([4], 'W1', 'door open-wait-close'); a([16], 'W1', 'door close-wait-open'); a([5], 'W1', 'floor raise to lowest ceiling')
a([6], 'W1', 'crusher fast'); a([8], 'W1', 'BUILD STAIRS (raise)'); a([7], 'S1', 'BUILD STAIRS (raise)'); a([9], 'S1', 'donut'); a([10], 'W1', 'lift lower-wait-raise')
a([11], 'S1', 'EXIT'); a([12], 'W1', 'light to brightest'); a([13], 'W1', 'light 255'); a([14], 'S1', 'floor raise 32 + texture'); a([15], 'S1', 'floor raise 24 + texture')
a([17], 'W1', 'light strobe'); a([18], 'S1', 'floor raise to next higher'); a([19], 'W1', 'floor lower to highest floor'); a([20], 'S1', 'floor raise to next higher + texture')
a([21], 'S1', 'lift lower-wait-raise'); a([22], 'W1', 'floor raise to next higher + texture'); a([23], 'S1', 'floor lower to lowest'); a([24], 'G1', 'floor raise to lowest ceiling')
a([25], 'W1', 'crusher'); a([29], 'S1', 'door open-wait-close'); a([30], 'W1', 'floor raise by shortest lower texture'); a([35], 'W1', 'light 35')
a([36], 'W1', 'floor lower to 8 above higher floor (fast)'); a([37], 'W1', 'floor lower + change'); a([38], 'W1', 'floor lower to lowest floor'); a([39], 'W1', 'TELEPORT')
a([40], 'W1', 'ceiling raise to highest'); a([41], 'S1', 'ceiling lower to floor'); a([42], 'SR', 'door close'); a([43], 'SR', 'ceiling lower to floor'); a([44], 'W1', 'ceiling lower to 8 above floor')
a([45], 'SR', 'floor lower to highest floor'); a([46], 'GR', 'door open stay'); a([47], 'G1', 'floor raise to next higher + texture'); a([48], 'SCROLL', 'scrolling wall')
a([49], 'S1', 'ceiling lower to 8 above floor (crush)'); a([50], 'S1', 'door close'); a([51], 'S1', 'SECRET EXIT'); a([52], 'W1', 'EXIT'); a([53], 'W1', 'platform perpetual raise'); a([54], 'W1', 'platform stop')
a([55], 'S1', 'floor raise to 8 below ceiling (crush)'); a([56], 'W1', 'floor raise to 8 below ceiling (crush)'); a([57], 'W1', 'crusher stop'); a([58], 'W1', 'floor raise 24'); a([59], 'W1', 'floor raise 24 + change')
a([60], 'SR', 'floor lower to lowest floor'); a([61], 'SR', 'door open stay'); a([62], 'SR', 'lift lower-wait-raise'); a([63], 'SR', 'door open-wait-close'); a([64], 'SR', 'floor raise to lowest ceiling')
a([65], 'SR', 'floor raise 8 below ceiling (crush)'); a([66], 'SR', 'floor raise 24 + change'); a([67], 'SR', 'floor raise 32 + change'); a([68], 'SR', 'floor raise to next higher + change'); a([69], 'SR', 'floor raise to next higher floor')
a([70], 'SR', 'floor lower to 8 above higher floor (fast)'); a([71], 'S1', 'floor lower to 8 above higher floor (fast)'); a([72], 'WR', 'ceiling lower to 8 above floor'); a([73], 'WR', 'crusher slow'); a([74], 'WR', 'crusher stop'); a([75], 'WR', 'door close')
a([76], 'WR', 'door close-wait-open'); a([77], 'WR', 'crusher fast'); a([78], 'SR', 'floor change texture'); a([79], 'WR', 'light 35'); a([80], 'WR', 'light brightest'); a([81], 'WR', 'light 255'); a([82], 'WR', 'floor lower to lowest floor')
a([83], 'WR', 'floor lower to highest floor'); a([84], 'WR', 'floor lower + change'); a([86], 'WR', 'door open stay'); a([87], 'WR', 'platform perpetual raise'); a([88], 'WR', 'LIFT lower-wait-raise'); a([89], 'WR', 'platform stop')
a([90], 'WR', 'door open-wait-close'); a([91], 'WR', 'floor raise to lowest ceiling'); a([92], 'WR', 'floor raise 24'); a([93], 'WR', 'floor raise 24 + change'); a([94], 'WR', 'floor raise 8 below ceiling (crush)'); a([95], 'WR', 'floor raise to next higher + change')
a([96], 'WR', 'floor raise by shortest lower texture'); a([97], 'WR', 'TELEPORT'); a([98], 'WR', 'floor lower to 8 above higher floor'); a([99], 'SR', 'BLUE door open stay (fast)'); a([100], 'W1', 'BUILD STAIRS turbo'); a([101], 'S1', 'floor raise to lowest ceiling')
a([102], 'S1', 'floor lower to highest floor'); a([103], 'S1', 'door open stay'); a([104], 'W1', 'light to min'); a([105], 'WR', 'door fast open-wait-close'); a([106], 'WR', 'door fast open stay'); a([107], 'WR', 'door fast close')
a([108], 'W1', 'door fast open-wait-close'); a([109], 'W1', 'door fast open stay'); a([110], 'W1', 'door fast close'); a([111], 'S1', 'door fast open-wait-close'); a([112], 'S1', 'door fast open stay'); a([113], 'S1', 'door fast close')
a([114], 'SR', 'door fast open-wait-close'); a([115], 'SR', 'door fast open stay'); a([116], 'SR', 'door fast close'); a([119], 'W1', 'floor raise to next higher floor'); a([120], 'WR', 'LIFT fast'); a([121], 'W1', 'LIFT fast'); a([122], 'S1', 'LIFT fast'); a([123], 'SR', 'LIFT fast')
a([124], 'W1', 'SECRET EXIT'); a([125], 'W1', 'monster-only teleport'); a([126], 'WR', 'monster-only teleport'); a([127], 'S1', 'BUILD STAIRS turbo'); a([128], 'WR', 'floor raise to next higher'); a([129], 'WR', 'floor raise to next higher fast')
a([130], 'W1', 'floor raise to next higher fast'); a([131], 'S1', 'floor raise to next higher fast'); a([132], 'SR', 'floor raise to next higher fast'); a([133], 'S1', 'BLUE door fast open stay'); a([134], 'SR', 'RED door fast open stay'); a([135], 'S1', 'RED door fast open stay')
a([136], 'SR', 'YELLOW door fast open stay'); a([137], 'S1', 'YELLOW door fast open stay'); a([138], 'SR', 'light 255'); a([139], 'SR', 'light 35'); a([140], 'S1', 'floor raise 512')

def main(wad, name):
    m = w.maps_of(w.load_wad(wad))[name]
    V = w.rec(m['VERTEXES'], '<hh'); L = w.rec(m['LINEDEFS'], '<7H'); SD = w.rec(m['SIDEDEFS'], '<hh8s8s8sH'); SE = w.rec(m['SECTORS'], '<hh8s8shhh')
    secs = {}
    for i, l in enumerate(L):
        for sd in (l[5], l[6]):
            if sd != 0xFFFF: secs.setdefault(SD[sd][5], []).append(V[l[0]]); secs[SD[sd][5]].append(V[l[1]])
    def bbox(s):
        p = secs.get(s, []); 
        return (min(x for x, y in p), min(y for x, y in p), max(x for x, y in p), max(y for x, y in p)) if p else None
    print(f'== {name}: specials')
    for i, l in enumerate(L):
        if not l[3] or l[3] == 48: continue
        trig, desc = T.get(l[3], ('?', f'type {l[3]}'))
        a, b = V[l[0]], V[l[1]]
        print(f'line {i:4d} [{trig}] {l[3]:3d} {desc:38s} at ({a[0]},{a[1]})-({b[0]},{b[1]}) tag {l[4]}')
        if l[4]:
            tg = [s for s, se in enumerate(SE) if se[6] == l[4]]
            for s in tg:
                se = SE[s]; print(f'        -> sector {s} floor {se[0]} ceil {se[1]} bbox {bbox(s)}')
    sec = [(s, se) for s, se in enumerate(SE) if se[5] in (9,)]
    print('secret sectors:', [(s, bbox(s)) for s, _ in sec])

main(sys.argv[1], sys.argv[2])
