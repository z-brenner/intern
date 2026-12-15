# The thirteenth real set: what will be measured, written before it is read

Written on 2026-12-14, before any model has read a document of
`scripts/realdocs-eval/sample-heldout12.json` (SHA-256
`535228c9d5527dc63cb711e2aa9ba1c39f775dc877975cd67bf934c5bc5ecf01`), and committed with it, so the
commit's time is the time this was fixed. Addendum 1, below, names the candidate and is part of
the same commit.

## Why a thirteenth set

Set 12 was used once (2026-12-08) and is now seen. Its report found that 6 of today's engine's
14 minor filings named the recipient or the subject as the sender. Party direction (draft PR
103) was built from that finding, on sets 11 and 12, both seen. It needs a set nobody has read
to judge it, and this is that set. It also measures today's engine a third time.

## The set

246 public documents (73 letters, 52 reports, 49 orders, 18 notices, 15 contracts, 15 invoices,
10 sets of minutes, 8 memoranda, 4 forms, 2 statements; 238 PDFs, 4 docx, 3 xlsx, 1 JPEG) from
114 hosts, none of whose URLs, hosts or files an earlier sample used. 198 are from the United
States (41 federal, 87 state, 70 local), 48 from the United Kingdom, Canada, Ireland, Australia,
India, New Zealand, South Africa, Singapore, Kenya and Georgia. 222 are dated 2023 to 2025, 8 in
2026, 3 earlier, and 13 carry no date.

124 of them are ten **series**: one sender, one layout, one host, in date order, listed under
`series` in the sample and tagged `series_<key>`:

| key | sender | documents |
|---|---|---|
| cms_partcd_enforcement | CMS Medicare Parts C and D enforcement notices and sanction letters to plans (threads: Centene 3, Molina 2, three sanction-and-release pairs) | 13 |
| ky_ag_ord | Kentucky Attorney General Open Records Decisions (caption names requester and agency) | 12 |
| fenwick_treasurer | Town of Fenwick Island, DE monthly Treasurer's Reports (scans with OCR) | 12 |
| barr_bcwmc | Barr Engineering invoices to the Bassett Creek Watershed Management Commission (addressee block at the top, sender in logo) | 12 |
| tpo_determinations | The Pensions Ombudsman (UK) determinations (caption names applicant and respondent) | 12 |
| sk_oipc_review_reports | Saskatchewan Information and Privacy Commissioner review reports | 12 |
| il-hfsrb-exemption-letters | Illinois Health Facilities and Services Review Board letters (five holder threads) | 13 |
| wilmette_library_treasurer | Wilmette Public Library monthly Treasurer's Reports to its board | 12 |
| laed_nopd_consent_decree | U.S. District Court E.D. La. orders and notices in United States v. City of New Orleans | 13 |
| central_hudson_eap_nypsc | Central Hudson Gas & Electric cover letters to the New York PSC (one recipient throughout) | 13 |

The other 122 are one-offs; no host gives more than 2 of them. Gold expects 161 ready, 76 either
and 9 needs_review, so readiness is judged on 170. How gold was written, read again blind and
adjudicated is in the sample's `notice`; the readings are kept outside the repository.

**What the gatherers were told, and what it means.** The themes were chosen after PR 103 was
built, by a session that had read its report. Two themes (a state body's captioned decisions; a
Commonwealth commissioner's or tribunal's decisions) name the kind of document PR 103 acts on,
as set 12's themes did, and every reader was asked to tag an inside address at the top of the
page (`inside_address_top`, 41 documents) and a caption naming the subject under a title
(`caption_names_subject`, 62). So this set holds more of the documents PR 103 changes than set
12 did, on purpose: a change is tested where it acts, for harm as well as for good. The
gatherers and readers did not see PR 103, its code, or its cases; its author has not seen this
set.

## Sealed until a run is preregistered

As for sets 11 and 12: nothing is run on this set except what an addendum, committed before the
run, names. No brief for building or tuning a candidate describes its documents; after a run, it
is no longer blind, a later round must not describe or quote its documents or results in any
brief, and a later run on it is reported as made with earlier results in view.

## What will be reported, whatever it shows

For the comparison engine and every candidate: documents fetched, read and scored; names filed
without review at the gate, right, minor and really wrong on the severity scale of
`review-levels-2026-11`; names held for review, by the same scale; **reversed filings** (below).
Every really-wrong and every reversed filed name is listed by document. The absolute 10% bar is
reported three ways with the one-sided 90% Clopper-Pearson upper bound (whole set, one-offs only,
each series as one unit). **The absolute rate is reported, not used to accept or reject a
candidate:** candidates are judged by what they change (Addendum 1).

A **reversed** filing is a filed name that names as its sender (relation "from") a party the gold
puts on the receiving side (a recipient, addressee, subject, respondent, customer, client or
tenant in `party_roles`, or a party gold accepts only with "to", "for" or "with"), and that no
accepted party set allows "from". The judging script flags them from gold; each is then read by
hand against the document's notes, and the hand reading decides.

## What it cannot show

- Readers were AI readers, first and second of the same family. Agreement (primary date on 240
  of 246, primary party set on 190) is weaker evidence than a human second read.
- Gold is lenient where documents carry several defensible dates or parties; the scorer takes any
  acceptable answer.
- Ten series are ten senders; two of them (Barr, Central Hudson) write to one recipient
  throughout.
- Sources can change or remove files. Every document matched its pins through `fetch.py` on
  2026-12-14 from a cloud container; GitHub's runners may be refused by some hosts. A document
  that does not fetch is dropped from every engine's figures alike and listed.

## Addendum 1: party direction (written 2026-12-14, before the run)

Zack approved building this set to test PR 103 and merging what passes its rules ("yes",
2026-12-14, to the proposal to build set 13 for PR 103; the merge delegation of 2026-12-07
stands). This is the set's first use.

- **Candidate D, party direction:** commit `5550bebb3d6946499f2791f027261e1e13ab78ac` (draft PR
  103, branch `claude/project-thread-arig91`), run with `--party-direction`, as
  `bench/reports/party-direction-2026-12/README.md` at that commit describes it. Built from main
  `9d971e6` on sets 1 to 12; its author has not read this set. Frozen: a later commit on PR 103
  is not this candidate.
- **Comparison C:** the same recording replayed by intern-bench built from main `9d971e6` with no
  flag. D's build with no flag (Z) is also replayed; if Z differs from C on any document, that is
  reported by document, and C stays main's replay.
- **The run:** one live run of every document by the Qwen3.5 9B as the manifest pins it
  (SHA-256 `03b74727…`), the pinned Linux runtime, `--no-repack`, four threads, token traces on,
  intern-bench and the worker built from `5550beb` plus this sample (the worker with
  `--features windows-native`), by `candidate-bench.yml` on GitHub Actions with the sample split
  in three parts in sample order (each job under the 6-hour limit), on a lab branch that is
  `5550beb` merged with main after this set, plus its parts and the workflow's set map. The three
  recordings are joined with `intern-bench merge-recordings`. Every replay uses
  `--review-level strict --min-token-confidence 0.7 --allow-stale`.
- **Judging:** names by `review-levels-2026-11/policy/severity.py`; reversed filings as defined
  above; then every name D files differently from C, every name it holds that C files, every
  reversed filing and every filed name that is not exactly right are read by hand against the
  gold notes. Where the script and the hand reading differ, the reading less favourable to the
  candidate decides.

**Terms.** *Added* names are the documents D files and C holds, plus those both file under
different names; *removed* names are the documents C files and D holds.

**Pass rules:**

1. **Adds no harm.** Really wrong names among D's added names are at most 10% of them, rounded
   down (so with fewer than 10 added, none may be really wrong); and no added name is reversed.
   The one-sided 90% Clopper-Pearson bound is reported.
2. **Holds earn their cost.** D removes at most 5 right names (2 per 100 documents), and if it
   removes any name, the reversed or really wrong names it removes are at least as many as the
   right ones.
3. **Does its job.** D files at least 2 fewer reversed names than C. If C files fewer than 2
   reversed names, rule 3 cannot pass, and that is reported as inconclusive, not as a failure of
   D.

If rule 1 or 2 fails, D is rejected: withdrawn and not tuned on this set. If only rule 3 fails,
the result is inconclusive and D stays off and unmerged.

**What is merged.** PR 103 if D passes. It stays off by default (a bench flag only; it is not
wired into the app here). Wiring it into the app is a separate change.

**Reported whatever it shows:** the prereg's figures for C and D; every added and removed name by
document with its severity and whether it is reversed; Z against C; and documents that did not
fetch or read.
