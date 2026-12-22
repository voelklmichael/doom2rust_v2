#!/usr/bin/env python3
"""botsearch.py MAP N [KILL] [LIM=max tics] [P_X=v..]: random search over the bot tunables in parallel; writes the script of the
fastest complete run to ./best<MAP>.txt. SEED=n gives other samples. E.g. botsearch.py 13 66 KILL LIM=16000"""
import sys,os,random,subprocess,re,json
from concurrent.futures import ThreadPoolExecutor
m=int(sys.argv[1]); N=int(sys.argv[2]); kill='KILL' in sys.argv; base=dict(a.split('=') for a in sys.argv[3:] if '=' in a)
ROOT=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); R=os.getcwd()
B=ROOT+'/doomgeneric/doomgeneric/doomgeneric_bot'; WAD=os.environ.get('DG_WAD',os.path.expanduser('~/Downloads/Doom1.WAD'))
sp={'P_RLOOK':[140,180,220,260,320,400],'P_DIV':[3,4,5,6,7,8],'P_LEDGE':[5,7,9,12,16],'P_RELAX':[0,100,200,350,600],'P_PLAN':[20,35,50,70,105,140],'P_BD':[40]}
if kill: sp.update({'P_HOLD':[200,350,500,700,900],'P_KPREF':[0.4,0.7,1,1.5,2.5]})
lim=int(base.pop('LIM',30000)); best=[10**9,None]
def run(i,par):
    e=dict(os.environ,DG_BOT_FAST='1',DG_NORENDER='1',DG_TICS=str(lim),DG_BOT_MAP=str(m),DG_BOTOUT=f'{R}/sr{m}_{i}.txt',**{k:str(v) for k,v in par.items()})
    pf=f'{ROOT}/oracle/plans/e{m//10}m{m%10}.txt'
    if os.path.exists(pf): e['DG_BOT_PLAN']=pf
    if kill: e['DG_BOT_KILL']='1'
    try: o=subprocess.run([B,'-iwad',WAD],cwd=R,env=e,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=500).stdout
    except subprocess.TimeoutExpired: return (0,'timeout',par,i)
    o=o if 'phase=' in o else ''
    return parse(o,par,i)
def parse(o,par,i):
    x=re.search(r'phase=(\d) done_tic=(\d+) items (\d+)/(\d+) kills=(\d+)/(\d+)',o)
    return (tuple(map(int,x.groups())) if x else None,'',par,i)
def job(i):
    random.seed(f'{m}-{i}-{os.environ.get("SEED",0)}')
    par=dict(base)
    if i:
        for k in sp:
            if random.random()<.6: par[k]=random.choice(sp[k])
    return run(i,par)
res=[]; cnt={}
with ThreadPoolExecutor(11) as ex:
    for r in ex.map(job,range(N)):
        t=r[0]; k=(t[0],t[2],t[4] if kill else 0) if t else ('fail',); k=tuple(map(str,(str(k[0]),)+tuple('%03d'%x for x in k[1:]))); cnt[k]=cnt.get(k,0)+1
        if t and t[0]==5 and t[2]==t[3] and (not kill or t[4]>=t[5]): 
            res.append((t[1],t[4],r[2],r[3]))
            if t[1]<best[0]: best=[t[1],r[2]]; os.replace(f'{R}/sr{m}_{r[3]}.txt',f'{R}/best{m}.txt')
        try: os.remove(f'{R}/sr{m}_{r[3]}.txt')
        except OSError: pass
print(sorted(cnt.items())[-6:])
res.sort(key=lambda r:r[0]); print(f'map {m}: complete {len(res)}/{N}'); 
for r in res[:5]: print(r)
