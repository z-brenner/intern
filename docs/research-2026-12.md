# Making ATLAS better: research, December 2026

Status: research summary, 2026-12-08, after the run of real set 11. The question was open:
how to make ATLAS better, looking at Hugging Face, GitHub and papers, and being creative.
It builds on [`research-2026-11.md`](research-2026-11.md) and
[`accuracy-research-2026-10.md`](accuracy-research-2026-10.md) and does not repeat what they
measured and rejected.

Four research passes ran: models and small helpers on the Hub, papers on confidence and
roles, the llama.cpp runtime, and fine-tuning data and recipes. One analysis was run here,
on the set-11 recording. As in the earlier documents, each finding says whether it was
**measured here**, **checked** (read from its primary page on 2026-12-08) or **reported**
(an author's or vendor's claim nobody here has run). The research passes ran no model.

**Set 11 is development data in this document.** Its report says it may serve as that, with
the caveat that it has been seen. Section 1 reads it in aggregate and by series key only. A
later brief must not quote this section, as the set-11 prereg says of its results.

## The short answers

| Question | Answer | Confidence |
|---|---|---|
| What fails most on fresh real paper? | The relation word and the party that leads the name. It is wrong on 102 of the 171 wrong names, and the only wrong fact on 40 of them. | Measured here, set 11 |
| Is that the model? | Partly not. The gold leads with "from" on 218 of 253 names, the engine on 88. On 67 wrong names the issuer the gold names is not written in the text at all, so no verbatim reader can give it. | Measured here, set 11 |
| Can a better gate fix it? | Not on its own. At today's accuracy any gate that files at most 10% wrong must hold about two-thirds of documents. A calibrator built from signals ATLAS already has ranks names better than the least-token gate (AUROC 0.69 to 0.73 against 0.60). | Measured here (one set); the floor is reported arithmetic |
| A better or faster model? | No drop-in replacement. Three small releases since 2026-11-15 (Microsoft, NVIDIA, Tencent). The new things worth a look are an extraction fine-tune of Qwen3.5 9B and "decision" models that score choices. | Checked on the Hub |
| Fine-tuning? | Now cheap and licensable: open teachers allow it, Unsloth supports Qwen3.5, a run costs tens of dollars. One llama.cpp issue constrains which layers a LoRA may touch. | Reported / checked |
| A faster runtime? | Two cheap experiments that have never been run: opt the model server out of Windows power throttling, and turn repacking back on with per-CPU builds. | Reported |

## What to do next, in order

1. **Decide the naming convention for issued paper, then make the engine and the gold agree.**
   On set 11 the gold names regulator, court and agency paper "from" its issuer. The engine
   names much of it "for" or "to" the party it concerns. Neither is wrong in principle. It
   is a product decision. But it decides about 40 names in 253 before any model or rule
   work starts. Cost: a decision, then a replay. See 2.1.
2. **Read the letterhead that is a picture, and know the issuer that is implied.** OCR the
   image band above page 1's first native text. Give the engine a small table of public
   bodies (sub-unit to parent, short form to full name, web domain to organization), and a
   provenance class for an issuer that rests on such a cue rather than a verbatim line.
   Up to 67 names on set 11 have no other way to be right. See 2.2.
3. **Replace the least-token gate with a calibrator, and set its threshold by risk
   control.** It needs no new model run: it uses the recordings already made. See 2.3.
4. **Re-test sender memory on a fresh set under a rule about its own change.** Set 11 showed
   +20 right names filed and 0 really wrong among its extra filings. It was rejected by an
   absolute rule that today's engine also fails. See 2.4.
5. **A LoRA pilot on Qwen3.5 4B**, to learn whether a tuned 4B can stand in for the 9B. See
   2.6.
6. **Two runtime experiments on a laptop**: power throttling and repacking. See 3.

## 1. Where set 11's names fail (measured here)

The committed recording (`heldout-real11-2026-12/recording-9b-tokentrace.zip`), replayed
through `main` at 5d0a266 at `--review-level strict --min-token-confidence 0.7`, without
sender memory. The script and its steps are in
[`bench/reports/research-2026-12/anatomy.py`](../bench/reports/research-2026-12/anatomy.py).

| Score, of 267 (253 scored on the name) | Result |
|---|---:|
| Whole name right | 82 / 253 (32.4%) |
| Type | 76.4% |
| Date | 84.5% |
| Parties | 80.5% |
| Relation word, where parties were named | 56.5% |
| Sent to review | 89.9% |

**The wrong names, by the facts that are wrong (171):**

| Wrong facts | Names |
|---|---:|
| Relation only | 40 |
| Parties and relation | 21 |
| Type and relation | 20 |
| Wording only (every fact right) | 19 |
| Date only | 13 |
| Type only | 13 |
| Type and parties | 11 |
| Other combinations | 34 |

The relation is wrong on 102 of the 171 names.

**The joining word.** The first name the gold accepts uses "from" on 218 of 253 names. The
engine uses "from" on 88, "to" on 63, "for" on 42 and no word on 36. Among the relation-only
failures, the commonest pair is engine "for" where the gold says "from".

**Where the issuer is.** 146 wrong names have a gold that reads "from" an issuer.

| The issuer the gold names | Names |
|---|---:|
| Is in the engine's cast (the name is wrong elsewhere, or leads with another party) | 52 |
| Is written in the text, but is not in the cast | 27 |
| Is never written in the text: page 1 has a picture above its first native text | 17 |
| Is never written in the text: page 1 was read by OCR | 15 |
| Is never written in the text in the form the gold names it | 35 |

Of the 67 never-written cases, 51 are in five of the ten series and 16 are one-offs. So the
size of this bucket is inflated by repeat senders, and it should be read as "a whole kind of
sender", not as 67 independent documents. Typical shapes:

- A staff letter whose letterhead is an image, and whose text names only the division that
  signs it.
- Minutes that name the body by its place ("Grove City ... Council"), where the gold writes
  the canonical body.
- A body known only by its short form or its web address.

The evidence rule, rightly, will not let the model name what no line states. So these names
cannot be right today, whatever the model, the prompt or the gate.

## 2. Accuracy

### 2.1 The naming convention is a lever, not a bug (measured here)

The engine's composition rules carry a policy: a notice or a record is "for" the party it
is about, and a letter is "to" its addressee unless its letterhead makes it the sender (see
[architecture.md, The filename](architecture.md#the-filename)). The set-11 gold carries
another: paper a regulator, a court or an agency issues is filed "from" it. Both were
written with care, and they disagree on about 40 names of 253.

What to do:

- **Ask the owner which convention an in-house filer wants.** For a company's incoming
  regulator letter, "Comment Letter from Securities and Exchange Commission" is how a
  records clerk would file it, and "for <the company>" adds nothing once "Your organization's
  names" is set. That argues for "from" whenever the counterparty is one of the user's own
  names.
- **Then encode the answer once, in both places:** the composition rules, and the gold
  conventions in [`internbench.md`](internbench.md).
- **Measure by replay on the development recordings.** It is deterministic, so it needs no
  new model run.

Risk: a party that issued a document to the user and a party the document is about are told
apart by the same role reading that is weakest today. A convention change moves names in
both directions, and only a replay over every recording says which way the net goes.

### 2.2 Read the issuer the text does not spell out (measured here / checked / speculative)

Three separate mechanisms, cheapest first.

1. **OCR the picture letterhead.** The worker already crops and reads a large image on a
   text page. A letterhead logo is small, so it falls under that. The rule would be: on page
   1, when native text starts more than 10% down the page and an image covers the band
   above it, OCR that band. 17 wrong names on set 11 fit that shape (34 of 267 documents
   have it). Cost: one OCR call on a small crop, only where the shape holds.
2. **A table of public bodies, shipped offline.** It would map:
   - a sub-unit to its parent ("Division of Corporation Finance" to the Securities and
     Exchange Commission);
   - a short form to its full name;
   - a web domain or e-mail domain in the text to its organization (27 of the 77 wrong names
     whose issuer is unwritten carry a domain in their text).

   Sources:
   - The US .gov domain list from CISA (`cisagov/dotgov-data`, `current-full.csv`, updated
     daily) maps every .gov domain to its registrant organization. Checked that it exists and
     what it holds. Its licence was **not** found stated. An older GSA copy said 17 U.S.C. 105
     (public domain); confirm before shipping.
   - Wikidata (CC0) has government bodies and their parent organizations.
   - GOV.UK's organisation register has UK bodies.

   Kept to public bodies it is small: tens of thousands of rows.
3. **A provenance class for a derived issuer.** Today a party must be quoted. An issuer from
   the table would rest on a cited cue (the domain's line, the division's line, the OCR'd
   band), not on the organization's words. It should be shown as such in review ("Issuer
   from web address"), and should never file unattended until it has been measured.

This is the one direction that raises the ceiling rather than moving names around under it.

### 2.3 A calibrator and a risk-controlled gate (measured here / reported)

**Measured here, set 11, five folds grouped by series** (no series in both training and
test). Features ATLAS already has:

- the least and mean date and party token probability;
- the least and 10th-percentile probability over the whole reply;
- each review reason, as a flag;
- the document class;
- the page count.

| Ranker | AUROC (right name) | Not exactly right among the 27 / 50 / 80 most confident |
|---|---:|---|
| Least date/party token (today's gate signal) | 0.602 | 16 / 31 / 52 |
| Logistic regression | 0.692 | 9 / 26 / 41 |
| Boosted trees, depth 3 | 0.733 | 12 / 23 / 35 |

This is one set of 253 names, and "not exactly right" counts minor names too. It shows the
signal exists. It is not a gate to ship.

**Reported.**

- An extraction study combining log-probability statistics, rule and checksum validators
  and a layout prior in a small boosted model reports AUROC rising from 0.54–0.74 to
  0.90–0.99. At no more than 10% error it auto-approves 39–71% of fields, against 0.1–7% on
  the native signals (OCBC, arXiv 2609.20110). Its failure cases are this project's:
  recipient taken for vendor, print timestamp for issue date, person for company.
- ExtractConf (arXiv 2606.24420) reports that about 165 in-domain labels suffice for the
  calibration layer.
- Kotte (arXiv 2606.29054) has two findings:
  - With base error μ and a target α, any valid gate must send at least (μ−α)/(1−α) of
    items to review. At set 11's 67.6% error and α = 0.10 that is 64%, whatever the gate.
  - Heuristic thresholds broke their risk target in 7.5–12.5% of settings.
- Learn-then-Test (arXiv 2110.01052) and conformal risk control (arXiv 2208.02814) pick a
  threshold with a finite-sample bound. That is the question every prereg here asks by hand.

**Proposal.**

1. Train the calibrator on the development recordings (InternBench and real sets 1 to 6, with
   9 to 11 now seen).
2. Freeze it in Rust as a few dozen weights.
3. Choose its threshold with Learn-then-Test on a separate calibration split.
4. Judge it on a fresh set under a rule about its own change.

Per-field targets (date, issuer) are more feasible than whole-name targets, and they match
what review shows.

**Two cheap features to add first** (reported, speculative here):

- **Margins on the answer span only.** Orgad et al. (arXiv 2410.02707) find the error
  signal sits on the exact answer tokens. Here the reply-wide margin was useless (AUROC 0.50)
  because the scaffold dominates it.
- **Teacher-forced alternatives.** Score "issuer: X" against "issuer: Y", or each date in
  the document as the issue date, under one shared stem on the cached prefix (Guo et al.,
  arXiv 2609.33179).

The second needs a branchable state. llama-server's hybrid-model cache resumes only at an
exact prefix, so it is a short second request after the document, not a free read.

### 2.4 Sender memory deserves a second, fair run (measured here)

On set 11 sender memory:

- filed 21 more names, 20 right, 1 minor and none really wrong;
- changed nothing on the one-offs.

It failed rule 2 because the comparison engine's own three wrong filings break the 10% bar.
The set-11 report already says the rule should have been about the candidate's change. Do
that on a fresh set with series. Also note that series concentrate the "never written"
issuers above, so sender memory and 2.2 interact: an issuer confirmed once for a sender
could be offered for the next document from that sender.

### 2.5 Zone tags in the digest (reported / speculative)

The worker already knows each block's box. The engine's rules already find the letterhead,
the inside address, the signature block and court captions. The model sees none of that;
it sees line ids.

Proposal: a two- to four-token zone tag on each digest line (`[head]`, `[addr]`, `[sig]`,
`[foot]`), so the model reads the structure the rules repair after the fact.

Evidence is mixed:

- LMDX (arXiv 2309.10952) lost 15 points without coordinates, but on a fine-tuned model.
- LayIE-LLM (arXiv 2502.18179) gained 1.8 F1 from coordinates.
- Coordinates as raw text hurt an untuned Llama-2-7B (LayTextLLM, arXiv 2407.01976).

Zones are coarser than coordinates and named in words, which is the variant most likely to
help an untuned model. It is a prompt change, so it needs a new recording and a
preregistered run. Its natural partner is the LoRA in 2.6, which would learn to use the
tags.

A small layout detector could supply the zones on scans: PP-DocLayoutV4 (Apache-2.0,
2026-12-03, checked on the Hub) has header, header image, footer and title classes, and an
official ONNX file of about 137 MB. It has no signature or inside-address class.

### 2.6 Fine-tuning, now practical (reported / checked)

The October note called this the largest lever and stopped at budget and licensing. Both
are now answered.

**Teachers whose terms allow training a distributed model.**

| Model | Licence and terms |
|---|---|
| Qwen3.5-397B-A17B and 122B-A10B | Apache-2.0 |
| gpt-oss-120b | Apache-2.0; its usage policy asks only for lawful use |
| DeepSeek V3.2 / V4.1-Flash | MIT; the R1 card names distillation as allowed |
| GLM-4.6 and GLM-5.3-Flash | MIT |

Avoid two:

- **Llama 3.3:** a model trained on its outputs must carry "Llama" in its name.
- **Kimi K2.x:** its attribution clause may or may not reach a derivative.

**Teacher cost.** On HF Jobs an H200 is $5 an hour. Labelling 20,000 digests with two
teachers is estimated at tens of dollars each (reported estimate, not measured).

**Data.**

- SEC staff letters (EDGAR `UPLOAD`, US government works). Filers' replies are not
  government works.
- The Federal Register and CourtListener's court-made documents (public domain).
- GOV.UK publications (OGL v3, commercial use allowed).
- CUAD and ContractNLI (CC BY 4.0).
- `alea-institute/kl3m-data-edgar-8-k` (CC BY 4.0, every 8-K exhibit including charter and
  bylaw amendments): the corporate-records paper the November research found missing.
- FinePDFs, for invoices and minutes by domain. ODC-By covers the compilation, not the
  documents.

Exclude the UCSF industry documents and anything CC BY-NC.

**Tooling (reported / checked).**

- Unsloth supports Qwen3.5 and advises bf16 LoRA, not QLoRA. About 10 GB of VRAM for the 4B.
- llama.cpp fixed the Qwen3.5 LoRA converter in PR 28324. Issue 33843 was still open on
  2026-12-07: adapters on the linear-attention tensors fail to load, because the base GGUF
  stores them merged.
- So: train only the full-attention q/k/v/o and the MLP projections. Build both a runtime
  `--lora` adapter and a merged Q4_K_M, and compare them. Avoid rsLoRA (issue 31879).

**Evidence a tuned 4B can match an untuned 9B (reported).**

- arXiv 2606.08051: LoRA on Qwen3.5-4B reached 96.6 F1 from 75.8 untuned, level with a
  tuned 8B. Rank 8 was enough.
- arXiv 2612.05231: LoRA overtakes in-context examples on 4B models from about 100 labels.

None of these is document naming, so the sealed sets decide.

**Pilot.**

1. About 5,000 digests made by ATLAS's own digester from the sources above, deduplicated
   against every gold set by fingerprint and by sender.
2. Labels kept only where two teachers and the validator agree.
3. A 4B LoRA.
4. A preregistered run on a fresh set against the same-run 9B, under the switch rule in
   [`research-2026-11.md`](research-2026-11.md) section 1.

Train the side and date-role errors in on purpose: over-sample letters with a picture
letterhead, hearing notices and staff-signed regulator letters.

Risks:

- The teachers may share the issuer/recipient bias. Check their agreement with the gold on
  a development set first.
- An adapter trained in bf16 on a Q4 base loses something. Measure it.
- Public paper is not the user's private mail.
- Before distributing weights, get a legal read on filer-written and crawled documents.

### 2.7 Models (checked on the Hub, 2026-12-08)

| Model | What it is | Verdict |
|---|---|---|
| Cloudflare/clairic-flash (2026-11-18) | Apache-2.0, Qwen3.5 9B fine-tuned to fill typed fields, with per-field confidence and a null probability | Same base and size as the 9B, so a near drop-in screen. The research pass reports that the GGUF drops the typed head (llama.cpp PR 33729 open), so only its text output would be tested. Worth one `candidate-bench` run |
| internlm/Intern-Decision-4B, jaredpalmer/kev-4b | Apache-2.0 "decision" models on Qwen3.5 4B that score a fixed set of choices with calibrated probabilities | A candidate second reader for one question ("which of these parties issued it?"), not a namer. The research pass reports that llama.cpp merged a decision endpoint on 2026-10-02 (PR 29818). Since checked: b11946 has it (`/v1/systemone`), and the 9B can be read the same way; see [`decision-models-2026-12.md`](decision-models-2026-12.md) |
| microsoft/Aion-1.0-Instruct-2.3B (MIT, 2026-12-03) | Small instruct model | Not in mainline llama.cpp (reported). Smaller than the quick tier. Skip |
| nvidia/Nemotron-3.5-Bolt-E2B | Sibling of the rejected E4B | Skip |
| tencent/WePocketModel1.0-4B | Apache-2.0, qwen3_5 architecture | No instruction-following scores published (reported). Low priority |
| GLiNER2.5 (fastino, Apache-2.0, 74M to 287M) | Span and person/organization model | The candidate for person-versus-organization from the November note, now in a smaller form. The `gliner2` Rust crate's support for 2.5 is unverified. `fastino/GLiDE` carries a $10M revenue cap: reject |

## 3. Speed (reported; none measured here)

| Experiment | Expected gain | Why | Risk |
|---|---|---|---|
| Opt the llama-server child out of EcoQoS | Large where Windows throttles, nothing elsewhere | Call `SetProcessInformation(ProcessPowerThrottling)` with the execution-speed control bit set and the state bit clear, straight after `CreateProcess`. ggml clears thread-level throttling for its workers (PR 12995), not the process's classification. Also measure P-cores only on Meteor Lake, where all-core barriers run at the low-power cores' pace | None functional. It is the battery figure the November note could not take on a runner |
| Repack on, with `GGML_CPU_ALL_VARIANTS` | +10–30% prefill reported for the Q4_K repacked GEMM on AVX-512 (PR 12829) | `--no-repack` turns off the repacked Q4_K kernels on every CPU. PR 29397 (AVX-512 VNNI, still draft) only helps Zen 4 and 5, and only with repack on | Memory and load time; the reason `--no-repack` was chosen must be re-read first |
| `-c 4096` with a fallback to 8192 | About 128 MiB (8 attention layers of 32 in Qwen3.5 9B hold a KV cache) | The largest recorded prompt is 2,827 tokens | Small |
| Check `--ctx-checkpoints` and `--cache-ram` defaults | Possibly hundreds of MiB | The app does its own slot save and restore | Unverified defaults |
| Vulkan on the integrated GPU | Prefill 2–5× (reported, unmeasured for this model) | A Gated DeltaNet shader exists | Qwen3.5 output corruption and Lunar Lake instability reported. Shared memory may double the footprint |
| ik_llama.cpp | Unknown for a dense 9B | MIT licence, fused delta-net | Community Windows builds; server API drift |

Already in the build or rejected, unchanged upstream:

- n-gram speculative decoding;
- MTP drafting (a net loss on Qwen3.5 9B where reported);
- OpenVINO (in progress);
- NPUs (no Qwen3.5 path with grammar and log-probabilities).

A note for anyone revisiting the reply cost: on the InternBench recording about a third of
reply tokens are keys, punctuation and line ids the grammar nearly forces (a crude count
here). Generating them in one batch ("jump-forward" decoding) would save at most about 5% of
a document's time at the recorded prefill and decode rates. It needs a server feature that
does not exist. Not worth it now.

## 4. Process: a cheaper path to statistical power

The preregistered held-out runs are this project's best habit. Their limit is that each
costs a set, and sets 9 and 10 could not decide a 10% bar (set 11's prereg says so). Three
changes would make each set worth more:

- **Rules about the candidate's change, as paired comparisons.** The set-11 report draws the
  same conclusion. A McNemar-style count of names the candidate fixes against names it
  breaks needs far fewer documents than an absolute rate on everything filed.
- **Calibrator thresholds by Learn-then-Test.** The bound is computed, not argued, and the
  same calibration split serves every later gate change.
- **Gold drafted by the open teachers of 2.6, then adjudicated by a person.** The blind
  second reading stays human. The first draft stops being the bottleneck on set size.

## What was not verified

- Every model, paper and llama.cpp item outside section 1 comes from the research passes.
  Five model repositories were opened on the Hub to confirm they exist, with their licences
  and dates: clairic-flash, kev-4b, Intern-Decision-4B, PP-DocLayoutV4 and Aion. Paper
  results are the authors'. The llama.cpp items come from search results, not diffs: GitHub
  pages outside this repository were not reachable from this session.
- The licence of `cisagov/dotgov-data` was not found.
- Section 1 is one replay of one set that has been seen, scored by the bench and not read by
  hand. "Not exactly right" in 2.3 includes minor names.
- The calibrator was fitted and tested within set 11 only.
