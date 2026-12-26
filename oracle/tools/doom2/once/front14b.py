import sys; import os; sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))['MAP14']
V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
E=[]
for i,l in enumerate(L):
    if l[6]==65535 or l[2]&1: continue
    a,b=sec(l[5]),sec(l[6])
    if a!=b: E.append((i,a,b))
skip=set(map(int,sys.argv[4].split(",")))
mov=lambda s: C[s][6] or C[s][0]==C[s][1]
def ok(a,b):   # from a to b
    if a in skip or b in skip: return False
    if C[a][0]==C[a][1] or C[b][0]==C[b][1] or (mov(b) and C[b][0]-C[a][0]>24): return True
    return C[b][0]-C[a][0]<=24 and min(C[a][1],C[b][1])-max(C[a][0],C[b][0])>=56
def flood(s,rev):
    seen={s}; q=[s]
    while q:
        x=q.pop()
        for i,a,b in E:
            for u,v in((a,b),(b,a)):
                if (u if not rev else v)==x:
                    w=v if not rev else u
                    if w not in seen and ok(u,v): seen.add(w); q.append(w)
    return seen
f=flood(int(sys.argv[1]),0); k=flood(int(sys.argv[2]),1)
print('forward',len(f),'back',len(k),'common',len(f&k))
if not f&k:
    for i,a,b in E:
        for u,v in((a,b),(b,a)):
            if u in f and v in k: print('edge',i,V[L[i][0]],V[L[i][1]],'from',u,C[u][:2],'to',v,C[v][:2],'sp',L[i][3])
for s in sorted(k)[:60]:
    p=[V[v] for l in L if s in (sec(l[5]),sec(l[6])) for v in l[:2]]; print('K',s,C[s][:2],'tag',C[s][6],'x',min(q[0] for q in p),max(q[0] for q in p),'y',min(q[1] for q in p),max(q[1] for q in p)) if not f&k else None
