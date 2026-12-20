#!/usr/bin/env python3
"""Delete top-level fns whose name occurs nowhere else in the crate (fixpoint). Skips p_*.rs, cstr.rs.
run from rust/doom"""
import re,glob,collections
files=sorted(glob.glob('src/*.rs'))
skip=lambda f: f.split('/')[-1].startswith('p_') or f.endswith('cstr.rs')
def fn_end(s,i):
    """index just after the closing brace of the fn whose header starts at i"""
    n=len(s);depth=0;started=False
    while i<n:
        c=s[i]
        if c=='"':
            i+=1
            while s[i]!='"':
                if s[i]=='\\': i+=1
                i+=1
        elif c=="'":
            # char literal or lifetime
            m=re.match(r"'(?:\\.[^']*|[^'\\])'",s[i:i+12])
            if m: i+=len(m.group(0))-1
        elif c=='/' and s[i:i+2]=='//':
            i=s.index('\n',i)
        elif c=='{': depth+=1; started=True
        elif c=='}':
            depth-=1
            if started and depth==0: return i+1
        elif c==';' and not started and depth==0: return i+1
        i+=1
    return None
removed=[]
while True:
    src={f:open(f).read() for f in files}
    words=collections.Counter()
    for t in src.values(): words.update(re.findall(r'[A-Za-z_]\w*',t))
    words.update(re.findall(r'[A-Za-z_]\w*',open('lib.rs').read()))
    changed=False
    for f in files:
        if skip(f): continue
        s=src[f]; out='';i=0
        for m in re.finditer(r'^((?:#\[[^\n]*\]\n)*)((?:pub )?(?:unsafe )?(?:extern "C" )?fn (\w+)\b)',s,re.M):
            if m.start()<i: continue
            name=m.group(3)
            if words[name]>1 or name in ('main','main_0'): continue
            e=fn_end(s,m.start(len(m.group(1))>0 and 2 or 2))
            if e is None: continue
            if s[e:e+1]=='\n': e+=1
            out+=s[i:m.start()]; i=e; removed.append(name); changed=True
        out+=s[i:]
        if out!=s: open(f,'w').write(out)
    if not changed: break
print(len(removed)); print(' '.join(removed))
