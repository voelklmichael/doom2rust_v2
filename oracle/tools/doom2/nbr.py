# nbr.py DUMP SECTOR ..: neighbours of these sectors; DUMP is the output of box.py for the whole level
import re,sys
D=open(sys.argv.pop(1)).read().split('\n')
nb={};tagl={}
for l in D:
    m=re.match(r'^(\d+) \((-?\d+), (-?\d+)\) \((-?\d+), (-?\d+)\) fl (\d+) sp (\d+) (\d+) s (\d+) (-?\d+) \((-?\d+), (-?\d+)\)(?: \((-?\d+), (-?\d+)\))?',l)
    if not m: continue
    g=[int(x) if x else None for x in m.groups()]
    n,x1,y1,x2,y2,fl,sp,tg,a,b=g[:10]
    if b>=0:
        nb.setdefault(a,[]).append((b,g[12],n,(x1,y1),(x2,y2),fl,sp,tg)); nb.setdefault(b,[]).append((a,g[10],n,(x1,y1),(x2,y2),fl,sp,tg))
for s in map(int,sys.argv[1:]):
    print('SEC',s); 
    for t in sorted(nb.get(s,[])): print('  ->',t[0],'floor',t[1],'line',t[2],t[3],t[4],'fl',t[5],'sp',t[6],'tag',t[7])
