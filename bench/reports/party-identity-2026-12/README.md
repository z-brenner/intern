# Party identity checks: the wrong names today's engine files

Candidate for held-out set 12. Off by default; `intern-bench run --party-identity`
turns it on. Nothing here was run on set 12, and nothing here was written after
reading it.

## The finding

Set 11 showed today's engine filing 3 really wrong names out of 27
(`real11-report-04`, `real11-report-05`, `real11-letter-31`). In all three the
model read the document well enough. Its reply named the right organization
in two of them. The wrong name was chosen afterwards, by the deterministic
layer that picks the filename's party (`compose::relation_from_roles` and the
inside-address reading in `facts`), and validation then raised no doubt
about it:

| Document | Filed | What happened |
|---|---|---|
| `real11-letter-31` | "... to Abandoned Mine Lands Division" | The inside address reads person / division / commission / street. The address reader took the first organization line, a part of the commission, not the commission. |
| `real11-report-05` | "... from City Council" | A body named by its kind alone. Every city has one; the document names its city elsewhere ("Columbia, IL"). |
| `real11-report-04` | "Check Register Report for US BANK" | The city is the cited issuer. The bank, which only labels the account on the page, became "the provider's counterpart": the party nothing in the document gives a role, named because it is the one left. |

Across sets 1 to 11, today's engine files 6 really wrong names. Four are
this kind: a party that is not one whole, identifiable side of the
document. The fourth is `real10-invoice-03` ("Invoice from Sri
Venugopalan"), where a customer's contact printed at the head of an invoice
was named as its issuer from the layout alone, though the reply called them
the client. The other two are dates (trap dates on `real6-notice-10` and
`real6-form-06`), which this change does not touch.

So the general cause is one missing check, not three bugs: nothing asks
whether the party a name is filed under identifies the side it claims to.

## The change

`crates/intern-engine/src/party_identity.rs` holds the switch. With it on:

1. **An address names its units from the smallest out.** When the inside
   address's organization line names a part ("... Division", "Division of
   ...", "... Department", "Office of ..."), a line below it and above the
   street that names an organization and no part is taken instead
   (`facts::addressee_organization`, `names_a_part`). An address written
   company first, department after, keeps the company.
2. **A body named by its kind alone names no one.** A party whose every word
   is a kind of body, place or membership ("City Council", "Board of
   Directors", "Trust Board") raises `PARTY_UNSUPPORTED` (`names_no_one`).
3. **A party named by elimination is doubtful.** The provider's counterpart
   is named only because nothing gives it a role. It now always raises
   `PARTY_UNSUPPORTED`, as it already did when the reply called it the source.
4. **A head-of-page issuer against the reply is doubtful.** An invoice's
   issuer taken from the layout alone, which the reply called the receiving
   side and nothing in the document gives a role, raises `PARTY_UNSUPPORTED`.

The name itself changes only in (1). The other three hold the name for a
person.

## Replay, sets 1 to 11

Same recordings as earlier reports (sets 1 to 8 from `3622d8be`
`bench-data/recordings`; sets 9 and 10 from their held-out runs; set 11 from
`heldout-real11-2026-12/recording-9b-tokentrace.zip`), `--review-level
strict --min-token-confidence 0.7`, judged with
`review-levels-2026-11/policy/severity.py`. Filed: right / minor / really
wrong.

| | Today | Party identity |
|---|---|---|
| Sets 1 to 10 | 55: 43 / 9 / 3 | 51: 42 / 7 / 2 |
| Set 11 | 27: 13 / 11 / 3 | 23: 13 / 10 / 0 |
| All, 1 to 11 | 82: 56 / 20 / 6 (7.3%) | 74: 55 / 17 / 2 (2.7%) |
| InternBench (synthetic, 77) | 40 filed | 39 filed |

With the flag off, every replay is identical to today's.

Every document that changed:

| Document | Today | With the checks |
|---|---|---|
| `real11-letter-31` | filed, really wrong ("to Abandoned Mine Lands Division") | filed, minor ("to North Dakota Public Service Commission"; type qualifier) |
| `real11-letter-30` | held, really wrong | held, minor (same address fix) |
| `real11-report-04` | filed, really wrong | held (2: by elimination) |
| `real11-report-05` | filed, really wrong | held (2: "City Council") |
| `real10-invoice-03` | filed, really wrong | held (4: against the reply) |
| `real11-minutes-08` | filed, minor ("from City Council") | held (2) |
| `real11-minutes-17` | filed, minor ("from Trust Board") | held (2) |
| `real7-letter-13` | filed, minor | held (3) |
| `real8-purchase_order-01` | filed, minor | held (3) |
| `real5-notice-11` | filed, right ("Enforcement Release for Gracetown, Inc.") | held (3) |
| InternBench `inspection-log-ruled-2p` | filed, right | held (3) |

Rule 3 (by elimination) is the weakest: on all data it holds 2 right, 2
minor and 1 really wrong. It is kept because it is the only one that
catches `real11-report-04`, and because the names it gives rest on nothing
the document says.

## Read this with care

- **This is not evidence the change works.** Three of the four checks were
  written after looking at set 11's failures, and set 11 is the main place
  they act. On sets 1 to 10, which they were not built from, they change 6
  documents: 1 really wrong held, 1 right lost, 3 minor held, and nothing
  else. That says they are narrow, not that they are right. Set 12 is the
  test.
- The really-wrong rate that matters is on new documents. On sets 1 to 11
  after the change it is 2 of 74, both trap dates.
- The vocabulary lists (`KIND_OF_BODY_WORDS`, `PART_NOUNS`) are English and
  short. A council named in another language passes through as before.

## Proposed for set 12's addendum (the set 12 thread decides)

- Candidate: this branch's frozen commit, run with `--party-identity`.
  Comparison: the same recording replayed without it. Both at
  `--review-level strict --min-token-confidence 0.7`.
- Rules about the change, not the absolute rate: of the names the
  comparison files and the candidate holds, more really wrong than right;
  among names the candidate files that the comparison does not (only the
  address fix can do this), none really wrong; right names lost no more
  than 2 per 100 documents.
- Sender memory (PR 97, `2147bab9`) can be tested in the same run; the two
  do not touch the same code, but PR 97 branches from an older main, so a
  joint build needs both merged onto one commit first.

## Reproducing

```sh
# recordings and gold under /tmp/w as replay.sh expects; see that script
cargo build --release -p intern-bench && cp target/release/intern-bench /tmp/w/bench-new
bench/reports/party-identity-2026-12/replay.sh /tmp/w/bench-new /tmp/w/out/off
bench/reports/party-identity-2026-12/replay.sh /tmp/w/bench-new /tmp/w/out/on --party-identity
python3 bench/reports/party-identity-2026-12/judge.py /tmp/w/out/off /tmp/w/out/on
```

Gold for each set is its `scripts/realdocs-eval/sample*.json` without
`source` (real1 `sample.json`, real2 `sample-heldout.json`, realN
`sample-heldout{N-1}.json`).
