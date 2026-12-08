# Set 12, run once: no candidate passes or fails

Run on 2026-12-08 under `prereg.md` Addendum 1, which was committed with the
set before any model read it. Candidates: A, party identity (PR 99,
`336c2fd`); B, sender memory (PR 97, `2147bab9`); AB, both together. The
comparison, C, is main `5d0a266` replaying the same recording. Every replay
used `--review-level strict --min-token-confidence 0.7`.

## Verdict

**All three results are inconclusive.** None of them breaks a safety rule,
and none of them does its job by the margin the addendum set. So under the
addendum neither PR is merged, both flags stay off, and neither is tuned on
this set.

| | Added names (really wrong) | Removed names (right / minor / wrong) | Rule 3 | Outcome |
|---|---|---|---|---|
| A | 0 | 1 (0 / 1 / 0) | 0 fewer really wrong (needs at least 1) | inconclusive |
| B | 3 (0), all right | 0 | 3 more right (needs at least 10) | inconclusive |
| AB | 3 (0), all right | 1 (0 / 1 / 0) | 0 fewer wrong and 3 more right | inconclusive |

Rules 1 and 2 hold for all three. With no flag, the combined build's replay
matches C on every document.

## Today's engine, measured again

| C | Filed (right / minor / really wrong) | Really wrong | CP90 bound |
|---|---|---|---|
| All 257 read | 39 (21 / 14 / 4) | 10.3% | 19.5% |
| One-offs, 142 | 20 (8 / 9 / 3) | 15.0% | 30.4% |
| Series as units | 25 units, 4 wrong | 16.0% | 29.5% |

On a second fresh set, today's engine breaks the 10% limit again, and the
one-offs are where it breaks it. A, B and AB file the same 4 really wrong
names. The 4, each checked by reading the name against the document (hand
reading agrees with the script on all of them):

- `real12-letter-24`: "Audit from Clunderwen Community Council". This is an
  Audit Wales FOI reply, and the community council it names is the subject
  of the request.
- `real12-contract-17`: dated 2024-12-05, the federal award date printed in
  the agreement, not when the agreement was signed. The name also carries
  OCR garbage ("SU6REC1PIENT", "CHY").
- `real12-letter-41`: "Llc's Report for Public Service Commission of South
  Carolina". The sender, Duke Energy Progress, is lost, and the type is a
  fragment.
- `real12-letter-51`: "Statement from General Fund". This is the Alabama PSC
  President's statement; "General Fund" is a line in it.

None of these is one of the patterns party identity targets: an address
unit, a body named only by its kind, a party named by elimination, or an
invoice head-of-page issuer. So A had nothing to catch on this set. The one
name A held, `real12-notice-02` ("... for Town Council"), is the kind-alone
pattern. The script scores it minor because gold marks the document
needs_review and gives it no date. Set 11 judged a similar name ("from City
Council") really wrong. Had it counted as really wrong here, A would have
passed rule 3. The addendum says the reading less favourable to the
candidate decides, so it stays minor.

**A further finding the severity scale scores as minor:** 6 of C's 14 minor
filings name the recipient or respondent as the sender:

- four British Columbia privacy-commissioner orders, filed "from" the public
  body they order (for example, "Order from City of Vancouver");
- an Ombudsman letter filed "from Swansea Council";
- a county's lease notice filed "from" the tenant.

Earlier sets scored a reversed direction as minor, and so does this report.
It is the largest group of not-quite-right filings here.

## Sender memory on the series

B filed 22 series documents against C's 19, all 3 additions right
(`real12-letter-20`, an Ombudsman letter that recalled 1 earlier
confirmation; `real12-letter-46` and `-47`, Duke cover letters that recalled
3 each). Filed per series, C then B: Westminster check registers 11 and 11;
OIPC orders 4 and 4; Duke letters 2 and 4; Ombudsman letters 1 and 2;
Arkansas orders 1 and 1; BIS, Garrett & Tully, Wisconsin DHS, Woodland and
Chester 0 and 0. The first three of each series filed 6 of 30 both times;
the rest filed 13 of 85 against 16 of 85. On set 11 memory added 21. Here
most series were held by doubts it does not lift (B never recalls a
confirmation where the reading disagrees with it), or were already filed.

## How it was run

- **Model and runtime:** Qwen3.5 9B Q4_K_M (SHA-256 `03b74727…`), pinned
  Linux runtime, `--no-repack`, 4 threads, token traces on.
- **Where:** `candidate-bench.yml`,
  [run 48145622600](https://github.com/z-brenner/intern/actions/runs/48145622600),
  on `claude/project-thread-faoea9` at `0f8609a`. That commit is `55e533a` (A
  with B merged in) plus main after PR 100, plus the sample split into three
  parts of 86, 86 and 86 in sample order. The three runners had different
  CPUs (Xeon 6975P-C, EPYC 7763, EPYC 9V74), so timings do not compare. The
  branch was reset to main afterwards; the lab commits are kept outside the
  repository.
- **Recordings:** joined with `intern-bench merge-recordings`. SHA-256 of
  the merged recording, `recording-9b-tokentrace.zip`: `9584d8f9…`.
- **Not fetched:** `real12-minutes-10` (docs.gato.txst.edu, a one-off) did
  not fetch on the runner. 257 documents are scored.
- **Judging:** `judge.py` (this directory) applies
  `review-levels-2026-11/policy/severity.py` and the addendum's rules. Every
  added, removed and not-exactly-right filed name was then read by hand
  against the gold notes.

### Reproducing

```sh
# $M: intern-bench built at 5d0a266; $X: built at 55e533a (party identity + sender memory)
mkdir -p r12/empty && unzip -o bench/reports/heldout-real12-2026-12/recording-9b-tokentrace.zip -d r12
python3 -I -c "import json;s=json.load(open('scripts/realdocs-eval/sample-heldout11.json'));json.dump({'schema_version':1,'suite':'realdocs','notice':s['notice'],'documents':[{k:v for k,v in d.items() if k!='source'} for d in s['documents'] if d['id']!='real12-minutes-10']},open('r12/gold.json','w'))"
cd r12 && R="--corpus empty --gold gold.json --replay merged.json --allow-stale --review-level strict --min-token-confidence 0.7"
$M run $R --output C.json; $X run $R --output Z.json; $X run $R --party-identity --output A.json
$X run $R --sender-memory --output B.json; $X run $R --party-identity --sender-memory --output AB.json
python3 ../bench/reports/heldout-real12-2026-12/judge.py ../scripts/realdocs-eval/sample-heldout11.json ../bench/reports/review-levels-2026-11/policy
```

## After this run

Set 12 is no longer blind. No later brief may describe its documents or
results. PR 99 and PR 97 stay unmerged with their flags off. Neither was
rejected, so a later test on a fresh set may name them again. That test
would be reported as made with these results in view.

Two sets in a row put today's engine above the 10% limit on one-offs. The
causes differ between them, so no single rule fixed them. Hand-picked fixes
for named failures have now been tested twice with little to show. The next
step is a structural one, not a fifth rule.
