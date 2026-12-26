import sys; import os; sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); import wadmap
from collections import deque
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))['MAP24']; V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
# free cells on the deep floor: 16-unit grid, a 34 wide box must not cross any line that borders something other than a deep floor
G=16; X0,Y0,X1,Y1=-3840,-3840,1600,1700
W=(X1-X0)//G; H=(Y1-Y0)//G; blocked=bytearray(W*H); deep=lambda s: s>=0 and C[s][0]<=-480
walls=[l for l in L if not(deep(sec(l[5])) and deep(sec(l[6])) and not l[2]&1)]
def hit(a,b,cx,cy,r):
    x0,y0,x1,y1=cx-r,cy-r,cx+r,cy+r; t0,t1=0.,1.; dx,dy=b[0]-a[0],b[1]-a[1]
    for p,q in ((-dx,a[0]-x0),(dx,x1-a[0]),(-dy,a[1]-y0),(dy,y1-a[1])):
        if p==0:
            if q<=0: return False
        else:
            t=q/p
            if p<0: t0=max(t0,t)
            else: t1=min(t1,t)
    return t0<t1
for l in walls:
    a,b=V[l[0]],V[l[1]]
    for i in range(max(0,(min(a[0],b[0])-X0)//G-2),min(W,(max(a[0],b[0])-X0)//G+3)):
        for j in range(max(0,(min(a[1],b[1])-Y0)//G-2),min(H,(max(a[1],b[1])-Y0)//G+3)):
            if not blocked[j*W+i] and hit(a,b,X0+i*G,Y0+j*G,16): blocked[j*W+i]=1
comp={}
def flood(c):
    q=deque([c]); s={c}
    while q:
        x=q.popleft(); i,j=x%W,x//W
        for d,e in ((1,0),(-1,0),(0,1),(0,-1)):
            if 0<=i+d<W and 0<=j+e<H:
                y=(j+e)*W+i+d
                if y not in s and not blocked[y]: s.add(y); q.append(y)
    return s
def cell(p): return ((p[1]-Y0)//G)*W+(p[0]-X0)//G
items=[(-1600,-640),(-3024,112),(-1824,480),(-880,-1856),(-1808,-2112),(-1344,-656),(112,-1312),(256,-384),(304,-2784),(-960,-2560),(-656,-2496),(-992,-3424),(-2336,-704),(-2304,-768),(-1984,-192),(-1344,-896),(-3520,-256),(-2240,512),(-2464,-704),(192,256),(-1120,-224),(-528,-3328)]
pads=[(-1760,-160),(-2208,-288),(-1696,-1568),(-1760,-672),(-352,-96),(864,-1376),(-160,-2848),(-480,-3168),(-3424,32),(-2912,1184),(-3232,1376)]
regs=[]
def near(p):
    for r in range(0,6):
        for d in range(-r,r+1):
            for e in range(-r,r+1):
                c=cell((p[0]+d*G,p[1]+e*G))
                if 0<=c<W*H and not blocked[c]: return c
    return None
for n,pts in (('item',items),('pad',pads)):
    for p in pts:
        c=near(p)
        k=next((i for i,r in enumerate(regs) if c in r),None)
        if k is None and c is not None: regs.append(flood(c)); k=len(regs)-1
        comp.setdefault(k,[]).append((n,p))
for k,v in comp.items(): 
    r=regs[k]; xs=[x%W*G+X0 for x in r]; ys=[x//W*G+Y0 for x in r]; print(k,'cells',len(r),'box',min(xs),min(ys),max(xs),max(ys),v)
if len(sys.argv)>4: # path A -> B
    a=near((int(sys.argv[1]),int(sys.argv[2]))); b=near((int(sys.argv[3]),int(sys.argv[4]))); pr={a:None}; q=deque([a])
    while q:
        x=q.popleft()
        if x==b: break
        i,j=x%W,x//W
        for d in (-1,0,1):
            for e in (-1,0,1):
                y=(j+e)*W+i+d
                if y not in pr and not blocked[y] and not blocked[j*W+i+d] and not blocked[(j+e)*W+i]: pr[y]=x; q.append(y)
    p=[]; x=b
    while x is not None and b in pr: p.append((x%W*G+X0,x//W*G+Y0)); x=pr[x]
    p=p[::-1]; print(len(p),'steps',[q for n,q in enumerate(p) if n in(0,len(p)-1) or (p[n][0]-p[n-1][0],p[n][1]-p[n-1][1])!=(p[n+1][0]-p[n][0],p[n+1][1]-p[n][1])])
