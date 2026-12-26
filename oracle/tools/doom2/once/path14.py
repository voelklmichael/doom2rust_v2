import sys; import os; sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))['MAP14']
V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
E=[]
for i,l in enumerate(L):
    if l[6]==65535 or l[2]&1: continue
    a,b=sec(l[5]),sec(l[6])
    if a!=b: E.append((i,a,b))
skip={223,233}|{224,225,226,227,228}  # red door, bars
mov=lambda s: C[s][6] or C[s][0]==C[s][1]
def ok(a,b):   # from a to b
    if a in skip or b in skip: return False
    if mov(a) or mov(b): return True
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

from collections import deque
def path(a,goal,minw):
    par={a:None}; q=deque([a])
    while q:
        x=q.popleft()
        if x==goal: break
        for i,p,r in E:
            A,B=V[L[i][0]],V[L[i][1]]
            if max(abs(A[0]-B[0]),abs(A[1]-B[1]))<minw: continue
            for u,v in((p,r),(r,p)):
                if u==x and v not in par and ok(u,v): par[v]=(x,i); q.append(v)
    if goal not in par: return None
    o=[]; x=goal
    while par[x]: p,i=par[x]; o.append((i,V[L[i][0]],V[L[i][1]],'sp',L[i][3],'to',x,C[x][:2],'tag',C[x][6])); x=p
    return o[::-1]
for st in (213,273):
  for w in (33,31,8):
    print(st,w); r=path(st,96,w); print('  none' if r is None else '\n'.join('  '+str(z) for z in r))
f=flood(213,0); print('spec lines usable from reachable:'); 
