# Party direction checks (December 2026)

Off by default in the engine and the bench (`intern-bench run --party-direction`);
the app turns it on at launch (`PARTY_DIRECTION_CHECKS`). Flag off, every replay below is identical to `main`.

## The problem

Set 12's report (`bench/reports/heldout-real12-2026-12`) found that 6 of
today's engine's 14 minor filings name the recipient or the subject as the
sender. Replaying sets 1 to 12 finds 8 such filings (7 on set 12, 1 on set
11) and about 50 more among held documents.

Most of them have one cause. The model reads the parties correctly, and the
deterministic party layer then overrules it: an organization standing alone
at the head of the first page is read as the letterhead, so as the issuer or
sender (`unit_supports_role` in `crates/intern-engine/src/facts.rs`). Two
other blocks stand in the same place:

- **An inside address, when the real letterhead is an image.** The Ombudsman's
  "Annual Letter" to Swansea Council opens with "Cllr. Rob Stewart / Swansea
  Council", then "Dear Councillor Stewart". The engine filed it "from Swansea
  Council". The county's lease termination notice opens with "July 15, 2025 /
  Tom Sayre / JTLS Mechanical, LLC" and "Dear Mr. Sayre". It was filed "from"
  the tenant.
- **A decision's caption under its title.** British Columbia OIPC orders open
  with "Order F25-34 / CITY OF VANCOUVER / D. Hans Hwang, Adjudicator". The
  engine filed four of them "from" the public body they rule on.

Across sets 1 to 12, when this position-only cue reads a party the model
called a receiving side (recipient, addressee, client, tenant), it names the
true sender about 1 time in 3.

## The change

`crates/intern-engine/src/party_direction.rs` holds the switch. In
`facts.rs`, a party whose issuer or sender role comes **only** from its place
at the head of page one is re-checked. Any label or other wording that gives
it the role still wins. The place does not count as a letterhead when:

1. **Inside address:** another line of the same block names the person the
   salutation greets ("Dear Councillor Stewart" and "Cllr. Rob Stewart"). The
   party becomes the addressee, so the letter is named "to" it.
2. **Caption:** in a document of no known class (orders, rulings), the block
   stands below the title line the model read its type from (a first-page
   line of 8 words or fewer). The party loses the issuer role. Nothing names
   the real issuer, so the name waits for a person.

Neither check reads the model's roles, so neither depends on how the model
labels a side.

## Replay, sets 1 to 12 (strict, gate 0.7)

Filed is right/minor/really wrong. "Reversed" counts filings named "from" a
party that the gold puts on the receiving side.

| | filed | right | minor | really wrong | reversed |
|---|---|---|---|---|---|
| main | 121 | 77 | 34 | 10 | 8 |
| `--party-direction` | 117 | 79 | 28 | 10 | 2 |

What changed:

- Two reversed filings are now right: `real12-letter-11` ("Annual Letter to
  Swansea Council") and `real12-letter-35` ("Notice of Lease Termination to
  JTLS Mechanical, LLC").
- Four reversed filings are now held: the OIPC orders `real12-order-36`,
  `-39`, `-43` and `-45`.
- On held documents, the direction is now right on two: `real10-letter-02`
  ("Letter to Mayday Medicines Inc.", now scored right) and `real12-letter-12`
  ("Annual Letter to Cardiff Council"). `real8-letter-15` changes direction
  but is still wrong for other reasons. Six held OIPC orders change names,
  and all of them stay held.
- No filing on sets 1 to 10 changes. InternBench replay: 40 filed before and
  after, with no name changed.

Two reversed filings remain, and neither has this cause. `real11-invoice-18`
is an invoice whose customer prints its name above the supplier's, so the
issued-document rules read it. `real12-contract-11` is a Memorandum of
Understanding that the type rules class as a memo; that is a class error,
not a direction error.

## What this is not

- **Not held-out evidence.** Sets 11 and 12 are both seen. Every case behind
  this design comes from them, and sets 1 to 10 show only that it does no
  harm. A fresh held-out set (set 13) has to judge the change before it is
  merged.
- **Filings go down, not up.** Four reversed names become held. The severity
  scale scores a reversed name as minor, so on that scale this costs 4
  filings and gains 2 right names. A person who opens "Order from City of
  Vancouver" finds the city's own order, which it is not. That is the
  trade-off this change makes.
- **The real issuer of a caption is not recovered.** The OIPC orders name
  their issuer only in a running footer ("Order F25-34 - Information &
  Privacy Commissioner for BC"). Reading a running footer as an issuer would
  turn the 4 held orders into right filings. All evidence for it is in one
  seen series, so it is left out.

## Reproduce

`replay.sh BIN OUTDIR [--party-direction]` replays every set from its
recording. Recordings: real1 to 8 at commit 3622d8be under
`bench-data/recordings`; real9 and 10 in project files `heldoutN/run1`; real11
and 12 in `bench/reports/heldout-real1{1,2}-2026-12/recording-9b-tokentrace.zip`.
Gold for realN is `scripts/realdocs-eval/sample*.json` wrapped as `fetch.py`
writes it. `judge.py BASE NEW` scores with
`bench/reports/review-levels-2026-11/policy/severity.py`.
