"""Real set 13, Addendum 1: judge party direction (D) against main's replay (C) by what it changes.
Reads, from the working directory: gold.json (the sample's gold, documents read), C.json (main's
replay), Z.json (D's build, no flag) and D.json (--party-direction), all intern-bench reports.
Usage: python3 -I judge.py SAMPLE.json SEVERITY_DIR"""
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
SER={}
for k,v in sample['series'].items():
    for i in v['documents']: SER[i]=k
RECEIVING={'recipient','addressee','subject','respondent','customer','client','tenant','buyer','licensee','borrower','employee','other'}
def sender_of(fn):
    fn=(fn or '').rsplit('.',1)[0]
    if ' from ' not in fn: return None
    x=fn.split(' from ',1)[1]
    for sep in (' to ',' for ',' with '):
        x=x.split(sep,1)[0]
    return x.strip()
def is_reversed(fn,g):
    x=sender_of(fn)
    if not x: return False
    sets=[{'parties':g['parties'],'relation':g['party_relation']}]+list(g.get('acceptable_party_sets') or [])
    if any(st.get('relation') in ('from','none') and any(S.party_match(x,p) for p in st['parties']) for st in sets): return False
    recv=[pr['name'] for pr in g.get('party_roles') or [] if pr.get('role') in RECEIVING]
    recv+=[p for st in sets if st.get('relation') in ('to','for','with') for p in st['parties']]
    return any(S.party_match(x,p) for p in recv)
def load(p):
    out={}
    for r in json.load(open(p))['records']:
        if r['id'] not in G: continue
        r['_gold']=G[r['id']]['gold']; sev,why=S.classify(r)
        out[r['id']]=dict(ready=r['readiness']=='ready',sev=sev,why=why,fn=r['filename'],rev=is_reversed(r['filename'],G[r['id']]['gold']),reasons=r.get('review_reasons'))
    return out
E={k:load(k+'.json') for k in ('C','Z','D')}
ids=[i for i in G if all(i in E[k] for k in E)]
not_scored=[d['id'] for d in sample['documents'] if d['id'] not in ids]
one=[i for i in ids if i not in SER]; ser=[i for i in ids if i in SER]
out={'scored':len(ids),'not_scored':not_scored}
def absolute(D):
    res={}
    for lab,L in (('all',ids),('one-offs',one),('series',ser)):
        f=[i for i in L if D[i]['ready']]; c=collections.Counter(D[i]['sev'] for i in f); h=collections.Counter(D[i]['sev'] for i in L if not D[i]['ready'])
        res[lab]=dict(filed=len(f),right=c['right'],minor=c['minor'],wrong=c['wrong'],reversed=sum(D[i]['rev'] for i in f),share=round(c['wrong']/len(f)*100,1) if f else 0,cp90=round(ub(c['wrong'],len(f))*100,1),held=dict(h))
    units=collections.defaultdict(list)
    for i in ids:
        if D[i]['ready']: units[SER.get(i,i)].append(D[i]['sev'])
    w=sum('wrong' in v for v in units.values())
    res['series_as_units']=dict(units=len(units),wrong=w,share=round(w/len(units)*100,1) if units else 0,cp90=round(ub(w,len(units))*100,1))
    res['wrong_filed']=[(i,D[i]['fn']) for i in ids if D[i]['ready'] and D[i]['sev']=='wrong']
    res['reversed_filed']=[(i,D[i]['sev'],D[i]['fn']) for i in ids if D[i]['ready'] and D[i]['rev']]
    res['by_series']={k:sum(D[i]['ready'] for i in ser if SER[i]==k) for k in sample['series']}
    return res
for k in E: out['absolute_'+k]=absolute(E[k])
C,X=E['C'],E['D']
out['Z_differs_from_C']=[i for i in ids if (E['Z'][i]['ready'],E['Z'][i]['fn'])!=(C[i]['ready'],C[i]['fn'])]
added=[i for i in ids if X[i]['ready'] and (not C[i]['ready'] or X[i]['fn']!=C[i]['fn'])]
removed=[i for i in ids if C[i]['ready'] and not X[i]['ready']]
ca=collections.Counter(X[i]['sev'] for i in added); cr=collections.Counter(C[i]['sev'] for i in removed)
added_rev=sum(X[i]['rev'] for i in added)
removed_target=sum(1 for i in removed if C[i]['rev'] or C[i]['sev']=='wrong')
r1=ca['wrong']<=int(0.10*len(added)) and added_rev==0
r2=cr['right']<=5 and (not removed or removed_target>=cr['right'])
crev=sum(C[i]['ready'] and C[i]['rev'] for i in ids); xrev=sum(X[i]['ready'] and X[i]['rev'] for i in ids)
r3=crev-xrev>=2
out['verdict']=dict(added=len(added),added_sev=dict(ca),added_reversed=added_rev,added_cp90=round(ub(ca['wrong'],len(added))*100,1),
    removed=len(removed),removed_sev=dict(cr),removed_reversed_or_wrong=removed_target,reversed_C=crev,reversed_D=xrev,
    rule1=r1,rule2=r2,rule3=r3,outcome='REJECTED' if not(r1 and r2) else ('PASS' if r3 else 'INCONCLUSIVE'),
    added_docs=[(i,X[i]['sev'],'rev' if X[i]['rev'] else '','held by C' if not C[i]['ready'] else 'renamed from: '+C[i]['fn'],X[i]['fn']) for i in added],
    removed_docs=[(i,C[i]['sev'],'rev' if C[i]['rev'] else '',C[i]['fn'],X[i]['reasons']) for i in removed],
    changed_held=[(i,C[i]['fn'],'->',X[i]['fn'],X[i]['sev']) for i in ids if not C[i]['ready'] and not X[i]['ready'] and C[i]['fn']!=X[i]['fn']])
out['filed_not_right']={k:[(i,E[k][i]['sev'],'rev' if E[k][i]['rev'] else '',E[k][i]['fn'],E[k][i]['why']) for i in ids if E[k][i]['ready'] and E[k][i]['sev']!='right'] for k in E}
json.dump(out,open('judged.json','w'),indent=1,default=str)
for k in ('C','D'):
    a=out['absolute_'+k]; print(k,'all',a['all'],'| one-offs',a['one-offs'],'| units',a['series_as_units'])
v=out['verdict']; print({x:v[x] for x in v if not x.endswith('docs') and x!='changed_held'})
for x in ('added_docs','removed_docs','changed_held'):
    print(x); [print('  ',*y) for y in v[x]]
print('Z differs',out['Z_differs_from_C'],'not scored',len(not_scored))
