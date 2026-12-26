#!/usr/bin/env python3
"""nb.py MAPNN sector...: two-sided lines of the sectors, with neighbour heights"""
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv[1]]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH'); SE=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
for q in map(int,sys.argv[2:]):
    print('sector',q,SE[q][:2],'tag',SE[q][6])
    for i,l in enumerate(L):
        if l[6]==65535: continue
        a,b=S[l[5]][5],S[l[6]][5]
        if q in (a,b) and a!=b:
            o=a if b==q else b; print('  ',i,V[l[0]],V[l[1]],'fl',l[2],'sp',l[3],'->',o,SE[o][:2])
