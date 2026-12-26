import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv[1]]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH'); SE=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
g={}
for i,l in enumerate(L):
    if l[3] not in (0,1): g.setdefault((l[3],l[4]),[]).append(i)
for (s,t),ls in sorted(g.items()):
    a,b=V[L[ls[0]][0]],V[L[ls[0]][1]]; secs=[(k,SE[k][:2]) for k in range(len(SE)) if SE[k][6]==t and t]
    print(s,t,len(ls),ls[:4],a,b,secs[:6])
