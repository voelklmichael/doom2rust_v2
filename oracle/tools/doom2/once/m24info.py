import sys,math; import os; sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); import wadmap
from collections import Counter
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))['MAP24']
V=list(wadmap.rec(m['VERTEXES'],'<hh')); L=list(wadmap.rec(m['LINEDEFS'],'<HHHHHHH')); S=list(wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH')); C=list(wadmap.rec(m['SECTORS'],'<hh8s8shhh'))
sec=lambda s: S[s][5] if s!=65535 else -1
T=list(wadmap.rec(m['THINGS'],'<hhhhh'))
print('SPECIALS'); 
for i,l in enumerate(L):
    if l[3] and l[3]!=48: print(i,V[l[0]],V[l[1]],'sp',l[3],'t',l[4],'s',sec(l[5]),sec(l[6]))
print('TAGGED'); 
for s,c in enumerate(C):
    if c[6] or c[5]:
        p=[V[v] for l in L if s in (sec(l[5]),sec(l[6])) for v in l[:2]]; print(s,'f',c[0],'c',c[1],'sp',c[5],'tag',c[6],'x',min(q[0] for q in p),max(q[0] for q in p),'y',min(q[1] for q in p),max(q[1] for q in p))
print('THINGS', Counter(t[3] for t in T if t[4]&2 and not t[4]&16))
print('counted', [t[:2] for t in T if t[3] in (2014,2015,2013,2022,2023,2024,2025,2026,2045,83) and t[4]&2 and not t[4]&16])
print('keys/tele', [t[:4] for t in T if t[3] in (5,6,13,38,39,40,14,1)])
