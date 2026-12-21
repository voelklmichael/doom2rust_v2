#!/usr/bin/env python3
"""Rewrite raw patch_t pointers to PatchH lump handles in the given files (run from rust/doom/src)."""
import re, sys
FIELDS = {'width': 'patch_width', 'height': 'patch_height', 'leftoffset': 'patch_leftoffset', 'topoffset': 'patch_topoffset'}
def deref_fields(s):
    out = []; i = 0
    while True:
        j = s.find('(*', i)
        if j < 0:
            out.append(s[i:]); break
        # balanced paren
        d = 0; k = j
        while k < len(s):
            if s[k] == '(': d += 1
            elif s[k] == ')':
                d -= 1
                if d == 0: break
            k += 1
        m = re.match(r'\.(width|height|leftoffset|topoffset)( as ::core::ffi::c_int)?', s[k+1:])
        inner = s[j+2:k]
        if m and not inner.startswith('*') and 'column' not in inner:
            out.append(s[i:j])
            out.append('%s(g, %s)' % (FIELDS[m.group(1)], deref_fields(inner)))
            i = k + 1 + m.end()
        else:
            out.append(s[i:j+2]); i = j + 2
    return ''.join(out)
for f in sys.argv[1:]:
    s = open(f).read()
    s = re.sub(r'W_CacheLumpName\(g, ((?:(?!, PU_).)+?), (?:PU_\w+ as ::core::ffi::c_int|0)\) as \*mut patch_t', r'W_Patch(g, \1)', s)
    s = re.sub(r'W_CacheLumpNum\(g, ((?:(?!, PU_).)+?), (?:PU_\w+ as ::core::ffi::c_int|0)\) as \*mut patch_t', r'W_PatchNum(g, \1)', s)
    s = re.sub(r'::core::ptr::null(?:_mut)?::<patch_t>\(\)(?: as \*mut patch_t)?', 'PatchH::NONE', s)
    s = re.sub(r'::core::ptr::null::<patch_t>\(\) as \*mut patch_t', 'PatchH::NONE', s)
    s = deref_fields(s)
    s = s.replace('*mut patch_t', 'PatchH')
    if 'use crate::src::w_wad::{PatchH' not in s:
        imp = '#[allow(unused_imports)]\nuse crate::src::w_wad::{PatchH, W_Patch, W_PatchNum, patch_width, patch_height, patch_leftoffset, patch_topoffset};\n'
        s = imp + s
    open(f, 'w').write(s)
