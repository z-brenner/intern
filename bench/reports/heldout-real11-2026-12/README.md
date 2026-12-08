# Set 11, run once: sender memory is rejected by the rule as written

Run on 2026-12-08 under `prereg.md` Addendum 1 (commit `0b8e1872`, before
the run). Candidate: sender memory at `2147bab9` (PR 97). Comparison: the
same recording replayed without `--sender-memory`. Both at
`--review-level strict --min-token-confidence 0.7`.

## Verdict

**Rejected.** Rule 2 fails, so under the addendum the candidate is withdrawn
and is not tuned on this set. Rule 3 also fails.

| Rule | Needs | Result | |
|---|---|---|---|
| 1. Extra filings really wrong | <= 10% | 0 of 21 (0%; CP90 bound 10.4%) | pass |
| 2a. All filings really wrong | <= 10% | 3 of 48 (6.2%) | pass |
| 2b. One-off filings really wrong | <= 10% | 3 of 18 (16.7%) | **fail** |
| 2c. Series counted as units | <= 10% | 3 of 24 units (12.5%) | **fail** |
| 3. CP90 bound on 2a | < 10% | 13.4% | **fail** |
| 4. More right names filed | >= +10 | +20 | pass |

**Read this with the next paragraph.** Every filing that broke rule 2 is
one that today's engine also files. Sender memory changed nothing on the
one-offs: 18 filed, the same 18, with the same 3 really wrong. Its 21 extra
filings are all in series, and none of them is really wrong (20 right, 1
minor). Nothing that the comparison files is held by the candidate. So rule
2 failed because of the comparison engine's own filings, not because of
anything sender memory did. The rule was written as an absolute rate on
everything filed. It should have been written about the candidate's change.
That is a fault in the addendum, which was written before the run, and it
is not corrected after the result. The verdict stands as written.

## What the run also shows

**Today's engine breaks the 10% bar on its own.** With the comparison
engine, 3 of 27 filed names are really wrong (11.1%, CP90 23.1%). On the
one-offs alone it is 3 of 18 (16.7%, CP90 33.4%). This is the first held-out
set large enough to say so with any confidence. The three are:

- `real11-report-04`: a check register named for the bank in its header,
  not the city.
- `real11-report-05`: a vouchers report named "City Council", with no city.
- `real11-letter-31`: a state agency's letter named for the recipient
  division.

Hand reading agreed with the script on all three. None of the 12 minor
filings read as really wrong.

| | Comparison: filed (right / minor / wrong), held | Sender memory |
|---|---|---|
| All 267 read | 27 (13 / 11 / 3), 240 | 48 (33 / 12 / 3), 219 |
| One-offs, 143 | 18 (6 / 9 / 3), 125 | 18 (6 / 9 / 3), 125 |
| Series, 124 | 9 (7 / 2 / 0), 115 | 30 (27 / 3 / 0), 94 |
| Series, first 3 of each | 2 of 30 | 3 of 30 |
| Series, the rest | 7 of 94 | 27 of 94 |

Filed per series, comparison then candidate:

| Series | Filed |
|---|---|
| SEC comment letters | 0 to 3 |
| Grove City minutes | 1 to 3 |
| Methfessel & Werbel invoices | 0 to 9 |
| ASIC notices | 7 to 7 |
| Nutley treasurer | 1 to 1 |
| PacifiCorp financing reports | 0 to 7 |
| FINRA AWCs, Planning Inspectorate, NMED, N.D. Ohio | 0 to 0 |

The candidate's extra filings, with the doubts it lifted and how many
earlier confirmations it recalled:

| Document | Severity | Lifted | Recalled |
|---|---|---|---|
| `real11-letter-03` | right | type_unsupported, type_inferred, type_missing, low_confidence | 1 |
| `real11-letter-05` | right | type_unsupported, type_inferred, type_missing, low_confidence | 1 |
| `real11-letter-11` | right | type_unsupported, type_inferred, type_missing, low_confidence | 1 |
| `real11-minutes-05` | minor | low_confidence | 3 |
| `real11-minutes-07` | right | low_confidence | 4 |
| `real11-invoice-06` | right | low_confidence | 3 |
| `real11-invoice-07` | right | low_confidence | 3 |
| `real11-invoice-08` | right | low_confidence | 3 |
| `real11-invoice-09` | right | low_confidence | 3 |
| `real11-invoice-10` | right | low_confidence | 3 |
| `real11-invoice-11` | right | low_confidence | 3 |
| `real11-invoice-12` | right | low_confidence | 3 |
| `real11-invoice-13` | right | low_confidence | 3 |
| `real11-invoice-14` | right | low_confidence | 3 |
| `real11-letter-41` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-42` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-43` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-44` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-45` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-46` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |
| `real11-letter-47` | right | type_unsupported, type_inferred, type_missing, party_unsupported, party_role_unconfirmed | 3 |

## How it was run

- **Model and runtime.** Qwen3.5 9B Q4_K_M (SHA-256 `03b74727…`), with the
  pinned Linux runtime, `--no-repack`, 4 threads and token traces on.
- **Build.** Built from the candidate commit.
- **Where.** The run began in the cloud container, as the addendum says. The
  container restarted twice while the session was idle, the first time at
  document 130. Neither attempt wrote a recording, so no reading from them
  exists. The run then went to `candidate-bench.yml` on GitHub
  ([run 47978262308](https://github.com/z-brenner/intern/actions/runs/47978262308)),
  on the lab branch `lab/real11-sender-memory-run`. That branch is
  `2147bab9` plus main's sample and `fetch.py`, with the set split in
  three so each job stays under GitHub's 6-hour limit.
- **Machines.** The three 4-vCPU runners had different CPUs: two Xeon 6973P
  and 6975P, and one EPYC 7763. Timings do not compare across them.
- **Recordings.** The three recordings were merged with
  `intern-bench merge-recordings`. The merged recording, SHA-256
  `fad1a791…`, is in `recording-9b-tokentrace.zip`.
- **Not fetched.** Two documents did not fetch on the runners:
  `real11-memo-05` and `real11-notice-37`. Their sources served bytes that
  no longer match the pins. The run scores 267 documents; both missing
  documents are one-offs.
- **Judging.** `judge.py` uses `review-levels-2026-11/policy/severity.py`.
  Every filed name that is not exactly right was then read by hand against
  the gold notes.

### Reproducing the verdict

Run from the repository root with `intern-bench` built at `2147bab9`
(`$B` below). Scratch files go in `r11/`.

```sh
mkdir -p r11/empty && unzip -o bench/reports/heldout-real11-2026-12/recording-9b-tokentrace.zip -d r11
# merged.json is the recording. gold267.json is the sample's gold as fetch.py writes it
# (every key but "source"), less the two documents the runners could not fetch.
python3 -I -c "import json;s=json.load(open('scripts/realdocs-eval/sample-heldout10.json'));json.dump({'schema_version':1,'suite':'realdocs','notice':s['notice'],'documents':[{k:v for k,v in d.items() if k!='source'} for d in s['documents'] if d['id'] not in ('real11-memo-05','real11-notice-37')]},open('gold267.json','w'))"
$B run --corpus r11/empty --gold gold267.json --replay r11/merged.json --allow-stale \
  --review-level strict --min-token-confidence 0.7 --output base.json --markdown r11/base.md
$B run --corpus r11/empty --gold gold267.json --replay r11/merged.json --allow-stale \
  --review-level strict --min-token-confidence 0.7 --sender-memory --output cand.json --markdown r11/cand.md
python3 bench/reports/heldout-real11-2026-12/judge.py
```

`judge.py` reads `gold267.json`, `base.json` and `cand.json` from the
working directory. Gold is built from the sample, not from a fresh
`fetch.py` run, because sources keep drifting: a fetch today also loses
`real11-statement-01` and `real11-minutes-08`, and its `gold.json` lists
only documents it fetched. Replay needs no documents.

## After this run

Set 11 is no longer blind. The prereg's rules apply: no later brief
describes its documents or results. A fair test of sender memory now needs
a fresh set, with rule 2 written about the candidate's change rather than
the absolute rate. Set 11 can still serve as development data for the
three wrong filings above, which are today's engine's problem, reported
with the caveat that the set has been seen.
