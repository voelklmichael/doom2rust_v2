#!/usr/bin/env python3
"""Rewrite raw `*mut sector_t` use to SectorRef accessors (`p.get(&g.p_setup)` / `get_mut`), psp pointers to `usize` indices.
usage (rust/doom/src): sector_access.py FILE.rs [...]"""
import re,sys,os
sys.path.insert(0,os.path.dirname(__file__))
from mobj_access import match_fwd,match_back,walk_back_expr,FN
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
def fix_deref(t):
    while True:
        i=t.find('.ptr(&g.p_setup))')
        if i<0: break
        close=i+len('.ptr(&g.p_setup)')
        o=match_back(t,close)
        if t[o:o+2]!='(*' or not re.search(r'(?:\bsector|frontsector|backsector)$',t[o+2:i]):
            t=t[:i]+'.ptr(&g.p_setup)\x00)'+t[i+len('.ptr(&g.p_setup))'):]; continue
        t=t[:o]+'(%s).get(&g.p_setup)'%t[o+2:i]+t[close+1:]
    return t.replace('\x00','')
def mark_mut(t,pat,fn,fnm,extra=''):
    # pat: text before the argument paren e.g. 'X.get(&g.p_setup)' handled via regex on '.get(&g.p_setup)'
    out='';pos=0
    for m in re.finditer(re.escape('.get(&g.p_setup)'),t):
        if m.start()<pos: continue
        e=m.end()
        a=ASSIGN.match(t,e)
        if a:
            out+=t[pos:m.start()]+'.get_mut(&mut g.p_setup)'
            pos=e
    return out+t[pos:]
def wrap_assign_p(t,n):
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
        mm=re.fullmatch(r'\s*g\.p_setup\.sectors\.as_mut_ptr\(\)\.offset\((\w+) as isize\)(?: as \*mut sector_t)?\s*',rhs)
        out+=t[pos:i]+('SectorRef(%s as i64)'%mm.group(1) if mm else 'SectorRef::of(&g.p_setup, '+rhs+')')
        pos=j
    return out+t[pos:]
def simp(t):
    pat=re.compile(r'SectorRef::of\(&g\.p_setup, (.*?)\.ptr\(&g\.p_setup\)(?: as \*mut sector_[ts])?\)')
    return pat.sub(r'\1',t)
def do_fn(body):
    names=set()
    # params
    def hp(m):
        return m.group(0)
    body=re.sub(r'(?:mut )?(\w+): \*mut sector_[ts]',lambda m:(names.add(m.group(1)) or '%s: SectorRef'%m.group(1)),body.split('{',1)[0])+'{'+body.split('{',1)[1] if '*mut sector_' in body.split('{',1)[0] else body
    for m in re.finditer(r'let mut (\w+): \*mut sector_[ts] = ::core::ptr::null_mut::<sector_[ts]>\(\);',body): names.add(m.group(1))
    body=re.sub(r'let mut (\w+): \*mut sector_[ts] = ::core::ptr::null_mut::<sector_[ts]>\(\);',r'let mut \1: SectorRef = SectorRef::NONE;',body)
    for n in names:
        body=re.sub(r'\(\*%s\)'%n,'%s.get(&g.p_setup)'%n,body)
        body=re.sub(r'\b%s\.is_null\(\)'%n,'%s.is_none()'%n,body)
        body=re.sub(r'SectorRef::of\(&g\.p_setup, %s(?: as \*mut sector_[ts])?\)'%n,n,body)
        body=wrap_assign_p(body,n)
    body=simp(body)
    body=fix_deref(body)
    # X.ptr(&g.p_setup).is_null() leftovers
    body=re.sub(r'((?:\bsector|frontsector|backsector))\.ptr\(&g\.p_setup\)\.is_null\(\)',r'\1.is_none()',body)
    body=mark_mut(body,None,None,None)
    return body
if __name__=='__main__':
    for f in sys.argv[1:]:
        t=open(f).read()
        idx=[m.start() for m in FN.finditer(t)]+[len(t)]
        out=t[:idx[0]]
        for a,b in zip(idx,idx[1:]): out+=do_fn(t[a:b])
        open(f,'w').write(out)
