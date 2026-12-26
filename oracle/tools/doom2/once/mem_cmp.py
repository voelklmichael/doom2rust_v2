import glob,sys
for d in sys.argv[1:]:
    for s in sorted(glob.glob(d+'/t.[0-9]*'),key=lambda s:int(s.split('.')[-1])):
        t=s.split('.')[-1]
        def rd(f):
            try: R=[tuple(l.split()) for l in open(f)]
            except OSError: return None
            return {k:{r[1:(2 if k=='L' else 3 if k in 'ST' else 4)] for r in R if r[0]==k and not(k in 'ST' and r[2]=='0')} for k in 'LSTU'}
        a,b=rd(s),rd(d+'/r.'+t)
        if b is None: print(d,t,'no rebuilt state'); continue
        print(d,t,' '.join(f'{n}: {len(a[k])} known, {len(a[k]-b[k])} lost, {len(b[k]-a[k])} extra;' for k,n in (('L','lines'),('U','touched'),('S','steps'),('T','timed'))))
