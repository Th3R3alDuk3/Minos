# Backlog

Open work, numbered so the other docs can refer to items.

1. **Decide the monitor rules.** Hate and harassment, Prompt injection and Personal
   data run in `monitor` mode. Read their scores in the log for a week, then switch
   each to `block`, adjust its `threshold`, or remove it. They are not free: each
   costs a classifier call per message and per Open WebUI task
   ([operations.md](operations.md#capacity)).
2. **Test alternative 1: pplx-decider v1.3** (Perplexity; effort: large). Higher scores
   than Shieldstral, and maybe all rules in one pass: 7 classifier calls per check
   would become 1 ([classifiers.md](classifiers.md)). Start with Flash (4B), then 27B
   if more VRAM is available.
   - **Unknown:** its languages, tricks and our topic rules; its speed self-hosted;
     whether one pass really shares the text across questions.
   - **Serving:** vLLM cannot run it (noncausal attention, a separate answer head). It
     runs only in Perplexity's PyTorch package `pplx_decider`, which has no HTTP
     server, and one `Decider` handles one call at a time. One pass for all rules
     needs `mode="isolated"` (1.5–2.2 % of top answers differ slightly); `fast=True`
     compiles it for 9–18 times the speed.
   - **Steps:**
     1. Make the classifier swappable: a `Classifier` protocol with
        `yes_probability`, which `Shieldstral` already fits; a `PplxDecider` client;
        a setting `MINOS_CLASSIFIER`; one rules file per classifier, because
        thresholds and queries are calibrated per model.
     2. Wrap `pplx_decider` in a small HTTP server. On a 16 GB GPU, pause Shieldstral
        for the test.
     3. Run `test_live.py`, the cases in `test_monitor.py`, then `load.py`.
     4. Only if it wins: send all rules for one text in one request, which is where
        the GPU saving comes from.
   - Switch only if it misses less at the same false positives and the load test
     improves. Verify the license on Hugging Face first.
3. **Test alternative 2: GLiDE 27B** (Fastino; effort: medium). The best scores, but
   it needs one 80 GB GPU and, for larger companies, a license agreement
   ([classifiers.md](classifiers.md#decision-models)). Same unknowns and test as item
   2, plus how many questions one pass answers: at 9 times Shieldstral's size, it only
   lowers the GPU load if one pass answers all rules.
4. **Evaluate Nemotron 3.5 Content Safety** (effort: medium) for other languages: far
   ahead of Shieldstral on the multilingual benchmark RTP-LX, but weaker in English and
   slower ([classifiers.md](classifiers.md#guard-models)). Needs a client for its
   prompt format, a score from the logprob of the "unsafe" label, and a policy text per
   rule.
5. **Second stage with gpt-oss-safeguard** (effort: large): a reasoning classifier for
   borderline scores, for example 0.3 to 0.7, on its own GPU
   ([classifiers.md](classifiers.md#guard-models)).
6. **Look again in March 2027.** Decision models change monthly. Look for language
   documentation of the decision models, a Shieldstral update, and whether HaloGuard
   2.0 and DynaGuard take free-text policies in many languages.
7. **Long inputs.** The chat models take up to 262k tokens, but the guard blocks a
   paste above about 64 kB (`MINOS_MAX_BYTES`), because every rule reads the whole
   text and one long paste stalls every other user
   ([operations.md](operations.md#capacity)). Long chats are not affected, only long
   pastes, file contents and tool results. Raising the limit needs fewer passes, not a
   bigger number: one pass for all rules (item 2), a second GPU, or fewer input rules
   (item 1).
8. **Close the gaps in [attacks.md](attacks.md)** (effort: medium each):
   - **Violence on answers:** crescendo, forged history, payload splitting and
     many-shot all end in the model's answer, which Violence does not check. Calibrate
     a query for answers that does not flag `kill -9`, then add `response`.
   - **Edited or forged history:** old messages only reach the keywords. Scores cached
     by a hash of each text would let the classifier judge every message once, so
     edited ones get judged too. Unlike the score cache rejected for speed
     ([design.md](design.md#rejected)), this one is for coverage.
   - **Best-of-N, many-shot, payload splitting, low-resource languages:** test the
     alternatives (items 2–4) against them.
9. **Adaptive answer windows** (effort: medium). Fixed windows trade smooth streams
   against GPU load. Checking all text that arrived while the previous check ran would
   keep windows small when the GPU is idle and grow them under load, without tuning
   `MINOS_WINDOW_BYTES`. Needs the check to run alongside reading the stream.
