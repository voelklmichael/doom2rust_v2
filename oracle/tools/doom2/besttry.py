import re,glob,os,shutil,sys
# besttry.py PREFIX OUT: copy the best complete try (kills, items, untouched) to OUT.txt, print it
r=[]
for o in glob.glob(sys.argv[1]+'*/t_*.out'):
    t=open(o,errors='ignore').read(); m=re.search(r'nc: (.*)',t)
    if not m or not os.path.exists(o[:-4]+'.txt') or 'health' not in m.group(1): continue
    d=dict(x.split('=',1) for x in m.group(1).split() if '=' in x); s=int(os.path.basename(o).split('_')[2])
    if d.get('result')!='dead': r.append((int(d['kills'].split('/')[0]),int(d['items'].split('/')[0]),-int(d['untouched']),-s,int(d['health']),o))
r.sort(reverse=True); print(*r[:3],sep='\n'); shutil.copy(r[0][5][:-4]+'.txt',sys.argv[2]); open(sys.argv[2]+'.tic','w').write(str(-r[0][3]))
