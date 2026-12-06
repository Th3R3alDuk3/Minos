# Open WebUI 0.13.5 — Environment Variables

Converted from the [environment variable reference](https://docs.openwebui.com/reference/env-configuration) (docs of 2026-12-03) and checked against the v0.13.5 source (`backend/open_webui`, `start.sh`): only variables 0.13.5 reads are listed, and the defaults match the source. Descriptions are cut to what a variable does. Reading guide:

- **ConfigVar ✓**: stored in the database on the first start. From then on the value set in the Admin Panel wins and the environment variable is ignored. `ENABLE_PERSISTENT_CONFIG=false` makes the environment win on every start; Admin Panel changes are then not saved. Without ✓, a variable is read on every start.
- **OAuth** ConfigVars persist only with `ENABLE_OAUTH_PERSISTENT_CONFIG=true`; by default the environment wins and the Admin Panel shows them read-only.
- **Changing a ConfigVar** after the first start: Admin Panel, one start with `ENABLE_PERSISTENT_CONFIG=false`, or `POST /api/v1/configs/import` with an admin token.
- **Booleans** are `true` or `false`, case-insensitive. **Alias**: an older name, read when the main name is unset.

## App/Backend

### General

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_PERSISTENT_CONFIG` | bool | `True` |  | `True`: values saved in the Admin Panel win over environment variables. `False`: the environment (or the default) wins on every start; Admin Panel changes apply until restart and only in the worker that saved them. |
| `WEBUI_URL` | str | empty | ✓ | Specifies the URL where your Open WebUI installation is reachable. Needed for search engine support and OAuth/SSO. |
| `ENABLE_API_OUTLET_FILTERS` | bool | `True` |  | Runs outlet filter functions also for completions requested directly through the API, streaming or not. Inlet filters are unaffected. |
| `ENABLE_SIGNUP` | bool | `True` | ✓ | Toggles user account creation. |
| `ENABLE_INITIAL_ADMIN_SIGNUP` | bool | `False` |  | Allows the first account to sign up through `POST /api/v1/auths/signup` while the login form is off, only as long as no user exists. For bootstrapping an SSO-only instance. |
| `ENABLE_SIGNUP_PASSWORD_CONFIRMATION` | bool | `False` |  | If set to True, a "Confirm Password" field is added to the sign-up page to help users avoid typos when creating their password. |
| `WEBUI_ADMIN_EMAIL` | str | empty |  | Email of an admin account created on startup when no user exists, together with `WEBUI_ADMIN_PASSWORD`. Sign-up is then disabled. |
| `WEBUI_ADMIN_PASSWORD` | str | empty |  | Password of the admin account created from `WEBUI_ADMIN_EMAIL`; stored hashed. |
| `WEBUI_ADMIN_NAME` | str | `Admin` |  | Specifies the display name for the automatically created admin account. This is used when `WEBUI_ADMIN_EMAIL` and `WEBUI_ADMIN_PASSWORD` are configured for headless admin creation. |
| `ENABLE_LOGIN_FORM` | bool | `True` | ✓ | Shows the email and password login form. Off also refuses local sign-ups through the API; password login through the API follows `ENABLE_PASSWORD_AUTH`. Set up SSO or LDAP first. |
| `ENABLE_PASSWORD_CHANGE_FORM` | bool | `True` | ✓ | Shows the password change form in Settings > Account. |
| `PASSWORD_HASH_ALGORITHM` | str | `bcrypt` |  | Hash for new passwords: `bcrypt` (max. 72 bytes) or `argon2` (no limit, needs `argon2-cffi`). Existing hashes keep working. |
| `ENABLE_PASSWORD_AUTH` | bool | `True` |  | Allows password login next to SSO. `False` rejects all password logins on `/signin` and `/ldap`; keep it on unless SSO is fully set up. |
| `DEFAULT_LOCALE` | str | empty | ✓ | Interface language of a browser on its first visit; `?lang=` and the user's choice win. Saved per browser on the first visit. |
| `DEFAULT_MODELS` | str | empty | ✓ | Comma-separated model IDs preselected in a new chat; also replaces removed or hidden models. A user's default, URL parameters and group defaults win. |
| `MODEL_ORDER_LIST` | str (JSON array) | `[]` |  | Order of the model list as a JSON array of model IDs, e.g. `["gpt-5.6-sol","qwen3.6:27b"]`; models not named follow. Invalid JSON is logged and ignored. |
| `DEFAULT_PINNED_MODELS` | str | empty | ✓ | Comma-separated model IDs pinned for users who never changed their pins; their first own change makes the list theirs. |
| `DEFAULT_MODEL_METADATA` | dict (JSON object) | `{}` |  | Default metadata (capabilities and model info) for all models as JSON. Capabilities merge with per-model values; other fields apply only where a model has none. |
| `DEFAULT_MODEL_PARAMS` | dict (JSON object) | `{}` |  | Default parameters for all models as JSON (`temperature`, `top_p`, `max_tokens`, `seed` …); per-model values win. |
| `DEFAULT_INTERFACE_SETTINGS` | dict (JSON object) | `{}` |  | Instance-wide defaults for the personal Settings > Interface options as JSON, e.g. `{"chatBubble": false, "widescreenMode": true}`. A user's own choice wins. |
| `UI_VISIBILITY` | dict (JSON object) | `{}` (every control shown) | ✓ | Hides controls from non-admins as JSON, e.g. `{"chat.fork": false, "settings.usage": false}`. The feature behind a hidden control keeps working. |
| `DEFAULT_USER_ROLE` | str | `pending` | ✓ | Sets the default role assigned to new users. Options: `pending`, `user`, `admin`. |
| `DEFAULT_GROUP_ID` | str | empty | ✓ | Sets the default group ID to assign to new users upon registration. |
| `DEFAULT_GROUP_SHARE_PERMISSION` | str | `members` |  | Who can share to a newly created group, manual or synced: `members`, `true` (anyone) or `false` (no one). Existing groups are unchanged. |
| `PENDING_USER_OVERLAY_TITLE` | str | empty | ✓ | Title of the overlay pending users see (only without MFA). Empty: "Account Activation Pending". |
| `PENDING_USER_OVERLAY_CONTENT` | str | empty | ✓ | Markdown text of the overlay pending users see (only without MFA). |
| `ENABLE_CALENDAR` | bool | `True` | ✓ | Enables calendars with events, sharing and alerts; active automations show on a "Scheduled Tasks" calendar. Needs the `features.calendar` permission. |
| `ENABLE_CHANNELS` | bool | `False` | ✓ | Enables or disables channel support. While it is off, the Compress Images in Channels setting in Settings > Interface is hidden. |
| `ENABLE_ENCRYPTED_CHANNELS` | bool | `False` | ✓ | Enables temporary end-to-end encrypted chats in direct messages and private channels; the server only relays them. Needs `ENABLE_CHANNELS`, the channel permissions, websockets and, with `ENV=prod`, HTTPS. |
| `ENABLE_APPS` | bool | `False` | ✓ | Enables Apps: external services that join channels, answer mentions and post messages. Needs `ENABLE_CHANNELS`. Experimental. |
| `APP_ALLOWED_PRIVATE_ORIGINS` | str (comma-separated list of origins) | empty |  | App origins (scheme, host, port) allowed on private or loopback addresses, e.g. `http://host.docker.internal:8000`; others must be public HTTPS. An entry without a scheme breaks every app. |
| `CHANNEL_MODEL_RESPONSE_MODE` | str | `thread` | ✓ | Where a model mentioned at the top level of a channel replies: `thread` (default) or `channel`. Inside a thread it always replies in the thread. |
| `ENABLE_FOLDERS` | bool | `True` | ✓ | Enables or disables the folders feature, allowing users to organize their chats into folders in the sidebar. |
| `FOLDER_MAX_FILE_COUNT` | int | empty | ✓ | Sets the maximum number of files processing allowed per folder. |
| `ENABLE_SKILL_LAZY_LOADING` | bool | `False` | ✓ | Lists a chat's skills in a manifest so the model loads them only when needed; a skill mentioned with `$` is still sent every time. Needs the skill tools. |
| `SKILL_CONTENT_MAX_CHARS` | int | empty, which uses `20000` | ✓ | Most characters of a skill the model reads at once; a longer `SKILL.md` is sent as a preview of `SKILL_PREVIEW_MAX_CHARS`. Positive integer, else startup fails. |
| `SKILL_PREVIEW_MAX_CHARS` | int | empty, which uses `5000` | ✓ | How many characters of a skill's instructions the model gets when the `SKILL.md` is longer than `SKILL_CONTENT_MAX_CHARS`. Capped at `SKILL_CONTENT_MAX_CHARS`. Must be a positive integer, or Open WebUI stops at startup. |
| `VIEW_CHAT_MAX_CHARS` | int | empty, which means no limit | ✓ | Most characters the `view_chat` tool returns from a previous chat; the newest messages are kept. Positive integer, else startup fails. |
| `TOOL_OUTPUT_MAX_CHARS` | int | empty, which means no limit | ✓ | The most characters of a tool result that reach the model, see Tools. Must be a positive integer, or Open WebUI stops at startup. |
| `VISUALIZATION_PROMPT_TEMPLATE` | str | empty | ✓ | The instructions the model receives for the `render_visualization` tool, which decide when and how it draws. |
| `ENABLE_AUTOMATIONS` | bool | `True` | ✓ | Enables automations (scheduled tasks). Off: the scheduler skips them, their API returns 403 and their tools are not offered. Needs the `features.automations` permission. |
| `AUTOMATION_MAX_COUNT` | int | empty | ✓ | Most automations a non-admin user can create; more return 403. |
| `AUTOMATION_MIN_INTERVAL` | int (seconds) | empty | ✓ | Shortest recurrence in seconds for non-admin automations; shorter schedules return 400. One-time runs are exempt. |
| `AUTOMATION_MAX_CONCURRENT` | int | empty | ✓ | Most automation runs at once, per worker process; more wait. Empty: no limit. Applies after a restart. |
| `ENABLE_AUTOMATION_WEBHOOKS` | bool | `True` | ✓ | Allows starting automations through a webhook URL; anyone with the URL can start the automation and send it text. |
| `AUTOMATION_AUTH_TOKEN_EXPIRES_IN` | str (duration) | `1h` | ✓ | Lifetime of the short-lived auth token an automation uses to call back into Open WebUI while running headless (so a scheduled run can reach session-authenticated tools and terminals). Accepts duration strings like `30m`, `1h`, `24h`. |
| `ENABLE_SUBAGENTS` | bool | `False` | ✓ | Lets a model delegate a task to a parallel sub-agent (`delegate_task` tool) with the same tools and skills. Also gates the `timer` and `send_message` tools. |
| `SUBAGENTS_MAX_CONCURRENT` | int | empty | ✓ | Most foreground sub-agents (channels, automations) at once, per worker; more wait. Empty, `0` or `-1`: no limit. |
| `SUBAGENTS_MAX_ASYNC` | int | empty | ✓ | Most background sub-agents at once, per worker; more fail with an error. Empty, `0` or `-1`: no limit. |
| `SUBAGENTS_MAX_ITERATIONS` | int | empty | ✓ | Most tool-call rounds per sub-agent; overrides `CHAT_RESPONSE_MAX_TOOL_CALL_ITERATIONS`. Empty or `0`: no limit. |
| `SUBAGENTS_MAX_OUTPUT` | int (characters) | empty | ✓ | Most characters a sub-agent returns to the parent chat; longer is cut and marked `[output truncated]`. Empty or `0`: no limit. |
| `SUBAGENTS_SYSTEM_PROMPT` | str | empty | ✓ | System prompt given to sub-agents. It is appended to the parent model's system prompt, so the sub-agent keeps the parent's instructions and adds these. Leave empty to use the built-in default. |
| `SCHEDULER_POLL_INTERVAL` | int (seconds) | `10` |  | Seconds between scheduler runs for automations and calendar alerts. Alias: `AUTOMATION_POLL_INTERVAL`. |
| `TIMER_POLL_INTERVAL` | int (seconds) | `1` |  | How often due timers of the `timer` tool are checked; shorter than `SCHEDULER_POLL_INTERVAL` so timers fire on time. |
| `CALENDAR_ALERT_LOOKAHEAD_MINUTES` | int (minutes) | `10` |  | Minutes before an event when its alert fires (toast and webhook); events can override it. |
| `ENABLE_NOTES` | bool | `True` | ✓ | Enables notes. Off hides them and the notes API returns 403 for everyone. |
| `ENABLE_COMMENTS` | bool | `False` | ✓ | Turns on comments. |
| `ENABLE_NOTIFICATIONS` | bool | `True` | ✓ | Turns on the notification inbox for all users. |
| `ENABLE_MEMORIES` | bool | `True` | ✓ | Enables or disables the memory feature, allowing models to store and retrieve long-term information about users. |
| `ENABLE_MEMORY_SYSTEM_CONTEXT` | bool | `True` | ✓ | Adds stored memories to the model's system context when memories are on. Off keeps the memory tools. Needs the `features.memories` permission. |
| `WEBHOOK_URL` | str | empty | ✓ | Sets a webhook for integration with Discord/Slack/Microsoft Teams. |
| `ENABLE_ADMIN_EXPORT` | bool | `True` |  | Allows the admin export of data, chats and the database (SQLite only). Needs a restart. |
| `ENABLE_ADMIN_CHAT_ACCESS` | bool | `True` |  | Lets admins open other users' chats (read-only in the UI; edit and delete through the API). Off hides them in the product only, not in the database. |
| `ENABLE_ADMIN_ANALYTICS` | bool | `True` |  | Shows the admin Analytics tab and mounts its API. Data is still collected when off. Needs a restart. |
| `TZ` | str | empty |  | IANA time zone (e.g. `America/New_York`) for the daily boundaries of the Analytics chart and for `{{CURRENT_DATE}}` and similar in API calls, automations and timers. Unset: `/etc/localtime`, else UTC. |
| `BYPASS_ADMIN_ACCESS_CONTROL` | bool | `True` |  | `True`: admins see every user's workspace items (models, knowledge, prompts, tools …) in lists and selectors. `False`: only their own and shared items. Alias: `ENABLE_ADMIN_WORKSPACE_CONTENT_ACCESS`. |
| `ENABLE_USER_WEBHOOKS` | bool | `False` | ✓ | Enables or disables user webhooks (each user can set a URL their notifications are POSTed to). For SSRF safety, webhook URLs that resolve to private or reserved IPs are blocked unless `ENABLE_RAG_LOCAL_WEB_FETCH` is `true`. |
| `RESPONSE_WATERMARK` | str | empty | ✓ | Text appended after a blank line when a reply is copied with its Copy button. |
| `IFRAME_CSP` | str | empty |  | Content-Security-Policy injected into all `srcdoc` iframes (artifacts, HTML previews, MCP Apps …), e.g. `default-src 'self' 'unsafe-inline' data: blob:; connect-src 'none'`. Unset: sandbox only. |
| `THREAD_POOL_SIZE` | int | empty |  | Most blocking operations (file I/O, sync handlers) running in worker threads at once; threads are created on demand. Knowledge uploads use at most half. |
| `THREAD_POOL_THREAD_NAME_PREFIX` | str | empty |  | Prefix for the names of the worker threads in the pool sized by `THREAD_POOL_SIZE`, so they can be told apart from other threads in thread dumps and profilers. Empty keeps Python's default `ThreadPoolExecutor-N_M` naming. |
| `ENABLE_CUSTOM_MODEL_FALLBACK` | bool | `False` |  | A custom model whose base model is missing uses the first of `DEFAULT_MODELS` instead of failing. |
| `SHOW_ADMIN_DETAILS` | bool | `True` | ✓ | Toggles whether to show admin user details in the interface. |
| `ENABLE_PUBLIC_ACTIVE_USERS_COUNT` | bool | `True` |  | Shows the active user count to all users; `False`: admins only. |
| `ENABLE_USER_STATUS` | bool | `True` | ✓ | Lets users set a status (emoji, message, expiry) shown to others. Off removes it and its endpoints return 403. |
| `ENABLE_EASTER_EGGS` | bool | `True` |  | Enables or disables easter egg features in the UI, such as special themes (e.g., the "Her" theme option in the theme selector). Set to `False` to hide these optional novelty features from users. |
| `ADMIN_EMAIL` | str | empty | ✓ | Admin email shown on the pending-account overlay when `SHOW_ADMIN_DETAILS` is on. Empty: the first user's. |
| `ENV` | str | `prod` (Docker), `dev` (source) |  | Environment setting. Options: `dev`, `prod`. |
| `CUSTOM_NAME` | str | empty |  | Sets `WEBUI_NAME` but polls api.openwebui.com for metadata. |
| `WEBUI_NAME` | str | `Open WebUI` |  | Sets the main WebUI name. Appends `(Open WebUI)` if overridden. |
| `DEPLOYMENT_ID` | str | empty |  | Free-form label for this deployment. It is returned as `deployment_id` by `GET /api/version`, so clients and monitors can tell deployments apart. |
| `INSTANCE_ID` | str | A random UUID generated at each start |  | Identifies the backend process in every emitted event (`instance_id`); set it to keep it stable across restarts. |
| `HOST` | str | `0.0.0.0` |  | Listen address of the Docker image: `0.0.0.0` (all interfaces) or `127.0.0.1` (local only). `open-webui serve` uses `--host` instead. |
| `PORT` | int | `8080` |  | Sets the port to run Open WebUI from. |
| `FORWARDED_ALLOW_IPS` | str | `*` |  | Comma-separated IPs or networks of reverse proxies trusted for `X-Forwarded-For` and `X-Forwarded-Proto`; `*` trusts every connection. The resulting address is used in audit logs and per-address limits. |
| `ENABLE_CHAT_RESPONSE_BASE64_IMAGE_URL_CONVERSION` | bool | `False` |  | Uploads base64 images over 1 KB in a model's Markdown output and replaces them with file URLs. |
| `ENABLE_CHAT_RESPONSE_STREAM_INPLACE_APPEND` | bool | `False` |  | Grows streamed text in place instead of copying it per chunk; same output, less memory and CPU for very long answers. |
| `ENABLE_IMAGE_CONTENT_TYPE_EXTENSION_FALLBACK` | bool | `False` |  | Guesses an image's content type from its file extension when the MIME database and stored metadata fail, e.g. on images without `/etc/mime.types`. |
| `ENABLE_PROFILE_IMAGE_URL_FORWARDING` | bool | `True` |  | Redirects profile images stored as external `http(s)://` URLs to that origin. `False` serves the default image instead and avoids leaking client IPs to those origins. |
| `PROFILE_IMAGE_ALLOWED_MIME_TYPES` | str (comma-separated MIME types) | `image/png,image/jpeg,image/gif,image/webp` |  | Comma-separated MIME types allowed for `data:` profile images, on save and on read. SVG is left out on purpose (inline scripts). |
| `PROFILE_IMAGE_MAX_DATA_URI_SIZE` | int (bytes) | empty |  | Longest `data:` profile image in bytes of base64 (e.g. `262144` ≈ 190 KiB of image); longer is rejected on save. Unset: no limit. |
| `CHAT_RESPONSE_STREAM_DELTA_CHUNK_SIZE` | int | `1` |  | Minimum number of streamed text updates batched before sending to the client; the larger of this and a model's own value applies. `1`: no batching. |
| `CHAT_STREAM_RESPONSE_CHUNK_MAX_BUFFER_SIZE` | int | empty |  | Largest streamed chunk in bytes from OpenAI-compatible connections; a larger chunk is replaced by `{}`. Empty, `0` or negative: no limit. Image models need 16 MB (`16777216`) or more. |
| `CHAT_RESPONSE_MAX_TOOL_CALL_ITERATIONS` | int | `1024` |  | Most tool-calling rounds per reply with native function calling; at the limit the model answers without tools. `-1`: no limit. Empty or invalid: `1024`. Alias: `CHAT_RESPONSE_MAX_TOOL_CALL_RETRIES`. |
| `ENABLE_RESPONSES_API_STATEFUL` | bool | `False` |  | Enables stateful session handling for the Responses API by forwarding `previous_response_id` to the upstream endpoint. When enabled, Open WebUI anchors each response to the previous one, allowing the upstream provider to maintain conversation state server-side. |
| `BYPASS_MODEL_ACCESS_CONTROL` | bool | `False` |  | Gives every user access to every model, ignoring private, public and group settings. |
| `BYPASS_RETRIEVAL_ACCESS_CONTROL` | bool | `False` |  | Skips the read check on files and knowledge collections during retrieval. Leave `false` except on a fully trusted single-tenant instance. |
| `ENABLE_RETRIEVAL_UNSCOPED_COLLECTIONS` | bool | `False` |  | Lets non-admins retrieve from collection names that match no known file, memory, web search or knowledge collection (legacy behaviour). Leave `false`. |
| `WEBUI_BUILD_HASH` | str | `dev-build` |  | Used for identifying the Git SHA of the build for releases. The Docker image sets it to the commit it was built from (the `BUILD_HASH` build argument). |
| `WEBUI_BANNERS` | list of dict | `[]` |  | Banners shown to users, as JSON: `[{"id": "…", "type": "info", "title": "…", "content": "…", "dismissible": false, "timestamp": 1000}]`; `type` is `info`, `success`, `warning` or `error`. |
| `USE_CUDA_DOCKER` | bool | `False` |  | Builds the Docker image with NVIDIA CUDA support. Enables GPU acceleration for local Whisper and embeddings. |
| `USE_SLIM_DOCKER` | bool | `False` |  | Set by the slim image: no local ML stack, no CUDA detection, `VECTOR_DB` defaults to `pgvector`. |
| `DOCKER` | bool | `False` |  | Indicates whether Open WebUI is running inside a Docker container. Used internally for environment detection. |
| `EXTERNAL_PWA_MANIFEST_URL` | str | empty |  | When defined as a fully qualified URL (e.g., https://path/to/manifest.webmanifest), requests sent to /manifest.json will use the external manifest file. When not defined, the default manifest.json file will be used. |
| `ENABLE_TITLE_GENERATION` | bool | `True` | ✓ | Enables or disables chat title generation. While it is off, the Title Auto-Generation switch in Settings > Interface is hidden. A saved choice is kept and applies again once generation is turned back on. |
| `LICENSE_KEY` | str | empty |  | Specifies the license key to use (for Enterprise users only). |
| `LICENSE_BLOB_PATH` | str | `${DATA_DIR}/l.data` |  | Path of the license blob file read once at startup (Enterprise). When the file exists, its contents are loaded alongside `LICENSE_KEY`. |
| `LICENSE_PUBLIC_KEY` | str | empty |  | Body of the PEM public key used to verify the license (Enterprise), without the `BEGIN` and `END` lines. Leave unset unless Open WebUI has given you a value. |
| `SSL_ASSERT_FINGERPRINT` | str | empty |  | Specifies the SSL assert fingerprint to use. |
| `ENABLE_COMPRESSION_MIDDLEWARE` | bool | `True` |  | Enables the HTTP response compression middleware (starlette-compress), which compresses HTTP responses using ZStd, Brotli, or Gzip, negotiated via the client's `Accept-Encoding` header. This variable is read once at startup and requires a restart to change. |
| `ENABLE_ORJSON` | bool | `True` |  | Uses orjson instead of the standard `json` module for all JSON work; payloads orjson rejects fall back automatically. |
| `DEFAULT_PROMPT_SUGGESTIONS` | list of dict | `null`: built-in | ✓ | Prompt suggestions for a new chat as a JSON list of `{"title": ["…", "…"], "content": "…"}`, shown when the model has none and the user has no chats. Unset or `null`: built-in; `[]`: none. |
| `SPACE_ID` | str | empty |  | Hugging Face Spaces only: `start.sh` creates the admin from `ADMIN_USER_EMAIL` and `ADMIN_USER_PASSWORD` and sets `WEBUI_URL` to `SPACE_HOST`. |

### AIOHTTP Client

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AIOHTTP_CLIENT_TIMEOUT` | int | empty |  | Specifies the timeout duration in seconds for the AIOHTTP client. This impacts things such as connections to Ollama and OpenAI endpoints. |
| `AIOHTTP_CLIENT_STREAM_IDLE_TIMEOUT` | int | empty |  | Seconds a streaming request may go without a chunk before it is aborted; `AIOHTTP_CLIENT_TIMEOUT` still bounds the total. |
| `AIOHTTP_CLIENT_TIMEOUT_MODEL_LIST` | int | `10` |  | Sets the timeout in seconds for fetching the model list from Ollama and OpenAI endpoints. This affects how long Open WebUI waits for each configured endpoint when loading available models. |
| `AIOHTTP_CLIENT_TIMEOUT_OPENAI_MODEL_LIST` | int | `10` |  | Alternative name for `AIOHTTP_CLIENT_TIMEOUT_MODEL_LIST`, used only when that variable is unset. |
| `AIOHTTP_CLIENT_TIMEOUT_TOOL_SERVER` | int | Inherits `AIOHTTP_CLIENT_TIMEOUT` when unset |  | Timeout in seconds for tool server calls (OpenAPI, MCP); the model gets the timeout as a tool error. For MCP, `0` or less means no limit. |
| `AIOHTTP_CLIENT_SESSION_SSL` | bool or str | `True` |  | TLS verification for outbound API calls (Ollama embeddings, audio …): `True`, `False` or a CA bundle path. `True` uses `AIOHTTP_CLIENT_SSL_CERT_FILE` if set. |
| `AIOHTTP_CLIENT_SSL_CERT_FILE` | str | empty |  | CA bundle used by every outbound HTTPS connection whose verification is `True`, e.g. for a corporate CA. |
| `AIOHTTP_CLIENT_ALLOW_REDIRECTS` | bool | `False` |  | Follows `3xx` redirects on outbound requests. Off by default against SSRF through redirects to internal addresses. |
| `AIOHTTP_CLIENT_ASYNC_DNS_RESOLVER` | bool | `False` |  | Resolves hostnames with the c-ares resolver instead of the operating system; faster on busy instances. Needs a restart. |
| `USER_AGENT` | str | empty |  | `User-Agent` of the web loader (web search, `fetch_url`, Attach Webpage). Set a browser-like value if sites answer with 403 or empty pages. |
| `AIOHTTP_CLIENT_TIMEOUT_TOOL_SERVER_DATA` | int | `10` |  | Sets the timeout in seconds for retrieving tool server metadata/configuration (for example, loading server data/spec information). |
| `AIOHTTP_CLIENT_TIMEOUT_MACHINE` | int | `AIOHTTP_CLIENT_TIMEOUT_TOOL_SERVER_DATA`, else `60` |  | Timeout in seconds for requests to a machine (files, skills, uploads). Empty or `0` or less: none. Alias: `AIOHTTP_CLIENT_TIMEOUT_TERMINAL`. |
| `AIOHTTP_FILE_STREAM_CHUNK_SIZE` | int | `1048576` (1 MiB) |  | Chunk size in bytes for streaming files to and from external services. Invalid: 1 MiB. |
| `AIOHTTP_CLIENT_SESSION_TOOL_SERVER_SSL` | bool or str | `True` |  | TLS verification for tool servers, MCP included: `True`, `False` or a CA bundle path. `True` uses `AIOHTTP_CLIENT_SSL_CERT_FILE` if set. |
| `MCP_INITIALIZE_TIMEOUT` | int | `10` |  | Timeout in seconds for MCP requests other than tool calls (connect, list tools, read resources); dozens of tools can need 30–60 s. |
| `AIOHTTP_POOL_CONNECTIONS` | int | empty |  | Most concurrent connections in the shared outbound connection pool. Unset: no limit. |
| `AIOHTTP_POOL_CONNECTIONS_PER_HOST` | int | empty |  | Maximum number of concurrent connections to any single host in the shared AIOHTTP pool. When unset, there is no per-host cap. Useful for staying under provider-side rate or connection limits. |
| `AIOHTTP_POOL_DNS_TTL` | int | `300` |  | DNS cache TTL in seconds for the shared AIOHTTP pool. Negative or invalid values fall back to `300`. Increase for stable infrastructure; decrease if upstream hosts change IPs frequently. |
| `REQUESTS_VERIFY` | bool | `True` |  | Controls SSL/TLS verification for synchronous `requests` (e.g., Tika, External Reranker). Set to `False` to bypass certificate verification for self-signed certificates. |

### Directories

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `DATA_DIR` | str | `/app/backend/data` (Docker) |  | Base directory for data: uploads, cache, vector database, `webui.db`. |
| `FRONTEND_BUILD_DIR` | str | `../build` |  | Specifies the location of the built frontend files. |
| `STATIC_DIR` | str | `/app/backend/open_webui/static` (Docker) |  | Directory static assets are served from; overwritten from the bundled assets on every start. |
| `SENTENCE_TRANSFORMERS_HOME` | str | `/app/backend/data/cache/embedding/models` (Docker) |  | Download cache of local embedding, reranking and tokenizer models. |
| `HF_HUB_CACHE` | str | empty |  | Tokenizer cache when `SENTENCE_TRANSFORMERS_HOME` is unset. |

### Logging

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `GLOBAL_LOG_LEVEL` | str | `INFO` |  | Log level of all components: `DEBUG`, `INFO`, `WARNING`, `ERROR` or `CRITICAL`. Higher levels also save CPU. |
| `LOG_FORMAT` | str | empty |  | `json` writes single-line JSON logs and hides the startup banner; anything else: plain text. |
| `LOGURU_DIAGNOSE` | bool | `False` |  | Adds local variables to logged tracebacks; leaks tokens and prompts into logs, so only for debugging. |
| `ENABLE_AUDIT_STDOUT` | bool | `False` |  | Controls whether audit logs are output to stdout (console). Useful for containerized environments where logs are collected from stdout. |
| `ENABLE_AUDIT_LOGS_FILE` | bool | `True` |  | Controls whether audit logs are written to a file. When enabled, logs are written to the location specified by `AUDIT_LOGS_FILE_PATH`. |
| `ENABLE_AUDIT_LOGS_FILE_STARTUP_CHECK` | bool | `False` |  | Stops Open WebUI from starting when audit logging is on and the audit log file cannot be opened. By default it logs the error and starts without the audit log file. |
| `AUDIT_LOGS_FILE_PATH` | str | `${DATA_DIR}/audit.log` |  | Configures where the audit log file is stored. Enables storing logs in separate volumes or custom locations for better organization and persistence. |
| `AUDIT_LOG_FILE_ROTATION_SIZE` | str | `10MB` |  | Specifies the maximum size of the audit log file before rotation occurs (e.g., `10MB`, `100MB`, `1GB`). |
| `AUDIT_UVICORN_LOGGER_NAMES` | str | `uvicorn.access` |  | Comma-separated logger names (no spaces) whose output Open WebUI takes over in its own format and level; not related to the audit log. Default: Uvicorn's access log. |
| `AUDIT_LOG_LEVEL` | str | empty |  | Audit detail: `NONE`, `METADATA`, `REQUEST` (with request bodies) or `REQUEST_RESPONSE`. Auth requests only ever log metadata. |
| `ENABLE_AUDIT_GET_REQUESTS` | bool | `False` |  | Also audits `GET` requests; by default only changing methods are logged. |
| `MAX_BODY_LOG_SIZE` | int | `2048` |  | Sets the maximum size in bytes for request/response bodies in audit logs. Bodies larger than this are truncated. |
| `ENABLE_AUDIT_ANONYMOUS_REQUESTS` | bool | `False` |  | Also audits requests without credentials; sign-in, sign-out, sign-up and MFA are always logged. |
| `AUDIT_EXCLUDED_PATHS` | str | `/chats,/chat,/folders` |  | Comma-separated paths not audited, without leading slash, with or without `/api/v1` (e.g. `chats`). Ignored if `AUDIT_INCLUDED_PATHS` is set. The default `/chat` skips chat completions. |
| `AUDIT_INCLUDED_PATHS` | str | empty |  | Comma-separated paths that are the only ones audited, matched like `AUDIT_EXCLUDED_PATHS` (which is then ignored); e.g. `openai`, `ollama`. Auth endpoints are always logged. |

### Ollama

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_OLLAMA_API` | bool | `True` | ✓ | Enables the use of Ollama APIs. |
| `OLLAMA_BASE_URL` | str | `http://localhost:11434` |  | Configures the Ollama backend URL. Alias: `OLLAMA_API_BASE_URL`. |
| `OLLAMA_BASE_URLS` | str | empty | ✓ | Configures load-balanced Ollama backend hosts, separated by `;`. See `OLLAMA_BASE_URL`. Takes precedence over`OLLAMA_BASE_URL`. |
| `OLLAMA_API_CONFIGS` | str (JSON) | `{}` |  | Per-connection settings for Ollama as JSON, keyed by the index in `OLLAMA_BASE_URLS`: `enable`, `prefix_id`, `model_ids`, `tags`, `connection_type`. |
| `USE_OLLAMA_DOCKER` | bool | `False` |  | Builds the Docker image with a bundled Ollama instance. |
| `K8S_FLAG` | bool | `False` |  | If set, assumes Helm chart deployment and sets `OLLAMA_BASE_URL` to `http://ollama-service.open-webui.svc.cluster.local:11434`. |

### OpenAI

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_OPENAI_API` | bool | `True` | ✓ | Enables OpenAI-compatible connections. Off empties the model list and the OpenAI endpoints return 503. |
| `OPENAI_API_BASE_URL` | str | `https://api.openai.com/v1` |  | Configures the OpenAI base API URL. |
| `OPENAI_API_BASE_URLS` | str | empty | ✓ | Supports balanced OpenAI base API URLs, semicolon-separated. |
| `OPENAI_API_KEY` | str | empty |  | Sets the OpenAI API key. |
| `OPENAI_API_KEYS` | str | empty | ✓ | Supports multiple OpenAI API keys, semicolon-separated. |
| `OPENAI_API_CONFIGS` | str (JSON) | `{}` |  | Per-connection settings for OpenAI-compatible APIs as JSON, keyed by the index in `OPENAI_API_BASE_URLS`: `enable`, `prefix_id`, `model_ids`, `tags`, `connection_type`. |
| `ENABLE_OPENAI_API_PASSTHROUGH` | bool | `False` |  | Lets the catch-all `/openai/{path}` forward any request upstream with the admin's API key and no access control. Off: 403. |

### Tasks

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `TASK_MODEL` | str | empty | ✓ | The default model to use for tasks such as title and web search query generation when using Ollama models. |
| `TASK_MODEL_EXTERNAL` | str | empty | ✓ | The default model to use for tasks such as title and web search query generation when using OpenAI-compatible endpoints. |
| `TASK_MODEL_PARAMS` | dict (JSON object) | `{}` |  | Generation parameters for background tasks as JSON (same keys as a model's advanced parameters). Empty: titles stop at 1000 tokens, other tasks send none; anything set drops that limit, so add `max_tokens`. |
| `ENABLE_TOOL_CALL_LABELS` | bool | `False` | ✓ | Native function calling: asks the model for a short label per tool call (in the user's language), shown instead of the default text, via an extra `__labels__` argument removed before the tool runs. |
| `ENABLE_TOOL_PERMISSIONS` | bool | `False` | ✓ | Adds Tool Permissions to the chat's + menu: Full access, Ask for approval, or Auto (with `ENABLE_TOOL_PERMISSIONS_AUTO`). Off: full access always. Experimental. |
| `ENABLE_TOOL_PERMISSIONS_AUTO` | bool | `False` | ✓ | Adds the Auto mode, where `TOOL_PERMISSIONS_AUTO_ENGINE` decides per tool call whether it needs approval; default for users without a choice. |
| `TOOL_PERMISSIONS_AUTO_ENGINE` | str (empty or decisions) | empty | ✓ | Who decides approvals in Auto: empty: the chat model (policy in the system prompt, `__approval__` argument); `decisions`: the service at `TOOL_PERMISSIONS_AUTO_DECISIONS_API_BASE_URL`; anything else: always ask. |
| `TOOL_PERMISSIONS_AUTO_PROMPT` | str | empty | ✓ | Approval policy for Auto, used by both engines; replaces the built-in policy. Empty: built-in. |
| `TOOL_PERMISSIONS_AUTO_DECISIONS_API_BASE_URL` | str | `https://api.openai.com/v1` | ✓ | Base URL of the approval review service; requests go to `<base URL>/decisions`. HTTP(S) without credentials, query or fragment. |
| `TOOL_PERMISSIONS_AUTO_DECISIONS_API_KEY` | str | empty | ✓ | API key sent as a Bearer token to the review service. Without a key, no `Authorization` header is sent. |
| `TOOL_PERMISSIONS_AUTO_DECISIONS_MODEL` | str | `gpt-6-luna` | ✓ | Model name sent to the review service. |
| `TOOL_PERMISSIONS_AUTO_DECISIONS_THRESHOLD` | float | `0.5` | ✓ | `0`–`1`: a call asks for approval when the service's probability reaches this value; out of range: always ask. |
| `ENABLE_CONTEXT_COMPACTION` | bool | `False` | ✓ | Summarizes older messages into a checkpoint when a chat's estimated context exceeds `CONTEXT_COMPACTION_TOKEN_THRESHOLD`; checked each turn and between tool rounds. |
| `CONTEXT_COMPACTION_MODEL` | str | empty | ✓ | Model that writes compaction summaries. Empty or unavailable: the chat's model. |
| `CONTEXT_COMPACTION_TOKEN_THRESHOLD` | int | `80000` | ✓ | Estimated context in tokens above which compaction runs; a model can override it (`compact_token_threshold`) up to `CONTEXT_COMPACTION_TOKEN_CAP`. |
| `CONTEXT_COMPACTION_TOKEN_CAP` | int | `CONTEXT_COMPACTION_TOKEN_THRESHOLD` |  | Upper limit in tokens for per-model compaction thresholds. Unset: `CONTEXT_COMPACTION_TOKEN_THRESHOLD`. |
| `CONTEXT_COMPACTION_RETENTION_PERCENTAGE` | int | `40` | ✓ | Percentage of the newest messages kept verbatim during compaction, clamped to `10`–`50`; splits at turn or tool-round boundaries. |
| `CONTEXT_COMPACTION_PROMPT_TEMPLATE` | str | empty | ✓ | Summarization prompt for compaction with `{{COMPACTED_MESSAGES}}` and `{{RECENT_MESSAGES}}`. Empty: built-in. |
| `ENABLE_TOOL_SEARCH` | bool | `False` | ✓ | Native mode: leaves large tool definitions out of the request; the model finds them with `search_tools` and runs them with `call_tool`. Experimental. |
| `TOOL_SEARCH_ENGINE` | str (bm25, embeddings or decisions) | `bm25` | ✓ | How Tool Search matches: `bm25` (keywords), `embeddings` (the document embedding model) or `decisions` (a Decisions API service). |
| `TOOL_SEARCH_DECISIONS_API_BASE_URL` | str | `https://api.openai.com/v1` | ✓ | Base URL of the Tool Search service; requests go to `<base URL>/decisions`. HTTP(S) without credentials, query or fragment. |
| `TOOL_SEARCH_DECISIONS_API_KEY` | str | empty | ✓ | API key sent as a Bearer token to the Tool Search Decisions service. Without a key, no `Authorization` header is sent. |
| `TOOL_SEARCH_DECISIONS_MODEL` | str | `gpt-6-luna` | ✓ | Model name sent to the Tool Search Decisions service. |
| `TOOL_SEARCH_DECISIONS_THRESHOLD` | float | `0.5` | ✓ | A value from `0` to `1`. Only tools whose relevance probability is at or above this value are returned. |
| `TOOL_SEARCH_DECISIONS_PROMPT` | str | empty | ✓ | Instructions the Decisions service follows when it rates a tool's relevance. The search query and tool definition are added automatically. |
| `TOOL_SEARCH_DEFER_THRESHOLD` | int | `400` | ✓ | Length in characters above which a tool's JSON definition is deferred; `0` defers all. |
| `TOOL_SEARCH_ALWAYS_LOADED` | str (comma-separated) | empty | ✓ | Comma-separated tool names or globs always sent in full, e.g. `jira_create_issue,github_*`; case-sensitive, MCP tools carry their server ID as prefix. |
| `TOOL_SEARCH_LIST_TOOLS` | bool | `True` | ✓ | Lists name and short description of every deferred tool in the system prompt. |
| `TOOL_SEARCH_DEFER_BUILTIN_TOOLS` | bool | `True` | ✓ | Lets Tool Search defer built-in tools like any other tool. Set it to `False` to always send built-in tools in full. |
| `TITLE_GENERATION_PROMPT_TEMPLATE` | str | empty | ✓ | Prompt to use when generating chat titles. |
| `ENABLE_FOLLOW_UP_GENERATION` | bool | `True` | ✓ | Generates follow-up questions after a reply; off also hides the user switch for it. |
| `FOLLOW_UP_GENERATION_PROMPT_TEMPLATE` | str | empty | ✓ | Prompt used to generate the follow-up suggestions, the messages the user is likely to send next. |
| `TOOLS_FUNCTION_CALLING_PROMPT_TEMPLATE` | str | empty | ✓ | Legacy mode only: system prompt of the tool-selection request; `{{TOOLS}}` is the JSON list of tools, the reply must hold `{"tool_calls": [{"name": …, "parameters": {…}}]}`. |

### Code Execution

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_CODE_EXECUTION` | bool | `True` | ✓ | Enables or disables code execution. |
| `CODE_EXECUTION_ENGINE` | str | `pyodide` | ✓ | Specifies the code execution engine to use. `pyodide` (browser) and `jupyter` (server) are legacy engines; for full Python and shell access use Open Terminal instead. |
| `CODE_EXECUTION_JUPYTER_URL` | str | empty | ✓ | Specifies the Jupyter URL to use for code execution. |
| `CODE_EXECUTION_JUPYTER_AUTH` | str | empty | ✓ | Specifies the Jupyter authentication method to use for code execution. |
| `CODE_EXECUTION_JUPYTER_AUTH_TOKEN` | str | empty | ✓ | Specifies the Jupyter authentication token to use for code execution. |
| `CODE_EXECUTION_JUPYTER_AUTH_PASSWORD` | str | empty | ✓ | Specifies the Jupyter authentication password to use for code execution. |
| `CODE_EXECUTION_JUPYTER_TIMEOUT` | int | `60` | ✓ | Specifies the timeout for Jupyter code execution. |
| `ENABLE_PYODIDE_FILE_PERSISTENCE` | bool | `False` |  | Keeps Pyodide's file system (`/mnt/uploads/`) across page reloads; needs Pyodide to run same-origin, which relaxes its sandbox. |

### Code Interpreter

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_CODE_INTERPRETER` | bool | `True` | ✓ | Enables or disables code interpreter. |
| `CODE_INTERPRETER_ENGINE` | str | `pyodide` | ✓ | Specifies the code interpreter engine to use. `pyodide` and `jupyter` are legacy engines; for full Python and shell access use Open Terminal instead. |
| `CODE_INTERPRETER_BLOCKED_MODULES` | str (comma-separated list of module names) | empty |  | Comma-separated Python modules whose direct `import` the code interpreter refuses. Not a security boundary: indirect imports still work. |
| `CODE_INTERPRETER_PROMPT_TEMPLATE` | str | empty | ✓ | Specifies the prompt template to use for code interpreter. |
| `CODE_INTERPRETER_JUPYTER_URL` | str | `CODE_EXECUTION_JUPYTER_URL` | ✓ | Specifies the Jupyter URL to use for code interpreter. |
| `CODE_INTERPRETER_JUPYTER_AUTH` | str | `CODE_EXECUTION_JUPYTER_AUTH` | ✓ | Specifies the Jupyter authentication method to use for code interpreter. |
| `CODE_INTERPRETER_JUPYTER_AUTH_TOKEN` | str | `CODE_EXECUTION_JUPYTER_AUTH_TOKEN` | ✓ | Specifies the Jupyter authentication token to use for code interpreter. |
| `CODE_INTERPRETER_JUPYTER_AUTH_PASSWORD` | str | `CODE_EXECUTION_JUPYTER_AUTH_PASSWORD` | ✓ | Specifies the Jupyter authentication password to use for code interpreter. |
| `CODE_INTERPRETER_JUPYTER_TIMEOUT` | int | `CODE_EXECUTION_JUPYTER_TIMEOUT`, else `60` | ✓ | Specifies the timeout for the Jupyter code interpreter. |

### Tool Servers

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `TOOL_SERVER_CONNECTIONS` | str (JSON array) | `[]` |  | JSON array of OpenAPI/MCPO tool server connections; for mcpo routes `path` points at the mounted tool. Invalid JSON: `[]`. |

### Machines

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `MACHINE_CONNECTIONS` | str (JSON array) | `[]` | ✓ | JSON array of machines (Open Terminal instances or orchestrators), proxied so URL and key never reach the browser; `access_grants` limit them to groups. Alias: `TERMINAL_SERVER_CONNECTIONS`. |
| `MACHINE_PROXY_HEADERS` | str (JSON object) | `{}` |  | Response headers added to terminal proxy responses as a JSON object, overriding the terminal's own. Invalid JSON: `{}`. Alias: `TERMINAL_PROXY_HEADERS`. |

### Autocomplete

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_AUTOCOMPLETE_GENERATION` | bool | `False` | ✓ | Enables or disables autocomplete generation. |
| `AUTOCOMPLETE_GENERATION_INPUT_MAX_LENGTH` | int | `-1` | ✓ | Sets the maximum input length for autocomplete generation. |
| `AUTOCOMPLETE_GENERATION_PROMPT_TEMPLATE` | str | built-in | ✓ | Sets the prompt template for autocomplete generation. |

### Evaluation and Router Models

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ROUTER_MODELS` | str (JSON) | `[]` |  | Router models as a JSON list, as in Settings > Models; contains the Decisions API key, so treat it as a secret. |
| `AUXILIARY_EMBEDDING_MODEL` | str | `TaylorAI/bge-micro-v2` |  | SentenceTransformers model the evaluation leaderboard uses to weight feedback by tag similarity; not loaded on the slim image. |
| `ENABLE_MESSAGE_RATING` | bool | `True` | ✓ | Enables message rating feature. |
| `ENABLE_COMMUNITY_SHARING` | bool | `True` | ✓ | Shows the Open WebUI Community links and Share buttons for prompts, tools, models, skills, functions and chats, and stats sync. |

### Tags Generation

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_TAGS_GENERATION` | bool | `True` | ✓ | Enables or disables tag generation. While it is off, the Chat Tags Auto-Generation switch in Settings > Interface is hidden. A saved choice is kept and applies again once generation is turned back on. |
| `TAGS_GENERATION_PROMPT_TEMPLATE` | str | empty | ✓ | Sets the prompt template for tag generation. |

### API Key Endpoint Restrictions

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_API_KEYS` | bool | `False` | ✓ | Enables the API key creation feature, allowing users to generate API keys for programmatic access to Open WebUI. |
| `ENABLE_API_KEYS_ENDPOINT_RESTRICTIONS` | bool | `False` | ✓ | Enables API key endpoint restrictions for added security and configurability, allowing administrators to limit which endpoints can be accessed using API keys. Alias: `ENABLE_API_KEY_ENDPOINT_RESTRICTIONS`. |
| `API_KEYS_ALLOWED_ENDPOINTS` | str | `os.getenv('API_KEY_ALLOWED_ENDPOINTS', '')` | ✓ | Specifies a comma-separated list of allowed API endpoints when API key endpoint restrictions are enabled. Alias: `API_KEY_ALLOWED_ENDPOINTS`. |
| `CUSTOM_API_KEY_HEADER` | str | `x-api-key` |  | Header the API key is read from, e.g. `X-OpenWebUI-Key`, when a proxy in front uses `Authorization` itself. |

### Model Caching

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_BASE_MODELS_CACHE` | bool | `False` | ✓ | Caches the model lists of Ollama and OpenAI-compatible connections, fewer upstream calls. |
| `MODELS_CACHE_TTL` | int | `1` |  | Seconds model lists stay cached per process; cleared when connections are saved. Empty or `0`: until then or restart. |
| `JWT_EXPIRES_IN` | str | `4w` | ✓ | Lifetime of a sign-in token: number plus unit `ms`, `s`, `m`, `h`, `d` or `w`, e.g. `4w`; `-1`: never. |
| `SESSION_EXPIRES_IN` | str | `90d` | ✓ | Idle lifetime of a renewable native-app session (e.g. Tether): number plus unit, e.g. `90d`, at least 1 s; each renewal extends it. |

### Memory

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_MEMORY_BACKGROUND_REVIEW` | bool | `False` | ✓ | When enabled, Open WebUI periodically reviews recent conversation in the background and updates the user's `context` memories automatically, instead of only on explicit save. Off by default. |
| `MEMORIES_REVIEW_INTERVAL_TURNS` | int | `10` | ✓ | How many conversation turns elapse between background memory reviews when `ENABLE_MEMORY_BACKGROUND_REVIEW` is enabled. |
| `MEMORIES_CONTEXT_CHAR_LIMIT` | int | `2000` | ✓ | Maximum number of characters of `context`-type memories injected into the prompt. Anything beyond this budget is cut off. |
| `MEMORIES_USER_CHAR_LIMIT` | int | `2000` | ✓ | Maximum number of characters of `user`-type memories injected into the prompt. |

## Security Variables

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_FORWARD_USER_INFO_HEADERS` | str | `False` |  | When `true`, Open WebUI attaches the signed-in user's identity to its outbound requests, plus the chat and message session IDs where applicable. This enables per-user authorization, auditing, rate limiting and request tracing on external services. |
| `FORWARD_USER_INFO_HEADER_USER_NAME` | str | `X-OpenWebUI-User-Name` |  | Customizes the header name used to forward the user's display name. Change this if your infrastructure requires a specific header prefix. |
| `FORWARD_USER_INFO_HEADER_USER_ID` | str | `X-OpenWebUI-User-Id` |  | Customizes the header name used to forward the user's ID. |
| `FORWARD_USER_INFO_HEADER_USER_EMAIL` | str | `X-OpenWebUI-User-Email` |  | Customizes the header name used to forward the user's email address. |
| `FORWARD_USER_INFO_HEADER_AUTH_TYPE` | str | `X-OpenWebUI-Auth-Type` |  | Renames the header carrying how the caller authenticated, `jwt` for a browser session or `api_key` for an API key. Only sent on OpenAI and Ollama connections, and only when `ENABLE_FORWARD_USER_INFO_HEADERS` is on. |
| `FORWARD_USER_INFO_HEADER_USER_ROLE` | str | `X-OpenWebUI-User-Role` |  | Customizes the header name used to forward the user's role. |
| `FORWARD_SESSION_INFO_HEADER_CHAT_ID` | str | `X-OpenWebUI-Chat-Id` |  | Customizes the header name used to forward the current chat/session ID. |
| `FORWARD_SESSION_INFO_HEADER_MESSAGE_ID` | str | `X-OpenWebUI-Message-Id` |  | Customizes the header name used to forward the current message ID. This header is required for external tool event emitting. |
| `FORWARD_USER_INFO_HEADER_JWT_SECRET` | str | empty |  | With `ENABLE_FORWARD_USER_INFO_HEADERS`: sends the user identity as one HS256 JWT (`sub`, `email`, `name`, `role`) signed with this secret instead of plain `X-OpenWebUI-User-*` headers. |
| `FORWARD_USER_INFO_HEADER_JWT` | str | `X-OpenWebUI-User-Jwt` |  | Name of the header that carries the signed JWT when `FORWARD_USER_INFO_HEADER_JWT_SECRET` is set. |
| `FORWARD_USER_INFO_HEADER_JWT_EXPIRES_SECONDS` | int | `300` |  | Lifetime in seconds of the forwarded-identity JWT (its `exp` claim). A fresh token is minted on every request, so this only needs to cover clock skew between Open WebUI and the upstream verifier. |
| `ENABLE_WEB_LOADER_SSL_VERIFICATION` | bool | `True` | ✓ | Verifies TLS certificates when the web loader and `fetch_url` fetch sites; the CA from `AIOHTTP_CLIENT_SESSION_SSL` applies. |
| `WEBUI_SESSION_COOKIE_SAME_SITE` | str | `lax` |  | Sets the `SameSite` attribute for session cookies. Options: `lax`, `strict`, `none`. |
| `WEBUI_SESSION_COOKIE_SECURE` | bool | `False` |  | Sets the `Secure` attribute for session cookies if set to `True`. |
| `WEBUI_AUTH_COOKIE_SAME_SITE` | str | `lax` |  | Sets the `SameSite` attribute for auth cookies. Options: `lax`, `strict`, `none`. |
| `WEBUI_AUTH_COOKIE_SECURE` | bool | `False` |  | Sets the `Secure` attribute for auth cookies if set to `True`. |
| `WEBUI_AUTH` | bool | `True` |  | This setting enables or disables authentication. |
| `WEBUI_AUTH_SIGNOUT_REDIRECT_URL` | str | empty |  | URL the browser is sent to after signing out. The sign-out endpoint returns it as `redirect_url`, and for OpenID providers with an end-session endpoint it is passed along as `post_logout_redirect_uri`. |
| `ENABLE_MFA` | bool | `False` | ✓ | Requires an authenticator code after every sign-in (password, LDAP, OAuth, trusted header). Needs `WEBUI_AUTH` and `ENABLE_PERSISTENT_CONFIG`; startup fails otherwise. |
| `MFA_ALLOW_OAUTH_BYPASS` | bool | `False` | ✓ | Lets OAuth/OIDC users skip the authenticator code, when the identity provider enforces its own second factor. |
| `MFA_ALLOW_TRUSTED_HEADER_BYPASS` | bool | `False` | ✓ | Lets users who sign in through trusted-header authentication skip the authenticator code while `ENABLE_MFA` is on. Use it when your authenticating proxy already enforces a second factor. |
| `MFA_ENCRYPTION_KEY` | str | empty |  | Fernet key that encrypts authenticator secrets instead of one derived from `WEBUI_SECRET_KEY`, which can then be rotated. |
| `ENABLE_PASSWORD_VALIDATION` | bool | `False` |  | Enables password complexity validation for user accounts. When enabled, passwords must meet the complexity requirements defined by `PASSWORD_VALIDATION_REGEX_PATTERN` during signup, password updates, and user creation operations. This helps enforce stronger password policies across the application. |
| `PASSWORD_VALIDATION_REGEX_PATTERN` | str | `^(?=.*[a-z])(?=.*[A-Z])(?=.*\d)(?=.*[^\w\s]).{8,}$` |  | Password rule with `ENABLE_PASSWORD_VALIDATION`. Default: at least 8 characters with upper and lower case, a digit and a special character. |
| `PASSWORD_VALIDATION_HINT` | str | empty |  | Message shown when a password fails `PASSWORD_VALIDATION_REGEX_PATTERN`. |
| `WEBUI_SECRET_KEY` | str | Automatically generated (see below) |  | Signs JWTs and encrypts secrets at rest (OAuth tokens for MCP, app API keys). The Docker image generates one if unset. Alias: `WEBUI_JWT_SECRET_KEY`. |
| `WEBUI_SECRET_KEY_FILE` | str | `.webui_secret_key` |  | File where `start.sh` stores the generated `WEBUI_SECRET_KEY` and reads it back; unused when `WEBUI_SECRET_KEY` is set. |
| `WEBUI_SECRET_KEY_LENGTH` | int | `24` |  | How much randomness goes into an auto-generated `WEBUI_SECRET_KEY`. Only read on the first start, when no key is set in the environment and no key file exists yet. |
| `ENABLE_VALVE_ENCRYPTION` | bool | `False` |  | When enabled, plugin (Tool and Function) Valve values are encrypted at rest using Fernet (AES-128) instead of being stored as plaintext JSON in the database. Useful when Valves hold secrets like API keys. |
| `ENABLE_VERSION_UPDATE_CHECK` | bool | `True` |  | Checks GitHub for new versions (release builds only) and shows a notice. |
| `OFFLINE_MODE` | bool | `False` |  | Disables Open WebUI's network connections for update checks and automatic model downloads. |
| `HF_HUB_OFFLINE` | int | `0` |  | `1` keeps Hugging Face offline: no model downloads, so local embedding and reranking need cached models. |
| `RESET_CONFIG_ON_START` | bool | `False` |  | Clears saved settings at startup and reloads them from defaults and environment (and `DATA_DIR/config.json` if present). Set it for one start only. |
| `SAFE_MODE` | bool | `False` |  | Enables safe mode, which disables potentially unsafe features, deactivating all functions. |
| `CORS_ALLOW_ORIGIN` | str | `*` |  | Sets the allowed origins for Cross-Origin Resource Sharing (CORS). Smicolon ';' separated list of allowed origins. |
| `CORS_ALLOW_CUSTOM_SCHEME` | str | empty |  | Further URL schemes besides `http` and `https` allowed as CORS origins. |
| `RAG_EMBEDDING_MODEL_TRUST_REMOTE_CODE` | bool | `True` |  | Determines whether to allow custom models defined on the Hub in their own modeling files. |
| `RAG_RERANKING_MODEL_TRUST_REMOTE_CODE` | bool | `True` |  | Determines whether to allow custom models defined on the Hub in their own. modeling files for reranking. |
| `RAG_EMBEDDING_MODEL_AUTO_UPDATE` | bool | `True` |  | Checks Hugging Face for `RAG_EMBEDDING_MODEL` on every start with the SentenceTransformers engine; startup waits for it. `False` loads the cached copy. Forced off by `OFFLINE_MODE`. |
| `RAG_RERANKING_MODEL_AUTO_UPDATE` | bool | `True` |  | Toggles automatic update of the reranking model. |

**Security Headers**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `HSTS` | str | unset: no header |  | Sets the response header `Strict-Transport-Security`, e.g. `max-age=31536000;includeSubDomains`. An invalid value sends that example. |
| `XFRAME_OPTIONS` | str | unset: no header |  | Sets the response header `X-Frame-Options`: `DENY` or `SAMEORIGIN`; invalid sends `DENY`. |
| `XCONTENT_TYPE` | str | unset: no header |  | Sets the response header `X-Content-Type-Options`; any value sends `nosniff`. |
| `XDOWNLOAD_OPTIONS` | str | unset: no header |  | Sets the response header `X-Download-Options`; any value sends `noopen`. |
| `XPERMITTED_CROSS_DOMAIN_POLICIES` | str | unset: no header |  | Sets the response header `X-Permitted-Cross-Domain-Policies`: `none`, `master-only`, `by-content-type` or `by-ftp-filename`; invalid sends `none`. |
| `REFERRER_POLICY` | str | unset: no header |  | Sets the response header `Referrer-Policy`, standard values such as `strict-origin-when-cross-origin`; invalid sends `no-referrer`. |
| `PERMISSIONS_POLICY` | str | unset: no header |  | Sets the response header `Permissions-Policy`, e.g. `camera=(),microphone=(),geolocation=()`; invalid sends `none`. |
| `CONTENT_SECURITY_POLICY` | str | unset: no header |  | Sets the response header `Content-Security-Policy`, sent as given. `script-src` needs `'unsafe-inline'`, or the frontend breaks. |
| `CONTENT_SECURITY_POLICY_REPORT_ONLY` | str | unset: no header |  | Sets the response header `Content-Security-Policy-Report-Only`, sent as given. |
| `CROSS_ORIGIN_EMBEDDER_POLICY` | str | unset: no header |  | Sets the response header `Cross-Origin-Embedder-Policy`: `unsafe-none`, `require-corp` or `credentialless`; invalid sends `require-corp`. With `require-corp` and an opener policy of `same-origin`, resources from other origins may break. |
| `CROSS_ORIGIN_OPENER_POLICY` | str | unset: no header |  | Sets the response header `Cross-Origin-Opener-Policy`: `unsafe-none`, `same-origin-allow-popups` or `same-origin`; invalid sends `same-origin`. |
| `CROSS_ORIGIN_RESOURCE_POLICY` | str | unset: no header |  | Sets the response header `Cross-Origin-Resource-Policy`: `same-site`, `same-origin` or `cross-origin`; invalid sends `same-origin`. |
| `REPORTING_ENDPOINTS` | str | unset: no header |  | Sets the response header `Reporting-Endpoints`, sent as given, e.g. `default="https://reports.example/csp"`. |

## Vector Database

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `VECTOR_DB` | str | `chroma` (`pgvector` on slim) |  | Specifies which vector database system to use. This setting determines which vector storage system will be used for managing embeddings. Options: - `chroma`, `elasticsearch`, `mariadb-vector`, `milvus`, `opengauss`, `opensearch`, `pgvector`, `qdrant`, `pinecone`, `s3vector`, `oracle23ai`, `weaviate`, `valkey`. |

### ChromaDB

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `CHROMA_TENANT` | str | chromadb default |  | Sets the tenant for ChromaDB to use for RAG embeddings. |
| `CHROMA_DATABASE` | str | chromadb default |  | Sets the database in the ChromaDB tenant to use for RAG embeddings. |
| `CHROMA_HTTP_HOST` | str | empty |  | Host of a remote ChromaDB server; unset: embedded local ChromaDB. Required for several replicas; run the server at the bundled client's version. |
| `CHROMA_HTTP_PORT` | int | `8000` |  | Specifies the port of a remote ChromaDB Server. |
| `CHROMA_HTTP_HEADERS` | str | empty |  | A comma-separated list of HTTP headers to include with every ChromaDB request. |
| `CHROMA_HTTP_SSL` | bool | `False` |  | Controls whether or not SSL is used for ChromaDB Server connections. |
| `CHROMA_CLIENT_AUTH_PROVIDER` | str | empty |  | Specifies an authentication provider for remote ChromaDB Server. |
| `CHROMA_CLIENT_AUTH_CREDENTIALS` | str | empty |  | Specifies auth credentials for remote ChromaDB Server. |

### Elasticsearch

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ELASTICSEARCH_API_KEY` | str | empty |  | Specifies the Elasticsearch API key. |
| `ELASTICSEARCH_CA_CERTS` | str | empty |  | Specifies the path to the CA certificates for Elasticsearch. |
| `ELASTICSEARCH_CLOUD_ID` | str | empty |  | Specifies the Elasticsearch cloud ID. |
| `ELASTICSEARCH_INDEX_PREFIX` | str | `open_webui_collections` |  | Specifies the prefix for the Elasticsearch index. |
| `ELASTICSEARCH_PASSWORD` | str | empty |  | Specifies the password for Elasticsearch. |
| `ELASTICSEARCH_URL` | str | `https://localhost:9200` |  | Specifies the URL for the Elasticsearch instance. |
| `ELASTICSEARCH_USERNAME` | str | empty |  | Specifies the username for Elasticsearch. |

### Milvus

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `MILVUS_URI` | str | `${DATA_DIR}/vector_db/milvus.db` - Example (Remote): `http://your-server-ip:19530` |  | Specifies the URI for connecting to the Milvus vector database. This can point to a local or remote Milvus server based on the deployment configuration. |
| `MILVUS_DB` | str | `default` |  | Specifies the database to connect to within a Milvus instance. |
| `MILVUS_TOKEN` | str | empty |  | Specifies an optional connection token for Milvus. Required when connecting to a remote Milvus server with authentication enabled. Format is `username:password`. |
| `MILVUS_SERVER_PEM_PATH` | str | empty |  | CA or server certificate trusted for Milvus over TLS (`MILVUS_URI` with `https://`). Empty: default trust store. |
| `MILVUS_INDEX_TYPE` | str | `HNSW` |  | Index type for new Milvus collections: `AUTOINDEX` (recommended for standalone), `FLAT`, `IVF_FLAT`, `HNSW` (clustered setups) or `DISKANN`. |
| `MILVUS_METRIC_TYPE` | str | `COSINE` |  | Specifies the metric type for vector similarity search in Milvus. Options: `COSINE`, `IP`, `L2`. |
| `MILVUS_HNSW_M` | int | `16` |  | Specifies the `M` parameter for the HNSW index type in Milvus. This influences the number of bi-directional links created for each new element during construction. Only applicable if `MILVUS_INDEX_TYPE` is `HNSW`. |
| `MILVUS_HNSW_EFCONSTRUCTION` | int | `100` |  | Specifies the `efConstruction` parameter for the HNSW index type in Milvus. This influences the size of the dynamic list for the nearest neighbors during index construction. Only applicable if `MILVUS_INDEX_TYPE` is `HNSW`. |
| `MILVUS_IVF_FLAT_NLIST` | int | `128` |  | Specifies the `nlist` parameter for the IVF_FLAT index type in Milvus. This is the number of cluster units. Only applicable if `MILVUS_INDEX_TYPE` is `IVF_FLAT`. |
| `MILVUS_DISKANN_MAX_DEGREE` | int | `56` |  | Sets the max degree for Milvus if Milvus is in DISKANN indexing mode. Generally recommended to leave as is. |
| `MILVUS_DISKANN_SEARCH_LIST_SIZE` | int | `100` |  | Sets the Milvus DISKANN search list size. Generally recommended to leave as is. |
| `ENABLE_MILVUS_MULTITENANCY_MODE` | bool | `false` |  | Stores all vectors in 5 shared Milvus collections (memories, knowledge, files, web_search, hash_based), separated by `resource_id`; much less RAM. |
| `MILVUS_COLLECTION_PREFIX` | str | `open_webui` |  | Collection name prefix in Milvus multitenancy mode (`{prefix}_knowledge` …); standard mode always uses `open_webui_`. A new prefix hides existing collections. |

### MariaDB Vector

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `MARIADB_VECTOR_DB_URL` | str | empty |  | Sets the database URL for MariaDB Vector storage. Must use the `mariadb+mariadbconnector://` scheme (official MariaDB driver). |
| `MARIADB_VECTOR_INITIALIZE_MAX_VECTOR_LENGTH` | int | `1536` |  | Dimensions of the `VECTOR(n)` column; must match the embedding model. A different value than the existing column stops startup. |
| `MARIADB_VECTOR_DISTANCE_STRATEGY` | str | `cosine` |  | Controls which distance function is used for the `VECTOR INDEX` and similarity search queries. Options: `cosine`, `euclidean`. |
| `MARIADB_VECTOR_INDEX_M` | int | `8` |  | HNSW index parameter that controls the maximum number of bi-directional connections per layer during index construction (`M=<int>` in the MariaDB `VECTOR INDEX` definition). Higher values improve recall but increase index size and build time. |
| `MARIADB_VECTOR_POOL_SIZE` | int | empty |  | Sets the number of connections to maintain in the MariaDB Vector database connection pool. If not set, uses SQLAlchemy defaults. Setting this to `0` disables connection pooling entirely (uses `NullPool`). |
| `MARIADB_VECTOR_POOL_MAX_OVERFLOW` | int | `0` |  | Specifies the maximum number of connections that can be created beyond `MARIADB_VECTOR_POOL_SIZE` when the pool is exhausted. |
| `MARIADB_VECTOR_POOL_TIMEOUT` | int | `30` |  | Sets the timeout in seconds for acquiring a connection from the MariaDB Vector pool. |
| `MARIADB_VECTOR_POOL_RECYCLE` | int | `3600` |  | Specifies the time in seconds after which connections are recycled in the MariaDB Vector pool to prevent stale connections. |

### OpenSearch

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `OPENSEARCH_CERT_VERIFY` | bool | `False` |  | Enables or disables OpenSearch certificate verification. |
| `OPENSEARCH_PASSWORD` | str | empty |  | Sets the password for OpenSearch. |
| `OPENSEARCH_SSL` | bool | `True` |  | Connects to OpenSearch over HTTPS even with an `http://` URI; `False` for plain HTTP servers. |
| `OPENSEARCH_URI` | str | `https://localhost:9200` |  | Sets the URI for OpenSearch. An `http://` URI alone does not turn off HTTPS. Also set `OPENSEARCH_SSL=False`. |
| `OPENSEARCH_USERNAME` | str | empty |  | Sets the username for OpenSearch. |

### PGVector

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `PGVECTOR_DB_URL` | str | `DATABASE_URL` |  | Sets the PostgreSQL URL of the pgvector vector store. When unset, the vectors go into the main database from `DATABASE_URL`, which then must be PostgreSQL with the `vector` extension. |
| `PGVECTOR_INITIALIZE_MAX_VECTOR_LENGTH` | int | `1536` |  | Specifies the maximum vector length for PGVector initialization. |
| `PGVECTOR_CREATE_EXTENSION` | bool - Default true | `True` |  | Creates the `vector` extension in the database; `false` if it exists already, so a non-superuser can connect. |
| `PGVECTOR_INDEX_METHOD` | str | `ivfflat` (`vector`), `hnsw` (`halfvec`) |  | pgvector index method: `ivfflat` or `hnsw`. If the existing index uses the other, initialization fails; replace the index first. |
| `PGVECTOR_HNSW_M` | int | `16` |  | HNSW index parameter that controls the maximum number of bi-directional connections per layer during index construction. Higher values improve recall but increase index size and build time. Only applicable when `PGVECTOR_INDEX_METHOD` is set to `hnsw`. |
| `PGVECTOR_HNSW_EF_CONSTRUCTION` | int | `64` |  | HNSW index parameter that controls the size of the dynamic candidate list during index construction. Higher values improve index quality but increase build time. Only applicable when `PGVECTOR_INDEX_METHOD` is set to `hnsw`. |
| `PGVECTOR_IVFFLAT_LISTS` | int | `100` |  | IVFFlat list count; start with `rows / 1000` up to 1M rows, `sqrt(rows)` above. Only with `ivfflat`. |
| `PGVECTOR_ITERATIVE_SCAN` | str | `relaxed_order` |  | Keeps walking the index until enough rows match the collection filter; without it small collections in a big table lose most hits. `relaxed_order`, `strict_order` (exact order, slower) or `off`. |
| `PGVECTOR_USE_HALFVEC` | bool | `False` |  | Enables the use of `halfvec` data type instead of `vector` for storing embeddings. Required when `PGVECTOR_INITIALIZE_MAX_VECTOR_LENGTH` exceeds 2000 dimensions, as the `vector` type has a 2000-dimension limit. |
| `PGVECTOR_PGCRYPTO` | bool | `False` |  | Enables pgcrypto extension for encrypting sensitive data within PGVector. When enabled, `PGVECTOR_PGCRYPTO_KEY` must be set. |
| `PGVECTOR_PGCRYPTO_KEY` | str | empty |  | Specifies the encryption key for pgcrypto when `PGVECTOR_PGCRYPTO` is enabled. Must be a secure, randomly generated key. |
| `PGVECTOR_POOL_SIZE` | int | empty |  | Sets the number of connections to maintain in the PGVector database connection pool. If not set, uses SQLAlchemy defaults. |
| `PGVECTOR_POOL_MAX_OVERFLOW` | int | `0` |  | Specifies the maximum number of connections that can be created beyond `PGVECTOR_POOL_SIZE` when the pool is exhausted. |
| `PGVECTOR_POOL_TIMEOUT` | int | `30` |  | Sets the timeout in seconds for acquiring a connection from the PGVector pool. |
| `PGVECTOR_POOL_RECYCLE` | int | `3600` |  | Specifies the time in seconds after which connections are recycled in the PGVector pool to prevent stale connections. |

### openGauss

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `OPENGAUSS_DB_URL` | str | `DATABASE_URL` |  | openGauss URL for embeddings, `opengauss://user:password@host:port/dbname`. Default: `DATABASE_URL`. |
| `OPENGAUSS_INITIALIZE_MAX_VECTOR_LENGTH` | int | `1536` |  | Dimensions of the vector column created on first use; match the embedding model. Existing tables are not resized. |
| `OPENGAUSS_POOL_SIZE` | int | empty |  | Sets the number of connections to maintain in the openGauss connection pool. Pooling is only used when this is a positive number; the other `OPENGAUSS_POOL_*` variables are ignored otherwise. |
| `OPENGAUSS_POOL_MAX_OVERFLOW` | int | `0` |  | Specifies the maximum number of connections that can be created beyond `OPENGAUSS_POOL_SIZE` when the pool is exhausted. |
| `OPENGAUSS_POOL_TIMEOUT` | int | `30` |  | Sets the timeout in seconds for acquiring a connection from the openGauss pool. |
| `OPENGAUSS_POOL_RECYCLE` | int | `3600` |  | Specifies the time in seconds after which connections are recycled in the openGauss pool to prevent stale connections. |

### Qdrant

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `QDRANT_API_KEY` | str | empty |  | Sets the API key for Qdrant. |
| `QDRANT_URI` | str | empty |  | Sets the URI for Qdrant. |
| `QDRANT_ON_DISK` | bool | `False` |  | Stores Qdrant vectors on disk (memmap). |
| `QDRANT_PREFER_GRPC` | bool | `False` |  | Use the gRPC interface whenever possible. The gRPC connection uses TLS when `QDRANT_URI` starts with `https://` and plain text when it starts with `http://`. |
| `QDRANT_GRPC_PORT` | int | `6334` |  | Sets the gRPC port number for Qdrant. |
| `QDRANT_TIMEOUT` | int | `5` |  | Sets the timeout in seconds for all requests made to the Qdrant server, so a slow or unresponsive Qdrant cannot hold a request open indefinitely. |
| `QDRANT_HNSW_M` | int | `16` |  | HNSW `m` in standard mode; `payload_m` in multitenancy mode. |
| `ENABLE_QDRANT_MULTITENANCY_MODE` | bool | `True` |  | Stores vectors in shared Qdrant collections instead of one per file, knowledge base, memory and web search; keep it on. |
| `QDRANT_COLLECTION_PREFIX` | str | `open-webui` |  | Prefix of Qdrant collection names; a new prefix uses a new set of collections. |

### Pinecone

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `PINECONE_API_KEY` | str | empty |  | Sets the API key used to authenticate with the Pinecone service. |
| `PINECONE_ENVIRONMENT` | str | empty |  | Specifies the Pinecone environment to connect to (e.g., `us-west1-gcp`, `gcp-starter`, etc.). |
| `PINECONE_INDEX_NAME` | str | `open-webui-index` |  | Defines the name of the Pinecone index that will be used to store and query vector embeddings. |
| `PINECONE_DIMENSION` | int | `1536` |  | The dimensionality of the vector embeddings. Must match the dimension expected by the index (commonly 768, 1024, 1536, or 3072 based on model used). |
| `PINECONE_METRIC` | str | `cosine` |  | Specifies the similarity metric to use for vector comparisons within the Pinecone index. Options: `cosine`, `dotproduct`, `euclidean`. |
| `PINECONE_CLOUD` | str | `aws` |  | Specifies the cloud provider where the Pinecone index is hosted. Options: `aws`, `gcp`, `azure`. |

### Weaviate

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `WEAVIATE_HTTP_HOST` | str | empty |  | Specifies the hostname of the Weaviate server for HTTP connections. For self-hosted deployments, this is typically your Weaviate HTTP endpoint hostname. |
| `WEAVIATE_GRPC_HOST` | str | empty |  | Specifies the hostname of the Weaviate server for gRPC connections. This can be different from `WEAVIATE_HTTP_HOST` when HTTP and gRPC are served on separate ingresses, which is common in container orchestration environments. |
| `WEAVIATE_HTTP_PORT` | int | `8080` |  | Specifies the HTTP port for connecting to the Weaviate server. |
| `WEAVIATE_GRPC_PORT` | int | `50051` |  | Specifies the gRPC port for connecting to the Weaviate server. |
| `WEAVIATE_HTTP_SECURE` | bool | `False` |  | Enables HTTPS for HTTP connections to the Weaviate server. Set to `true` when connecting to a Weaviate instance with TLS enabled on the HTTP endpoint. |
| `WEAVIATE_GRPC_SECURE` | bool | `False` |  | Enables TLS for gRPC connections to the Weaviate server. Set to `true` when connecting to a Weaviate instance with TLS enabled on the gRPC endpoint. |
| `WEAVIATE_API_KEY` | str | empty |  | Sets the API key for authenticating with Weaviate server. |
| `WEAVIATE_SKIP_INIT_CHECKS` | bool | `False` |  | Skips Weaviate initialization checks when connecting. This can be useful in certain network configurations where the checks may fail but the connection itself works. |

### Oracle 23ai Vector Search (oracle23ai)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ORACLE_DB_USE_WALLET` | bool | `false` |  | `false`: direct connection with `ORACLE_DB_DSN` (e.g. 23ai Free, DBCS). `true`: wallet connection (Autonomous Database), needs `ORACLE_WALLET_DIR` and `ORACLE_WALLET_PASSWORD`. |
| `ORACLE_DB_USER` | str | `DEMOUSER` |  | Specifies the username used to connect to the Oracle Database. |
| `ORACLE_DB_PASSWORD` | str | `Welcome123456` |  | Specifies the password for the `ORACLE_DB_USER`. |
| `ORACLE_DB_DSN` | str | `localhost:1521/FREEPDB1` |  | Oracle DSN: `hostname:port/service_name` without wallet, a TNS alias (e.g. `medium`) or a full connection string with wallet. |
| `ORACLE_WALLET_DIR` | str | empty |  | Required when `ORACLE_DB_USE_WALLET` is `true`. Specifies the absolute path to the directory containing the Oracle Cloud Wallet files (e.g., `cwallet.sso`, `sqlnet.ora`, `tnsnames.ora`). |
| `ORACLE_WALLET_PASSWORD` | str | empty |  | Required when `ORACLE_DB_USE_WALLET` is `true`. Specifies the password for the Oracle Cloud Wallet. |
| `ORACLE_VECTOR_LENGTH` | int | `768` |  | Sets the expected dimension or length of the vector embeddings stored in the Oracle Database. This must match the embedding model used. |
| `ORACLE_DB_POOL_MIN` | int | `2` |  | The minimum number of connections to maintain in the Oracle Database connection pool. |
| `ORACLE_DB_POOL_MAX` | int | `10` |  | The maximum number of connections allowed in the Oracle Database connection pool. |
| `ORACLE_DB_POOL_INCREMENT` | int | `1` |  | The number of connections to create when the pool needs to grow. |

### S3 Vector Bucket

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `S3_VECTOR_BUCKET_NAME` | str | empty |  | Specifies the name of the S3 Vector Bucket to store vectors in. |
| `S3_VECTOR_REGION` | str | empty |  | Specifies the AWS region where the S3 Vector Bucket is hosted. |

### Valkey

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `VALKEY_URL` | str | empty |  | Connection URL of the Valkey server, e.g. `valkey://localhost:6379` (an optional `/<db>` suffix selects the database number). Required when `VECTOR_DB=valkey`. |
| `VALKEY_COLLECTION_PREFIX` | str | `open_webui` |  | Prefix applied to every index and key Open WebUI creates in Valkey, so multiple instances can share one server without colliding. |
| `VALKEY_INDEX_TYPE` | str | `HNSW` |  | Vector index algorithm: `HNSW` (approximate, scales better) or `FLAT` (exact brute-force). Case-insensitive. |
| `VALKEY_DISTANCE_METRIC` | str | `COSINE` |  | Similarity metric: `COSINE`, `L2` or `IP` (inner product). Case-insensitive; an invalid value fails fast at startup. |
| `VALKEY_HNSW_M` | int | `16` |  | HNSW graph connectivity (edges per node). Higher improves recall at the cost of memory and build time. Used only when `VALKEY_INDEX_TYPE=HNSW`. |
| `VALKEY_HNSW_EF_CONSTRUCTION` | int | `200` |  | Candidate-list size during index construction. Higher builds a better graph (higher recall) but slows indexing. Used only when `VALKEY_INDEX_TYPE=HNSW`. |
| `VALKEY_HNSW_EF_RUNTIME` | int | `10` |  | Candidate-list size at query time. Higher improves recall at the cost of query latency. Used only when `VALKEY_INDEX_TYPE=HNSW`. |

## RAG Content Extraction Engine

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `CONTENT_EXTRACTION_ENGINE` | str | empty | ✓ | Engine that extracts text from uploads: empty (built-in loaders), `external`, `tika`, `docling`, `document_intelligence`, `mistral_ocr`, `datalab_marker`, `mineru` or `paddleocr_vl`. |
| `CONTENT_EXTRACTION_SUPPORTED_MEDIA_MIME_TYPES` | str (comma-separated MIME types, wildcards allowed) | empty |  | Image and video MIME types handed to the extraction engine, e.g. `image/*`. Unset: only for `external`; empty list: none. |
| `MISTRAL_OCR_API_KEY` | str | empty | ✓ | Specifies the Mistral OCR API key to use. |
| `MISTRAL_OCR_API_BASE_URL` | str | `https://api.mistral.ai/v1` | ✓ | Configures custom Mistral OCR API endpoints for flexible deployment options, allowing users to point to self-hosted or alternative Mistral OCR instances. |
| `MISTRAL_OCR_USE_BASE64` | bool | `False` | ✓ | Sends PDFs to Mistral OCR inline as base64 instead of uploading them to Mistral's file store first. |
| `MISTRAL_OCR_PARAMS` | str (JSON object) | empty |  | JSON object merged into every Mistral OCR request, e.g. `{"model": "mistral-ocr-2512"}` to pick the OCR model. |
| `EXTERNAL_DOCUMENT_LOADER_URL` | str | empty | ✓ | Sets the URL for the external document loader service. |
| `EXTERNAL_DOCUMENT_LOADER_API_KEY` | str | empty | ✓ | Sets the API key for authenticating with the external document loader service. |
| `EXTERNAL_DOCUMENT_LOADER_HEADERS` | str (JSON object) | `{}` |  | Headers for the external document loader as JSON, e.g. `{"X-Tenant": "acme"}`; values may use `{{FILE_ID}}`, `{{FILE_NAME}}`, `{{USER_ID}}`, `{{USER_EMAIL}}` and similar. Invalid JSON: `{}`. |
| `TIKA_SERVER_URL` | str | `http://tika:9998` | ✓ | Sets the URL for the Apache Tika server. |
| `TIKA_SERVER_VERSION` | str | `3` | ✓ | Apache Tika API version of the server: `3` or `4` (returns Markdown). Must match, or extraction fails. |
| `DOCLING_SERVER_URL` | str | `http://docling:5001` | ✓ | Specifies the URL for the Docling server. Requires Docling version 2.0.0 or later for full compatibility with the new parameter-based configuration system. |
| `DOCLING_API_KEY` | str | empty | ✓ | Sets the API key for authenticating with the Docling server. Required when the Docling server has authentication enabled. |
| `DOCLING_PARAMS` | str (JSON) | `{}` |  | Specifies all Docling processing parameters in JSON format. This is the primary configuration method for Docling processing options. All previously individual Docling settings are now configured through this single JSON object. |
| `DATALAB_MARKER_API_KEY` | str | empty | ✓ | API key for the Datalab Marker service. Required when `CONTENT_EXTRACTION_ENGINE` is `datalab_marker`. Marker runs only while a key is set. Without one, files are read by the default loader even with `datalab_marker` selected. |
| `DATALAB_MARKER_API_BASE_URL` | str | empty | ✓ | Base URL of the Marker API. Point it at a self-hosted Marker server, or leave it empty for Datalab's hosted endpoint. |
| `DATALAB_MARKER_ADDITIONAL_CONFIG` | str | empty | ✓ | Extra Marker settings passed through unchanged as the `additional_config` JSON string. Datalab's reference lists `keep_pageheader_in_output`, `keep_pagefooter_in_output` and `keep_spreadsheet_formatting` as supported keys. |
| `DATALAB_MARKER_USE_LLM` | bool | `False` | ✓ | Asks Marker for an extra LLM pass: better tables, forms and math, slower and costlier. |
| `DATALAB_MARKER_SKIP_CACHE` | bool | `False` | ✓ | Sends `skip_cache`, which makes Datalab re-run the conversion instead of returning a cached result for a file it has seen before. |
| `DATALAB_MARKER_FORCE_OCR` | bool | `False` | ✓ | Sends `force_ocr`, which OCRs every page, including pages that already carry an extractable text layer. |
| `DATALAB_MARKER_PAGINATE` | bool | `False` | ✓ | Sends `paginate`, which separates pages in the output with a horizontal rule carrying the page number. |
| `DATALAB_MARKER_STRIP_EXISTING_OCR` | bool | `False` | ✓ | Sends `strip_existing_ocr`, which discards a document's existing OCR text layer and OCRs it again. |
| `DATALAB_MARKER_DISABLE_IMAGE_EXTRACTION` | bool | `False` | ✓ | Asks Marker to skip image extraction; returned images are never stored anyway. |
| `DATALAB_MARKER_FORMAT_LINES` | bool | `False` | ✓ | Sends `format_lines`, which reformats lines with an OCR pass to improve inline math and text formatting. |
| `DATALAB_MARKER_OUTPUT_FORMAT` | str | `markdown` | ✓ | Marker output format: `markdown` (recommended), `html` or `json`; anything else fails the upload. |
| `MINERU_API_MODE` | str | `local` | ✓ | `local`: self-hosted MinerU 3.x, 4.0 or 4.1 at `MINERU_API_URL`. `cloud`: managed service, needs `MINERU_API_KEY`. |
| `MINERU_API_URL` | str | `http://localhost:8000` | ✓ | Base URL of the MinerU API: your self-hosted server in `local` mode, or MinerU's cloud API base in `cloud` mode. |
| `MINERU_API_KEY` | str | empty | ✓ | MinerU API key; required for `cloud`, sent as bearer token to a local 4.x server started with `--api-key`. |
| `MINERU_API_TIMEOUT` | str | `300` | ✓ | Timeout in seconds for MinerU: the parse (local 3.x), the whole job (local 4.x) or the upload only (cloud, whose processing is capped at 10 minutes). |
| `MINERU_FILE_EXTENSIONS` | str (comma-separated) | `pdf` | ✓ | Comma-separated lower-case extensions sent to MinerU, e.g. `pdf,png,jpg`; others use the default loader. |
| `RAG_METADATA_MAX_VALUE_CHARS` | int | follows `RAG_FILE_MAX_SIZE` |  | Drops list or object metadata fields longer than this many characters from stored chunks. |
| `MINERU_MAX_MARKDOWN_BYTES` | int | empty |  | Largest Markdown file in bytes read from a MinerU result ZIP (cloud, local 4.1); larger fails the document. Unset: no limit. |
| `MINERU_PARAMS` | dict (JSON object) | `{}` (engine defaults) |  | MinerU options as JSON: `enable_ocr` (`false`), `enable_formula` (`true`), `enable_table` (`true`), `language` (`en`), `model_version` (`pipeline`). |
| `PADDLEOCR_VL_BASE_URL` | str | `http://localhost:8080` | ✓ | Base URL of the PaddleOCR-vl server used when `CONTENT_EXTRACTION_ENGINE=paddleocr_vl`. Documents and images are POSTed to `{base_url}/layout-parsing` and the response's `layoutParsingResults[].markdown.text` is ingested page-by-page. |
| `PADDLEOCR_VL_TOKEN` | str | empty | ✓ | Token for the PaddleOCR-vl server (`Authorization: token …`). Empty: the engine is skipped and the default loaders run. |

## Retrieval Augmented Generation (RAG)

### Core Configuration

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_EMBEDDING_ENGINE` | str | empty | ✓ | Selects an embedding engine to use for RAG. Options: `ollama`, `openai`, `azure_openai`. |
| `RAG_EMBEDDING_MODEL` | str | `sentence-transformers/all-MiniLM-L6-v2` | ✓ | Embedding model; with the default engine a SentenceTransformers model from Hugging Face. After a change, reindex the knowledge vectors. |
| `SENTENCE_TRANSFORMERS_BACKEND` | str | `torch` (when unset) |  | Selects the runtime backend used to run local Sentence-Transformer embedding models. Defaults to `torch`; set it to another backend (for example `onnx` or `openvino`) when the corresponding optional runtime is installed. |
| `SENTENCE_TRANSFORMERS_MODEL_KWARGS` | str (JSON) | empty |  | JSON string of extra keyword arguments passed to the local Sentence-Transformer embedding model constructor (for example execution-provider options for the `onnx` backend). Leave empty for none; an invalid JSON value is ignored. |
| `RAG_TOP_K` | int | `10` | ✓ | Chunks retrieved per query and knowledge base or file; with hybrid search the reranker's candidates. |
| `RAG_TOP_K_RERANKER` | int | `10` | ✓ | Chunks kept after reranking per query and knowledge base or file (hybrid search only); keep it below `RAG_TOP_K`. |
| `RAG_RELEVANCE_THRESHOLD` | float | `0.0` | ✓ | Minimum score a chunk needs; `0`: none, negative for rerankers with raw scores. Above `0` it also filters memories by similarity. |
| `ENABLE_RAG_HYBRID_SEARCH` | bool | `False` | ✓ | Enables hybrid search (`BM25` + vector retrieval), with optional reranking if a reranking model is configured. Applies to both the standard RAG retrieval pipeline and the native knowledge tools used in agentic mode. |
| `ENABLE_KB_EXEC` | bool | `False` |  | Adds the `kb_exec` tool: shell-style commands over knowledge bases (`ls`, `tree`, `cat`, `head`, `tail`, `sed`, `grep`, `find`, `wc`, `stat`, pipes). |
| `KB_EXEC_MAX_OUTPUT_CHARS` | int | `30000` |  | Most characters one `kb_exec` call returns; the rest is cut and the model told to narrow the command. Below `1`: default. |
| `KB_EXEC_MAX_GREP_FILES` | int | `200` |  | Most files one `kb_exec` `grep` may scan; beyond it the command is refused. |
| `KNOWLEDGE_GREP_MAX_MATCHES` | int | `50` |  | Matching lines a built-in grep returns before summarizing the rest as a count (`grep_knowledge_files`, `kb_exec` `grep`, `grep_chat_files`). |
| `VIEW_FILE_MAX_CHARS` | int | `100000` |  | Upper limit in characters of one `view_file` or `view_knowledge_file` call; the reply says where to continue. |
| `VIEW_FILE_DEFAULT_MAX_CHARS` | int | `10000` |  | Characters `view_file` and `view_knowledge_file` return when the model gives no size; at most `VIEW_FILE_MAX_CHARS`. |
| `RAG_HYBRID_BM25_WEIGHT` | float | `0.5` | ✓ | Weight of keyword search (BM25) in hybrid search: `1` keywords only, `0` vectors only; results are reranked afterwards. |
| `ENABLE_RAG_HYBRID_SEARCH_ENRICHED_TEXTS` | bool | `False` | ✓ | Adds filenames, titles, sections and snippets to the BM25 index. Disables the native hybrid search of Milvus 2.5+ and pgvector. |
| `RAG_TEMPLATE` | str | built-in | ✓ | Template that wraps the retrieved context (`{{CONTEXT}}`); the query is appended automatically, so add no `{{QUERY}}`. |

### Document Processing

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_KNOWLEDGE_FILE_RETENTION` | bool | `False` |  | `True`: removing a file from a knowledge base keeps the upload. `False`: owners and admins delete it too. The API's `delete_file` parameter overrides it. |
| `CHUNK_SIZE` | int | `1024` | ✓ | Sets the document chunk size for embeddings. Reindex existing documents after changing it. |
| `CHUNK_OVERLAP` | int | `100` | ✓ | Specifies how much overlap there should be between chunks. |
| `CHUNK_MIN_SIZE_TARGET` | int | `0` | ✓ | Merges chunks smaller than this with neighbours; needs `ENABLE_MARKDOWN_HEADER_TEXT_SPLITTER`. `0`: off. |
| `RAG_TEXT_SPLITTER` | str | `character` | ✓ | `character` (RecursiveCharacterTextSplitter), `token` (Tiktoken, `TIKTOKEN_ENCODING_NAME`) or `token_transformers` (Hugging Face tokenizer of `RAG_TOKENIZER_MODEL`, not on the slim image). |
| `RAG_TOKENIZER_MODEL` | str | empty | ✓ | Hugging Face tokenizer for `token_transformers`, e.g. `bert-base-uncased`. Empty: the local embedding model's; required with Ollama, OpenAI or Azure embeddings. |
| `ENABLE_MARKDOWN_HEADER_TEXT_SPLITTER` | bool | `True` | ✓ | Splits documents at Markdown headings first, then with `RAG_TEXT_SPLITTER`. |
| `TIKTOKEN_CACHE_DIR` | str | `{CACHE_DIR}/tiktoken` |  | Sets the directory for TikToken cache. |
| `TIKTOKEN_ENCODING_NAME` | str | `cl100k_base` | ✓ | Sets the encoding name for TikToken. |
| `PDF_EXTRACT_IMAGES` | bool | `False` | ✓ | Runs OCR (RapidOCR, `RAPIDOCR_PARAMS`) on images in PDFs with the default loader and adds the recognized text. |
| `RAPIDOCR_PARAMS` | dict (JSON object) | `{"EngineConfig.onnxruntime.intra_op_num_threads": 1}` |  | RapidOCR settings as JSON; replaces the default (one thread per upload) as a whole. |
| `PDF_LOADER_MODE` | str | `page` | ✓ | Default PDF loader: `page` (one document per page, citations show the page) or `single` (one text, chunks may cross pages). Applies when a file is extracted. |
| `ENABLE_RAG_CSV_SUMMARY` | bool | `False` |  | Prefixes each parsed `.csv` with its row count and column names, so size questions are not answered from a few retrieved rows. Not with `external`, `tika` or `docling`; reindex for existing files. |
| `RAG_FILE_MAX_SIZE` | int | empty | ✓ | Largest file in MB for uploads and for documents fetched from URLs; Office and EPUB files are also checked after unpacking. Also the default limit for extracted metadata. |
| `RAG_FILE_MAX_COUNT` | int | empty | ✓ | Most chat attachments: pending plus new files when adding, pending plus attached when sending. Knowledge uploads use `KNOWLEDGE_MAX_UPLOAD_COUNT`. |
| `KNOWLEDGE_MAX_UPLOAD_COUNT` | int | empty | ✓ | Most files per upload batch into a knowledge base (files, folders, sync, batch API). Positive integer, else startup fails. |
| `KNOWLEDGE_MAX_FILE_COUNT` | int | empty | ✓ | Most files per knowledge base; a knowledge base can set a lower limit. Positive integer, else startup fails. |
| `KNOWLEDGE_MAX_FILE_SIZE` | int | empty | ✓ | Largest file in MB in a knowledge base, besides `RAG_FILE_MAX_SIZE`; a knowledge base can set a lower limit. Positive integer, else startup fails. |
| `RAG_FILE_CONTENT_SEARCH_MAX_CHARS` | int | `67108864` (64 MiB) |  | Caps how many characters of a file's extracted content are scanned during content search. Guards against a single very large document making search slow or memory-heavy. |
| `FILE_IMAGE_COMPRESSION_WIDTH` | int | empty | ✓ | Sets the maximum width, in pixels, used for client-side compression of image files uploaded. When unset, no backend-configured width limit is applied. |
| `FILE_IMAGE_COMPRESSION_HEIGHT` | int | empty | ✓ | Sets the maximum height, in pixels, used for client-side compression of image files uploaded. When unset, no backend-configured height limit is applied. |
| `RAG_ALLOWED_FILE_EXTENSIONS` | str (comma-separated) | empty | ✓ | Specifies which file extensions are permitted for upload. Use lower-case extensions without a leading dot, for example `pdf,docx,txt`. |

### Embedding Engine Configuration

**General Embedding Settings**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_EMBEDDING_BATCH_SIZE` | int | `1` | ✓ | Chunks per embedding request (Ollama, OpenAI, Azure) or per local batch (SentenceTransformers). Keep `1` for APIs without batching; raise it locally if memory allows. Alias: `RAG_EMBEDDING_OPENAI_BATCH_SIZE`. |
| `RAG_EMBEDDING_BUFFER_SIZE` | int | `1000` |  | Number of chunks embedded and saved to the vector database per step while a document is processed. Rounded up to a whole multiple of `RAG_EMBEDDING_BATCH_SIZE`. Must be a positive integer. |
| `ENABLE_ASYNC_EMBEDDING` | bool | `true` | ✓ | Sends all embedding batches of a document at once instead of one after another; Ollama, OpenAI and Azure only. Chunk order is kept. |
| `RAG_EMBEDDING_CONCURRENT_REQUESTS` | int | `0` | ✓ | Most parallel embedding requests per document with async embedding; `0`: no limit. |
| `RAG_EMBEDDING_TIMEOUT` | int (seconds) | empty |  | Timeout in seconds for embedding during upload, mainly for the local SentenceTransformers engine. Unset: none. |
| `RAG_EMBEDDING_CONTENT_PREFIX` | str | empty | ✓ | Prefix added to documents before embedding, e.g. `search_document: ` for nomic-embed-text. Reindex after a change. |
| `RAG_EMBEDDING_QUERY_PREFIX` | str | empty | ✓ | Prefix added to queries before embedding, e.g. `search_query: ` for nomic-embed-text. |
| `RAG_EMBEDDING_PREFIX_FIELD_NAME` | str | empty |  | JSON field that carries the prefix in the embedding request, for APIs that take it as a parameter instead of inline text. |

**OpenAI Embeddings**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_OPENAI_API_BASE_URL` | str | `${OPENAI_API_BASE_URL}` | ✓ | Sets the OpenAI base API URL to use for RAG embeddings. |
| `RAG_OPENAI_API_KEY` | str | `${OPENAI_API_KEY}` | ✓ | Sets the OpenAI API key to use for RAG embeddings. |

**Azure OpenAI Embeddings**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_AZURE_OPENAI_BASE_URL` | str | empty | ✓ | Sets the base URL for Azure OpenAI Services when using Azure OpenAI for RAG embeddings. Should be in the format `https://{your-resource-name}.openai.azure.com`. |
| `RAG_AZURE_OPENAI_API_KEY` | str | empty | ✓ | Sets the API key for Azure OpenAI Services when using Azure OpenAI for RAG embeddings. |
| `RAG_AZURE_OPENAI_API_VERSION` | str | empty | ✓ | Sets the API version for Azure OpenAI Services when using Azure OpenAI for RAG embeddings. Common values include `2023-05-15`, `2023-12-01-preview`, or `2024-02-01`. |

**Ollama Embeddings**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_OLLAMA_BASE_URL` | str | `OLLAMA_BASE_URL` | ✓ | Sets the base URL for Ollama API used in RAG models. |
| `RAG_OLLAMA_API_KEY` | str | empty | ✓ | Sets the API key for Ollama API used in RAG models. |

### Reranking

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `RAG_RERANKING_ENGINE` | str | empty | ✓ | Specifies the reranking engine to use. Set to `external` to use an external reranker API (requires `RAG_EXTERNAL_RERANKER_URL`). Leave empty to use a local Sentence-Transformer CrossEncoder model. Options: `external`, or empty for local Sentence-Transformer CrossEncoder. |
| `RAG_RERANKING_MODEL` | str | empty | ✓ | Reranking model: locally a SentenceTransformers CrossEncoder (Hugging Face ID or path; `jinaai/jina-colbert-v2` as ColBERT), with `external` sent as `model`. A load error turns hybrid search off. |
| `RAG_RERANKING_BATCH_SIZE` | int | `32` | ✓ | Query-document pairs per batch for local reranking; no effect with `external`. |
| `SENTENCE_TRANSFORMERS_CROSS_ENCODER_BACKEND` | str | `torch` (when unset) |  | Selects the runtime backend used to run the local Sentence-Transformer CrossEncoder reranking model. Defaults to `torch`; set it to another backend (for example `onnx` or `openvino`) when the corresponding optional runtime is installed. |
| `SENTENCE_TRANSFORMERS_CROSS_ENCODER_MODEL_KWARGS` | str (JSON) | empty |  | JSON string of extra keyword arguments passed to the local Sentence-Transformer CrossEncoder reranking model constructor (for example execution-provider options for the `onnx` backend). Leave empty for none; an invalid JSON value is ignored. |
| `SENTENCE_TRANSFORMERS_CROSS_ENCODER_SIGMOID_ACTIVATION_FUNCTION` | bool | `True` |  | Applies a sigmoid to local CrossEncoder scores so they fall in 0–1 and `RAG_RELEVANCE_THRESHOLD` works. |
| `RAG_EXTERNAL_RERANKER_TIMEOUT` | str | empty | ✓ | Sets the timeout in seconds for external reranker API requests during RAG document retrieval. Leave empty to use default timeout behavior. |
| `RAG_EXTERNAL_RERANKER_URL` | str | empty | ✓ | Full URL of the external reranker: `POST {model, query, documents, top_n}` with bearer `RAG_EXTERNAL_RERANKER_API_KEY`, answer `results` with `index` and `relevance_score`. On errors results stay unranked. |
| `RAG_EXTERNAL_RERANKER_API_KEY` | str | empty | ✓ | Sets the API key for the external reranking API. |

### Query Generation

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_RETRIEVAL_QUERY_GENERATION` | bool | `True` | ✓ | Lets the task model write the retrieval queries for files and knowledge; off uses the last user message as written. |
| `ENABLE_QUERIES_CACHE` | bool | `False` |  | Reuses the search queries generated for web search for file and knowledge retrieval in the same request; saves an LLM call. |
| `QUERY_GENERATION_PROMPT_TEMPLATE` | str | empty | ✓ | Sets the prompt template for query generation. |

### Document Intelligence (Azure)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `DOCUMENT_INTELLIGENCE_ENDPOINT` | str | empty | ✓ | Specifies the endpoint for document intelligence. |
| `DOCUMENT_INTELLIGENCE_KEY` | str | empty | ✓ | Specifies the key for document intelligence. |
| `DOCUMENT_INTELLIGENCE_MODEL` | str | `prebuilt-layout` | ✓ | Azure Document Intelligence model ID; only PDF, DOCX, PPT and PPTX go there, one document per file. |

### Advanced Settings

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `BYPASS_EMBEDDING_AND_RETRIEVAL` | bool | `False` | ✓ | Bypasses the embedding and retrieval process. |
| `RAG_FULL_CONTEXT` | bool | `False` | ✓ | Always includes the complete text of documents instead of retrieving chunks. |
| `RAG_FULL_TEXT_THRESHOLD` | int | `50000` | ✓ | Files and text attachments up to this size go into the prompt in full, larger ones through retrieval; characters, or tokens with `RAG_FULL_TEXT_THRESHOLD_TYPE`. `0`: always retrieval. Alias: `RAG_FULL_CONTEXT_CHAR_THRESHOLD`, `RAG_RETRIEVAL_CHAR_THRESHOLD`, `RAG_FULL_TEXT_CHAR_THRESHOLD`. |
| `RAG_FULL_TEXT_THRESHOLD_TYPE` | str | empty | ✓ | Unit of `RAG_FULL_TEXT_THRESHOLD`: empty (characters) or `token` (`TIKTOKEN_ENCODING_NAME`). |
| `RAG_SYSTEM_CONTEXT` | bool | `False` |  | Puts retrieved context into the system message instead of the user message, so prompt and KV caches survive across turns. |
| `RAG_SOURCE_METADATA_KEYS` | str (comma-separated) | empty |  | Comma-separated chunk metadata keys shown to the model on each `<source>` and in the file query tools, e.g. `page,page_label` for PDF page citations. |
| `ENABLE_LOCAL_WEB_FETCH` | bool | `False` |  | Allows outbound fetches to addresses that are not globally routable (private, loopback, link-local): the SSRF gate for web fetch, retrieval, webhooks, remote images, OAuth pictures and skill imports. Alias: `ENABLE_RAG_LOCAL_WEB_FETCH`. |

### Google Drive

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_GOOGLE_DRIVE_INTEGRATION` | bool | `False` | ✓ | Enables or disables Google Drive integration. If set to true, and `GOOGLE_DRIVE_CLIENT_ID` & `GOOGLE_DRIVE_API_KEY` are both configured, Google Drive will appear as an upload option in the chat UI. |
| `GOOGLE_DRIVE_CLIENT_ID` | str | empty | ✓ | OAuth client ID for Google Drive with Drive and Picker API, as shown by Google Cloud (`<project number>-<id>.apps.googleusercontent.com`); asks only for `drive.file`. |
| `GOOGLE_DRIVE_API_KEY` | str | empty | ✓ | Sets the API key for Google Drive integration. |

### OneDrive

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_ONEDRIVE_INTEGRATION` | bool | `False` | ✓ | Enables or disables the Microsoft OneDrive integration feature globally. |
| `ENABLE_ONEDRIVE_PERSONAL` | bool | `True` |  | Shows Personal OneDrive in the attachment menu; needs `ONEDRIVE_CLIENT_ID_PERSONAL` (or `ONEDRIVE_CLIENT_ID`). |
| `ENABLE_ONEDRIVE_BUSINESS` | bool | `True` |  | Shows Work/School OneDrive in the attachment menu; needs `ONEDRIVE_CLIENT_ID_BUSINESS` (or `ONEDRIVE_CLIENT_ID`). |
| `ONEDRIVE_CLIENT_ID` | str | empty |  | Generic environment variable for the OneDrive Client ID. You should rather use the specific `ONEDRIVE_CLIENT_ID_PERSONAL` or `ONEDRIVE_CLIENT_ID_BUSINESS` variables. This exists as a legacy option for backwards compatibility. |
| `ONEDRIVE_CLIENT_ID_PERSONAL` | str | empty |  | Specifies the Application (client) ID for the Personal OneDrive integration. This requires a separate Azure App Registration configured to support personal Microsoft accounts. Do not put the business OneDrive client ID here! |
| `ONEDRIVE_CLIENT_ID_BUSINESS` | str | empty |  | Specifies the Application (client) ID for the Work/School (Business) OneDrive integration. This requires a separate Azure App Registration configured to support personal Microsoft accounts. Do not put the personal OneDrive client ID here! |
| `ONEDRIVE_SHAREPOINT_URL` | str | empty | ✓ | Specifies the root SharePoint site URL for the work/school integration, e.g., `https://companyname.sharepoint.com`. |
| `ONEDRIVE_SHAREPOINT_TENANT_ID` | str | empty | ✓ | Specifies the Directory (tenant) ID for the work/school integration. This is obtained from your business-focused Azure App Registration. |

## Web Search

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_WEB_SEARCH` | bool | `False` | ✓ | Enable web search toggle. |
| `ENABLE_SEARCH_QUERY_GENERATION` | bool | `True` | ✓ | Legacy function calling only: an LLM writes the web search queries; off uses the last message. Native mode uses the model's `search_web` call. |
| `WEB_SEARCH_TRUST_ENV` | bool | `True` | ✓ | Routes the page fetcher (web search results, URL loader) through `http_proxy`/`https_proxy`, honouring `no_proxy` and `.netrc`. |
| `WEB_FETCH_FILTER_LIST` | str (comma-separated list) | empty |  | Comma-separated SSRF rules for web fetches, merged with a built-in blocklist (cloud metadata and reserved addresses): plain entries are an allowlist, `!` entries always blocked. |
| `WEB_SEARCH_DOMAIN_FILTER_LIST` | list of str (JSON array in the environment variable) | `[]` (no filtering) |  | Domains to filter search results of engines that support it (e.g. SearXNG): plain entries required, `!` entries excluded; bare domains, no paths. Not with Jina. |
| `WEB_SEARCH_RESULT_COUNT` | int | `3` | ✓ | Maximum number of web search results to crawl. In Native/Agentic tool calling, this is also the default `search_web` result count when the model omits `count`, and the maximum cap when the model provides `count`. |
| `WEB_SEARCH_CONCURRENT_REQUESTS` | int | `0` | ✓ | Limits the number of concurrent search requests to the search engine provider. Set to `0` for unlimited concurrency (default). Set to `1` for sequential execution to prevent rate limiting errors (e.g., Brave Free Tier). |
| `WEB_LOADER_CONCURRENT_REQUESTS` | int | `10` | ✓ | Specifies the number of concurrent requests used by the web loader to fetch content from web pages returned by search results. This directly impacts how many pages can be crawled simultaneously. |
| `WEB_SEARCH_ENGINE` | str | empty | ✓ |  Options: `searxng`, `google_pse`, `brave`, `brave_llm_context`, `kagi`, `mojeek`, `bocha`, `serpstack`, `serper`, `serply`, `searchapi`, `serpapi`, `duckduckgo`, `tavily`, `linkup`, `jina`, `bing`, `exa`, `perplexity`, `serphouse`, `microsoft_web_iq`, `perplexity_search`, `sougou`, `ollama_cloud`, `azure`, `yacy`, `yandex`, `youcom`, `openserp`, `firecrawl`, `external`. |
| `DDGS_BACKEND` | str | `auto` | ✓ | Specifies the backend to be used by the DDGS engine. Options: `auto` (Random), `bing`, `brave`, `duckduckgo`, `google`, `grokipedia`, `mojeek`, `wikipedia`, `yahoo`, `yandex`.. |
| `BYPASS_WEB_SEARCH_EMBEDDING_AND_RETRIEVAL` | bool | `False` | ✓ | Bypasses the web search embedding and retrieval process. |
| `BYPASS_WEB_SEARCH_WEB_LOADER` | bool | `False` | ✓ | Bypasses the web loader when performing web search. When enabled, only snippets from the search engine are used, and the full page content is not fetched. |
| `OPENSERP_BASE_URL` | str | `http://localhost:7000` | ✓ | Base URL of a self-hosted OpenSERP (`/mega/search`) for `WEB_SEARCH_ENGINE=openserp`; no API key. |
| `SEARXNG_QUERY_URL` | str | empty | ✓ | The SearXNG search API URL supporting JSON output. `<query>` is replaced with the search query. Example: `http://searxng.local/search?q=<query>`. |
| `SEARXNG_LANGUAGE` | str | `all` | ✓ | This variable is used in the request to searxng as the "search language" (arguement "language"). |
| `SEARXNG_CLIENT_CERT_FILE` | str | empty |  | Client certificate (PEM) for a SearXNG instance with mutual TLS; other requests are unaffected. |
| `SEARXNG_CLIENT_KEY_FILE` | str | empty |  | Path to the private key for `SEARXNG_CLIENT_CERT_FILE`. Omit it when the certificate file already contains the key. It has no effect unless the certificate variable is also set. |
| `GOOGLE_PSE_API_KEY` | str | empty | ✓ | Sets the API key for the Google Programmable Search Engine (PSE) service. |
| `GOOGLE_PSE_ENGINE_ID` | str | empty | ✓ | The engine ID for the Google Programmable Search Engine (PSE) service. |
| `BRAVE_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for the Brave Search API. Used by both the `brave` and `brave_llm_context` engines. |
| `BRAVE_SEARCH_CONTEXT_TOKENS` | int | `8192` | ✓ | Most tokens per query for `brave_llm_context`, `1024`–`32768`. |
| `KAGI_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for Kagi Search API. |
| `MOJEEK_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for Mojeek Search API. |
| `SERPSTACK_API_KEY` | str | empty | ✓ | Sets the API key for Serpstack search API. |
| `SERPSTACK_HTTPS` | bool | `True` | ✓ | Configures the use of HTTPS for Serpstack requests. Free tier requests are restricted to HTTP only. |
| `SERPER_API_KEY` | str | empty | ✓ | Sets the API key for Serper search API. |
| `SERPLY_API_KEY` | str | empty | ✓ | Sets the API key for Serply search API. |
| `SEARCHAPI_API_KEY` | str | empty | ✓ | Sets the API key for SearchAPI. |
| `SEARCHAPI_ENGINE` | str | empty | ✓ | Sets the SearchAPI engine. |
| `STAAN_API_KEY` | str | empty | ✓ | Sets the API key for Staan, a web search API that keeps its data in the EU. |
| `STAAN_MARKET` | str | `en-us` | ✓ | Picks the region and language Staan returns results for, written as a language and country pair such as `de-de`. |
| `STAAN_MAX_SNIPPETS` | int | `0` | ✓ | Extra passages Staan returns per result by fetching and scoring the page; `0`: title, URL and one snippet only. |
| `TAVILY_API_KEY` | str | empty | ✓ | Sets the API key for Tavily search API. |
| `TAVILY_API_BASE_URL` | str | `https://api.tavily.com` |  | Base URL for Tavily search and extract requests. A trailing slash is stripped. Point it at a proxy or a regional endpoint if you use one. |
| `LINKUP_API_KEY` | str | empty | ✓ | Sets the API key for the Linkup search API. Required when `WEB_SEARCH_ENGINE=linkup`. |
| `LINKUP_SEARCH_PARAMS` | str (JSON object) | empty |  | JSON merged over the Linkup request defaults: `depth` (`standard`, `deep`), `outputType`, `url`. Invalid JSON: `{}`. |
| `JINA_API_KEY` | str | empty | ✓ | Sets the API key for Jina. |
| `JINA_API_BASE_URL` | str | `https://s.jina.ai/` | ✓ | Sets the Base URL for Jina Search API. Useful for specifying custom or regional endpoints (e.g., `https://eu-s-beta.jina.ai/`). |
| `BING_SEARCH_V7_ENDPOINT` | str | `https://api.bing.microsoft.com/v7.0/search` | ✓ | Sets the endpoint for Bing Search API. |
| `BING_SEARCH_V7_SUBSCRIPTION_KEY` | str | empty | ✓ | Sets the subscription key for Bing Search API. |
| `BOCHA_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for Bocha Search API. |
| `EXA_API_KEY` | str | empty | ✓ | Exa API key, for the Exa search engine and the Exa web loader. |
| `EXA_MAX_CONTENT_LENGTH` | int | empty | ✓ | Most characters of page text Exa returns per result. Unset: no limit; not a positive integer: startup fails. |
| `SERPAPI_API_KEY` | str | empty | ✓ | Sets the API key for SerpAPI. |
| `SERPAPI_ENGINE` | str | empty | ✓ | Specifies the search engine to use for SerpAPI. |
| `AZURE_AI_SEARCH_API_KEY` | str | empty | ✓ | API key (query key or admin key) for authenticating with Azure AI Search service. Required for using Azure AI Search as a web search provider. |
| `AZURE_AI_SEARCH_ENDPOINT` | str | empty | ✓ | Azure Search service endpoint URL. Specifies which Azure Search service instance to connect to. |
| `AZURE_AI_SEARCH_INDEX_NAME` | str | empty | ✓ | Name of the search index to query within your Azure Search service. Different indexes can contain different types of searchable content. |
| `SOUGOU_API_SID` | str | empty | ✓ | Sets the Sogou API SID. |
| `SOUGOU_API_SK` | str | empty | ✓ | Sets the Sogou API SK. |
| `OLLAMA_CLOUD_API_KEY` | str | empty | ✓ | Sets your Ollama Cloud API key. It is currently used to authenticate the Ollama Cloud web search provider (the search service hosted at `ollama.com`). |
| `TAVILY_EXTRACT_DEPTH` | str | `basic` | ✓ | Tavily extract depth when `WEB_LOADER_ENGINE` is `tavily`: `basic` or `advanced`. |
| `TAVILY_SEARCH_DEPTH` | str | `basic` | ✓ | `search_depth` of every Tavily search: `ultra-fast`, `fast`, `basic` or `advanced`. |
| `YACY_QUERY_URL` | str | empty | ✓ | Sets the query URL for YaCy search engine integration. Should point to a YaCy instance's search API endpoint. |
| `YACY_USERNAME` | str | empty | ✓ | Specifies the username for authenticated access to YaCy search engine. |
| `YACY_PASSWORD` | str | empty | ✓ | Specifies the password for authenticated access to YaCy search engine. |
| `EXTERNAL_WEB_SEARCH_URL` | str | empty | ✓ | Specifies the URL of an external web search service API endpoint for custom search integrations. |
| `EXTERNAL_WEB_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for authenticating with the external web search service. |
| `EXTERNAL_WEB_LOADER_URL` | str | empty | ✓ | URL of an external web loader service for `WEB_LOADER_ENGINE=external`. |
| `EXTERNAL_WEB_LOADER_API_KEY` | str | empty | ✓ | API key for the external web loader service. |
| `YANDEX_WEB_SEARCH_URL` | str | `https://searchapi.api.cloud.yandex.net/v2/web/search` | ✓ | Specifies the URL of the Yandex Web Search service API endpoint. |
| `YANDEX_WEB_SEARCH_API_KEY` | str | empty | ✓ | Sets the API key for authenticating with the Yandex Web Search service. |
| `YANDEX_WEB_SEARCH_CONFIG` | str | empty | ✓ | Optional JSON configuration string for Yandex Web Search. Can be used to set parameters like `searchType` or `region` as per the Yandex API documentation. |
| `PERPLEXITY_API_KEY` | str | empty | ✓ | Sets the API key for Perplexity API. |
| `PERPLEXITY_SEARCH_API_URL` | str | `https://api.perplexity.ai/search` | ✓ | Endpoint for Perplexity Search, e.g. a compatible proxy such as LiteLLM's `/search/<provider>`. |
| `PERPLEXITY_MODEL` | str | `sonar` | ✓ | Specifies the Perplexity AI model to use for search queries when using `Perplexity` as the web search engine. |
| `PERPLEXITY_SEARCH_CONTEXT_USAGE` | str | `medium` | ✓ | Controls the amount of search context used by Perplexity AI. Options typically include `low`, `medium`, `high`. |
| `YOUCOM_API_KEY` | str | empty | ✓ | You.com API key, required for `WEB_SEARCH_ENGINE=youcom`. Alias: `YDC_API_KEY`. |
| `SERPHOUSE_API_KEY` | str | empty | ✓ | Sets the API key for the SERPHouse web search engine. Required when `WEB_SEARCH_ENGINE` is set to `serphouse`. |
| `SERPHOUSE_DOMAIN` | str | `google.com` | ✓ | The Google domain SERPHouse queries against (e.g. `google.com`, `google.co.uk`). Used only when `WEB_SEARCH_ENGINE` is set to `serphouse`. |
| `MICROSOFT_WEB_IQ_API_KEY` | str | empty | ✓ | API key for the Microsoft Web IQ search engine. Required when `WEB_SEARCH_ENGINE` is set to `microsoft_web_iq`. |
| `MICROSOFT_WEB_IQ_API_BASE_URL` | str | `https://api.microsoft.ai/v3` | ✓ | Base URL for the Microsoft Web IQ API. Used only when `WEB_SEARCH_ENGINE` is set to `microsoft_web_iq`. |
| `MICROSOFT_WEB_IQ_LANGUAGE` | str | `en` | ✓ | Language code for Microsoft Web IQ results (e.g. `en`, `de`). Used only when `WEB_SEARCH_ENGINE` is set to `microsoft_web_iq`. |
| `ENABLE_WEB_SEARCH_CONFIRMATION` | bool | `False` | ✓ | When enabled, the user is shown a confirmation prompt before a web search runs, so a query is not sent to the external provider without consent. The prompt text is set by `WEB_SEARCH_CONFIRMATION_CONTENT`. |
| `WEB_SEARCH_CONFIRMATION_CONTENT` | str | `Your query will be sent to the configured web search provider.` | ✓ | The message shown in the web-search confirmation prompt when `ENABLE_WEB_SEARCH_CONFIRMATION` is `True`. |

### Web Loader Configuration

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `WEB_LOADER_ENGINE` | str | empty | ✓ | Specifies the loader to use for retrieving and processing web content. Options: `safe_web`, `playwright`, `firecrawl`, `tavily`, `exa`, `microsoft_web_iq`, `external`. |
| `PLAYWRIGHT_WS_URL` | str | empty | ✓ | WebSocket URI of a remote Playwright browser, e.g. `ws://playwright:3000`; then no local browser is installed. |
| `FIRECRAWL_API_BASE_URL` | str | `https://api.firecrawl.dev` | ✓ | Sets the base URL for Firecrawl API. |
| `FIRECRAWL_API_KEY` | str | empty | ✓ | Sets the API key for Firecrawl API. |
| `FIRECRAWL_TIMEOUT` | int | empty | ✓ | Timeout in seconds for Firecrawl (1–300); Open WebUI waits 10 s longer. Unset: no timeout sent, 70 s wait. |
| `PLAYWRIGHT_TIMEOUT` | int | `10000` (milliseconds) | ✓ | Timeout in milliseconds for Playwright page loads. |
| `WEB_LOADER_TIMEOUT` | str | empty | ✓ | Timeout in seconds for the default web loader and the `exa` and `microsoft_web_iq` loaders; 10–30 recommended. Unset: none (`exa`: 60). |
| `WEB_FETCH_MAX_CONTENT_LENGTH` | int | empty | ✓ | Most characters kept from a fetched page (e.g. `fetch_url`). Unset: no limit. |

### YouTube Loader

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `YOUTUBE_LOADER_PROXY_URL` | str | empty | ✓ | Proxy for YouTube transcript requests, `https://user:password@host:port`; YouTube blocks many cloud addresses. |
| `YOUTUBE_LOADER_LANGUAGE` | str | `en` | ✓ | Comma-separated list of language codes to try when fetching YouTube video transcriptions, in priority order. |

## Audio

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `BYPASS_PYDUB_PREPROCESSING` | bool | `False` (always `True` on the slim image) |  | Skips pydub conversion, compression and splitting before speech-to-text, e.g. without ffmpeg. |

### Whisper Speech-to-Text (Local)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `WHISPER_MODEL` | str | `base` | ✓ | Sets the Whisper model to use for Speech-to-Text. The backend used is faster_whisper with quantization to `int8`. |
| `WHISPER_MODEL_DIR` | str | `${DATA_DIR}/cache/whisper/models` |  | Specifies the directory to store Whisper model files. |
| `WHISPER_COMPUTE_TYPE` | str | `int8` |  | Sets the compute type for Whisper model inference. The default is `int8` on every device, including the `:cuda` image: Open WebUI does not switch it automatically. On a GPU, set it explicitly (for example `float16`). |
| `WHISPER_VAD_FILTER` | bool | `False` |  | Specifies whether to apply a Voice Activity Detection (VAD) filter to Whisper Speech-to-Text. |
| `WHISPER_MODEL_AUTO_UPDATE` | bool | `False` |  | Toggles automatic update of the Whisper model. |
| `WHISPER_LANGUAGE` | str | empty |  | Specifies the ISO 639-1 language Whisper uses for STT (ISO 639-2 for Hawaiian and Cantonese). Whisper predicts the language by default. |
| `WHISPER_MULTILINGUAL` | bool | `False` |  | Toggles whether to use the multilingual Whisper model. When set to `False`, the system will use the English-only model for better performance in English-centric tasks. When `True`, it supports multiple languages. |

### Speech-to-Text (OpenAI)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_STT_ENGINE` | str | empty | ✓ | Speech-to-text engine: empty (local Whisper, not on the slim image), `openai`, `web`, `deepgram`, `azure` or `mistral`. |
| `AUDIO_STT_MODEL` | str | empty | ✓ | Specifies the Speech-to-Text model to use for OpenAI-compatible endpoints. |
| `AUDIO_STT_OPENAI_API_BASE_URL` | str | `${OPENAI_API_BASE_URL}` | ✓ | Sets the OpenAI-compatible base URL to use for Speech-to-Text. |
| `AUDIO_STT_OPENAI_API_KEY` | str | `${OPENAI_API_KEY}` | ✓ | Sets the OpenAI API key to use for Speech-to-Text. |
| `AUDIO_STT_OPENAI_API_REQUEST_FORMAT` | str | `multipart` | ✓ | How audio goes to an OpenAI-compatible STT endpoint: `multipart` (file) or `json` (base64). |

### Speech-to-Text (Azure)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_STT_AZURE_API_KEY` | str | empty | ✓ | Specifies the Azure API key to use for Speech-to-Text. |
| `AUDIO_STT_AZURE_REGION` | str | empty | ✓ | Specifies the Azure region to use for Speech-to-Text. |
| `AUDIO_STT_AZURE_LOCALES` | str | empty | ✓ | Specifies the locales to use for Azure Speech-to-Text. |
| `AUDIO_STT_AZURE_BASE_URL` | str | empty | ✓ | Specifies a custom Azure base URL for Speech-to-Text. Use this if you have a custom Azure endpoint. |
| `AUDIO_STT_AZURE_MAX_SPEAKERS` | int | `3` | ✓ | Sets the maximum number of speakers for Azure Speech-to-Text diarization. |

### Speech-to-Text (Deepgram)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `DEEPGRAM_API_KEY` | str | empty | ✓ | Specifies the Deepgram API key to use for Speech-to-Text. |

### Speech-to-Text (Mistral)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_STT_MISTRAL_API_KEY` | str | empty | ✓ | Specifies the Mistral API key to use for Speech-to-Text. |
| `AUDIO_STT_MISTRAL_API_BASE_URL` | str | `https://api.mistral.ai/v1` | ✓ | Specifies the Mistral API base URL to use for Speech-to-Text. |
| `AUDIO_STT_MISTRAL_USE_CHAT_COMPLETIONS` | bool | `False` | ✓ | When enabled, uses the chat completions endpoint for Mistral Speech-to-Text instead of the dedicated transcription endpoint. |

### Speech-to-Text (General)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_STT_SUPPORTED_CONTENT_TYPES` | str | empty | ✓ | Comma-separated list of supported audio MIME types for Speech-to-Text (e.g., `audio/wav,audio/mpeg,video/*`). Leave empty to use defaults. |
| `AUDIO_STT_ALLOWED_EXTENSIONS` | str | `mp3,wav,m4a,webm,ogg,flac,mp4,mpga,mpeg` | ✓ | Comma-separated audio extensions the STT upload accepts, case-insensitive; others get 400. Empty: no check (MIME check still applies). |

### Text-to-Speech

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_TTS_API_KEY` | str | empty | ✓ | Sets the API key for Text-to-Speech. |
| `AUDIO_TTS_ENGINE` | str | empty | ✓ | Backend text-to-speech engine: empty (browser only), `openai`, `openai-realtime`, `mistral`, `elevenlabs`, `azure` or `transformers`. |
| `AUDIO_TTS_MODEL` | str | `tts-1` | ✓ | Specifies the OpenAI text-to-speech model to use. |
| `AUDIO_TTS_VOICE` | str | `alloy` | ✓ | Sets the OpenAI text-to-speech voice to use. |
| `AUDIO_TTS_SPLIT_ON` | str | `punctuation` | ✓ | Sets the OpenAI text-to-speech split on to use. |

### Azure Text-to-Speech

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_TTS_AZURE_SPEECH_REGION` | str | empty | ✓ | Sets the region for Azure Text to Speech. |
| `AUDIO_TTS_AZURE_SPEECH_OUTPUT_FORMAT` | str | `audio-24khz-160kbitrate-mono-mp3` | ✓ | Sets the output format for Azure Text to Speech. |
| `AUDIO_TTS_AZURE_SPEECH_BASE_URL` | str | empty | ✓ | Specifies a custom Azure Speech base URL for Text-to-Speech. Use this if you have a custom Azure endpoint. |

### Voice Mode

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_VOICE_MODE_PROMPT` | bool | `True` | ✓ | Adds a voice-mode system prompt (`VOICE_MODE_PROMPT_TEMPLATE` or the built-in one) to voice chats. |
| `VOICE_MODE_PROMPT_TEMPLATE` | str | empty | ✓ | Custom system prompt for voice chats (style, length, tone) with `ENABLE_VOICE_MODE_PROMPT`. Empty: built-in. |

### Realtime Voice Calls

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_REALTIME_ENABLED` | bool | `False` | ✓ | Sets the Call mode. `True` selects Realtime, which runs voice calls through the realtime voice model configured below. `False` selects Standard, which runs them through the speech-to-text and text-to-speech engines. |
| `AUDIO_REALTIME_PROVIDER` | str | `openai` | ✓ | Sets the Provider for Realtime calls. Options: `openai`, `azure`. |
| `AUDIO_REALTIME_AUTH_TYPE` | str | `api_key` | ✓ | Sets the Authentication for Realtime calls. Options: `api_key`, `microsoft_entra_id`. |
| `AUDIO_REALTIME_OPENAI_API_BASE_URL` | str | `https://api.openai.com/v1` | ✓ | Base URL of the Realtime API; the WebSocket goes to `<base URL>/realtime?model=<AUDIO_REALTIME_MODEL>`. HTTP(S), no query or credentials; Azure: `https://<resource>.openai.azure.com/openai/v1`. |
| `AUDIO_REALTIME_OPENAI_API_KEY` | str | empty | ✓ | Sets the API key for the Realtime API, sent as a bearer token, or in the `api-key` header with `AUDIO_REALTIME_PROVIDER=azure`. It stays on the server. Unused with `AUDIO_REALTIME_AUTH_TYPE=microsoft_entra_id`. |
| `AUDIO_REALTIME_MODEL` | str | `gpt-realtime-2.1-mini` | ✓ | Sets the realtime voice model that listens and speaks during a call. With `AUDIO_REALTIME_PROVIDER=azure`, set the deployment name. Questions and tasks are still answered by the model selected in the chat. |
| `AUDIO_REALTIME_VOICE` | str | `marin` | ✓ | Sets the default voice of the realtime voice model. A model's own Realtime Voice, set in Workspace > Models, takes priority. |
| `AUDIO_REALTIME_TRANSCRIPTION_MODEL` | str | `gpt-transcribe` | ✓ | Sets the model the Realtime API uses to transcribe what the user says, so spoken turns are saved to the chat as text. |
| `AUDIO_REALTIME_INPUT_PARAMS` | str (JSON object) | empty |  | JSON object merged into the audio input settings of every Realtime session, e.g. to turn on the provider's noise reduction. Invalid: ignored. |
| `REALTIME_CALL_PROMPT_TEMPLATE` | str | empty | ✓ | Instructions for the realtime voice model, replacing the built-in prompt; should tell it to call `generate_chat_completion` for real questions. |

### OpenAI Text-to-Speech

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_TTS_OPENAI_API_BASE_URL` | str | `${OPENAI_API_BASE_URL}` | ✓ | Sets the OpenAI-compatible base URL to use for text-to-speech. |
| `AUDIO_TTS_OPENAI_API_KEY` | str | `${OPENAI_API_KEY}` | ✓ | Sets the API key to use for text-to-speech. |
| `AUDIO_TTS_OPENAI_PARAMS` | str (JSON) | `{}` |  | Additional parameters for OpenAI-compatible TTS API in JSON format. Allows customization of API-specific settings. |
| `REALTIME_TTS_PROMPT_TEMPLATE` | str | empty | ✓ | Sets the instructions given to the model when `AUDIO_TTS_ENGINE` is `openai-realtime`. Leave empty to use the built-in prompt. |

### Mistral Text-to-Speech

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AUDIO_TTS_MISTRAL_API_KEY` | str | empty | ✓ | Sets the API key used for Mistral Text-to-Speech. |
| `AUDIO_TTS_MISTRAL_API_BASE_URL` | str | `https://api.mistral.ai/v1` | ✓ | Sets the base URL used for Mistral Text-to-Speech. |

### Elevenlabs Text-to-Speech

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ELEVENLABS_API_BASE_URL` | str | `https://api.elevenlabs.io` |  | Configures custom ElevenLabs API endpoints, enabling support for EU residency API requirements and other regional deployments. |

## Image Generation

### General Settings

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_IMAGE_GENERATION` | bool | `False` | ✓ | Enables or disables image generation features. |
| `ENABLE_IMAGE_PROMPT_GENERATION` | bool | `True` | ✓ | Enables or disables automatic enhancement of user prompts for better image generation results. |
| `IMAGE_PROMPT_GENERATION_PROMPT_TEMPLATE` | str | empty | ✓ | Specifies the template to use for generating image prompts. |

### Image Creation

Image backends are image connections in **Admin Settings > Images & Videos**; the default image model is set there too, there is no environment variable for it. On the first start without image connections, 0.13.5 turns the old single-engine variables into connections, once: `IMAGE_GENERATION_ENGINE`, `IMAGE_GENERATION_MODEL`, `IMAGE_SIZE`, `IMAGE_STEPS`, `IMAGES_OPENAI_API_BASE_URL`, `IMAGES_OPENAI_API_KEY`, `IMAGES_OPENAI_API_VERSION`, `IMAGES_OPENAI_PARAMS`, `IMAGES_GEMINI_API_BASE_URL`, `IMAGES_GEMINI_API_KEY`, `IMAGES_GEMINI_ENDPOINT_METHOD`, `GEMINI_API_BASE_URL`, `GEMINI_API_KEY`, `COMFYUI_BASE_URL`, `COMFYUI_API_KEY`, `COMFYUI_WORKFLOW`, `COMFYUI_WORKFLOW_NODES`, `AUTOMATIC1111_BASE_URL`, `AUTOMATIC1111_API_AUTH`, `AUTOMATIC1111_PARAMS`, `IMAGE_EDIT_ENGINE`, `IMAGE_EDIT_MODEL`, `IMAGE_EDIT_SIZE`, `IMAGES_EDIT_OPENAI_API_BASE_URL`, `IMAGES_EDIT_OPENAI_API_KEY`, `IMAGES_EDIT_OPENAI_API_VERSION`, `IMAGES_EDIT_GEMINI_API_BASE_URL`, `IMAGES_EDIT_GEMINI_API_KEY`, `IMAGES_EDIT_COMFYUI_BASE_URL`, `IMAGES_EDIT_COMFYUI_API_KEY`, `IMAGES_EDIT_COMFYUI_WORKFLOW`, `IMAGES_EDIT_COMFYUI_WORKFLOW_NODES`.

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `IMAGE_AUTO_SIZE_MODELS_REGEX_PATTERN` | str | `^gpt-image` |  | A regex pattern for OpenAI-compatible image models that choose their own output size. For these models the default `512x512` size is replaced by `auto`, unless the request sets a size. |
| `IMAGE_URL_RESPONSE_MODELS_REGEX_PATTERN` | str | `^gpt-image` |  | A regex pattern for OpenAI-compatible image models that return image URLs directly instead of base64-encoded data. Requests to matching models do not include `response_format: b64_json`. |

### Image Editing

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_IMAGE_EDIT` | bool | `False` | ✓ | Enables or disables image editing. When disabled, images are only created from scratch. |
| `ENABLE_OPENAI_IMAGE_EDIT_NORMALIZATION` | bool | `True` |  | Re-encodes rotated, multi-frame or non-RGB JPEG/MPO input images before an edit request to an OpenAI-compatible image connection. |

## Video Generation

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_VIDEO_GENERATION` | bool | `False` | ✓ | Enables or disables video generation. |
| `VIDEO_GENERATION_TIMEOUT` | int | `900` |  | How many seconds to wait for a video job to finish. |
| `VIDEO_GENERATION_POLL_INTERVAL` | float | `5` |  | How many seconds to wait between checks on a running video job. |

## OAuth

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_OAUTH` | bool | `True` | ✓ | Master switch for OAuth/OIDC sign-in; off refuses login and callback but keeps the configuration. |
| `ENABLE_OAUTH_SIGNUP` | bool | `False` | ✓ | Enables account creation when signing up via OAuth. Distinct from `ENABLE_SIGNUP`, and from `ENABLE_OAUTH`, which turns provider sign-in off entirely rather than just new account creation. |
| `OAUTH_AUTO_REDIRECT` | bool | `False` | ✓ | Sends visitors of `/auth` straight to the provider, only with exactly one provider, `ENABLE_LOGIN_FORM=false` and no LDAP or trusted header. `/auth?form=true` still shows the form. |
| `ENABLE_OAUTH_PERSISTENT_CONFIG` | bool | `False` |  | When `ENABLE_PERSISTENT_CONFIG` is enabled, controls whether OAuth-related settings (config paths starting with `oauth.`) are also loaded from the database. When `False`, OAuth settings are always read from the environment variables instead. |
| `OAUTH_SUB_CLAIM` | str | empty | ✓ | Claim that holds the user's unique ID instead of `sub`, e.g. `employee_id`. |
| `OAUTH_MERGE_ACCOUNTS_BY_EMAIL` | bool | `False` | ✓ | If enabled, merges OAuth accounts with existing accounts using the same email address. This is considered unsafe as not all OAuth providers will verify email addresses and can lead to potential account takeovers. |
| `OAUTH_UPDATE_PICTURE_ON_LOGIN` | bool | `False` | ✓ | If enabled, updates the local user profile picture with the OAuth-provided picture on login. |
| `OAUTH_UPDATE_NAME_ON_LOGIN` | bool | `False` | ✓ | Overwrites the user's name with `OAUTH_USERNAME_CLAIM` on every OAuth login. |
| `OAUTH_UPDATE_EMAIL_ON_LOGIN` | bool | `False` | ✓ | Overwrites the user's email with `OAUTH_EMAIL_CLAIM` on every OAuth login, unless another account uses it. |
| `ENABLE_OAUTH_EMAIL_FALLBACK` | bool | `False` |  | Generates `<provider>@<sub>.local` when the provider sends no email; `sub` must be stable, and email-based merging no longer applies. |
| `ENABLE_OAUTH_ID_TOKEN_COOKIE` | bool | `True` |  | Sets the legacy `oauth_id_token` cookie after OAuth sign-in (not recommended; only sign-ins that skip MFA). |
| `ENABLE_OAUTH_TOKEN_EXCHANGE` | bool | `False` |  | Enables an endpoint that exchanges a provider access token for an Open WebUI session token, for external tools. |
| `OAUTH_TOKEN_EXCHANGE_RATE_LIMIT` | int | *(unset, no limit)* |  | Token exchange attempts accepted per window and client address, e.g. `15`; unset or `none`: unlimited. Only a brake; protection is `OAUTH_TOKEN_EXCHANGE_TRUSTED_CLIENT_IDS`. |
| `OAUTH_TOKEN_EXCHANGE_RATE_LIMIT_WINDOW` | int | `180` |  | Length of the token-exchange rate-limit window in seconds. Only has an effect when `OAUTH_TOKEN_EXCHANGE_RATE_LIMIT` is set. |
| `OAUTH_TOKEN_EXCHANGE_TRUSTED_CLIENT_IDS` | str (comma-separated list) | empty |  | OAuth client IDs whose tokens the exchange accepts, checked by token introspection (RFC 7662); others are rejected. |
| `ENABLE_OAUTH_BACKCHANNEL_LOGOUT` | bool | `False` |  | Enables OpenID Connect Back-Channel Logout support. When enabled, Open WebUI exposes `POST /oauth/backchannel-logout` so your identity provider can trigger server-side logout without browser redirects. |
| `OAUTH_CLIENT_INFO_ENCRYPTION_KEY` | str | `WEBUI_SECRET_KEY` |  | Key that encrypts stored OAuth client data (MCP OAuth 2.1). Default: `WEBUI_SECRET_KEY`; set a separate one in production. |
| `OAUTH_SESSION_TOKEN_ENCRYPTION_KEY` | str | `WEBUI_SECRET_KEY` |  | Key that encrypts stored OAuth tokens. Default: `WEBUI_SECRET_KEY`; set a separate one in production. |
| `OAUTH_MAX_SESSIONS_PER_USER` | int | `10` |  | Most OAuth sessions per user and provider; the oldest are removed at login. |
| `OAUTH_REFRESH_TOKEN_INCLUDE_SCOPE` | bool | `False` | ✓ | Sends the configured scope with token refresh requests; required by Microsoft with custom API scopes. |
| `OAUTH_TIMEOUT` | int | empty | ✓ | Timeout in seconds for discovery, code exchange and user info requests of all providers. Read at startup. |
| `WEBUI_AUTH_TRUSTED_EMAIL_HEADER` | str | empty |  | Defines the trusted request header for authentication. |
| `WEBUI_AUTH_TRUSTED_NAME_HEADER` | str | empty |  | Defines the trusted request header for the username of anyone registering with the `WEBUI_AUTH_TRUSTED_EMAIL_HEADER` header. |
| `WEBUI_AUTH_TRUSTED_GROUPS_HEADER` | str | empty |  | Defines the trusted request header containing a comma-separated list of group memberships for the user when using trusted header authentication. |
| `WEBUI_AUTH_TRUSTED_ROLE_HEADER` | str | empty |  | Trusted header with the user's role (`admin`, `user`, `pending`) for trusted-header auth; applied on every sign-in. |

### Google

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `GOOGLE_CLIENT_ID` | str | empty | ✓ | Sets the client ID for Google OAuth. |
| `GOOGLE_CLIENT_SECRET` | str | empty | ✓ | Sets the client secret for Google OAuth. |
| `GOOGLE_OAUTH_SCOPE` | str | `openid email profile` | ✓ | Sets the scope for Google OAuth authentication. |
| `GOOGLE_REDIRECT_URI` | str | `<backend>/oauth/google/callback` | ✓ | Sets the redirect URI for Google OAuth. |
| `GOOGLE_OAUTH_AUTHORIZE_PARAMS` | str (JSON object) | `{}` |  | Adds Google-specific parameters to the OAuth `/authorize` request. Useful for Google flows that require extra parameters such as `prompt`, `login_hint`, or `hd`. |

### Microsoft

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `MICROSOFT_CLIENT_ID` | str | empty | ✓ | Sets the client ID for Microsoft OAuth. |
| `MICROSOFT_CLIENT_SECRET` | str | empty | ✓ | Sets the client secret for Microsoft OAuth. |
| `MICROSOFT_CLIENT_TENANT_ID` | str | empty | ✓ | Sets the tenant ID for Microsoft OAuth. |
| `MICROSOFT_OAUTH_SCOPE` | str | `openid email profile` | ✓ | Microsoft OAuth scope, also used for refresh with `OAUTH_REFRESH_TOKEN_INCLUDE_SCOPE`; add custom API scopes here (`api://<App ID URI>/<scope>`). |
| `MICROSOFT_REDIRECT_URI` | str | `<backend>/oauth/microsoft/callback` | ✓ | Sets the redirect URI for Microsoft OAuth. |
| `MICROSOFT_CLIENT_LOGIN_BASE_URL` | str | `https://login.microsoftonline.com` | ✓ | Sets the base login URL for Microsoft OAuth authentication. Allows configuration of alternative login endpoints for government clouds or custom deployments. |
| `MICROSOFT_CLIENT_PICTURE_URL` | str | `https://graph.microsoft.com/v1.0/me/photo/$value` | ✓ | Specifies the Microsoft Graph API endpoint for retrieving user profile pictures during OAuth authentication. |

### GitHub

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `GITHUB_CLIENT_ID` | str | empty | ✓ | Sets the client ID for GitHub OAuth. |
| `GITHUB_CLIENT_SECRET` | str | empty | ✓ | Sets the client secret for GitHub OAuth. |
| `GITHUB_CLIENT_SCOPE` | str | `user:email` | ✓ | Specifies the scope for GitHub OAuth authentication. |
| `GITHUB_CLIENT_REDIRECT_URI` | str | `<backend>/oauth/github/callback` | ✓ | Sets the redirect URI for GitHub OAuth. |

### Feishu

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `FEISHU_CLIENT_ID` | str | empty | ✓ | Sets the client ID for Feishu OAuth. |
| `FEISHU_CLIENT_SECRET` | str | empty | ✓ | Sets the client secret for Feishu OAuth. |
| `FEISHU_OAUTH_SCOPE` | str | `contact:user.base:readonly` | ✓ | Specifies the scope for Feishu OAuth authentication. |
| `FEISHU_REDIRECT_URI` | str | empty | ✓ | Sets the redirect URI for Feishu OAuth. |

### OpenID (OIDC)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `OAUTH_CLIENT_ID` | str | empty | ✓ | Sets the client ID for OIDC. |
| `OAUTH_CLIENT_SECRET` | str | empty | ✓ | Sets the client secret for OIDC. |
| `OPENID_PROVIDER_URL` | str | empty | ✓ | URL of the provider's `.well-known/openid-configuration`; also needed for logout, even with Microsoft or GitHub. |
| `OPENID_END_SESSION_ENDPOINT` | str | empty | ✓ | Logout URL used instead of OIDC discovery, e.g. for AWS Cognito. |
| `OPENID_REDIRECT_URI` | str | `<backend>/oauth/oidc/callback` | ✓ | Redirect URI for OIDC. |
| `OAUTH_SCOPES` | str | `openid email profile` | ✓ | Sets the scope for OIDC authentication. `openid` and `email` are required. |
| `OAUTH_TOKEN_ENDPOINT_AUTH_METHOD` | str | `client_secret_basic` with a secret, else `none` | ✓ | OIDC token endpoint authentication for code exchange and refresh: `client_secret_basic`, `client_secret_post` or `none`. Read at startup. |
| `OAUTH_CODE_CHALLENGE_METHOD` | str | empty | ✓ | `S256` enables PKCE for all providers; other values stop startup. |
| `OAUTH_CLIENT_TIMEOUT` | int | empty | ✓ | Timeout in seconds for the OAuth clients of MCP tool server connections using OAuth 2.1. The sign-in flow uses `OAUTH_TIMEOUT`. |
| `OAUTH_PROVIDER_NAME` | str | `SSO` | ✓ | Sets the name for the OIDC provider. |
| `OAUTH_USERNAME_CLAIM` | str | `name` | ✓ | Set username claim for OpenID. |
| `OAUTH_EMAIL_CLAIM` | str | `email` | ✓ | Set email claim for OpenID. |
| `OAUTH_PICTURE_CLAIM` | str | `picture` | ✓ | Set picture (avatar) claim for OpenID. |
| `OAUTH_GROUPS_CLAIM` | str | `groups` | ✓ | Claim with the user's groups. Alias: `OAUTH_GROUP_CLAIM`. |
| `ENABLE_OAUTH_ROLE_MANAGEMENT` | bool | `False` | ✓ | Enables role management for OAuth delegation. |
| `ENABLE_OAUTH_GROUP_MANAGEMENT` | bool | `False` | ✓ | Enables or disables OAuth group management. |
| `ENABLE_OAUTH_GROUP_CREATION` | bool | `False` | ✓ | When enabled, groups from OAuth claims that don't exist in Open WebUI will be automatically created. Groups matching `OAUTH_BLOCKED_GROUPS` are never created. |
| `OAUTH_GROUP_DEFAULT_SHARE` | str | `true` |  | Controls the default sharing permission for groups that are automatically created via OAuth group management. Only applies when `ENABLE_OAUTH_GROUP_CREATION` is enabled. Existing groups are not affected by this setting. Options: `true`, `members`, `false`. |
| `OAUTH_BLOCKED_GROUPS` | str | `[]` | ✓ | JSON array of group names that OAuth group management never creates or changes; exact, wildcard (`*`, `?`) or regex. |
| `OAUTH_ROLES_CLAIM` | str | `roles` | ✓ | Sets the roles claim to look for in the OIDC token. |
| `OAUTH_ALLOWED_ROLES` | str | `user,admin` | ✓ | Sets the roles that are allowed access to the platform. A value of `*` in the list acts as a wildcard that matches any role, so any user presenting a roles claim is allowed. |
| `OAUTH_ADMIN_ROLES` | str | `admin` | ✓ | Comma-separated roles that sign in as `admin`, even if not in `OAUTH_ALLOWED_ROLES`. Checked at every sign-in that sends roles. |
| `OAUTH_ROLES_SEPARATOR` | str | `,` |  | Separator for the `OAUTH_*_ROLES` variables and string role claims, for role names containing commas. |
| `OAUTH_GROUPS_SEPARATOR` | str | `;` |  | Separator when the provider sends groups as one string. |
| `OAUTH_ALLOWED_DOMAINS` | str | `*` | ✓ | Specifies the allowed domains for OAuth authentication. (e.g., "example1.com,example2.com"). |
| `OAUTH_AUDIENCE` | str | empty | ✓ | `audience` sent to the authorization endpoint; providers such as Auth0 and Ory then return a JWT access token. |
| `OAUTH_ACCESS_TOKEN_REQUEST_INCLUDE_CLIENT_ID` | bool | `False` |  | If enabled, adds `client_id` to the token request that exchanges the authorization code, and to the token refresh when `OAUTH_TOKEN_ENDPOINT_AUTH_METHOD` is `client_secret_basic`. Some providers reject the exchange without it. |
| `OAUTH_AUTHORIZE_PARAMS` | str (JSON object) | `{}` |  | Passes extra parameters directly to the OAuth provider's authorization endpoint during login. Use this when your provider requires custom authorize-time parameters that are not covered by dedicated variables. |

## LDAP

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_LDAP` | bool | `False` | ✓ | Enables or disables LDAP authentication. |
| `LDAP_SERVER_LABEL` | str | `LDAP Server` | ✓ | Sets the label of the LDAP server. |
| `LDAP_SERVER_HOST` | str | `localhost` | ✓ | Sets the hostname of the LDAP server. |
| `LDAP_SERVER_PORT` | int | `389` | ✓ | Sets the port number of the LDAP server. |
| `LDAP_ATTRIBUTE_FOR_MAIL` | str | `mail` | ✓ | Sets the attribute to use as mail for LDAP authentication. The LDAP user signs in to the Open WebUI account that has this email, if one exists, however that account was created. |
| `LDAP_DEFAULT_EMAIL_DOMAIN` | str | empty | ✓ | Gives LDAP users without mail `username@domain`; use a domain you control, as an existing account with that address is reused. Empty: such users cannot sign in. |
| `LDAP_ATTRIBUTE_FOR_USERNAME` | str | `uid` | ✓ | LDAP attribute matched (lowercase) against the name typed at sign-in; the display name comes from `cn`. |
| `LDAP_APP_DN` | str | empty | ✓ | DN Open WebUI binds as to search for the user. Empty: anonymous bind. |
| `LDAP_APP_PASSWORD` | str | empty | ✓ | Sets the password for the LDAP application. |
| `LDAP_SEARCH_BASE` | str | empty | ✓ | Sets the base to search for LDAP authentication. A user outside this base gets `User not found in the LDAP server`. |
| `LDAP_SEARCH_FILTER` | str | empty | ✓ | Extra LDAP filter appended to the username filter, e.g. `(memberOf=cn=allowed-users,ou=groups,dc=example,dc=com)`; no `%(user)s` placeholders. |
| `LDAP_SEARCH_FILTERS` | str | empty | ✓ | Sets additional filter conditions for LDAP user search. This is an alias for `LDAP_SEARCH_FILTER`. The filter is appended to the automatically-generated username filter. Do not include user placeholders like `%(user)s` or `%s`. |
| `LDAP_USE_TLS` | bool | `True` | ✓ | Enables or disables TLS for LDAP connection. |
| `LDAP_CA_CERT_FILE` | str | empty | ✓ | Path inside the container to the LDAP CA certificate; a missing file breaks LDAP sign-in. |
| `LDAP_VALIDATE_CERT` | bool | `True` | ✓ | Sets whether to validate the LDAP CA certificate. When `False`, Open WebUI accepts any certificate the LDAP server presents. |
| `LDAP_CIPHERS` | str | `ALL` | ✓ | Sets the ciphers to use for LDAP connection. |
| `ENABLE_LDAP_GROUP_MANAGEMENT` | bool | `False` | ✓ | Enables the group management feature. |
| `ENABLE_LDAP_GROUP_CREATION` | bool | `False` | ✓ | Creates groups from LDAP that do not exist yet; needs `ENABLE_LDAP_GROUP_MANAGEMENT`. |
| `LDAP_ATTRIBUTE_FOR_GROUPS` | str | `memberOf` | ✓ | LDAP attribute with the user's groups, e.g. `memberOf`; required for group management. |

## SCIM

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_SCIM` | bool | `False` |  | Enables SCIM 2.0 at `/api/v1/scim/v2`, so an identity provider can create, update and deactivate users and groups. Alias: `SCIM_ENABLED`. |
| `SCIM_TOKEN` | str | empty |  | Bearer token your identity provider must present on SCIM requests. Treat it as a credential with user and group management rights, and set it whenever SCIM is enabled. |
| `SCIM_AUTH_PROVIDER` | str | empty |  | OAuth provider the SCIM identities belong to, e.g. `microsoft` or `oidc`, so `externalId` matches SSO users. |

## User Permissions

### Chat Permissions

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_CHAT_CONTROLS` | bool | `True` |  | Shows the Controls section next to the input (files, valves, system prompt, parameters); off also disables the permissions below. |
| `USER_PERMISSIONS_CHAT_VALVES` | bool | `True` |  | Shows Valves under Controls, and the valves button of pipe models. |
| `USER_PERMISSIONS_CHAT_SYSTEM_PROMPT` | bool | `True` |  | When `USER_PERMISSIONS_CHAT_CONTROLS` is enabled, this setting specifically controls the visibility of the customizable "System Prompt" section under Controls in the Model controls menu, in folders and in the user settings. |
| `USER_PERMISSIONS_CHAT_PARAMS` | bool | `True` |  | Shows Advanced Params under Controls and in Settings > General. Hides the panels only; parameters can still be sent through the API. |
| `USER_PERMISSIONS_CHAT_FILE_UPLOAD` | bool | `True` |  | Enables or disables user permission to upload files to chats. |
| `USER_PERMISSIONS_CHAT_WEB_UPLOAD` | bool | `True` |  | Allows attaching web pages in chats. |
| `USER_PERMISSIONS_CHAT_DELETE` | bool | `True` |  | Allows deleting chats; off hides every delete control. Archiving is unaffected. |
| `USER_PERMISSIONS_CHAT_EDIT` | bool | `True` |  | Enables or disables user permission to edit messages. When `False`, non-admins do not see the Edit button on their own messages or on responses. |
| `USER_PERMISSIONS_CHAT_SHARE` | bool | `True` |  | Allows creating share links; parent of the public and open sharing permissions. |
| `USER_PERMISSIONS_CHAT_EXPORT` | bool | `True` |  | Allows downloading and exporting chats; off hides every export item. |
| `USER_PERMISSIONS_CHAT_IMPORT` | bool | `True` |  | Allows importing, cloning and forking chats. |
| `USER_PERMISSIONS_CHAT_DELETE_MESSAGE` | bool | `True` |  | Enables or disables user permission to delete individual messages within chats. This provides granular control over message deletion capabilities separate from full chat deletion. |
| `USER_PERMISSIONS_CHAT_CONTINUE_RESPONSE` | bool | `True` |  | Enables or disables user permission to continue AI responses. When disabled, users cannot use the "Continue Response" button, which helps prevent potential system prompt leakage through response continuation manipulation. |
| `USER_PERMISSIONS_CHAT_REGENERATE_RESPONSE` | bool | `True` |  | Enables or disables user permission to regenerate AI responses. Controls access to both the standard regenerate button and the guided regeneration menu. |
| `USER_PERMISSIONS_CHAT_RATE_RESPONSE` | bool | `True` |  | Enables or disables user permission to rate AI responses using the thumbs up/down feedback system. This controls access to the response rating functionality for evaluation and feedback collection. |
| `USER_PERMISSIONS_CHAT_STT` | bool | `True` |  | Enables or disables user permission to use Speech-to-Text in chats. The Audio settings tab shows to non-admins who hold at least one of `USER_PERMISSIONS_CHAT_STT`, `USER_PERMISSIONS_CHAT_TTS` and `USER_PERMISSIONS_CHAT_CALL`. |
| `USER_PERMISSIONS_CHAT_TTS` | bool | `True` |  | Enables or disables user permission to use Text-to-Speech in chats. The Audio settings tab shows to non-admins who hold at least one of `USER_PERMISSIONS_CHAT_STT`, `USER_PERMISSIONS_CHAT_TTS` and `USER_PERMISSIONS_CHAT_CALL`. |
| `USER_PERMISSIONS_CHAT_CALL` | bool | `True` |  | Enables or disables user permission to start Voice Mode calls, in Standard and Realtime call mode. The Audio settings tab shows to non-admins who hold at least one of `USER_PERMISSIONS_CHAT_STT`, `USER_PERMISSIONS_CHAT_TTS` and `USER_PERMISSIONS_CHAT_CALL`. |
| `USER_PERMISSIONS_CHAT_MULTIPLE_MODELS` | bool | `True` |  | Allows several models in one chat; off continues with the first model only. |
| `USER_PERMISSIONS_CHAT_TEMPORARY` | bool | `True` |  | Enables or disables user permission to create temporary chats. Note: Temporary chats disable backend document parsing for privacy. |
| `USER_PERMISSIONS_CHAT_SIDE_CHAT` | bool | `False` |  | Enables or disables user permission to open side chats. Administrators always have it. |
| `USER_PERMISSIONS_CHAT_TEMPORARY_ENFORCED` | bool | `False` |  | Makes every new chat temporary; saving, importing, cloning and forking return 403. Admins are exempt. |

### Feature Permissions

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_FEATURES_WEB_SEARCH` | bool | `True` |  | Enables or disables user permission to use the web search feature. |
| `USER_PERMISSIONS_FEATURES_IMAGE_GENERATION` | bool | `True` |  | Enables or disables user permission to use the image generation feature. |
| `USER_PERMISSIONS_FEATURES_VIDEO_GENERATION` | bool | `False` |  | Enables or disables user permission to use the video generation feature. |
| `USER_PERMISSIONS_FEATURES_CODE_INTERPRETER` | bool | `True` |  | Enables or disables user permission to use code interpreter feature. |
| `USER_PERMISSIONS_FEATURES_MEMORIES` | bool | `True` |  | Allows memories: Personalization tab, memory tools and memory context. Admins are exempt. |
| `USER_PERMISSIONS_FEATURES_AUTOMATIONS` | bool | `False` |  | Enables or disables Automations access for non-admin users. When enabled, users can access `/automations` and manage their own scheduled automations. |
| `USER_PERMISSIONS_FEATURES_CALENDAR` | bool | `True` |  | Enables or disables Calendar access for non-admin users. When enabled, users can access the Calendar feature to create calendars, manage events, and view shared calendars. |
| `USER_PERMISSIONS_FEATURES_SUBAGENTS` | bool | `True` |  | Enables or disables Sub-agents access for non-admin users. Users without it get none of the `delegate_task`, `send_message` and `timer` tools. |
| `USER_PERMISSIONS_FEATURES_FOLDERS` | bool | `True` |  | Enables or disables the visibility of the Folders feature (chat sidebar) to users. |
| `USER_PERMISSIONS_FEATURES_NOTES` | bool | `True` |  | Enables or disables the visibility of the Notes feature to users. Without it, non-admins also do not see Attach Notes in the chat input's + menu under Attachments. |
| `USER_PERMISSIONS_FEATURES_CHANNELS` | bool | `True` |  | Gives non-admins the whole Channels feature; a user's channel automations run only with it. |
| `USER_PERMISSIONS_FEATURES_ENCRYPTED_CHANNELS` | bool | `False` |  | Lets non-admin users start and join encrypted chats in the direct messages and private group channels they belong to. Takes effect only together with `USER_PERMISSIONS_FEATURES_CHANNELS` and with `ENABLE_ENCRYPTED_CHANNELS` on. Admins always have access. |
| `USER_PERMISSIONS_FEATURES_USER_WEBHOOKS` | bool | `False` |  | Enables or disables the ability for users to set their own personal webhook URL (under Settings > Account) for notifications. Disabled by default. |
| `USER_PERMISSIONS_FEATURES_API_KEYS` | bool | `False` |  | Sets the permission for API key creation feature for users. When enabled, users will have the ability to create and manage API keys for programmatic access. |

### Workspace Permissions

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_WORKSPACE_MODELS_ACCESS` | bool | `False` |  | Enables or disables user permission to access workspace models. |
| `USER_PERMISSIONS_WORKSPACE_KNOWLEDGE_ACCESS` | bool | `False` |  | Enables or disables user permission to access workspace knowledge. |
| `USER_PERMISSIONS_WORKSPACE_PROMPTS_ACCESS` | bool | `False` |  | Enables or disables user permission to access workspace prompts. |
| `USER_PERMISSIONS_WORKSPACE_TOOLS_ACCESS` | bool | `False` |  | Allows workspace tools, including creating them from chat; saving a tool runs its Python code on the server. |
| `USER_PERMISSIONS_WORKSPACE_SKILLS_ACCESS` | bool | `False` |  | Enables or disables user permission to access workspace skills. |
| `USER_PERMISSIONS_WORKSPACE_SKILLS_IMPORT` | bool | `False` |  | Enables or disables user permission to import skills into the Skills workspace. |
| `USER_PERMISSIONS_WORKSPACE_SKILLS_EXPORT` | bool | `False` |  | Enables or disables user permission to export skills from the Skills workspace. |

### Sharing (Private)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_WORKSPACE_MODELS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share workspace models. |
| `USER_PERMISSIONS_WORKSPACE_KNOWLEDGE_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share workspace knowledge. |
| `USER_PERMISSIONS_WORKSPACE_PROMPTS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share workspace prompts. |
| `USER_PERMISSIONS_WORKSPACE_TOOLS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share workspace tools. |
| `USER_PERMISSIONS_WORKSPACE_SKILLS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share workspace skills. |
| `USER_PERMISSIONS_AUTOMATIONS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share automations with specific users or groups. |
| `USER_PERMISSIONS_NOTES_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share notes. Parent of `USER_PERMISSIONS_NOTES_ALLOW_PUBLIC_SHARING`. |
| `USER_PERMISSIONS_FOLDERS_ALLOW_SHARING` | bool | `False` |  | Lets non-admins share chat folders with specific users or groups. Folders can never be public. |

### Sharing (Public)

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_WORKSPACE_MODELS_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of workspace models. |
| `USER_PERMISSIONS_WORKSPACE_KNOWLEDGE_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of workspace knowledge. |
| `USER_PERMISSIONS_WORKSPACE_PROMPTS_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of workspace prompts. |
| `USER_PERMISSIONS_WORKSPACE_TOOLS_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of workspace tools. Requires `USER_PERMISSIONS_WORKSPACE_TOOLS_ALLOW_SHARING`; with that off, neither the Public option nor this toggle is shown. |
| `USER_PERMISSIONS_WORKSPACE_SKILLS_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of workspace skills. |
| `USER_PERMISSIONS_NOTES_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of notes. Requires `USER_PERMISSIONS_NOTES_ALLOW_SHARING`; with that off, neither the Public option nor this toggle is shown. |
| `USER_PERMISSIONS_CHAT_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Allows sharing chats with every signed-in user of the instance (not the internet). Needs `USER_PERMISSIONS_CHAT_SHARE`. |
| `USER_PERMISSIONS_CHAT_ALLOW_OPEN_SHARING` | bool | `False` |  | Allows Open share links that anyone with the link can read without an account. Needs `USER_PERMISSIONS_CHAT_SHARE`; leave it off unless publishing is intended. |
| `USER_PERMISSIONS_CALENDAR_ALLOW_PUBLIC_SHARING` | bool | `False` |  | Enables or disables public sharing of calendars. Public means every user with the Calendar feature. |

### Access Grants

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_ACCESS_GRANTS_ALLOW_USERS` | bool | `True` |  | Allows non-admins to share resources (knowledge, models, prompts, notes, skills, tools, folders, channels, calendars, chat links) with individual users. |
| `USER_PERMISSIONS_ACCESS_GRANTS_ALLOW_GROUPS` | bool | `True` |  | Allows non-admins to share resources with groups. |

### Import / Export

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_WORKSPACE_MODELS_IMPORT` | bool | `False` |  | Enables or disables user permission to import workspace models. |
| `USER_PERMISSIONS_WORKSPACE_MODELS_EXPORT` | bool | `False` |  | Enables or disables user permission to export workspace models. |
| `USER_PERMISSIONS_WORKSPACE_MODELS_HIDDEN` | bool | `False` |  | Lets non-admins pick hidden models as base model in the model editor; the chat selector still hides them. |
| `USER_PERMISSIONS_WORKSPACE_PROMPTS_IMPORT` | bool | `False` |  | Enables or disables user permission to import workspace prompts. |
| `USER_PERMISSIONS_WORKSPACE_PROMPTS_EXPORT` | bool | `False` |  | Enables or disables user permission to export workspace prompts. |
| `USER_PERMISSIONS_WORKSPACE_TOOLS_IMPORT` | bool | `False` |  | Enables or disables user permission to import workspace tools. |
| `USER_PERMISSIONS_WORKSPACE_TOOLS_EXPORT` | bool | `False` |  | Enables or disables user permission to export workspace tools. |

### Settings Permissions

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `USER_PERMISSIONS_SETTINGS_INTERFACE` | bool | `True` |  | Enables or disables user / group permissions for the interface settings section in the Settings Modal. |

## Misc Environment Variables

### Cloud Storage

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `STORAGE_PROVIDER` | str | empty |  | Sets the storage provider. Options: `s3`, `gcs`, `azure`. |
| `STORAGE_LOCAL_CACHE` | bool | `True` |  | Keeps the local copy in `UPLOAD_DIR` after upload to S3, GCS or Azure; `False` deletes it after processing. |

**Amazon S3 Storage**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `S3_ACCESS_KEY_ID` | str | empty |  | Sets the access key ID for S3 storage. |
| `S3_ADDRESSING_STYLE` | str | empty |  | Specifies the addressing style to use for S3 storage (e.g., 'path', 'virtual'). |
| `S3_BUCKET_NAME` | str | empty |  | Sets the bucket name for S3 storage. |
| `S3_ENDPOINT_URL` | str | empty |  | Sets the endpoint URL for S3 storage. |
| `S3_KEY_PREFIX` | str | empty |  | Sets the key prefix for a S3 object. |
| `S3_REGION_NAME` | str | empty |  | Sets the region name for S3 storage. |
| `S3_SECRET_ACCESS_KEY` | str | empty |  | Sets the secret access key for S3 storage. |
| `S3_USE_ACCELERATE_ENDPOINT` | bool | `False` |  | Specifies whether to use the accelerated endpoint for S3 storage. |
| `S3_ENABLE_TAGGING` | bool | `False` |  | Enables S3 object tagging after uploads for better organization, searching, and integration with file management policies. Always set to `False` when using Cloudflare R2, as R2 does not support object tagging. |

**Google Cloud Storage**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `GOOGLE_APPLICATION_CREDENTIALS_JSON` | str | empty |  | Content of a Google service account JSON file. Unset: credentials from the environment or the metadata server. |
| `GCS_BUCKET_NAME` | str | empty |  | Sets the bucket name for Google Cloud Storage. Bucket must already exist. |

**Microsoft Azure Storage**

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `AZURE_STORAGE_ENDPOINT` | str | empty |  | Sets the endpoint URL for Azure Storage. |
| `AZURE_STORAGE_CONTAINER_NAME` | str | empty |  | Sets the container name for Azure Storage. |
| `AZURE_STORAGE_KEY` | str | empty |  | Set the access key for Azure Storage. - Optional: if not provided, credentials will be taken from the environment. User credentials if run locally and Managed Identity if run in Azure services. |

### OpenTelemetry Configuration

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_OTEL` | bool | `False` |  | Master switch for OpenTelemetry. Each signal also needs its own switch: `ENABLE_OTEL_TRACES`, `ENABLE_OTEL_METRICS` and `ENABLE_OTEL_LOGS`. With only `ENABLE_OTEL` set, nothing is exported. |
| `ENABLE_OTEL_TRACES` | bool | `False` |  | Enables export of OpenTelemetry traces. Requires `ENABLE_OTEL=True`. |
| `ENABLE_OTEL_METRICS` | bool | `False` |  | Enables export of OpenTelemetry metrics. Requires `ENABLE_OTEL=True`. |
| `ENABLE_OTEL_LOGS` | bool | `False` |  | Sends application logs to the configured OTLP endpoint. Requires `ENABLE_OTEL=True`. |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | str | `http://localhost:4317` |  | Specifies the default OTLP (OpenTelemetry Protocol) endpoint for exporting traces, metrics, and logs. This can be overridden for metrics if `OTEL_METRICS_EXPORTER_OTLP_ENDPOINT` is set, and for logs if `OTEL_LOGS_EXPORTER_OTLP_ENDPOINT` is set. |
| `OTEL_METRICS_EXPORTER_OTLP_ENDPOINT` | str | Value of `OTEL_EXPORTER_OTLP_ENDPOINT` |  | Specifies the dedicated OTLP endpoint for exporting OpenTelemetry metrics. If not set, it defaults to the value of `OTEL_EXPORTER_OTLP_ENDPOINT`. This is useful when separate endpoints for traces and metrics are used. |
| `OTEL_LOGS_EXPORTER_OTLP_ENDPOINT` | str | Value of `OTEL_EXPORTER_OTLP_ENDPOINT` |  | Specifies the dedicated OTLP endpoint for exporting OpenTelemetry logs. If not set, it defaults to the value of `OTEL_EXPORTER_OTLP_ENDPOINT`. This is useful when separate endpoints for logs, traces, and metrics are used. |
| `OTEL_EXPORTER_OTLP_INSECURE` | bool | `False` |  | If set to `True`, the OTLP exporter will use an insecure connection (e.g., HTTP for gRPC) for traces. For metrics, its behavior is governed by `OTEL_METRICS_EXPORTER_OTLP_INSECURE`, and for logs by `OTEL_LOGS_EXPORTER_OTLP_INSECURE`. |
| `OTEL_METRICS_EXPORTER_OTLP_INSECURE` | bool | Value of `OTEL_EXPORTER_OTLP_INSECURE` |  | If set to `True`, the OTLP exporter will use an insecure connection for metrics. If not specified, it uses the value of `OTEL_EXPORTER_OTLP_INSECURE`. |
| `OTEL_LOGS_EXPORTER_OTLP_INSECURE` | bool | Value of `OTEL_EXPORTER_OTLP_INSECURE` |  | If set to `True`, the OTLP exporter will use an insecure connection for logs. If not specified, it uses the value of `OTEL_EXPORTER_OTLP_INSECURE`. |
| `OTEL_SERVICE_NAME` | str | `open-webui` |  | Sets the service name that will be reported to your OpenTelemetry collector or observability platform. This helps identify your Open WebUI instance. |
| `OTEL_RESOURCE_ATTRIBUTES` | str | empty |  | Allows you to define additional resource attributes to be attached to all telemetry data, in a comma-separated `key1=val1,key2=val2` format. |
| `OTEL_TRACES_SAMPLER` | str | `parentbased_always_on` |  | Configures the sampling strategy for OpenTelemetry traces. This determines which traces are collected and exported to reduce data volume. Options: `parentbased_always_on`, `always_on`, `always_off`, `parentbased_always_off`, etc.. |
| `OTEL_BASIC_AUTH_USERNAME` | str | empty |  | Sets the username for basic authentication with the default OTLP endpoint. This applies to traces, and by default, to metrics and logs unless overridden by their specific authentication variables. |
| `OTEL_BASIC_AUTH_PASSWORD` | str | empty |  | Sets the password for basic authentication with the default OTLP endpoint. This applies to traces, and by default, to metrics and logs unless overridden by their specific authentication variables. |
| `OTEL_METRICS_EXPORT_INTERVAL_MILLIS` | int | `10000` (10 seconds) |  | OpenTelemetry metrics export interval in milliseconds; e.g. `60000` for one export per minute. |
| `OTEL_METRICS_BASIC_AUTH_USERNAME` | str | Value of `OTEL_BASIC_AUTH_USERNAME` |  | Sets the username for basic authentication specifically for the OTLP metrics endpoint. If not specified, it uses the value of `OTEL_BASIC_AUTH_USERNAME`. |
| `OTEL_METRICS_BASIC_AUTH_PASSWORD` | str | Value of `OTEL_BASIC_AUTH_PASSWORD` |  | Sets the password for basic authentication specifically for the OTLP metrics endpoint. If not specified, it uses the value of `OTEL_BASIC_AUTH_PASSWORD`. |
| `OTEL_LOGS_BASIC_AUTH_USERNAME` | str | Value of `OTEL_BASIC_AUTH_USERNAME` |  | Sets the username for basic authentication specifically for the OTLP logs endpoint. If not specified, it uses the value of `OTEL_BASIC_AUTH_USERNAME`. |
| `OTEL_LOGS_BASIC_AUTH_PASSWORD` | str | Value of `OTEL_BASIC_AUTH_PASSWORD` |  | Sets the password for basic authentication specifically for the OTLP logs endpoint. If not specified, it uses the value of `OTEL_BASIC_AUTH_PASSWORD`. |
| `OTEL_OTLP_SPAN_EXPORTER` | str | `grpc` |  | Specifies the default protocol for exporting OpenTelemetry traces (gRPC or HTTP). This can be overridden for metrics if `OTEL_METRICS_OTLP_SPAN_EXPORTER` is set, and for logs if `OTEL_LOGS_OTLP_SPAN_EXPORTER` is set. Options: `grpc`, `http`. |
| `OTEL_METRICS_OTLP_SPAN_EXPORTER` | str | Value of `OTEL_OTLP_SPAN_EXPORTER` |  | Specifies the protocol for exporting OpenTelemetry metrics (gRPC or HTTP). If not specified, it uses the value of `OTEL_OTLP_SPAN_EXPORTER`. Options: `grpc`, `http`. |
| `OTEL_LOGS_OTLP_SPAN_EXPORTER` | str | Value of `OTEL_OTLP_SPAN_EXPORTER` |  | Specifies the protocol for exporting OpenTelemetry logs (gRPC or HTTP). If not specified, it uses the value of `OTEL_OTLP_SPAN_EXPORTER`. Options: `grpc`, `http`. |

### Database Pool

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `DATABASE_URL` | str | `sqlite:///${DATA_DIR}/webui.db` |  | SQLAlchemy database URL. Ignored when `DATABASE_TYPE`, `DATABASE_HOST`, `DATABASE_PORT`, `DATABASE_NAME` and user or password are set. An empty value stops startup; leave it unset for SQLite. |
| `ENABLE_DB_MIGRATIONS` | bool | `True` |  | Runs database migrations at startup; with several replicas set `False` on all but one. |
| `DATABASE_TYPE` | str | empty |  | Specifies the database type (e.g., `sqlite`, `postgresql`). This is used in conjunction with other individual parameters to construct the `DATABASE_URL` if a complete `DATABASE_URL` is not explicitly defined. |
| `DATABASE_USER` | str | empty |  | Specifies the username for database authentication. This is used to construct the `DATABASE_URL` when a complete `DATABASE_URL` is not explicitly defined. |
| `DATABASE_ENABLE_IAM_TOKEN_AUTH` | bool | `False` |  | Authenticates to AWS RDS PostgreSQL with short-lived IAM tokens instead of a password (also pgvector); needs `boto3`, AWS credentials, host and user. |
| `DATABASE_PASSWORD` | str | empty |  | Specifies the password for database authentication. This is used to construct the `DATABASE_URL` when a complete `DATABASE_URL` is not explicitly defined. If your password contains special characters, please ensure they are properly URL-encoded. |
| `DATABASE_HOST` | str | empty |  | Specifies the hostname or IP address of the database server. This is used to construct the `DATABASE_URL` when a complete `DATABASE_URL` is not explicitly defined. |
| `DATABASE_PORT` | int | empty |  | Specifies the port number of the database server. This is used to construct the `DATABASE_URL` when a complete `DATABASE_URL` is not explicitly defined. |
| `DATABASE_NAME` | str | empty |  | Specifies the name of the database to connect to. This is used to construct the `DATABASE_URL` when a complete `DATABASE_URL` is not explicitly defined. |
| `DATABASE_USER_ACTIVE_STATUS_UPDATE_INTERVAL` | float | `60` |  | Least seconds between writes of a user's `last_active_at`; `0` writes on every request. |
| `DATABASE_ENABLE_SESSION_SHARING` | bool | `False` |  | Controls database session sharing behavior. When enabled (`True`), `get_db_context` reuses existing database sessions, which can improve performance and scalability in high-concurrency environments. When disabled (`False`), new sessions are always created. |

### Encrypted SQLite with SQLCipher

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `DATABASE_SCHEMA` | str | empty |  | Database schema; on PostgreSQL migrations run in it. Startup fails if it does not exist or holds tables without `alembic_version`. |
| `DATABASE_POOL_SIZE` | int | empty |  | Connection pool size. PostgreSQL: unset 5 + 10 overflow, `0` no pooling. SQLite: unset or `0` 512, always 10 overflow. |
| `DATABASE_POOL_MAX_OVERFLOW` | int | `0` |  | Sets how many extra connections PostgreSQL may open beyond `DATABASE_POOL_SIZE` during traffic spikes. Applies to PostgreSQL only, once `DATABASE_POOL_SIZE` is set. |
| `DATABASE_POOL_TIMEOUT` | int | `30` |  | Specifies the database pool timeout in seconds to get a connection. |
| `DATABASE_POOL_RECYCLE` | int | `3600` |  | Specifies the database pool recycle time in seconds. |
| `DATABASE_ENABLE_SQLITE_WAL` | bool | `True` |  | Enables SQLite WAL mode: several readers and one writer at a time. |
| `DATABASE_SQLITE_PRAGMA_SYNCHRONOUS` | str | `NORMAL` |  | SQLite `PRAGMA synchronous`: `OFF`, `NORMAL` (safe with WAL), `FULL` or `EXTRA`; empty: not set. |
| `DATABASE_SQLITE_PRAGMA_BUSY_TIMEOUT` | str | `5000` |  | SQLite `PRAGMA busy_timeout` in milliseconds to wait for a write lock; empty: not set. |
| `DATABASE_SQLITE_PRAGMA_CACHE_SIZE` | str | `-65536` |  | SQLite `PRAGMA cache_size`; negative is KiB (`-65536` ≈ 64 MB); empty: not set. |
| `DATABASE_SQLITE_PRAGMA_TEMP_STORE` | str | `MEMORY` |  | SQLite `PRAGMA temp_store`: `DEFAULT`, `FILE` or `MEMORY`; empty: not set. |
| `DATABASE_SQLITE_PRAGMA_MMAP_SIZE` | str | `268435456` |  | SQLite `PRAGMA mmap_size` in bytes (`268435456` ≈ 256 MB); `0` off, empty: not set. |
| `DATABASE_SQLITE_PRAGMA_JOURNAL_SIZE_LIMIT` | str | `67108864` |  | SQLite `PRAGMA journal_size_limit` in bytes, caps the WAL file (`67108864` ≈ 64 MB); `-1` no limit, empty: not set. |

### Redis

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `REDIS_URL` | str | empty |  | Redis URL for shared application state (`redis://`, `rediss://`); Valkey or Dragonfly should work, unsupported. |
| `REDIS_SENTINEL_HOSTS` | str | empty |  | Comma-separated Redis Sentinels; the host in `REDIS_URL` is then the master name (case-sensitive). |
| `REDIS_SENTINEL_PORT` | int | `26379` |  | Sentinel port for app state Redis. |
| `REDIS_CLUSTER` | bool | `False` |  | Connect to a Redis Cluster instead of a single instance or using Redis Sentinels. If `True`, `REDIS_URL` must also be defined. This mode is compatible with AWS Elasticache Serverless and other Redis Cluster implementations. |
| `REDIS_KEY_PREFIX` | str | `open-webui` |  | Sets the prefix of the Redis keys Open WebUI writes, for example `open-webui:tasks:...`. |
| `REDIS_RESPONSE_STREAM_TTL` | int (seconds) | `3600` |  | Expiry of Redis entries for resuming a streaming reply, cleans up after crashed workers; `0`: never. |
| `REDIS_TASK_TTL` | int (seconds) | `300` |  | Seconds a task's Redis entry lives without its worker's heartbeat; `0` keeps entries forever, below `60`: default. |
| `REDIS_SOCKET_CONNECT_TIMEOUT` | float (seconds) or empty string for None | empty |  | Connect timeout in seconds for all Redis connections (plain, Sentinel, Cluster). |
| `REDIS_SOCKET_TIMEOUT` | float (seconds) or empty string for None | empty |  | Sets the read/write timeout on all Redis client connections, the companion to `REDIS_SOCKET_CONNECT_TIMEOUT`, which only bounds the initial connect. It applies to plain, Cluster and Sentinel modes, sync and async alike. |
| `REDIS_SOCKET_KEEPALIVE` | bool | `False` |  | Enables TCP keepalive on all Redis sockets, to detect half-closed connections. |
| `REDIS_SENTINEL_MAX_RETRY_COUNT` | int | `2` |  | Retries of Redis operations during a Sentinel failover; match it to `down-after-milliseconds`. |
| `REDIS_RECONNECT_DELAY` | float (milliseconds) | empty |  | Delay in milliseconds between Sentinel retries. Unset: no delay. |
| `REDIS_HEALTH_CHECK_INTERVAL` | int (seconds) | empty |  | Seconds of idleness after which a pooled Redis connection is pinged before reuse; `0` or empty: off. |
| `WEBSOCKET_REDIS_LOCK_TIMEOUT` | int | `60` |  | Sets the timeout in seconds for Redis locks used by the websocket manager. |
| `ENABLE_WEBSOCKET_SUPPORT` | bool | `True` |  | Chooses how browsers hold their live connection. `True` uses WebSocket only. `False` uses HTTP long-polling, for proxies that block WebSocket upgrades; with several workers or replicas, polling needs sticky sessions at the load balancer. |
| `WEBSOCKET_MANAGER` | str | `"" (empty string)` |  | Specifies the websocket manager to use. Allowed values include: `redis`. |
| `WEBSOCKET_REDIS_URL` | str | `${REDIS_URL}` |  | Specifies the URL of the Redis instance or cluster host used by the websocket manager. Defaults to `REDIS_URL`, so set it only to put websocket traffic on a different Redis server or database. |
| `WEBSOCKET_REDIS_ROOM_CHANNELS` | bool | `True` |  | With `WEBSOCKET_MANAGER=redis`: one Redis channel per user, channel or note room, so instances skip rooms without clients. `False`: one shared channel. |
| `WEBSOCKET_SENTINEL_HOSTS` | str | empty |  | Comma-separated Sentinels for the websocket manager (set it besides `REDIS_SENTINEL_HOSTS`); the host in `WEBSOCKET_REDIS_URL` is then the master name. |
| `WEBSOCKET_SENTINEL_PORT` | int | `26379` |  | Sentinel port for websocket Redis. |
| `WEBSOCKET_REDIS_CLUSTER` | bool | `${REDIS_CLUSTER}` |  | Specifies that websocket should communicate with a Redis Cluster instead of a single instance or using Redis Sentinels. If `True`, `WEBSOCKET_REDIS_URL` and/or `REDIS_URL` must also be defined. |
| `WEBSOCKET_REDIS_OPTIONS` | str | empty |  | Extra options for the websocket Redis client as JSON, e.g. `{"retry_on_timeout": true, "socket_timeout": 5}`. |
| `WEBSOCKET_SERVER_LOGGING` | bool | `false` |  | Logs Socket.IO protocol events (connects, rooms, packets); also the default of `WEBSOCKET_SERVER_ENGINEIO_LOGGING`. |
| `WEBSOCKET_SERVER_ENGINEIO_LOGGING` | bool | `WEBSOCKET_SERVER_LOGGING` |  | Logs Engine.IO transport activity (polling, upgrades, pings). Default: `WEBSOCKET_SERVER_LOGGING`. |
| `WEBSOCKET_SERVER_PING_TIMEOUT` | int | `20` |  | Seconds the server waits for a client pong before dropping the connection. |
| `WEBSOCKET_SERVER_PING_INTERVAL` | int | `25` |  | The interval in seconds at which the Socket.IO/Engine.IO server sends heartbeat pings to connected websocket clients. |
| `WEBSOCKET_HEARTBEAT_INTERVAL` | int (seconds) | `30` |  | Seconds between browser heartbeats, `5`–`90`; presence expires after 4× this or 120 s. |
| `WEBSOCKET_EVENT_CALLER_TIMEOUT` | int | unset, meaning no timeout |  | Seconds to wait for an answer to a tool's prompt, form or approval; the plugin then gets an `error` key. Unset: forever; invalid: `300`. |
| `ENABLE_STAR_SESSIONS_MIDDLEWARE` | bool | `False` |  | Stores OAuth session state in Redis instead of cookies, against CSRF errors with several replicas. Experimental. |

### Uvicorn Settings

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `UVICORN_WORKERS` | int | `1` |  | Controls the number of worker processes that Uvicorn spawns to handle requests. Each worker runs its own instance of the application in a separate process. |
| `UVICORN_WS_PER_MESSAGE_DEFLATE` | bool | `True` |  | Negotiates websocket compression; `false` saves CPU under heavy streaming. |

### Cache Settings

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `CACHE_CONTROL` | str | unset |  | `Cache-Control` header of all responses, e.g. `private, max-age=86400`. Invalid: `no-store, max-age=0`. Unset: the app page gets `no-cache`. |

### Proxy Settings

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `http_proxy` | str | – |  | Sets the URL for the HTTP proxy. |
| `https_proxy` | str | – |  | Sets the URL for the HTTPS proxy. |
| `no_proxy` | str | – |  | Lists domain extensions (or IP addresses) for which the proxy should not be used, separated by commas. For example, setting no_proxy to '.mit.edu' ensures that the proxy is bypassed when accessing documents from MIT. |

### Plugins and Tool Servers

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_PLUGINS` | bool | `True` |  | Master switch for external code: `False` turns off `ENABLE_TOOLS`, `ENABLE_FUNCTIONS` and `ENABLE_TOOL_SERVERS` and skips plugin installs. Read at startup. |
| `ENABLE_TOOLS` | bool | `True` |  | Enables workspace Tools (Python tools) and the Tool Creation tool. Forced off by `ENABLE_PLUGINS=false`. Read at startup. |
| `ENABLE_FUNCTIONS` | bool | `True` |  | Enables Functions: filters, actions, pipes and event functions. Forced off by `ENABLE_PLUGINS=false`. Read at startup. |
| `ENABLE_TOOL_SERVERS` | bool | `True` |  | Enables external tools: OpenAPI and MCP servers, Open Terminal and Tether. Forced off by `ENABLE_PLUGINS=false`. Read at startup. |

### Install Required Python Packages

| Variable | Type | Default | ConfigVar | Description |
|---|---|---|---|---|
| `ENABLE_PIP_INSTALL_FRONTMATTER_REQUIREMENTS` | bool | `True` |  | Runs `pip install` for the `requirements` in function and tool frontmatter, at startup and on save. |
| `PIP_OPTIONS` | str | empty |  | Specifies additional command-line options that pip should use when installing packages. For example, you can include flags such as `--upgrade`, `--user`, or `--no-cache-dir` to control the installation process. |
| `PIP_PACKAGE_INDEX_OPTIONS` | str | empty |  | Defines custom package index behavior for pip. This can include specifying additional or alternate index URLs (e.g., `--extra-index-url`), authentication credentials, or other parameters to manage how packages are retrieved from different locations. |
