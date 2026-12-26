# near.py MAP X Y R : lines and sectors around a point
import sys, os
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
m, X, Y, R = sys.argv[1], *map(int, sys.argv[2:5]); M = wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM.WAD')))[f'E{m[0]}M{m[1]}']
V = wadmap.rec(M['VERTEXES'], '<hh'); L = wadmap.rec(M['LINEDEFS'], '<HHHHHHH'); SD = wadmap.rec(M['SIDEDEFS'], '<hh8s8s8sH'); SE = wadmap.rec(M['SECTORS'], '<hh8s8shHH')
for i, l in enumerate(L):
    a, b = V[l[0]], V[l[1]]; dx, dy = b[0] - a[0], b[1] - a[1]; t = max(0, min(1, ((X - a[0]) * dx + (Y - a[1]) * dy) / max(1, dx * dx + dy * dy))); d = ((a[0] + t * dx - X) ** 2 + (a[1] + t * dy - Y) ** 2) ** .5
    if d < R: s = [SD[q][5] if q != 65535 else None for q in l[5:7]]; print(i, a, b, 'd=%d' % d, 'flags', l[2], 'special', l[3], 'tag', l[4], ' | '.join(f'sec{q} floor {SE[q][0]} ceil {SE[q][1]} tag {SE[q][6]} spec {SE[q][5]}' if q is not None else '-' for q in s))
