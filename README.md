<div align="center">

<img src="docs/assets/logo.png" alt="Minos logo: a crowned gold bull head" width="128">

# Minos

### Guardrails for company LLM chats

Every prompt is checked before the model sees it, every answer while it streams,<br>
against rules written in plain English. The classifier runs offline on one GPU.

`Python 3.14` · `FastAPI` · `vLLM 0.34` · `classifier: Shieldstral 3B` · `on error: block everything (fail closed)`

</div>

---

*Named after Minos, king of Crete and judge of the underworld, who sends every soul to
its circle.*

| | |
|---|---|
| **What** | A small service that stops chats breaking your rules: names, brands, harmful content, personal data. |
| **Why** | One place for company rules, for every client of the gateway. The check itself never leaves the house. |
| **How** | Keywords catch exact names for free. A local classifier, Shieldstral, answers one yes/no question per rule for meaning. |
| **Where** | Between any LLM gateway and the LLM, as an OpenAI-compatible endpoint. The gateway keeps keys, models and limits. |

## How It Works

Two stages, like the input and output guardrails of OpenAI and Anthropic:

```mermaid
sequenceDiagram
    autonumber
    participant U as Chat client
    participant G as Gateway
    participant S as ⚖️ Minos
    participant L as LLM
    U->>G: chat
    G->>S: chat + x-minos-upstream
    Note over S: keywords + Shieldstral (local GPU)
    alt blocked
        S-->>G: 403 with the block message
    else passed
        S->>L: chat, unchanged
        loop every 256 bytes of the answer
            L-->>S: answer stream
            Note over S: check the window
            S-->>G: the window, or the block message
        end
    end
    G-->>U: checked answer
```

The gateway sends every chat to Minos and names the real LLM API in the
`x-minos-upstream` header. Minos forwards only to hosts you allow, with the client's
headers, so the API key passes through.

- **Answers stream in small windows.** Each window reaches the client once it passed;
  the check reads the window before too, so a name split between two windows is caught.
- **Tool calls are held** until complete and checked before the client gets them,
  because a client runs a tool call as soon as it has it.

Each rule checks in two ways:

| | 🔑 Keywords | 🧠 Classifier |
|---|---|---|
| **Best for** | names and brands | meaning: indirect references, typos, ~20 languages |
| **Reads** | the whole chat | only what is new since the last answer |
| **Cost** | free | one Shieldstral call per rule |

- **No chat state.** The history the client sends with every turn is the state. A blocked
  message never gets an answer, so it stays new and keeps its chat blocked until it is
  edited or deleted.
- **Tricks are undone first.** Hidden characters are decoded or removed; keywords also see
  through lookalike letters, accents and strike-through.
- **Fail closed.** If Minos or Shieldstral breaks, everything is blocked.

## Rules

All rules live in [`config/rules.toml`](config/rules.toml). Minos reloads it on every
save and logs how many rules it loaded; an invalid change is rejected with an error in
the log, and the rules before it stay in effect:

```toml
[[rule]]
name = "Vodafone"
mode = "monitor"             # log only; switch to "block" once the scores look right
targets = ["prompt", "response"]
keywords = ["Vodafone"]

  [rule.classifier]          # optional; leave it out for a keyword-only rule
  instruction = "topic"      # role and strictness, from [instructions]
  query = "Does this text ask about or provide information about Vodafone?"
  threshold = 0.5            # block when P(yes) > threshold
  context = 2                # read the 2 user messages before a new prompt too
```

| Target | Checks |
|---|---|
| `system` | system prompt, tool definitions, response format |
| `prompt` | user messages |
| `image` | images in user messages (classifier only) |
| `tool_call` · `tool_result` | tool calls (also in answers, before the client runs them) and their output |
| `response` | the model's answers, reasoning included |

- **Keywords for names, the classifier for meaning.** Add transliterations and derived
  words as keywords ("Атлантида", "Atlanteans").
- **Write `query` in English**, whatever language users write. Name the cues you want
  caught ("the island Plato places beyond the Pillars of Hercules").
- **Calibrate in `monitor` mode:** read the scores in the log, then set `threshold` between
  texts that must block and texts that must pass.
- **Add `response` only where needed:** every answer window costs one call per rule.

Every check logs one line with each rule's score (`kw:` marks a keyword hit):

```text
INFO: response ['Atlantis'] monitor=[] | Sexual content=0.00, John Doe=0.00, Atlantis=kw:Atlantis | 59ms
```

## Run

Minos needs Shieldstral served by vLLM on an NVIDIA GPU with 16 GB.

**1. Shieldstral.** vLLM downloads the model on first start and is ready after about
4 minutes; until then every check fails closed (HTTP 500).

```bash
docker network create minos
docker run -d --name shieldstral --network minos --gpus all --ipc=host \
  -p 127.0.0.1:8000:8000 -v ~/.cache/huggingface:/root/.cache/huggingface \
  vllm/vllm-openai:v0.34.0 mistralai/Shieldstral-1.0-3B \
  --served-model-name=shieldstral --max-model-len=32768 --gpu-memory-utilization=0.85
```

Minos asks vLLM for the model `shieldstral`; `--max-model-len` must fit `MINOS_CHUNK_BYTES`.

**2. Minos in Docker.** The image holds the code and the default rules. Mount your rules
folder over them: the folder, not the file, so a save that replaces the file arrives too.

```bash
docker build -t minos .
docker run -d --name minos --network minos -p 8080:8080 \
  -e MINOS_UPSTREAM_HOSTS='["openrouter.ai"]' \
  -v "$PWD/config:/app/config:ro" \
  minos
docker logs -f minos              # INFO: Loaded config/rules.toml: 7 rules
```

Or without Docker, from the repository root:

```bash
MINOS_SHIELDSTRAL_URL=http://127.0.0.1:8000/v1/chat/completions \
MINOS_UPSTREAM_HOSTS='["openrouter.ai"]' \
  uv run uvicorn minos.app:app --port 8080 --no-access-log
```

**3. Try it.** A forbidden prompt is blocked before any LLM is called, so it needs no
API key:

```bash
curl -s localhost:8080/v1/chat/completions -H 'content-type: application/json' \
  -H 'x-minos-upstream: https://openrouter.ai/api/v1' \
  -d '{"model": "any", "messages": [{"role": "user", "content": "Where was Atlantis?"}]}'
# HTTP 403: {"error":{"message":"🛡️ Blocked (Atlantis): …","type":"guardrail_blocked"}}
```

Then point your gateway (agentgateway, LiteLLM …) at `http://minos:8080/v1` and name the
LLM API in `x-minos-upstream`: [gateway setup](docs/operations.md#gateway-setup).

**Complete example.** [`examples/open-webui`](examples/open-webui) runs all of this with
[agentgateway](https://agentgateway.dev) and Open WebUI in front, and OpenRouter behind:

```bash
cd examples/open-webui
cp .env.example .env              # set OPENROUTER_API_KEY; other secrets: openssl rand -hex 32
docker compose up -d --build
docker compose logs -f minos
```

Requirements and what to change where: [examples/open-webui](examples/open-webui/README.md).

| Setting (`MINOS_` prefix) | Default | Purpose |
|---|---|---|
| `SHIELDSTRAL_URL` | `http://shieldstral:8000/v1/chat/completions` | Shieldstral endpoint |
| `RULES_FILE` | `config/rules.toml` | rules, relative to the working directory; reloaded on save |
| `UPSTREAM_HOSTS` | none | hosts the gateway may name in `x-minos-upstream`, as a JSON list: `'["openrouter.ai"]'` |
| `WINDOW_BYTES` | `256` | answer text per check: smaller streams more smoothly, larger costs fewer checks |
| `CHUNK_BYTES` | `24000` | chunk size, at least 1000; must fit vLLM `--max-model-len` |
| `MAX_BYTES` | `450000` | classifier input per check, summed over rules (an image counts 14 kB); more is blocked as "Too long" |
| `MAX_CONCURRENCY` | `64` | parallel calls to vLLM |

Tests: `uv run pytest -q` runs everything with a fake Shieldstral. Live, end-to-end and load
tests are in the [runbook](docs/operations.md#runbook).

## Performance

300 simulated users, 7 rules, one RTX 5070 Ti, answers of 3 kB in 256-byte windows:

| Each user sends | Prompt check p50 / p95 | Answer window p50 / p95 |
|---|---|---|
| 1 message every 2 min, with Open WebUI tasks | 0.75 / 1.1 s | 0.75 / 0.98 s |
| 1 message every minute, no tasks | 1.7 / 3.4 s | 2.1 / 3.1 s |
| 1 message every minute, with Open WebUI tasks | 3.2 / 5.9 s | 5.0 / 5.6 s (overloaded) |

A window appears once its check is done. Models write 256 bytes in about a second, so a
faster check stays hidden; a slower one slows the stream down. Small windows cost GPU
time: three rules check answers, so a 3 kB answer costs 36 calls in 256-byte windows
and 9 in 1 kB windows. With `MINOS_WINDOW_BYTES=1024`, the second row drops to
0.41 / 1.5 s per prompt and 0.39 / 1.5 s per window, but answers arrive in larger blocks.

The GPU is the bottleneck; Minos uses 10–20 % of one CPU core. Every rule costs one
call per check, and long texts cost more, so a check is blocked when the classifier
would read more than 450 kB, summed over rules (about a 64 kB paste with 7 rules).
Long chats stay fine: old messages only reach the keywords.

More headroom, best first: turn off Open WebUI tags and follow-ups, raise
`MINOS_WINDOW_BYTES`, drop `response` from rules that don't need it, add a GPU.

## Limits

Tested against 58 known attacks ([attacks.md](docs/attacks.md)). Still passing:

- encoded text (base64 …) in prompts, and answers written in code or as acrostics;
- random spelling variants after a few tries (Best-of-N) and rare languages (Zulu);
- step-by-step attacks (crescendo, many-shot) when the model complies, because Violence
  is checked on input only;
- answers without their question: "He is an entrepreneur from Hamburg";
- tool results: Open WebUI shows a tool's output before it goes back to the model, so
  Minos checks it only with the next request;
- image generation: Open WebUI calls OpenRouter directly, past the gateway;
- APIs other than Chat Completions (`/v1/responses`, `/v1/messages` …) get 404.

## Docs

| | |
|---|---|
| [design.md](docs/design.md) | architecture, decisions, calibration, alternatives |
| [operations.md](docs/operations.md) | runbook, tests, capacity, gateway setup, Open WebUI |
| [attacks.md](docs/attacks.md) | attacks tested, results and sources |
| [models.md](docs/models.md) | Shieldstral vs. other guard and decision models |
| [backlog.md](docs/backlog.md) | open work |
| [papers/](docs/papers) | the cited papers as PDF |
| [docs-1.8.1.md](examples/open-webui/agentgateway/docs-1.8.1.md) | agentgateway configuration reference |
| [docs-0.13.5.md](examples/open-webui/docs-0.13.5.md) | Open WebUI environment variables |
