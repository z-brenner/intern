import json,sys,collections
sys.path.insert(0,'bench/reports/review-levels-2026-11/policy'); import severity as S
from math import comb
def ub(k,n,a=0.10):
    if n==0: return 1.0
    lo,hi=0.0,1.0
    for _ in range(60):
        m=(lo+hi)/2; c=sum(comb(n,i)*m**i*(1-m)**(n-i) for i in range(k+1))
        lo,hi=(m,hi) if c>a else (lo,m)
    return hi
G={d['id']:d for d in json.load(open('gold267.json'))['documents']}
SER={}
for k,v in json.load(open('scripts/realdocs-eval/sample-heldout10.json'))['series'].items():
    for i in v['documents']: SER[i]=k
POS={}
for k,v in json.load(open('scripts/realdocs-eval/sample-heldout10.json'))['series'].items():
    for n,i in enumerate(v['documents']): POS[i]=n
def load(p):
    out={}
    for r in json.load(open(p))['records']:
        r['_gold']=G[r['id']]['gold']; sev,why=S.classify(r)
        out[r['id']]=dict(ready=r['readiness']=='ready',sev=sev,why=why,fn=r['filename'],sm=r.get('sender_memory'),tc=r.get('token_confidence'))
    return out
B=load('base.json');C=load('cand.json')
def summ(D,ids=None,label=''):
    ids=ids or D.keys()
    f=[i for i in ids if D[i]['ready']]; h=[i for i in ids if not D[i]['ready']]
    c=lambda L:collections.Counter(D[i]['sev'] for i in L)
    cf=c(f);w=cf['wrong']
    return f"{label}: filed {len(f)} (right {cf['right']} / minor {cf['minor']} / really wrong {w}) share {w/len(f)*100 if f else 0:.1f}% CP90 {ub(w,len(f))*100:.1f}% | held {len(h)} {dict(c(h))}"
allids=list(G);one=[i for i in allids if i not in SER];ser=[i for i in allids if i in SER]
for D,n in ((B,'comparison'),(C,'candidate')):
    print(summ(D,allids,n+' all'));print(summ(D,one,n+' one-offs'));print(summ(D,ser,n+' series'))
extra=[i for i in allids if C[i]['ready'] and not B[i]['ready']]
lost=[i for i in allids if B[i]['ready'] and not C[i]['ready']]
ce=collections.Counter(C[i]['sev'] for i in extra)
print('extra',len(extra),dict(ce),'CP90',ub(ce['wrong'],len(extra)),'lost',lost)
# series as units
for D,n in ((B,'comparison'),(C,'candidate')):
    units=collections.defaultdict(list)
    for i in allids:
        if D[i]['ready']: units[SER.get(i,i)].append(D[i]['sev'])
    w=sum('wrong' in v for v in units.values()); print(n,'units filed',len(units),'wrong units',w, f'{w/len(units)*100 if units else 0:.1f}%')
print('right filed delta',sum(C[i]['ready'] and C[i]['sev']=='right' for i in allids)-sum(B[i]['ready'] and B[i]['sev']=='right' for i in allids))
# position
for D,n in ((B,'comparison'),(C,'candidate')):
    f3=[i for i in ser if POS[i]<3];r=[i for i in ser if POS[i]>=3]
    print(n,'series first3 filed',sum(D[i]['ready'] for i in f3),'/',len(f3),'rest filed',sum(D[i]['ready'] for i in r),'/',len(r))
bys=collections.defaultdict(lambda:[0,0])
for i in ser: bys[SER[i]][0]+=B[i]['ready']; bys[SER[i]][1]+=C[i]['ready']
print(dict(bys))
json.dump({'B':B,'C':C,'extra':extra,'lost':lost},open('judged.json','w'),indent=1)
print('FILED NOT RIGHT (candidate):')
for i in allids:
    if C[i]['ready'] and C[i]['sev']!='right': print(' ',i,C[i]['sev'],'base-ready' if B[i]['ready'] else 'EXTRA',C[i]['fn'],'|',C[i]['why'])
