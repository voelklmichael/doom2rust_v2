#!/usr/bin/env python3
"""`XRef::of(&g.B, E.ptr(&g.B)[ as *mut T])` -> `E` ; `MobjRef::of(E.ptr(&g.p_tick)[ as *mut T])` -> `E`. Run from rust/doom/src: FILES"""
import re,sys
HEAD=re.compile(r'\b(?:Line|Sector|Side|Vertex|Subsector|Seg|Player|State|Info)Ref::of\((&g\.\w+), |\bMobjRef::of\(()')
def close(s,i):
    d=0
    while True:
        c=s[i]
        if c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return i
        i+=1
def conv(s):
    pos=0;out=''
    while True:
        m=HEAD.search(s,pos)
        if not m: return out+s[pos:]
        op=s.index('(',m.start()); cl=close(s,op)
        arg=s[m.end():cl]
        base=m.group(1) or '&g.p_tick'
        mm=re.fullmatch(r'(.*)\.ptr\(%s\)(?: as \*mut \w+)?\s*'%re.escape(base),arg,re.S)
        if mm:
            out+=s[pos:m.start()]+conv(mm.group(1)); pos=cl+1
        else:
            out+=s[pos:m.end()]; pos=m.end()
for f in sys.argv[1:]:
    t=open(f).read(); n=conv(t)
    if n!=t: open(f,'w').write(n)
