#!/usr/bin/env python3
"""Rewrite raw `*mut TY` pointers (params/locals) into REF handles with `x.get(&g.p_setup)`/`get_mut` accessors.
usage (rust/doom/src): geom_access.py TY REF ARRAY DEREF_FIELD_REGEX FILE.rs [...]
  e.g. geom_access.py vertex_t VertexRef vertexes 'v1|v2' r_bsp.rs"""
import re,sys,os
sys.path.insert(0,os.path.dirname(__file__))
from mobj_access import match_fwd,match_back,FN
TY,REF,ARR,FLDS=sys.argv[1:5]; FILES=sys.argv[5:]
BASE=TY[:-2]
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
def fix_deref(t):
    while True:
        i=t.find('.ptr(&g.p_setup))')
        if i<0: break
        close=i+len('.ptr(&g.p_setup)')
        o=match_back(t,close)
        if t[o:o+2]!='(*' or not re.search(r'(?:\.|\b)(?:%s)$'%FLDS,t[o+2:i]):
            t=t[:i]+'.ptr(&g.p_setup)\x00)'+t[i+len('.ptr(&g.p_setup))'):]; continue
        t=t[:o]+'(%s).get(&g.p_setup)'%t[o+2:i]+t[close+1:]
    return t.replace('\x00','')
def mark_mut(t):
    out='';pos=0
    for m in re.finditer(re.escape('.get(&g.p_setup)'),t):
        if m.start()<pos: continue
        e=m.end()
        if ASSIGN.match(t,e):
            out+=t[pos:m.start()]+'.get_mut(&mut g.p_setup)'; pos=e
    return out+t[pos:]
def wrap_assign(t,n):
    out='';pos=0
    for m in re.finditer(r'^(\s*)%s = '%n,t,re.M):
        if m.start()<pos: continue
        i=m.end();d=0;j=i
        while True:
            c=t[j]
            if c in '([{': d+=1
            elif c in ')]}': d-=1
            elif c==';' and d==0: break
            j+=1
        rhs=t[i:j]
        mm=re.fullmatch(r'\s*\(g\.p_setup\.%s\.as_ptr\(\) as \*mut %s\)\.offset\((\w+) as isize\)(?: as \*mut %s)?\s*'%(ARR,TY,TY),rhs)
        out+=t[pos:i]+('%s(%s as i64)'%(REF,mm.group(1)) if mm else '%s::of(&g.p_setup, '%REF+rhs+')')
        pos=j
    return out+t[pos:]
def simp(t):
    return re.sub(r'%s::of\(&g\.p_setup, (.*?)\.ptr\(&g\.p_setup\)(?: as \*mut %s_[ts])?\)'%(REF,BASE),r'\1',t)
def do_fn(body):
    names=set()
    head,sep,rest=body.partition('{')
    for m in re.finditer(r'(?:mut )?(\w+): \*mut %s_[ts]\b'%BASE,head): names.add(m.group(1))
    head=re.sub(r'(?:mut )?(\w+): \*mut %s_[ts]\b'%BASE,r'\1: %s'%REF,head)
    body=head+sep+rest
    for m in re.finditer(r'let mut (\w+): \*mut %s_[ts] = ::core::ptr::null_mut::<%s_[ts]>\(\);'%(BASE,BASE),body): names.add(m.group(1))
    body=re.sub(r'let mut (\w+): \*mut %s_[ts] = ::core::ptr::null_mut::<%s_[ts]>\(\);'%(BASE,BASE),r'let mut \1: %s = %s::NONE;'%(REF,REF),body)
    for n in names:
        body=re.sub(r'\(\*%s\)'%n,'%s.get(&g.p_setup)'%n,body)
        body=re.sub(r'\b%s\.is_null\(\)'%n,'%s.is_none()'%n,body)
        body=re.sub(r'%s::of\(&g\.p_setup, %s(?: as \*mut %s_[ts])?\)'%(REF,n,BASE),n,body)
        body=wrap_assign(body,n)
    body=simp(body)
    body=fix_deref(body)
    body=re.sub(r'((?:%s))\.ptr\(&g\.p_setup\)\.is_null\(\)'%FLDS,r'\1.is_none()',body)
    return mark_mut(body)
if __name__=='__main__':
    for f in FILES:
        t=open(f).read()
        idx=[m.start() for m in FN.finditer(t)]+[len(t)]
        out=t[:idx[0]]
        for a,b in zip(idx,idx[1:]): out+=do_fn(t[a:b])
        open(f,'w').write(out)
