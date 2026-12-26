import re,sys
exec(open(__file__.replace('chain.py','secinfo.py')).read().split("txt=open")[0].replace("dump=sys.argv[1]","dump='%s'"%sys.argv[1]))
hs={}; 
for r in L:
    h=re.findall(r'\((-?\d+), (-?\d+)\)',r[10])
    if h: hs[r[8]]=tuple(map(int,h[0]))
    if len(h)>1 and r[9]>=0: hs[r[9]]=tuple(map(int,h[1]))
# breadth first walk from a sector, steps up <=24, drops allowed only <= maxdrop
start=int(sys.argv[2]); md=int(sys.argv[3]) if len(sys.argv)>3 else 24
q=[start]; par={start:None}
while q:
    s=q.pop(0)
    for r in L:
        if r[9]<0 or r[5]&1 or s not in(r[8],r[9]): continue
        o=r[9] if s==r[8] else r[8]
        if o in par or o not in hs: continue
        d=hs[o][0]-hs[s][0]; gap=min(hs[o][1],hs[s][1])-max(hs[o][0],hs[s][0])
        if d<=24 and d>=-md and gap>=56: par[o]=(s,r[0],((r[1]+r[3])//2,(r[2]+r[4])//2)); q.append(o)
for o,p in par.items(): print(o,hs[o],'from',p)
