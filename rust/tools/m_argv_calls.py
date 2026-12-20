#!/usr/bin/env python3
import re,glob,sys
exec(open(__file__.rsplit('/',1)[0]+'/_callparse.py').read())
LIT=re.compile(r'^b"((?:[^"\\]|\\.)*)\\0"\s+as\s+\*const\s+u8\s+as\s+\*const\s+::core::ffi::c_char(?:\s+as\s+\*mut\s+::core::ffi::c_char)?$',re.S)
pat=re.compile(r'(?<![A-Za-z0-9_.:])(M_CheckParmWithArgs|M_CheckParm|M_ParmExists)\(')
for f in glob.glob('*.rs'):
    if f=='m_argv.rs': continue
    s=open(f).read(); res='';i=0;n=0
    while True:
        m=pat.search(s,i)
        if not m: res+=s[i:];break
        if re.search(r'fn\s+$',s[max(0,m.start()-6):m.start()]): res+=s[i:m.end()];i=m.end();continue
        j=match_paren(s,m.end()); a=split_args(s[m.end():j-1])
        lm=LIT.match(re.sub(r'\s+',' ',a[1]).strip())
        if not lm: print('nonlit',f,a[1][:60]); res+=s[i:j];i=j;continue
        a[1]='"'+lm.group(1)+'"'
        res+=s[i:m.start()]+m.group(1)+'('+', '.join(a)+')'; i=j; n+=1
    s=res
    s,k=re.subn(r'\*g\.m_argv\.myargv\.offset\(((?:[^()]|\([^()]*\))*) as isize\)',r'g.m_argv.arg(\1)',s)
    if n or k: open(f,'w').write(s); print(f,n,k)
