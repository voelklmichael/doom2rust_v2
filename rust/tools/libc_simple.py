#!/usr/bin/env python3
"""Replace simple libc calls by core/cstr equivalents. usage: libc_simple.py file.rs.. (skips p_*.rs unless --all)"""
import re, sys
sys.path.insert(0, __file__.rsplit('/', 1)[0])
exec(open(__file__.rsplit('/', 1)[0] + '/_callparse.py').read())
CSTR = ['malloc','calloc','realloc','free','strdup','strlen','strcmp','strncmp','strcasecmp','strncasecmp','strchr','strrchr','strstr','strncpy','toupper','tolower','strtol','atoi']
def rep_mem(name, a):
    if name == 'memcpy': return f'::core::ptr::copy_nonoverlapping(({a[1]}) as *const u8, ({a[0]}) as *mut u8, ({a[2]}) as usize)'
    if name == 'memmove': return f'::core::ptr::copy(({a[1]}) as *const u8, ({a[0]}) as *mut u8, ({a[2]}) as usize)'
    if name == 'memset': return f'::core::ptr::write_bytes(({a[0]}) as *mut u8, ({a[1]}) as u8, ({a[2]}) as usize)'
names = ['memcpy','memmove','memset','abs'] + CSTR
pat = re.compile(r'(?<![A-Za-z0-9_.:])(' + '|'.join(names) + r')\(')
def process(src):
    res, i, n = '', 0, 0
    while True:
        m = pat.search(src, i)
        if not m: res += src[i:]; break
        # skip definitions
        if re.search(r'fn\s+$', src[max(0, m.start()-6):m.start()]):
            res += src[i:m.end()]; i = m.end(); continue
        j = match_paren(src, m.end())
        args = split_args(src[m.end():j-1])
        nm = m.group(1)
        if nm in ('memcpy','memmove','memset'):
            if src[j:j+1] != ';' or len(args) != 3: res += src[i:j]; i = j; continue
            new = rep_mem(nm, args)
        elif nm == 'abs':
            new = f'({args[0]}).wrapping_abs()'
        else:
            new = f'crate::src::cstr::{nm}(' + src[m.end():j-1] + ')'
        res += src[i:m.start()] + new; i = j; n += 1
    return res, n
def drop(src):
    for nm in names:
        body = re.sub(r'\n\s*fn ' + nm + r'\([^;]*;', '', src)
        if not re.search(r'(?<![A-Za-z0-9_:.])' + nm + r'\(', body): src = body
    return src
files = [f for f in sys.argv[1:] if not f.startswith('--')]
for f in files:
    if f.split('/')[-1].startswith('p_') and '--all' not in sys.argv: continue
    if f.endswith('cstr.rs'): continue
    s = open(f).read(); r, n = process(s); r = drop(r)
    if r != s: open(f, 'w').write(r)
    if n: print(f, n)
