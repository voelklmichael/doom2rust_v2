# untouched.py MAPNN EV START FROM: pickups never stood on before START+FROM, and when they were
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
mp,ev,S,F=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4])
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[mp]
I={5,6,8,13,17,38,39,40,82,83,2001,2002,2003,2004,2005,2006,2007,2008,2010,2011,2012,2013,2014,2015,2018,2019,2022,2023,2024,2025,2026,2045,2046,2047,2048,2049}
pos=[(int(w[0])-S,int(w[1]),int(w[2])) for w in map(str.split,open(ev)) if int(w[0])>S]
for t in wadmap.rec(m['THINGS'],'<5h'):
    if t[3] in I and t[4]&2 and not t[4]&16:
        f=next((b[0] for a,b in zip(pos,pos[1:]) if b[0]-a[0]<2 and any(abs(a[1]+(b[1]-a[1])*k/8-t[0])<38 and abs(a[2]+(b[2]-a[2])*k/8-t[1])<38 for k in range(9))),None)
        if f is None or f>F: print(t[3],t[0],t[1],'first',f)
