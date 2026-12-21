#!/usr/bin/env python3
"""Generic: `(*(&raw mut BASE as *mut TY).offset(X as isize))` -> `BASE[(X) as usize]` for every BASE/TY found.
Only where BASE is a simple field path (letters, digits, _, .). usage: ptr_index_all.py FILE..."""
import re,sys
def mp(t,i):
    d=0
    for j in range(i,len(t)):
        if t[j]=='(': d+=1
        elif t[j]==')':
            d-=1
            if d==0: return j
pat=re.compile(r'\(\*\(&raw mut ([\w.]+) as \*mut [^)]*\)\s*\.offset\(')
for f in sys.argv[1:]:
    t=open(f).read(); n=0; pos=0
    while True:
        m=pat.search(t,pos)
        if not m: break
        op=m.end()-1; cl=mp(t,op)
        inner=t[op+1:cl].strip().rstrip(',').strip()
        if not inner.endswith(' as isize') or t[cl+1]!=')':
            pos=m.end(); continue
        inner=inner[:-9]
        t=t[:m.start()]+f'{m.group(1)}[({inner}) as usize]'+t[cl+2:]
        n+=1
    open(f,'w').write(t); print(f,n)
