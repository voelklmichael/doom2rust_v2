import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
# box.py MAPxx x0 y0 x1 y1: all lines in the box, things, and the tags of the sectors seen
mm=sys.argv[1]; x0,y0,x1,y1=map(int,sys.argv[2:6])
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[mm]; V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
seen=set()
for i,l in enumerate(L):
    a,b=V[l[0]],V[l[1]]; f,k=sec(l[5]),sec(l[6])
    if max(a[0],b[0])>=x0 and min(a[0],b[0])<=x1 and max(a[1],b[1])>=y0 and min(a[1],b[1])<=y1: print(i,a,b,'fl',l[2],'sp',l[3],l[4],'s',f,k,C[f][:2],C[k][:2] if k>=0 else ''); seen|={f,k}
print('sectors',{s:(C[s][0],C[s][1],'special',C[s][5],'tag',C[s][6]) for s in seen if s>=0 and (C[s][5] or C[s][6])})
tg={C[s][6] for s in seen if s>=0}-{0}
print('lines for these tags',[(i,l[3],l[4],V[l[0]],V[l[1]],sec(l[5]),sec(l[6])) for i,l in enumerate(L) if l[4] in tg and l[3]])
print('things',[(t[:2],t[3]) for t in wadmap.rec(m['THINGS'],'<hhhhh') if x0<=t[0]<=x1 and y0<=t[1]<=y1])
