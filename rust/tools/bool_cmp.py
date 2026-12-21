#!/usr/bin/env python3
"""`x == false` -> `!x`, `x != false`/`x == true` -> `x` for simple path/call/index operands. Run from rust/doom."""
import re,glob
pat=re.compile(r' (==|!=) (true|false)\b')
def operand_start(s,end):
    i=end
    while i>0:
        c=s[i-1]
        if c in ')]':
            d=0;j=i
            while j>0:
                if s[j-1] in ')]':d+=1
                elif s[j-1] in '([':
                    d-=1
                    if d==0:break
                j-=1
            if d!=0:return None
            i=j-1
        elif c.isalnum() or c in '_.:':
            i-=1
        else:break
    return i
def fix(s):
    out=[];pos=0;n=0
    for m in list(pat.finditer(s)):
        if m.start()<pos:continue
        st=operand_start(s,m.start())
        if st is None or st==m.start():continue
        op=s[st:m.start()]
        if not re.match(r'^[A-Za-z_(]',op) or ' as ' in re.sub(r'\[[^\[\]]*\]|\([^()]*\)','',op): continue
        pre=s[max(0,st-4):st]
        if pre.endswith(('!','&','*','-','.',' as ')) or re.search(r'\bas $',pre): continue
        # also skip if followed by something binding tighter
        post=s[m.end():m.end()+1]
        if post in '.([': continue
        neg=(m.group(1)=='==')==(m.group(2)=='false')
        out.append(s[pos:st]);out.append(('!' if neg else '')+op);pos=m.end();n+=1
    out.append(s[pos:]);return ''.join(out),n
for f in glob.glob('src/*.rs'):
    s=open(f).read();t,n=fix(s)
    if n: open(f,'w').write(t)
