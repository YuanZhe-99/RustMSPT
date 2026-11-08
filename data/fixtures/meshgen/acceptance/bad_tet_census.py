#!/usr/bin/env python3
"""Census of the tets above Abaqus AR 10 in a contract VTU (`<case>_contract.vtu`, which carries the tagged faces and curves):

    python3 data/fixtures/meshgen/acceptance/bad_tet_census.py <case>_contract.vtu [diagonal]

Each bad tet is classed by shape (needle: shortest/longest edge < 0.1, else flat), its number of tagged
faces, the classes of its shortest edge's ends and of its four nodes (C on a curve, S on a tagged surface,
I interior) and whether its shortest edge is below the approximate tolerance 2.5e-3 * diagonal.
Prints the hasC/noC x shape totals and the eight largest classes with one example position. Needs numpy.
"""
import sys,numpy as np,collections
sys.path.insert(0,'data/fixtures/meshgen/acceptance')
from atlas_build import read_vtu
from g43_transition_quality import quality
P,A=read_vtu(sys.argv[1]); off=A['offsets'].astype(int); con=A['connectivity'].astype(int); ty=A['types']
diag=float(sys.argv[2]) if len(sys.argv)>2 else 1.0
start=np.concatenate([[0],off[:-1]])
cells=[con[s:e] for s,e in zip(start,off)]
tets=np.array([c for c,t in zip(cells,ty) if t==10])
tris=set(tuple(sorted(c)) for c,t in zip(cells,ty) if t==5)
d,ar=quality(P,tets)
onS=np.zeros(len(P),bool); onC=np.zeros(len(P),bool)
for c,t in zip(cells,ty):
    if t==5: onS[c]=True
    if t in (3,4): onC[c]=True
cls=lambda n: 'C' if onC[n] else ('S' if onS[n] else 'I')
bad=np.where(ar>10)[0]
C=collections.Counter(); ex={}
tol=2.5e-3*diag
for k in bad:
    t=tets[k]
    E=[(np.linalg.norm(P[t[i]]-P[t[j]]),t[i],t[j]) for i in range(4) for j in range(i+1,4)]
    E.sort()
    L0,a,b=E[0]; L5=E[-1][0]
    ntag=sum(tuple(sorted(t[list(f)])) in tris for f in ((1,2,3),(0,2,3),(0,1,3),(0,1,2)))
    # shape: needle if shortest edge << others; else sliver/cap
    ratio=L0/L5
    shape='needle' if ratio<0.1 else 'flat'
    key=(shape,ntag,''.join(sorted(cls(a)+cls(b))),''.join(sorted(cls(n) for n in t)), 'short<tol' if L0<tol else 'short>=tol')
    C[key]+=1
    ex.setdefault(key,(ar[k],P[t].mean(0)))
print(len(bad),'bad')
G=collections.Counter()
for k,v in C.items(): G[("hasC" if "C" in k[3] else "noC", k[0])]+=v
print(G)
for k,v in C.most_common(8): print(v,k,'eg AR %.1f at %s'%(ex[k][0],np.round(ex[k][1],5)))
