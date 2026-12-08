import json,sys,collections
sys.path.insert(0,'/home/user/intern/bench/reports/review-levels-2026-11/policy'); import severity as S
SETS=[f'real{i}' for i in range(1,12)]
def load(d):
    out={}
    for s in SETS:
        G={x['id']:x for x in json.load(open(f'/tmp/w/gold/{s}.json'))['documents']}
        for r in json.load(open(f'{d}/{s}.json'))['records']:
            r['_gold']=G[r['id']]['gold']; sev,why=S.classify(r)
            out[r['id']]=dict(set=s,ready=r['readiness']=='ready',sev=sev,why=why,fn=r['filename'],reasons=r.get('review_reasons'),basis=(r.get('relation') or {}).get('basis'))
    return out
def summ(D,label):
    print(label)
    tot=collections.Counter()
    for s in SETS:
        c=collections.Counter(v['sev'] for v in D.values() if v['set']==s and v['ready'])
        tot+=c
        print(f"  {s}: filed {sum(c.values())} ({c['right']}/{c['minor']}/{c['wrong']})")
    print(f"  ALL: filed {sum(tot.values())} ({tot['right']}/{tot['minor']}/{tot['wrong']})")
if __name__=='__main__':
    A=load(sys.argv[1]); summ(A,sys.argv[1])
    if len(sys.argv)>2:
        B=load(sys.argv[2]); summ(B,sys.argv[2])
        for i in A:
            if A[i]['ready']!=B[i]['ready'] or A[i]['fn']!=B[i]['fn']:
                print(i, A[i]['sev'],'R' if A[i]['ready'] else 'H',A[i]['fn'],'->',B[i]['sev'],'R' if B[i]['ready'] else 'H',B[i]['fn'], B[i]['reasons'])
    else:
        for i,v in A.items():
            if v['ready'] and v['sev']=='wrong': print('WRONG',i,v['fn'],v['basis'],v['why'])
