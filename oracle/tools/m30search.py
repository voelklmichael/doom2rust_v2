# m30search.py BASE TIC X,Y TAG N HITS: random rides on MAP30 from BASE at TIC; keeps the healthiest tries with a hit
import sys,random,subprocess,re,os
from concurrent.futures import ThreadPoolExecutor as T
base,tic,xy,tag,n=sys.argv[1],int(sys.argv[2]),sys.argv[3],sys.argv[4],int(sys.argv[5]); d=os.getcwd(); R=random.Random(tag)
def ride():
    a=['g%d,%d'%(R.randint(2700,3060),R.randint(1230,1360)) for _ in range(R.choice([0,0,1,2,3]))]
    for i in range(len(a)):
        if R.random()<.4: a[i]+=';'+R.choice(['k','z5','z10','k;z5;k'])
    s=a+['g2880,%d'%R.randint(1225,1260),'r2880,1100'] if R.random()<.6 else a+['g%d,1225'%R.randint(2840,2930)]
    s+=['g%d,%d'%(R.randint(2860,2900),R.randint(925,945))]
    if R.random()<.4: s+=['k']
    s+=['u43']
    if R.random()<.35: s+=[R.choice(['k','r2880,1000;g2880,935','r2990,960;r2880,935','r2770,960;r2880,935'])]
    s+=['l43','r%d,%d'%(R.randint(2868,2892),R.choice([800,810,830,850])),'F%d'%R.choice([318,320,322,324,326,328])]
    return ';'.join(s)
B=[(d+'/base/m30_qc_5.txt',284832,'S@3202,363;g2880,440'),(d+'/base/m30_qc_5.txt',284800,'S@2959,445;g2880,440')]
def full():
    b=R.choice(B); f='F%d'%R.choice([318,320,322,324,326,328]); it=['g2688,1376;g2656,1250;g2880,1300;g3072,1376;g3104,1250','g3104,1250;g3072,1376;g2880,1300;g2688,1376;g2656,1250','g3072,1376;g3104,1250;g2880,1290;g2656,1250;g2688,1376']
    p='%s;%s;g2880,%d;u41;l41;r%d,%d;%s;z3;f416;g%d,%d;z4;r%d,1300;%s;'%(b[2],R.choice(['z1','z10','z20','z35','k']),R.randint(714,730),R.randint(2868,2892),R.choice([790,800,810,850]),f,R.randint(2850,2910),R.randint(768,775),R.randint(2860,2900),R.choice(it))
    return b,p+ride()+';z3;f416;g2880,775;z4;r2880,1300 S@2880,1236;'+ride()+';z3;f416;g2880,775;z4;r2880,1300 S@2880,1237;'+ride()
def run(i):
    b='%s/dbg/m30/%s_%d'%(d,tag,i); p='%s/dbg/plans/%s_%d.txt'%(d,tag,i)
    bs,tc=base,tic
    if xy=='full': (bs,tc,_),pl=full(); open(p,'w').write(pl)
    else: open(p,'w').write('' if R.random()<0 else 'S@%s;%s'%(xy,(R.choice(['f416;g2880,775;z4;r2880,1300;','f416;g2850,775;z4;r2850,1300;','r2880,700;','r2880,960;'])+ride())))
    e=dict(os.environ,BOT='bot_j'); subprocess.run(['dbg/geo400.sh','30',bs,str(tc),os.environ.get('TICS','900'),p,'%s_%d'%(tag,i)],env=e,stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    o=open(b+'.out',errors='replace').read(); m=re.search(r'brain hp=(-?\d+)',o); br=int(m[1]) if m else 0; ex='result=exit' in o and 'untouched=0' in o; dead='result=dead' in o; un=re.findall(r'untouched=(\d+)',o); un=int(un[-1]) if un else 99
    f=[int(x) for x in re.findall(r'# (\d+) rocket op F\d+ fired',open(b+'.log').read()) if int(x)>tc]; h=0
    if f:
        for l in open(b+'.ev'):
            w=l.split()
            if w[1]=='pos' and int(w[0])>=f[-1]+20: h=int(w[4]); break
    return (ex,-br if un==0 else -br-60,h,f[-1] if f else 0,i)
with T(12) as t: r=sorted(t.map(run,range(n)),reverse=True)
for x in r[:6]: print('exit' if x[0] else '-','brain',-x[1],'health after the shot',x[2],'shot',x[3],'%s_%d'%(tag,x[4]))
print('with a shot:',sum(1 for x in r if x[3]),'of',n)
