#!/usr/bin/env python3
"""Rewrite raw `*mut player_t` use to PlayerRef accessors (`p.get(&g.g_game)` / `get_mut`), psp pointers to `usize` indices.
usage (rust/doom/src): player_access.py FILE.rs [...]"""
import re,sys,os
sys.path.insert(0,os.path.dirname(__file__))
from mobj_access import match_fwd,match_back,walk_back_expr,FN
ASSIGN=re.compile(r'(?:\.\w+|\[[^\]]*\])*\s*(?:=(?!=)|[-+*/|&^%]=|<<=|>>=)')
def fix_deref(t):
    while True:
        i=t.find('.ptr(&g.g_game))')
        if i<0: break
        close=i+len('.ptr(&g.g_game)')
        o=match_back(t,close)
        if t[o:o+2]!='(*':
            t=t[:i]+'.ptr(&g.g_game)\x00)'+t[i+len('.ptr(&g.g_game))'):]; continue
        t=t[:o]+'(%s).get(&g.g_game)'%t[o+2:i]+t[close+1:]
    return t.replace('\x00','')
def mark_mut(t,pat,fn,fnm,extra=''):
    # pat: text before the argument paren e.g. 'X.get(&g.g_game)' handled via regex on '.get(&g.g_game)'
    out='';pos=0
    for m in re.finditer(re.escape('.get(&g.g_game)'),t):
        if m.start()<pos: continue
        e=m.end()
        a=ASSIGN.match(t,e)
        if a:
            out+=t[pos:m.start()]+'.get_mut(&mut g.g_game)'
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
        out+=t[pos:i]+'PlayerRef::of(&g.g_game, '+t[i:j]+')'
        pos=j
    return out+t[pos:]
def simp(t):
    pat=re.compile(r'PlayerRef::of\(&g\.g_game, (.*?)\.ptr\(&g\.g_game\)(?: as \*mut player_[ts])?\)')
    return pat.sub(r'\1',t)
def do_fn(body):
    names=set()
    # params
    def hp(m):
        return m.group(0)
    body=re.sub(r'(?:mut )?(\w+): \*mut player_[ts]',lambda m:(names.add(m.group(1)) or '%s: PlayerRef'%m.group(1)),body.split('{',1)[0])+'{'+body.split('{',1)[1] if '*mut player_' in body.split('{',1)[0] else body
    for m in re.finditer(r'let mut (\w+): \*mut player_[ts] = ::core::ptr::null_mut::<player_[ts]>\(\);',body): names.add(m.group(1))
    body=re.sub(r'let mut (\w+): \*mut player_[ts] = ::core::ptr::null_mut::<player_[ts]>\(\);',r'let mut \1: PlayerRef = PlayerRef::NONE;',body)
    psp='psp' in re.findall(r'(\w+): \*mut pspdef_t',body.split('{',1)[0])
    if psp: names.add('player') if '*mut player_' not in body.split('{',1)[0] else None
    if psp:
        body=re.sub(r'(?:mut )?psp: \*mut pspdef_t','psp: usize',body,count=1)
    for n in names:
        body=re.sub(r'\(\*%s\)'%n,'%s.get(&g.g_game)'%n,body)
        body=re.sub(r'\b%s\.is_null\(\)'%n,'%s.is_none()'%n,body)
        body=re.sub(r'PlayerRef::of\(&g\.g_game, %s(?: as \*mut player_[ts])?\)'%n,n,body)
        body=wrap_assign_p(body,n)
        body=re.sub(r'\b%s == \(&raw mut g\.g_game\.players as \*mut player_t\)\.offset\(g\.g_game\.consoleplayer as isize\) as \*mut player_t'%n,'%s == PlayerRef::from_index(g.g_game.consoleplayer as i64)'%n,body)
    if psp and 'player' in names:
        body=body.replace('(*psp)','player.get(&g.g_game).psprites[psp]')
    body=simp(body)
    body=fix_deref(body)
    # X.ptr(&g.g_game).is_null() leftovers
    pat='.ptr(&g.g_game).is_null()'
    while pat in body:
        i=body.find(pat); body=body[:i]+'.is_none()'+body[i+len(pat):]
    body=mark_mut(body,None,None,None)
    return body
if __name__=='__main__':
    for f in sys.argv[1:]:
        t=open(f).read()
        idx=[m.start() for m in FN.finditer(t)]+[len(t)]
        out=t[:idx[0]]
        for a,b in zip(idx,idx[1:]): out+=do_fn(t[a:b])
        open(f,'w').write(out)
