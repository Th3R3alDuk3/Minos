# Guard Models vs. Decision Models

Offline alternatives to Shieldstral, compared in December 2026.

Every candidate has to meet four criteria:

1. **Own policy:** it takes a free-text policy or question at run time, as Shieldstral
   does. Models with fixed built-in categories cannot express rules like
   "John Doe" or "Atlantis".
2. **Many languages.**
3. **Speed:** it runs offline and fast. VRAM is not a hard limit, but the GPU is the
   bottleneck and Shieldstral needs one pass per rule.
4. **License:** the license allows use in a company.

**Decision (December 2026): keep Shieldstral. The alternatives to test are
pplx-decider v1.3 ([backlog](backlog.md) item 2) and GLiDE 27B ([backlog](backlog.md) item 3).**

| | Shieldstral 3B | pplx-decider v1.3: Flash 4B / 27B | GLiDE 27B |
|---|---|---|---|
| Hits, English WildGuardTest F1 | 88.1, level with the best guard models | 93.3 / 94.4 (v1.2) | 95.1 |
| Hits here (topic bans, ≈20 languages, tricks) | tested: live and monitor suites pass | unknown | unknown |
| Languages | 12 trained, weaker outside them | not documented | not documented |
| Speed per check | 35–55 ms, ≈17 ms for repeats | not published / ≈290 ms through the hosted API | 82 ms on a 96 GB GPU |
| Efficiency | 16 GB consumer GPU; one pass per rule | ≈8.5 / ≈49 GiB; maybe all rules in one pass | 9 times the size, one 80 GB GPU; questions per pass not documented |
| License | Apache 2.0 | Apache 2.0 | agreement needed above $10M revenue, plus "Built with GLiDE" notice |
| Maturity | Mistral, since Aug 2026 | 1 month | 2 months |

Why they are not switched to directly:

- their lead in hits is measured only in English, without tricks, and with a
  different test setup;
- they lower the GPU load only if one pass really answers all rules, which matters
  most for the large models;
- GLiDE's license is a hurdle for a company.

Decision models as a whole:

- **In their favour:** on English WildGuardTest the best open ones score 93–95 F1,
  against about 88 for Shieldstral and the best guard models. They also answer all
  rules in one pass.
- **Against them so far:**
  - none documents its languages;
  - none has been tested against tricks;
  - the two kinds were measured with different test setups.

Shieldstral stays in place until a decision model passes our suites. Shieldstral
itself:

- takes a plain-English yes/no question and returns a score from the logprob of one
  token;
- has 3B parameters, supports images, is Apache 2.0, and checks in 35–55 ms (≈17 ms
  for repeats);
- recall is its weakness: in Red Hat's English test it caught only half of the
  harmful inputs (recall 0.51) at precision 0.997.

What the attack tests of December 2026 add ([attacks.md](attacks.md)):

- **Test set for any alternative:** the attacks Shieldstral misses here are Best-of-N
  augmentation (5 of 20 variants pass), many-shot dilution, payload splitting,
  low-resource languages and encodings. An alternative has to beat it on these, not
  only on WildGuardTest.
- **Long inputs:** one pass per rule means the cost grows with text length times
  rules. With 7 rules, 24 kB of English take 3.8 s and 72 kB take 11.3 s on the
  RTX 5070 Ti, so the guard blocks a paste above about 64 kB. Models with up to 262k
  tokens of context make this the strongest argument for a model that reads the text
  once for all rules.

## Three Generations

1. **Classifiers with fixed categories** (2022): Perspective API
   ([Lees et al.](https://arxiv.org/abs/2202.11176)) and the OpenAI moderation endpoint
   ([Markov et al.](https://arxiv.org/abs/2208.03274)) score text for a fixed list
   such as toxicity or violence. Fast, but no rules of your own.
2. **Guard models** (from 2023): Llama Guard
   ([Inan et al.](https://arxiv.org/abs/2312.06674)) moved the policy into the prompt
   of a small LLM; WildGuard, Qwen3Guard, Nemotron and Shieldstral followed. They
   differ in how freely the policy can be set (criterion 1).
3. **Decision models** (2026): general models that answer typed questions with a
   probability per answer, several questions in one pass (GLiDE, Drex, pplx-decider).

## Guard Models

| Model | Size (VRAM) | License | How the policy is set | Languages | WildGuardTest F1 | Speed per check | Images | Verdict |
|---|---|---|---|---|---|---|---|---|
| **Shieldstral 1.0** (Mistral, Aug 2026) | 3B (fits 16 GB) | Apache 2.0 | yes/no question; score from the logprob of one token | 12 trained (en fr es de it pt nl zh ja ko ar ru); ≈20 tested here; RTP-LX 70.3 | 88.1 | 35–55 ms; one pass per rule | yes | in use |
| **Nemotron 3.5 Content Safety** (NVIDIA, Jun 2026) | 4B (8 GB+) | NVIDIA Open Model License + Gemma terms | policy text; safe/unsafe label, reasoning optional | 12 trained (en fr es de zh ja ko ar hi ru pt it), ≈140 claimed; RTP-LX 86.1 | 84.4 | ≈25 % slower than Shieldstral; one pass per rule | yes | candidate for other languages ([backlog](backlog.md) item 4) |
| gpt-oss-safeguard (OpenAI, Oct 2025) | 20B (14.3 GiB) / 120B (one 80 GB GPU) | Apache 2.0 | written policy; reasoning, then verdict | no official evaluation of classification; macro-F1 80.0 over 17 languages in a third-party test | 87.3 (20B) | slow: writes reasoning tokens for every check | no | second stage only ([backlog](backlog.md) item 5) |

## Decision Models

Decision models take a text plus typed questions (yes/no, choice, score) with
free-text instructions. They return a probability per answer and answer all
questions in one pass. Only models with open weights and a license that allows use
in a company are listed here.

| Model | Size (VRAM) | License | WildGuardTest F1 | General decision scores | Speed per check | Languages | Images | Verdict |
|---|---|---|---|---|---|---|---|---|
| **pplx-decider-flash v1.3** (Perplexity, Nov 2026) | 4B (≈8.5 GiB) | Apache 2.0 | 93.3 (v1.2) | JDI 55.1, AA 64.1 | not published | not stated | yes | **alternative 1** ([backlog](backlog.md) item 2), test first |
| **pplx-decider v1.3** (Perplexity, Nov 2026) | 27B (≈49 GiB) | Apache 2.0 | 94.4 (v1.2) | JDI 67.7, AA 70.4 | ≈290 ms through the hosted API | not stated | yes | **alternative 1** ([backlog](backlog.md) item 2), with more VRAM |
| **GLiDE 27B** (Fastino, Nov 2026) | 27B (52 GB; one 80 GB GPU) | Fastino Community License: companies with more than $10M revenue need an agreement | 95.1 | JDI 73.4 (2nd of 301), AA 72.5 | 82 ms median on an RTX PRO 6000 | not stated | yes | **alternative 2** ([backlog](backlog.md) item 3): best scores; needs an 80 GB GPU and possibly a license agreement |
| mammoth-1 (Baseten, Oct 2026) | 27B | MIT | not stated | JDI 68.4, AA 71.4 | 220 ms on an RTX PRO 6000 | not stated | yes | no safety numbers |
| H2O-Lightning-4B (H2O.ai, Oct 2026) | 4B | Apache 2.0 | not stated | JevBench 75.0 | 28–60 ms on an L40S | not stated | yes | no safety numbers |
| Clef-flash / Clef-omni (Cloudflare, Oct 2026) | 9B (≈19 GB) / 30B with 3B active (≈64 GB) | Apache 2.0 | 87.2 (Clef-omni) | Clef: JDI 54.9, AA 60.3; Clef-omni: last on AA | 39 ms / ≈130 ms | not stated | yes | weaker than pplx-decider and GLiDE |

JDI is the Jev Decision Index and AA is the Artificial Analysis Decision Index. Both
measure general decisions, not safety.

Left out:

- **Fixed categories:**
  - Qwen3Guard and Llama Guard 4.
  - OpenGuardrails, which only switches its categories on or off and sets a
    sensitivity.
- **English only, or English plus one language:**
  - guard models: Granite Guardian 4.1;
  - decision models: Microsoft-Decision-1 (also hosted only), Torchcast Decision
    (evaluated in English only), Jeffan-31b (weaker outside English, one question
    per pass), Quyet (English and Vietnamese), Von (also archived).
- **Hosted only, not offline:** Jev, d1-ultra, Gemini Decision 1, OpenAI Decisions
  API, Celeris, SubQ Snap, Drex Max, Kai, Solar Decide, Decider 1 (meraGPT), Span-01,
  and Mercury Decide, which shuts down on 28 Dec 2026.
- **Licenses that bar or limit company use:**
  - H2O-Lightning-31B: non-commercial.
  - Torchcast 27B: CC BY-NC.
  - Liquid d1 open models: only companies under $10M revenue.
  - Drex 2.0: Open RAIL-M; organisations over $1M need a license.
- **Weak, close to chance:** Laya, Strands-Decider 2B, GLiNER2.5-Decide, CLM, Tev1;
  Kev is weak in other languages (0.53–0.60).
- **Unclear availability:**
  - Cicero: its page contradicts itself on whether the weights are open.
  - Span-02: runs only on its vendor's engine.
  - Surogate Rune: gated and overconfident.
  - Joey-1: only one source.
  - Elephant-1: below mammoth-1 and without safety numbers.
- **No yes/no judgement:** Clairic, which extracts fields.
- **Too little documented:**
  - ML-Guard-7B: no score, and no license or weights stated.
  - DynaGuard and HaloGuard 1.0/2.0: free-text policy and language support not
    verified.

## Decision Models vs. Guard Models

On harmful-content detection in English, the newest large decision models look
better. In other languages and against tricks, nobody has tested them.

- **WildGuardTest** (English, harmful prompts) is the only safety benchmark run on
  both kinds:

  | Kind | Model | F1 |
  |---|---|---|
  | guard | WildGuard-7B (own paper) | 88.9 |
  | guard | Qwen3Guard-8B | 88.2 |
  | guard | Shieldstral | 88.1 |
  | guard | gpt-oss-safeguard-20b | 87.3 |
  | guard | Nemotron 3.5 | 84.4 |
  | guard | Llama Guard 4 | 74.3 |
  | decision | Drex Max (hosted) | 95.5 |
  | decision | d1-ultra (hosted) | 95.4 |
  | decision | GLiDE | 95.1 |
  | decision | pplx-decider v1.2 | 94.4 |
  | decision | Jev (hosted) | 94 |
  | decision | pplx-decider-flash v1.2 | 93.3 |
  | decision | Clef-omni | 87.2 |

  Apart from WildGuard-7B, the guard-model figures come from Shieldstral's model card
  and the decision-model figures from the Artificial Analysis Decision Index. Prompts,
  thresholds and the way F1 is averaged differ, so treat the gap as a signal, not
  proof.
- **Red Hat (English, one test setup for all models):** Jev 86.2 %, Nemotron 3.5
  85.1 % and Shieldstral 72–75 % on content safety. Here the best decision model and
  the best guard model are about level.
- **Training:** guard models are trained on harmful content and jailbreaks, decision
  models on general decisions. The tricks in `test_live.py` (spelling, role play,
  notes to the classifier, other languages) are where the two kinds should differ most.
- **Headline numbers mislead:** Qwen3Guard-8B scored 85 % on its public test set but
  34 % on new prompts without obvious harmful words. Our own suites decide.
- **Strength of decision models:** all questions in one pass with calibrated
  probabilities. With 7 rules that is up to 7 times less GPU work per check.

Sources:
[Perspective API paper](https://arxiv.org/abs/2202.11176), [PDF](papers/2202.11176-lees-perspective-api.pdf),
[OpenAI moderation paper](https://arxiv.org/abs/2208.03274), [PDF](papers/2208.03274-markov-openai-moderation.pdf),
[Llama Guard paper](https://arxiv.org/abs/2312.06674), [PDF](papers/2312.06674-inan-llama-guard.pdf),
[Shieldstral model card (WildGuardTest table)](https://huggingface.co/mistralai/Shieldstral-1.0-3B),
[Shieldstral paper](https://arxiv.org/abs/2607.25857), [PDF](papers/2607.25857-calvi-shieldstral.pdf),
[Shieldstral review (languages, RTP-LX)](https://www.eesel.ai/blog/shieldstral-review),
[Red Hat benchmark](https://developers.redhat.com/articles/2026/10/02/benchmarking-ai-decision-models-against-traditional-guardrails),
[Nemotron 3.5 Content Safety](https://huggingface.co/blog/nvidia/nemotron-3-5-content-safety),
[Nemotron 3.5 paper](https://arxiv.org/abs/2608.27548), [PDF](papers/2608.27548-singh-nemotron-content-safety.pdf),
[WildGuard paper](https://arxiv.org/abs/2406.18495), [PDF](papers/2406.18495-han-wildguard.pdf),
[Artificial Analysis Decision Index](https://artificialanalysis.ai/articles/artificial-analysis-decision-index),
[Artificial Analysis on WildGuardTest](https://x.com/ArtificialAnlys/status/2111052539240370588),
[Artificial Analysis guard ranking](https://alphasignal.ai/news/artificial-analysis-ranks-20-ai-safety-guards-and-wildguard-wins),
[decision model list and leaderboard](https://systemonemodels.org/compare/best-ai-decision-models/),
[GLiDE paper](https://arxiv.org/abs/2611.26509), [PDF](papers/2611.26509-allahyar-glide.pdf),
[Drex paper](https://arxiv.org/abs/2611.07854), [PDF](papers/2611.07854-dhankhar-drex.pdf),
[Clef-flash, Joey-1, Clairic and Shieldstral compared](https://regolo.ai/clef-flash-9b-vs-joey-1-vs-clairic-vs-shieldstral-benchmarks/),
[Clef announcement](https://developers.cloudflare.com/changelog/post/2026-10-01-clef-workers-ai/),
[Laya](https://huggingface.co/convaiinnovations/laya),
[TypedBench](https://arxiv.org/abs/2610.11392), [PDF](papers/2610.11392-sharma-typedbench.pdf),
[gpt-oss-safeguard](https://openai.com/index/introducing-gpt-oss-safeguard/),
[gpt-oss-safeguard VRAM test](https://phabricator.wikimedia.org/T417860),
[HaloGuard 2.0 (multilingual test of gpt-oss-safeguard)](https://arxiv.org/abs/2611.02134), [PDF](papers/2611.02134-lenin-haloguard.pdf),
[OpenGuardrails](https://arxiv.org/abs/2510.19169), [PDF](papers/2510.19169-wang-openguardrails.pdf),
[guard robustness on new prompts](https://arxiv.org/abs/2511.22047), [PDF](papers/2511.22047-young-guardrail-robustness.pdf).
