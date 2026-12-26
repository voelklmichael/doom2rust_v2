import sys; import os; sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))['MAP13']
V=wadmap.rec(m['VERTEXES'],'<hh');L=wadmap.rec(m['LINEDEFS'],'<7H');S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sh');C=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
def sec_at(x,y):
    best=None
    for i,l in enumerate(L):
        a,b=V[l[0]],V[l[1]]
        if (a[0]-b[0])==0 and min(a[1],b[1])<=y<=max(a[1],b[1]) and abs(x-a[0])<=99999:
            pass
    # brute: point-in-sector via ray cast over one-sided wall of sector on the right of nearest line
    bd=1e18
    for i,l in enumerate(L):
        a,b=V[l[0]],V[l[1]]; dx,dy=b[0]-a[0],b[1]-a[1]; t=max(0,min(1,((x-a[0])*dx+(y-a[1])*dy)/float(dx*dx+dy*dy or 1)))
        px,py=a[0]+t*dx,a[1]+t*dy; d=(px-x)**2+(py-y)**2
        if d<bd:
            bd=d; side=S[l[4]] if l[4]!=65535 else None
            # right side of line direction (x-right, y-up) is front
            cr=dx*(y-a[1])-dy*(x-a[0])
            s=(side[1] if cr<0 else (S[l[5]] and l[5]))
            if l[5]!=65535 and cr>=0: s=S[l[5]]
            sidx = (l[4] if cr<0 else l[5])
            best=(i,sidx)
    sd=S[best[1]]
    return best, sd
for a in sys.argv[1:]:
    x,y=map(int,a.split(','))
    b,sd=sec_at(x,y); print(a,'nearest line',b[0],'side',b[1],'sector',sd[0] if False else S[b[1]][2] if False else 'see side')
print('sectors', [int(S[b[1]][5]) for b in [sec_at(*map(int,a.split(',')))[0] for a in sys.argv[1:]]])
