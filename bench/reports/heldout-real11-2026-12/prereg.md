# The eleventh real set: what will be measured, written before it is read

Written on 2026-12-07, before any model has read a document of
`scripts/realdocs-eval/sample-heldout10.json` (SHA-256
`3d2826d51e6db02562737e5bf91c88256d833571cb8c5c68d65f410aa21f3943`), and
committed with it, so the commit's time is the time this was fixed.

## Why this set is larger

Sets 9 and 10 filed 5 to 9 names each, so their verdicts on the 10% bar
had no statistical power: one really-wrong name in 7 has a one-sided 90%
Clopper-Pearson upper bound near 45%. To show the really-wrong rate is
under 10% at that confidence, an engine must file at least 22 names with
none really wrong, 38 with at most 1, 52 with at most 2, 65 with at most
3, 80 with 4, 100 with 5 or 120 with 7. This set expects 176 documents to
be ready, so an engine that files most of them can be judged.

## The set

269 public documents (55 letters, 41 orders, 40 notices, 29 contracts, 24
sets of minutes, 21 invoices, 17 memoranda, 16 statements, 13 reports, 5
purchase orders, 4 forms, 3 e-mails, 1 receipt; 260 PDFs, 7 docx, 2 xlsx)
from 133 hosts, none of whose URLs, hosts or files an earlier sample used.
212 are from the United States (federal, state and local), 57 from England,
Australia, Ireland, Canada, India, South Africa, New Zealand and Spain.

124 of them are ten **series**: 12 or 13 documents from one sender in one
layout on one host, in date order, listed under `series` in the sample and
tagged `series_<key>` in each document's categories:

| key | sender | documents |
|---|---|---|
| sec_corpfin_comment_letters | SEC Division of Corporation Finance comment letters (three multi-round threads) | 13 |
| finra_awc | FINRA Letters of Acceptance, Waiver and Consent (four same-respondent pairs) | 13 |
| grovecity-mn-council-minutes | Grove City, Minnesota council minutes, Jan-Dec 2024 | 12 |
| methfessel_wall_boe | Methfessel & Werbel invoices to the Wall Township Board of Education | 12 |
| pins_appeal_decision | Planning Inspectorate appeal and costs decisions | 13 |
| asic_infringement_notice | ASIC infringement notices | 13 |
| nmed_air_nov | New Mexico Environment Department air-quality notices of violation | 12 |
| nutley_treasurer | Nutley Board of Education monthly treasurer's reports | 12 |
| ohnd_mdl2804 | N.D. Ohio orders on the opioid MDL docket | 12 |
| pacificorp_ut_financing | PacifiCorp quarterly financing reports to the Utah PSC | 12 |

The other 145 are one-offs; no host gives more than 2 of them. Gold expects
176 ready, 81 either and 12 needs_review, so readiness is judged on 188
(104 in series, 84 one-offs). No document in it was generated. How gold was
written, read again blind and adjudicated is in the sample's `notice`.

## What it is for

It judges candidates on documents nothing in them was fitted to, with
enough filed names to put a confidence bound on the really-wrong rate. Its
series are the first held-out measure of anything that learns from repeat
senders (sender memory, batch consensus, earned trust). It does not choose
anything: no threshold, rule, flag or gate is picked by its results.

## Sealed until a run is preregistered

Nothing is run on this set until an addendum to this file, committed
before the run, names the candidate (its pull request head), the engine it
is compared with, the gate and threshold, all fixed on other data, and, for
a candidate that learns across documents, the order in which documents are
fed and what state it starts with. Until then:

- No model reads it, no engine replays it, and no change, draft or
  otherwise, is scored on it.
- The briefs written for whoever builds or tunes a candidate say nothing of
  its documents, and they are told not to open it.
- After a run, the set is no longer blind to that round's results; a later
  round must not describe or quote its documents or results in any brief,
  and a later rule that changes one of its readings is reported with that
  caveat, by document. Several candidates may be named in one addendum and
  judged on one run; a later run on the same set is reported as made with
  the earlier results in view.

## The run, once preregistered

`candidate-bench.yml` with `sets: real11` on the named candidate, the model
as its manifest pins it, `--no-repack` as the app launches it, four threads,
token traces kept, and the recording replayed through the comparison engine
on the same replies at the named gate, so a difference between the two is
the engine's. A candidate that learns across documents is run on each
series in its listed date order, starting empty, and on the one-offs in id
order after the series unless the addendum says otherwise.

## What will be reported, whatever it shows

For both engines: documents fetched, read and scored; names right; names
filed without review at the gate, right, minor and really wrong on the
severity scale of `review-levels-2026-11`; names held for review, by the
same scale; and the type, date and party rates. Every really-wrong filed
name is listed by document with its score. The 10% bar is reported three
ways, each with the one-sided 90% Clopper-Pearson upper bound on the
really-wrong share of filed names: on the whole set, on the one-offs only,
and with each series counted as one unit (a series counts as really wrong
if any of its filed names is). The second and third exist because names in
one series are not independent: one misread layout can repeat twelve times.
A candidate passes the bar only if the whole-set bound is under 10% and the
series-as-units point estimate is also under 10%. For a candidate that
learns across documents, results are also given by position in the series
(first three documents against the rest).

## What it cannot show

- Readers were AI readers (first and second of the same family), not
  people. Agreement between them (primary date on 264 of 269) is weaker
  evidence than a human second read.
- Gold is lenient where documents carry several defensible dates or
  parties; the scorer takes any acceptable answer.
- Ten series are ten senders. A result on them says how a candidate does
  on these layouts, not on repeat senders in general.
- 8 documents are dated 2026, 9 in 2022 and 15 carry no date; the set is
  not balanced by year (140 are from 2024).
- The source sites can change or remove files. Every document was fetched
  fresh by `fetch.py` and matched its pins on 2026-12-07; www.sec.gov needs
  the contact User-Agent that `fetch.py` now sends for it, and
  grovecitymn.gov and aws.state.ak.us refuse or time out on some requests,
  which `fetch.py`'s retries cover.

## Addendum 1: sender memory (written 2026-12-07, before the run)

Written before any model has read a document of the set, and committed
before the run starts, so the commit's time is the time this was fixed.
Zack delegated the choice of candidate and the merges ("You figure this out
and just do it. Merge whatever you need to merge too", 2026-12-07). This is
the set's first use. No other open candidate is named: strict_sides (set 9),
the whole-value score (set 10) and the Clef-Flash model have each failed a
held-out test already and were withdrawn.

- **Candidate:** sender memory, commit
  `2147bab930688864dbac0706b0c33af3999d8622` on branch
  `claude/project-thread-aymwhc` (draft PR 97), as
  `bench/reports/sender-memory-2026-12/README.md` at that commit describes
  it, which is authoritative where this summary differs. It was built on
  development data from hosts sets 1 to 10 used; its builder did not read
  this set.
- **Comparison:** the same recording replayed without `--sender-memory`.
- **The run:** one live run of all 269 documents by the Qwen3.5 9B as the
  manifest pins it, the pinned Linux runtime, `--no-repack`, four threads,
  `INTERN_BENCH_TOKEN_TRACE=1`, intern-bench and intern-worker built from
  the candidate commit (the worker with `--features windows-native`), in a
  4-vCPU cloud container as sets 9 and 10 were. The recording is then
  replayed twice with `--review-level strict --min-token-confidence 0.7
  --allow-stale`: once plain, once with `--sender-memory`. The candidate
  replays the documents in the sample's order (each series contiguous and in
  date order, the units' one-offs between series) with one memory for the
  run, starting empty; every document it leaves in review is confirmed as
  the README says (the reading's parts the gold accepts, else the gold's).
  This replaces the prereg's default order of series first.
- **Judging:** names are judged by
  `review-levels-2026-11/policy/severity.py`, then every filed name that is
  not exactly right is read by hand against the document. Where the script
  and the hand count differ, the larger really-wrong count decides.
- **Pass:** all four must hold.
  1. Of the names the candidate files that the comparison holds, really
     wrong is at most 10% (the one-sided 90% Clopper-Pearson upper bound is
     reported).
  2. Of all names the candidate files, really wrong is at most 10%, on the
     whole set, on the one-offs alone, and with each series counted as one
     unit (wrong if any of its filed names is really wrong).
  3. The one-sided 90% Clopper-Pearson upper bound of rule 2's whole-set
     share is under 10%, as the prereg requires.
  4. The candidate files at least 10 more right names than the comparison.

  If rule 1 or 2 fails, the candidate is rejected: withdrawn, and not tuned
  on this set. If only rule 3 or 4 fails, the result is inconclusive and
  sender memory stays off by default. If all hold, PR 97 may be merged with
  sender memory still off by default in the app (it is not wired into the
  queue); wiring it in is a separate change.
- **Reported whatever it shows:** the prereg's figures for both replays,
  every filed name that is not exactly right, the candidate's extra filings
  by document with what memory recalled, results by series and by position
  in series (first three documents against the rest), and documents that did
  not fetch or read.
