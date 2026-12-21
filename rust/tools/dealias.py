#!/usr/bin/env python3
"""Remove `g.alias()` from statement-level calls `F(g.alias(), a, b);` / `let x = F(g.alias(), ..) as T;` / `x = F(g.alias(), ..);`.
Args that mention `g` are hoisted into temporaries inside a block so that `g` can be passed plainly.
usage (rust/doom/src): dealias.py FILE.rs [...]   (run repeatedly; verify with cargo build, fix leftovers by hand)"""
import re,sys
def match_paren(t,i):  # t[i]=='(' -> index of matching ')'
    d=0; j=i
    while j<len(t):
        c=t[j]
        if c=='"':
            j+=1
            while t[j]!='"':
                if t[j]=='\\': j+=1
                j+=1
        elif c=="'" and t[j+2:j+3]=="'" : j+=2
        elif c in '([{': d+=1
        elif c in ')]}':
            d-=1
            if d==0: return j
        j+=1
    raise ValueError
def split_args(s):
    out=[];d=0;cur='';i=0
    while i<len(s):
        c=s[i]
        if c=='"':
            j=i+1
            while s[j]!='"':
                if s[j]=='\\': j+=1
                j+=1
            cur+=s[i:j+1]; i=j+1; continue
        if c in '([{<' and not (c=='<' and False): d+= 1 if c!='<' else 0
        if c in ')]}': d-=1
        if c==',' and d==0: out.append(cur); cur=''
        else: cur+=c
        i+=1
    if cur.strip(): out.append(cur)
    return out
def process(t):
    n=0
    for m in re.finditer(r'(\w+(?:::\w+)*)\(g\.alias\(\)',t):
        s=m.start(); name=m.group(1)
        # statement prefix
        k=s
        while k>0 and t[k-1] not in ';{}': k-=1
        prefix=t[k:s]
        if not re.fullmatch(r'\s*(let (mut )?\w+(: [^=;]+)? = |\w+ = |return |[\w.\[\]]+ = |)',prefix): continue
        op=m.end()-len('g.alias()')-1  # index of '('
        op=s+len(name)
        cl=match_paren(t,op)
        # suffix up to ';'
        e=cl+1
        while e<len(t) and t[e] not in ';{}': e+=1
        if e>=len(t) or t[e]!=';': continue
        suffix=t[cl+1:e]
        if '(' in suffix or ')' in suffix: continue
        args=split_args(t[op+1:cl])
        rest=args[1:]
        pre=''
        newargs=[]
        for a in rest:
            if re.search(r'\bg\b',a):
                n_=f'__a{len(newargs)}'
                pre+=f'let {n_} = {a.strip()}; '
                newargs.append(n_)
            else: newargs.append(a.strip())
        call=f'{name}(g'+''.join(', '+a for a in newargs)+')'+suffix
        if prefix.strip()=='' :
            new=f'{prefix}{{ {pre}{call}; }}'
        else:
            lead=prefix.rstrip()
            new=f'{prefix[:len(prefix)-len(prefix.lstrip())]}{lead.lstrip()}{{ {pre}{call} }}' if False else None
            # prefix ends with '= ' or 'return '
            new=f'{prefix}{{ {pre}{call} }}'
        t=t[:k]+new+';'+t[e+1:]
        return t,1
    return t,0
for f in sys.argv[1:]:
    t=open(f).read(); tot=0
    while True:
        t,c=process(t)
        if not c: break
        tot+=1
    open(f,'w').write(t)
    print(f,tot)
