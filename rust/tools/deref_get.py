#!/usr/bin/env python3
"""`(*X.ptr(&S))` -> `X.get(&S)` (handles with get()), `(*X.ptr(&g.p_tick))` -> `g.p_tick.mobj(X)`. Run from rust/doom/src."""
import re, sys
def conv(s):
    out=[]; i=0
    while True:
        j=s.find('(*',i)
        if j<0: out.append(s[i:]); break
        d=0;k=j
        while k<len(s):
            if s[k]=='(': d+=1
            elif s[k]==')':
                d-=1
                if d==0: break
            k+=1
        inner=s[j+2:k]
        m=re.match(r'^(.*)\.ptr\((&[^()]*(?:\([^()]*\))?[^()]*)\)$',inner,re.S)
        if m and not inner.startswith('*'):
            recv=conv(m.group(1)); arg=m.group(2)
            if arg=='&g.p_tick': rep='g.p_tick.mobj(%s)'%recv
            else: rep='%s.get(%s)'%(recv,arg)
            out.append(s[i:j]); out.append(rep); i=k+1
        else:
            out.append(s[i:j+2]); i=j+2
    return ''.join(out)
for f in sys.argv[1:]:
    s=open(f).read(); open(f,'w').write(conv(s))
