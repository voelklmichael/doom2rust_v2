#!/usr/bin/env python3
"""Rewrite raw `*mut mobj_t` use in playsim files to arena accessors.
 `let mut a = a.ptr(&g.p_tick);` prologues are dropped (a stays a MobjRef); `(*a).f` -> `g.p_tick.mobj(a).f` (mobj_mut for writes);
 `(*EXPR.ptr(&g.p_tick))` / `(*g.p_tick.mobj_ptr(EXPR))` -> `g.p_tick.mobj(EXPR)`; `*mut mobj_t` locals become MobjRef.
usage (rust/doom/src): mobj_access.py FILE.rs [FILE ...]"""
import re,sys
def match_fwd(t,i):
    d=0;j=i
    while j<len(t):
        c=t[j]
        if c=='"':
            j+=1
            while t[j]!='"':
                if t[j]=='\\': j+=1
                j+=1
        elif c=="'" and t[j+2:j+3]=="'": j+=2
        elif c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return j
        j+=1
    raise ValueError
def match_back(t,i):  # t[i]==')' -> index of matching '('
    d=0;j=i
    while j>=0:
        c=t[j]
        if c in ')]}': d+=1
        elif c in '([{':
            d-=1
            if d==0: return j
        j-=1
    raise ValueError
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
def fix_deref_ptr(t):
    # (*EXPR.ptr(&g.p_tick)) -> g.p_tick.mobj(EXPR)
    while True:
        i=t.find('.ptr(&g.p_tick))')
        if i<0: break
        close=i+len('.ptr(&g.p_tick)')  # index of ')'
        o=match_back(t,close)
        if not t[o:o+2]=='(*':
            # not a deref: mark to avoid infinite loop
            t=t[:i]+'.ptr(&g.p_tick)\x00)'+t[i+len('.ptr(&g.p_tick))'):]; continue
        expr=t[o+2:i]
        t=t[:o]+'g.p_tick.mobj('+expr+')'+t[close+1:]
    t=t.replace('\x00','')
    while True:
        i=t.find('(*g.p_tick.mobj_ptr(')
        if i<0: break
        p=i+len('(*g.p_tick.mobj_ptr')
        e=match_fwd(t,p)
        expr=t[p+1:e]
        assert t[e+1]==')'
        t=t[:i]+'g.p_tick.mobj('+expr+')'+t[e+2:]
    return t
def mark_mut(t):
    out=[];pos=0
    while True:
        i=t.find('g.p_tick.mobj(',pos)
        if i<0: out.append(t[pos:]);break
        p=i+len('g.p_tick.mobj')
        e=match_fwd(t,p)
        m=ASSIGN.match(t,e+1)
        out.append(t[pos:i])
        out.append('g.p_tick.mobj_mut(' if m else 'g.p_tick.mobj(')
        out.append(t[p+1:p+1])  # nothing
        # recurse on the argument text lazily: keep scanning inside
        pos=p+1
    return ''.join(out)
def simplify_of(t):
    pos=len(t)
    while True:
        i=t.rfind('MobjRef::of(',0,pos)
        if i<0: return t
        pos=i
        p=i+len('MobjRef::of')
        e=match_fwd(t,p)
        inner=t[p+1:e]
        m=re.match(r'^(.*)\.ptr\(&g\.p_tick\)(?: as \*mut mobj_[st])?$',inner,re.S)
        if m: t=t[:i]+m.group(1)+t[e+1:]; continue
        if inner.startswith('g.p_tick.mobj_ptr('):
            q=len('g.p_tick.mobj_ptr')
            e2=match_fwd(inner,q)
            if re.match(r'^(?: as \*mut mobj_[st])?$',inner[e2+1:]):
                t=t[:i]+inner[q+1:e2]+t[e+1:]; continue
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
        out+=t[pos:i]+'MobjRef::of('+t[i:j]+')'
        pos=j
    return out+t[pos:]
def walk_back_expr(t,end):
    j=end
    while j>0:
        c=t[j-1]
        if c in ')]':
            j=match_back(t,j-1)
        elif c.isalnum() or c in '_.:*&':
            j-=1
        else: break
    return j
def fix_is_null(t):
    pat='.ptr(&g.p_tick).is_null()'
    while True:
        i=t.find(pat)
        if i<0: return t
        j=walk_back_expr(t,i)
        t=t[:j]+'!g.p_tick.alive('+t[j:i]+')'+t[i+len(pat):]
GLOBAL_FIELDS=['g.p_map.slidemo']
FN=re.compile(r'^(?:#\[no_mangle\]\n)?(?:pub )?(?:unsafe )?(?:extern "C" )?fn ',re.M)
def do_fn(body):
    names=set()
    for m in re.finditer(r'^\s*let (?:mut )?(\w+) = \1\.ptr\(&g\.p_tick\);\n',body,re.M):
        names.add(m.group(1))
    body=re.sub(r'^\s*let (?:mut )?(\w+) = \1\.ptr\(&g\.p_tick\);\n','',body,flags=re.M)
    for m in re.finditer(r'let mut (\w+): \*mut mobj_t = ::core::ptr::null_mut::<mobj_t>\(\);',body):
        names.add(m.group(1))
    body=re.sub(r'let mut (\w+): \*mut mobj_t = ::core::ptr::null_mut::<mobj_t>\(\);',r'let mut \1: MobjRef = MobjRef::NONE;',body)
    for n in names:
        body=re.sub(r'\(\*%s\)'%n,'g.p_tick.mobj(%s)'%n,body)
        body=re.sub(r'\b%s\.is_null\(\)'%n,'%s.is_none()'%n,body)
        body=re.sub(r'MobjRef::of\(%s(?: as \*mut mobj_[st])?\)'%n,n,body)
        body=re.sub(r'SoundOrigin::mobj\(%s\)'%n,'SoundOrigin::Mobj(%s)'%n,body)
        # assignment of a pointer value
        body=wrap_assign(body,n)
    for gf in GLOBAL_FIELDS: body=body.replace('(*%s)'%gf,'g.p_tick.mobj(%s)'%gf)
    body=fix_deref_ptr(body)
    body=simplify_of(body)
    body=re.sub(r'MobjRef::of\((?:g\.p_tick\.mobj_ptr\(([^()]*(?:\([^()]*\))*[^()]*)\))\)',r'\1',body)
    body=fix_is_null(body)
    body=re.sub(r'g\.p_tick\.mobj_ptr\(([^()]*(?:\([^()]*\))*[^()]*)\)\.is_null\(\)',r'!g.p_tick.alive(\1)',body)
    body=mark_mut(body)
    return body
if __name__=='__main__':
    for f in sys.argv[1:]:
        t=open(f).read()
        idx=[m.start() for m in FN.finditer(t)]+[len(t)]
        out=t[:idx[0]]
        for a,b in zip(idx,idx[1:]):
            out+=do_fn(t[a:b])
        open(f,'w').write(out)
