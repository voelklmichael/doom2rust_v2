"""miles.py EV START END [EV START END ..]: seconds into the level at which each number of kills is reached, and the way after the last kill"""
import sys
a=sys.argv[1:]; R=[]
for f,s,e in zip(a[::3],a[1::3],a[2::3]):
    s,e=int(s),int(e); K={}; P=[]
    for w in map(str.split,open(f)):
        t=int(w[0])
        if not s<=t<e: continue
        if w[1]=='kill': K[int(w[2])]=(t-s)//35
        if w[1]=='pos': P.append(((t-s)//35,int(w[2]),int(w[3])))
    R.append((K,P,(e-s)//35))
print('kills '+' '.join(f'{k:4d}' for k in range(56,90,3)))
for K,P,e in R: print('      '+' '.join(f'{K.get(k,0):4d}' for k in range(56,90,3)),'end',e)
for K,P,e in R: l=max(K.values()); print('after the last kill',l,':',' '.join(f'{t}({x},{y})' for t,x,y in P if t>=l and (t-l)%3==0))
