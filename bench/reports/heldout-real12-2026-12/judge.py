"""Real set 12, Addendum 1: judge A, B and AB against C by what each changes.
Reads, from the working directory: gold.json (the sample's gold, documents read), C.json (main's
replay), Z.json (combined build, no flag), A.json, B.json, AB.json (intern-bench reports).
Run from the repository root's parent layout: python3 judge.py SAMPLE.json SEVERITY_DIR"""
import json,sys,collections
from math import comb
sample=json.load(open(sys.argv[1])); sys.path.insert(0,sys.argv[2]); import severity as S
def ub(k,n,a=0.10):
    if n==0: return 1.0
    lo,hi=0.0,1.0
    for _ in range(60):
        m=(lo+hi)/2; c=sum(comb(n,i)*m**i*(1-m)**(n-i) for i in range(k+1))
        lo,hi=(m,hi) if c>a else (lo,m)
    return hi
G={d['id']:d for d in json.load(open('gold.json'))['documents']}
SER={};POS={}
for k,v in sample['series'].items():
    for n,i in enumerate(v['documents']): SER[i]=k;POS[i]=n
def load(p):
    out={}
    for r in json.load(open(p))['records']:
        if r['id'] not in G: continue
        r['_gold']=G[r['id']]['gold']; sev,why=S.classify(r)
        out[r['id']]=dict(ready=r['readiness']=='ready',sev=sev,why=why,fn=r['filename'],sm=r.get('sender_memory'),flags=r.get('flags') or r.get('reasons'))
    return out
E={k:load(k+'.json') for k in ('C','Z','A','B','AB')}
ids=[i for i in G if all(i in E[k] for k in E)]
missing=[i for i in G if i not in ids]
one=[i for i in ids if i not in SER]; ser=[i for i in ids if i in SER]
out={'scored':len(ids),'not_scored':missing}
def absolute(D):
    res={}
    for lab,L in (('all',ids),('one-offs',one),('series',ser)):
        f=[i for i in L if D[i]['ready']]; c=collections.Counter(D[i]['sev'] for i in f); h=collections.Counter(D[i]['sev'] for i in L if not D[i]['ready'])
        res[lab]=dict(filed=len(f),right=c['right'],minor=c['minor'],wrong=c['wrong'],share=round(c['wrong']/len(f)*100,1) if f else 0,cp90=round(ub(c['wrong'],len(f))*100,1),held=dict(h))
    units=collections.defaultdict(list)
    for i in ids:
        if D[i]['ready']: units[SER.get(i,i)].append(D[i]['sev'])
    w=sum('wrong' in v for v in units.values())
    res['series_as_units']=dict(units=len(units),wrong=w,share=round(w/len(units)*100,1) if units else 0,cp90=round(ub(w,len(units))*100,1))
    res['wrong_filed']=[(i,D[i]['fn']) for i in ids if D[i]['ready'] and D[i]['sev']=='wrong']
    res['series_position']={'first3':sum(D[i]['ready'] for i in ser if POS[i]<3),'rest':sum(D[i]['ready'] for i in ser if POS[i]>=3),'n_first3':sum(POS[i]<3 for i in ser),'n_rest':sum(POS[i]>=3 for i in ser)}
    res['by_series']={k:sum(D[i]['ready'] for i in ser if SER[i]==k) for k in sample['series']}
    return res
for k in E: out['absolute_'+k]=absolute(E[k])
C=E['C']
out['Z_differs_from_C']=[i for i in ids if (E['Z'][i]['ready'],E['Z'][i]['fn'])!=(C[i]['ready'],C[i]['fn'])]
verdict={}
for k in ('A','B','AB'):
    X=E[k]
    added=[i for i in ids if X[i]['ready'] and (not C[i]['ready'] or X[i]['fn']!=C[i]['fn'])]
    removed=[i for i in ids if C[i]['ready'] and not X[i]['ready']]
    ca=collections.Counter(X[i]['sev'] for i in added); cr=collections.Counter(C[i]['sev'] for i in removed)
    r1=ca['wrong']<=int(0.10*len(added))
    r2=cr['right']<=5 and (not removed or cr['wrong']>=cr['right'])
    dwrong=sum(C[i]['ready'] and C[i]['sev']=='wrong' for i in ids)-sum(X[i]['ready'] and X[i]['sev']=='wrong' for i in ids)
    dright=sum(X[i]['ready'] and X[i]['sev']=='right' for i in ids)-sum(C[i]['ready'] and C[i]['sev']=='right' for i in ids)
    r3={'A':dwrong>=1,'B':dright>=10,'AB':dwrong>=1 and dright>=10}[k]
    verdict[k]=dict(added=len(added),added_sev=dict(ca),added_cp90=round(ub(ca['wrong'],len(added))*100,1),removed=len(removed),removed_sev=dict(cr),
        fewer_wrong=dwrong,more_right=dright,rule1=r1,rule2=r2,rule3=r3,
        outcome='REJECTED' if not(r1 and r2) else ('PASS' if r3 else 'INCONCLUSIVE'),
        added_docs=[(i,X[i]['sev'],'held by C' if not C[i]['ready'] else 'renamed: '+C[i]['fn'],X[i]['fn'],X[i]['sm']) for i in added],
        removed_docs=[(i,C[i]['sev'],C[i]['fn']) for i in removed])
out['verdict']=verdict
out['merge']={'PR99':verdict['A']['outcome']=='PASS','PR97':verdict['B']['outcome']=='PASS' and verdict['AB']['rule1'] and verdict['AB']['rule2']}
out['filed_not_right']={k:[(i,E[k][i]['sev'],E[k][i]['fn'],E[k][i]['why']) for i in ids if E[k][i]['ready'] and E[k][i]['sev']!='right'] for k in E}
json.dump(out,open('judged.json','w'),indent=1,default=str)
for k in ('C','A','B','AB'):
    a=out['absolute_'+k]; print(k,'all',a['all'],'| one-offs',a['one-offs'],'| units',a['series_as_units'])
for k,v in verdict.items(): print(k,{x:v[x] for x in ('added','added_sev','removed','removed_sev','fewer_wrong','more_right','rule1','rule2','rule3','outcome')})
print('merge',out['merge'],'Z differs',out['Z_differs_from_C'],'not scored',missing)
