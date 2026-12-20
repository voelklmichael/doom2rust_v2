#!/usr/bin/env python3
"""Convert a C-string parameter at call sites to &str. usage (from rust/doom/src): str_arg.py FUNC:IDX[,FUNC:IDX..] [--skip file.rs]
Literal b"..\\0" args become "..", other expressions are wrapped in crate::src::cstr::as_str(..)."""
import re,glob,sys
exec(open(__file__.rsplit('/',1)[0]+'/_callparse.py').read())
LIT=re.compile(r'^b"((?:[^"\\]|\\.)*)\\0"\s+as\s+\*const\s+u8\s+as\s+\*const\s+::core::ffi::c_char(?:\s+as\s+\*mut\s+::core::ffi::c_char)?$',re.S)
specs=dict((a.split(':')[0],int(a.split(':')[1])) for a in sys.argv[1].split(','))
skip=[sys.argv[i+1] for i,a in enumerate(sys.argv) if a=='--skip']
pat=re.compile(r'(?<![A-Za-z0-9_.:])('+'|'.join(re.escape(k) for k in specs)+r')\(')
for f in glob.glob('*.rs'):
    if f in skip: continue
    s=open(f).read(); res='';i=0;n=0
    while True:
        m=pat.search(s,i)
        if not m: res+=s[i:];break
        if re.search(r'fn\s+$',s[max(0,m.start()-6):m.start()]): res+=s[i:m.end()];i=m.end();continue
        j=match_paren(s,m.end()); a=split_args(s[m.end():j-1]); k=specs[m.group(1)]
        lm=LIT.match(re.sub(r'\s+',' ',a[k]).strip())
        a[k]='"'+lm.group(1)+'"' if lm else f'crate::src::cstr::as_str({a[k]})'
        res+=s[i:m.start()]+m.group(1)+'('+', '.join(a)+')'; i=j; n+=1
    if n: open(f,'w').write(res); print(f,n)
