#!/usr/bin/env python3
"""Replace `M_snprintf_str(&raw mut X as *mut c_char, 9|10|size_of::<[c_char;9]>, &format!(..));` for local lump-name buffers
by `let X_s = format!(..);` and rewrite following uses of X (as_str(..) / raw ptr arg) to `&X_s`. Run from rust/doom/src."""
import re,glob,sys
head=re.compile(r'^(\s*)crate::src::m_misc::M_snprintf_str\(&raw mut (\w+) as \*mut ::core::ffi::c_char, (?:9|10|::core::mem::size_of::<\[::core::ffi::c_char; (?:9|10)\]>\(\)) as size_t, (&::std::format!\(.*\))\);\s*$')
for f in glob.glob('*.rs'):
    L=open(f).read().split('\n'); out=[]; i=0; changed=0
    while i<len(L):
        m=head.match(L[i])
        if not m: out.append(L[i]); i+=1; continue
        ind,x,fmt=m.groups()
        out.append(f'{ind}let {x}_s: String = {fmt[1:]};'); changed+=1
        j=i+1; ptr=f'&raw mut {x} as *mut ::core::ffi::c_char'
        while j<len(L) and j<i+14 and not head.match(L[j]) or (j<len(L) and head.match(L[j]) and head.match(L[j]).group(2)!=x and j<i+14):
            l=L[j]
            l=l.replace(f'crate::src::cstr::as_str({ptr})',f'&{x}_s').replace(ptr,f'&{x}_s')
            L[j]=l; j+=1
        i+=1
    if changed: open(f,'w').write('\n'.join(out)); print(f,changed)
