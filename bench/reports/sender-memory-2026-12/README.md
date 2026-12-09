# Sender memory: a candidate, measured on development data only

December 2026. Draft, off by default, not in the app. This is the candidate
held-out set 11 (`real11`) is reserved for; nothing here was run on set 11,
and nothing here was written after reading it.

## What it is

ATLAS reads every document as if it had never seen the sender. The doubts
that hold a reading for review come back on every document of a series,
though a person settled them on the first. On real sets 1 to 10, 469 of 524
readings waited for review at strict with the 0.7 token gate; 388 of them
were held by the token gate (`LOW_CONFIDENCE`), which reads the least
probable token of the date *and the party names*, and most of the rest by
`TYPE_*`, `PARTY_UNSUPPORTED` and `PARTY_ROLE_UNCONFIRMED`.

`crates/intern-engine/src/sender_memory.rs` keeps, for every name a person
confirmed in review, the words at the top of the document's first page (its
*layout*: the first 300 characters, lowercase words of three or more letters,
month names and the commonest words left out) beside what the person
confirmed: joining word, parties, type, and whether they kept the model's
date. A later document recalls every confirmation whose layout shares at
least half its words (Jaccard >= 0.5). Where the reading agrees with what a
person confirmed, the doubts that agreement answers are taken off:

| The reading agrees on | Lifted |
|---|---|
| parties and joining word of a recalled confirmation | `PARTY_UNSUPPORTED`, `PARTY_MISSING`, `PARTY_ROLE_UNCONFIRMED`; and `LOW_CONFIDENCE` when the least probable token of the **date alone** is >= the gate (0.7) and the model's own confidence >= 0.60 |
| joining word only, with >= 2 recalled confirmations all using it | `PARTY_ROLE_UNCONFIRMED` |
| type of a recalled confirmation | `TYPE_MISSING`, `TYPE_UNSUPPORTED`, `TYPE_INFERRED` |

Guards:

- It never changes a name. It only takes doubts off a reading; a reading with
  any other reason (every date reason, parser warnings, the model's own
  request, quick-model readings, descriptions) is judged by `readiness` as
  before.
- It learns only from names a person confirmed in review, never from a name
  filed without review, so a wrong name filed unseen teaches nothing.
- If on any recalled confirmation the person did not keep the model's date,
  nothing is settled for that layout: the date is the one fact memory cannot
  check, and a sender whose paper the model has misdated keeps every hold.

What it is not: not wired into the queue, and it does not let repeat paper
skip the model. Both are follow-ups if it passes.

## How it is measured

`intern-bench run --replay R.json --gold G.json --allow-stale
--min-token-confidence 0.7 --sender-memory` replays the documents in the
gold's order with one memory for the run. Each reading is settled against
what was confirmed before it, then scored. Every document left in review is
then confirmed as a person reviewing it would name it: they keep each part
of the reading the gold accepts (parties with joining word, type, date, as
the record's own scores judge them) and write the gold's own for each part
it does not. Documents filed without review teach nothing. The record's
`sender_memory` field says what was recalled and lifted.

The date-only token minimum is read from the recording's token trace
(`client::date_token_min`), so the recording must be made with
`INTERN_BENCH_TOKEN_TRACE=1`. Without a trace `LOW_CONFIDENCE` is never
lifted.

## Development results

Both replays at strict with `--min-token-confidence 0.7`, judged by
`review-levels-2026-11/policy/severity.py`.

| Data | Today: filed (right / minor / really wrong), held | Sender memory |
|---|---|---|
| Real sets 1 to 10 (524 read; almost every document a different sender) | 55 (43 / 9 / 3), 469 | 58 (45 / 10 / 3), 466 |
| Development series, 35 documents (live 9B run, this branch) | 1 (1 / 0 / 0), 34 | 17 (17 / 0 / 0), 18 |

On sets 1 to 10 the three extra filings are `real4-invoice-05` (Flock Safety
invoice after another, right), `real9-letter-06` (an Office for Civil Rights
resolution letter after others, right) and `real9-letter-05` (same sender,
minor: "Letter" for "Resolution Letter"). No set 1-10 reading changed from
filed to held or the reverse in any other way. Layout recall across those
524 documents fired mostly on true repeats (HUD, FRTIB, the Office for Civil
Rights, one TV station) and on shared government forms filed by different
parties (FARA registration exhibits, OSHA citations, TV invoices); the
latter can lift a joining-word doubt only, and no wrong name was filed.

The development series are in `dev-series.json` (URLs, sizes, SHA-256,
gold): 9 FRTIB board minutes of 2024, 12 HUD mortgagee letters 2024-01 to
2024-12 and 14 CFTC staff letters 25-01 to 25-14, interleaved in date order.
Every host was already used by real sets 1 to 10, and set 11 used only hosts
no earlier set used, so none of them can be in set 11. Their gold is one
reader's, not second-read, and lenient on CFTC types: development data, not
evidence. The first cut (600-character layout, joining word required to be
unanimous) filed 7 of 35; the two changes made from this data were the
300-character layout (91 of 193 same-series pairs recalled, against 64 at 600;
other pairs over the line rose from 60 to 69, most of them the same sender
across sets) and settling the joining word
whenever the parties match a confirmation. The 18 still held are the first
of each series, readings with a party spelling not yet confirmed ("CFTC"
after "Commodity Futures Trading Commission"), and wrong readings (a signer,
a council named for the board), which stay held.

## What it cannot show

- The simulated reviewer is perfect: they correct every part the gold does
  not accept. A person who approves a wrong name teaches memory that name.
- Series in set 11 are the measure of the gain; one-offs can only show harm.
  Twelve-document series give memory up to eleven chances each.
- The order of documents matters. The replay takes the gold's order; the
  app's is the order paper arrives in.

## Proposed for set 11's addendum (the set 11 thread decides)

- Candidate: this branch's frozen commit. Comparison: the same recording
  replayed without `--sender-memory`. One live run of the set with
  `INTERN_BENCH_TOKEN_TRACE=1`, `--no-repack`, four threads, then two
  replays at `--review-level strict --min-token-confidence 0.7`, with and
  without `--sender-memory`, in the sample's order.
- Judged as before: `severity.py`, then every filed name not exactly right
  read by hand; the larger really-wrong count decides.
- Pass, all three: (1) of the names the candidate files that the comparison
  holds, really wrong <= 10%, with the one-sided 90% Clopper-Pearson upper
  bound reported; (2) really wrong <= 10% of everything the candidate files,
  bound reported for the whole set, the one-offs, and series as units;
  (3) the candidate files at least 10 more right names than the comparison.
  If (1) or (2) fails it is withdrawn and not tuned on set 11; if only (3)
  fails the result is inconclusive and it stays off.
