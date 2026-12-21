#!/usr/bin/env python3
"""`(*EXPR.ptr(&g.BASE))` -> `EXPR.get(&g.BASE)` for table refs (info/state/player) in all *.rs of cwd.
usage: ref_get.py FIELD BASE [FIELD BASE ...]   e.g. ref_get.py info info state info player g_game"""
import re,glob,sys,os
sys.path.insert(0,os.path.dirname(__file__))
from mobj_access import match_back
pairs=list(zip(sys.argv[1::2],sys.argv[2::2]))
for f in glob.glob('*.rs'):
    t=open(f).read();o=t
    for fld,base in pairs:
        pat='.ptr(&g.%s))'%base
        pos=0
        while True:
            i=t.find(pat,pos)
            if i<0: break
            close=i+len('.ptr(&g.%s)'%base)
            o_=match_back(t,close)
            expr=t[o_+2:i]
            if t[o_:o_+2]=='(*' and re.search(r'(?:\.|\b)%s$'%fld,expr):
                t=t[:o_]+'%s.get(&g.%s)'%(expr,base)+t[close+1:]
                pos=o_
            else: pos=i+1
        t=re.sub(r'(\.%s)\.ptr\(&g\.%s\)\.is_null\(\)'%(fld,base),r'\1.is_none()',t)
    if t!=o: open(f,'w').write(t)
