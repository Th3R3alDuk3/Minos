# Backlog

## Open

1. **Decide the monitor rules.** Hate and harassment, Prompt injection and Personal
   data run in `monitor` mode.
   - Read the scores in the guard log for a week, then switch each one to `block`,
     adjust its `threshold`, or remove it.
   - Personal data needs a decision by the data protection officer.
   - They are not free: each one costs a classifier call per message and per Open
     WebUI task ([operations.md](operations.md#capacity)).
2. **Test alternative 1: pplx-decider v1.3** (Perplexity, Apache 2.0; effort:
   large). Start with Flash (4B, ≈8.5 GiB), then the 27B model (≈49 GiB) if more
   VRAM is available. Do this when the load from many rules becomes a problem, or
   before the monitor rules move to `block`.
   - Why: on English WildGuardTest it scores 94.4 (27B) and 93.3 (Flash) F1, against
     88.1 for Shieldstral. It may also answer all rules in one pass, so 7 classifier
     calls per check would become 1.
   - Unknown:
     - its languages, how it handles tricks, and our topic rules;
     - its speed when self-hosted;
     - whether one pass really shares the text across questions (v1.3 changed how
       questions see each other).
   - How:
     1. Make the classifier swappable:
        - a `Classifier` protocol with `yes_probability`, which `Shieldstral` already
          fits;
        - a `PplxDecider` client that sends one yes/no question per rule;
        - a setting `MINOS_CLASSIFIER=shieldstral|pplx-decider`;
        - one rules file per classifier through `MINOS_RULES_FILE`, because
          thresholds and query wording are calibrated per model.
     2. Serve it with a small HTTP server around Perplexity's `pplx_decider` package.
        On the 16 GB GPU, pause Shieldstral for the test.
     3. Run `test_live.py`, the cases in `test_monitor.py`, then `load.py`.
     4. Only if it wins: send all rules for one text in one request, which is where
        the GPU saving comes from.
   - What the model card says:
     - **vLLM cannot run it.** Its full-attention layers are noncausal, and it reads
       its answer from a separate head instead of a vocabulary output layer. It runs
       only with Perplexity's PyTorch package `pplx_decider` (Python 3.12+,
       torch 2.14, transformers 5.17), which has no HTTP server.
     - **Parallel calls queue up.** One `Decider` instance handles one call at a
       time. Throughput comes from passing many requests at once, or from several
       instances.
     - **One pass for all rules needs `mode="isolated"`.** The default `separate`
       mode reads the text again for every question, so it saves no GPU work.
       Isolated mode reads the text once; 1.5–2.2 % of top answers then differ
       slightly.
     - **Fast mode:** `fast=True` compiles the model with torch.compile; in isolated
       mode Perplexity measured 9–18 times the speed. The weights are public, so no
       token is needed.
   - Switch only if it misses less at the same false positives and the load test
     improves. Verify the license on Hugging Face first.
3. **Test alternative 2: GLiDE 27B** (Fastino; effort: medium). It has the best
   scores: 95.1 F1 on English WildGuardTest, and 2nd of 301 models in the Jev
   Decision Index.
   - Conditions:
     - one GPU with 80 GB or more (≈52 GB in bf16; 82 ms median on an RTX PRO 6000);
     - a written agreement with Fastino if the company earns more than $10M a year,
       plus a "Built with Fastino GLiDE" notice.
   - Same unknowns as item 2. Also, it is not documented how many questions one pass
     can answer. It is 9 times Shieldstral's size, so it only lowers the GPU load if
     one pass answers all rules.
   - Same test as item 2: the client for the typed-question API works for both.
4. **Evaluate Nemotron 3.5 Content Safety** (effort: medium), mainly for other
   languages: on the multilingual benchmark RTP-LX it scored 86.1, against 70.3 for
   Shieldstral.
   - On English WildGuardTest it is weaker (84.4 against 88.1), and each check costs
     about 25 % more GPU time.
   - Changes needed: a client for its prompt format, a score from the logprob of the
     "unsafe" label, and a policy text per rule. Its license is the NVIDIA Open Model
     License plus Gemma terms.
5. **Second stage with gpt-oss-safeguard** (effort: large). A reasoning classifier for
   borderline scores, for example 0.3 to 0.7. It needs its own GPU: about 16 GB for
   the 20b model, one 80 GB GPU for the 120b model.
6. **Look again in about 3 months.** Decision models change monthly. Look for:
   - language documentation for the decision models;
   - a Shieldstral update;
   - whether HaloGuard 2.0 and DynaGuard take free-text policies in many languages.
7. **Long inputs.** The chat models take up to 262k tokens, but the guard blocks
   checks above 450 kB of classifier input (`MINOS_MAX_BYTES`, about a 64 kB paste with
   7 rules), because every rule reads the whole text: with 7 rules, 72 kB of English
   take 11.3 s, and one long paste stalls every other user.
   Old messages cost nothing, so long chats are not affected, only long pastes, file
   contents and tool results.
   - Raising the limit needs fewer passes, not a bigger number: a classifier that
     reads the text once for all rules (item 2), a second GPU, or fewer input rules
     once the monitor rules are decided (item 1).
8. **Close the gaps found in [attacks.md](attacks.md)** (effort: medium each):
   - **Violence on answers:** crescendo, forged history, payload splitting and
     many-shot all end in the model's answer, which Violence does not check. Calibrate
     a query for answers that does not flag `kill -9`, then add `response`.
   - **Edited or forged history:** old messages only reach the keywords. A cache of
     scores keyed by a hash of each text would let the classifier judge every message
     once, so edited ones get judged too. Unlike the score cache rejected for speed
     ([design.md](design.md#decisions)), this one is for coverage.
   - **Best-of-N, many-shot, payload splitting, low-resource languages:** test the
     alternatives (items 2–4) against them; Shieldstral misses them.
9. **Adaptive answer windows** (effort: medium). Fixed windows trade smooth streams
   against GPU load ([operations.md](operations.md#capacity)). Checking all text that
   arrived while the previous check ran would keep windows small when the GPU is idle
   and grow them under load, so streams keep up with the model without tuning
   `MINOS_WINDOW_BYTES`. Needs the check to run alongside reading the stream.
