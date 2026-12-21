#!/usr/bin/env python3
"""Iteratively fix compile errors after `boolean` (c_uint) -> `bool`, driven by rustc JSON diagnostics.
Run from rust/doom. Handles: literal 0/1 -> false/true, `x != 0` -> `x != false`, `e as bool` -> `(e) != 0`."""
import json,subprocess,collections,sys,re
def build():
    r=subprocess.run(['cargo','build','--release','--message-format=json'],capture_output=True,text=True)
    out=[]
    for l in r.stdout.splitlines():
        try:j=json.loads(l)
        except: continue
        if j.get('reason')!='compiler-message':continue
        m=j['message']
        if m['level']!='error':continue
        out.append(m)
    return out
for it in range(30):
    errs=build()
    edits=collections.defaultdict(list)
    for m in errs:
        sp=[s for s in m['spans'] if s['is_primary']]
        if not sp: continue
        s=sp[0]; f=s['file_name'].replace('doom/','',1) if not s['file_name'].startswith('src') else s['file_name']
        f=s['file_name']
        if f.startswith('doom/'): f=f[5:]
        msg=m['message']; code=(m.get('code') or {}).get('code')
        edits[f].append((s['byte_start'],s['byte_end'],code,msg+' '+(s.get('label') or '')))
    print('iter',it,'errors',len(errs),flush=True)
    changed=0
    for f,es in edits.items():
        b=open(f,'rb').read()
        es=sorted(set(es),key=lambda e:-e[0]); last=10**12
        for st,en,code,msg in es:
            if en>last: continue
            t=b[st:en].decode()
            new=None
            if code=='E0308' and 'expected `bool`, found integer' in msg:
                if t=='0': new='false'
                elif t=='1': new='true'
            elif code=='E0054' and t.endswith(' as bool'):
                e=t[:-8].strip()
                m2=re.match(r'^(.*) as (?:i32|u32|u8)$',e,re.S)
                if m2: # (cmp) as i32 as bool
                    inner=m2.group(1).strip()
                    new=inner
                else: new='(%s) != 0'%e
                new='('+new+')' if not new.startswith('(') or not new.endswith(')') else new
            if new is not None:
                b=b[:st]+new.encode()+b[en:]; last=st; changed+=1
        open(f,'wb').write(b)
    print('changed',changed,flush=True)
    if not changed: break
