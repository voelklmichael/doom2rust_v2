#!/usr/bin/env python3
"""zoom.py MAPNN x0 y0 x1 y1 OUT.png: the lines of a region with sector numbers and floor,ceil at each sector"""
import sys; import os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import wadmap
from PIL import Image, ImageDraw
name=sys.argv[1]; x0,y0,x1,y1=map(int,sys.argv[2:6]); m=wadmap.maps_of(wadmap.load_wad(os.path.expanduser('~/Downloads/DOOM2.WAD')))[name]
V=wadmap.rec(m['VERTEXES'],'<hh'); L=wadmap.rec(m['LINEDEFS'],'<7H'); S=wadmap.rec(m['SIDEDEFS'],'<hh8s8s8sH'); SE=wadmap.rec(m['SECTORS'],'<hh8s8shhh')
sc=1600/max(x1-x0,y1-y0); P=lambda x,y:((x-x0)*sc,(y1-y)*sc); im=Image.new('RGB',(int((x1-x0)*sc),int((y1-y0)*sc)),(0,0,0)); d=ImageDraw.Draw(im); f=wadmap.font(20)
for l in L:
    a,b=V[l[0]],V[l[1]]; one=l[6]==0xffff
    d.line([P(*a),P(*b)],fill=(255,255,255) if one else (255,0,255) if l[3] else (255,80,80) if l[2]&1 else (90,90,160),width=2)
    for k in (5,6):
        if l[k]==0xffff: continue
        s=S[l[k]][5]; n=(b[1]-a[1], a[0]-b[0]); ln=(n[0]**2+n[1]**2)**.5 or 1; sg=1 if k==5 else -1
        mx,my=(a[0]+b[0])/2+n[0]/ln*sg*6,(a[1]+b[1])/2+n[1]/ln*sg*6
        d.text(P(mx-6,my+6),f'{s}:{SE[s][0]},{SE[s][1]}',fill=(255,255,0),font=f)
for t in wadmap.rec(m['THINGS'],'<5h'):
    x,y=P(t[0],t[1]); d.ellipse([x-6,y-6,x+6,y+6],outline=(0,255,0)); d.text((x+6,y),str(t[3]),fill=(0,255,0),font=f)
im.save(sys.argv[6])
