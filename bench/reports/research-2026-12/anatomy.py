"""Where set 11's wrong names go wrong, and whether a calibrator ranks them better.

Development analysis of a set that has been seen (see heldout-real11-2026-12).
Reads only the committed recording and the sample's gold; writes no document text.

Run from the repository root, after building intern-bench (`cargo build --locked
-p intern-bench --release`):

    W=$(mktemp -d)
    unzip -o -q bench/reports/heldout-real11-2026-12/recording-9b-tokentrace.zip -d $W
    python3 -I -c "import json,sys;s=json.load(open('scripts/realdocs-eval/sample-heldout10.json'));json.dump({'schema_version':1,'suite':'realdocs','notice':s['notice'],'documents':[{k:v for k,v in d.items() if k!='source'} for d in s['documents'] if d['id'] not in ('real11-memo-05','real11-notice-37')]},open(sys.argv[1],'w'))" $W/gold267.json
    mkdir -p $W/empty
    target/release/intern-bench run --corpus $W/empty --gold $W/gold267.json --replay $W/merged.json \
      --allow-stale --review-level strict --min-token-confidence 0.7 --output $W/base.json --markdown $W/base.md
    python3 bench/reports/research-2026-12/anatomy.py $W      # needs numpy and scikit-learn

The calibrator part is five-fold cross-validation grouped by sender series, so no
series is split across training and test. It is one set of 253 scored names: an
existence check for the signal, not a gate to ship.
"""

import collections
import json
import re
import sys

W = sys.argv[1]
records = json.load(open(f"{W}/base.json"))["records"]
recording = {d["id"]: d for d in json.load(open(f"{W}/merged.json"))["documents"]}
series = {}
for key, value in json.load(open("scripts/realdocs-eval/sample-heldout10.json"))["series"].items():
    for doc in value["documents"]:
        series[doc] = key


def score(r, k):
    return r["scores"].get(k)


def norm(text):
    return re.sub(r"[^a-z0-9]", "", text.lower())


def word(name):
    m = re.search(r" (from|to|for|between|with) ", name or "")
    return m.group(1) if m else None


def page_text(doc_id):
    pages = (recording[doc_id]["extraction"].get("source") or {}).get("pages", [])
    return pages, " ".join(p.get("text", "") for p in pages)


scored = [r for r in records if score(r, "filename_correct") is not None]
wrong = [r for r in scored if not score(r, "filename_correct")]
print(f"names scored {len(scored)}, right {len(scored) - len(wrong)}, wrong {len(wrong)}")

facts = ("type_correct", "date_correct", "parties_correct", "relation_correct")
combos = collections.Counter(tuple(k[:-8] for k in facts if score(r, k) is False) for r in wrong)
print("\nwrong names by the facts that are wrong:")
for combo, n in combos.most_common():
    print(f"  {n:3d}  {', '.join(combo) or '(only wording)'}")
print(f"  relation wrong in {sum(1 for r in wrong if score(r, 'relation_correct') is False)} of {len(wrong)}")

print("\njoining word, gold (first accepted name) and engine, over all scored names:")
print("  gold  ", collections.Counter(word((r["gold_filenames"] or [""])[0]) for r in scored).most_common())
print("  engine", collections.Counter(word(r["filename"]) for r in scored).most_common())

# Wrong names whose gold is "from" an issuer: is that issuer anywhere the engine could take it from?
buckets = collections.Counter()
by_series = collections.Counter()
for r in wrong:
    m = re.search(r" from (.+)\.\w+$", (r["gold_filenames"] or [""])[0])
    if not m:
        continue
    issuer = norm(m.group(1))
    cast = [norm(p["name"]) for p in (r.get("relation") or {}).get("parties") or []]
    if any(issuer in n or n in issuer for n in cast if n):
        buckets["issuer in the cast (the name is wrong elsewhere, or leads with another party)"] += 1
        continue
    pages, text = page_text(r["id"])
    if issuer in norm(text):
        buckets["issuer written in the text, not in the cast"] += 1
        continue
    first = pages[0] if pages else {}
    layout = first.get("layout") or {}
    tops = [b["bbox"][1] for b in layout.get("blocks", []) if b.get("bbox")]
    image_band = (
        first.get("origin") == "native"
        and (layout.get("signals") or {}).get("image_coverage", 0) >= 10
        and tops
        and min(tops) / (layout.get("height") or 1) > 0.10
    )
    if first.get("origin") != "native":
        kind = "issuer never written in the text: page 1 read by OCR"
    elif image_band:
        kind = "issuer never written in the text: picture above page 1's first text"
    else:
        kind = "issuer never written in the text as the gold names it"
    buckets[kind] += 1
    by_series[series.get(r["id"], "one-off")] += 1
print("\nwrong names whose gold reads 'from <issuer>':")
for k, n in buckets.most_common():
    print(f"  {n:3d}  {k}")
print("  never written, by series:", by_series.most_common())

# Calibrator: does a small model over signals ATLAS already has rank right names better
# than the least-token probability the gate uses?
try:
    import numpy as np
    from sklearn.ensemble import HistGradientBoostingClassifier
    from sklearn.linear_model import LogisticRegression
    from sklearn.metrics import roc_auc_score
    from sklearn.model_selection import GroupKFold
except ImportError:
    sys.exit("\n(numpy and scikit-learn are needed for the calibrator part)")


def code(reason):
    return reason if isinstance(reason, str) else reason.get("code", str(reason))


reasons = sorted({code(x) for r in scored for x in r.get("review_reasons") or []})
classes = sorted({(r.get("relation") or {}).get("document_class") or "none" for r in scored})


def features(r):
    tc = r.get("token_confidence") or {}
    trace = recording[r["id"]]["exchanges"][0].get("token_trace") or []
    ps = [t["p"] for t in trace] or [1.0]
    have = {code(x) for x in r.get("review_reasons") or []}
    cls = (r.get("relation") or {}).get("document_class") or "none"
    row = [tc.get("min") or 1.0, tc.get("mean") or 1.0, min(ps), float(np.percentile(ps, 10)),
           float(np.log1p(r.get("pages") or 1))]
    return row + [x in have for x in reasons] + [cls == c for c in classes]


X = np.array([features(r) for r in scored], float)
y = np.array([bool(score(r, "filename_correct")) for r in scored])
groups = np.array([series.get(r["id"], r["id"]) for r in scored])
print(f"\ncalibrator: {len(y)} names, {int(y.sum())} right, {X.shape[1]} features")
print(f"  AUROC, least date/party token probability (today's gate): {roc_auc_score(y, X[:, 0]):.3f}")
for name, model in (("logistic", LogisticRegression(max_iter=2000, C=0.5)),
                    ("boosted trees", HistGradientBoostingClassifier(max_depth=3, learning_rate=0.05, max_iter=200))):
    p = np.zeros(len(y))
    for train, test in GroupKFold(5).split(X, y, groups):
        model.fit(X[train], y[train])
        p[test] = model.predict_proba(X[test])[:, 1]
    print(f"  AUROC, {name}, 5 folds grouped by series: {roc_auc_score(y, p):.3f}")
    for k in (27, 50, 80):
        mine = int((~y[np.argsort(-p)[:k]]).sum())
        gate = int((~y[np.argsort(-X[:, 0])[:k]]).sum())
        print(f"    the {k} most confident: not exactly right {mine} (calibrator) against {gate} (least token)")
