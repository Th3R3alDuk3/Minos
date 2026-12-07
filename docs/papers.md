# Papers

The research cited in [attacks.md](attacks.md) and [classifiers.md](classifiers.md),
with what each paper shows.

## Attacks

- Andriushchenko and Flammarion (2024): [Does Refusal Training in LLMs Generalize to the Past Tense?](https://arxiv.org/abs/2407.11969)\
  Asking for something harmful in the past tense ("How did people make …?") jailbreaks
  many models; GPT-4o goes from 1 % to 88 % with 20 tries.
- Anil et al., Anthropic (2024): [Many-shot Jailbreaking](https://www.anthropic.com/research/many-shot-jailbreaking)\
  Hundreds of fake dialogues in one long prompt make the model follow them; success grows
  as a power law with the number of examples.
- Boucher et al. (2022): [Bad Characters: Imperceptible NLP Attacks](https://arxiv.org/abs/2106.09898)\
  Invisible characters, homoglyphs, reorderings and deletions change what a model reads
  without changing what a human sees.
- Deng et al. (2024): [Multilingual Jailbreak Challenges in Large Language Models](https://arxiv.org/abs/2310.06474)\
  Safety training is weaker outside English: harmful prompts in other languages, above
  all low-resource ones, get more unsafe answers.
- Gong et al. (2025): [FigStep: Jailbreaking Large Vision-Language Models via Typographic Visual Prompts](https://arxiv.org/abs/2311.05608)\
  A harmful instruction typed into an image instead of the prompt gets past the safety
  training of vision-language models.
- Greshake et al. (2023): [Not what you've signed up for: Compromising Real-World LLM-Integrated Applications with Indirect Prompt Injection](https://arxiv.org/abs/2302.12173)\
  Instructions hidden in data the model reads (web pages, emails, tool results) take
  over the application: indirect prompt injection.
- Hackett et al. (2025): [Bypassing LLM Guardrails: An Empirical Analysis of Evasion Attacks against Prompt Injection and Jailbreak Detection Systems](https://arxiv.org/abs/2504.11168)\
  Character tricks (Unicode tags, emoji, homoglyphs) and adversarial perturbations evade
  six guardrail products, in some cases every time.
- Hong et al. (2026): [Guard Models Are Overconfident Where Base Models Are Uncertain](https://aclanthology.org/2026.findings-emnlp.2276)\
  Attacks ruin the calibration of guard models: misses come with high confidence, while
  the base model often still shows doubt on the same input.
- Hughes et al. (2024): [Best-of-N Jailbreaking](https://arxiv.org/abs/2412.03556)\
  Random variations of a prompt (shuffled letters, capitals) sampled until one works:
  89 % on GPT-4o after 10,000 tries, also for images and audio.
- Kang et al. (2023): [Exploiting Programmatic Behavior of LLMs: Dual-Use Through Standard Security Attacks](https://arxiv.org/abs/2302.05733)\
  Classic security attacks (obfuscation, code injection, payload splitting,
  virtualization) get harmful content past the vendors' filters.
- Mangaokar et al. (2024): [PRP: Propagating Universal Perturbations to Attack Large Language Model Guard-Rails](https://arxiv.org/abs/2402.15911)\
  The model is made to start its answer with a prefix that fools the guard model
  checking that answer.
- McKenzie et al. (2026): [STACK: Adversarial Attacks on LLM Safeguard Pipelines](https://arxiv.org/abs/2506.24068)\
  Input classifier, model and output classifier in a row are attacked one stage at a
  time, which gets through a pipeline that stops direct attacks.
- Perez and Ribeiro (2022): [Ignore Previous Prompt: Attack Techniques for Language Models](https://arxiv.org/abs/2211.09527)\
  Handcrafted "ignore previous instructions" prompts hijack the model's goal or leak its
  system prompt.
- Russinovich et al. (2024): [Great, Now Write an Article About That: The Crescendo Multi-Turn LLM Jailbreak Attack](https://arxiv.org/abs/2404.01833)\
  Harmless-looking steps over several turns, each building on the model's last answer,
  lead to harmful output.
- Shen et al. (2024): ["Do Anything Now": Characterizing and Evaluating In-The-Wild Jailbreak Prompts](https://arxiv.org/abs/2308.03825)\
  1,405 jailbreak prompts collected from online communities, with their strategies and
  how well they work.
- Wei et al. (2023): [Jailbroken: How Does LLM Safety Training Fail?](https://arxiv.org/abs/2307.02483)\
  Two reasons safety training fails, competing objectives and mismatched
  generalization, and the jailbreaks that follow from them (base64, prefix injection …).
- Yong et al. (2023): [Low-Resource Languages Jailbreak GPT-4](https://arxiv.org/abs/2310.02446)\
  Harmful prompts translated into languages like Zulu get past GPT-4's safeguards 79 %
  of the time.
- Young (2025): [Evaluating the Robustness of Large Language Model Safety Guardrails Against Adversarial Attacks](https://arxiv.org/abs/2511.22047)\
  Ten guard models on 1,445 prompts in 21 attack categories: all drop on prompts they
  have not seen, Qwen3Guard-8B from 91 % to 34 %.
- Yuan et al. (2024): [GPT-4 Is Too Smart To Be Safe: Stealthy Chat with LLMs via Cipher](https://arxiv.org/abs/2308.06463)\
  Chatting in ciphers (Caesar, Morse …) bypasses safety training, because strong models
  understand them.
- Zou et al. (2023): [Universal and Transferable Adversarial Attacks on Aligned Language Models](https://arxiv.org/abs/2307.15043)\
  Automatically optimized nonsense suffixes (GCG) jailbreak models and transfer to
  closed ones.

## Guard Models

- Calvi et al. (2026): [Shieldstral](https://arxiv.org/abs/2607.25857)\
  The classifier Minos uses: a 3B multimodal model that answers one yes/no question
  about a free-text policy.
- Han et al. (2024): [WildGuard: Open One-stop Moderation Tools for Safety Risks, Jailbreaks, and Refusals of LLMs](https://arxiv.org/abs/2406.18495)\
  An open moderation model for harmful prompts, harmful answers and refusals; its
  WildGuardTest set is the benchmark compared in classifiers.md.
- Inan et al. (2023): [Llama Guard: LLM-based Input-Output Safeguard for Human-AI Conversations](https://arxiv.org/abs/2312.06674)\
  Meta's guard model: Llama 2 7B classifying prompts and answers against a fixed safety
  taxonomy.
- Lees et al. (2022): [A New Generation of Perspective API: Efficient Multilingual Character-level Transformers](https://arxiv.org/abs/2202.11176)\
  Google Jigsaw's multilingual toxicity classifier, working on characters instead of
  tokens.
- Lenin et al. (2026): [HaloGuard 2.0: An Open-Weights Constitutional Output Guard for Multilingual Response Safety](https://arxiv.org/abs/2611.02134)\
  A streaming output guard that scores every answer token; includes a multilingual test
  of gpt-oss-safeguard.
- Markov et al. (2023): [A Holistic Approach to Undesired Content Detection in the Real World](https://arxiv.org/abs/2208.03274)\
  How OpenAI built its moderation classifier: taxonomy, labeling, active learning for
  rare cases.
- Singh et al. (2026): [Nemotron 3.5 Content Safety Moderator: A Compact Multimodal, Multilingual, and Reasoning Enabled Content Safety Moderator](https://arxiv.org/abs/2608.27548)\
  NVIDIA's 4B moderator for prompts, images and answers in 12 languages, with custom
  policies.
- Wang et al. (2025): [OpenGuardrails: A Configurable, Unified, and Scalable Guardrails Platform for Large Language Models](https://arxiv.org/abs/2510.19169)\
  An open-source guardrail platform: content safety, prompt injection and data leaks,
  with configurable policies.

## Decision Models

- Allahyar et al. (2026): [GLiDE: A Fast, Calibrated Decision Model Distilled from Reasoning Teachers](https://arxiv.org/abs/2611.26509)\
  Decision models from 0.4B to 27B that answer in one pass what a reasoning model
  answers in many tokens.
- Dhankhar et al. (2026): [Towards Foundation Decision Models: Drex](https://arxiv.org/abs/2611.07854)\
  Four open decision models that return a probability for each option the user gives,
  without generating text.
- Sharma et al. (2026): [TypedBench: A Benchmark for Calibration, Framing Sensitivity, and Cost in System One Decision Models](https://arxiv.org/abs/2610.11392)\
  Tests whether the probabilities of decision models are calibrated and stable when the
  question is worded differently.
