import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
# front.py MAPxx STARTSECTOR: sectors reachable by plain walking and dropping; then every line from there to a sector not reached
mm=sys.argv[1]; st=[int(s) for s in sys.argv[2].split(',')]
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[mm]; V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh')); T=list(wadmap.rec(m['THINGS'],'<hhhhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
ed=[(i,sec(l[5]),sec(l[6]),l) for i,l in enumerate(L) if l[6]!=65535 and sec(l[5])!=sec(l[6])]
def ok(a,b,l):
    if l[2]&1: return False
    if ((V[l[0]][0]-V[l[1]][0])**2+(V[l[0]][1]-V[l[1]][1])**2)<33**2: return False
    return C[b][0]-C[a][0]<=24 and min(C[a][1],C[b][1])-max(C[a][0],C[b][0])>=56
R=set(st); q=list(st)
tele={}
for i,l in enumerate(L):
    if l[3] in (39,97): tele.setdefault(sec(l[5]),[]).append((i,l[4]))
while q:
    a=q.pop()
    for i,f,k,l in ed:
        for x,y in ((f,k),(k,f)):
            if x==a and y not in R and ok(x,y,l): R.add(y); q.append(y)
print('reached',sorted(R)); print('not',[(s,C[s][:2],C[s][6]) for s in range(len(C)) if s not in R])
for i,f,k,l in ed:
    for x,y in ((f,k),(k,f)):
        if x in R and y not in R and not l[2]&1: print(i,V[l[0]],V[l[1]],'sp',l[3],l[4],'from',x,C[x][:2],'to',y,C[y][:2],'tag',C[y][6])
print('teleports',[(i,V[l[0]],l[4],sec(l[5]),sec(l[5]) in R,[s for s in range(len(C)) if C[s][6]==l[4]]) for i,l in enumerate(L) if l[3] in (39,97)])
print('other specials',[(i,l[3],l[4],V[l[0]],sec(l[5]),sec(l[5]) in R) for i,l in enumerate(L) if l[3] not in (0,1,48,39,97)])
