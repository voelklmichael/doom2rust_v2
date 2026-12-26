"""mapdraw.py MAPNN OUT.png [LOG]: level map with floor heights, special lines (line:special/tag), items, monsters; LOG: way walked"""
import sys,struct
import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
from PIL import Image,ImageDraw
m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[sys.argv[1]]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sh'); C=wadmap.rec(m['SECTORS'],'<hh8s8shhh'); T=wadmap.rec(m['THINGS'],'<5h')
U={v for l in L for v in l[:2]}; xs=[V[v][0] for v in U]; ys=[V[v][1] for v in U]; s=2300/max(max(xs)-min(xs),max(ys)-min(ys)); P=lambda x,y:((x-min(xs))*s+30,(max(ys)-y)*s+30)
im=Image.new('RGB',(int((max(xs)-min(xs))*s)+130,int((max(ys)-min(ys))*s)+60),(8,8,14)); d=ImageDraw.Draw(im); sec=lambda i:S[i][5] if i!=65535 else None; B={}
for k,l in enumerate(L):
    a,b=V[l[0]],V[l[1]]; r,q=sec(l[5]),sec(l[6])
    for c in (r,q):
        if c is not None: B.setdefault(c,[]).extend([a,b])
    col=(230,230,230) if q is None else (170,110,40) if abs(C[r][0]-C[q][0])>24 else (80,80,95)
    d.line([P(*a),P(*b)],fill=(255,70,255) if l[3] else col,width=3 if l[3] else 1)
    if l[3]:
        x,y=P((a[0]+b[0])/2,(a[1]+b[1])/2); d.text((x+4,y-5),f'{k}:{l[3]}/{l[4]}',fill=(255,170,255))
        print(k,a,b,'sp',l[3],'tag',l[4],'sec',r,q)
for c,p in B.items():
    x=sum(a for a,_ in p)/len(p); y=sum(b for _,b in p)/len(p); d.text(P(x,y),f'{C[c][0]}'+(f' t{C[c][6]}' if C[c][6] else ''),fill=(70,190,190))
    if C[c][6]: print('sector',c,'floor',C[c][0],'ceil',C[c][1],'type',C[c][5],'tag',C[c][6],'at',round(x),round(y))
K={5:'BLUE',13:'RED',6:'YEL',38:'REDSK',39:'YELSK',40:'BLUSK'}; mon={3004,9,3001,3002,3003,3005,3006,7,16,58,64,65,66,67,68,69,71,84,72,88,89}
for x,y,a,t,f in T:
    if f&16 or (not f&2 and t not in(1,14)): continue
    u,v=P(x,y); col=(255,70,70) if t in mon else (255,220,50) if t in K else (90,255,130) if t==1 else (90,160,255) if t==14 else (240,240,120); r=3 if t in mon else 5 if t in K or t in (1,14) else 2
    d.ellipse([u-r,v-r,u+r,v+r],fill=col)
    if t in K or t in(1,14) or t in(2006,2004,2003,2013,83,16,7): d.text((u+6,v-5),K.get(t,{1:'START',14:'TELE',16:'CYBER',7:'SPIDER'}.get(t,str(t))),fill=col)
if len(sys.argv)>3:
    p=[P(float(w[1]),float(w[2])) for w in map(str.split,open(sys.argv[3])) if w and w[0].isdigit()]; d.line(p,fill=(60,200,255),width=2)
im.save(sys.argv[2])
