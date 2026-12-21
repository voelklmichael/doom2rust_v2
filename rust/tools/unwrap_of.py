#!/usr/bin/env python3
"""usage: unwrap_of.py FN [FN..] -- strip `MobjRef::of(FN(...))` wrappers (FN now returns MobjRef) in all *.rs of cwd"""
import re,glob,sys
def mf(t,i):
    d=0;j=i
    while True:
        c=t[j]
        if c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return j
        j+=1
for f in glob.glob('*.rs'):
    t=open(f).read();o=t
    for n in sys.argv[1:]:
        while True:
            m=re.search(r'MobjRef::of\(\s*%s\('%n,t)
            if not m: break
            p=m.end()-1;e=mf(t,p)
            assert t[e+1]==')',(f,t[m.start():m.start()+80])
            t=t[:m.start()]+t[m.start()+len('MobjRef::of('):e+1]+t[e+2:]
    if t!=o: open(f,'w').write(t)
