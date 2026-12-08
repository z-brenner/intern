# Decision models for ATLAS: research, December 2026

Status: research and a CPU pilot, 2026-12-08. The question was where "decision" models fit
in ATLAS: what they could replace, how much faster ATLAS would be, and which models are
worth testing. This document follows [`research-2026-12.md`](research-2026-12.md), which
listed decision models as a lead. It does not use set 11.

Each finding says whether it was **measured here** (this session, on a 4-vCPU Linux Xeon,
llama.cpp b11946 built from source), **checked** (read from the source or the primary page
on 2026-12-08) or **reported** (an author's, vendor's or leaderboard's claim not run here).
The pilot's scripts and raw numbers are in
[`bench/reports/decision-models-2026-12`](../bench/reports/decision-models-2026-12/README.md).

## The short answers

| Question | Answer | Confidence |
|---|---|---|
| What is a decision model? | A model read once over a document and a closed list of options. It returns a probability for each option and writes no text. Any chat model can be read this way: the probabilities of the option letters for the next token. A "decision model" is one trained and calibrated for that. | Checked |
| Does ATLAS's runtime support them? | Yes. b11946 has `POST /v1/systemone` for 16 decision model types. A plain 9B answers 501 there, but its letter probabilities can be read on the chat endpoint with no new code in llama.cpp. | Checked in the b11946 source; run here |
| What could they replace? | Mainly the rules. Today about 21k lines of rules (facts, compose, validate) choose among things the 9B already wrote: which date is the document's date, which party leads, what role, which relation. Each of those is a closed choice. They cannot replace the 9B, because names and the subject are open text. | Analysis |
| Will ATLAS be faster? | **Not by adding a decision model.** Prefill is about 77% of a document's time, and a second model has to read the document again. A separate 4B decision model added 26 s per document on average on this host (7–97 s) for two questions, before any model swap. That is no faster than the 9B reading the document itself. Asking the 9B that has already read the document costs only the question: 2.1 s for a short one on this host, about +4% of the 9B's ~52 s per document (estimated). Long option lists cost more. The only route to a real speed-up is a 4B-first cascade with a decision gate. It pays off only if at least 62% of documents can stay on the 4B, and on what is measured so far, the 4B cannot be trusted that often. | Measured here (cost); arithmetic (cascade) |
| Is a decision model more accurate than the 9B? | Not shown. On the 24-document pilot, the 9B read this way matched h2o-lightning-4b on every question (22/22 dates, 19/21 parties), was better calibrated on dates, and changed no pick when the options were reversed. But InternBench is too easy on dates to separate them, and too small on parties. | Measured here, small |
| Which models to test? | First the 9B itself, read as a decision model (no download, no RAM). Then an aLoRA decision adapter trained on the 9B. Only then a separate model: h2o-lightning-4b (native, Apache) and vllm-d3-mini (best independent scores, but non-causal and newer than b11946). | Ranked below |

## 1. What a decision model is, and three ways to get one

A decision request is a state (the document), a question and a list of options. The model
runs one forward pass and reads the probability of each option's code at the last position.
Nothing is generated. The answer is a probability distribution over the options, and a
calibration temperature (stored in the GGUF for native models) makes it a usable confidence.

There are three ways to get one into ATLAS:

1. **A native decision GGUF on `/v1/systemone`.** This is a separate model and a separate
   process: h2o-lightning, Kev, Clef, vllm-d3, granite-switch and others. b11946 knows 16
   types (checked: `common/common.h`, `tools/server/server-decision.cpp`).
2. **The 9B ATLAS already runs, read the same way.** Put the options in a chat turn as
   letters and ask for one token with `logprobs`/`top_logprobs`. Then renormalise over the
   letters and fit one temperature per question on labelled documents. Papers report that
   letter logits on a frozen model are about as good as a purpose-built decision head
   (arXiv 2610.17205; a frozen Qwen3.5-4B scores 81.4% on JevBench, 2610.02076). This was
   run here (the `qwen9b-self` arm).
3. **A LoRA or aLoRA decision adapter on the same 9B.** An aLoRA becomes active only after
   its invocation tokens, so the document's cache from the base model is reused. b11946
   supports it: the server keeps the cache for aLoRA (`server-context.cpp`), and
   `convert_lora_to_gguf.py` writes `adapter.alora.invocation_tokens`. The qwen35 graph
   applies LoRA to the DeltaNet tensors (`wqkv`, `wqkv_gate`, `ssm_beta`, `ssm_alpha`,
   `ssm_out`). Papers report +8 to +16 points over the frozen base for a trained decision
   head (reported). IBM's Granite Switch ships this pattern as a product, and Cloudflare
   describes Clef-flash as a LoRA on a frozen Qwen3.5 9B (reported).

## 2. Where ATLAS makes decisions, and what each could do there

ATLAS's 9B writes one compact JSON reply per document: the type, the date with its role
and line id, the parties with role and id, and the subject. Rules then validate and choose.
The code map (checked in this repository):

| Decision | Where today | Closed set? | What a decision model could do | Verdict |
|---|---|---|---|---|
| Document type | The 9B's `type`, checked in `facts.rs:558-785` (`DocumentClass`, `domain.rs:606-633`) | Yes, an enum | Score the classes with the 9B (way 2). Use the probability as a feature, and as a second opinion where type validation now overrides the reply | **Supplement.** Cheap; type is rarely the failure |
| The document's date | The 9B picks one; `facts.rs:786-1081` picks the winner among date mentions (`index.rs:141-165`) | Yes, once the candidates come from the text | "Which of these dates defines the document?" over the candidates the index already finds | **Supplement, maybe replace part of the winner rules.** InternBench cannot tell (every arm gets every answerable date right) |
| Date role (9 roles) | The 9B's role, `DateRole` (`domain.rs:147-186`) | Yes | Score the roles for the chosen date | Supplement |
| Party role (19 roles) | The 9B's role per party, `PartyRole` (`domain.rs:299-344`), cast in `facts.rs:1109-1873` | Yes | Score the roles per party | Supplement; one question per party costs more |
| Leading party and relation (from / for / to) | Rules in `compose.rs:319-995`; `PartyRelation` is derived, not asked (`domain.rs:190-219`) | Yes, over the parties the 9B wrote | "Which of these is the document from?" and "Is it from, to or about X?" | **The best target.** It is the decision the rules make with the least information. The first was asked here (the pilot's party question); the relation question was not |
| Review gate | Least date/party token probability < 0.7 (`tiers.rs:684`), AUROC about 0.60 | Not a choice; a confidence | Use the decision probabilities as calibrator features beside the rule signals, not as a veto | **Supplement.** Papers that fuse rule signals in a small tabular model report AUROC 0.90–0.99 (2609.20110, reported). The December research's calibrator is the place for these features |
| Escalation 4B → 9B | `escalation_with`, `tiers.rs:622`; off | – | The gate for a cascade (section 3, S6) | The only speed win, and a risky one |
| Names, subject | The 9B writes them | **No**, open text | Nothing. Extract-then-select needs candidates, and the 9B *is* the candidate generator | **Not suitable** |

Two warnings from the papers (reported, not measured here):

- **Option order and naming move the answer.** Kev-4B changes its answer on 38.6% of items
  when the options are swapped. Renaming yes/no flips 32–77% of answers. This pilot measured
  order flips for the 9B and h2o (section 5).
- **Long inputs hurt.** Kev falls from about 78% at 4K tokens to 44% at 64K. ATLAS's
  prompts are under 3K tokens, so this matters less. But the state given to a separate
  decision model must be trimmed the way ATLAS trims its own.

A "none of these" option is needed for extract-then-select (2608.27470 reports that 1K
labelled examples suffice to train one in). The pilot did not have one: it asked only
documents whose candidate list contained a right answer.

## 3. Speed: what it costs and what it could save

### Where the time goes (measured)

The InternBench recording on the EPYC runner (4 threads) is the baseline:

- Median document: 978 prompt tokens prefilled at 15.9 tok/s, which is 61 s. Then about
  90 reply tokens at 4.6 tok/s, which is 19 s. About 80 s in all.
- Prefill is 77% of the time, decoding 21% and the worker 1.6%.

**So a decision model that only removes decoding can save at most about 21%.** And a
decision model that reads the document again adds a second prefill.

On this host (Xeon, 4 vCPUs, `--no-repack`):

- The 9B prefills at 48.5 tok/s and the 4B at 79.4 tok/s, so the 4B is about 1.6× faster.
  The repository's runner data gives about 1.8×.
- Decoding runs at 3.0 tok/s (9B) and 3.3 tok/s (4B).

### Measured in the pilot

Same 17 documents, two questions each:

| Arm | Fresh read, 2 questions (mean s/doc) | Notes |
|---|---|---|
| Qwen3.5-9B, chat, letters | 26.4 | First question 1,127 tokens in 21.6 s (median). The second reuses the document: 62 tokens, 2.1 s |
| Qwen3.5-4B, chat, letters | 16.1 | 13.2 s, then 1.3 s |
| h2o-lightning-4b, `/v1/systemone`, 2 slots | 25.7 | With 1 slot, 1.6× slower (447 s against 283 s on 6 documents) |
| Kev-4B, `/v1/systemone`, 2 slots | 24.8 | Two documents refused: options did not fit one 512-token ubatch |

- **A native 4B decision model is no faster than the 9B reading the document itself.** h2o
  processed 88 tok/s counting the document once per question, which is the plain 4B's rate
  for a single read (86 tok/s). So two slots seem to buy batching, not a single read
  (inferred from timings, not from the source).
- In production the 9B has already read the document, so only the follow-up's cost counts.

The follow-up asked after a real 80-token reply (`followup.py`, 4 documents):

| Route | What is re-read | Short party question | 5-option date question with context lines | 20-option date question |
|---|---|---|---|---|
| Chat follow-up (reply as an assistant turn) | The reply plus the question: the template drops the reply's empty think block, so the cache rolls back to the reply's start | 129 tokens, 4.0 s | 361 tokens, 8.5 s | 1,346 tokens, 28.6 s |
| Raw `/completion` continuation | The question only | 64 tokens, 2.1 s | 282 tokens, 6.5 s | 1,269 tokens, 26.8 s |
| For scale: the reply request's own prompt | – | 577 tokens, 11.7 s | 748 tokens, 15.3 s | 1,939 tokens, 37.9 s |

**The document is never read again.** The cost is the question's length. The context line
on each date option (about 60 tokens) is what makes long lists expensive. Options written
as a value plus ATLAS's line id would be about 10–15 tokens each (estimate, not measured).

### Scenarios

T is today's time per document for the 9B (about 80 s on the runner).

| | Scenario | Cost per document | Verdict |
|---|---|---|---|
| S1 | **Ask the 9B follow-up decision questions** after its reply, in the same chat | Only the question: 2.1 s (+4%) for a short question on this host, against about 52 s for the 9B's own reply (22 s prefill, 90 tokens at 3 tok/s). 6.5–8 s (+13–16%) for a 4–5-option date question with context lines | **Do this first.** Ask only where the field is in doubt (token gate, validation reason, rule conflict) to cut the cost further |
| S2 | Put the candidate options in the main prompt and generate only the subject | Saves 20–30 of 90 reply tokens (about 5–7% of the time) but adds 100–200 option tokens to prefill (about 8–15%). Roughly a wash, and the reply format and grammar change | Not worth the churn |
| S3 | A 4B decision model replaces the 9B for the closed fields | About 2× faster on those fields, but names and the subject are lost, and something must still write them | Not a replacement |
| S4 | A separate decision model as a second reader or gate | Model swap (only one model fits; memory floors are 8 GiB for the 9B and 6.5 GiB for the 4B) plus a full re-read: 26 s per document for two questions with two slots on this host (+50%), about 1.6× that with one slot | **Slower.** Use only offline, as a comparator or teacher |
| S5 | A trained aLoRA decision adapter on the 9B | Like S1, plus a small LoRA matmul cost | Second, once S1 has shown the questions are worth asking |
| S6 | **4B-first cascade**: the 4B reads; a decision gate on the 4B's own reading accepts it or sends it to the 9B | E = 0.55T (4B) + 0.07T (gate) + (1−a)·T (escalations), where a is the share accepted. It beats T only when a > 0.62. a = 0.8 gives −18%; a = 0.9 gives −28% | The only real speed-up, and its condition is not met today (below) |

Why S6 is not ready:

- **The 4B is too often wrong.** On the real sets it filed 14 wrong names of 25 at a token
  threshold of 0.6, and 5 of 12 at 0.7 (`tiers.rs`, the quick model's gate). A gate that
  keeps 62% or more of documents on the 4B at an acceptable error rate needs both a much
  better gate and a better 4B. The December research's LoRA pilot on the 4B is the
  prerequisite.
- **Models must be swapped by batch, not by document.** Only one model fits in memory.
  The design is two passes: the 4B reads the whole batch, then one swap to the 9B for the
  escalated documents. A per-document swap costs model loads that wipe out the gain.

## 4. The b11946 runtime: facts that decide the design (checked)

- **`/v1/systemone` exists** for openjev, lev, kev, nimble, laya, clef, pplx-decider
  (protocol v1), vllm-decision2, vllm-d3, lfm2-d1/-omni, granite-switch, h2o-lightning,
  minicpm-ocr-jev and lfm3-d1/-omni. A stock Qwen3.5 9B answers 501.
- **Questions share the document only across parallel slots.** `server_decision_group_tasks`
  shares a prefix only across up to `n_parallel` slots. With `--parallel 1`, each question
  re-reads the whole state; this was confirmed live (997 tokens, then 779). With
  `--parallel 2`, two questions took 1.3–3× less time per document, 1.6× in total on 6
  documents (measured).
- **A native decision request must fit the question and all its options in one ubatch.**
  Kev refused 1,206- and 1,876-token option lists at `-ub 512` (measured). ATLAS runs
  `-ub 256`.
- **Context checkpoints are made only for completion and chat tasks**, not for decision
  tasks. That is what lets the 9B's chat follow-up reuse the document.
- **`--cache-ram` defaults to 0 for decision models.**
- **LoRA hazards in b11946:**
  - A request without a `lora` field reuses a cache made under another adapter (fixed in
    b12410). ATLAS must always send an explicit adapter list.
  - The RAM cache is not LoRA-aware; ATLAS runs with `--cache-ram 0` anyway.
  - The merged-tensor LoRA failures of issue #33843 apply only after b12343.
- **Some models need a newer build.** T-Decision-1 GGUFs do not load on b11946 ("blk.0.ssm_beta.weight
  not found"; measured here). They are non-causal and need b12695 (commit 4c92c5bf).
  h2o-lightning needs b11773 or later.
- **Router mode** runs each model as its own process, so it does not let two models share
  memory.
- **Templates differ.** Kev puts the state first (`<|fim_prefix|>{{state}}<|fim_middle|>…`),
  and h2o puts the state before the question in the user turn. Kev's temperature is 2.406;
  h2o stores 0.76, 0.91 or 1.05 by option count.
- **Do-it-yourself scoring on any build:** `/completion` with `n_predict: 1`, `n_probs: K`
  and `post_sampling_probs: false` gives probabilities before sampling.

## 5. Pilot on InternBench (measured here)

The first 24 InternBench documents with a question: 22 date questions, 21 party questions.
The same state text and candidates were given to each arm. Details and raw answers are in
the [report](../bench/reports/decision-models-2026-12/README.md).

| Arm | Date right | Party right | Brier of top pick (date / party) | Picks changed with options reversed (12 docs) |
|---|---|---|---|---|
| 9B reply (first party listed) | 22/22 | 18/21 | – | – |
| **Qwen3.5-9B read as a decision model** | 22/22 | 19/21 | **0.001** / 0.118 | **0/22** |
| Qwen3.5-4B read as a decision model | 22/22 | 19/21 | 0.021 / 0.115 | – |
| h2o-lightning-4b (native) | 22/22 | 19/21 | 0.012 / 0.102 | 1/22 |
| Kev-4B (native) | 20/20 | 17/19 | 0.040 / 0.141 | – |

What it shows:

- **The 9B, read through its option-letter probabilities, is as good a decision model as
  the best native one here.** It is better calibrated on dates and steadier under
  reordering. This is what the papers predicted (letter logits on a frozen model match a
  decision head). On this evidence a second model buys nothing.
- **The chat models answer in letters.** 99.9% or more of the next-token mass fell on the
  option letters in every case, with no prompt tricks.
- **Kev is out.** It was weakest, and it refused two documents whose options did not fit
  one ubatch.
- **Accuracy is not settled.** Every arm got every date right, and the party question has
  only 2–3 misses per arm. The arms disagree on 3 of 21 party picks (9B against h2o) and 2
  of 21 (9B against 4B). The pilot settles cost and stability, not which model is more
  accurate where it matters.

A methods note: the first chat-arm runs were discarded for a parsing bug in the pilot (a
substring test let empty tokens overwrite option A). Every number here is from the fixed
code; see the report.

## 6. The model landscape (reported, from boards and cards read 2026-12-08)

The boards:

- Jev Decision Index 0.4.1 (JDI, skill score, generated 2026-12-06)
- JevBench v1.8.29 (JB, Capability)
- S1MB (baseline-adjusted mean, 2026-12-04; it has an Invoice task)
- The JDI vision board (KIE on CORD and FUNSD)

None has contract, legal or long-letter tasks. "Self" means the model card's own number.

| Model | Size (Q4) | Licence | On b11946? | Independent numbers | Verdict |
|---|---|---|---|---|---|
| **h2oai/h2o-lightning-4b-gguf** | 2.71 GB (IQ3_XXS 1.90) | Apache-2.0 | **Yes, native; run here** | JB 74.7 (v1.4.1, not the GGUF's v2.0); not on JDI or S1MB | Best native candidate. The GGUF reads causally, unlike the measured model |
| ggml-org/vllm-d3-mini-GGUF | 3.71 GB | Apache-2.0 | Type present; the GGUF (2026-11-08) postdates b11946, so loading is unverified | JDI 49.97, JB 68.8, S1MB .647 (Invoice .872) | Best independently measured. Non-causal: the whole prompt must fit one ubatch (memory spike) |
| jaredpalmer/kev-4b (ggml-org GGUF) | 3.03 GB | Apache-2.0 | **Yes, native; run here** | JDI 34.93, JB 44.0, S1MB .466 | Weak on the boards and on order flips (38.6%) |
| Cloudflare/clef-flash | 6.73 GB | Apache-2.0 | Yes, native | JDI skill 44.43, S1MB .53 | Decision-only 9B. It cannot sit beside the 9B, and it would replace nothing |
| org2ai/Wald-4B-GGUF | 2.7 GB | Apache-2.0 | Plain letters via its own server | JB 69.3 | 23% of its training tokens are board train splits. Its thinking mode is lost in one pass |
| sky7350/Mica-v0.1-4B | 3.07 GB | Apache-2.0 | Plain lm_head letters, any build | JB 62.3 (on a llama.cpp GGUF) | Q4 agrees with BF16 on only 91.5% |
| t-tech/T-Decision-1 (0.8–9B) | 2B 2.17 GB | Apache-2.0 | **No; fails to load (measured)**, needs b12695 | Self only (Jev public 4B 68.5) | Revisit after a runtime upgrade |
| PelaAI/KnowLine-4B | – | Apache-2.0 | No GGUF | JDI 55.99, S1MB .691 | Convertible in principle (unverified) |
| perplexity-ai/pplx-decider-flash | 5.16 GB (Q8) | Apache-2.0 | No: needs protocol v3 | JDI 55.14 | Skip |
| Qwen/Qwen3-Reranker-0.6B | 0.6 GB | Apache-2.0 | Yes, `/reranking` | Near zero on decision boards | A shortlist step at most |
| NC or revenue-capped: Meteor, Nimble, Starlord, StartLux, Jeff, GLiDE ($10M cap), LFM d1 | – | ✗ | – | Meteor-9B tops JDI ≤10B at 63.55 | **Rejected on licence** |
| GPU-only or custom runtime: wps-decision-1, Valen-1.5, SingVL, torchcast, THX-02, GS1, IVE, cerno | – | Mostly Apache | No | Best KIE scores (wps 94.3/87.8, Valen-9B 96.6/85.0) | Not deployable on Windows CPU |

Audit caveats:

- Board numbers come from the boards' own runs on GPU. None measures documents like
  ATLAS's.
- Several rows show big raw-versus-skill gaps, which point to overfitting: Starlord,
  lg-decision-4b (83.14 vs 43.98) and Valen-1.5-4B.
- h2o's board rows measure earlier versions than the GGUF.
- No Apache LoRA with a GGUF adapter and a plain readout exists for Qwen3.5 9B. An aLoRA
  for ATLAS would have to be trained here.

## 7. What to test, in order

1. **The 9B as its own decision model (S1).**
   - No download and no RAM. The code is a follow-up request per question.
   - Start with two questions: the leading party ("which of these is it from?") and the
     relation (from / to / about the leading party).
   - Fit one temperature per question. Feed the probabilities to the December calibrator
     as features.
   - **Exit criteria:** on development data, the calibrator with these features beats the
     calibrator without them (AUROC and filed-wrong at fixed coverage), and the measured
     cost per question stays at or below the follow-up figure above.
   - **Failure modes:**
     - Option-order bias. Ask both orders, or sort candidates by position in the text.
     - Template re-rendering. The chat route re-reads the reply, because Qwen3.5's template
       drops its empty think block (measured, section 3). The raw `/completion`
       continuation avoids that, at the price of ATLAS writing the template itself.
     - Long option text. Write each option as a value and a line id, not a context line.
     - Questions without a right option. Add "none of these".
2. **A trained aLoRA decision adapter on the 9B (S5).**
   - Train it on the labelled documents for the S1 questions: InternBench plus the
     development sets, never real7/real8.
   - Loading the adapter with the base keeps one process and one model.
   - **Failure modes:**
     - The b11946 cache bug: always send an explicit `lora` list.
     - Too little labelled data: 2608.27470 reports about 1K examples.
     - Overfitting to InternBench's synthetic layouts.
3. **h2o-lightning-4b as an offline comparator and teacher.**
   - It runs natively on b11946, under Apache. Use it to label silver data for (2), or to
     check the 9B's answers on a development set.
   - Not in the per-document path: it adds a model swap and a re-read (S4).
4. **vllm-d3-mini**, only if (1) and (3) disagree a lot.
   - It has the best independent board scores, including invoices.
   - First check that the 2026-11-08 GGUF loads on b11946, and measure the memory spike
     from one ubatch per prompt.
5. **A 4B-first cascade (S6).** This waits on the December 4B LoRA pilot. Without a 4B that
   is right on at least 62% of documents with a gate that can tell, the cascade is slower,
   not faster.

Not now:

- T-Decision-1: does not load on b11946.
- Clef-flash: decision-only, 6.7 GB.
- pplx-decider: needs protocol v3.
- Kev-4B: weak; see the pilot.
- Anything NC or revenue-capped.
- Any GPU-only model.

A llama.cpp upgrade past b12695 would bring T-Decision, the LoRA cache fix (b12410) and the
newer d3 GGUFs. But it is a full runtime requalification for ATLAS, so it is not worth it
for decision models alone.

## What was not verified

- **The pilot is small and synthetic.** It ran 24 InternBench documents, two questions each,
  on one Linux host, not Windows. It shows cost and gross agreement, not accuracy at the
  margins that matter.
- **InternBench dates are too easy** to separate the arms: every arm and the 9B's reply get
  every answerable date right.
- **The party question in the pilot is not ATLAS's leading-party decision.** Its candidates
  are the parties the 9B wrote, and its baseline is the first party in the reply, not the
  party `compose.rs` leads with.
- **Board numbers, model card numbers and paper results** were not reproduced, except
  where marked "measured here". Licences were read from cards.
- **The cascade numbers are arithmetic** from measured per-model times. A cascade was not
  run.
- **llama.cpp items** were checked in the b11946 source. Upstream PR and issue states (for
  example b12410, b12695 and #33843) come from the research pass. GitHub's API for
  ggml-org was not reachable from this session.
