#!/usr/bin/env python3
"""Fix E0308 raw-pointer/handle mismatches reported by cargo, e.g. `expected SectorRef, found *mut sector_t`.
usage (rust/): fix_refmismatch.py TypeRef raw_type base   e.g. SectorRef sector_t p_setup"""
import json,subprocess,collections,sys,re,os
T,RAW,BASE=sys.argv[1:4]
ROOT=os.getcwd()
for it in range(15):
    r=subprocess.run(['cargo','build','--release','--message-format=json'],capture_output=True,text=True)
    edits=collections.defaultdict(dict);other=0
    for l in r.stdout.splitlines():
        try:m=json.loads(l)
        except: continue
        if m.get('reason')!='compiler-message': continue
        d=m['message']
        if d['level']!='error': continue
        done=False
        if d['code'] and d['code']['code']=='E0308':
            cands=[s for s in d['spans'] if s['is_primary']]
            for c in d['children']:
                cands+= [s for s in c['spans']]
            for sp in cands:
                lab=(sp.get('label') or '')
                if lab.startswith('expected `%s`, found `*mut'%T) or ('expected `%s`'%T in lab and 'found `*mut' in lab):
                    edits[sp['file_name']][(sp['byte_start'],sp['byte_end'])]='of'; done=True;break
                if 'expected `*mut' in lab and ('found `%s`'%T in lab):
                    edits[sp['file_name']][(sp['byte_start'],sp['byte_end'])]='ptr'; done=True;break
        if not done:
            other+=1
    if not edits: print('done other=',other);break
    for f,es in edits.items():
        b=open(f,'rb').read(); last=None
        for (a,e),k in sorted(es.items(),reverse=True):
            if last is not None and e>last: continue
            t=b[a:e].decode()
            if k=='of':
                m=re.fullmatch(r'(.*)\.ptr\(&g\.%s\)(?: as \*mut \w+)?'%BASE,t,re.S)
                n=m.group(1) if m else '%s::of(&g.%s, %s)'%(T,BASE,t)
            else:
                m=re.fullmatch(r'%s::of\(&g\.%s, (.*)\)'%(T,BASE),t,re.S)
                n=m.group(1) if m else '%s.ptr(&g.%s)'%(t,BASE)
            b=b[:a]+n.encode()+b[e:];last=a
        open(f,'wb').write(b)
    print('iter',it,sum(len(v) for v in edits.values()))
