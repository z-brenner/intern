import json,sys,collections,re
sys.path.insert(0,'/home/user/intern/bench/reports/review-levels-2026-11/policy'); import severity as S
SETS=[f'real{i}' for i in range(1,13)]
def gold_sender(g):
    # parties the gold says the doc is from: from gold filenames "from X"
    out=set()
    for f in [g.get('filename')]+list(g.get('acceptable_filenames') or []):
        if f and ' from ' in f: out.add(S.norm(f.split(' from ',1)[1].rsplit('.',1)[0]))
    return out
def reversed_dir(r,g):
    fn=r['filename'] or ''
    if ' from ' not in fn: return False
    x=S.norm(fn.split(' from ',1)[1].rsplit('.',1)[0])
    gfs=[S.norm(f) for f in r.get('gold_filenames') or []]
    if any(x in f.split(' from ',1)[1] for f in gfs if ' from ' in f): return False
    # x appears in gold names as to/for party
    return any((' to '+x) in f or (' for '+x) in f or (x in f) for f in gfs)
def load(d):
    out={}
    for s in SETS:
        G={x['id']:x for x in json.load(open(f'/tmp/w/gold/{s}.json'))['documents']}
        for r in json.load(open(f'{d}/{s}.json'))['records']:
            r['_gold']=G[r['id']]['gold']; sev,why=S.classify(r)
            out[r['id']]=dict(set=s,ready=r['readiness']=='ready',sev=sev,why=why,fn=r['filename'],reasons=r.get('review_reasons'),rev=reversed_dir(r,G[r['id']]['gold']) and sev!='right')
    return out
def summ(D,label):
    print(label); tot=collections.Counter(); rv=0
    for s in SETS:
        c=collections.Counter(v['sev'] for v in D.values() if v['set']==s and v['ready']); tot+=c
        r=sum(1 for v in D.values() if v['set']==s and v['ready'] and v['rev']); rv+=r
        print(f"  {s}: filed {sum(c.values())} ({c['right']}/{c['minor']}/{c['wrong']}) reversed {r}")
    print(f"  ALL: filed {sum(tot.values())} ({tot['right']}/{tot['minor']}/{tot['wrong']}) reversed {rv}")
if __name__=='__main__':
    A=load(sys.argv[1]); summ(A,sys.argv[1])
    if len(sys.argv)>2:
        B=load(sys.argv[2]); summ(B,sys.argv[2])
        for i in A:
            if A[i]['ready']!=B[i]['ready'] or A[i]['fn']!=B[i]['fn']:
                print(i, A[i]['sev'],'R' if A[i]['ready'] else 'H',A[i]['fn'],'->',B[i]['sev'],'R' if B[i]['ready'] else 'H',B[i]['fn'], B[i]['reasons'])
    else:
        for i,v in A.items():
            if v['ready'] and v['rev']: print('REV',i,v['fn'])
