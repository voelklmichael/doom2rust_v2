#!/usr/bin/env python3
import re,glob
exec(open(__file__.rsplit('/',1)[0]+'/_callparse.py').read())
LIT=re.compile(r'^b"((?:[^"\\]|\\.)*)\\0"\s+as\s+\*const\s+u8\s+as\s+\*const\s+::core::ffi::c_char(?:\s+as\s+\*mut\s+::core::ffi::c_char)?$',re.S)
pat=re.compile(r'(?<![A-Za-z0-9_.:])(W_CheckNumForName|W_GetNumForName|W_CacheLumpName|W_ReleaseLumpName)\(')
for f in glob.glob('*.rs'):
    if f=='w_wad.rs': continue
    s=open(f).read(); res='';i=0;n=0
    while True:
        m=pat.search(s,i)
        if not m: res+=s[i:];break
        if re.search(r'fn\s+$',s[max(0,m.start()-6):m.start()]): res+=s[i:m.end()];i=m.end();continue
        j=match_paren(s,m.end()); a=split_args(s[m.end():j-1])
        lm=LIT.match(re.sub(r'\s+',' ',a[1]).strip())
        a[1]='"'+lm.group(1)+'"' if lm else f'crate::src::cstr::as_str({a[1]})'
        res+=s[i:m.start()]+m.group(1)+'('+', '.join(a)+')'; i=j; n+=1
    if n: open(f,'w').write(res); print(f,n)
