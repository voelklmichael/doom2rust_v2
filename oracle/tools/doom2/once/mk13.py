import re,sys
t=open('dbg/plans/r1.txt').read().split(' ')
hdr=[x for x in t if x[0] in 'XY']; st=[x.strip() for x in t if x.startswith('S')]
tower,p1,p2,shelf,tele,jump,blue=st[:7]; l2=st[7:]
p1=p1.replace('r1500,-2860;','r1500,-2860;z10;').replace('r1296,-2848','g1296,-2848'); p2=p2.replace('r1500,-3284;','r1500,-3284;z10;')
sw='S@-880,-3296;g-874,-3296;z6;u394;z%s;g-812,-3296;z6;u1122;z%s' % (sys.argv[1],sys.argv[2])
b2='S@-240,-2240;g-240,-2240;u1112;z60'
o=dict(t=tower,p=p1,q=p2,s=shelf,w=sw,e=tele,j=jump,b=blue,c=b2)
out=hdr+[o[c] for c in sys.argv[3]]+l2
print(' '.join(out))
