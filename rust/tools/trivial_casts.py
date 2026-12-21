#!/usr/bin/env python3
"""Remove same-type casts (incl. via aliases like fixed_t/byte) reported by rustc's trivial_numeric_casts lint.
Literal operands are only stripped in array/struct-field positions (line ends with ',') so inference defaults cannot change types.
Run from rust/doom; iterates until no more edits."""
import json,subprocess,collections,re,os
lit=re.compile(r'^-?\d+$')
def run():
    env=dict(os.environ,RUSTFLAGS='-W trivial_numeric_casts')
    r=subprocess.run(['cargo','build','--release','--message-format=json'],capture_output=True,text=True,env=env)
    res=collections.defaultdict(set)
    for l in r.stdout.splitlines():
        try:j=json.loads(l)
        except:continue
        if j.get('reason')!='compiler-message':continue
        m=j['message']
        if not m['message'].startswith('trivial numeric cast'):continue
        s=[x for x in m['spans'] if x['is_primary']][0]
        f=s['file_name']
        if f.startswith('doom/'):f=f[5:]
        res[f].add((s['byte_start'],s['byte_end']))
    return res
def atomic(e):
    if re.match(r'^[\w:.]+(\(.*\))?(\[.*\])?$',e) and e.count('(')==e.count(')'):
        return not re.search(r'\bas\b|[+\-*/%&|^<>!=]',re.sub(r'\([^()]*\)|\[[^\[\]]*\]','',e))
    return e.startswith('(') and e.endswith(')') and e.count('(')==e.count(')') and re.match(r'^\((?:[^()]|\([^()]*\))*\)$',e) is not None
for it in range(10):
    res=run();n=0
    for f,sp in res.items():
        b=open(f,'rb').read();last=10**12
        for st,en in sorted(sp,reverse=True):
            if en>last:continue
            t=b[st:en].decode()
            m=re.match(r'^(.*)\s+as\s+[\w:]+$',t,re.S)
            if not m:continue
            e=m.group(1).strip()
            if lit.match(e):
                ls=b.rfind(b'\n',0,st)+1;le=b.find(b'\n',en)
                line=b[ls:le].decode().strip()
                if not line.endswith(',') or line.startswith('let'):continue
                new=e
            elif atomic(e):new=e
            else:new='('+e+')'
            b=b[:st]+new.encode()+b[en:];last=st;n+=1
        open(f,'wb').write(b)
    print('iter',it,'edits',n,flush=True)
    if not n:break
