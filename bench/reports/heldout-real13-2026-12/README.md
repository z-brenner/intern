# Set 13, run once: party direction is inconclusive

Run on 2026-12-15 under `prereg.md` Addendum 1, which was committed with the set before any model
read it. Candidate D: party direction (PR 103, `5550beb`, `--party-direction`). Comparison C: main
`9d971e6` replaying the same recording. Every replay used `--review-level strict
--min-token-confidence 0.7`.

## Verdict

**Inconclusive.** D does no harm and changes no filed name at all, so it cannot do its job by the
margin the addendum set. Under the addendum PR 103 is not merged, its flag stays off, and it is not
tuned on this set.

| | Added names (really wrong, reversed) | Removed names | Reversed filings, C then D | Rule 3 | Outcome |
|---|---|---|---|---|---|
| D | 0 | 0 | 4 then 4 | 0 fewer (needs at least 2) | inconclusive |

Rules 1 and 2 hold trivially. With no flag, D's build replays identically to C on every document.

**Why D missed.** C's 4 reversed filings are all Barr Engineering invoices to the Bassett Creek
Watershed Management Commission (`real13-invoice-06`, `-07`, `-09`, `-10`), each filed "Invoice
from Bassett Creek Watershed Management Commission". The page opens with the Commission's address
block; Barr appears only in its logo, heading and footer. That is the inside-address pattern D
targets, but D recognises an inside address only when the salutation greets a person named in it
("Dear Councillor Stewart"), and an invoice has no salutation. The captions D targets (Kentucky
Attorney General decisions, Pensions Ombudsman determinations, Saskatchewan IPC reports) were all
held by C for other reasons, so D had nothing to change there.

**What D did change, on held names only** (they count for nothing under the rules, and are read by
hand here): two held names change direction, both toward the true sender.

- `real13-letter-27`, a CliftonLarsonAllen audit proposal to the Village of North Prairie: "from
  Village of North Prairie, Wisconsin" becomes "from CLIFTONLARSONALLEN LLP".
- `real13-notice-13`, a North Dakota DEQ notice about the City of West Fargo: "Document from City of
  West Fargo" becomes "Document from North Dakota Department of Environmental Quality".

## Today's engine, measured again

| C | Filed (right / minor / really wrong) | Really wrong | CP90 bound |
|---|---|---|---|
| All 213 read | 26 (9 / 16 / 1) | 3.8% | 14.2% |
| One-offs, 118 | 9 (4 / 4 / 1) | 11.1% | 36.8% |
| Series as units | 12 units, 1 wrong | 8.3% | 28.7% |

The one really wrong filing is `real13-report-18`, Lisle Library District's 2024 cash
disbursements journal, dated 2024-01-01 (the period's first day, a trap date gold forbids). Hand
reading agrees with the script.

This set files far less than sets 11 and 12 (26 of 213, against 39 of 257 on set 12): the gate held
every Kentucky AG decision, Pensions Ombudsman determination, Saskatchewan IPC report, Illinois
HFSRB letter and Central Hudson letter. Filed per series: CMS enforcement letters 7 of 13, Barr
invoices 4 of 7 read, E.D. La. orders 6 of 13, every other series 0. Of the 16 minor filings, 4 are
the reversed Barr invoices; 7 are CMS letters whose names omit the sender (CMS appears in the
description, not the filename).

## Documents not scored (33 of 246)

The runners could not fetch 26 and fetched 7 with different bytes; every engine's figures leave them
out alike:

- `wilmette_library_treasurer` (all 12, `real13-report-39` to `-50`): www.wilmettelibrary.info
  answered 403 to the runners.
- `fenwick_treasurer` (all 12, `real13-report-02` to `-13`): fenwickisland.delaware.gov timed out.
- `real13-invoice-01` to `-05` (the first five Barr invoices): bytes did not match their pins.
- `real13-order-19` (www.pharmacy.ca.gov) and `real13-report-01` (www.cslb.ca.gov): 403.
- `real13-report-17` and `real13-order-34`: bytes did not match their pins.

All 246 had matched their pins from a cloud container on 2026-12-14. Two whole series are lost, so
the set read is 213 documents with eight series.

## How it was run

- **Model and runtime:** Qwen3.5 9B Q4_K_M (SHA-256 `03b74727…`), pinned Linux runtime,
  `--no-repack`, 4 threads, token traces on.
- **Where:** `candidate-bench.yml`,
  [run 49618673138](https://github.com/z-brenner/intern/actions/runs/49618673138), on
  `claude/project-thread-dcqtq0` at `6342209`: `5550beb` merged with main after PR 104, plus the
  sample split into three parts of 82 in sample order. Runner CPUs differed (Xeon 6975P-C, EPYC
  9V45, Xeon 6973P-C), so timings do not compare. The branch was reset to main afterwards; the lab
  commits are kept outside the repository.
- **Recordings:** joined with `intern-bench merge-recordings`. SHA-256 of the merged recording
  (`merged.json` in `recording-9b-tokentrace.zip`): `b95d2692…`.
- **Judging:** `judge.py` (this directory) applies `review-levels-2026-11/policy/severity.py`, the
  prereg's reversed-filing definition and the addendum's rules. Every filed name that is not exactly
  right, every reversed filing and every name D changed was then read by hand against the gold
  notes; the hand reading agrees with the script on all of them.

### Reproducing

```sh
# $M: intern-bench built at 9d971e6; $X: built at 5550beb (party direction)
mkdir -p r13/empty && unzip -o bench/reports/heldout-real13-2026-12/recording-9b-tokentrace.zip -d r13
python3 -I scripts/realdocs-eval/fetch.py /tmp/f13 scripts/realdocs-eval/sample-heldout12.json  # writes gold.json
python3 -I -c "import json;g=json.load(open('/tmp/f13/gold.json'));r={d['id'] for d in json.load(open('r13/merged.json'))['documents']};g['documents']=[d for d in g['documents'] if d['id'] in r];json.dump(g,open('r13/gold.json','w'))"
cd r13 && R="--corpus empty --gold gold.json --replay merged.json --allow-stale --review-level strict --min-token-confidence 0.7"
$M run $R --output C.json; $X run $R --output Z.json; $X run $R --party-direction --output D.json
python3 -I ../bench/reports/heldout-real13-2026-12/judge.py ../scripts/realdocs-eval/sample-heldout12.json ../bench/reports/review-levels-2026-11/policy
```

## After this run

Set 13 is no longer blind. No later brief may describe its documents or results. PR 103 stays
unmerged with its flag off; it was not rejected, so a later test on a fresh set may name it again,
reported as made with these results in view.

The reversed filings here have the cause D targets (an addressee block read as a letterhead) but
not the cue D looks for (a salutation). Whether an addressee block can be told from a letterhead
without a salutation is a question for the next round, not something this set can answer.
