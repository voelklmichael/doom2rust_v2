#!/usr/bin/env python3
"""Move named top-level `static mut`s of MODULE into the existing `<Module>State` struct (field FIELD of GameState).
usage (rust/doom/src): statics_to_state.py MODULE STATE_STRUCT FIELD NAME [NAME ...]"""
import re,sys,glob
mod,st,fld,*names=sys.argv[1:]
s=open(mod+'.rs').read()
fields=[];inits=[]
for n in names:
    m=re.search(r'^(?:#\[no_mangle\]\n)?pub static mut %s: ([^=]+?) = '%n,s,re.M) or re.search(r'^(?:#\[no_mangle\]\n)?static mut %s: ([^=]+?) = '%n,s,re.M)
    ty=m.group(1);i=m.end();d=0;j=i
    while True:
        c=s[j]
        if c in '([{': d+=1
        elif c in ')]}': d-=1
        elif c==';' and d==0: break
        j+=1
    init=s[i:j].strip()
    if init.startswith('unsafe {') : pass
    fields.append('    pub %s: %s,\n'%(n,ty)); inits.append('            %s: %s,\n'%(n,init))
    s=s[:m.start()]+s[j+1:].lstrip('\n')
# struct + init
a=s.index('pub struct %s {'%st); b=s.index('}\n',a)
s=s[:b]+''.join(fields)+s[b:]
a=s.index('impl %s {'%st); k=s.index('        Self {\n',a)+len('        Self {\n')
s=s[:k]+''.join(inits)+s[k:]
open(mod+'.rs','w').write(s)
for f in glob.glob('*.rs'):
    t=open(f).read();o=t
    def fixuse(m):
        items=[x.strip() for x in m.group(2).split(',') if x.strip()]
        items=[x for x in items if x not in names]
        if not items: return ''
        return 'use %s{%s};'%(m.group(1),', '.join(items))
    t=re.sub(r'use (crate::src::%s::)\{([^}]*)\};'%mod,fixuse,t)
    t=re.sub(r'use crate::src::%s::(%s);\n'%(mod,'|'.join(names)),'',t)
    for n in names:
        t=re.sub(r'(?<![\w.:])%s\b(?!\s*:\s*[A-Za-z&\[])'%n,'g.%s.%s'%(fld,n),t)
    if f==mod+'.rs':
        for n in names:
            t=t.replace('pub g.%s.%s:'%(fld,n),'pub %s:'%n).replace('    g.%s.%s: '%(fld,n),'    %s: '%n).replace('            g.%s.%s: '%(fld,n),'            %s: '%n)
    if t!=o: open(f,'w').write(t)
