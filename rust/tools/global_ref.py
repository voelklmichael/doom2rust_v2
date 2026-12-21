#!/usr/bin/env python3
"""Global/struct-field pointer -> handle conversion.
usage (rust/doom/src): global_ref.py REF TY BASE EXPR [EXPR..]   (rewrites all *.rs)
  `(*EXPR)` -> `EXPR.get(&g.BASE)` (get_mut for assignments), `EXPR.is_null()` -> `EXPR.is_none()`,
  `EXPR = V;` -> `EXPR = REF::of(&g.BASE, V);` (collapsing `X.ptr(&g.BASE)`), struct-literal null inits are left to the caller."""
import re,glob,sys,os
sys.path.insert(0,os.path.dirname(__file__))
REF,TY,BASE=sys.argv[1:4]; EXPRS=sys.argv[4:]
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
for f in glob.glob('*.rs'):
    t=open(f).read();o=t
    for E in EXPRS:
        # derefs
        pos=0;out=''
        pat='(*%s)'%E
        while True:
            i=t.find(pat,pos)
            if i<0: out+=t[pos:];break
            e=i+len(pat)
            m=ASSIGN.match(t,e)
            out+=t[pos:i]+'%s.%s(&%sg.%s)'%(E,'get_mut' if m else 'get','mut ' if m else '',BASE)
            pos=e
        t=out
        t=t.replace('%s.is_null()'%E,'%s.is_none()'%E)
        # assignments (statement level)
        def asg(m):
            rhs=m.group(2)
            mm=re.fullmatch(r'(.*)\.ptr\(&g\.%s\)(?: as \*mut \w+)?'%BASE,rhs,re.S)
            return '%s%s = %s;'%(m.group(1),E,mm.group(1) if mm else '%s::of(&g.%s, %s)'%(REF,BASE,rhs))
        t=re.sub(r'(^\s*)%s = ([^;]*?);'%re.escape(E),asg,t,flags=re.M)
    if t!=o: open(f,'w').write(t)
