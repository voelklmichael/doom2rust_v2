# secat.py MAPnn X,Y ..: the sector at these points
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv.pop(1)]
V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
def at(x,y):
    best=None
    for l in L:
        a,b=V[l[0]],V[l[1]]
        if (a[1]>y)!=(b[1]>y):
            X=a[0]+(y-a[1])*(b[0]-a[0])/(b[1]-a[1])
            if X>x and (best is None or X<best[0]): best=(X,sec(l[5]) if b[1]<a[1] else sec(l[6]))
    return best and best[1]
for p in sys.argv[1:]:
    x,y=map(int,p.split(',')); s=at(x,y); print(p,'sector',s,C[s][:2] if s is not None else '')
