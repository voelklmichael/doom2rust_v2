import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv[1]]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sh'); C=wadmap.rec(m['SECTORS'],'<hh8s8shhh'); T=wadmap.rec(m['THINGS'],'<hhhhh')
sec=lambda i:S[i][5] if i!=65535 else None
def inside(x,y,c):
    n=0
    for l in L:
        a,b=sec(l[5]),sec(l[6])
        if a==b or c not in (a,b): continue
        (x1,y1),(x2,y2)=V[l[0]],V[l[1]]
        if (y1>y)!=(y2>y) and x<(x2-x1)*(y-y1)/(y2-y1)+x1: n^=1
    return n
for q in sys.argv[2:]:
    if ',' in q:
        x,y=map(int,q.split(',')); print(q,'in',[c for c in range(len(C)) if inside(x+.5,y+.5,c)]); continue
    c=int(q); P=[p for l in L if c in (sec(l[5]),sec(l[6])) for p in (V[l[0]],V[l[1]])]
    print(c,'f%d c%d t%d tag%d'%(C[c][0],C[c][1],C[c][5],C[c][6]),'x',min(p[0] for p in P),max(p[0] for p in P),'y',min(p[1] for p in P),max(p[1] for p in P))
    for k,l in enumerate(L):
        a,b=sec(l[5]),sec(l[6])
        if b is not None and a!=b and c in (a,b):
            n=b if a==c else a; print('    ',k,'sp',l[3],'tag',l[4],V[l[0]],V[l[1]],'to',n,'f%d'%C[n][0],'BLK' if l[2]&1 else '')
if len(sys.argv)<9 or 1:
    tg={C[int(q)][6] for q in sys.argv[2:] if ',' not in q}-{0}
    print('triggers',[(k,l[3],l[4],V[l[0]],V[l[1]],sec(l[5])) for k,l in enumerate(L) if l[4] in tg and l[3]])
print('telesectors',[(t[:3],[(c,C[c][6]) for c in range(len(C)) if inside(t[0]+.5,t[1]+.5,c)]) for t in T if t[3]==14])
