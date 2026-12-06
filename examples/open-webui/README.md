# Minos with Open WebUI

A complete local chat stack guarded by Minos: Open WebUI talks to agentgateway, which
sends every chat through Minos to OpenRouter.

| Service | Port | Role |
|---|---|---|
| `open-webui` | [localhost:3000](http://localhost:3000) | chat UI |
| `agentgateway` | 4000 | LLM gateway: API key, allowed models |
| `minos` | – | the guard between gateway and LLM, built from the repository root |
| `shieldstral` | – | vLLM serving Shieldstral, the classifier, on the GPU |

## Requirements

- Docker with an NVIDIA GPU with 16 GB (tested on an RTX 5070 Ti)
- Shieldstral in the Hugging Face cache, because vLLM runs offline:
  `hf download mistralai/Shieldstral-1.0-3B`
- An OpenRouter API key

## Start

```bash
cp .env.example .env              # set OPENROUTER_API_KEY; other secrets: openssl rand -hex 32
docker compose up -d --build      # vLLM needs about 4 minutes to become healthy
docker compose logs -f minos      # one line per check with each rule's score
```

Then open [localhost:3000](http://localhost:3000); the first account becomes the admin.

## What to Change Where

| File | Holds | Applies |
|---|---|---|
| `.env` | keys and secrets | `docker compose up -d` |
| `agentgateway/config.yaml` | allowed models, LLM API per provider (`x-minos-upstream`, OpenRouter by default) | on save |
| `compose.yaml` | `MINOS_UPSTREAM_HOSTS`: hosts Minos may forward to; add each new LLM API's host | `docker compose up -d minos` |
| [`../../config/rules.toml`](../../config/rules.toml) | the rules (mounted) | on save; the log shows the rule count or why a change was rejected |
| [`../../minos/`](../../minos) | the guard's code | `docker compose up -d --build minos` |

The Minos image is self-contained; compose mounts `config/` over its default rules.
While editing code, keep `docker compose watch` running: every save restarts Minos with
the change.

## Good to Know

- Image generation goes from Open WebUI straight to OpenRouter and bypasses Minos.
- Open WebUI shows tool results before they go back to the model; Minos checks them
  with that request.
- Open WebUI stores its gateway connection on first start; change it later under
  **Admin Panel → Settings → Connections**.
- References for the pinned versions: [Open WebUI environment variables](docs-0.13.5.md),
  [agentgateway configuration](agentgateway/docs-1.8.1.md).
- Runbook, tests against this stack and load numbers:
  [docs/operations.md](../../docs/operations.md).
