"""late.py MAPNN POS START END T0: pickups first reached after second T0 of the level, and the closest the player came before"""
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
mp,f,S,E,T0=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]),int(sys.argv[5])
pos=[(int(w[0]),int(w[1]),int(w[2])) for w in map(str.split,open(f)) if S<=int(w[0])<E]
if abs(pos[0][1])>1<<16: pos=[(t,x>>16,y>>16) for t,x,y in pos]
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[mp]
I={5,6,8,13,17,38,39,40,82,83,2001,2002,2003,2004,2005,2006,2007,2008,2010,2011,2012,2013,2014,2015,2018,2019,2022,2023,2024,2025,2026,2045,2046,2047,2048,2049}
R=[]
for t in wadmap.rec(m['THINGS'],'<5h'):
    if t[3] in I and t[4]&2 and not t[4]&16:
        f=next((k for k,(q,x,y) in enumerate(pos) if abs(x-t[0])<34 and abs(y-t[1])<34),None)
        if f is None or (pos[f][0]-S)/35>T0:
            d=sorted((((x-t[0])**2+(y-t[1])**2)**.5,(q-S)//35) for q,x,y in pos if (q-S)/35<T0)[0]; R.append((f and (pos[f][0]-S)//35 or 999,t[3],t[0],t[1],round(d[0]),d[1]))
for r in sorted(R): print('at %d s: type %d at %d,%d; before: %d units away at %d s'%r)
