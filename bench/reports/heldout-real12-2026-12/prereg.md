# The twelfth real set: what will be measured, written before it is read

Written on 2026-12-08, before any model has read a document of
`scripts/realdocs-eval/sample-heldout11.json` (SHA-256
`069b2dbe8682239f9ea8f5a6e28a64a22c4dbf10516bc8b2890939bb2234ba45`), and committed with it, so the commit's time is the time this was
fixed. Addendum 1, below, names the candidates and is part of the same
commit.

## Why a twelfth set

Set 11 was used once (2026-12-08) and is now seen. Its run showed two
things: sender memory added 21 filings with none really wrong, and today's
engine on its own files really wrong names above the 10% limit (3 of 27).
Its addendum judged the candidate by the absolute wrong rate of everything
filed, so the candidate was rejected for the comparison engine's own three
wrong names. This set exists to judge candidates fairly on fresh documents,
by what each changes, and to measure today's engine again.

## The set

258 public documents (68 orders, 51 letters, 40 reports, 29 notices, 21
contracts, 15 memoranda, 12 sets of minutes, 6 forms, 6 statements, 6
invoices, 2 receipts, 2 e-mails; 246 PDFs, 8 docx, 3 xlsx, 1 doc) from 127
hosts, none of whose URLs, hosts or files an earlier sample used. 204 are
from the United States (34 federal, 92 state, 76 local, 2 mixed), 54 from
the United Kingdom, Canada, South Africa, Ireland, India, Singapore, New
Zealand, Kenya and Australia. 182 are dated 2024 or 2025; 21 are dated
2026 and 18 carry no date.

115 of them are ten **series**: one sender, one layout, one host, in date
order, listed under `series` in the sample and tagged `series_<key>`:

| key | sender | documents |
|---|---|---|
| bis_tdo | U.S. Bureau of Industry and Security temporary denial order renewals (five airlines, repeat orders) | 13 |
| ar_securities_consent_orders | Arkansas Securities Commissioner consent orders (scans, handwritten dates) | 13 |
| westminster_sc_check_register | City of Westminster, SC monthly check registers, 2024 | 12 |
| kcghad_garrett_tully | Garrett & Tully legal billing statements to one abatement district | 6 |
| psow_annual_letter | Public Services Ombudsman for Wales annual letters (council threads) | 12 |
| oipc_bc_orders | Information and Privacy Commissioner for British Columbia orders | 12 |
| wi-dhs-dqa-notice-order | Wisconsin DHS assisted-living notices and orders (licensee threads) | 12 |
| woodland-sd-financial-report | Woodland School District (WA) monthly financial report decks | 11 |
| chester_ch9_removal_orders | U.S. Bankruptcy Court E.D. Pa. orders in In re City of Chester | 12 |
| sc-psc-dep-letters | Duke Energy Progress cover letters to the South Carolina PSC | 12 |

The other 143 are one-offs; no host gives more than 2 of them. Gold
expects 162 ready, 85 either and 11 needs_review, so readiness is judged on
173. How gold was written, read again blind and adjudicated is in the
sample's `notice`; the readings are kept outside the repository.

The themes the gatherers were given were chosen after set 11's run, so
they knew the kinds of document today's engine misnamed there (check
registers, financial reports, agency letters to a division). Such kinds are
in this set on purpose, in proportion to the rest, so that a fix for them
is tested where it acts. The gatherers did not see either candidate, and
neither candidate's author has seen this set.

## Sealed until a run is preregistered

As for set 11: nothing is run on this set except what an addendum,
committed before the run, names. No brief for building or tuning a
candidate describes its documents; after a run, it is no longer blind, a
later round must not describe or quote its documents or results in any
brief, and a later run on it is reported as made with earlier results in
view.

## What will be reported, whatever it shows

For the comparison engine and every candidate: documents fetched, read and
scored; names right; names filed without review at the gate, right, minor
and really wrong on the severity scale of `review-levels-2026-11`; names
held for review, by the same scale; type, date and party rates. Every
really-wrong filed name is listed by document. The absolute 10% bar is
reported three ways with the one-sided 90% Clopper-Pearson upper bound
(whole set, one-offs only, each series as one unit), and for a candidate
that learns across documents, results by position in series (first three
against the rest). **The absolute rate is reported, not used to accept or
reject a candidate:** candidates are judged by what they change (Addendum
1).

## What it cannot show

- Readers were AI readers, first and second of the same family. Agreement
  (primary date on 242 of 258, primary party set on 224) is weaker evidence
  than a human second read.
- Gold is lenient where documents carry several defensible dates or
  parties; the scorer takes any acceptable answer.
- Ten series are ten senders; one has 6 documents, and three (BIS, Chester,
  Duke) are threads to one recipient throughout.
- Sources can change or remove files. Every document matched its pins
  through `fetch.py` on 2026-12-08 from a cloud container; GitHub's runners
  may be refused by some hosts. A document that does not fetch is dropped
  from every engine's figures alike and listed.

## Addendum 1: party identity, sender memory, and both (written 2026-12-08, before the run)

Zack delegated the choice of candidates and the merges for this line of
work ("You figure this out and just do it. Merge whatever you need to merge
too", 2026-12-07) and approved this round ("Go ahead and fix", 2026-12-08).
This is the set's first use.

- **Candidate A, party identity:** commit
  `336c2fd215495b89d5387218e277f9ae6fa553c4` (draft PR 99), run with
  `--party-identity`, as `bench/reports/party-identity-2026-12/README.md`
  at that commit describes it. Built from main `5d0a266` on sets 1 to 11;
  its author has not read this set.
- **Candidate B, sender memory:** commit
  `2147bab930688864dbac0706b0c33af3999d8622` (draft PR 97), run with
  `--sender-memory`, as `bench/reports/sender-memory-2026-12/README.md` at
  that commit describes it, unchanged since set 11 rejected it under the
  absolute rule. Feed order and learning as set 11's Addendum 1: the
  sample's order (each unit's series contiguous and in date order, then its
  one-offs), one memory for the run starting empty, every document left in
  review confirmed as that README says.
- **Candidate AB:** both flags together.
- **Build:** one commit, `55e533a` on branch `lab/real12-combined`: A's
  commit with B's merged in. The only conflict was two lines of
  intern-bench's usage text and flag list, kept both; every intern-engine
  and intern-bench test passes on it. Each candidate is that build with its
  flag or flags.
- **Comparison C:** the same recording replayed by intern-bench built from
  main `5d0a266` with no candidate flag. The combined build with no flag is
  also replayed; if it differs from C on any document, that is reported by
  document, and C stays the main build's replay.
- **The run:** one live run of every document by the Qwen3.5 9B as the
  manifest pins it (SHA-256 `03b74727…`), the pinned Linux runtime,
  `--no-repack`, four threads, token traces on, intern-bench and the worker
  built from `55e533a` (the worker with `--features windows-native`), by
  `candidate-bench.yml` on GitHub Actions with the sample split in three
  parts in sample order (each job under the 6-hour limit), on a lab branch
  that is `55e533a` plus this sample, its parts and the workflow's set map.
  The three recordings are joined with `intern-bench merge-recordings`.
  Every replay uses `--review-level strict --min-token-confidence 0.7
  --allow-stale`.
- **Judging:** names by `review-levels-2026-11/policy/severity.py`; then
  every name that a candidate files differently from C, every name it holds
  that C files, and every filed name that is not exactly right are read by
  hand against the gold notes. Where the script and the hand reading differ,
  the reading less favourable to the candidate decides.

**Terms.** For a candidate X against C: *added* names are the documents X
files and C holds, plus those both file under different names; *removed*
names are the documents C files and X holds.

**Pass rules, judged separately for A, B and AB:**

1. **Adds no harm.** Really wrong names among X's added names are at most
   10% of them, rounded down (so with fewer than 10 added, none may be
   really wrong). The one-sided 90% Clopper-Pearson bound is reported.
2. **Holds earn their cost.** X removes at most 5 right names (2 per 100
   documents), and if it removes any name, the really wrong names it removes
   are at least as many as the right ones.
3. **Does its job.** A: X files at least 1 fewer really wrong name than C.
   B: X files at least 10 more right names than C. AB: both.

If rule 1 or 2 fails, X is rejected: withdrawn and not tuned on this set.
If only rule 3 fails, the result is inconclusive and X stays off and
unmerged (for A, rule 3 cannot pass if C files no really wrong name; that
is reported as inconclusive, not as a failure of A).

**What is merged.** PR 99 if A passes. PR 97 if B passes and AB passes rules
1 and 2. Both stay off by default (bench flags only; neither is wired into
the app here). Wiring either into the app is a separate change.

**Reported whatever it shows:** the prereg's figures for C, A, B and AB;
every added and removed name by document with its severity; for B and AB,
what memory recalled for each added name; the combined build's flag-off
replay against C; and documents that did not fetch or read.
