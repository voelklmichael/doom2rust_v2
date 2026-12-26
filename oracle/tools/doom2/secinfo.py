# secinfo.py DUMP MAPnn: teleport landings, tagged sectors with extents, sector under a point
import re,sys,struct
dump=sys.argv[1]
L=[]
for l in open(dump):
    m=re.match(r'^(\d+) \((-?\d+), (-?\d+)\) \((-?\d+), (-?\d+)\) fl (\d+) sp (\d+) (\d+) s (-?\d+) (-?\d+) (.*)',l)
    if m: L.append(tuple(map(int,m.groups()[:10]))+(m.group(11),))
def sec(x,y):
    best=None; y+=.5
    for i,x1,y1,x2,y2,f,sp,t,a,b,z in L:
        if (y1>y)!=(y2>y):
            xx=x1+(y-y1)*(x2-x1)/(y2-y1)
            if xx>x and (best is None or xx<best[0]):
                side=(x2-x1)*(y-y1)-(y2-y1)*(x-x1)
                best=(xx, b if side>0 else a)
    return best[1] if best else None
txt=open(dump).read()
S=eval(re.search(r'^sectors (\{.*\})',txt,re.M).group(1)); T=eval(re.search(r'^things (\[.*\])',txt,re.M).group(1))
def ext(s):
    p=[q for r in L if s in(r[8],r[9]) for q in((r[1],r[2]),(r[3],r[4]))]
    return (min(a for a,b in p),max(a for a,b in p),min(b for a,b in p),max(b for a,b in p)) if p else None
hs={}
for r in L:
    h=re.findall(r'\((-?\d+), (-?\d+)\)',r[10])
    if len(h)>0: hs[r[8]]=tuple(map(int,h[0]))
    if len(h)>1 and r[9]>=0: hs[r[9]]=tuple(map(int,h[1]))
if len(sys.argv)>3:
    for a in sys.argv[3:]:
        x,y=map(int,a.split(',')); s=sec(x,y); print(a,'sector',s,hs.get(s),ext(s),S.get(s))
    sys.exit()
print('teleport landings:'); 
for (x,y),t in T:
    if t==14: s=sec(x,y); print('  ',(x,y),'sector',s,hs.get(s),S.get(s))
print('tagged sectors:')
for s,v in sorted(S.items(),key=lambda q:q[1][-1]):
    if v[-1]: print('  tag',v[-1],'sector',s,hs.get(s),'x',ext(s)[:2],'y',ext(s)[2:],'lines',[(r[0],r[6]) for r in L if r[7]==v[-1]])
print('keys etc:',[(p,t) for p,t in T if t in(5,6,13,38,39,40,2013,2022,83,8,2018,2019,2024,2023)])
