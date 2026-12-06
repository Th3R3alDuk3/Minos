# Operations

Running and testing the example stack in [`examples/open-webui`](../examples/open-webui):
commands, tests, capacity, gateway setup, and how Open WebUI behaves around Minos.
Everything here was observed live (December 2026), not assumed from docs. Why Minos
works the way it does: [design.md](design.md).

## Stack

Defined in [`examples/open-webui/compose.yaml`](../examples/open-webui/compose.yaml).

| Service | Image | Purpose |
|---|---|---|
| `open-webui` | `ghcr.io/open-webui/open-webui:v0.13.5` | Chat UI |
| `agentgateway` | `cr.agentgateway.dev/agentgateway:v1.8.1` | LLM gateway: API key, allowed models; sends chats through Minos |
| `minos` | built from the repository root | the guard |
| `shieldstral` | `vllm/vllm-openai:v0.34.0` | Serves `mistralai/Shieldstral-1.0-3B` (RTX 5070 Ti, 16 GB) |

## Runbook

```bash
# docker compose: in examples/open-webui
# rules.toml changed   -> applies on save (config/ is mounted); invalid: rejected, old rules stay
# guard code changed   -> docker compose up -d --build minos
# while editing code   -> docker compose watch   (every save restarts Minos)
# guard deps changed   -> uv add <pkg>, then docker compose up -d --build minos
# agentgateway config  -> hot reload (directory mount)
# open-webui env       -> docker compose up -d open-webui
# vLLM flags           -> docker compose up -d shieldstral   (~4 min until healthy)

docker compose logs -f minos   # verdicts and per-rule scores

# from the repository root
uv run pytest -q && uv run ruff check .   # Python 3.14 (.python-version)

# against the running stack (container IPs are reachable from the host)
VLLM=$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' llm-gateway-shieldstral-1)
export SHIELDSTRAL_LIVE_URL=http://$VLLM:8000/v1/chat/completions
uv run pytest -q tests/test_live.py tests/test_monitor.py
(set -a && . examples/open-webui/.env && GATEWAY_LIVE_URL=http://127.0.0.1:4000 uv run pytest -q tests/test_gateway.py)

# load test: a local Minos in front of the test's own fake LLM
MINOS_SHIELDSTRAL_URL=$SHIELDSTRAL_LIVE_URL MINOS_UPSTREAM_HOSTS='["127.0.0.1"]' \
  uv run uvicorn minos.app:app --port 8090 --no-access-log &
uv run python tests/load.py --url http://127.0.0.1:8090 --users 300 --interval 120 --tasks 2
```

## Tests

| Test file | What | Needs |
|---|---|---|
| `test_rules.py` | rules schema, reload, invalid files | – |
| `test_checkables.py` | what is new, what is extracted, normalization | – |
| `test_guard.py` | keywords, classifier input, chunks, modes, messages | – |
| `test_shieldstral.py` | request format, logprob parsing, HTTP errors | – |
| `test_app.py` | the endpoint: forwarding, allowed upstreams, status codes, fail closed | – |
| `test_stream.py` | answer windows, held tool calls, the block event | – |
| `test_tricks.py` | bypass tricks against the shipped `rules.toml` (fake Shieldstral) | – |
| `test_live.py` | calibration and tricks against real Shieldstral | `SHIELDSTRAL_LIVE_URL` |
| `test_monitor.py` | monitor rules judged as if they blocked (hits, misses, no hits on harmless requests) | `SHIELDSTRAL_LIVE_URL` |
| `test_gateway.py` | end to end through agentgateway and Minos, incl. a blocked stream and tool call | `GATEWAY_LIVE_URL`, `GATEWAY_API_KEY` (costs a few tokens) |
| `load.py` | 300 simulated users with Open WebUI background tasks, behind a fake LLM | a local Minos |

- Known gaps are `xfail` tests in `test_live.py` (answers without the question,
  encodings, low-resource languages, payload splitting, many-shot, crescendo …). The
  suite stays green; a fix shows up as XPASS.
- The unit tests cover 100 % of the code. Mutation testing (mutmut, December 2026)
  left only mutants that change nothing observable or only the log text.

## Capacity

Load test `tests/load.py`: 300 users, unique texts, 7 rules, RTX 5070 Ti. Each message
streams a 3 kB answer from a fake LLM that sends it at once, so every window waits for
its check; each Open WebUI task is one non-streamed chat with its own prompt
(follow-ups, tags), checked on the way in and out.

| Message every | Tasks | Window | prompt p50 / p95 | 3 kB answer p50 / p95 | errors |
|---|---|---|---|---|---|
| 120 s | 2 | 256 B | 0.75 / 1.1 s | 9.0 / 11.7 s | 0 |
| 120 s | 2 | 512 B | 0.66 / 2.4 s | 3.8 / 9.7 s | 0 |
| 120 s | 2 | 1 kB | 0.49 / 1.1 s | 1.4 / 3.1 s | 0 |
| 60 s | 0 | 256 B | 1.7 / 3.4 s | 25.6 / 36.6 s | 0 |
| 60 s | 0 | 1 kB | 0.41 / 1.5 s | 1.2 / 4.4 s | 0 |
| 60 s | 2 | 256 B | 3.2 / 5.9 s | 60 / 68 s | 0 |
| 60 s | 2 | 1 kB | 6.0 / 11.0 s | 24 / 33 s | 0 |

- **Read the answer column as GPU cost**, not as what users see: a real model writes
  3 kB in about 10 s, and checks run while it writes. A window is late only when its
  check takes longer than the model needs for the next window (about 1 s for 256 B).
- **Small windows cost calls**: every rule with `response` checks every window. With 3
  such rules a 3 kB answer costs 36 calls in 256-byte windows and 9 in 1 kB windows.
  At 300 users on this GPU, 256 B works up to about one message per user every 2
  minutes; above that, raise `MINOS_WINDOW_BYTES`.
- **Every input rule costs**, also in `monitor` mode: one classifier call per message
  and per background task.
- **Long inputs**: the cost is text length times rules (about 10k tokens/s on the
  GPU). With 7 rules, 24 kB of English take 3.8 s and 72 kB take 11.3 s. English has
  about 4.5 bytes per token, CJK about 3, emoji about 1: 16 kB of emoji take 12.6 s,
  24 kB hit the 15 s timeout (fail closed). Hence the limit of 450 kB of classifier
  input per check, about a 64 kB paste with 7 rules ([design.md](design.md#decisions)); chat models with 262k tokens of context are
  covered by [backlog.md](backlog.md) item 7.
- **Variance**: once the GPU queue grows (the last two rows), repeated runs differ a
  lot. Compare configurations only with several runs.
- **Bottleneck: GPU compute** (100 % busy). Minos: 10–20 % of one core. A rewrite in
  Rust or more Minos workers would change nothing.
- **vLLM defaults stay**: `--max-num-batched-tokens=16384` crashes with
  `--max-model-len=32768` (KV cache 3.25 GiB needed, 2.99 GiB free); with 16384 model
  length there is no throughput gain, because the GPU is compute-bound.
- **Levers**, best first: turn off Open WebUI tags/follow-ups (largest share of load);
  raise `MINOS_WINDOW_BYTES`; keep `response` off rules that don't need it; a second
  GPU with a vLLM replica.

## Gateway Setup

Minos serves `POST /v1/chat/completions`, OpenAI-compatible. Per provider, the gateway
sends chats to Minos instead of the LLM API and names that API in the
`x-minos-upstream` header. Minos forwards each checked chat there with the client's
headers, so the provider's API key passes through. Allow each host in
`MINOS_UPSTREAM_HOSTS`, as a JSON list (`'["openrouter.ai"]'`); a missing header or
another host gets 400.

Any number of models: Minos passes `model` on unchanged and applies the same rules to
all of them. More models of one provider need nothing in Minos, only the gateway's model
list. Another API (OpenAI, a local vLLM …) is one more provider like the one below, with
its own `x-minos-upstream`, and its host added to `MINOS_UPSTREAM_HOSTS`
(`'["openrouter.ai", "vllm"]'`).

agentgateway ([config.yaml](../examples/open-webui/agentgateway/config.yaml)):

```yaml
providers:
  - name: openrouter
    provider: openai
    params:
      baseUrl: http://minos:8080/v1
      apiKey: "$OPENROUTER_API_KEY"
    defaults:
      requestHeaders:
        set:
          x-minos-upstream: https://openrouter.ai/api/v1
```

LiteLLM (not tested):

```yaml
model_list:
  - model_name: deepseek/deepseek-v4.1-flash
    litellm_params:
      model: openai/deepseek/deepseek-v4.1-flash
      api_base: http://minos:8080/v1
      api_key: os.environ/OPENROUTER_API_KEY
      extra_headers:
        x-minos-upstream: https://openrouter.ai/api/v1
```

- **Status codes**: blocked prompt or non-streamed answer 403; missing or unknown
  upstream 400; unknown roles or content parts and legacy function calling
  (`functions`, `function_call`) 422; Shieldstral down 500; LLM unreachable 502.
  Errors from the LLM pass through unchanged. Blocks and Minos' own errors use
  OpenAI's error shape, which Open WebUI shows.
- **A blocked stream** ends with `data: {"error": {"message": …, "type":
  "guardrail_blocked"}}`; the HTTP status stays 200, as it was sent with the first
  window.
- **Other endpoints** (`/v1/messages`, `/v1/responses`, `/v1/completions`,
  `/v1/embeddings`) get 404 from Minos. agentgateway answers `/v1/models` itself and
  serves no `/v1/images/generations`.
- **Compressed bodies**: agentgateway unpacks `Content-Encoding: gzip` before Minos;
  sent to Minos directly, it is rejected (400). Duplicate JSON keys (two `messages`)
  leave no gap: Minos and the provider both use the last one.
- **Reasoning**: OpenRouter streams `reasoning` and a copy in `reasoning_details`;
  Minos checks `reasoning` (or DeepSeek's `reasoning_content`) once.
  `defaults.overrides.reasoning.exclude: true` hides it from clients, which also saves
  its checks.
- agentgateway buffers LLM requests up to 32 MiB, enough for images. Its native
  `guardrails.request/response` regex guards are not used: keywords stay in
  `rules.toml`, so all rules, names and the monitor mode live in one place.
- `config.yaml` names the pinned v1.8.1 schema for editor validation; the field
  reference is [docs-1.8.1.md](../examples/open-webui/agentgateway/docs-1.8.1.md).

## Open WebUI

- **Environment variables** of the pinned version, with defaults and which ones the
  database overrides after the first start: [docs-0.13.5.md](../examples/open-webui/docs-0.13.5.md).
- **Blocked turns** are stored as an empty assistant message with an `error` field, so
  the blocked prompt stays in the history (the "new since last answer" rule relies on
  this).
- **Tool results are shown before Minos sees them**: with native function calling,
  Open WebUI shows a tool's output in the chat, then sends it back to the model. Minos
  checks it with that request, so a forbidden tool result is blocked before the model
  reads it, but after the user saw it.
- **Background tasks** go through the gateway and the guard: title, tags, follow-ups,
  search/retrieval query generation. Each embeds recent chat history in its own prompt,
  so they are the largest share of guard load ([Capacity](#capacity)). Autocomplete
  is off.
- **Image generation bypasses everything** (direct OpenRouter connection, DB key
  `images.connections`); only Black Forest Labs' own moderation applies. Model
  `black-forest-labs/flux.2-klein-4b` (about $0.015 per image), set under **Admin
  Panel → Settings → Images & Videos**.
- The OpenAI connection is saved in the database on first start; later changes to
  `OPENAI_API_*` apply only through **Admin → Settings → Connections**.
- `ENABLE_FORWARD_USER_INFO_HEADERS` would forward user name/email/role to the
  provider; it stays off. Env changes need `docker compose up -d open-webui`; a
  restart keeps the old environment.
- DB: `/app/backend/data/webui.db` (sqlite); messages in `chat_message`, config in
  `config`.
