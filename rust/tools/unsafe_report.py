#!/usr/bin/env python3
"""Histogram of E0133 (unsafe operation) causes when every `unsafe fn` of the crate is made safe (temporary, restored afterwards).
usage (rust/): unsafe_report.py [N]"""
import sys,glob,re,json,subprocess,collections,shutil,os
N=int(sys.argv[1]) if len(sys.argv)>1 else 40
ONLY=sys.argv[2] if len(sys.argv)>2 else None
files=glob.glob('doom/src/*.rs')
orig={f:open(f).read() for f in files}
try:
    for f in files:
        t=orig[f]
        t=re.sub(r'^(\s*(?:#\[no_mangle\]\n\s*)?(?:pub )?)unsafe (extern "C" )?fn ',r'\1\2fn ',t,flags=re.M)
        open(f,'w').write(t)
    r=subprocess.run(['cargo','build','--release','--message-format=json'],capture_output=True,text=True)
finally:
    for f in files: open(f,'w').write(orig[f])
c=collections.Counter();per=collections.Counter()
for l in r.stdout.splitlines():
    try:m=json.loads(l)
    except: continue
    if m.get('reason')!='compiler-message': continue
    d=m['message']
    if not d['code'] or d['code']['code']!='E0133': continue
    sp=[s for s in d['spans'] if s['is_primary']][0]
    if ONLY and not sp['file_name'].endswith(ONLY): continue
    t=sp['text'][0]
    seg=t['text'][t['highlight_start']-1:t['highlight_end']-1]
    kind='call' if d['message'].startswith('call') else 'deref' if d['message'].startswith('deref') else 'static' if 'static' in d['message'] else 'other'
    mm=re.match(r'(\w+)\(',seg) if kind=='call' else None
    key=(kind, mm.group(1) if mm else re.sub(r'\d+','N',seg)[:60])
    c[key]+=1; per[sp['file_name'].split('/')[-1]]+=1
print('total',sum(c.values()))
for k,v in c.most_common(N): print(v,k)
print(per.most_common(25))
