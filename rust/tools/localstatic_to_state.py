#!/usr/bin/env python3
"""Move function-local `static mut NAME: T = INIT;` into GameState sub-struct fields.
usage (rust/doom/src): localstatic_to_state.py FILE.rs MODFIELD StructName NAME [NAME...]
Each NAME's declaration line (single line) is removed from its fn; uses in that fn become g.MODFIELD.NAME;
field + initialiser are added to StructName / its `new()`. Fn must have a `g` binding."""
import re,sys
f,mod,st,*names=sys.argv[1:]
t=open(f).read()
for n in names:
    m=re.search(r'^[ \t]*static mut '+n+r': (.+?) = (.+?);\n',t,re.M)
    if not m: print('missing',n); continue
    ty,init=m.group(1),m.group(2)
    # enclosing fn end: next line starting with '}' at col 0
    end=t.index('\n}\n',m.end())+3
    body=t[m.end():end]
    body=re.sub(r'(?<![\w.])'+n+r'\b(?!\s*:)',f'g.{mod}.{n}',body)
    t=t[:m.start()]+body+t[end:]
    # struct field
    sm=re.search(r'pub struct '+st+r'\s*\{\n',t)
    t=t[:sm.end()]+f'    pub {n}: {ty},\n'+t[sm.end():]
    im=re.search(r'impl '+st+r'\s*\{.*?\n\s+Self \{\n',t,re.S)
    t=t[:im.end()]+f'            {n}: {init},\n'+t[im.end():]
open(f,'w').write(t)
