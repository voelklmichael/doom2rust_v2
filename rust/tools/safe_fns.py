#!/usr/bin/env python3
"""Drop `unsafe extern "C"` from fns of the given files where the body needs no unsafe (compiler-verified, iterative).
usage (from rust/doom/src): safe_fns.py file.rs [file.rs ...]"""
import re,subprocess,sys,json
files=sys.argv[1:]
orig={f:open(f).read() for f in files}
pat=re.compile(r'^(\s*)(#\[no_mangle\]\n\s*)?(pub )?unsafe (?:extern "C" )?fn (\w+)',re.M)
def strip(txt,skip):
    def r(m):
        if (m.group(4)) in skip: return m.group(0)
        return f'{m.group(1)}{m.group(3) or ""}fn {m.group(4)}'
    # remove no_mangle too for stripped fns
    out=''; i=0
    for m in pat.finditer(txt):
        out+=txt[i:m.start()]
        if m.group(4) in skip: out+=m.group(0)
        else: out+=f'{m.group(1)}{m.group(3) or ""}fn {m.group(4)}'
        i=m.end()
    return out+txt[i:]
import glob
casted=set()
for g in glob.glob('*.rs'):
    casted.update(re.findall(r'(\w+)\s+as\s+(?:unsafe\s+)?extern "C" fn',open(g).read()))
    casted.update(re.findall(r'(\w+)\s+as\s+unsafe fn',open(g).read()))
skip={f:set(casted) for f in files}
for it in range(40):
    for f in files: open(f,'w').write(strip(orig[f],skip[f]))
    r=subprocess.run(['cargo','build','--release','--message-format=json'],cwd='../..',capture_output=True,text=True)
    bad=0
    for line in r.stdout.splitlines():
        try: j=json.loads(line)
        except: continue
        if j.get('reason')!='compiler-message': continue
        msg=j['message']
        if msg['level']!='error': continue
        code=(msg.get('code') or {}).get('code')
        for sp in msg['spans']:
            fn=sp['file_name'].split('/')[-1]
            if fn in skip and code in ('E0133',):
                # find enclosing fn in current text
                cur=open(fn).read().split('\n')
                ln=sp['line_start']-1
                while ln>=0:
                    m=re.match(r'\s*(?:pub )?(?:unsafe )?(?:extern "C" )?fn (\w+)',cur[ln])
                    if m: skip[fn].add(m.group(1)); bad+=1; break
                    ln-=1
    errs=[l for l in r.stdout.splitlines() if '"level":"error"' in l]
    print('iter',it,'reverted',bad,'errors',len(errs))
    if not errs: break
    if bad==0:
        print('other errors; abort'); 
        for f in files: open(f,'w').write(orig[f])
        break
