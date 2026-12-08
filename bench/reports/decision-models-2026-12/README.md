# Decision-model pilot, InternBench, Linux CPU, 2026-12-08

The measurements behind [`docs/decision-models-2026-12.md`](../../../docs/decision-models-2026-12.md).
Development data only: InternBench (`bench/gold.json`, `bench/recording.json`). No real set
was read.

## Setup

- Host: cloud Linux, Xeon with 4 vCPUs (AVX-512, AMX). Not Windows, and not the EPYC runner.
- Runtime: llama.cpp b11946 (commit 8ca4060b), built from source, the build ATLAS ships.
- Server flags, every arm: `-t 4 --no-repack -ub 512 -b 2048 --jinja --ctx-size 8192×parallel`.
  ATLAS itself runs `-ub 256 --cache-ram 0 --parallel 1`.
- Models, all Q4_K_M:
  - Qwen3.5-9B and Qwen3.5-4B (ATLAS's own files)
  - h2oai/h2o-lightning-4b-gguf
  - ggml-org/Kev-4B-GGUF
- Questions: two per document, asked of every arm on the same state text and the same
  candidates.
  - **date**: "which of these dates is the ONE date that defines this document". The
    candidates are every date a regex finds in the recorded extraction text, each with its
    line as context (up to 110 characters).
  - **party**: "which of these is the main organization or person this document belongs to
    or comes from". The candidates are the parties the 9B wrote in its recorded reply.
- The state text is the recorded extraction, first 6,000 and last 2,000 characters.
- A question is scored only when its candidates contain a right answer: 69 of 77 documents
  for date, 60 for party. The run took the first 24 documents that have at least one
  question: 22 date questions and 21 party questions.
- Arms:
  - `systemone`: a native decision GGUF on `POST /v1/systemone`, with `--parallel 2` so
    the two questions share the document.
  - `chat`: a plain chat model on `/v1/chat/completions`. The document goes in one user
    turn, the question in the next, with one token and `top_logprobs: 20`, renormalised
    over the option letters. The second question of a document reuses the cached document.
    No temperature was fitted.

## Results

**Accuracy and calibration** (`pilot.py score`):

| Arm | Date right | Party right | Brier of top pick (date / party) | s per document, 2 questions, fresh read (mean of the 17 with both) |
|---|---|---|---|---|
| 9B reply (first party listed) | 22/22 | 18/21 | – | – |
| **Qwen3.5-9B as its own decision model** | 22/22 | 19/21 | 0.001 / 0.118 | 26.4 |
| Qwen3.5-4B as its own decision model | 22/22 | 19/21 | 0.021 / 0.115 | 16.1 |
| h2o-lightning-4b | 22/22 | 19/21 | 0.012 / 0.102 | 25.7 |
| Kev-4B | 20/20 (2 errors, below) | 17/19 | 0.040 / 0.141 | 24.8 |

**Option order** (`pilot.py flips`, the same model with the options reversed, 12
documents):

| Arm | Date picks changed | Party picks changed |
|---|---|---|
| Qwen3.5-9B | 0/10 | 0/12 |
| h2o-lightning-4b | 0/10 | 1/12 |

**Agreement between arms:**

- 9B and h2o differ on 0/22 date picks and 3/21 party picks.
- 9B and 4B differ on 1/22 and 2/21.

**Letter mass:** the chat models put 99.9% or more of the next token's probability on the
option letters in every case. Neither model tried to answer another way.

**Cost of a question after the 9B's own reply** (`followup.py`, 4 documents):

- A is the reply request: the document, then 80 generated tokens.
- B asks the decision question as a chat follow-up: A's turns, the reply as an assistant
  turn, then the question.
- C sends the same text raw on `/completion`, so the prefix matches token for token.

| Document | A: prompt tokens, s | B: tokens re-read (cached), s | C: tokens re-read (cached), s |
|---|---|---|---|
| notice-rent-increase (date, 5 options) | 748, 15.3 | 361 (744), 8.5 | 282 (827), 6.5 |
| invoice-date-in-table (date, 4) | 679, 13.5 | 482 (698), 10.6 | 417 (767), 8.2 |
| invoice-layout-only (party, 2) | 577, 11.7 | 129 (596), 4.0 | 64 (665), 2.1 |
| account-statement (date, 20) | 1,939, 37.9 | 1,346 (1,958), 28.6 | 1,269 (2,041), 26.8 |

- **The document is never read again.** The chat route (B) re-reads the reply, because
  Qwen3.5's template renders a past assistant turn without the empty think block the
  generation prompt had. The cache then rolls back to the start of the reply.
- The raw route (C) re-reads only the question.
- The cost is the question's own length. The date options carry a context line each, about
  60 tokens per option, and that is what makes a 20-option date question cost 70% of the
  document.

**Other timings:**

- In the pilot's own runs, the 9B's second question reused the document 17 of 17 times. It
  re-read a median of 62 tokens in 2.1 s, against 1,127 tokens in 21.6 s for the first
  question. For the 4B, the figures were 1.3 s against 13.2 s.
- Sharing between questions on `/v1/systemone`, with h2o on the same 6 documents:
  - `--parallel 1`: 447 s.
  - `--parallel 2`: 283 s.
  - With one slot, each question re-reads the document (997 tokens, then 779 on the first
    document).
- Peak resident memory:
  - h2o: 3.48 GB (`--parallel 2`, 16k context).
  - Kev: 4.73 GB.
  - The chat arms peaked at 13.0 GB (9B) and 10.1 GB (4B). That is not representative:
    those servers ran with llama-server's default 8 GiB RAM prompt cache, which ATLAS
    turns off. The same cache is why the 9B's reversed run timed 8.9 s per document: it
    restored documents the normal run had cached.

**Errors:**

- Kev answered HTTP 400 on two documents (account-statement, promissory-note): "the
  question and its options (1206 / 1876 tokens) are too large to process, increase the
  batch size (current batch size: 512)". A native decision request must fit the question
  and all options in one ubatch. Under ATLAS's `-ub 256` that limit would bite more often.
- T-Decision-1 0.8B and 2B GGUFs do not load on b11946 ("blk.0.ssm_beta.weight not
  found").

## What this does and does not show

- **The 9B read as a decision model matched the best native decision model** on every
  question here. Its probabilities were the best calibrated on dates, and it did not change
  a pick when the options were reversed. On this sample, nothing justifies a second model.
- **InternBench cannot separate the arms.** Every arm gets every answerable date right, and
  the party question has 21 items with 2 wrong for every arm. So the AUROC figures that
  `score` prints mean nothing here (2 negatives) and are not reported.
- **The party baseline is the first party in the 9B's reply.** It is not the party ATLAS's
  rules lead the name with.
- **One Linux host.** Relative costs should carry over to Windows; absolute seconds will
  not.

## A bug found and fixed during the run

The first chat-arm runs were thrown away. `ask_chat` tested `tok in letters` against the
letters *string*, so a top token that strips to nothing (a space, `**`) matched as a
substring. It was mapped to option A and overwrote A's probability. It now tests against a
set. Every chat result here comes from the corrected code, which also stores the full top-20
tokens so the reading can be checked again. The `systemone` arms do not go through that
code and were kept.

## Reproduce

Serve a model on port 18300 with llama-server b11946, then:

```bash
python3 -I pilot.py run --arm chat --url http://127.0.0.1:18300 --label qwen9b-self --out results/q9.jsonl --limit 24
```

```bash
python3 -I pilot.py run --arm chat --url http://127.0.0.1:18300 --label qwen9b-self-rev --out results/q9-rev.jsonl --limit 12 --reverse
```

```bash
python3 -I pilot.py run --arm systemone --url http://127.0.0.1:18300 --label h2o-lightning-4b --out results/h2o.jsonl --limit 24
```

```bash
python3 -I followup.py --url http://127.0.0.1:18300 --limit 4
```

```bash
python3 -I pilot.py score results/h2o.jsonl results/q9.jsonl results/kev.jsonl results/q4.jsonl
```

```bash
python3 -I pilot.py flips results/q9.jsonl results/q9-rev.jsonl
```

`results/` holds every arm's answers: probabilities and timings, no document text.
