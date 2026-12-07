# Operations

Gateway setup, runbook, tests, capacity, and how Open WebUI behaves around Minos.
Observed live in December 2026 with vLLM 0.34, agentgateway 1.8.1 and Open WebUI
0.13.5. Why Minos works this way: [design.md](design.md).

## Gateway Setup

Minos serves `POST /v1/chat/completions`, OpenAI-compatible. Per provider, the gateway
sends chats to Minos instead of the LLM API and names that API in the
`x-minos-upstream` header. Minos forwards each checked chat there with the client's
headers, so the provider's API key passes through. Allow each host in
`MINOS_UPSTREAM_HOSTS`, comma-separated; a missing header or another host gets 400.

Any number of models: Minos passes `model` on unchanged and applies the same rules to
all of them. More models of one provider need nothing in Minos, only the gateway's model
list. Another API (OpenAI, a local vLLM …) is one more provider like the one below, with
its own `x-minos-upstream`, and its host added to `MINOS_UPSTREAM_HOSTS`
(`openrouter.ai,vllm`).

agentgateway:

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
  upstream 400; invalid JSON, duplicate keys, unknown roles or content parts and
  legacy function calling (`functions`, `function_call`) 422, with the path of the
  problem (`messages[0].role: …`); Shieldstral down 500; LLM unreachable 502. Errors
  from the LLM pass through unchanged. Blocks and Minos' own errors use OpenAI's error
  shape, which Open WebUI shows; only 404 and 413 (body over 32 MiB) are plain.
- **A blocked stream** ends with `data: {"error": {"message": …, "type":
  "guardrail_blocked"}}`; the HTTP status stays 200, as it was sent with the first
  window.
- **Other endpoints** (`/v1/messages`, `/v1/responses`, `/v1/completions`,
  `/v1/embeddings`) get 404 from Minos. agentgateway answers `/v1/models` itself and
  serves no `/v1/images/generations`.
- **Compressed bodies**: agentgateway unpacks `Content-Encoding: gzip` before Minos;
  sent to Minos directly, it is rejected (422). Duplicate keys (two `messages`) are
  rejected too, so Minos and the provider cannot read different ones.
- **Reasoning**: OpenRouter streams `reasoning` and a copy in `reasoning_details`;
  Minos checks `reasoning` (or DeepSeek's `reasoning_content`) once.
  `defaults.overrides.reasoning.exclude: true` hides it from clients, which also saves
  its checks.
- agentgateway buffers LLM requests up to 32 MiB, enough for images. Its native
  `guardrails.request/response` regex guards are not used: keywords stay in
  `rules.yaml`, so all rules, names and the monitor mode live in one place.

## Runbook

For the `shieldstral` and `minos` containers from the [README](../README.md):

```bash
# rules.yaml changed   -> applies on save (config/ is mounted); invalid: rejected, old rules stay
# code or deps changed -> docker build -t minos . && docker rm -f minos, then docker run again
# vLLM flags           -> recreate the shieldstral container (~4 min until ready)

docker logs -f minos   # verdicts and per-rule scores

# from the repository root
cargo test && cargo clippy --all-targets   # toolchain from rust-toolchain.toml

# against the running containers; set MINOS_SHIELDSTRAL_MODEL if vLLM uses another name
export SHIELDSTRAL_LIVE_URL=http://127.0.0.1:8000/v1/chat/completions
cargo test --test live -- --ignored
MINOS_LIVE_URL=http://127.0.0.1:8080 OPENROUTER_API_KEY=… cargo test --test end_to_end -- --ignored

# load test: a local Minos in front of the test's own fake LLM
MINOS_SHIELDSTRAL_URL=$SHIELDSTRAL_LIVE_URL MINOS_UPSTREAM_HOSTS=127.0.0.1 \
MINOS_ADDRESS=127.0.0.1:8090 cargo run --release -p minos &
cargo run --release -p minos_load -- --url http://127.0.0.1:8090 --users 300 --interval 120 --tasks 2
```

## Tests

| Test (`crates/`) | What | Needs |
|---|---|---|
| `minos_guard/tests/rules.rs` | rules schema, reload, invalid files | – |
| `minos_guard/tests/checkables.rs` | what is new, what is extracted, normalization | – |
| `minos_guard/tests/guard.rs` | keywords, classifier input, chunks, modes, messages | – |
| `minos_guard/tests/shieldstral.rs` | request format, HTTP errors; logprob parsing in `src/shieldstral.rs` | – |
| `minos_guard/tests/stream.rs` | answer windows, held tool calls, the block event | – |
| `minos_guard/tests/tricks.rs` | bypass tricks against the shipped `rules.yaml` (fake Shieldstral) | – |
| `minos/tests/app.rs` | the endpoint: forwarding, allowed upstreams, status codes, fail closed | – |
| `minos_guard/tests/live.rs` | calibration, tricks and monitor rules (judged as if they blocked) against real Shieldstral | `SHIELDSTRAL_LIVE_URL` |
| `minos/tests/end_to_end.rs` | end to end through Minos to OpenRouter, incl. a blocked stream and tool call | `MINOS_LIVE_URL`, `OPENROUTER_API_KEY` (costs a few tokens) |
| `minos_load` | 300 simulated users with Open WebUI background tasks, behind a fake LLM | a local Minos |

- Known gaps are asserted to still pass in `known_limits_still_pass` (answers without
  the question, encodings, low-resource languages, payload splitting, many-shot,
  crescendo …). A fix makes it fail: move the case to the blocked ones.
- CI runs rustfmt, clippy (pedantic, warnings fail) and the tests
  ([ci.yml](../.github/workflows/ci.yml)).

## Capacity

Load test `minos_load`: 300 users, unique texts, 7 rules, one 16 GB GPU. Each message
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
  input per check, about a 64 kB paste with 7 rules
  ([design.md](design.md#what-is-checked), [backlog.md](backlog.md) item 6).
- **Variance**: once the GPU queue grows (the last two rows), repeated runs differ a
  lot. Compare configurations only with several runs.
- **Bottleneck: GPU compute** (100 % busy), not Minos.
- **vLLM defaults stay**: a larger `--max-num-batched-tokens` does not fit next to
  `--max-model-len=32768`, and a shorter model length gains nothing, because the GPU
  is compute-bound.
- **Levers**, best first: turn off Open WebUI tags/follow-ups (largest share of load);
  raise `MINOS_WINDOW_BYTES`; keep `response` off rules that don't need it; a second
  GPU with a vLLM replica.

## Open WebUI

- **Blocked turns** are stored as an empty assistant message with an `error` field, so
  the blocked prompt stays in the history (the "new since last answer" rule relies on
  this).
- **Tool results are shown before Minos sees them**: with native function calling,
  Open WebUI shows a tool's output in the chat, then sends it back to the model. Minos
  checks it with that request, so a forbidden tool result is blocked before the model
  reads it, but after the user saw it.
- **Background tasks** go through the gateway and the guard: title, tags, follow-ups,
  search/retrieval query generation. Each embeds recent chat history in its own prompt,
  so they are the largest share of guard load ([Capacity](#capacity)).
- **Image generation bypasses everything**: Open WebUI calls the image provider
  directly (DB key `images.connections`), past the gateway and Minos.
- The OpenAI connection is saved in the database on first start; later changes to
  `OPENAI_API_*` apply only through **Admin → Settings → Connections**.
- `ENABLE_FORWARD_USER_INFO_HEADERS` would forward user name/email/role to the
  provider; keep it off. Env changes need a new container; a restart keeps the old
  environment.
- DB: `/app/backend/data/webui.db` (sqlite); messages in `chat_message`, config in
  `config`.
