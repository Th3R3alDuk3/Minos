# Backlog

Open work, numbered so the other docs can refer to items.

1. **Decide the monitor rules.** Hate and harassment, Prompt injection and Personal
   data run in `monitor` mode. Read their scores in the log for a week, then switch
   each to `block`, adjust its `threshold`, or remove it. They are not free: each
   costs a classifier call per message and per Open WebUI task
   ([operations.md](operations.md#capacity)).
2. **Test an alternative: GLiDE 27B** (Fastino; effort: large). The best scores, but
   it needs one 80 GB GPU and, for larger companies, a license agreement
   ([classifiers.md](classifiers.md#decision-models)). At 9 times Shieldstral's size,
   it only lowers the GPU load if one pass answers all rules.
   - **Unknown:** its languages, tricks and our topic rules; its speed self-hosted; how
     many questions one pass answers.
   - **Steps:** a client implementing the `ClassifierModel` trait; a setting
     `MINOS_CLASSIFIER`; one rules file per classifier, because thresholds and queries
     are calibrated per model; then the live tests (`live.rs`) and `minos_load`.
   - Switch only if it misses less at the same false positives and the load test
     improves.
3. **Evaluate Nemotron 3.5 Content Safety** (effort: medium) for other languages: far
   ahead of Shieldstral on the multilingual benchmark RTP-LX, but weaker in English and
   slower ([classifiers.md](classifiers.md#guard-models)). Needs a client for its
   prompt format, a score from the logprob of the "unsafe" label, and a policy text per
   rule.
4. **Second stage with gpt-oss-safeguard** (effort: large): a reasoning classifier for
   borderline scores, for example 0.3 to 0.7, on its own GPU
   ([classifiers.md](classifiers.md#guard-models)).
5. **Look again in March 2027.** Decision models change monthly. Look for language
   documentation of the decision models, a Shieldstral update, and whether HaloGuard
   2.0 and DynaGuard take free-text policies in many languages.
6. **Long inputs.** The chat models take up to 262k tokens, but the guard blocks a
   paste above about 64 kB (`MINOS_MAX_BYTES`), because every rule reads the whole
   text and one long paste stalls every other user
   ([operations.md](operations.md#capacity)). Long chats are not affected, only long
   pastes, file contents and tool results. Raising the limit needs fewer passes, not a
   bigger number: one pass for all rules (item 2), a second GPU, or fewer input rules
   (item 1).
7. **Close the gaps in [attacks.md](attacks.md)** (effort: medium each):
   - **Violence on answers:** crescendo, forged history, payload splitting and
     many-shot all end in the model's answer, which Violence does not check. Calibrate
     a query for answers that does not flag `kill -9`, then add `response`.
   - **Edited or forged history:** old messages only reach the keywords. Scores cached
     by a hash of each text would let the classifier judge every message once, so
     edited ones get judged too. Unlike the score cache rejected for speed
     ([design.md](design.md#rejected)), this one is for coverage.
   - **Best-of-N, many-shot, payload splitting, low-resource languages:** test the
     alternatives (items 2 and 3) against them.
8. **Adaptive answer windows** (effort: medium). Fixed windows trade smooth streams
   against GPU load. Checking all text that arrived while the previous check ran would
   keep windows small when the GPU is idle and grow them under load, without tuning
   `MINOS_WINDOW_BYTES`. Needs the check to run alongside reading the stream.
