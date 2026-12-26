import re,sys
L=[];S={}
for l in open(sys.argv[1]):
    m=re.match(r"(\d+) \((-?\d+), (-?\d+)\) \((-?\d+), (-?\d+)\) fl (\d+) sp (\d+) (\d+) s (\d+) (-?\d+) \((-?\d+), (-?\d+)\) (?:\((-?\d+), (-?\d+)\))?",l)
    if m:
        g=[int(x) if x else 0 for x in m.groups()]; L.append(g); S[g[8]]=(g[10],g[11])
        if g[9]>=0: S[g[9]]=(g[12],g[13])
def path(goal):      # backwards: who can step (<=24 up, any drop) into the goal
    prev={goal:None}; q=[goal]
    while q:
        b=q.pop(0)
        for g in L:
            if g[9]<0 or g[5]&1: continue
            for a,c in((g[8],g[9]),(g[9],g[8])):
                if c==b and a not in prev and S[b][0]-S[a][0]<=24 and min(S[a][1],S[b][1])-max(S[a][0],S[b][0])>=56: prev[a]=(b,g[0]); q.append(a)
    return prev
for goal in map(int,sys.argv[2:]):
    p=path(goal); print('into',goal,'from',{k:v for k,v in p.items()})
