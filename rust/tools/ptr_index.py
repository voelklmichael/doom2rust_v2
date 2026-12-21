#!/usr/bin/env python3
"""Rewrite `(*(&raw mut BASE as *mut TY).offset(X as isize))` -> `BASE[X as usize]` in a file.
usage: ptr_index.py FILE BASE TY"""
import re,sys
f,base,ty=sys.argv[1:4]
t=open(f).read()
head='(&raw mut '+base+' as *mut '+ty+')'
def mp(t,i):
    d=0
    for j in range(i,len(t)):
        if t[j]=='(': d+=1
        elif t[j]==')':
            d-=1
            if d==0: return j
n=0
while True:
    i=t.find('(*'+head)
    if i<0: break
    k=i+2+len(head)
    m=re.match(r'\s*\.offset\(',t[k:])
    if not m: break
    op=k+m.end()-1
    cl=mp(t,op)
    inner=t[op+1:cl].strip().rstrip(',').strip()
    if not inner.endswith(' as isize'): print('skip',inner[:50]); break
    inner=inner[:-len(' as isize')]
    if t[cl+1]!=')': print('no wrapper'); break
    t=t[:i]+f'{base}[({inner}) as usize]'+t[cl+2:]
    n+=1
open(f,'w').write(t); print(f,n)
