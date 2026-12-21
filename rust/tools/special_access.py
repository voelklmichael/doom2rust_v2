#!/usr/bin/env python3
"""Rewrite raw `*mut vldoor_t/floormove_t/...` special pointers to SpecialRef handles + g.p_tick.door()/door_mut() accessors.
usage (rust/doom/src): special_access.py FILE.rs [...]"""
import re,sys,os
sys.path.insert(0,os.path.dirname(__file__))
from mobj_access import match_fwd,FN
ACC={'vldoor_t':'door','floormove_t':'floor','ceiling_t':'ceiling','plat_t':'plat','fireflicker_t':'flicker','lightflash_t':'flash','strobe_t':'strobe','glow_t':'glow'}
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
CV='::core::ffi::c_void'
def mark_mut(t):
    out='';pos=0
    for acc in ACC.values():
        pat='g.p_tick.%s('%acc
        out='';pos=0
        while True:
            i=t.find(pat,pos)
            if i<0: out+=t[pos:]; break
            p=i+len(pat)-1
            e=match_fwd(t,p)
            out+=t[pos:i]+('g.p_tick.%s_mut('%acc if ASSIGN.match(t,e+1) else pat)
            pos=p+1
        t=out
    return t
def do_fn(body):
    names={}
    for ty,acc in ACC.items():
        for m in re.finditer(r'(?:mut )?(\w+): \*mut %s\b'%ty,body.split('{',1)[0]): names[m.group(1)]=acc
        for m in re.finditer(r'let mut (\w+): \*mut %s = ::core::ptr::null_mut::<%s>\(\);'%(ty,ty),body): names[m.group(1)]=acc
        head,_,rest=body.partition('{')
        head=re.sub(r'(?:mut )?(\w+): \*mut %s\b'%ty,r'\1: SpecialRef',head)
        body=head+_+rest
        body=re.sub(r'let mut (\w+): \*mut %s = ::core::ptr::null_mut::<%s>\(\);'%(ty,ty),r'let mut \1: SpecialRef = SpecialRef::NONE;',body)
        # special_ptr casts
        while True:
            m=re.search(r'\(\*\(g\.p_tick\.special_ptr\(',body)
            if not m: break
            p=m.end()-1; e=match_fwd(body,p); expr=body[p+1:e]
            rest=body[e+1:]
            mm=re.match(r' as \*mut (\w+)\)\)',rest)
            if not mm: break
            body=body[:m.start()]+'g.p_tick.%s(%s)'%(ACC[mm.group(1)],expr)+rest[mm.end():]
        pat=re.compile(r'\(g\.p_tick\.special_ptr\(')
        while True:
            m=re.search(r'\(g\.p_tick\.special_ptr\(',body)
            if not m: break
            p=m.end()-1; e=match_fwd(body,p); expr=body[p+1:e]
            rest=body[e+1:]
            mm=re.match(r' as \*mut (\w+)\)(?: as \*const %s)?'%CV,rest)
            if not mm: break
            body=body[:m.start()]+expr+rest[mm.end():]
    body=re.sub(r'g\.p_tick\.special_ptr\(([^()]*(?:\[[^\]]*\])?[^()]*)\) as \*mut (\w+)',r'\1',body)
    for n,acc in names.items():
        body=body.replace('g.p_tick.special_ref(%s as *const %s)'%(n,CV),n)
        body=body.replace('%s as *const %s'%(n,CV),n)
        body=re.sub(r'\(\*%s\)'%n,'g.p_tick.%s(%s)'%(acc,n),body)
        body=re.sub(r'\b%s\.is_null\(\)'%n,'%s.is_none()'%n,body)
    return mark_mut(body)
if __name__=='__main__':
    for f in sys.argv[1:]:
        t=open(f).read()
        idx=[m.start() for m in FN.finditer(t)]+[len(t)]
        out=t[:idx[0]]
        for a,b in zip(idx,idx[1:]): out+=do_fn(t[a:b])
        open(f,'w').write(out)
