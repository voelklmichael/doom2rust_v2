#!/usr/bin/env python3
"""`(*(BASE as *mut T).offset(E as isize))` / `(BASE as *mut T).offset(E as isize)` -> `ARR[(E) as usize]` for
BASE = `&raw mut g.X.arr` or `g.X.arr.as_ptr()`. Run from rust/doom/src: arr_index.py FILES"""
import re,sys
HEAD=re.compile(r'\((?:&raw mut (g\.[\w\.]+)|(g\.[\w\.]+)\.as_ptr\(\)) as \*mut \w+\)\s*\.offset\(')
def close(s,i):
    d=0
    while True:
        if s[i] in '([{': d+=1
        elif s[i] in ')]}':
            d-=1
            if d==0: return i
        i+=1
def conv(s):
    pos=0;out=''
    while True:
        m=HEAD.search(s,pos)
        if not m: return out+s[pos:]
        op=m.end()-1; cl=close(s,op)
        arg=s[op+1:cl].strip()
        mm=re.fullmatch(r'(.*) as isize',arg,re.S)
        if not mm: out+=s[pos:m.end()]; pos=m.end(); continue
        base=m.group(1) or m.group(2)
        rep='%s[(%s) as usize]'%(base,conv(mm.group(1)))
        end=cl+1
        tail=re.match(r'\s*as \*mut \w+',s[end:])
        # the pointer result (not deref'd) can't be indexed; only handle when wrapped by `(*...)`
        start=m.start()
        pre=s[:start].rstrip()
        if pre.endswith('(*') or s[start-2:start]=='(*':
            # find enclosing '(*' ... ')' : the char after cl must be ')'
            if s[end]==')' and s[start-2:start]=='(*':
                out+=s[pos:start-2]+rep; pos=end+1; continue
        out+=s[pos:m.end()]; pos=m.end()
for f in sys.argv[1:]:
    t=open(f).read(); n=conv(t)
    if n!=t: open(f,'w').write(n)
