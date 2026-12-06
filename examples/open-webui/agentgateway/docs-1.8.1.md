# agentgateway 1.8.1 — Configuration Reference (standalone)

Converted from the [v1.8.1 JSON schema](https://github.com/agentgateway/agentgateway/blob/v1.8.1/schema/config.json), the source of the docs page [Configuration schema explorer](https://agentgateway.dev/docs/standalone/latest/reference/configuration/schema/). All fields, types, defaults and descriptions are kept. Reading guide:

- Inline objects are listed with dotted paths (`a.b`), list items with `[]`; reused blocks have their own section.
- `(one of)` marks fields of alternative variants: set only one of them.
- Fields shared with an earlier section are named there and described only once.

Editor validation for exactly this version: `# yaml-language-server: $schema=https://raw.githubusercontent.com/agentgateway/agentgateway/v1.8.1/schema/config.json` (`https://agentgateway.dev/schema/config` serves the latest schema).

## Top level

| Field | Type | Description |
|---|---|---|
| `config` | [RawConfig](#rawconfig) | Defines top-level settings for DNS, admin, networking, observability, and session management. Unlike other sections, these are applied only at startup, except modelCatalog and standardAttributes, which are dynamically reloaded. |
| `binds` | [LocalBind](#localbind)[] | Defines the low-level API for configuring the proxy. Each bind represents a single port the proxy listens on, as well as the full set of configuration (listeners, routes, backends) for that port. Deprecated; usage of `gateways` and `routes` is recommended instead. |
| `frontendPolicies` | [LocalFrontendPolicies](#localfrontendpolicies) | Defines top level policies applying to all traffic. |
| `policies` | [LocalPolicy](#localpolicy)[] | Defines additional policies that can be attached to various other configurations. This is an advanced feature; users should typically use the inline `policies` field under route/gateway. |
| `workloads` | object[] | Defines the set of workloads that the proxy can serve. These are selected by `services`. This is an advanced feature that is mostly for testing; usage of inline `backends` on routes and policies is typically preferred. |
| `services` | object[] | Defines the set of services that the proxy can route to. These consist of `workloads`. This is an advanced feature that is mostly for testing; usage of inline `backends` on routes and policies is typically preferred. |
| `backends` | [FullLocalBackend](#fulllocalbackend)[] | Defines explicit backends that can be referenced by routes and policies. Typically, inline backends are used on the routes/policies, but this allows re-using the same backend across different configurations. |
| `routeGroups` | [LocalRouteGroup](#localroutegroup)[] | Provides a set of route groups used for route delegation. This is an advanced feature primarily used for testing. |
| `gateways` | map&lt;string, [LocalGateway](#localgateway)&gt; | Defines the entrypoint to the proxy, setting up ports and listeners that features (LLM, MCP, and UI) and routes can attach to. Each gateway defines a port that proxy will listen on, and optionally TLS settings for that port. |
| `routes` | [LocalAttachedRoute](#localattachedroute)[] | Defines HTTP routes attached to one or more named gateways. |
| `tcpRoutes` | [LocalAttachedTCPRoute](#localattachedtcproute)[] | Defines TCP routes attached to one or more named TCP/TLS gateways. |
| `llm` | [LocalLLMConfig](#localllmconfig) | Defines a set of LLM models to be exposed by the proxy. When configured, LLM models will be served under the attached `gateways` using the standard serving paths (`/v1/models`, `/v1/chat/completions`, etc). |
| `mcp` | [LocalSimpleMcpConfig](#localsimplemcpconfig) | Defines a set of MCP servers exposed by the proxy. When configured, the MCP servers will be served under the attached `gateways` at /mcp and /sse. All MCP servers listed will be served as a single virtual MCP server. |
| `ui` | [LocalUIConfig](#localuiconfig) | Defines settings for how the UI and UI backend is exposed. By default, the UI is exposed only on the admin interface (typically localhost:15000). This setting allows attaching to `gateways` to serve externally, as well as attaching policies to UI traffic. It is strongly recommended to utilize authentication (typically OIDC) when exposing the UI externally. |

## RawConfig

| Field | Type | Description |
|---|---|---|
| `enableIpv6` | boolean | Enable IPv6 address resolution and binding. Defaults to true. |
| `dns` | [RawDnsConfig](#rawdnsconfig) | DNS resolver settings. |
| `localXdsPath` | string | Local XDS path. If not specified, the current configuration file will be used. |
| `modelCatalog` | [ModelCatalogSource](#modelcatalogsource)[] | Model cost catalog sources; entries are merged in order, with later entries taking precedence. |
| `database` | [DatabaseConfig](#databaseconfig) | Primary database used by local runtime features. Request logs are also stored here unless `config.logging.database` sets its own `url` or `enabled: false`. |
| `storage` | [RawStorageConfig](#rawstorageconfig) | Controls whether UI-managed configuration is written to the config file or a DB overlay. |
| `fileAccess` | [FileAccess](#fileaccess) | Restricts which resource files configuration API validation and xDS backend TLS may use. The longest matching prefix wins. A tie goes to `deny`. |
| `caAddress` | string | Address of the Certificate Authority used to issue SPIFFE certificates. |
| `caAuthToken` | string | Authentication token for communicating with the Certificate Authority. |
| `xdsAddress` | string | Address of the xDS control plane used for dynamic configuration. |
| `xdsAuthToken` | string | Authentication token for communicating with the xDS control plane. |
| `spiffe` | [RawSpiffeConfig](#rawspiffeconfig) | Local SPIFFE Workload API configuration When set, listeners and backends may source their TLS identity from SPIFFE. |
| `namespace` | string | Kubernetes namespace for this gateway instance. |
| `gateway` | string | Name of this gateway. Required when xDS is configured. |
| `trustDomain` | string | SPIFFE trust domain for this gateway. |
| `additionalTrustDomains` | string | Comma-separated list of additional SPIFFE trust domains accepted on inbound HBONE connections. The local trust_domain is always implicitly included. |
| `skipValidateTrustDomain` | boolean | When true, skip SPIFFE trust-domain verification on inbound HBONE connections. |
| `serviceAccount` | string | Kubernetes service account for this gateway, used in its SPIFFE identity. |
| `clusterId` | string | Identifier for the cluster this gateway runs in. Defaults to "Kubernetes". |
| `network` | string | Network name for this gateway, used for locality-aware routing. |
| `adminAddr` | string | Admin UI address in the format "ip:port", "localhost:port", "unix:/path/to/socket", or "off" |
| `standardAttributes` | [RawStandardAttributes](#rawstandardattributes) | Standard request log attributes populated for database-backed local runtime features. |
| `statsAddr` | string | Stats/metrics server address in the format "ip:port", "localhost:port", "unix:/path/to/socket", or "off" |
| `histograms` | [HistogramMode](#histogrammode) | Default: `"classic"`. Histogram representation to collect. Native histograms are exposed only through the Prometheus protobuf format. Defaults to classic. |
| `readinessAddr` | string | Readiness probe server address in the format "ip:port", "localhost:port", "unix:/path/to/socket", or "off" |
| `session` | [RawSession](#rawsession) | Configuration for stateful session management |
| `mcp` | [RawMcpConfig](#rawmcpconfig) | MCP gateway settings. |
| `sensitiveHeaders` | string[] | Additional request headers whose values should be redacted from trace and debug output. |
| `customFunctions` | string | Custom CEL functions available to all CEL expressions. These can define re-usable snippets that can be used in any expressions. Configure as a block string containing one or more definitions, for example: `customFunctions: \|` ` isInternal() { request.headers["x-env"] == "internal" }` ` this.joined(prefix, parts...) { prefix + this + parts.join("") }` |
| `connectionTerminationDeadline` | string | Maximum time to wait for connections to close gracefully during shutdown. |
| `connectionMinTerminationDeadline` | string | Minimum time to allow for graceful connection termination. Defaults to zero. |
| `workerThreads` | [StringOrInt](#stringorint) | Number of worker threads for the async runtime. Accepts a number or a string such as "auto". |
| `tracing` | [RawTracing](#rawtracing) | Distributed tracing configuration. |
| `logging` | [RawLogging](#rawlogging) | Logging configuration, including filter, level, format, and custom fields. |
| `metrics` | [RawMetrics](#rawmetrics) | Metrics configuration, including metric removal and custom fields. |
| `backend` | [BackendConfig](#backendconfig) | Default: `{"keepalives": {"enabled": true, "time": "3m0s", "interval": "3m0s", "retries": 9}, "connectTimeout": "11s", "poolIdleTimeout": "1m30s", "poolMaxSize": null, "h2KeepaliveInterval": "0s", "h2KeepaliveTimeout": "5s", "allowDynamicLoopback": false}`. Configuration for upstream connections, including keepalives, timeouts, and pooling. |
| `callouts` | [CalloutConfig](#calloutconfig) | Configuration for calls the gateway makes on its own behalf, such as cloud provider credential fetches, JWKS fetches, OIDC discovery, and external authorization. |
| `hbone` | [RawHBONE](#rawhbone) | HBONE (HTTP/2 CONNECT tunnel) protocol configuration. |

## LocalBind

| Field | Type | Description |
|---|---|---|
| `port` | integer (uint16) | Port to bind on. Omit it for an internal wildcard bind (which serves any destination port via in-process routing). A numeric port is required unless `mode` is `internal`. |
| `protocol` | [LocalBindProtocol](#localbindprotocol) | Protocol handling for the entire bind. When omitted, it is inferred from the listeners. |
| `listeners` | [LocalListener](#locallistener)[] | Required. Named listeners bound on this port, which may use different protocols and TLS. |
| `tunnelProtocol` | [TunnelProtocol](#tunnelprotocol) | Default: `"direct"`. Protocol used to tunnel backend connections, such as Direct or HBONE. |
| `mode` | [BindMode](#bindmode) | Default: `"standard"`. Whether the bind opens an OS listener socket. Defaults to `standard` (binds the port). Set to `internal` to create a routing-only bind that does not bind a socket. |

## LocalFrontendPolicies

| Field | Type | Description |
|---|---|---|
| `http` | [FrontendHTTP](#frontendhttp) | Settings for handling incoming HTTP requests. |
| `tls` | [TLS](#tls) | Settings for handling incoming TLS connections. |
| `tcp` | [FrontendTCP](#frontendtcp) | Settings for handling incoming TCP connections. |
| `networkAuthorization` | [NetworkAuthorization](#networkauthorization) | CEL authorization for downstream network connections. |
| `networkExtAuthz` | [ExtAuthz](#extauthz) | HTTP external authorization performed once for each downstream network connection. |
| `substrateEgressActorResolution` | [EgressActorResolution](#egressactorresolution) | Validate the originating actor before accepting a CONNECT tunnel. |
| `proxy` | [Proxy](#proxy) | Enable downstream PROXY protocol handling on this gateway or port, including version matching and whether PROXY headers are required or optional. |
| `proxyProtocol` | [Proxy](#proxy) | Enable downstream PROXY protocol handling on this gateway or port, including version matching and whether PROXY headers are required or optional. |
| `connect` | [Connect](#connect) | Enable or disable downstream HTTP CONNECT handling. |
| `accessLog` | [LoggingPolicy](#loggingpolicy) | Settings for request access logs. |
| `logging` | [LoggingPolicy](#loggingpolicy) | Settings for request access logs. |
| `tracing` | [TracingConfig](#tracingconfig) | Settings for exporting request traces. |

## LocalPolicy

| Field | Type | Description |
|---|---|---|
| `name` | [ResourceName](#resourcename) | Required. Policy name used when attaching this policy to a target. |
| `target` | [PolicyTarget](#policytarget) | Required. Gateway, listener, route, or backend that this policy attaches to. |
| `phase` | [PolicyPhase](#policyphase) | Default: `"route"`. When the policy runs. Gateway policies run before route selection, while route policies run after route selection. Use route policies by default unless the policy needs to affect route selection. |
| `policy` | [FilterOrPolicy](#filterorpolicy) | Required. Policy settings to apply to the selected target. |

## FullLocalBackend

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Identifier for this backend, referenced by routes. |
| `policies` | [LocalBackendPolicies](#localbackendpolicies) | Backend-level policies such as TLS, authentication, transformations, and health checks. |

One of:

- object with `host`: Hostname or IP address of the upstream to route to.
- object with `dynamic`: Resolve the dial target from request metadata using a CEL expression.
- object with `internal`: Route to the in-process admin service instead of a network upstream.
- object with `mcp`
- object with `ai`
- object with `aws`

| Field | Type | Description |
|---|---|---|
| `host` | string | Required. |
| `dynamic` | object | Required. |
| `dynamic.target` | [Expression](#expression) |  |
| `internal` | [InternalBackend](#internalbackend) | Required. |
| `mcp` | [LocalMcpBackend](#localmcpbackend) | Required. |
| `ai` | [LocalAIBackend](#localaibackend) | Required. |
| `aws` | [LocalAwsBackend](#localawsbackend) | Required. |

## LocalRouteGroup

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Identifier for this route group, referenced by delegating routes. |
| `routes` | [LocalRoute](#localroute)[] | Required. HTTP routes grouped together for delegation and reuse. |

## LocalGateway

| Field | Type | Description |
|---|---|---|
| `port` | integer (uint16) | The port to listen on for this gateway. |
| `bindAddress` | string (ip) | The IPv4 or IPv6 address to listen on. Use `127.0.0.1` or `::1` for loopback. When omitted, listens on all interfaces (`::` on Unix with IPv6 enabled, otherwise `0.0.0.0`). |
| `protocol` | [LocalGatewayProtocol](#localgatewayprotocol) | Controls whether this gateway accepts HTTP/HTTPS routes or TCP/TLS routes. When omitted, gateways default to HTTP, or HTTPS when tls is set. |
| `listeners` | [LocalGatewayListener](#localgatewaylistener)[] | Defines multiple named listeners under this gateway. When set, only `port` and `bindAddress` may be configured on the top level gateway. |
| `tls` | [LocalTLSServerConfig](#localtlsserverconfig) | Enables HTTPS for this gateway. Maybe not be set with `listeners` |
| `oidc` | [LocalOidcConfig](#localoidcconfig) | Authenticate browser requests with OIDC authorization code flow. |
| `jwtAuth` | [LocalJwtConfig](#localjwtconfig) | Authenticate incoming requests with JWT bearer tokens. |
| `authorization` | [Authorization](#authorization) | Authorization rules for incoming HTTP requests. |
| `extAuthz` | [LocalExplicitOrConditional_ExtAuthz](#localexplicitorconditional_extauthz) | Authorize incoming requests by calling an external authorization service. |
| `extProc` | [LocalExplicitOrConditional_ExtProc](#localexplicitorconditional_extproc) | Send request and response data to an external processing service. |
| `cors` | [CorsSerde](#corsserde) | Handle CORS preflight requests and append configured CORS headers to applicable requests. |
| `transformations` | [LocalExplicitOrConditional_LocalTransformationConfig](#localexplicitorconditional_localtransformationconfig) | Modify request and response headers, bodies, or metadata. |
| `basicAuth` | [LocalBasicAuth](#localbasicauth) | Authenticate incoming requests with Basic Auth credentials from an htpasswd user database. |
| `apiKey` | [LocalAPIKeys](#localapikeys) | Authenticate incoming requests with API keys. |

## LocalAttachedRoute

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches this route to named gateways or gateway listeners. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. If unset, the 'default' gateway will be used. |
| `name` | string | Name identifying this route. |
| `namespace` | string | Namespace scoping this route. |
| `ruleName` | string | Specific rule within this route. |
| `hostnames` | string[] | Can be a wildcard |
| `matches` | [RouteMatch](#routematch)[] | Default: `[{"path": {"pathPrefix": "/"}}]`. Conditions (path, method, headers, query) that select this route. |
| `policies` | [FilterOrPolicy](#filterorpolicy) | Route-level policies applied before backend selection. |
| `backends` | [LocalRouteBackend](#localroutebackend)[] | Weighted backends this route forwards traffic to. |

## LocalAttachedTCPRoute

Shares these fields with [LocalAttachedRoute](#localattachedroute), described there: `name`, `namespace`, `ruleName`, `hostnames`.

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches this route to named TCP/TLS gateways or gateway listeners. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. If unset, the 'default' gateway will be used. |
| `policies` | [TCPFilterOrPolicy](#tcpfilterorpolicy) | TCP-level policies applied to traffic on this route. |
| `backends` | [LocalTCPRouteBackend](#localtcproutebackend)[] | Weighted backends this TCP route forwards traffic to. |

## LocalLLMConfig

| Field | Type | Description |
|---|---|---|
| `discovery` | [Discovery](#discovery) | Default: `"catalog"`. Controls wildcard expansion in the models endpoint. Defaults to the local catalog. |
| `pathPrefix` | string | Mounts the standard LLM endpoints under this path, for example /foo/v1/messages. Defaults to the root. A non-empty prefix must start with `/`. Trailing slashes are ignored. The prefix is removed before model routing. |
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches the LLM routes to named gateways. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. When omitted and a gateway named `default` exists, the LLM API routes attach to it unless `port` is set. |
| `port` | integer (uint16) | Defines the port to serve the LLM routes under. Deprecated; use `gateways` instead. |
| `tls` | [LocalTLSServerConfig](#localtlsserverconfig) | Defines the TLS settings to serve the LLM routes under when using `port`. Deprecated; use `gateways` instead. |
| `providers` | [LocalLLMProvider](#localllmprovider)[] | Defines reusable LLM provider defaults that models may reference. |
| `models` | [LocalLLMModels](#localllmmodels)[] | Defines the set of models that can be served by this gateway. The model name refers to the model in the users request that is matched; the model sent to the actual LLM can be overridden on a per-model basis. |
| `virtualModels` | [LocalLLMVirtualModel](#localllmvirtualmodel)[] | Defines a set of models that can be served from the gateway. The model name refers to the model in the users request that is matched. However, unlike the `models` field, virtual models will dynamically route to a specific model (configured in `models`) based on the configured logic. |
| `policies` | [LocalLLMPolicy](#localllmpolicy) | Defines policies for handling incoming requests, before a model is selected |

## LocalSimpleMcpConfig

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches the MCP routes to named gateways. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. When omitted and a gateway named `default` exists, the MCP routes attach to it unless port is set. |
| `port` | integer (uint16) | Defines the port to serve the LLM routes under. Deprecated; use `gateways` instead. |
| `targets` | [LocalMcpTarget](#localmcptarget)[] | MCP server targets to multiplex together. |
| `statefulMode` | [McpStatefulMode](#mcpstatefulmode) |  |
| `prefixMode` | [McpPrefixMode](#mcpprefixmode) | How to namespace tool names when multiplexing: `always` prefix with the target name, or only prefix when needed (`conditional`). |
| `failureMode` | [McpBackendFailureMode](#mcpbackendfailuremode) | Behavior when one or more MCP targets fail to initialize or fail during fanout. Defaults to `failClosed`. |
| `sseKeepAlive` | string | Interval at which SSE keep-alive comments are sent on long-lived MCP streams. Disabled when unset. Set this when a load balancer or API gateway sits in front of agentgateway and reaps connections that carry no traffic. |
| `dnsRebindingProtection` | boolean | Opt-in MCP DNS rebinding protection (Host/Origin must be localhost). Off by default; see https://github.com/agentgateway/agentgateway/issues/1855. |
| `server` | [McpServerOverrides](#mcpserveroverrides) | Overrides for the MCP `serverInfo` and gateway instructions reported to clients on `initialize`/`server/discover` when multiplexing multiple targets. Unset fields fall back to the normal defaults. |
| `policies` | [FilterOrPolicy](#filterorpolicy) | Policies applied to MCP requests. |
| `endpoints` | [LocalMcpEndpoint](#localmcpendpoint)[] | Serves MCP servers under their own paths. Endpoints inherit the top-level settings and `policies`; a policy set on an endpoint replaces the top-level policy of the same type, except `authorization` and `mcpAuthorization`, whose rules from both apply. The top-level `targets` are the targets of the `/mcp` endpoint, which also serves `/sse`; list an endpoint with path `/mcp` to give it its own settings or policies. Requires `gateways`. |

## LocalUIConfig

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches the UI and UI backend routes to named gateways. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. When omitted and a gateway named `default` exists, the UI routes attach to it. |
| `policies` | [LocalUIPolicy](#localuipolicy) | Defines route-level policies for the UI and required UI API routes. |
| `basePath` | string | The prefix a reverse proxy in front of the gateway strips before forwarding (e.g. `/agentgateway`). It is added to UI links, assets and login redirects. |

## RawDnsConfig

| Field | Type | Description |
|---|---|---|
| `lookupFamily` | [DnsLookupFamily](#dnslookupfamily) | Controls which IP address families the DNS resolver will query for upstream connections. Accepted values: All, Auto, V4Preferred, V4Only, V6Only. Defaults to Auto (IPv4-only when enableIpv6 is false, both when true). |
| `edns0` | boolean | Whether to enable EDNS0 (Extension Mechanisms for DNS) in the resolver. When `None`, the system-provided resolver setting is preserved. Can also be set via the `DNS_EDNS0` environment variable. |
| `maxTtl` | string | Maximum interval between DNS refreshes, regardless of the TTL returned by the server. Useful when upstream IPs change faster than their advertised TTL. Zero disables caching. |

## ModelCatalogSource

A source of model cost catalog data.

One of:

- object with `file`
- object with `inline`
- object with `inline`

| Field | Type | Description |
|---|---|---|
| `file` | string | Required. Path to a file on disk containing the model cost catalog. |
| `inline` | string | Required. Model cost catalog provided inline as a string. |
| `inline` | [Catalog](#catalog) | Required. Model cost catalog provided inline as structured data. |

## DatabaseConfig

Connection settings for a database.

| Field | Type | Description |
|---|---|---|
| `url` | string | Required. Connection URL for the database. A postgres:// or postgresql:// URL uses Postgres; any other value is treated as a SQLite database. |
| `maxConnections` | integer (uint32) | Maximum number of connections to open in this database's connection pool. Defaults to 5. When the request log and config stores have matching database settings, they share one pool with this limit. |

## RawStorageConfig

| Field | Type | Description |
|---|---|---|
| `mode` | [ConfigStoreMode](#configstoremode) | Default: `"file"`. |

## FileAccess

Restricts which resource files configuration API validation and xDS backend TLS may use.

The longest matching prefix wins. A tie goes to `deny`.

| Field | Type | Description |
|---|---|---|
| `allow` | string[] | Absolute path prefixes to allow. An empty list allows any path that passes the deny rules. |
| `deny` | string[] | Absolute path prefixes to deny alongside the default prefixes `/dev`, `/proc`, and `/sys`. |

## RawSpiffeConfig

| Field | Type | Description |
|---|---|---|
| `endpoint` | string | SPIFFE Workload API Endpoint (e.g. `unix:///run/spire/agent.sock`). |

## RawStandardAttributes

| Field | Type | Description |
|---|---|---|
| `user` | string | CEL expression used to populate the `agentgateway.user` request log attribute. |
| `group` | string | CEL expression used to populate the `agentgateway.group` request log attribute. |
| `session` | string | CEL expression identifying the session a request belongs to, exposed to CEL as `request.agent.session`. If unset, or if the expression fails, the session is detected from well-known agent headers such as `x-claude-code-session-id`. Return `null` to mark the request as having no session. |

## HistogramMode

One of:

- `"classic"`: Collect classic histogram buckets only.
- `"native"`: Collect native histogram buckets only.
- `"both"`: Collect both classic and native histogram buckets.

## RawSession

| Field | Type | Description |
|---|---|---|
| `key` | string | Required. The AES-256-GCM session protection key to be used for session tokens. If not set, a key is generated when the config file or database is writable. Set to `disabled` to leave sessions unencrypted. For example, generated via `openssl rand -hex 32`. |

## RawMcpConfig

| Field | Type | Description |
|---|---|---|
| `sessionTtl` | string | Time to live for MCP sessions before they are closed automatically. Defaults to 30 minutes. |

## StringOrInt

Type: string \| integer

## RawTracing

| Field | Type | Description |
|---|---|---|
| `otlpEndpoint` | string | OTLP collector endpoint URL for exporting traces. |
| `headers` | map&lt;string, string&gt; | HTTP headers to include on OTLP trace exports, such as authentication headers. |
| `otlpProtocol` | [Protocol](#protocol) | Default: `"grpc"`. OTLP transport protocol: `grpc` or `http`. |
| `fields` | [RawLoggingFields](#rawloggingfields) | Custom fields to add to or remove from trace spans. |
| `randomSampling` | [StringBoolFloat](#stringboolfloat) | Expression to determine the amount of *random sampling*. Random sampling will initiate a new trace span if the incoming request does not have a trace already. This should evaluate to either a float between 0.0-1.0 (0-100%) or true/false. This defaults to 'false'. |
| `clientSampling` | [StringBoolFloat](#stringboolfloat) | Expression to determine the amount of *client sampling*. Client sampling determines whether to initiate a new trace span if the incoming request does have a trace already. This should evaluate to either a float between 0.0-1.0 (0-100%) or true/false. This defaults to 'true'. |
| `path` | string | OTLP path. Default is /v1/traces |

## RawLogging

| Field | Type | Description |
|---|---|---|
| `filter` | string | CEL expression that selects which requests are logged. |
| `fields` | [RawLoggingFields](#rawloggingfields) | Custom fields to add to or remove from log entries. |
| `level` | [RawLoggingLevel](#rawlogginglevel) | Log level: a single level (e.g. `info`), a comma-separated string of per-module levels (e.g. `info,agent_core=trace`), or a list of per-module levels (e.g. `[info, agent_core=trace]`). |
| `format` | [LoggingFormat](#loggingformat) | Log output format: `text` or `json`. |
| `database` | [RawLoggingDatabase](#rawloggingdatabase) | Request log database. When omitted (or null), request logs are stored in `config.database` if it is set. Set `enabled: false` to turn off request log storage. |

## RawMetrics

| Field | Type | Description |
|---|---|---|
| `remove` | string[] | Metric names to exclude from collection. |
| `fields` | [RawMetricFields](#rawmetricfields) | Custom fields to add to all metrics. Values are not bounded; each distinct value creates a new time series. |

## BackendConfig

| Field | Type | Description |
|---|---|---|
| `keepalives` | [KeepaliveConfig](#keepaliveconfig) | Default: `{"enabled": true, "time": "3m0s", "interval": "3m0s", "retries": 9}`. TCP keepalive configuration for upstream connections. |
| `connectTimeout` | string | Default: `"11s"`. Maximum time to wait when establishing a connection to an upstream. Defaults to 11 seconds. |
| `poolIdleTimeout` | string | Default: `"1m30s"`. The maximum duration to keep an idle connection alive. |
| `poolMaxSize` | integer (uint) | The maximum number of connections allowed in the pool, per hostname. If set, this will limit the total number of connections kept alive to any given host. Note: excess connections will still be created, they will just not remain idle. If unset, there is no limit |
| `h2KeepaliveInterval` | string | Default: `"0s"`. Interval between HTTP/2 PING frames sent to upstream connections for liveness detection. PINGs are sent even on idle connections to proactively evict dead connections from the pool. Disabled by default ("0s"). Note: many gRPC servers enforce a minimum ping interval and will reject connections that ping more frequently. |
| `h2KeepaliveTimeout` | string | Default: `"5s"`. Timeout waiting for a PING ACK before considering the connection dead and closing it. Only applies when h2_keepalive_interval is set. Defaults to 5s. |
| `allowDynamicLoopback` | boolean | Default: `false`. Allow dynamic backends to connect to loopback and link-local addresses (such as cloud metadata servers). Disabled by default, as this lets requests reach services local to the gateway. |

## CalloutConfig

| Field | Type | Description |
|---|---|---|
| `tunnel` | [CalloutTunnel](#callouttunnel) | HTTP proxy to tunnel callouts through. If unset, the `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, and `NO_PROXY` environment variables are used. Callouts to backends with their own tunnel policy, Kubernetes services, and loopback or link-local addresses (such as cloud metadata servers) are sent directly. |

## RawHBONE

| Field | Type | Description |
|---|---|---|
| `windowSize` | integer (uint32) | HTTP/2 per-stream flow-control window size in bytes. Defaults to 4 MiB. |
| `connectionWindowSize` | integer (uint32) | HTTP/2 connection-level flow-control window size in bytes. Defaults to 16 MiB. |
| `frameSize` | integer (uint32) | HTTP/2 maximum frame size in bytes. Defaults to 1 MiB. |
| `poolMaxStreamsPerConn` | integer (uint16) | Maximum concurrent streams per pooled connection. Defaults to 100. |
| `poolUnusedReleaseTimeout` | string | Duration after which unused pooled connections are released. |

## LocalBindProtocol

One of:

- `"HTTP"` \| `"TLS"` \| `"TCP"`
- `"AUTO"`: EXPERIMENTAL: Detects TLS, plaintext HTTP, or opaque TCP from the first bytes of each connection and chooses the appropriate listener. Use an explicit protocol whenever possible. AUTO requires client-first opaque protocols that look like a TLS or HTTP request.

## LocalListener

| Field | Type | Description |
|---|---|---|
| `name` | string | Name identifying this listener, referenced by `gateways: gateway-name/listener-name`. |
| `namespace` | string | Namespace scoping this listener. |
| `hostname` | string | Can be a wildcard |
| `protocol` | [LocalListenerProtocol](#locallistenerprotocol) | Protocol this listener accepts: HTTP, HTTPS, TCP, TLS, or HBONE. |
| `tls` | [LocalTLSServerConfig](#localtlsserverconfig) | TLS configuration, used with the HTTPS and TLS protocols. |
| `routes` | [LocalRoute](#localroute)[] | HTTP routes attached directly to this listener. |
| `tcpRoutes` | [LocalTCPRoute](#localtcproute)[] | TCP routes attached directly to this listener. |
| `policies` | [LocalGatewayPolicy](#localgatewaypolicy) | Gateway-level policies applied to all traffic on this listener. |

## TunnelProtocol

Type: `"direct"` \| `"hboneWaypoint"` \| `"hboneGateway"` \| `"proxy"` \| `"connect"`

## BindMode

One of:

- `"standard"`: Open a listener socket on the bind's address (the normal behavior).
- `"internal"`: Do not open a socket. The bind is registered for routing only and is reachable via in-process re-entry (e.g. another listener redirecting CONNECT traffic to it).

## FrontendHTTP

| Field | Type | Description |
|---|---|---|
| `maxBufferSize` | integer (uint) | Maximum request or response body size buffered by the frontend. Defaults to 2 MiB, or 32 MiB once the request enters LLM processing. |
| `http1MaxHeaders` | integer (uint) | Maximum number of headers allowed in an HTTP/1 request. Changing this value causes a performance degradation, even when set lower than the default of 100. |
| `http1IdleTimeout` | string | Default: `"10m0s"`. How long an idle HTTP/1 connection may stay open. |
| `http1HeaderCase` | [HTTPHeaderCase](#httpheadercase) | Default: `"lowercase"`. Header casing behavior for HTTP/1 responses. |
| `http2WindowSize` | integer (uint32) | HTTP/2 stream flow-control window size. |
| `http2ConnectionWindowSize` | integer (uint32) | HTTP/2 connection flow-control window size. |
| `http2FrameSize` | integer (uint32) | Maximum HTTP/2 frame size. |
| `http2MaxHeaderSize` | integer (uint32) | Maximum size of HTTP/2 request headers. |
| `http2KeepaliveInterval` | string | Interval between HTTP/2 keepalive pings. |
| `http2KeepaliveTimeout` | string | Time to wait for an HTTP/2 keepalive ping response. |
| `maxConnectionDuration` | string | Maximum time a connection may stay open. After this duration, the connection is gracefully closed after the current in-flight request completes. Useful for even traffic distribution behind load balancers during scaling events. |
| `maxConcurrentRequests` | integer (uint32) | Maximum number of in-flight HTTP requests across this bind. This includes HTTP/1 requests and HTTP/2 streams. Requests over the limit are rejected immediately. |
| `normalize` | [PathNormalization](#pathnormalization)[] | Path normalization rules applied before route matching. The normalized path is used for routing, policies and the upstream request. Access logs keep the original path. |

## TLS

| Field | Type | Description |
|---|---|---|
| `handshakeTimeout` | string | Default: `"15s"`. Maximum time allowed to complete the downstream TLS handshake. |
| `alpn` | integer (uint8)[][] | ALPN protocols advertised to downstream clients. |
| `minVersion` | [TLSVersion](#tlsversion) | Minimum TLS version accepted from downstream clients. |
| `maxVersion` | [TLSVersion](#tlsversion) | Maximum TLS version accepted from downstream clients. |
| `cipherSuites` | string[] | Cipher suites allowed for downstream TLS. |
| `keyExchangeGroups` | string[] | Key exchange groups allowed for negotiating TLS. |

## FrontendTCP

| Field | Type | Description |
|---|---|---|
| `keepalives` | [KeepaliveConfig](#keepaliveconfig) | TCP keepalive settings for downstream connections. |
| `maxConnections` | integer (uint32) | Maximum number of active downstream connections on this bind. Connections over the limit are closed immediately. |

## NetworkAuthorization

CEL authorization rules for downstream network connections.

Same as [RuleSet](#ruleset).

## ExtAuthz

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `protocol` | [ExtAuthzProtocol](#extauthzprotocol) | Default: `{"grpc": {}}`. Protocol used to call the authorization service. Use gRPC unless the service only supports HTTP. |
| `failureMode` | [ExtAuthzFailureMode](#extauthzfailuremode) | Default: `"deny"`. Behavior when the authorization service is unavailable or returns an error. |
| `includeRequestHeaders` | [HeaderOrPseudo](#headerorpseudo)[] | Request headers to send to the authorization service. If unset, gRPC sends all request headers and HTTP sends only `Authorization`. |
| `includeRequestBody` | [BodyOptions](#bodyoptions) | Options for sending the request body to the authorization service. |
| `cache` | [CacheConfig](#cacheconfig) | Cache authorization results using CEL expressions as the cache key. Warning: the safety of this feature depends on the cache key accurately capturing the fields the server operates on. For example, if you return a different result based on header A but only cache header B, users may get incorrect cache hits. The TTL is evaluated after the authorization response has been applied to the request. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## EgressActorResolution

Validates an actor's identity before accepting a CONNECT tunnel.

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## Proxy

| Field | Type | Description |
|---|---|---|
| `version` | [ProxyVersion](#proxyversion) | Default: `"v2"`. PROXY protocol versions accepted from downstream clients. |
| `mode` | [ProxyMode](#proxymode) | Default: `"strict"`. Whether downstream connections must include a PROXY protocol header. |

## Connect

| Field | Type | Description |
|---|---|---|
| `mode` | [ConnectMode](#connectmode) | Required. How downstream HTTP CONNECT requests are handled. |

## LoggingPolicy

| Field | Type | Description |
|---|---|---|
| `preset` | [AccessLogPreset](#accesslogpreset) | Selects the built-in fields for stdout access logs. If unset, human-oriented legacy fields are used. |
| `filter` | [Expression](#expression) | CEL expression that decides whether a request is logged. |
| `add` | map&lt;string, string&gt; | Access log fields to add, computed from CEL expressions. |
| `remove` | string[] | Access log field names to remove. |
| `otlp` | [OtlpLoggingConfig](#otlploggingconfig) | OTLP log export settings. |
| `database` | [DatabaseLoggingConfig](#databaseloggingconfig) | Database-specific access log settings. |

## TracingConfig

Configuration for dynamic tracing policy

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `attributes` | [OrderedStringMap_Expression](#orderedstringmap_expression) | Span attributes to add, keyed by attribute name. |
| `resources` | [OrderedStringMap_Expression](#orderedstringmap_expression) | Resource attributes to add to the tracer provider (OTel `Resource`). This can be used to set things like `service.name` dynamically. |
| `remove` | string[] | Attribute keys to remove from the emitted span attributes. This is applied before `attributes` are evaluated/added, so it can be used to drop default attributes or avoid duplication. |
| `randomSampling` | [StringBoolFloat](#stringboolfloat) | Optional per-policy override for random sampling. If set, overrides global config for requests that use this frontend policy. |
| `clientSampling` | [StringBoolFloat](#stringboolfloat) | Optional per-policy override for client sampling. If set, overrides global config for requests that use this frontend policy. Only applies to requests arriving with a sampled `traceparent` (`-01`); use `parentNotSampled` for requests whose trace is not sampled. |
| `parentNotSampled` | [StringBoolFloat](#stringboolfloat) | Whether to trace a request that arrives with a `traceparent` whose sampled flag is unset (`-00`), meaning the client asked for it not to be traced. When this is `true` the request is traced anyway, and `-01` is sent upstream so downstream services trace it too. If unspecified, the client's choice is honored and the request is not traced. Only one of `randomSampling`, `clientSampling` and `parentNotSampled` applies to any given request; the incoming `traceparent` decides which. |
| `filter` | [Expression](#expression) | Optional CEL filter with KEEP semantics. When set, only requests for which the expression evaluates to `true` have their trace span(s) exported; all other spans are dropped. When unset, no filtering is applied (all sampled spans are exported). Composes after sampling (only sampled spans are evaluated). This matches `accessLog.filter` (keep-semantics): `true` keeps. Missing/errored fields evaluate to `false`, so on eval error the span is dropped (fail closed). |
| `path` | string | Default: `"/v1/traces"`. OTLP HTTP path used to export traces. |
| `protocol` | [TracingProtocol](#tracingprotocol) | Default: `"grpc"`. OTLP protocol used to export traces. Defaults to HTTP. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## ResourceName

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this resource. |
| `namespace` | string | Required. Namespace scoping this resource, used in fully qualified `namespace/name` references. |

## PolicyTarget

One of:

- object with `gateway`
- object with `route`
- object with `backend`
- object with `listenerSet`

| Field | Type | Description |
|---|---|---|
| `gateway` | [ListenerTarget](#listenertarget) | Required. |
| `route` | [RouteName](#routename) | Required. |
| `backend` | [BackendTarget](#backendtarget) | Required. |
| `listenerSet` | [ListenerSetTarget](#listenersettarget) | Required. |

## PolicyPhase

Type: `"route"` \| `"gateway"`

## FilterOrPolicy

| Field | Type | Description |
|---|---|---|
| `requestHeaderModifier` | [HeaderModifier](#headermodifier) | Modify request headers before forwarding. |
| `responseHeaderModifier` | [HeaderModifier](#headermodifier) | Modify response headers before returning to the client. |
| `requestRedirect` | [RequestRedirect](#requestredirect) | Return a redirect response instead of forwarding the request. |
| `urlRewrite` | [UrlRewrite](#urlrewrite) | Rewrite the request path or authority before forwarding. |
| `requestMirror` | [RequestMirror](#requestmirror) | Send a copy of matching requests to another backend. |
| `directResponse` | [LocalExplicitOrConditional_DirectResponse](#localexplicitorconditional_directresponse) | Return a configured response instead of forwarding the request. |
| `cors` | [CorsSerde](#corsserde) | Handle CORS preflight requests and append configured CORS headers to applicable requests. |
| `mcpAuthorization` | [McpAuthorization](#mcpauthorization) | Authorization rules for MCP requests. |
| `mcpGuardrails` | [McpGuardrails](#mcpguardrails) | Remote and in-process CEL policy processors for MCP requests and responses. |
| `authorization` | [Authorization](#authorization) | Authorization rules for incoming HTTP requests. |
| `mcpAuthentication` | [LocalMcpAuthentication](#localmcpauthentication) | Authenticate MCP clients. |
| `a2a` | [A2aPolicy](#a2apolicy) | Mark this traffic as A2A to enable A2A processing and telemetry. |
| `ai` | [Policy](#policy) | Mark this as LLM traffic to enable LLM processing. |
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | TLS settings used when connecting to the backend. |
| `backendTunnel` | [Tunnel](#tunnel) | Tunnel settings used when connecting to the backend. |
| `backendAuth` | [BackendAuthCompat](#backendauthcompat) | Authentication credentials sent to the backend. |
| `localRateLimit` | [LocalRateLimitPolicy](#localratelimitpolicy) | Local rate limits for incoming requests. Each gateway instance enforces its own limit. For a shared limit across instances, configure a remote rate limit service. |
| `remoteRateLimit` | [LocalExplicitOrConditional_RemoteRateLimit](#localexplicitorconditional_remoteratelimit) | Remote rate limit checks for incoming requests. |
| `jwtAuth` | [LocalJwtConfig](#localjwtconfig) | Authenticate incoming requests with JWT bearer tokens. |
| `oidc` | [LocalOidcConfig](#localoidcconfig) | Authenticate browser requests with OIDC authorization code flow. |
| `basicAuth` | [LocalBasicAuth](#localbasicauth) | Authenticate incoming requests with Basic Auth credentials from an htpasswd user database. |
| `apiKey` | [LocalAPIKeys](#localapikeys) | Authenticate incoming requests with API keys. |
| `extAuthz` | [LocalExplicitOrConditional_ExtAuthz](#localexplicitorconditional_extauthz) | Authorize incoming requests by calling an external authorization service. |
| `extProc` | [LocalExplicitOrConditional_ExtProc](#localexplicitorconditional_extproc) | Send request and response data to an external processing service. |
| `substrateIngress` | [SubstrateIngress](#substrateingress) | Resolve Substrate actor hostnames for dynamic route backends on ingress. |
| `substrateEgress` | [SubstrateEgress](#substrateegress) | Enforce the CONNECT-pinned effective Substrate egress policy. |
| `transformations` | [LocalExplicitOrConditional_LocalTransformationConfig](#localexplicitorconditional_localtransformationconfig) | Modify request and response headers, bodies, or metadata. |
| `csrf` | [Csrf](#csrf) | Handle CSRF protection by validating request origins against configured allowed origins. |
| `buffer` | [Buffer](#buffer) | Buffer request and response bodies. |
| `compression` | [Compression](#compression) | Compress responses and decompress request bodies. |
| `timeout` | [TimeoutPolicy](#timeoutpolicy) | Set request timeout limits. |
| `retry` | [RetryPolicy](#retrypolicy) | Retry matching failed upstream requests. |
| `delay` | [DelayPolicy](#delaypolicy) | Inject artificial latency before forwarding requests. |

## LocalBackendPolicies

| Field | Type | Description |
|---|---|---|
| `requestHeaderModifier` | [HeaderModifier](#headermodifier) | Modify request headers before forwarding to this backend. |
| `transformations` | [LocalTransformationConfig](#localtransformationconfig) | Modify request and response data for this backend. |
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | TLS settings used when connecting to this backend. |
| `backendAuth` | [BackendAuthCompat](#backendauthcompat) | Authentication credentials sent to this backend. |
| `http` | [HTTP](#http) | HTTP protocol settings for this backend. |
| `tcp` | [TCP](#tcp) | TCP protocol settings for this backend. |
| `backendTunnel` | [Tunnel](#tunnel) | Tunnel settings used when connecting to this backend. |
| `responseHeaderModifier` | [HeaderModifier](#headermodifier) | Modify response headers returned from this backend. |
| `requestRedirect` | [RequestRedirect](#requestredirect) | Return a redirect response instead of forwarding to this backend. |
| `health` | [LocalHealthPolicy](#localhealthpolicy) | Detect unhealthy backend responses and temporarily remove unhealthy endpoints. |
| `extAuthz` | [ExtAuthz](#extauthz) | Authorize incoming requests by calling an external authorization service after this backend is selected. |
| `authorization` | [Authorization](#authorization) | Authorize incoming requests after this backend is selected. |
| `mcpAuthorization` | [McpAuthorization](#mcpauthorization) | Authorization rules for MCP requests. |
| `mcpGuardrails` | [McpGuardrails](#mcpguardrails) | Remote and in-process CEL policy processors for MCP requests and responses. |
| `a2a` | [A2aPolicy](#a2apolicy) | Mark this traffic as A2A to enable A2A processing and telemetry. |
| `inferenceRouting` | [InferenceRouting](#inferencerouting) | Route requests through an endpoint picker before forwarding to this backend. |
| `sessionAffinity` | [SessionAffinityPolicy](#sessionaffinitypolicy) | Apply best-effort session affinity using a request value selected by a CEL expression. Requests with the same value are consistently load balanced to the same healthy service endpoint or AI provider, but may be remapped when the available backends change. |
| `ai` | [Policy](#policy) | Mark this as LLM traffic to enable LLM processing. |

## Expression

Type: string

## InternalBackend

Selects how an internal backend maps proxy requests to the admin API.

One of:

- `"forward"`: Forward the request to the admin API using the request's current path and query.
- string: Rewrite all requests to this admin API path, preserving the original query string.

## LocalMcpBackend

Shares these fields with [LocalSimpleMcpConfig](#localsimplemcpconfig), described there: `targets`, `statefulMode`, `prefixMode`, `failureMode`, `sseKeepAlive`, `dnsRebindingProtection`, `server`.

## LocalAIBackend

One of:

- [LocalNamedAIProvider](#localnamedaiprovider)
- object with `groups`

| Field | Type | Description |
|---|---|---|
| `groups` | [LocalAIProviders](#localaiproviders)[] | Required. |

## LocalAwsBackend

One of:

- object with `agentCore`

| Field | Type | Description |
|---|---|---|
| `agentCore` | [LocalAgentCoreBackend](#localagentcorebackend) | Required. |

## LocalRoute

Shares these fields with [LocalAttachedRoute](#localattachedroute), described there: `name`, `namespace`, `ruleName`, `hostnames`, `matches`, `policies`, `backends`.

## LocalGatewayProtocol

Type: `"HTTP"` \| `"HTTPS"` \| `"TCP"` \| `"TLS"`

## LocalGatewayListener

Shares these fields with [LocalGateway](#localgateway), described there: `oidc`, `jwtAuth`, `authorization`, `extAuthz`, `extProc`, `cors`, `transformations`, `basicAuth`, `apiKey`.

| Field | Type | Description |
|---|---|---|
| `name` | string | Identifies this listener for gateway references like `gateways: gateway-name/listener-name`. |
| `hostname` | string | Hostname defines what hostnames are served under this listener. Can be a wildcard. This allows serving multiple domains with different TLS configurations. If unset, all domains will be served (implicit wildcard). |
| `protocol` | [LocalGatewayProtocol](#localgatewayprotocol) | Controls whether this listener accepts HTTP/HTTPS routes or TCP/TLS routes. When omitted, listeners default to HTTP, or HTTPS when tls is set. |
| `tls` | [LocalTLSServerConfig](#localtlsserverconfig) | Enables HTTPS for this listener. |

## LocalTLSServerConfig

| Field | Type | Description |
|---|---|---|
| `mode` | [LocalTLSServerMode](#localtlsservermode) | Default: `"static"`. Certificate source mode. Static mode uses cert/key as the leaf certificate; dynamic CA mode uses cert/key as a CA for on-demand SNI leaf certificate issuance. Unused when `spiffe` is set. |
| `cert` | string | Path to the TLS certificate file (leaf certificate, or CA certificate in dynamic CA mode). Required unless `spiffe` is set. |
| `key` | string | Path to the TLS private key file. |
| `root` | string | Path to a root CA certificate file used to validate client certificates (mTLS). Omit for one-way server TLS. Not used when `spiffe` is set. |
| `spiffe` | [LocalSpiffeConfig](#localspiffeconfig) | Source the serving identity from the SPIFFE Workload API. Mutually exclusive with `cert`/`key`/`root`. |
| `cipherSuites` | string[] | Optional cipher suite allowlist (order is preserved). |
| `minTLSVersion` | [TLSVersion](#tlsversion) | Minimum supported TLS version (only TLS 1.2 and 1.3 are supported). |
| `minTlsVersion` | [TLSVersion](#tlsversion) | Minimum supported TLS version (only TLS 1.2 and 1.3 are supported). |
| `maxTLSVersion` | [TLSVersion](#tlsversion) | Maximum supported TLS version (only TLS 1.2 and 1.3 are supported). |
| `maxTlsVersion` | [TLSVersion](#tlsversion) | Maximum supported TLS version (only TLS 1.2 and 1.3 are supported). |
| `keyExchangeGroups` | string[] | Key exchange groups allowed for negotiating TLS. |

## LocalOidcConfig

Browser-based OIDC authentication policy.

Explicit mode is still OIDC: it supplies provider metadata manually instead of using discovery.
Unauthenticated document navigations redirect to the provider login flow. Browser requests
positively identified as non-navigation requests return 401 so the caller can initiate a
document navigation.

Concurrent session refreshes are coalesced per gateway replica, with results reused for
30 seconds; temporary failures are cached for one second. With multiple replicas, configure
the provider's refresh-token reuse grace period (for example, Okta's rotation grace period)
to accommodate concurrent refreshes. A late rejection from another replica can otherwise
clear a newly rotated refresh cookie.

Session refresh requires the provider to return a new `id_token` in each refresh response.
Providers that omit it require the user to sign in again when the stored ID token expires.

| Field | Type | Description |
|---|---|---|
| `issuer` | string | Required. Issuer used for discovery and ID token validation. |
| `discovery` | [FileInlineOrRemote](#fileinlineorremote) | Optional discovery document override. If omitted, discovery uses `${issuer}/.well-known/openid-configuration`. |
| `authorizationEndpoint` | string | Authorization endpoint used to start the browser login flow. |
| `tokenEndpoint` | string | Token endpoint used to exchange the authorization code. |
| `tokenEndpointAuth` | [TokenEndpointAuth](#tokenendpointauth) | Token endpoint client authentication method for explicit provider configuration. Discovery mode derives this from provider metadata. Explicit mode defaults to `clientSecretBasic` when omitted. |
| `jwks` | [FileInlineOrRemote](#fileinlineorremote) | JWKS source used to validate returned ID tokens. |
| `clientId` | string | Required. OAuth2 client identifier used for authorization and token exchange. |
| `clientSecret` | string | Required. OAuth2 client secret used for token exchange. |
| `redirectURI` | string | Required. Absolute callback URI handled by the gateway. Unauthenticated document navigations are redirected back through this login flow. |
| `scopes` | string[] | Additional OAuth2 scopes to request. `openid` is always included. Add `offline_access` when the provider requires it to issue a refresh token; returned refresh tokens are used automatically. |
| `sessionTtl` | string | Lifetime of the browser session cookie. Defaults to 7 days. The effective expiry is capped at the ID token's `exp`. |
| `login` | [OidcLogin](#oidclogin) | Optional explicit login endpoint and pre-login redirect. Omit for automatic OAuth login. |
| `logout` | [OidcLogout](#oidclogout) | Optional logout endpoint. Independent of login; omit to disable the logout endpoint. |
| `credentials` | [OidcCredentials](#oidccredentials) | Credentials accepted for authentication. Defaults to `session`, or `sessionOrBearer` for `ui.policies.oidc`. |

## LocalJwtConfig

One of:

- object with `mode`, `location`, `preserveToken`, `providers`: Validate JWTs against one or more trusted token issuers.
- object with `mode`, `location`, `preserveToken`, `issuer`, `audiences`, `jwks`, `jwtValidationOptions`: Validate JWTs against a single trusted token issuer.

| Field | Type | Description |
|---|---|---|
| `mode` | [Mode](#mode) | Default: `"optional"`. Controls whether requests must include a JWT and how validation failures are handled. |
| `location` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the JWT from in incoming requests. |
| `preserveToken` | boolean | Default: `false`. Keep a successfully validated JWT in its original location. |
| `providers` | [ProviderConfig](#providerconfig)[] | Required. Trusted issuers and their signing keys. |
| `mode` | [Mode](#mode) | Default: `"optional"`. Controls whether requests must include a JWT and how validation failures are handled. |
| `location` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the JWT from in incoming requests. |
| `preserveToken` | boolean | Default: `false`. Keep a successfully validated JWT in its original location. |
| `issuer` | string | Required. Expected token issuer. The JWT `iss` claim is required and must match. |
| `audiences` | string[] | Accepted token audiences. A non-empty list requires a matching JWT `aud` claim. |
| `jwks` | [FileInlineOrRemote](#fileinlineorremote) | Required. JSON Web Key Set used to verify token signatures. Can be inline, from a file, or fetched remotely. |
| `jwtValidationOptions` | [JWTValidationOptions](#jwtvalidationoptions) | Claim requirements to enforce after the token signature is verified. |

## Authorization

Same as [RuleSet](#ruleset).

## LocalExplicitOrConditional_ExtAuthz

One of:

- [LocalConditionalPolicies_ExtAuthz](#localconditionalpolicies_extauthz)
- [ExtAuthz](#extauthz)

## LocalExplicitOrConditional_ExtProc

One of:

- [LocalConditionalPolicies_ExtProc](#localconditionalpolicies_extproc)
- [ExtProc](#extproc)

## CorsSerde

| Field | Type | Description |
|---|---|---|
| `allowCredentials` | boolean | Default: `false`. Add `Access-Control-Allow-Credentials: true` on allowed CORS responses. |
| `allowHeaders` | string[] | Values to return in `Access-Control-Allow-Headers` for allowed preflight requests. |
| `allowMethods` | string[] | Values to return in `Access-Control-Allow-Methods` for allowed preflight requests. |
| `allowOrigins` | string[] | Request origins that receive CORS response headers. Use `*` to match any origin. |
| `exposeHeaders` | string[] | Values to return in `Access-Control-Expose-Headers` for allowed CORS responses. |
| `maxAge` | string | Value to return in `Access-Control-Max-Age` for allowed preflight requests. |

## LocalExplicitOrConditional_LocalTransformationConfig

One of:

- [LocalConditionalPolicies_LocalTransformationConfig](#localconditionalpolicies_localtransformationconfig)
- [LocalTransformationConfig](#localtransformationconfig)

## LocalBasicAuth

| Field | Type | Description |
|---|---|---|
| `htpasswd` | [FileOrInline](#fileorinline) | Required. User database in htpasswd format. Can be inline or loaded from a file. |
| `realm` | string | Realm shown in the `WWW-Authenticate` response header when credentials are missing or invalid. |
| `mode` | [BasicAuthMode](#basicauthmode) | Default: `"optional"`. Controls whether requests must include valid Basic Auth credentials. |
| `authorizationLocation` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Basic "}}`. Where to read the Basic Auth credentials from in incoming requests. |

## LocalAPIKeys

| Field | Type | Description |
|---|---|---|
| `keys` | [LocalAPIKey](#localapikey)[] | Required. API keys that are accepted by this policy. |
| `mode` | [APIKeyMode](#apikeymode) | Default: `"optional"`. Controls whether requests must include a valid API key. |
| `location` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the API key from in incoming requests. |

## LocalGatewayRefs

One of:

- string
- string[]

## RouteMatch

| Field | Type | Description |
|---|---|---|
| `headers` | [HeaderMatch](#headermatch)[] | HTTP headers that must match for this route to apply. |
| `path` | [PathMatch](#pathmatch) | Default: `{"pathPrefix": "/"}`. Path match rule (exact, prefix, or regex). Defaults to a "/" prefix match. |
| `method` | string | HTTP method that must match for this route to apply. |
| `query` | [QueryMatch](#querymatch)[] | Query parameters that must match for this route to apply. |

## LocalRouteBackend

| Field | Type | Description |
|---|---|---|
| `weight` | integer (uint) | Default: `1`. Relative weight for load balancing across backends. Defaults to 1. |
| `policies` | [LocalBackendPolicies](#localbackendpolicies) | Backend-level policies such as TLS, authentication, and transformations. |

One of:

- object with `service`: Route to a Service defined in the top-level `services` list.
- object with `backend`
- object with `host`: Hostname or IP address of the upstream to route to.
- object with `internal`: Route to the in-process admin service instead of a network upstream.
- object with `dynamic`
- object with `mcp`
- object with `ai`
- object with `aws`
- object with `routeGroup`
- object with `invalid`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `backend` | string | Required. |
| `host` | string | Required. |
| `internal` | [InternalBackend](#internalbackend) | Required. |
| `dynamic` | object | Required. |
| `dynamic.target` | [Expression](#expression) | CEL expression evaluated against the request to compute the dial target (e.g. `extproc.workerPodIp + ":" + string(extproc.workerPodPort)` to read dynamic metadata an extProc policy already set). Must evaluate to a `host:port` string. The expression and any policy that supplies its dynamic metadata are trusted to select the dial target. If unset, the target is read from the request's own :authority/URI, as today. |
| `mcp` | [LocalMcpBackend](#localmcpbackend) | Required. |
| `ai` | [LocalAIBackend](#localaibackend) | Required. |
| `aws` | [LocalAwsBackend](#localawsbackend) | Required. |
| `routeGroup` | string | Required. |
| `invalid` | null |  |

## TCPFilterOrPolicy

| Field | Type | Description |
|---|---|---|
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | TLS configuration for connections to the TCP route's backend. |

## LocalTCPRouteBackend

| Field | Type | Description |
|---|---|---|
| `weight` | integer (uint) | Default: `1`. Relative weight for load balancing across TCP backends. Defaults to 1. |
| `policies` | [LocalTCPBackendPolicies](#localtcpbackendpolicies) | Backend-level policies for TCP backends, such as TLS, authentication, and tunneling. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `dynamic`: Resolve the dial target from downstream TLS SNI and the original destination port.
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. |
| `dynamic` | object | Required. |
| `dynamic.target` | [Expression](#expression) | CEL expression evaluated against TCP connection context to compute a `host:port` dial target. Available fields include `source.*` and `destination.*`; for TLS, `destination.hostname` is the sniffed SNI. |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## Discovery

One of:

- `"catalog"`: Expand wildcard model names using the local model catalog.
- `"disabled"`: List configured model names without expanding wildcards.

## LocalLLMProvider

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Referenced from llm.models[].provider.reference. |
| `params` | [LocalLLMParams](#localllmparams) | Customizes parameters for outgoing requests that use this provider. |
| `provider` | [LocalModelAIProvider](#localmodelaiprovider) | Required. provider of the LLM we are connecting to. |
| `defaults` | [LocalLLMProviderDefaults](#localllmproviderdefaults) | Defines provider-level policy defaults. Model-level policy fields override these. |

## LocalLLMModels

| Field | Type | Description |
|---|---|---|
| `id` | string | A stable identity for this model config entry. The name field remains the model match pattern. |
| `name` | string | Required. The name of the model we are matching from a users request. If params.model is set, that will be used in the request to the LLM provider. If not, the incoming model is used. |
| `displayName` | string | An optional label shown in the UI in place of name. It does not affect matching. |
| `visibility` | [ModelVisibility](#modelvisibility) | Controls whether clients can request this model directly (rather than only via a `virtualModel`). |
| `params` | [LocalLLMParams](#localllmparams) | Customizes parameters for the outgoing request |
| `provider` | [LocalModelAIProvider](#localmodelaiprovider) | Required. provider of the LLM we are connecting too |
| `passthrough` | [LocalLLMPassthrough](#localllmpassthrough) | Controls how requests are handled. By default, requests will be parsed and translated as needed. With passthrough, they will be unmodified and optionally inspected (with `detect`). In this mode, requests must be sent in the native format of the provider. |
| `authorization` | [Authorization](#authorization) | Configures HTTP authorization rules for requests to this model. |
| `defaults` | object | Allows setting default values for the request. If these are not present in the request body, they will be set. To override even when set, use `overrides`. |
| `overrides` | object | Allows setting values for the request, overriding any existing values |
| `transformation` | map&lt;string, [Expression](#expression)&gt; | Allows setting values from CEL expressions for the request, overriding any existing values. This operates on fields of the LLM request payload; to modify the HTTP request (headers, metadata, etc), use `requestTransformation`. |
| `finalTransformation` | map&lt;string, [Expression](#expression)&gt; | final_transformation allows setting values from CEL expressions for the request, overriding any existing values. Occurs after conversion of the request to the provider format, allowing for provider-specific transformations. |
| `requestTransformation` | [LocalTransform](#localtransform) | Modifies the HTTP request to the LLM provider (headers, metadata, etc) using CEL expressions. Unlike `transformation`, which sets fields in the LLM request payload, this operates on the HTTP request itself. |
| `requestHeaders` | [HeaderModifier](#headermodifier) | Modifies headers in requests to the LLM provider. |
| `responseHeaders` | [HeaderModifier](#headermodifier) | Modifies headers in responses from the LLM provider. |
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | tls configures TLS when connecting to the LLM provider. |
| `tls` | [LocalBackendTLS](#localbackendtls) | Configures TLS when connecting to the LLM provider. |
| `auth` | [BackendAuthCompat](#backendauthcompat) | Configures authentication when connecting to the LLM provider. |
| `health` | [LocalHealthPolicy](#localhealthpolicy) | Configures outlier detection for this model backend. |
| `backendTunnel` | [Tunnel](#tunnel) | Configures tunneling when connecting to the LLM provider. |
| `guardrails` | [PromptGuard](#promptguard) | guardrails to apply to the request or response |
| `promptCaching` | [PromptCachingConfig](#promptcachingconfig) | Configures cache point insertion for supported LLM providers. |
| `matches` | [LLMRouteMatch](#llmroutematch)[] | Specifies the conditions under which this model should be used in addition to matching the model name. |

## LocalLLMVirtualModel

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. The public model name clients request. |
| `routing` | [LocalLLMVirtualModelRouting](#localllmvirtualmodelrouting) | Required. Selects an existing LLM model backend for each request. |

## LocalLLMPolicy

Shares these fields with [FilterOrPolicy](#filterorpolicy), described there: `oidc`, `jwtAuth`, `authorization`, `extAuthz`, `extProc`, `cors`, `transformations`, `basicAuth`, `apiKey`, `timeout`, `retry`.

| Field | Type | Description |
|---|---|---|
| `guardrails` | [PromptGuard](#promptguard) | Guardrails to apply to every configured model. |
| `localRateLimit` | [RateLimitSpec](#ratelimitspec)[] | Local rate limits for incoming requests. Each gateway instance enforces its own limit. For a shared limit across instances, configure a remote rate limit service. |
| `remoteRateLimit` | [RemoteRateLimit](#remoteratelimit) | Remote rate limit checks for incoming requests. |

## LocalMcpTarget

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this MCP target, used to prefix tool and resource names when multiplexing. |
| `condition` | [Expression](#expression) |  |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Transport policies for connecting to this target's backend. Not supported on stdio targets. MCP policies (mcpAuthorization, mcpGuardrails) apply to the full target set and belong on the route or `mcp.policies`. |

One of:

- object with `sse`: Connect to a remote MCP server over HTTP with Server-Sent Events (SSE) streaming.
- object with `mcp`
- object with `stdio`
- object with `openapi`: Expose the operations in an OpenAPI schema as MCP tools. A non-root path in `host` or `path` replaces the schema's server path.

| Field | Type | Description |
|---|---|---|
| `sse` | object | Required. |
| `(one of) sse.host` | string | Required. Hostname or URI of the MCP server, for example `https://example.com` or `example.com:443`. |
| `(one of) sse.host` | string | Required. Hostname or IP address of the MCP server. |
| `(one of) sse.port` | integer (uint16) | Required. Port on the MCP server to connect to. |
| `(one of) sse.path` | string | Required. Request path on the MCP server. |
| `(one of) sse.backend` | string | Required. |
| `(one of) sse.path` | string |  |
| `mcp` | object | Required. |
| `(one of) mcp.host` | string | Required. Hostname or URI of the MCP server, for example `https://example.com` or `example.com:443`. |
| `(one of) mcp.host` | string | Required. Hostname or IP address of the MCP server. |
| `(one of) mcp.port` | integer (uint16) | Required. Port on the MCP server to connect to. |
| `(one of) mcp.path` | string | Required. Request path on the MCP server. |
| `(one of) mcp.backend` | string | Required. |
| `(one of) mcp.path` | string |  |
| `stdio` | object | Required. |
| `stdio.cmd` | string | Required. |
| `stdio.args` | string[] |  |
| `stdio.env` | map&lt;string, string&gt; |  |
| `stdio.clear_env` | boolean |  |
| `openapi` | object | Required. |
| `openapi.schema` | [FileInlineOrRemote](#fileinlineorremote) | Required. |
| `(one of) openapi.host` | string | Required. Hostname or URI of the MCP server, for example `https://example.com` or `example.com:443`. |
| `(one of) openapi.host` | string | Required. Hostname or IP address of the MCP server. |
| `(one of) openapi.port` | integer (uint16) | Required. Port on the MCP server to connect to. |
| `(one of) openapi.path` | string | Required. Request path on the MCP server. |
| `(one of) openapi.backend` | string | Required. |
| `(one of) openapi.path` | string |  |

## McpStatefulMode

Whether to keep a persistent session across requests (Stateful) or create one per request (Stateless).

Type: `"stateless"` \| `"stateful"`

## McpPrefixMode

Controls how upstream tool/prompt names are exposed to clients.

One of:

- `"conditional"`: Prefix names with the target name only when there are multiple targets.
- `"always"`: Always prefix names, even with a single target.
- `"never"`: Never prefix names; with multiple targets, calls are routed by looking up which target serves the name. Requires names to be unique across targets.

## McpBackendFailureMode

One of:

- `"failClosed"`: Fail the entire session if any target fails to initialize or any upstream fails during a fanout. This is the default and matches current behavior.
- `"failOpen"`: Skip failed targets/upstreams and continue serving from healthy ones. If ALL targets fail, still return an error.

## McpServerOverrides

Overrides for the MCP `serverInfo` (`name`/`version`/`title`) and the gateway
instructions preamble, applied only when multiplexing multiple targets.

| Field | Type | Description |
|---|---|---|
| `name` | string | Overrides `serverInfo.name`. Must be set together with `version` — setting only one would otherwise mix an overridden name with agentgateway's own version, or vice versa. Defaults to `agentgateway` when unset. |
| `version` | string | Overrides `serverInfo.version`. Must be set together with `name`, for the same reason. Defaults to the build version when unset. |
| `title` | string | Overrides `serverInfo.title`. Unset by default. |
| `instructions` | string | Overrides the gateway preamble prepended to merged upstream instructions. Defaults to a generic gateway description when unset. |

## LocalMcpEndpoint

| Field | Type | Description |
|---|---|---|
| `path` | string | Required. path the endpoint is served under, for example `/eng/mcp`. Clients connect with Streamable HTTP. |
| `targets` | [LocalMcpTarget](#localmcptarget)[] | MCP server targets to multiplex together. |
| `statefulMode` | [McpStatefulMode](#mcpstatefulmode) |  |
| `prefixMode` | [McpPrefixMode](#mcpprefixmode) |  |
| `failureMode` | [McpBackendFailureMode](#mcpbackendfailuremode) |  |
| `sseKeepAlive` | string |  |
| `dnsRebindingProtection` | boolean |  |
| `server` | [McpServerOverrides](#mcpserveroverrides) |  |
| `policies` | [FilterOrPolicy](#filterorpolicy) | Policies applied to MCP requests for this endpoint, on top of the top-level `policies`. |

## LocalUIPolicy

Shares these fields with [FilterOrPolicy](#filterorpolicy), described there: `cors`, `oidc`, `jwtAuth`, `authorization`, `extAuthz`, `basicAuth`, `apiKey`, `csrf`.

## DnsLookupFamily

Controls which IP address families the DNS resolver will query for
upstream (backend) connections.

 Maps to hickory_resolver's `LookupIpStrategy` under the hood.

Can be set via the `DNS_LOOKUP_FAMILY` environment variable or the
`dns.lookupFamily` field in the config file.

See: <https://www.envoyproxy.io/docs/envoy/latest/api-v3/config/cluster/v3/cluster.proto#enum-config-cluster-v3-cluster-dnslookupfamily>

One of:

- `"All"`: Query for both A and AAAA records in parallel and use all results.
- `"Auto"`: Automatically choose based on the `enable_ipv6` setting. When IPv6 is enabled this behaves like `V4Preferred`; otherwise `V4Only`.
- `"V4Preferred"`: Query for both A and AAAA, but prefer IPv4 addresses when both are available.
- `"V4Only"`: Only query for A (IPv4) records.
- `"V6Only"`: Only query for AAAA (IPv6) records.

## Catalog

| Field | Type | Description |
|---|---|---|
| `metadata` | [CatalogMetadata](#catalogmetadata) | Identifies a generated base catalog and when its contents last changed. |
| `providers` | map&lt;string, [Provider](#provider)&gt; | Map of provider name to its supported models and pricing. |

## ConfigStoreMode

One of:

- `"file"`: Store all UI-managed configuration in the local config file.
- `"hybrid"`: Read a file baseline and store UI-managed overlay resources in the configured database.
- `"readOnly"`: Disallow write operations to the config from the UI

## Protocol

Type: `"grpc"` \| `"http"`

## RawLoggingFields

| Field | Type | Description |
|---|---|---|
| `remove` | string[] | Field names to remove from log entries. |
| `add` | map&lt;string, string&gt; | Map of field name to a CEL expression that computes the value to add to logs. |

## StringBoolFloat

Type: string \| number \| boolean

## RawLoggingLevel

One of:

- string
- string[]

## LoggingFormat

Type: `"text"` \| `"json"`

## RawLoggingDatabase

Request log database. Without a `url`, request logs are stored in `config.database`.

| Field | Type | Description |
|---|---|---|
| `enabled` | boolean | Store request logs in a database. When omitted, request logs are stored if either `url` or `config.database.url` is set, and otherwise not. When true, one of them is required. When false, no request log store is started, even if `config.database` is set. |
| `url` | string | Connection URL for the request log database. A postgres:// or postgresql:// URL uses Postgres; any other value is treated as a SQLite database. Defaults to `config.database`. |
| `maxConnections` | integer (uint32) | Maximum number of connections to open in this database's connection pool. Defaults to 5. Can only be set together with `url`. Without a `url`, the `config.database` pool and its limit are used. With a `url`, the pool is shared only when both `url` and `maxConnections` match `config.database`. |

Conditional fields: {"if": {"properties": {"enabled": {"const": false}}, "required": ["enabled"]}, "else": {"properties": {"url": {"pattern": "\\S"}, "maxConnections": {"minimum": 1}}, "if": {"properties": {"maxConnections": {"type": "integer"}}, "required": ["maxConnections"]}, "then": {"properties": {"url": {"type": "string"}}, "required": ["url"]}}}

## RawMetricFields

| Field | Type | Description |
|---|---|---|
| `add` | map&lt;string, string&gt; | Map of field name to a CEL expression that computes the value to add to metrics. |

## KeepaliveConfig

| Field | Type | Description |
|---|---|---|
| `enabled` | boolean | Default: `true`. Enable TCP keepalive probes on backend connections. Defaults to true. |
| `time` | string | Default: `"3m0s"`. Idle time before the first keepalive probe is sent. |
| `interval` | string | Default: `"3m0s"`. Time between successive keepalive probes. |
| `retries` | integer (uint32) | Default: `9`. Number of unacknowledged probes before the connection is considered dead. |

## CalloutTunnel

| Field | Type | Description |
|---|---|---|
| `url` | string | Required. URL of the proxy, for example `http://proxy.example.com:3128`. |
| `noProxy` | string[] | Destinations that bypass the proxy, using `NO_PROXY` syntax: hostnames (matching subdomains), IP addresses, CIDRs, or `*`. |

## LocalListenerProtocol

Type: `"HTTP"` \| `"HTTPS"` \| `"TLS"` \| `"TCP"` \| `"HBONE"`

## LocalTCPRoute

Shares these fields with [LocalAttachedRoute](#localattachedroute), described there: `name`, `namespace`, `ruleName`, `hostnames`.

| Field | Type | Description |
|---|---|---|
| `policies` | [TCPFilterOrPolicy](#tcpfilterorpolicy) | TCP-level policies applied to traffic on this route. |
| `backends` | [LocalTCPRouteBackend](#localtcproutebackend)[] | Weighted backends this TCP route forwards traffic to. |

## LocalGatewayPolicy

Shares these fields with [LocalGateway](#localgateway), described there: `oidc`, `jwtAuth`, `authorization`, `extAuthz`, `extProc`, `cors`, `transformations`, `basicAuth`, `apiKey`.

## HTTPHeaderCase

One of:

- `"lowercase"`: Encode HTTP/1 header names in lowercase.
- `"preserve"`: Preserve original HTTP/1 request header casing when encoding responses on the same connection.

## PathNormalization

A request path normalization rule. Rules are applied in a fixed order regardless of how they are
listed: `DecodeUnreserved`, `RejectEscapedSlash`, `UnescapeSlash`, `MergeSlash`, `DotSegment`.
Whenever percent-encoding is inspected, malformed escapes and `%00` are rejected.

One of:

- `"mergeSlash"`: Collapse repeated slashes into one. `\` is treated as `/`
- `"dotSegment"`: Resolve `.` and `..` segments (RFC 3986 section 5.2.4). `%2E` is treated as `.`, `\` as `/`, and parameters on dot segments (`..;x`) are ignored
- `"decodeUnreserved"`: Decode percent-encoded unreserved characters (`A-Z a-z 0-9 - . _ ~`)
- `"rejectEscapedSlash"`: Reject requests whose path contains `%2F` or `%5C`
- `"unescapeSlash"`: Decode `%2F` and `%5C` into `/`. Mutually exclusive with `RejectEscapedSlash`

## TLSVersion

Type: `"TLS_V1_0"` \| `"TLS_V1_1"` \| `"TLS_V1_2"` \| `"TLS_V1_3"`

## RuleSet

| Field | Type | Description |
|---|---|---|
| `rules` | [RuleSerde](#ruleserde)[] | Required. CEL authorization rules to evaluate for a request. |

## SimpleLocalBackendPolicies

Shares these fields with [LocalBackendPolicies](#localbackendpolicies), described there: `requestHeaderModifier`, `transformations`, `backendTLS`, `backendAuth`, `http`, `tcp`, `backendTunnel`.

## ExtAuthzProtocol

One of:

- object with `grpc`: Call the authorization service using the gRPC authorization protocol.
- object with `http`: Call the authorization service using HTTP.

| Field | Type | Description |
|---|---|---|
| `grpc` | object | Required. |
| `grpc.context` | map&lt;string, string&gt; | Static context values to send to the authorization service. Maps to the `context_extensions` field in the request. |
| `grpc.metadata` | map&lt;string, [Expression](#expression)&gt; | Metadata values to send to the authorization service, computed from CEL expressions. Maps to the `metadata_context.filter_metadata` field in the request. If unset, `envoy.filters.http.jwt_authn` is set when JWT auth is also used, for compatibility. |
| `http` | object | Required. |
| `http.path` | [Expression](#expression) | CEL expression that computes the authorization request path. |
| `http.redirect` | [Expression](#expression) | CEL expression that computes a redirect URL when authorization fails. When the authorization service returns unauthorized, this redirects instead of returning the error directly. |
| `http.body` | [Expression](#expression) | CEL expression that computes the authorization request body. Strings and bytes are used directly; other values are JSON-encoded. If set, this replaces forwarding the incoming request body. |
| `http.includeResponseHeaders` | string[] | Authorization response headers to copy into the backend request. |
| `http.addRequestHeaders` | map&lt;string, [Expression](#expression)&gt; | Headers to add to the authorization request using CEL expressions. Empty means all headers. |
| `http.metadata` | map&lt;string, [Expression](#expression)&gt; | Metadata values to expose under the `extauthz` variable after authorization. |

## ExtAuthzFailureMode

One of:

- `"allow"`: Allow the request when the authorization service cannot make a decision.
- `"deny"`: Deny the request when the authorization service cannot make a decision.
- object with `denyWithStatus`: Deny the request with the configured HTTP status code.

| Field | Type | Description |
|---|---|---|
| `denyWithStatus` | integer (uint16) | Required. |

## HeaderOrPseudo

Type: string

## BodyOptions

| Field | Type | Description |
|---|---|---|
| `maxRequestBytes` | integer (uint32) | Default: `8192`. Maximum request body size to send to the authorization service. Defaults to 8192 bytes. |
| `allowPartialMessage` | boolean | Default: `false`. Whether to send a partial body when the request exceeds `maxRequestBytes`. |
| `packAsBytes` | boolean | Default: `false`. Whether to send the body as raw bytes for gRPC authorization checks. |

## CacheConfig

| Field | Type | Description |
|---|---|---|
| `key` | [Expression](#expression)[] | Required. CEL expressions that make up the cache key. Empty keys are accepted, but do not produce cache hits. |
| `ttl` | [Expression](#expression) | Required. CEL expression that returns how long cached results are reused. Must return either a duration or timestamp. |
| `maxEntries` | integer (uint) | Default: `10000`. Maximum number of results to keep in the cache. |

## NamespacedHostname

Type: string

## ProxyVersion

One of:

- `"v1"`: Accept PROXY protocol v1.
- `"v2"`: Accept PROXY protocol v2.
- `"all"`: Accept PROXY protocol v1 or v2.

## ProxyMode

One of:

- `"strict"`: Require a PROXY protocol header on each connection.
- `"optional"`: Accept connections with or without a PROXY protocol header.

## ConnectMode

One of:

- `"deny"`: Reject HTTP CONNECT requests.
- `"route"`: Route HTTP CONNECT requests through normal route matching.
- `"tunnel"`: Treat HTTP CONNECT requests as tunnels.

## AccessLogPreset

One of:

- `"otel"`: Use the OTel-aligned built-in HTTP field set for stdout access logs.

## OtlpLoggingConfig

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `filter` | [Expression](#expression) | CEL expression that decides whether a request is exported over OTLP. |
| `fields` | [AccessLogFields](#accesslogfields) | OTLP-specific access log fields. If unset, the parent access log fields are used. |
| `protocol` | [TracingProtocol](#tracingprotocol) | Default: `"grpc"`. OTLP protocol used to export logs. |
| `path` | string | OTLP HTTP path used to export logs. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## DatabaseLoggingConfig

| Field | Type | Description |
|---|---|---|
| `llm` | [DatabaseLlmMode](#databasellmmode) | LLM detail stored in the database. `metadata` stores request metadata, usage, timing, and cost without prompt or completion content in the dedicated payload table. `full` additionally captures and stores prompt and completion content there. When omitted, legacy behavior is preserved: content captured by CEL expressions is also stored in the payload. |
| `add` | map&lt;string, string&gt; | Database-only fields to add, computed from CEL expressions. |

## OrderedStringMap_Expression

Type: map&lt;string, [Expression](#expression)&gt;

## TracingProtocol

One of:

- `"grpc"`: Export over OTLP/gRPC.
- `"http"`: Export over OTLP/HTTP.

## ListenerTarget

| Field | Type | Description |
|---|---|---|
| `gatewayName` | string | Required. Name of the gateway this target references. |
| `gatewayNamespace` | string | Required. Namespace of the gateway this target references. |
| `listenerName` | string | Specific listener within the gateway; if unset, targets the gateway itself. |
| `port` | integer (uint16) | Port to target, as an alternative to listener_name. |

## RouteName

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this route. |
| `namespace` | string | Required. Namespace scoping this route, used in fully qualified `namespace/name` references. |
| `ruleName` | string | Specific rule within the route, for targeted policy references. |
| `kind` | string | Resource kind used in policy target references. |

## BackendTarget

One of:

- `"invalid"`
- object with `backend`
- object with `service`

| Field | Type | Description |
|---|---|---|
| `backend` | object | Required. |
| `backend.name` | string | Required. |
| `backend.namespace` | string | Required. |
| `backend.section` | string |  |
| `backend.kind` | string |  |
| `service` | object | Required. |
| `service.hostname` | string | Required. |
| `service.namespace` | string | Required. |
| `service.port` | integer (uint16) |  |

## ListenerSetTarget

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name of the listener set resource. |
| `namespace` | string | Required. Namespace of the listener set resource. |
| `section` | string | Specific listener within the listener set to target. |

## HeaderModifier

| Field | Type | Description |
|---|---|---|
| `add` | map&lt;string, string&gt; | Headers to append without replacing existing values. |
| `set` | map&lt;string, string&gt; | Headers to set, replacing any existing values. |
| `remove` | string[] | Header names to remove. |

## RequestRedirect

| Field | Type | Description |
|---|---|---|
| `scheme` | string | Scheme to use in the redirect URL, such as `http` or `https`. |
| `authority` | [HostRedirect](#hostredirect) | Host or port rewrite to apply to the redirect URL. |
| `path` | [PathRedirect](#pathredirect) | Path rewrite to apply to the redirect URL. |
| `status` | integer (uint16) | HTTP status code to return for the redirect. |

## UrlRewrite

| Field | Type | Description |
|---|---|---|
| `authority` | [HostRedirect](#hostredirect) | Host or port rewrite to apply before forwarding the request. |
| `path` | [PathRedirect](#pathredirect) | Path rewrite to apply before forwarding the request. |

## RequestMirror

| Field | Type | Description |
|---|---|---|
| `backend` | [SimpleLocalBackendSerde](#simplelocalbackendserde) | Required. Backend that receives mirrored request copies. |
| `percentage` | number (double) | Required. Fraction of matching requests to mirror, from 0.0 to 1.0. |

## LocalExplicitOrConditional_DirectResponse

One of:

- [LocalConditionalPolicies_DirectResponse](#localconditionalpolicies_directresponse)
- [DirectResponse](#directresponse)

## McpAuthorization

CEL authorization rules for MCP tools, prompts, and resources.

Same as [RuleSet](#ruleset).

## McpGuardrails

| Field | Type | Description |
|---|---|---|
| `processors` | [Processor](#processor)[] | Required. Ordered list of policy processors applied to matched methods; the first to reject a request short-circuits the chain. Processors may run on the request or response side, or both; see `Processor.methods`. |

## LocalMcpAuthentication

| Field | Type | Description |
|---|---|---|
| `issuer` | string | Required. Expected token issuer, matched against the JWT `iss` claim. |
| `audiences` | string[] | Accepted token audiences, matched against the JWT `aud` claim. If unset, audience validation is disabled. |
| `provider` | [McpIDP](#mcpidp) | Identity provider type used to derive MCP authorization metadata and default JWKS URLs. |
| `resourceMetadata` | [ResourceMetadata](#resourcemetadata) | Required. Protected resource metadata returned to MCP clients. |
| `jwks` | [FileInlineOrRemote](#fileinlineorremote) | JSON Web Key Set used to verify token signatures. Can be inline, from a file, or fetched remotely. If omitted, the JWKS URL is derived from the issuer and provider. |
| `mode` | [McpAuthenticationMode](#mcpauthenticationmode) | Default: `"strict"`. Controls whether MCP requests must include a valid JWT. |
| `authorizationLocation` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the JWT from in incoming MCP requests. |
| `jwtValidationOptions` | [JWTValidationOptions](#jwtvalidationoptions) | Claim requirements to enforce after the token signature is verified. |
| `clientId` | string | OAuth client ID advertised to MCP clients when needed. |
| `clientSecret` | string | OAuth client secret injected into proxied token requests for confidential clients. Currently used by the `entra` provider, whose Web-platform app registrations require a client secret at the token endpoint. |

## A2aPolicy

Type: object

## Policy

| Field | Type | Description |
|---|---|---|
| `promptGuard` | [PromptGuard](#promptguard) | Prompt and response guardrails to apply to LLM traffic. |
| `defaults` | object | Default request body values added only when the client did not provide them. |
| `overrides` | object | Request body values that replace client-provided values. |
| `transformations` | map&lt;string, [Expression](#expression)&gt; | Request body values computed from CEL expressions. |
| `finalTransformations` | map&lt;string, [Expression](#expression)&gt; | Request body values computed from CEL expressions. These are applied after conversion to the provider's request format. |
| `prompts` | [PromptEnrichment](#promptenrichment) | Messages to add before or after the client prompt. |
| `modelAliases` | map&lt;string, string&gt; | Model name aliases that rewrite requested model names. |
| `promptCaching` | [PromptCachingConfig](#promptcachingconfig) | Prompt caching settings for providers that support cache markers. |
| `routes` | map&lt;string, [RouteType](#routetype)&gt; | Route type overrides selected by request path suffix. |

## LocalBackendTLS

| Field | Type | Description |
|---|---|---|
| `cert` | string | Client certificate file to present to the backend. |
| `key` | string | Private key file for the client certificate. |
| `root` | string | Root certificate bundle used to verify the backend certificate. |
| `hostname` | string | Server name to use for TLS verification and SNI. |
| `insecure` | boolean | Default: `false`. Skip certificate trust verification for the backend connection. |
| `insecureHost` | boolean | Default: `false`. Skip hostname verification for the backend certificate. |
| `alpn` | string[] | ALPN protocols to offer to the backend. |
| `subjectAltNames` | string[] | Additional subject alternative names accepted for the backend certificate. |
| `keyExchangeGroups` | [KeyExchangeGroup](#keyexchangegroup)[] | Key exchange groups allowed for negotiating TLS. |
| `spiffe` | [LocalSpiffeBackendTLS](#localspiffebackendtls) | Get the gateway's client identity and trust roots from the SPIFFE Workload API. Mutually exclusive with `cert`/`key`/`root`/`insecure`/`insecureHost`. Pin specific upstream SPIFFE IDs via `subjectAltNames` (e.g. `spiffe://td/ns/foo/sa/bar`); If `subjectAltNames` is omitted, any SVID chaining to the SPIFFE trust bundle is accepted |

## Tunnel

| Field | Type | Description |
|---|---|---|
| `proxy` | [SimpleLocalBackendSerde](#simplelocalbackendserde) | Required. Proxy backend used to tunnel the connection. |
| `mode` | [TunnelMode](#tunnelmode) | Default: `"auto"`. How requests are sent through the proxy. |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Policies to connect to the proxy backend |

## BackendAuthCompat

One of:

- object with `key`, `credentials`
- object with `credentials`
- object with `credentials`
- [BackendAuth](#backendauth)

| Field | Type | Description |
|---|---|---|
| `key` | [FileOrInline](#fileorinline) | Required. |
| `credentials` | [BackendAuthCredential](#backendauthcredential)[] |  |
| `credentials` | [BackendAuthCredential](#backendauthcredential)[] | Required. |
| `(one of) passthrough` | object | Required. Variant: Forward the validated incoming JWT to the backend. |
| `(one of) passthrough.location` | [AuthorizationLocation](#authorizationlocation) | Where to place the forwarded credential in the backend request. |
| `(one of) key` | object | Required. Variant: Send a configured secret value, or a value computed from the request, to the backend. Exactly one of `value` or `expression` must be set. |
| `(one of) key.value` | [FileOrInline](#fileorinline) | Secret value to send to the backend. File references are watched, so rotating the file reloads it without a restart. |
| `(one of) key.expression` | [Expression](#expression) | CEL expression evaluated against the request to produce the value to send. If it fails or does not return a string, the target location is cleared instead. |
| `(one of) key.location` | [AuthorizationLocation](#authorizationlocation) | Where to place the secret in the backend request. |
| `(one of) gcp` | [GcpAuth](#gcpauth) | Required. Variant: Authenticate to Google Cloud services. |
| `(one of) aws` | [AwsAuth](#awsauth) | Required. Variant: Sign backend requests with AWS credentials. |
| `(one of) azure` | [AzureAuth](#azureauth) | Required. Variant: Authenticate to Azure services. |
| `(one of) jwtSign` | [JwtSignAuth](#jwtsignauth) | Required. Variant: Sign a short-lived JWT with a private key on each request. |
| `(one of) oauthTokenExchange` | [OAuthTokenExchangeAuth](#oauthtokenexchangeauth) | Required. Variant: Use OAuth token exchange flows to obtain a backend access token. |
| `(one of) crossAppAccess` | [CrossAppAccessAuth](#crossappaccessauth) | Required. Variant: Use Cross App Access (Identity Assertion / ID-JAG) to obtain a backend access token. |
| `credentials` | [BackendAuthCredential](#backendauthcredential)[] | Required. |

## LocalRateLimitPolicy

One of:

- [LocalConditionalPolicies_RateLimitSpec](#localconditionalpolicies_ratelimitspec)
- [RateLimitSpec](#ratelimitspec)[]

## LocalExplicitOrConditional_RemoteRateLimit

One of:

- [LocalConditionalPolicies_RemoteRateLimit](#localconditionalpolicies_remoteratelimit)
- [RemoteRateLimit](#remoteratelimit)

## SubstrateIngress

Resolves Substrate actors through the ate-api for dynamic route backends.

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `connectTargetPort` | integer (uint16) | Default: `8443`. Port on the resumed worker pod's atunnel CONNECT listener. Defaults to 8443. |
| `cacheTtl` | string | Default: `"5s"`. How long successful actor assignments are reused. Defaults to 5s; 0s disables reuse. |
| `requestParking` | [RequestParking](#requestparking) | Default: `{"budget": "5s", "max": 1024, "retryInterval": "100ms", "retryFactor": 1.1}`. Bounded request parking while a suspended actor is waiting for worker capacity. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## SubstrateEgress

Retrieves and enforces the current Substrate egress policy for each request.

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `credentialProviders` | [CredentialProvider](#credentialprovider)[] | Credential providers available to secret-backed egress effects, keyed by the authority in an `ate-secret://` URI. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## Csrf

| Field | Type | Description |
|---|---|---|
| `additionalOrigins` | string[] | Additional trusted origins allowed to send state-changing requests. |

## Buffer

| Field | Type | Description |
|---|---|---|
| `request` | [BufferBody](#bufferbody) | Buffer incoming request bodies before forwarding. |
| `response` | [BufferBody](#bufferbody) | Buffer upstream response bodies before sending them to the client. |

## Compression

| Field | Type | Description |
|---|---|---|
| `response` | [CompressionResponse](#compressionresponse) | Compression applied to responses sent to the client. |
| `request` | [CompressionRequest](#compressionrequest) | Compression applied to requests received from the client. |

## TimeoutPolicy

| Field | Type | Description |
|---|---|---|
| `requestTimeout` | string | Maximum time allowed from the start of downstream request processing until response headers are received. The response body is not included; use `responseIdleTimeout` to bound gaps between body frames. |
| `backendRequestTimeout` | string | Maximum time allowed for the upstream backend request. |
| `responseIdleTimeout` | string | Maximum time to wait for a frame from the upstream response body. Limits how long the gateway waits for more response data from the backend. Time spent processing the response or waiting for the client to receive it does not count. This complements the other two rather than overlapping them: both `requestTimeout` and `backendRequestTimeout` stop applying once the response headers arrive, so neither places any bound on how long the response body may take, and neither can distinguish a stalled stream from a slow one. The timeout is disabled when this field is unset or set to zero. It does not apply to responses that switch protocols, so upgraded WebSocket and CONNECT tunnels are never terminated by it. |

## RetryPolicy

| Field | Type | Description |
|---|---|---|
| `attempts` | integer (uint8) | Default: `1`. Maximum number of retries after the original request. `0` disables retries. |
| `backoff` | string | Delay between retry attempts. |
| `codes` | integer (uint16)[] | Required. HTTP response status codes that should be retried. |
| `precondition` | [Expression](#expression) | CEL expression evaluated against the request before any attempt; when `false`, retries are disabled (only the initial attempt is made), e.g. `request.method == "GET"`. Retrying requires buffering the request body in memory for replay, so this lets us skip that cost when the request is known to be non-retriable (e.g. streaming or websockets). |
| `condition` | [Expression](#expression) | CEL expression evaluated against each response to decide whether to retry. A response is retried when its status code is in `codes` *or* this expression evaluates to `true`. |

## DelayPolicy

| Field | Type | Description |
|---|---|---|
| `duration` | [Expression](#expression) | Required. Artificial latency injected before the request is forwarded to the backend. Either a duration string such as `2s`, or a CEL expression evaluated against the request that returns a duration (e.g. `duration("500ms")`) or a number interpreted as milliseconds (e.g. `random() < 0.1 ? 500 : 0` for probabilistic delay, or `int(random() * 500)` for jitter). A non-positive result injects no delay. |

## LocalTransformationConfig

| Field | Type | Description |
|---|---|---|
| `request` | [LocalTransform](#localtransform) | Transform the request before it is forwarded. |
| `response` | [LocalTransform](#localtransform) | Transform the response before it is returned. |

## HTTP

| Field | Type | Description |
|---|---|---|
| `version` | string | HTTP version to use when connecting to the backend. |
| `requestTimeout` | string | Maximum time allowed for a backend HTTP request. |
| `maxConnectionDuration` | string | Maximum time a connection to the backend may stay open. A connection past this duration is not reused for new requests; a fresh connection is established instead, while in-flight requests are not interrupted. |

## TCP

| Field | Type | Description |
|---|---|---|
| `keepalives` | [KeepaliveConfig](#keepaliveconfig) | TCP keepalive settings for backend connections. |
| `connectTimeout` | string | Maximum time allowed to establish a backend TCP connection. |

## LocalHealthPolicy

Local/config health policy with CEL as string; converted to Policy by compiling the expression.
Mirrors the proto `Health` message structure.

| Field | Type | Description |
|---|---|---|
| `unhealthyExpression` | string | CEL expression where `true` marks the backend response as unhealthy. When unset, any 5xx response or connection failure is treated as unhealthy. |
| `eviction` | [LocalEviction](#localeviction) | Settings for temporarily removing unhealthy backends. |

## InferenceRouting

| Field | Type | Description |
|---|---|---|
| `endpointPicker` | [SimpleLocalBackendSerde](#simplelocalbackendserde) | Required. Endpoint picker backend that selects the destination endpoint. |
| `destinationMode` | [InferenceRoutingDestinationMode](#inferenceroutingdestinationmode) | How to use the destination returned by the endpoint picker. |

## SessionAffinityPolicy

Configures best-effort session affinity using an existing request attribute.

The source CEL expression selects the affinity value. Requests with the same value are
consistently load balanced to the same healthy service endpoint or AI provider. Unlike session
persistence, this policy does not identify or track a previously selected backend, so changes to
the available backends may remap a value.

| Field | Type | Description |
|---|---|---|
| `source` | [Expression](#expression) | Required. CEL expression evaluated against request state. It must return a string or bytes value. Examples: `request.headers["x-session-id"]` or `string(source.address)`. |

## LocalNamedAIProvider

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this provider, referenced by `llm.models[].provider`. |
| `provider` | [AIProvider](#aiprovider) | Required. The upstream LLM provider type and its configuration. |
| `hostOverride` | string | Override the upstream host for this provider. |
| `pathOverride` | string | Override the upstream path for this provider. |
| `pathPrefix` | string | Override the default base path prefix for this provider. |
| `tokenize` | boolean | Default: `false`. Whether to tokenize on the request flow. This enables us to do more accurate rate limits, since we know (part of) the cost of the request upfront. This comes with the cost of an expensive operation. |
| `policies` | [LocalBackendPolicies](#localbackendpolicies) | Backend policies applied to traffic to this provider. |

## LocalAIProviders

| Field | Type | Description |
|---|---|---|
| `providers` | [LocalNamedAIProvider](#localnamedaiprovider)[] | Required. LLM providers in this group, load balanced together. |

## LocalAgentCoreBackend

| Field | Type | Description |
|---|---|---|
| `agentRuntimeArn` | string | Required. ARN of the Bedrock AgentCore runtime (arn:aws:bedrock-agentcore:REGION:ACCOUNT:runtime/ID). |
| `qualifier` | string | Endpoint qualifier (version or alias) for the AgentCore runtime invocation. |

## LocalTLSServerMode

Type: `"static"` \| `"dynamicCa"`

## LocalSpiffeConfig

Type: object

## FileInlineOrRemote

One of:

- object with `file`
- string
- object with `url`

| Field | Type | Description |
|---|---|---|
| `file` | string | Required. Path to a file on disk to load the value from. |
| `url` | string | Required. |

## TokenEndpointAuth

One of:

- `"clientSecretBasic"`: Send client credentials using HTTP Basic authentication.
- `"clientSecretPost"`: Send client credentials in the token request body.

## OidcLogin

Optional browser login entry point and unauthenticated redirect destination.

| Field | Type | Description |
|---|---|---|
| `path` | string | Required. Local endpoint that starts OAuth, for example `/auth/login`. Point your sign-in link here, optionally with `?returnTo=/app` to choose the destination after login. `returnTo` must be a safe local path and defaults to `/`. This endpoint is handled by the policy, not forwarded to your application. |
| `redirect` | string | Local page to redirect unauthenticated browser navigations to, for example `/login`. This happens BEFORE authentication; it is not the OAuth callback or the destination after successful login. The gateway appends `returnTo` so your page can preserve it in its sign-in link to `login.path`. Serve this page and its assets on routes that bypass authentication, using a conditional policy or separate routes. This setting does not make them public. Fetch requests receive 401 with this destination in the Location header. If omitted, unauthenticated navigations start OAuth directly. |

## OidcLogout

Optional local-session logout endpoint and destination.

| Field | Type | Description |
|---|---|---|
| `path` | string | Required. Local endpoint that clears this policy's session and login transaction cookies, for example `/auth/logout`. Submit a POST from the callback URI's origin; requests without a matching Origin header are rejected. The policy handles this endpoint even when there is no valid session. This does not log out of the identity provider or revoke tokens. |
| `redirect` | string | Local destination for the 303 redirect AFTER logout, for example `/signed-out`. Defaults to `login.redirect` if configured, otherwise `/`. Make the destination public through routing or a conditional policy; a protected destination can immediately start another OAuth login using the existing identity-provider session. |

## OidcCredentials

Credentials an OIDC policy accepts.

One of:

- `"session"`: Only browser sessions established through the policy's login flow.
- `"sessionOrBearer"`: Browser sessions, or a JWT sent as `Authorization: Bearer <token>`. This lets non-browser clients authenticate with a token obtained from the provider directly. Any token signed by the issuer whose `aud` includes this client is accepted, including access tokens. To accept fewer tokens, check claims in `authorization` rules, for example `!has(jwt.azp) \|\| jwt.azp == "<client-id>"`.
- `"permissive"`: Like `sessionOrBearer`, but lets unauthenticated non-navigation requests continue to later policies with their credentials intact. Browser navigations retain the normal login behavior. **Warning:** Pair this mode with `authorization` or another enforcement point.

## Mode

One of:

- `"strict"`: Require a valid JWT from a configured issuer.
- `"optional"`: Validate the JWT when present. This is the default option. Warning: this allows requests without a JWT.
- `"permissive"`: Decode valid JWTs for later policy use. Warning: this allows requests with missing or invalid JWTs.

## AuthorizationLocation

One of:

- object with `header`: Read the credential from an HTTP header.
- object with `queryParameter`: Read the credential from a URL query parameter.
- object with `cookie`: Read the credential from a request cookie.
- object with `expression`: Read the credential from a CEL expression evaluated against the incoming request. CEL expression that returns the credential string. This location can extract credentials but cannot insert them.

| Field | Type | Description |
|---|---|---|
| `header` | object | Required. |
| `header.name` | string | Required. Header name containing the credential. |
| `header.prefix` | string | Prefix to remove from the header value before validation, such as `Bearer ` or `Basic `. |
| `queryParameter` | object | Required. |
| `queryParameter.name` | string | Required. Query parameter name containing the credential. |
| `cookie` | object | Required. |
| `cookie.name` | string | Required. Cookie name containing the credential. |
| `expression` | [Expression](#expression) | Required. |

## ProviderConfig

| Field | Type | Description |
|---|---|---|
| `issuer` | string | Required. Expected token issuer. The JWT `iss` claim is required and must match. |
| `audiences` | string[] | Accepted token audiences. A non-empty list requires a matching JWT `aud` claim. |
| `jwks` | [FileInlineOrRemote](#fileinlineorremote) | Required. JSON Web Key Set used to verify token signatures. Can be inline, from a file, or fetched remotely. |
| `jwtValidationOptions` | [JWTValidationOptions](#jwtvalidationoptions) | Claim requirements to enforce after the token signature is verified. |

## JWTValidationOptions

JWT validation options controlling which claims must be present in a token.

The `required_claims` set specifies which RFC 7519 registered claims must
exist in the token payload before validation proceeds. Only the following
values are recognized: `exp`, `nbf`, `aud`, `iss`, `sub`. Other registered
claims such as `iat` and `jti` are **not** enforced by the underlying
`jsonwebtoken` library and will be silently ignored.

This only enforces **presence**. A configured issuer and non-empty audience
list independently require `iss` and `aud`, respectively. Standard claims
like `exp` and `nbf` have their values validated independently (e.g., expiry
is always checked when the `exp` claim is present, regardless of this setting).

Defaults to `["exp"]`.

| Field | Type | Description |
|---|---|---|
| `requiredClaims` | string[] | Default: `["exp"]`. Claims that must be present in the token before validation. Only "exp", "nbf", "aud", "iss", "sub" are enforced; others (including "iat" and "jti") are ignored. Defaults to ["exp"]. Use an empty list to add no claim requirements beyond those implied by the configured issuer and audiences. |

## LocalConditionalPolicies_ExtAuthz

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_ExtAuthz](#localconditionalpolicy_extauthz)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## LocalConditionalPolicies_ExtProc

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_ExtProc](#localconditionalpolicy_extproc)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## ExtProc

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `failureMode` | [ExtProcFailureMode](#extprocfailuremode) | Default: `"failClosed"`. Behavior when the external processing service is unavailable or returns an error. |
| `metadataContext` | map&lt;string, map&lt;string, [Expression](#expression)&gt;&gt; | Additional metadata to send to the external processing service. Maps to the `metadata_context.filter_metadata` field in ProcessingRequest, and allows dynamic CEL expressions. |
| `requestAttributes` | map&lt;string, [Expression](#expression)&gt; | Maps to the request `attributes` field in ProcessingRequest, and allows dynamic CEL expressions. |
| `responseAttributes` | map&lt;string, [Expression](#expression)&gt; | Maps to the response `attributes` field in ProcessingRequest, and allows dynamic CEL expressions. |
| `processingOptions` | [ProcessingOptions](#processingoptions) | Default: `{"requestBodyMode": "fullDuplexStreamed", "responseBodyMode": "fullDuplexStreamed", "requestHeaderMode": "send", "responseHeaderMode": "send", "requestTrailerMode": "send", "responseTrailerMode": "send", "allowModeOverride": false}`. Controls which request and response parts are sent to the external processing service. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## LocalConditionalPolicies_LocalTransformationConfig

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_LocalTransformationConfig](#localconditionalpolicy_localtransformationconfig)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## FileOrInline

One of:

- object with `file`
- string

| Field | Type | Description |
|---|---|---|
| `file` | string | Required. Path to a file on disk to load the value from. |

## BasicAuthMode

Validation mode for Basic Auth.

One of:

- `"strict"`: Require a valid username and password.
- `"optional"`: Validate credentials when present. This is the default option. Warning: this allows requests without Basic Auth credentials.

## LocalAPIKey

One of:

- object with `key`, `metadata`, `allowedModels`, `budgets`
- object with `keyHash`, `metadata`, `allowedModels`, `budgets`

| Field | Type | Description |
|---|---|---|
| `key` | [APIKey](#apikey) | Required. API key value to accept. |
| `metadata` | any | Optional metadata attached to requests authenticated with this key. |
| `allowedModels` | string[] | Model patterns this key is allowed to access. Omitted means no additional constraint; an empty list denies all models. Only the request's top-level model is checked; models used by provider server-side tools (such as the Anthropic advisor tool) are not. |
| `budgets` | [Budget](#budget)[] | Independent budgets charged after LLM responses. A request is not charged when its provider does not report the usage or cost required by the budget unit. |
| `keyHash` | [APIKeyHash](#apikeyhash) | Required. SHA-256 hash of an API key value to accept, in `sha256:<hex>` format. |
| `metadata` | any | Optional metadata attached to requests authenticated with this key. |
| `allowedModels` | string[] | Model patterns this key is allowed to access. Omitted means no additional constraint; an empty list denies all models. Only the request's top-level model is checked; models used by provider server-side tools (such as the Anthropic advisor tool) are not. |
| `budgets` | [Budget](#budget)[] | Independent budgets charged after LLM responses. A request is not charged when its provider does not report the usage or cost required by the budget unit. |

## APIKeyMode

Validation mode for API key authentication.

One of:

- `"strict"`: Require a valid API key.
- `"optional"`: Validate the API key when present. This is the default option. Warning: this allows requests without an API key.
- `"permissive"`: Decode valid API keys for later policy use. Warning: this allows requests with missing or invalid API keys.

## HeaderMatch

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. HTTP header or pseudo-header name (such as `:method`) to match. |
| `value` | [HeaderValueMatch](#headervaluematch) | Required. Exact or regex pattern the header value must match. |

## PathMatch

One of:

- `"invalid"`
- object with `exact`
- object with `pathPrefix`
- object with `regex`

| Field | Type | Description |
|---|---|---|
| `exact` | string | Required. |
| `pathPrefix` | string | Required. |
| `regex` | string | Required. |

## QueryMatch

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Query parameter name to match. |
| `value` | [QueryValueMatch](#queryvaluematch) | Required. Exact or regex pattern the query parameter value must match. |

## LocalTCPBackendPolicies

| Field | Type | Description |
|---|---|---|
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | TLS settings used when connecting to this backend. |
| `backendTunnel` | [Tunnel](#tunnel) | Tunnel settings used when connecting to this backend. |

## LocalLLMParams

| Field | Type | Description |
|---|---|---|
| `model` | string | The model to send to the provider. If unset, the same model will be used from the request. |
| `apiKey` | [SecretFromFile](#secretfromfile) | An API key to attach to the request. If unset this will be automatically detected from the environment. |
| `awsRegion` | string | AWS region to use for the Bedrock provider. |
| `bedrockEndpointPreference` | [BedrockEndpointPreference](#bedrockendpointpreference) | Default: `"runtimePreferred"`. Which Bedrock endpoint to prefer (Runtime vs Mantle). |
| `vertexRegion` | string | Google Cloud region to use for the Vertex AI provider. |
| `vertexProject` | string | Google Cloud project ID to use for the Vertex AI provider. |
| `azureResourceName` | string | For Azure: the resource name of the deployment |
| `azureResourceType` | [AzureResourceType](#azureresourcetype) | For Azure: the type of Azure endpoint (openAI or foundry) |
| `azureApiVersion` | string | For Azure: the API version to use |
| `azureProjectName` | string | For Azure: the Foundry project name (required for foundry resource type) |
| `baseUrl` | string | Base URL for the upstream provider. Expands to hostOverride, pathPrefix, and tls for https URLs. The URL path is the upstream base path and defaults to / when omitted. Provider-specific endpoint paths are appended to this base path. For example, `https://api.openai.com/v1` sends completions to `/v1/chat/completions`, while `https://api.openai.com` sends them to `/chat/completions`. |
| `hostOverride` | string | Override the upstream host for this provider. |
| `pathOverride` | string | Override the upstream path for this provider. |
| `pathPrefix` | string | Override the default base path prefix for this provider. |
| `tokenize` | boolean | Default: `false`. Whether to tokenize the request before forwarding it upstream. |

## LocalModelAIProvider

One of:

- [LocalBuiltinModelAIProvider](#localbuiltinmodelaiprovider)
- [ProviderPreset](#providerpreset)

## LocalLLMProviderDefaults

| Field | Type | Description |
|---|---|---|
| `defaults` | object | Request payload fields to set when not already present in the request. |
| `overrides` | object | Request payload fields to set, overriding any existing values in the request. |
| `transformation` | map&lt;string, [Expression](#expression)&gt; | CEL expressions that compute request payload fields, overriding existing values. |
| `requestTransformation` | [LocalTransform](#localtransform) | CEL expressions that modify the HTTP request (headers, metadata, etc) to the LLM provider. Unlike `transformation`, which sets fields in the LLM request payload, this operates on the HTTP request itself. |
| `requestHeaders` | [HeaderModifier](#headermodifier) | Headers to add, set, or remove on requests to the LLM provider. |
| `responseHeaders` | [HeaderModifier](#headermodifier) | Headers to add, set, or remove on responses from the LLM provider. |
| `backendTLS` | [LocalBackendTLS](#localbackendtls) | TLS configuration for connecting to the LLM provider. |
| `tls` | [LocalBackendTLS](#localbackendtls) | TLS configuration for connecting to the LLM provider. |
| `auth` | [BackendAuthCompat](#backendauthcompat) | Authentication configuration for connecting to the LLM provider. |
| `health` | [LocalHealthPolicy](#localhealthpolicy) | Outlier detection and health checking for this provider backend. |
| `backendTunnel` | [Tunnel](#tunnel) | Tunneling configuration for connecting to the LLM provider. |
| `promptCaching` | [PromptCachingConfig](#promptcachingconfig) | Cache-point insertion for LLM providers that support prompt caching. |

## ModelVisibility

One of:

- `"public"`: Public models can be requested directly by clients and are included in the model list.
- `"internal"`: Internal models can be targeted by virtual models but cannot be requested directly.

## LocalLLMPassthrough

One of:

- `"detect"`: Pass through the request while extracting LLM telemetry and rate-limit inputs when possible.
- `"opaque"`: Pass through the request without interpreting it as LLM traffic.

## LocalTransform

| Field | Type | Description |
|---|---|---|
| `add` | map&lt;string, string&gt; | Headers to append using CEL expressions for values. |
| `set` | map&lt;string, string&gt; | Headers to set using CEL expressions for values. |
| `remove` | string[] | Header names to remove. |
| `replace` | string | CEL expression that computes the full set of headers, replacing all existing headers. The expression must evaluate to a map of header name to value (a string, or a list of strings for a repeated header). Pseudo-headers (`:method`, `:path`, etc.) are ignored; set those explicitly with `set`/`add`. `replace` is applied before `add`/`set`/`remove`, so those still operate on top of the replaced headers. |
| `body` | string | CEL expression that computes a replacement body. |
| `metadata` | map&lt;string, string&gt; | Metadata values to add using CEL expressions. |

## PromptGuard

| Field | Type | Description |
|---|---|---|
| `streaming` | [PromptGuardStreamingMode](#promptguardstreamingmode) | Apply prompt guards to streaming responses and realtime websocket messages. |
| `request` | [RequestGuard](#requestguard)[] | Guards applied to client requests before they reach the LLM. |
| `response` | [ResponseGuard](#responseguard)[] | Guards applied to LLM responses before they reach the client. |

## PromptCachingConfig

| Field | Type | Description |
|---|---|---|
| `cacheSystem` | boolean | Default: `true`. Add cache markers to system prompts when supported by the provider. |
| `cacheMessages` | boolean | Default: `true`. Add cache markers to chat messages when supported by the provider. |
| `cacheTools` | boolean | Default: `false`. Add cache markers to tool definitions when supported by the provider. |
| `minTokens` | integer (uint) | Default: `1024`. Minimum prompt size required before cache markers are added. |
| `cacheMessageOffset` | integer (uint) | Default: `0`. Message offset used when choosing where to place cache markers. |

## LLMRouteMatch

| Field | Type | Description |
|---|---|---|
| `headers` | [HeaderMatch](#headermatch)[] | Request headers to match for conditional model routing. |

## LocalLLMVirtualModelRouting

| Field | Type | Description |
|---|---|---|
| `weighted` | [LocalLLMWeightedRouting](#localllmweightedrouting) | Enables weight-based selection of the target model. |
| `failover` | [LocalLLMFailoverRouting](#localllmfailoverrouting) | Enables priority-based selection of the target model. Within a priority level, the best provider is selected by a composite score factoring in health and latency. If all models within a priority level are degraded, requests will move onto the next priority group. |
| `conditional` | [LocalLLMConditionalRouting](#localllmconditionalrouting) | Conditional enables condition-based selection of the target model. Each condition is evaluated in order until the best match is found. |
| `callout` | [VirtualModelCallout](#virtualmodelcallout) | Selects the target model by calling an external HTTP service. |

## RateLimitSpec

| Field | Type | Description |
|---|---|---|
| `maxTokens` | integer (uint64) | Default: `0`. Maximum number of tokens that can accumulate in the local bucket. |
| `tokensPerFill` | integer (uint64) | Default: `0`. Number of tokens added to the local bucket each fill interval. |
| `fillInterval` | string | Required. How often the local bucket is refilled. |
| `type` | [RateLimitType](#ratelimittype) | Default: `"requests"`. Whether this limit counts requests or LLM tokens. |
| `key` | [Expression](#expression) | CEL expression selecting the bucket, for example `jwt.sub` for a per-user limit or `jwt.team` for a per-team limit. Each distinct value gets its own bucket with the limits above. Requests without a key, or whose key cannot be evaluated, share one bucket. Buckets are local to one proxy instance, which keeps a bounded number of them per rule and drops the least used ones. |

## RemoteRateLimit

| Field | Type | Description |
|---|---|---|
| `domain` | string | Required. Rate limit domain sent to the remote rate limit service. |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `descriptors` | [DescriptorSet](#descriptorset) | Required. Descriptors sent to the remote rate limit service. |
| `failureMode` | [RemoteRateLimitFailureMode](#remoteratelimitfailuremode) | Default: `"failClosed"`. Behavior when the remote rate limit service is unavailable or returns an error. Defaults to failClosed, denying requests with a 500 status on service failure. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## CatalogMetadata

| Field | Type | Description |
|---|---|---|
| `source` | string | Legacy provenance field retained for compatibility with older generated catalogs. |
| `generatedAt` | string (date-time) | Required. Time the generated catalog contents last changed. |

## Provider

| Field | Type | Description |
|---|---|---|
| `models` | map&lt;string, [Model](#model)&gt; | Map of model ID to its pricing rates and tiers. |

## RuleSerde

One of:

- object with `allow`: Allow the request when this CEL expression is true.
- object with `deny`: Deny the request when this CEL expression is true. This mode is not recommended because expression failures fail to deny; prefer `Allow` or `Require`. If used, design expressions defensively against evaluation errors.
- object with `require`: Require this CEL expression to be true.
- string

| Field | Type | Description |
|---|---|---|
| `allow` | string | Required. |
| `deny` | string | Required. |
| `require` | string | Required. |

## AccessLogFields

| Field | Type | Description |
|---|---|---|
| `remove` | string[] | Access log field names to remove. |
| `add` | map&lt;string, string&gt; | Access log fields to add, computed from CEL expressions. |

## DatabaseLlmMode

One of:

- `"metadata"`: Store LLM metadata without prompt or completion content.
- `"full"`: Store LLM metadata and prompt/completion content.

## HostRedirect

One of:

- object with `full`: Replace the full authority, including host and optional port.
- object with `host`: Replace only the host and preserve the effective port.
- object with `port`: Replace only the port.
- `"auto"`: Use the selected backend host when possible.
- `"none"`: Leave the authority unchanged.

| Field | Type | Description |
|---|---|---|
| `full` | string | Required. |
| `host` | string | Required. |
| `port` | integer (uint16) | Required. |

## PathRedirect

One of:

- object with `full`: Replace the full request path.
- object with `prefix`: Replace only the matched path prefix.

| Field | Type | Description |
|---|---|---|
| `full` | string | Required. |
| `prefix` | string | Required. |

## SimpleLocalBackendSerde

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## LocalConditionalPolicies_DirectResponse

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_DirectResponse](#localconditionalpolicy_directresponse)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## DirectResponse

| Field | Type | Description |
|---|---|---|
| `body` | [Bytes](#bytes) | Static response body, encoded as bytes. |
| `bodyExpression` | [Expression](#expression) | CEL expression that computes the response body. |
| `headers` | map&lt;string, [Expression](#expression)&gt; | Response headers computed from CEL expressions. |
| `status` | integer (uint16) | Required. HTTP status code to return. |

## Processor

| Field | Type | Description |
|---|---|---|
| `methods` | map&lt;string, [Phase](#phase)&gt; | Allowlist: only methods listed here run through this processor, at the configured phase. Keys may be exact (`tools/call`), prefix (`tools/*`), or suffix (`*/list`) wildcards, or `*` for all methods. Methods matching no key bypass this processor; see [`phase::resolve`] for match precedence. |

One of:

- object with `policies`, `failureMode`, `metadata`, `requestHeaders`, `kind`
- object with `condition`, `kind`: In-process guardrail driven by CEL expressions.

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `failureMode` | [FailureMode](#failuremode) | Default: `"failClosed"`. Behavior when the processor is unavailable or returns an error. |
| `metadata` | map&lt;string, [Expression](#expression)&gt; | CEL expressions evaluated per request and sent to the processor as metadata. |
| `requestHeaders` | [HeaderFilter](#headerfilter) | Which incoming request headers are forwarded to the policy server. |
| `kind` | `"remote"` | Required. |
| `(one of) service` | object | Required. Variant: Service reference. Service must be defined in the top level services list. |
| `(one of) service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `(one of) service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `(one of) host` | string | Required. Hostname or IP address Variant: Hostname or IP address |
| `(one of) backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |
| `condition` | [Expression](#expression) | Condition gating the action; absent means always. |
| `kind` | `"expression"` | Required. |
| `(one of) reject` | string | Required. Variant: Reject with this message. Exactly one of `reject` or `transform` is required. |
| `(one of) transform` | [Expression](#expression) | Required. Variant: Returns a replacement body (`mcp.params` on requests or `mcp.result` on responses). Use `merge` to preserve fields you do not wish to mutate; `null` leaves the body unchanged. |

## McpIDP

One of:

- object with `auth0`
- object with `keycloak`
- object with `okta`
- object with `descope`
- object with `authentik`
- object with `entra`

| Field | Type | Description |
|---|---|---|
| `auth0` | object | Required. |
| `keycloak` | object | Required. |
| `okta` | object | Required. |
| `descope` | object | Required. |
| `authentik` | object | Required. |
| `entra` | object | Required. |

## ResourceMetadata

Type: object

## McpAuthenticationMode

One of:

- `"strict"`: A valid token, issued by a configured issuer, must be present. This is the default option.
- `"optional"`: If a token exists, validate it. Warning: this allows requests without a JWT token! Additionally, 401 errors will not be returned, which will not trigger clients to initiate an oauth flow.
- `"permissive"`: Requests are never rejected. This is useful for usage of claims in later steps (authorization, logging, etc). Warning: this allows requests without a JWT token! Additionally, 401 errors will not be returned, which will not trigger clients to initiate an oauth flow.

## PromptEnrichment

| Field | Type | Description |
|---|---|---|
| `append` | [SimpleChatCompletionMessage](#simplechatcompletionmessage)[] | Messages appended to the end of each chat request. |
| `prepend` | [SimpleChatCompletionMessage](#simplechatcompletionmessage)[] | Messages prepended to the beginning of each chat request. |

## RouteType

The HTTP endpoint class, such as `/v1/chat/completions` or `/v1/messages`.

This is used both for the client route we matched and for the upstream route
we finally send to. For chat, those can differ: a client Anthropic
`/v1/messages` request is `RouteType::Messages` and `InputFormat::Messages`,
but it may be translated and sent upstream as `RouteType::Completions`.

`RouteType` is about the HTTP endpoint. `InputFormat` is about the parsed
client payload and the response shape we owe back to that client. The main
difference is this type includes things like Detect and Passthrough.

One of:

- `"completions"`: OpenAI /v1/chat/completions
- `"messages"`: Anthropic /v1/messages
- `"models"`: OpenAI /v1/models
- `"passthrough"`: Send the request to the upstream LLM provider as-is
- `"detect"`: Send the request to the upstream LLM provider as-is but attempt to extract information from it and apply a subset of policies (rate limit and telemetry; no guardrails).
- `"responses"`: OpenAI /responses
- `"embeddings"`: OpenAI /embeddings
- `"realtime"`: OpenAI /realtime (websockets)
- `"anthropicTokenCount"`: Anthropic /v1/messages/count_tokens
- `"generateContent"`: Gemini models/{model}:generateContent and models/{model}:streamGenerateContent
- `"geminiCountTokens"`: Gemini models/{model}:countTokens
- `"rerank"`: Cohere /v2/rerank (document reranking)
- `"decisions"`: OpenAI /v1/decisions
- `"systemOne"`: TypeSafe /v1/systemone

## KeyExchangeGroup

Type: `"X25519"` \| `"P-256"` \| `"P-384"` \| `"X25519_MLKEM768"`

## LocalSpiffeBackendTLS

Type: object

## TunnelMode

One of:

- `"auto"`: Use CONNECT for TLS and non-HTTP transports, and absolute-form requests for plaintext HTTP.
- `"connect"`: Use CONNECT for all transports, including plaintext HTTP.

## BackendAuthCredential

An additional credential to inject on the backend request.

| Field | Type | Description |
|---|---|---|
| `location` | [AuthorizationLocation](#authorizationlocation) | Required. Where the credential is inserted on the backend request. |
| `key` | [FileOrInline](#fileorinline) | Credential value. Exactly one of `key`, `expression`, or `gcp` must be set. |
| `expression` | [Expression](#expression) | CEL expression evaluated against the request to produce the credential value. If it fails or does not return a string, the credential location is cleared instead. |
| `gcp` | [GcpAuth](#gcpauth) | Fetch a Google Cloud access or ID token. |

## GcpAuth

One of:

- object with `type`, `audience`, `credential`: Fetch an id token
- object with `type`, `credential`: Fetch an access token

| Field | Type | Description |
|---|---|---|
| `type` | [IdToken](#idtoken) | Required. |
| `audience` | string | Audience for the token. If not set, the destination host will be used. |
| `credential` | [FileOrInline](#fileorinline) | ADC-compatible Google credential JSON. If not set, ambient credentials are used. |
| `type` | [AccessToken](#accesstoken) |  |
| `credential` | [FileOrInline](#fileorinline) | ADC-compatible Google credential JSON. If not set, ambient credentials are used. |

## AwsAuth

One of:

- object with `accessKeyId`, `secretAccessKey`, `region`, `sessionToken`, `serviceName`: Use explicit AWS credentials
- object with `serviceName`, `region`, `assumeRole`: Use implicit AWS authentication (environment variables, IAM roles, etc.)

| Field | Type | Description |
|---|---|---|
| `accessKeyId` | string | Required. |
| `secretAccessKey` | string | Required. |
| `region` | string |  |
| `sessionToken` | string |  |
| `serviceName` | string | AWS SigV4 signing service name (for example, "bedrock", "bedrock-agentcore", or "execute-api"). |
| `serviceName` | string | AWS SigV4 signing service name (for example, "bedrock", "bedrock-agentcore", or "execute-api"). |
| `region` | string | AWS SigV4 signing region (for example, "us-east-1"). If unset, typed AWS backends may provide this automatically; otherwise the ambient AWS region is used. |
| `assumeRole` | [AwsAssumeRole](#awsassumerole) | Optional AWS STS role to assume before signing requests. |

## AzureAuth

| Field | Type | Description |
|---|---|---|
| `scopes` | string[] | Scopes requested for the Azure access token. When unset, the scope is inferred from the backend hostname. |

One of:

- object with `explicitConfig`: Use explicit Azure credentials
- object with `developerImplicit`: Use implicit Azure auth. Note that this is for developer use-cases only!
- object with `implicit`: Automatically detect authentication method based on environment. Uses Workload Identity on K8s, Managed Identity on Azure VMs, or Developer Tools locally.

| Field | Type | Description |
|---|---|---|
| `explicitConfig` | object | Required. |
| `(one of) explicitConfig.clientSecret` | object | Required. |
| `(one of) explicitConfig.clientSecret.tenant_id` | string | Required. |
| `(one of) explicitConfig.clientSecret.client_id` | string | Required. |
| `(one of) explicitConfig.clientSecret.client_secret` | string | Required. |
| `(one of) explicitConfig.managedIdentity` | object | Required. |
| `(one of) explicitConfig.managedIdentity.userAssignedIdentity` | [AzureUserAssignedIdentity](#azureuserassignedidentity) |  |
| `(one of) explicitConfig.workloadIdentity` | object | Required. |
| `developerImplicit` | object | Required. |
| `implicit` | object | Required. |

## JwtSignAuth

Signs a short-lived JWT with a private key on each request and sends it to
the backend. For upstreams that require per-request keypair JWTs (e.g. the
Snowflake SQL API) rather than a static credential.

| Field | Type | Description |
|---|---|---|
| `signingKey` | [FileOrInline](#fileorinline) | Required. PEM-encoded private signing key (RSA or EC, matching `alg`). |
| `alg` | [JwtSigningAlg](#jwtsigningalg) | Default: `"RS256"`. JWS signing algorithm. Defaults to RS256. |
| `kid` | string | Optional JWS key ID header. |
| `claims` | object | Static claims added to every token (e.g. iss, sub, aud). Values may be any JSON value (e.g. a string, number, bool, or array). `iat`, `exp`, and `nbf` are reserved for the signer and cannot be configured here. |
| `ttl` | string | Token lifetime used for `exp`. Defaults to 300s. |
| `location` | [AuthorizationLocation](#authorizationlocation) | Where the signed token is written. Defaults to the Authorization header with a `Bearer ` prefix. |

## OAuthTokenExchangeAuth

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `path` | string | Token endpoint path on the backend; defaults to "/". |
| `grantType` | [OAuthGrantType](#oauthgranttype) | Default: `"tokenExchange"`. Selects which RFC the request follows; defaults to token exchange (RFC 8693). |
| `subjectToken` | [TokenSpec](#tokenspec) | Default: `{"source": {"header": {"name": "authorization", "prefix": "Bearer "}}, "tokenType": "urn:ietf:params:oauth:token-type:access_token"}`. Where the subject token is read from, and its token type. Defaults to the Authorization Bearer header with token type access_token. |
| `actorToken` | [ActorTokenSpec](#actortokenspec) | RFC 8693 delegation actor token. Token-exchange grant only. |
| `audiences` | string[] | `audience` parameters naming the target services at the authorization server. |
| `scopes` | string[] | `scope` values for the requested token, sent space-delimited. |
| `resources` | string[] | `resource` parameters with the target service URIs. |
| `requestedTokenType` | string | `requested_token_type` parameter. When unset it is omitted from the request (RFC 8693 makes it optional). Some providers (e.g. Auth0 custom token exchange) reject an explicit access_token value paired with a custom `subject_token_type`. |
| `clientAuth` | [OAuthClientAuth](#oauthclientauth) | Client authentication used when calling the token endpoint. When unset, no client authentication fields are sent. |
| `additionalParams` | map&lt;string, [Expression](#expression)&gt; | Extra form parameters appended to the token request. Values are CEL expressions evaluated against the incoming request. |
| `authorizationLocation` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to place the exchanged token in the backend request. Defaults to the Authorization header with a "Bearer " prefix. The CEL `expression` source is not valid here (it cannot insert). |
| `cache` | [TokenCacheConfig](#tokencacheconfig) | Response cache configuration. Defaults to an in-memory cache with 8192 entries and a 300s TTL when the token endpoint omits `expires_in`. Set `maxEntries` to 0 to disable. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## CrossAppAccessAuth

| Field | Type | Description |
|---|---|---|
| `identityProvider` | [CrossAppAccessEndpoint](#crossappaccessendpoint) | Required. The user's IdP authorization server, used for the RFC 8693 token exchange. |
| `resourceAuthorizationServer` | [CrossAppAccessEndpoint](#crossappaccessendpoint) | Required. The resource authorization server, which exchanges the ID-JAG for an access token. |
| `audience` | string | Required. Identifier of the resource authorization server. The issued ID-JAG is bound to this audience. |
| `resources` | string[] | `resource` parameters naming the protected resource APIs. |
| `scopes` | string[] | `scope` values requested when obtaining the ID-JAG from the identity provider, sent space-delimited. |
| `accessTokenScopes` | string[] | `scope` values requested when exchanging the ID-JAG for an access token. When unset, inherits `scopes`. When empty, omits `scope`. |
| `subjectToken` | [CrossAppAccessSubjectToken](#crossappaccesssubjecttoken) | Subject token sent to the identity provider. Defaults to an OpenID Connect ID token read from the Authorization Bearer header. |
| `cache` | [TokenCacheConfig](#tokencacheconfig) | Response cache configuration. Defaults to an in-memory cache with 8192 entries and a 300s TTL when the token endpoint omits `expires_in`. Set `maxEntries` to 0 to disable. |

## BackendAuth

One of:

- object with `passthrough`: Forward the validated incoming JWT to the backend.
- object with `key`: Send a configured secret value, or a value computed from the request, to the backend. Exactly one of `value` or `expression` must be set.
- object with `gcp`: Authenticate to Google Cloud services.
- object with `aws`: Sign backend requests with AWS credentials.
- object with `azure`: Authenticate to Azure services.
- `"copilot"`: Authenticate to GitHub Copilot.
- object with `jwtSign`: Sign a short-lived JWT with a private key on each request.
- object with `oauthTokenExchange`: Use OAuth token exchange flows to obtain a backend access token.
- object with `crossAppAccess`: Use Cross App Access (Identity Assertion / ID-JAG) to obtain a backend access token.

| Field | Type | Description |
|---|---|---|
| `passthrough` | object | Required. |
| `passthrough.location` | [AuthorizationLocation](#authorizationlocation) | Where to place the forwarded credential in the backend request. |
| `key` | object | Required. |
| `key.value` | [FileOrInline](#fileorinline) | Secret value to send to the backend. File references are watched, so rotating the file reloads it without a restart. |
| `key.expression` | [Expression](#expression) | CEL expression evaluated against the request to produce the value to send. If it fails or does not return a string, the target location is cleared instead. |
| `key.location` | [AuthorizationLocation](#authorizationlocation) | Where to place the secret in the backend request. |
| `gcp` | [GcpAuth](#gcpauth) | Required. |
| `aws` | [AwsAuth](#awsauth) | Required. |
| `azure` | [AzureAuth](#azureauth) | Required. |
| `jwtSign` | [JwtSignAuth](#jwtsignauth) | Required. |
| `oauthTokenExchange` | [OAuthTokenExchangeAuth](#oauthtokenexchangeauth) | Required. |
| `crossAppAccess` | [CrossAppAccessAuth](#crossappaccessauth) | Required. |

## LocalConditionalPolicies_RateLimitSpec

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_RateLimitSpec](#localconditionalpolicy_ratelimitspec)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## LocalConditionalPolicies_RemoteRateLimit

| Field | Type | Description |
|---|---|---|
| `conditional` | [LocalConditionalPolicy_RemoteRateLimit](#localconditionalpolicy_remoteratelimit)[] | Required. conditional policy entries. An entry without a condition must be the final fallback. |

## RequestParking

Bounds requests held while an actor is waiting for capacity to resume.

| Field | Type | Description |
|---|---|---|
| `budget` | string | Default: `"5s"`. Maximum time to wait for the actor to become routable. |
| `max` | integer (uint) | Default: `1024`. Maximum concurrent requests that may wait for actor resumption. Set to 0 to disable parking. |
| `retryInterval` | string | Default: `"100ms"`. Initial delay between ResumeActor retries while parked. |
| `retryFactor` | number (double) | Default: `1.1`. Multiplier applied to the delay after each parked retry. |

## CredentialProvider

An inline credential-provider backend selected by credential URI authority.

| Field | Type | Description |
|---|---|---|
| `uriAuthority` | string | Required. Exact credential URI authority handled by this provider, such as `kubernetes.io`. |
| `target` | [SimpleBackendReferenceWithPolicies](#simplebackendreferencewithpolicies) | Required. Backend that resolves credentials and policies used when connecting to it. |
| `cacheTtl` | string | How long to reuse a fetched credential. Defaults to 5 minutes; `0s` disables caching. |

## BufferBody

| Field | Type | Description |
|---|---|---|
| `maxBytes` | integer (uint) | Maximum body size to buffer in bytes. |
| `failureMode` | [FailureMode2](#failuremode2) | Default: `"failClosed"`. Behavior when the body exceeds maxBytes: failClosed (reject) or failOpen (continue). |

## CompressionResponse

| Field | Type | Description |
|---|---|---|
| `compress` | [ResponseCompression](#responsecompression) | Compress response bodies sent to the client. Only textual content types with a known length of at least 32 bytes are compressed, so streamed responses are sent as-is. Responses that are already encoded, partial (`Content-Range`), or marked `no-transform` are never compressed. |

## CompressionRequest

| Field | Type | Description |
|---|---|---|
| `decompress` | [RequestDecompression](#requestdecompression) | Decompress request bodies after authorization, before route-level body-aware policies run and before forwarding. Gateway-phase policies observe the encoded body. |

## LocalEviction

Local/config eviction sub-policy with duration as string; mirrors `Eviction`.

| Field | Type | Description |
|---|---|---|
| `duration` | string | How long to evict an unhealthy backend. |
| `restoreHealth` | number (double) | Health score to restore when the backend returns from eviction. |
| `consecutiveFailures` | integer (int32) | Consecutive unhealthy responses required before eviction. |
| `healthThreshold` | number (double) | Health score threshold below which an unhealthy response can evict the backend. |

## InferenceRoutingDestinationMode

Controls how an endpoint-picker-selected destination is used.

One of:

- `"validated"`: Require the selected destination to match agentgateway's local service endpoints. Only IP destinations can be validated; a hostname destination is rejected.
- `"passthrough"`: Trust the selected destination directly without local endpoint validation. The destination may be an IP address or a DNS hostname.

## AIProvider

One of:

- object with `openAI`
- object with `gemini`
- object with `vertex`
- object with `anthropic`
- object with `bedrock`
- object with `azure`
- object with `copilot`
- object with `custom`

| Field | Type | Description |
|---|---|---|
| `openAI` | [OpenAIProvider](#openaiprovider) | Required. |
| `gemini` | [GeminiProvider](#geminiprovider) | Required. |
| `vertex` | [VertexProvider](#vertexprovider) | Required. |
| `anthropic` | [AnthropicProvider](#anthropicprovider) | Required. |
| `bedrock` | [BedrockProvider](#bedrockprovider) | Required. |
| `azure` | [AzureProvider](#azureprovider) | Required. |
| `copilot` | [CopilotProvider](#copilotprovider) | Required. |
| `custom` | [CustomProvider](#customprovider) | Required. |

## LocalConditionalPolicy_ExtAuthz

Shares these fields with [ExtAuthz](#extauthz), described there: `policies`, `protocol`, `failureMode`, `includeRequestHeaders`, `includeRequestBody`, `cache`.

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## LocalConditionalPolicy_ExtProc

Shares these fields with [ExtProc](#extproc), described there: `policies`, `failureMode`, `metadataContext`, `requestAttributes`, `responseAttributes`, `processingOptions`.

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## ExtProcFailureMode

One of:

- `"failClosed"`: Reject the request when the external processing service fails.
- `"failOpen"`: Continue the request when the external processing service fails.

## ProcessingOptions

| Field | Type | Description |
|---|---|---|
| `requestBodyMode` | [BodySendMode](#bodysendmode) | Default: `"fullDuplexStreamed"`. How request bodies are sent to the external processing service. |
| `responseBodyMode` | [BodySendMode](#bodysendmode) | Default: `"fullDuplexStreamed"`. How response bodies are sent to the external processing service. |
| `requestHeaderMode` | [HeaderSendMode](#headersendmode) | Default: `"send"`. Whether request headers are sent to the external processing service. |
| `responseHeaderMode` | [HeaderSendMode](#headersendmode) | Default: `"send"`. Whether response headers are sent to the external processing service. |
| `requestTrailerMode` | [TrailerSendMode](#trailersendmode) | Default: `"send"`. Whether request trailers are sent to the external processing service. |
| `responseTrailerMode` | [TrailerSendMode](#trailersendmode) | Default: `"send"`. Whether response trailers are sent to the external processing service. |
| `allowModeOverride` | boolean | Default: `false`. Whether the external processing service can change processing modes during a request. |

## LocalConditionalPolicy_LocalTransformationConfig

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |
| `request` | [LocalTransform](#localtransform) | Transform the request before it is forwarded. |
| `response` | [LocalTransform](#localtransform) | Transform the response before it is returned. |

## APIKey

Type: string

## Budget

A named budget attached to a standalone API key.

Usage is charged after an LLM response when the provider reports the tokens or cost required by
the configured unit. Requests with unavailable usage are logged but cannot be charged or blocked
retroactively.

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Stable name for this budget within its owning API key. |
| `limit` | [BudgetLimit](#budgetlimit) | Required. Maximum usage allowed during the window. |
| `window` | [BudgetWindow](#budgetwindow) | Rolling window over which usage will be accumulated. If unset, usage accumulates for the lifetime of the budget and is never reset. |
| `onBudgetExceeded` | [BudgetExceededAction](#budgetexceededaction) | Required. Action taken when the budget is exceeded. |

## APIKeyHash

Type: string

## HeaderValueMatch

One of:

- `"invalid"`
- object with `exact`
- object with `regex`

| Field | Type | Description |
|---|---|---|
| `exact` | string | Required. |
| `regex` | string | Required. |

## QueryValueMatch

One of:

- `"invalid"`
- object with `exact`
- object with `regex`

| Field | Type | Description |
|---|---|---|
| `exact` | string | Required. |
| `regex` | string | Required. |

## SecretFromFile

Same as [FileOrInline](#fileorinline).

## BedrockEndpointPreference

One of:

- `"runtimePreferred"`: Use Runtime, except for models the catalog lists as available only on Mantle.
- `"mantlePreferred"`: Use Mantle, except for models the catalog lists as available only on Runtime.
- `"mantleOnly"`: Always use Mantle for chat; unsupported models fail.
- `"runtimeOnly"`: Always use Runtime for chat; unsupported models fail.

## AzureResourceType

The type of Azure endpoint to connect to.

One of:

- `"openAI"`: Azure OpenAI Service endpoint: `{resourceName}.openai.azure.com`
- `"foundry"`: Azure AI Foundry: project endpoints at `{resourceName}.services.ai.azure.com`, or resource-level SystemOne at `{resourceName}.cognitiveservices.azure.com`. Uses `project_name` for paths like `/api/projects/{project}/openai/v1/...`.
- `"aiServices"`: Azure AI Foundry: project endpoints at `{resourceName}.services.ai.azure.com`, or resource-level SystemOne at `{resourceName}.cognitiveservices.azure.com`. Uses `project_name` for paths like `/api/projects/{project}/openai/v1/...`.

## LocalBuiltinModelAIProvider

One of:

- `"openai"` \| `"openAI"` \| `"gemini"` \| `"vertex"` \| `"anthropic"` \| `"bedrock"` \| `"azure"` \| `"copilot"`
- object with `reference`
- object with `custom`

| Field | Type | Description |
|---|---|---|
| `reference` | string | Required. |
| `custom` | [CustomProvider](#customprovider) | Required. |

## ProviderPreset

A named custom-provider configuration maintained by agentgateway.

These presets deliberately live beside `Provider`: both standalone and xDS
configuration expand them here, keeping endpoint and format behavior alike.

Type: `"cohere"` \| `"ollama"` \| `"baseten"` \| `"cerebras"` \| `"deepinfra"` \| `"deepseek"` \| `"groq"` \| `"huggingface"` \| `"mistral"` \| `"openrouter"` \| `"togetherai"` \| `"xai"` \| `"fireworks"` \| `"meta"` \| `"perplexity"` \| `"typesafe"` \| `"nebius"` \| `"coreweave"`

## PromptGuardStreamingMode

One of:

- `"Disabled"`: Do not apply prompt guards to streaming responses or realtime websocket messages.
- `"Enabled"`: Apply prompt guards to streaming responses and realtime websocket messages.

## RequestGuard

| Field | Type | Description |
|---|---|---|
| `rejection` | [RequestRejection](#requestrejection) | Default: `{"body": "The request was rejected due to inappropriate content", "status": 403}`. Response returned when the request is rejected. |
| `scope` | [ContentScope](#contentscope)[] | Default: `["systemPrompt", "messages", "toolOutput"]`. Which parts of the request this guard inspects. |

One of:

- object with `regex`: Apply regex-based masking or rejection rules.
- object with `webhook`: Call a webhook to evaluate the prompt.
- object with `openAIModeration`: Use OpenAI moderation to evaluate the prompt.
- object with `bedrockGuardrails`: Use AWS Bedrock Guardrails to evaluate the prompt.
- object with `googleModelArmor`: Use Google Model Armor to evaluate the prompt.
- object with `azureContentSafety`: Use Azure Content Safety to evaluate the prompt.

| Field | Type | Description |
|---|---|---|
| `regex` | [RegexRules](#regexrules) | Required. |
| `webhook` | [Webhook](#webhook) | Required. |
| `openAIModeration` | [Moderation](#moderation) | Required. |
| `bedrockGuardrails` | [BedrockGuardrails](#bedrockguardrails) | Required. |
| `googleModelArmor` | [GoogleModelArmor](#googlemodelarmor) | Required. |
| `azureContentSafety` | [AzureContentSafety](#azurecontentsafety) | Required. |

## ResponseGuard

| Field | Type | Description |
|---|---|---|
| `rejection` | [RequestRejection](#requestrejection) | Default: `{"body": "The request was rejected due to inappropriate content", "status": 403}`. Response returned when the LLM response is rejected. |
| `scope` | [ContentScope](#contentscope)[] | Default: `["messages"]`. Which parts of the response this guard inspects. |

One of:

- object with `regex`: Apply regex-based masking or rejection rules.
- object with `webhook`: Call a webhook to evaluate the response.
- object with `bedrockGuardrails`: Use AWS Bedrock Guardrails to evaluate the response.
- object with `googleModelArmor`: Use Google Model Armor to evaluate the response.
- object with `azureContentSafety`: Use Azure Content Safety to evaluate the response.

| Field | Type | Description |
|---|---|---|
| `regex` | [RegexRules](#regexrules) | Required. |
| `webhook` | [Webhook](#webhook) | Required. |
| `bedrockGuardrails` | [BedrockGuardrails](#bedrockguardrails) | Required. |
| `googleModelArmor` | [GoogleModelArmor](#googlemodelarmor) | Required. |
| `azureContentSafety` | [AzureContentSafety](#azurecontentsafety) | Required. |

## LocalLLMWeightedRouting

| Field | Type | Description |
|---|---|---|
| `targets` | [LocalLLMWeightedTarget](#localllmweightedtarget)[] | Required. Existing model names or names matched by wildcard model entries. |

## LocalLLMFailoverRouting

| Field | Type | Description |
|---|---|---|
| `targets` | [LocalLLMFailoverTarget](#localllmfailovertarget)[] | Required. Grouped by priority. Lower priority values are tried first. |

## LocalLLMConditionalRouting

| Field | Type | Description |
|---|---|---|
| `targets` | [LocalLLMConditionalTarget](#localllmconditionaltarget)[] | Required. Evaluated in order. The first matching condition selects the model. |

## VirtualModelCallout

Selects a virtual model's target by calling an external HTTP service.

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `headers` | map&lt;string, [Expression](#expression)&gt; | Headers to set on the callout request, computed from CEL expressions. Keys may be header names or the `:path`, `:method`, and `:authority` pseudo-headers. |
| `body` | [Expression](#expression) | CEL expression that computes the callout request body. Strings and bytes are used directly; other values are JSON-encoded. If unset, the original request body is forwarded. |
| `transformation` | map&lt;string, [Expression](#expression)&gt; | Required. CEL expressions that compute request payload fields from the callout response, overriding existing values. `callout.headers` holds the response headers and `callout.body` the decoded JSON response body. `model` is required and selects the target from `llm.models`. |
| `failureMode` | [VirtualModelCalloutFailureMode](#virtualmodelcalloutfailuremode) | Default: `"failClosed"`. Behavior when the callout fails, returns a non-2xx or non-JSON response, or selects an unknown model. Defaults to `failClosed`. |
| `cache` | [CacheConfig](#cacheconfig) | Reuse callout responses using CEL expressions as the cache key. On a cache hit, `transformation` is evaluated against the cached response. Keying on a session identifier makes routing sticky for that session. The TTL is evaluated with `callout` available, before `transformation` is applied. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## RateLimitType

One of:

- `"requests"`: Count each request as one unit.
- `"tokens"`: Count LLM token usage.

## DescriptorSet

Type: [DescriptorEntry](#descriptorentry)[]

## RemoteRateLimitFailureMode

Defines how the proxy behaves when the remote rate limit service is
unavailable or returns an error.

Defaults to `FailClosed`. When failing closed, a 500 Internal Server Error
is returned when the service is unavailable. When failing open, requests are
allowed through despite the service failure.

# Configuration

Both camelCase (`failOpen`, `failClosed`) and PascalCase (`FailOpen`,
`FailClosed`) are accepted in configuration files

One of:

- `"failClosed"`: Deny the request with a 500 status when the rate limit service is unavailable (default).
- `"FailClosed"`: Deny the request with a 500 status when the rate limit service is unavailable (default).
- `"failOpen"`: Allow the request through when the rate limit service is unavailable.
- `"FailOpen"`: Allow the request through when the rate limit service is unavailable.

## Model

| Field | Type | Description |
|---|---|---|
| `name` | string | Human-readable display name. |
| `status` | string | Lifecycle stage (alpha, beta, deprecated); absent means generally available. |
| `released` | string | Release date, as YYYY-MM-DD or YYYY-MM. |
| `endpoints` | string[] | Client endpoints the model serves; absent means a chat model. |
| `rates` | [Rates](#rates) | Base pricing rates for this model. |
| `tiers` | [Tier](#tier)[] | Pricing rules ordered by increasing context threshold within each service tier. |
| `tags` | string[] | Freeform capability/routing tags for this model. |
| `limits` | [Limits](#limits) | Token limits. |
| `modalities` | [Modalities](#modalities) | Supported input and output modalities. |
| `capabilities` | [Capabilities](#capabilities) | Supported features. Absent fields are unknown. |
| `reasoning` | [Reasoning](#reasoning) | How reasoning can be controlled. |

## LocalConditionalPolicy_DirectResponse

Shares these fields with [DirectResponse](#directresponse), described there: `body`, `bodyExpression`, `headers`, `status`.

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |

## Bytes

Type: array \| string

## Phase

One of:

- `"off"`: Do not run this processor for matching methods.
- `"request"`: Run before forwarding the MCP request.
- `"response"`: Run after the MCP response is available.
- `"full"`: Run with request and response context.

## FailureMode

One of:

- `"failClosed"`: Reject the request when the processor is unavailable.
- `"failOpen"`: Allow the request when the processor is unavailable.

## HeaderFilter

Allow/deny filter over request headers, mirroring ext_authz: empty `allowed`
forwards every header plus all pseudo-headers (`:authority`, `:method`, ...);
a non-empty `allowed` forwards only the listed names. `disallowed` always
wins. Header names match case-insensitively; pseudo-headers match exactly.

| Field | Type | Description |
|---|---|---|
| `allowed` | [HeaderOrPseudo](#headerorpseudo)[] | Headers to forward; an empty list forwards all headers. |
| `disallowed` | [HeaderOrPseudo](#headerorpseudo)[] | Headers to drop; takes precedence over the allow list. |

## SimpleChatCompletionMessage

SimpleChatCompletionMessage is a simplified chat message

| Field | Type | Description |
|---|---|---|
| `role` | string | Required. Message role, such as "system", "user", or "assistant". |
| `content` | string | Required. Message text content. |

## IdToken

Type: `"idToken"`

## AccessToken

Type: `"accessToken"`

## AwsAssumeRole

| Field | Type | Description |
|---|---|---|
| `roleArn` | string | Required. AWS IAM role ARN to assume. |
| `sessionName` | [AwsSessionName](#awssessionname) | Custom session name (RoleSessionName) for CloudTrail and Cost & Usage Report attribution. Either a static string or `{expression: ...}` with a CEL expression evaluated against each request. Max 64 chars, matching `[\w+=,.@-]`. If unset, the AWS SDK generates a random session name. |
| `tags` | [AwsSessionTag](#awssessiontag)[] | Session tags passed to STS AssumeRole for cost attribution. Once activated as cost allocation tags, each tag surfaces in the AWS Cost & Usage Report under `resourceTags/user:TagKey`. A tag value is either static (`value`) or a CEL expression evaluated against each request (`expression`). |
| `externalId` | string | Set when the role's trust policy requires `sts:ExternalId`. 2-1224 chars, matching `[\w+=,.@:/-]`. |

## AzureUserAssignedIdentity

One of:

- object with `clientId`
- object with `objectId`
- object with `resourceId`

| Field | Type | Description |
|---|---|---|
| `clientId` | string | Required. |
| `objectId` | string | Required. |
| `resourceId` | string | Required. |

## JwtSigningAlg

Type: `"RS256"` \| `"RS384"` \| `"RS512"` \| `"PS256"` \| `"ES256"` \| `"ES384"`

## OAuthGrantType

One of:

- `"tokenExchange"`: RFC 8693 token exchange; the subject token is sent as `subject_token`.
- `"jwtBearer"`: RFC 7523; the subject token is sent as the `assertion`.

## TokenSpec

| Field | Type | Description |
|---|---|---|
| `source` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where the token is read from in the incoming request. The CEL `expression` source is permitted (extraction only). |
| `tokenType` | string | Default: `"urn:ietf:params:oauth:token-type:access_token"`. RFC 8693 token type URN; when omitted defaults to access_token |

## ActorTokenSpec

| Field | Type | Description |
|---|---|---|
| `source` | [AuthorizationLocation](#authorizationlocation) | Required. Where the actor token is read from in the incoming request. The CEL `expression` source is permitted (extraction only). Unlike subject tokens, actor tokens have no default source. |
| `tokenType` | string | Default: `"urn:ietf:params:oauth:token-type:access_token"`. RFC 8693 actor token type URN; when omitted defaults to access_token and is still sent |
| `enforceMayAct` | boolean | Default: `false`. Enforce that the subject's `may_act` claim authorizes the actor before exchanging. |

## OAuthClientAuth

One of:

- [RawOAuthClientAuth](#rawoauthclientauth)
- [RawDefaultClientSecretBasicAuth](#rawdefaultclientsecretbasicauth)

## TokenCacheConfig

| Field | Type | Description |
|---|---|---|
| `maxEntries` | integer (uint) | Maximum number of token exchange responses to keep in the cache. Set to 0 to disable. |
| `defaultTtl` | string | TTL used when the token endpoint omits `expires_in`. Defaults to 300s. |

## CrossAppAccessEndpoint

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |
| `path` | string | Token endpoint path on the backend; defaults to "/". |
| `clientAuth` | [OAuthClientAuth](#oauthclientauth) | Required. Client authentication used when calling the token endpoint. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## CrossAppAccessSubjectToken

| Field | Type | Description |
|---|---|---|
| `source` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the subject token. Defaults to the Authorization Bearer header. |
| `tokenType` | string | RFC 8693 subject token type URI. Defaults to an OpenID Connect ID token. |

## LocalConditionalPolicy_RateLimitSpec

Shares these fields with [RateLimitSpec](#ratelimitspec), described there: `maxTokens`, `tokensPerFill`, `fillInterval`, `type`, `key`.

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |

## LocalConditionalPolicy_RemoteRateLimit

Shares these fields with [RemoteRateLimit](#remoteratelimit), described there: `domain`, `policies`, `descriptors`, `failureMode`.

| Field | Type | Description |
|---|---|---|
| `condition` | [Expression](#expression) | Must evaluate to true for this policy to execute. If unset, the policy is the fallback. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## SimpleBackendReferenceWithPolicies

| Field | Type | Description |
|---|---|---|
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when connecting to the service. |

One of:

- object with `service`: Service reference. Service must be defined in the top level services list.
- object with `host`: Hostname or IP address
- object with `backend`

| Field | Type | Description |
|---|---|---|
| `service` | object | Required. |
| `service.name` | [NamespacedHostname](#namespacedhostname) | Required. Name of the target Service, as defined in the top-level `services` list. |
| `service.port` | integer (uint16) | Required. Port on the target Service to route to. |
| `host` | string | Required. Hostname or IP address |
| `backend` | string | Required. Explicit backend reference. Backend must be defined in the top level backends list |

## FailureMode2

Type: `"failClosed"` \| `"failOpen"`

## ResponseCompression

| Field | Type | Description |
|---|---|---|
| `algorithms` | [CompressionAlgorithm](#compressionalgorithm)[] | Default: `["gzip"]`. Algorithms that may be negotiated with the client's Accept-Encoding header. When the client accepts several equally, the first listed wins. Defaults to gzip. |

## RequestDecompression

| Field | Type | Description |
|---|---|---|
| `algorithms` | [CompressionAlgorithm](#compressionalgorithm)[] | Default: `["gzip"]`. Algorithms decoded from request bodies. Bodies using any other (or more than one) encoding are forwarded untouched. Defaults to gzip. |

## OpenAIProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to OpenAI, overriding the model in the client request. |
| `moderation` | [OpenAIModeration](#openaimoderation) | Configuration for running OpenAI inline moderation on request input and generated output. |

## GeminiProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to Gemini, overriding the model in the client request. |

## VertexProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to Vertex AI, overriding the model in the client request. |
| `region` | string | Vertex AI region. Special values: `global` uses the global endpoint, while `us` and `eu` use restricted multi-region endpoints. Other values are treated as regional locations. |
| `projectId` | string | Required. Google Cloud project ID for Vertex AI. |

## AnthropicProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to Anthropic, overriding the model in the client request. |

## BedrockProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to Bedrock, overriding the model in the client request. |
| `region` | string | Required. AWS region for the Bedrock endpoint. |
| `guardrailIdentifier` | string | Identifier of the Bedrock guardrail to apply. |
| `guardrailVersion` | string | Version of the Bedrock guardrail to apply. |
| `endpointPreference` | [BedrockEndpointPreference](#bedrockendpointpreference) | Default: `"runtimePreferred"`. Which endpoint to prefer (Runtime vs Mantle). |

## AzureProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to Azure, overriding the model in the client request. |
| `resourceName` | string | Required. The Azure resource name used to construct the endpoint host. |
| `resourceType` | [AzureResourceType](#azureresourcetype) | Required. The type of Azure endpoint. Determines the host suffix. |
| `apiVersion` | string | Azure API version query parameter for the endpoint. |
| `projectName` | string | The Foundry project name for project-scoped OpenAI-compatible APIs. Used to construct paths: `/api/projects/{projectName}/openai/v1/...`. This is distinct from `resourceName` which is used for the host. |

## CopilotProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to GitHub Copilot, overriding the model in the client request. |

## CustomProvider

| Field | Type | Description |
|---|---|---|
| `model` | string | Model ID to send to the provider, overriding the model in the client request. |
| `providerOverride` | string | Provider identity for cost-catalog lookup and telemetry. Built-in named providers (cohere, mistral, ...) set this so their cost resolves under the right catalog key; a bare custom provider may set it to match a catalog entry. Falls back to "custom". |
| `formats` | [ProviderFormatConfig](#providerformatconfig)[] | Supported API payload formats and optional path overrides for this provider. |

## BodySendMode

One of:

- `"none"`: Do not send the body to the external processing service.
- `"buffered"`: Buffer and send the full body to the external processing service.
- `"bufferedPartial"`: Buffer and send the body up to the configured limit.
- `"fullDuplexStreamed"`: Stream the body bidirectionally with the external processing service.

## HeaderSendMode

One of:

- `"send"`: Send headers to the external processing service.
- `"skip"`: Do not send headers to the external processing service.

## TrailerSendMode

One of:

- `"send"`: Send trailers to the external processing service.
- `"skip"`: Do not send trailers to the external processing service.

## BudgetLimit

| Field | Type | Description |
|---|---|---|
| `unit` | [BudgetLimitUnit](#budgetlimitunit) | Required. |
| `amount` | [BudgetAmount](#budgetamount) | Required. |

## BudgetWindow

| Field | Type | Description |
|---|---|---|
| `rolling` | string | Required. Duration of the fixed usage window, for example `1h`, `24h`, or `30d`. Windows are aligned to the Unix epoch rather than starting with the first request: `1h` follows UTC clock hours, `24h` starts at midnight UTC, and `30d` uses consecutive 30-day periods rather than calendar months. |

## BudgetExceededAction

Type: `"Audit"` \| `"Block"`

## RequestRejection

| Field | Type | Description |
|---|---|---|
| `body` | [Bytes](#bytes) | Default: `"The request was rejected due to inappropriate content"`. Response body returned when content is rejected. |
| `status` | integer (uint16) | Default: `403`. HTTP status code returned when content is rejected. |
| `headers` | [HeaderModifier](#headermodifier) | Headers to add, set, or remove from the rejection response. |

## ContentScope

Which category of request or response content a prompt guard inspects.
Encrypted payloads are excluded. Signed response payloads are scanned but
a mask that would change them rejects the response instead.

One of:

- `"systemPrompt"`: The system/developer prompt.
- `"messages"`: Regular user/assistant message text and plaintext reasoning blocks.
- `"toolOutput"`: Tool call results.
- `"toolInput"`: Tool call arguments. In APIs that send tool arguments as opaque JSON, such as Completions, the arguments are masked as a single string, meaning a prompt guard has the potential to rewrite the arguments into invalid JSON.

## RegexRules

| Field | Type | Description |
|---|---|---|
| `action` | [Action](#action) | Default: `"mask"`. Action to take when a regex rule matches. |
| `rules` | [RegexRule](#regexrule)[] | Required. Regex or built-in patterns to evaluate. |

## Webhook

| Field | Type | Description |
|---|---|---|
| `target` | [SimpleBackendReferenceWithPolicies](#simplebackendreferencewithpolicies) | Required. Backend that receives guardrail webhook requests, and the backend policies (such as `backendTLS`) used when connecting to it. A `host` with an `https://` scheme enables TLS with system roots automatically. |
| `headers` | map&lt;string, [Expression](#expression)&gt; | Headers to set on the webhook request, computed from CEL expressions. Keys may be header names or the `:path`, `:method`, and `:authority` pseudo-headers; setting `:path` replaces the default `/request` / `/response` path. Expressions are evaluated against the original incoming request (like the `transformation` policy), so `request.*` and `jwt.*` refer to the client's request. |
| `forwardHeaderMatches` | [HeaderMatch](#headermatch)[] | Incoming request headers to forward to the webhook. |
| `failureMode` | [WebhookFailureMode](#webhookfailuremode) | Behavior when the webhook is unreachable or returns an error. Defaults to `failClosed`. |
| `action` | [RejectAuditAction](#rejectauditaction) | Whether to enforce the webhook's verdict or only observe it. Defaults to `reject` (enforce). |

## Moderation

| Field | Type | Description |
|---|---|---|
| `failureMode` | [WebhookFailureMode](#webhookfailuremode) | Behavior when the provider is unreachable or returns an error. Defaults to `failClosed`. |
| `model` | string | Moderation model to use. Defaults to `omni-moderation-latest`. |
| `action` | [RejectAuditAction](#rejectauditaction) | Whether to reject flagged content or only observe it. Defaults to `reject` (enforce). |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies used when calling the moderation provider. |

## BedrockGuardrails

Configuration for AWS Bedrock Guardrails integration.

| Field | Type | Description |
|---|---|---|
| `failureMode` | [WebhookFailureMode](#webhookfailuremode) | Behavior when the provider is unreachable or returns an error. Defaults to `failClosed`. |
| `guardrailIdentifier` | string | Required. The unique identifier of the guardrail |
| `guardrailVersion` | string | Required. The version of the guardrail |
| `region` | string | Required. AWS region where the guardrail is deployed |
| `action` | [RejectAuditAction](#rejectauditaction) | Whether to enforce the guardrail's verdict or only observe it. `reject` (the default) enforces the guardrail: a `BLOCKED` assessment rejects the request/response and an `ANONYMIZED` assessment masks the matched content, exactly as before. `audit` records successful assessments without enforcing their verdict. `audit` guarantees non-enforcement gateway-side even when the AWS resource is configured to `BLOCK`/`ANONYMIZE`. |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies for AWS authentication (optional, defaults to implicit AWS auth) |

## GoogleModelArmor

Configuration for Google Cloud Model Armor integration.

| Field | Type | Description |
|---|---|---|
| `failureMode` | [WebhookFailureMode](#webhookfailuremode) | Behavior when the provider is unreachable or returns an error. Defaults to `failClosed`. |
| `templateId` | string | Required. The template ID for the Model Armor configuration |
| `projectId` | string | Required. The GCP project ID |
| `location` | string | The GCP region (default: us-central1) |
| `action` | [RejectAuditAction](#rejectauditaction) | Whether to reject flagged content or only observe it. Defaults to `reject` (enforce). |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies for GCP authentication (optional, defaults to implicit GCP auth) |

## AzureContentSafety

Configuration for Azure Content Safety integration.

Uses the Azure AI Content Safety APIs to detect harmful content
and jailbreak attempts. The endpoint and authentication are shared
across all enabled features.

| Field | Type | Description |
|---|---|---|
| `failureMode` | [WebhookFailureMode](#webhookfailuremode) | Behavior when the provider is unreachable or returns an error. Defaults to `failClosed`. |
| `endpoint` | string | Required. The Azure Content Safety endpoint hostname (e.g., "<resource-name>.cognitiveservices.azure.com") |
| `action` | [RejectAuditAction](#rejectauditaction) | Whether to reject flagged content or only observe it. Defaults to `reject` (enforce). |
| `policies` | [SimpleLocalBackendPolicies](#simplelocalbackendpolicies) | Backend policies for Azure authentication (optional, defaults to implicit Azure auth). Key auth without a location uses the `Ocp-Apim-Subscription-Key` header. |
| `analyzeText` | [AnalyzeTextConfig](#analyzetextconfig) | Analyze Text configuration for detecting harmful content categories (Hate, SelfHarm, Sexual, Violence) and blocklist matches. |
| `detectJailbreak` | [DetectJailbreakConfig](#detectjailbreakconfig) | Detect Text Jailbreak configuration for detecting jailbreak attempts. Only applicable to request guards. |

## LocalLLMWeightedTarget

| Field | Type | Description |
|---|---|---|
| `model` | string | Required. Resolved against llm.models using the same wildcard matching as client requests. |
| `weight` | integer (uint) | Default: `1`. Relative proportion of traffic sent to this target model. Defaults to 1. |

## LocalLLMFailoverTarget

| Field | Type | Description |
|---|---|---|
| `model` | string | Required. Resolved against llm.models using the same wildcard matching as client requests. |
| `priority` | integer (uint) | Required. Groups targets for failover. Lower values are preferred. |

## LocalLLMConditionalTarget

| Field | Type | Description |
|---|---|---|
| `when` | [Expression](#expression) | Must evaluate to true for this target to be selected. Omit only on the final fallback target. |
| `model` | string | Required. Resolved against llm.models using the same wildcard matching as client requests. |

## VirtualModelCalloutFailureMode

One of:

- `"failClosed"`: Reject the request.
- object with `fallback`: Route to this model, which is resolved against llm.models, without applying `transformation`.

| Field | Type | Description |
|---|---|---|
| `fallback` | string | Required. |

## DescriptorEntry

| Field | Type | Description |
|---|---|---|
| `entries` | [KV](#kv)[] | Required. Descriptor key/value entries. Values are CEL expressions evaluated from the request. |
| `type` | [RateLimitType](#ratelimittype) | Default: `"requests"`. Whether this descriptor limits requests or LLM tokens. |
| `cost` | [Expression](#expression) | Determines the optional expression to determine the cost of the request. If unset, type `requests` defaults to `1`, and type `tokens` defaults to `llm.totalTokens`. If the expression fails to evaluate, the descriptor is skipped. Costs for type `requests` are evaluated during request processing. Costs for type `tokens` are evaluated upon request completion. |
| `limitOverride` | [Expression](#expression) | Determines the optional expression to determine the limit of the request. This tells the remote server what limit to apply to the request. Note: this does not specify the *cost* of the request, which is done by the `cost` field. The expression must evaluate to a map with `unit` and `requestsPerUnit` keys. For example: `{"unit":"second","requestsPerUnit":100}`. Valid units: second, minute, hour, day, month, year If the expression fails to evaluate, the descriptor is skipped. |

## Rates

| Field | Type | Description |
|---|---|---|
| `input` | [Money](#money) | Cost per 1M input (prompt) tokens. |
| `output` | [Money](#money) | Cost per 1M output (completion) tokens. |
| `cacheRead` | [Money](#money) | Cost per 1M tokens read from cache. |
| `cacheWrite` | [Money](#money) | Cost per 1M tokens written to cache. |
| `cacheWriteDetails` | map&lt;string, [Money](#money)&gt; | Cost per 1M tokens written to cache, keyed by non-default TTL (`1h`, `12h`). TTLs not set fall back to cacheWrite. |
| `reasoning` | [Money](#money) | Cost per 1M reasoning tokens. Falls back to the output rate if unset. |
| `inputAudio` | [Money](#money) | Cost per 1M input audio tokens. Falls back to the input rate if unset. |
| `outputAudio` | [Money](#money) | Cost per 1M output audio tokens. Falls back to the output rate if unset. |
| `perPage` | [Money](#money) | Cost per page, for document/OCR models. |
| `perAudioMinute` | [Money](#money) | Cost per minute of input audio, for models billed by duration (such as `whisper-1`). |

## Tier

| Field | Type | Description |
|---|---|---|
| `contextOver` | integer (uint64) | Context-token threshold above which this rule applies. Defaults to zero. |
| `serviceTier` | [PricingTier](#pricingtier) | Normalized served service tier; absent matches any service tier. |
| `rates` | [Rates](#rates) | Required. Pricing rates for this tier, overlaid on the base model rates. |

## Limits

| Field | Type | Description |
|---|---|---|
| `context` | integer (uint64) | Total context window, shared by input and output. |
| `input` | integer (uint64) | Maximum input tokens, when tighter than the context window allows. |
| `output` | integer (uint64) | Maximum output tokens. |

## Modalities

| Field | Type | Description |
|---|---|---|
| `input` | string[] | Input modalities, such as text, image, pdf, audio, or video. |
| `output` | string[] | Output modalities, such as text, image, audio, or video. |

## Capabilities

| Field | Type | Description |
|---|---|---|
| `reasoning` | boolean | Whether the model supports reasoning. |
| `structuredOutput` | boolean | Whether the model supports JSON Schema structured outputs. |
| `toolCall` | boolean | Whether the model supports tool calling. |
| `temperature` | boolean | Whether the model accepts the temperature parameter. |

## Reasoning

| Field | Type | Description |
|---|---|---|
| `toggle` | boolean | Whether reasoning can be turned on and off. |
| `effort` | string[] | Accepted effort levels. |
| `budgetTokens` | [BudgetTokens](#budgettokens) | Accepted reasoning token budget range. |

## AwsSessionName

Session name (RoleSessionName) in configuration form: a static string, or a
CEL expression evaluated against each request. Untagged, so a plain string
keeps its existing meaning.

One of:

- string: Static session name.
- object with `expression`: CEL expression evaluated against each request to produce the session name, for example `jwt.sub` or `request.headers["x-team"]`. If the expression does not produce a valid session name at request time, the request is rejected.

| Field | Type | Description |
|---|---|---|
| `expression` | [Expression](#expression) | Required. |

## AwsSessionTag

An AWS STS session tag passed to AssumeRole for cost attribution.
Exactly one of `value` and `expression` must be set.

| Field | Type | Description |
|---|---|---|
| `key` | string | Required. Tag key. |
| `value` | string | Static tag value. |
| `expression` | [Expression](#expression) | CEL expression evaluated against each request to produce the tag value, for example `jwt.sub` or `request.headers["x-app"]`. If the expression does not produce a valid tag value at request time, the request is rejected. |

## RawOAuthClientAuth

One of:

- object with `clientId`, `clientSecret`, `method`: `client_id`/`client_secret` sent in the HTTP Basic Authorization header (RFC 6749 §2.3.1).
- object with `clientId`, `clientSecret`, `method`: `client_id`/`client_secret` sent in the request form body.
- object with `clientId`, `signingKey`, `certificate`, `certificateHeader`, `alg`, `kid`, `assertionAudience`, `method`: `privateKeyJwt` client assertion (RFC 7523).

| Field | Type | Description |
|---|---|---|
| `clientId` | string | Required. `client_id` parameter identifying the gateway at the authorization server. |
| `clientSecret` | [FileOrInline](#fileorinline) | Required. |
| `method` | `"clientSecretBasic"` | Required. |
| `clientId` | string | Required. `client_id` parameter identifying the gateway at the authorization server. |
| `clientSecret` | [FileOrInline](#fileorinline) |  |
| `method` | `"clientSecretPost"` | Required. |
| `clientId` | string | Required. `client_id` parameter identifying the gateway at the authorization server. |
| `signingKey` | [FileOrInline](#fileorinline) | Required. PEM-encoded private signing key (RSA or EC, matching `alg`). |
| `certificate` | [FileOrInline](#fileorinline) | PEM-encoded X.509 certificate chain, leaf first. The leaf public key must correspond to `signing_key` for token endpoints to validate assertions. A mismatch or comparison failure is logged and does not prevent loading. |
| `certificateHeader` | [CertificateHeader](#certificateheader) | JWS certificate header emitted from `certificate`. Required when `certificate` is set. |
| `alg` | [JwtSigningAlg](#jwtsigningalg) | Default: `"RS256"`. |
| `kid` | string |  |
| `assertionAudience` | string | Required. |
| `method` | `"privateKeyJwt"` | Required. |

## RawDefaultClientSecretBasicAuth

| Field | Type | Description |
|---|---|---|
| `clientId` | string | Required. `client_id` parameter identifying the gateway at the authorization server. |
| `clientSecret` | [FileOrInline](#fileorinline) | Required. OAuth 2.0 client secret sent via HTTP Basic auth to the authorization server. |

## CompressionAlgorithm

An HTTP content coding supported by the compression policy.

Type: `"gzip"` \| `"brotli"` \| `"deflate"` \| `"zstd"`

## OpenAIModeration

| Field | Type | Description |
|---|---|---|
| `model` | string | Default: `"omni-moderation-latest"`. The moderation model to use. Defaults to `omni-moderation-latest`. |
| `policy` | [OpenAIModerationPolicy](#openaimoderationpolicy) | Policies to apply to request input and generated output. |

## ProviderFormatConfig

| Field | Type | Description |
|---|---|---|
| `type` | [ProviderFormat](#providerformat) | Required. Upstream API shape this custom provider says it accepts. |
| `path` | string | Optional path override for this specific upstream format. |

## BudgetLimitUnit

Type: `"USD"` \| `"Tokens"`

## BudgetAmount

Type: number (double)

## Action

One of:

- `"mask"`: Replace matching content with masked text.
- `"reject"`: Reject the request or response when content matches.
- `"audit"`: Observe mode: record what the guard would have done (metrics + structured log) but never block or mask — the content always passes through.

## RegexRule

One of:

- object with `builtin`: Use a built-in sensitive data pattern.
- object with `pattern`: Use a custom regular expression.

| Field | Type | Description |
|---|---|---|
| `builtin` | [Builtin](#builtin) | Required. Built-in pattern name. |
| `pattern` | string | Required. Regular expression pattern to evaluate. |

## WebhookFailureMode

Defines how the proxy behaves when a guardrail provider is unreachable or
returns an error.

Defaults to `failClosed`. When failing closed, the error is propagated and
the LLM request is rejected. When failing open, the request is allowed
through despite the provider failure.

One of:

- `"failClosed"`: Reject the request when the guardrail provider is unavailable (default).
- `"failOpen"`: Allow the request through when the guardrail provider is unavailable.

## RejectAuditAction

Action for guards that cannot mask (only reject or observe). Bedrock,
webhook, OpenAI moderation, Google Model Armor, and Azure Content Safety
decide *what* they flag; the gateway only chooses whether to enforce that
verdict or merely record it.

One of:

- `"reject"`: Enforce the guard's native verdict (block, or — for Bedrock — anonymize). This is the default and preserves the enforcing behavior.
- `"audit"`: Observe mode: invoke the guard and record its verdict (metrics + structured log) but never block or mask — the content always passes through.

## AnalyzeTextConfig

Configuration for the Analyze Text API.

| Field | Type | Description |
|---|---|---|
| `severityThreshold` | integer (int32) | Severity threshold (0-6 for FourSeverityLevels). Content at or above this level is blocked. Default: 2. |
| `apiVersion` | string | API version to use (default: "2024-09-01") |
| `blocklistNames` | string[] | Blocklist names to check against |
| `haltOnBlocklistHit` | boolean | When true, further analysis stops if a blocklist is hit |

## DetectJailbreakConfig

Configuration for the Detect Jailbreak API.

| Field | Type | Description |
|---|---|---|
| `apiVersion` | string | API version to use (default: "2024-02-15-preview") |

## KV

| Field | Type | Description |
|---|---|---|
| `key` | string | Required. Descriptor entry key sent to the remote rate limit service. |
| `value` | string | Required. CEL expression used to compute the descriptor entry value. |

## Money

Type: string

## PricingTier

One of:

- `"standard"` \| `"flex"` \| `"priority"` \| `"reserved"` \| `"ultrafast"` \| `"fast"`

## BudgetTokens

| Field | Type | Description |
|---|---|---|
| `min` | integer (uint64) | Minimum reasoning token budget. |
| `max` | integer (uint64) | Maximum reasoning token budget. |

## CertificateHeader

One of:

- `"x5c"`: Send the X.509 certificate chain in `x5c`.
- `"x5t#S256"`: Send the leaf certificate's SHA-256 thumbprint in `x5t#S256`.

## OpenAIModerationPolicy

| Field | Type | Description |
|---|---|---|
| `input` | [OpenAIModerationConfig](#openaimoderationconfig) | Policy for request input moderation. |
| `output` | [OpenAIModerationConfig](#openaimoderationconfig) | Policy for generated output moderation. |

## ProviderFormat

A custom provider's advertised upstream wire format.

Unlike `InputFormat`, this describes what the backend accepts, not what the
client sent. Unlike `RouteType`, it is only for LLM payload endpoints that
can be converted or passed through; generic routes such as models,
passthrough, and detect do not have a `ProviderFormat`.

Type: `"completions"` \| `"messages"` \| `"responses"` \| `"embeddings"` \| `"anthropicTokenCount"` \| `"generateContent"` \| `"geminiCountTokens"` \| `"realtime"` \| `"rerank"` \| `"decisions"` \| `"systemOne"`

## Builtin

One of:

- `"ssn"`: U.S. Social Security number pattern.
- `"creditCard"`: Credit card number pattern.
- `"phoneNumber"`: Phone number pattern.
- `"email"`: Email address pattern.
- `"caSin"`: Canadian Social Insurance Number pattern.

## OpenAIModerationConfig

| Field | Type | Description |
|---|---|---|
| `mode` | [OpenAIModerationMode](#openaimoderationmode) | Required. |

## OpenAIModerationMode

Type: `"score"` \| `"block"`

## frontend.policy

`frontendPolicies.<id>`. ID: Field name.

One of:

- [LocalFrontendPolicies.http](#localfrontendpolicies)
- [LocalFrontendPolicies.tls](#localfrontendpolicies)
- [LocalFrontendPolicies.tcp](#localfrontendpolicies)
- [LocalFrontendPolicies.networkAuthorization](#localfrontendpolicies)
- [LocalFrontendPolicies.networkExtAuthz](#localfrontendpolicies)
- [LocalFrontendPolicies.substrateEgressActorResolution](#localfrontendpolicies)
- [LocalFrontendPolicies.proxy](#localfrontendpolicies)
- [LocalFrontendPolicies.proxyProtocol](#localfrontendpolicies)
- [LocalFrontendPolicies.connect](#localfrontendpolicies)
- [LocalFrontendPolicies.accessLog](#localfrontendpolicies)
- [LocalFrontendPolicies.logging](#localfrontendpolicies)
- [LocalFrontendPolicies.tracing](#localfrontendpolicies)

## llm.policy

`llm.policies.<id>`. Manage `apiKey.keys` through `llm.apiKey`. ID: Field name, such as `apiKey`.

One of:

- [LocalLLMPolicy.oidc](#localllmpolicy)
- [LocalLLMPolicy.jwtAuth](#localllmpolicy)
- [LocalLLMPolicy.authorization](#localllmpolicy)
- [LocalLLMPolicy.extAuthz](#localllmpolicy)
- [LocalLLMPolicy.extProc](#localllmpolicy)
- [LocalLLMPolicy.cors](#localllmpolicy)
- [LocalLLMPolicy.transformations](#localllmpolicy)
- [LocalLLMPolicy.basicAuth](#localllmpolicy)
- object with `location`, `mode`: Manage keys through llm.apiKey resources.
- [LocalLLMPolicy.guardrails](#localllmpolicy)
- [LocalLLMPolicy.localRateLimit](#localllmpolicy)
- [LocalLLMPolicy.remoteRateLimit](#localllmpolicy)
- [LocalLLMPolicy.timeout](#localllmpolicy)
- [LocalLLMPolicy.retry](#localllmpolicy)

| Field | Type | Description |
|---|---|---|
| `location` | [AuthorizationLocation](#authorizationlocation) | Default: `{"header": {"name": "authorization", "prefix": "Bearer "}}`. Where to read the API key from in incoming requests. |
| `mode` | [APIKeyMode](#apikeymode) | Default: `"optional"`. Controls whether requests must include a valid API key. |

## llm.settings

`llm.gateways`, `llm.port`, `llm.tls`. ID: `default`.

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches the LLM routes to named gateways. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. When omitted and a gateway named `default` exists, the LLM API routes attach to it unless `port` is set. |
| `port` | integer (uint16) | Defines the port to serve the LLM routes under. Deprecated; use `gateways` instead. |
| `tls` | [LocalTLSServerConfig](#localtlsserverconfig) | Defines the TLS settings to serve the LLM routes under when using `port`. Deprecated; use `gateways` instead. |

## mcp.policy

`mcp.policies.<id>`. ID: Field name.

One of:

- [FilterOrPolicy.requestHeaderModifier](#filterorpolicy)
- [FilterOrPolicy.responseHeaderModifier](#filterorpolicy)
- [FilterOrPolicy.requestRedirect](#filterorpolicy)
- [FilterOrPolicy.urlRewrite](#filterorpolicy)
- [FilterOrPolicy.requestMirror](#filterorpolicy)
- [FilterOrPolicy.directResponse](#filterorpolicy)
- [FilterOrPolicy.cors](#filterorpolicy)
- [FilterOrPolicy.mcpAuthorization](#filterorpolicy)
- [FilterOrPolicy.mcpGuardrails](#filterorpolicy)
- [FilterOrPolicy.authorization](#filterorpolicy)
- [FilterOrPolicy.mcpAuthentication](#filterorpolicy)
- [FilterOrPolicy.a2a](#filterorpolicy)
- [FilterOrPolicy.ai](#filterorpolicy)
- [FilterOrPolicy.backendTLS](#filterorpolicy)
- [FilterOrPolicy.backendTunnel](#filterorpolicy)
- [FilterOrPolicy.backendAuth](#filterorpolicy)
- [FilterOrPolicy.localRateLimit](#filterorpolicy)
- [FilterOrPolicy.remoteRateLimit](#filterorpolicy)
- [FilterOrPolicy.jwtAuth](#filterorpolicy)
- [FilterOrPolicy.oidc](#filterorpolicy)
- [FilterOrPolicy.basicAuth](#filterorpolicy)
- [FilterOrPolicy.apiKey](#filterorpolicy)
- [FilterOrPolicy.extAuthz](#filterorpolicy)
- [FilterOrPolicy.extProc](#filterorpolicy)
- [FilterOrPolicy.substrateIngress](#filterorpolicy)
- [FilterOrPolicy.substrateEgress](#filterorpolicy)
- [FilterOrPolicy.transformations](#filterorpolicy)
- [FilterOrPolicy.csrf](#filterorpolicy)
- [FilterOrPolicy.buffer](#filterorpolicy)
- [FilterOrPolicy.compression](#filterorpolicy)
- [FilterOrPolicy.timeout](#filterorpolicy)
- [FilterOrPolicy.retry](#filterorpolicy)
- [FilterOrPolicy.delay](#filterorpolicy)

## mcp.settings

`mcp.gateways`, `mcp.port`, `mcp.statefulMode`, `mcp.prefixMode`, `mcp.failureMode`, `mcp.sseKeepAlive`, `mcp.dnsRebindingProtection`, `mcp.server`. ID: `default`.

Shares these fields with [LocalSimpleMcpConfig](#localsimplemcpconfig), described there: `gateways`, `port`, `statefulMode`, `prefixMode`, `failureMode`, `sseKeepAlive`, `dnsRebindingProtection`, `server`.

## modelCatalog

`base` and `custom` catalogs, merged ahead of `config.modelCatalog[]`. ID: `default`.

| Field | Type | Description |
|---|---|---|
| `base` | [Catalog](#catalog) | Base model catalog. |
| `custom` | [Catalog](#catalog) | Custom model catalog, taking precedence over the base catalog. |

## traffic.gateway

`gateways.<id>` with a required `name` field. ID: `name`.

Shares these fields with [LocalGateway](#localgateway), described there: `port`, `bindAddress`, `protocol`, `listeners`, `tls`, `oidc`, `jwtAuth`, `authorization`, `extAuthz`, `extProc`, `cors`, `transformations`, `basicAuth`, `apiKey`.

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this gateway. |

## traffic.route

An item of `routes[]` with a required `name` field. ID: `name`.

Shares these fields with [LocalAttachedRoute](#localattachedroute), described there: `gateways`, `namespace`, `ruleName`, `hostnames`, `matches`, `policies`, `backends`.

| Field | Type | Description |
|---|---|---|
| `name` | string | Required. Name identifying this route. |

## traffic.tcpRoute

An item of `tcpRoutes[]` with a required `name` field. ID: `name`.

| Field | Type | Description |
|---|---|---|
| `gateways` | [LocalGatewayRefs](#localgatewayrefs) | Attaches this route to named TCP/TLS gateways or gateway listeners. This can take the form of `<gateway-name>` or `<gateway-name>/<listener-name>` to attach to a specific listener within a gateway. If unset, the 'default' gateway will be used. |
| `name` | string | Required. Name identifying this route. |
| `namespace` | string | Namespace scoping this route. |
| `ruleName` | string | Specific rule within this route. |
| `hostnames` | string[] | Can be a wildcard |
| `policies` | [TCPFilterOrPolicy](#tcpfilterorpolicy) | TCP-level policies applied to traffic on this route. |
| `backends` | [LocalTCPRouteBackend](#localtcproutebackend)[] | Weighted backends this TCP route forwards traffic to. |

## ui.policy

`ui.policies.<id>`. ID: Field name.

One of:

- [LocalUIPolicy.cors](#localuipolicy)
- [LocalUIPolicy.oidc](#localuipolicy)
- [LocalUIPolicy.jwtAuth](#localuipolicy)
- [LocalUIPolicy.authorization](#localuipolicy)
- [LocalUIPolicy.extAuthz](#localuipolicy)
- [LocalUIPolicy.basicAuth](#localuipolicy)
- [LocalUIPolicy.apiKey](#localuipolicy)
- [LocalUIPolicy.csrf](#localuipolicy)

## Resource kinds

Names for single items when resources are stored outside the config file. Kinds with their own fields have a section above.

| Kind | Fields of | Description |
|---|---|---|
| `llm.apiKey` | [LocalAPIKey](#localapikey) | An item of `llm.policies.apiKey.keys[]`. Metadata prefixed with `agentgateway.dev/` is managed by agentgateway. ID: Generated, and stored in `metadata` under `agentgateway.dev/id`. |
| `llm.model` | [LocalLLMModels](#localllmmodels) | An item of `llm.models[]`. ID: `id`, or `name` if unset. |
| `llm.provider` | [LocalLLMProvider](#localllmprovider) | An item of `llm.providers[]`. ID: `name`. |
| `llm.virtualModel` | [LocalLLMVirtualModel](#localllmvirtualmodel) | An item of `llm.virtualModels[]`. ID: `name`. |
| `mcp.target` | [LocalMcpTarget](#localmcptarget) | An item of `mcp.targets[]`. ID: `name`. |
