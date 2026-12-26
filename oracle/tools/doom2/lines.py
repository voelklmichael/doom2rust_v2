#!/usr/bin/env python3
"""lines.py MAPNN x y r: lines with a vertex within r of x,y, with specials, tags, sector heights"""
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
name=sys.argv[1]; x,y,r=map(int,sys.argv[2:5])
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[name]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH'); SE=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
def sec(i):
    if i==0xFFFF: return '-'
    s=S[i][5]; e=SE[s]; return f'{s}[{e[0]},{e[1]} sp{e[5]} t{e[6]}]'
for i,l in enumerate(L):
    a,b=V[l[0]],V[l[1]]
    if any(abs(p[0]-x)<=r and abs(p[1]-y)<=r for p in (a,b)) and (l[3] or l[5]!=0xFFFF):
        if l[6]!=0xFFFF or l[3]: print(i,a,b,'fl=%d sp=%d tag=%d'%(l[2],l[3],l[4]),sec(l[5]),sec(l[6]))
if len(sys.argv)>5:
    for i,l in enumerate(L):
        if l[4]==int(sys.argv[5]) and l[3]: print('tag line',i,V[l[0]],V[l[1]],'sp=%d'%l[3],sec(l[5]),sec(l[6]))
