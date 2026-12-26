import sys, os; s=open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'front14.py')).read(); exec(s[:s.index("f=flood")])
f=flood(213,0); print('reach from 213:',len(f),sorted(f))
for i,a,b in E:
    for u,v in((a,b),(b,a)):
        if u in f and v not in f: print('blocked',i,V[L[i][0]],V[L[i][1]],u,C[u][:2],'->',v,C[v][:2],'tag',C[v][6])
print('--- one-sided or special lines touching reach')
for i,l in enumerate(L):
    if l[3] and ({sec(l[5]),sec(l[6])}&f): print(i,V[l[0]],V[l[1]],'sp',l[3],'t',l[4],sec(l[5]),sec(l[6]))
print('tag sectors')
for s in range(len(C)):
    if C[s][6] in (1,2,20,21,22):
        p=[V[v] for l in L if s in (sec(l[5]),sec(l[6])) for v in l[:2]]; print(s,C[s][:2],'tag',C[s][6],min(p),max(p),'nb',sorted({(b if a==s else a) for i,a,b in E if s in (a,b)}))
