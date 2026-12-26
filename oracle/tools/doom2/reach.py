# reach.py MAPnn FROM[,..] TO[,..]: the way from one sector to another, with the lines, lifts, and poison floors on it
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap,heapq
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv.pop(1)]
V=wadmap.rec(m['VERTEXES'],'<hh');L=wadmap.rec(m['LINEDEFS'],'<7H');S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sh');C=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
E={}
for i,l in enumerate(L):
    if l[6]==65535 or l[2]&1: continue
    a,b=S[l[5]][5],S[l[6]][5]
    if a==b: continue
    A,B=V[l[0]],V[l[1]]
    if abs(A[0]-B[0])+abs(A[1]-B[1])<33: continue
    for s,t in((a,b),(b,a)):
        up=C[t][0]-C[s][0]; tagged=C[t][6] or C[s][6]
        c=1
        if up>24: c=1000 if tagged else None
        if c and C[t][5] in(4,5,7,11,16): c+=30
        if c is None: continue
        E.setdefault(s,[]).append((t,c,i,l[3]))
def path(s,g):
    D={s:0};P={};q=[(0,s)]
    while q:
        d,u=heapq.heappop(q)
        if u==g: break
        if d>D[u]: continue
        for t,c,i,sp in E.get(u,[]):
            if d+c<D.get(t,1e9): D[t]=d+c;P[t]=(u,i,sp,c);heapq.heappush(q,(d+c,t))
    if g not in D: return None
    r=[];u=g
    while u!=s: p=P[u]; r.append(f"{'LIFT ' if p[3]>=1000 else ''}{'poison ' if p[3]%1000>30 else ''}s{u}(f{C[u][0]}{'t'+str(C[u][6]) if C[u][6] else ''}) by L{p[1]}{':sp'+str(p[2]) if p[2] else ''}"); u=p[0]
    return D[g],r[::-1]
for s in(int(x) for x in sys.argv[1].split(',')):
    for g in(int(x) for x in sys.argv[2].split(',')):
        r=path(s,g); print(f's{s}->s{g}:',r[0] if r else 'none',' > '.join(r[1]) if r else ''); 
