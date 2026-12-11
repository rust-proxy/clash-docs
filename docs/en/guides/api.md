# REST API & External Controller

ClashRS exposes a Clash-compatible HTTP/WebSocket control API over TCP and/or local IPC (Unix Domain Socket on Unix, Named Pipe on Windows).

## Transports, Authentication & Security

### TCP Listener (`external-controller`)

- A leading colon such as `:9090` expands to `127.0.0.1:9090`.
- **Non-loopback safety enforcement**: Binding to any non-loopback address (e.g. `0.0.0.0:9090`) **requires both** a non-empty `secret` and explicit CORS origins (`external-controller-cors` or `cors-allow-origins`), or startup fails.
- **Authentication**: When `secret` is non-empty, send `Authorization: Bearer <secret>` on HTTP requests, or `?token=<secret>` on WebSocket upgrades. `/ui`, `/ui/*`, and CORS preflight `OPTIONS` requests (with an `Origin` header) are exempt. With MCP on, `/mcp` also accepts OAuth access tokens from local AI agents, and the OAuth endpoints skip the secret check but answer loopback hosts only; see [MCP & AI Assistant](mcp.md).
- **CORS**: Allows `GET`, `POST`, `PUT`, and `PATCH` (note: `DELETE` is not currently included in the CORS allow-methods list), headers `Authorization` and `Content-Type`, and `allow-private-network: true` by default.

### IPC Listener (`external-controller-ipc` / `--controller-ipc`)

- **Unix**: Unix Domain Socket (parent directory created automatically; stale socket file removed before bind).
- **Windows**: Named Pipe (e.g. `\\.\pipe\clash-rs`), secured by Windows SDDL (`--controller-pipe-sddl` or `LISTEN_NAMEDPIPE_SDDL`; defaults to `D:(A;;GRGW;;;BU)(A;;GRGW;;;SY)`).
- **No bearer-token auth**: IPC relies on OS filesystem/pipe ACLs rather than `secret`.
- Can run simultaneously alongside the TCP listener.

### MCP (`mcp.enable`)

By default (`mcp.enable: true`), the controller also serves the MCP endpoint `/mcp`, the OAuth endpoints AI agents sign in with, and `/mcp/clients` for managing authorized agents. These routes have their own CORS rules: they also allow `DELETE` and the `MCP-Protocol-Version`, `Mcp-Method` and `Mcp-Name` headers. See [MCP & AI Assistant](mcp.md).

### Automatic WebSocket Path Rewriting

Any request carrying WebSocket upgrade headers (`Connection: upgrade` and `Upgrade: websocket`) for a path not starting with `/ws` is automatically rewritten internally to `/ws<path>` (preserving query parameters). Both `/connections` and `/ws/connections` work seamlessly for WebSocket clients.

---

## Endpoints Reference

### System & Dashboard

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/` | Health check; returns `{"hello": "clash-rs"}`. |
| `GET` | `/version` | Returns `{"version": "<version>", "meta": false}` (and optional `commit` when non-empty). |
| `POST` | `/restart` | Restarts the process after 1 second (preserves CLI args & env). Returns `{"status": "ok"}`. **Returns `409 Conflict` in `--service-mode`.** |
| `GET` | `/ui`, `/ui/`, `/ui/{*path}` | Serves `external-ui` static files or falls back to the embedded dashboard (`dashboard` feature). No auth required. |

### Configuration & GeoData

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/configs` | Returns current runtime summary (`port`, `socks-port`, `redir-port`, `tproxy-port`, `mixed-port`, `bind-address`, `mode`, `log-level`, `ipv6`, `unified-delay`, `allow-lan`, `listeners`, `lan-ips`, `dns-listen`). |
| `PUT` | `/configs` | Full configuration reload. JSON body `{"path"?: string, "payload"?: string}`: uses `payload` YAML directly if given, else loads `path` (validated by `SafePaths`), else reloads the startup config file. Returns `204 No Content`. |
| `PATCH` | `/configs` | Runtime partial update for `port`, `socks-port`, `redir-port`, `tproxy-port`, `mixed-port`, `bind-address`, `mode`, `log-level`, `ipv6`, `unified-delay`, `allow-lan`. Listener port/bind changes restart listeners. Returns `202 Accepted`. |
| `POST` | `/configs/geo` | Updates GeoData databases (Country MMDB, ASN MMDB, GeoSite; 60s timeout, atomic write with rollback) and flushes DNS cache. Returns `204 No Content`. |
| `POST` | `/upgrade/geo` | Mihomo-compatible alias for `POST /configs/geo`. |

### Proxies & Proxy Groups

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/proxies` | Lists all proxies and proxy groups (`{"proxies": {...}}`). |
| `GET` | `/proxies/{name}` | Details for a single proxy or group (`404` if missing). |
| `PUT` | `/proxies/{name}` | Selects an item in a `select` group (or pins/unpins a `url-test` group). Body: `{"name": "<target>"}`. Persists when `profile.store-selected: true`. Returns `202 Accepted`. |
| `GET` | `/proxies/{name}/delay` | Latency test for a proxy or group. Required query params: `?url=<test_url>&timeout=<ms>`. Returns `{"delay": <ms>, "overall": <ms>}`. |
| `GET` | `/group` | Lists all proxy groups (`{"proxies": [...]}`). |
| `GET` | `/group/{name}` | Details for a single proxy group (`404` if not a group). |
| `GET` | `/group/{name}/delay` | Tests all members in a group. Required query params: `?url=<test_url>&timeout=<ms>`. Returns `{"<group_name>": <ms>}`. |

### Providers

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/providers/proxies` | Lists all proxy providers (`{"providers": {...}}`). |
| `GET` | `/providers/proxies/{provider}` | Single proxy provider details. |
| `PUT` | `/providers/proxies/{provider}` | Triggers refresh of the proxy provider (`202 Accepted`). |
| `GET` | `/providers/proxies/{provider}/healthcheck` | Triggers health check for the provider (`202 Accepted`). |
| `GET` | `/providers/proxies/{provider}/{proxy}` | Details for a specific proxy inside a provider. |
| `GET` | `/providers/proxies/{provider}/{proxy}/healthcheck` | Tests latency of a specific proxy inside a provider (`?url=...&timeout=...`). |
| `GET` | `/providers/rules` | Lists all rule providers (`{"providers": {...}}`). |
| `GET` | `/providers/rules/{provider}` | Single rule provider details. |
| `PUT` | `/providers/rules/{provider}` | Refreshes the rule provider (`202 Accepted`). |
| `GET` | `/providers/rules/{provider}/rules` | **ClashRS extension**: lists the first 500 rules in the provider (`{"rules": [...]}`). |
| `GET` | `/providers/rules/{provider}/match` | **ClashRS extension**: tests whether `?target=<host:port>` matches the provider (`{"match": <bool>}`). |

### Rules, Connections, Flows & Telemetry

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/rules` | Lists active routing rules (`{"rules": [...]}`). |
| `GET` | `/connections` | HTTP snapshot of active connections; WebSocket upgrade streams snapshots (optional `?interval=<secs>`, default `1`). |
| `DELETE` | `/connections` | Closes all active connections. |
| `DELETE` | `/connections/{id}` | Closes a single connection by UUID. |
| `GET` | `/flows` | **ClashRS extension**: aggregated flow stats grouped by `(dst_host, dst_port, protocol)`. Query params: `?top=<1..=500>` (default `20`), `?include_closed=<bool>` (default `true`). Supports WebSocket (`?interval=<secs>`, default `5`). |
| `GET` | `/memory` | HTTP returns `{"inuse": <bytes>, "oslimit": <bytes>}`; WebSocket streams updates (`?interval=<secs>`, default `1`; `oslimit` is `0` over WS). |
| `GET` (WS) | `/traffic` (or `/ws/traffic`) | WebSocket stream emitting `{"up": <B/s>, "down": <B/s>}` every second. |
| `GET` (WS) | `/logs` (or `/ws/logs`) | WebSocket stream emitting `LogEvent` JSON messages. |
| `GET` | `/user-stats` | **ClashRS extension**: returns and resets per-`inboundUser` traffic counters (`{"<user>": {"upload": <bytes>, "download": <bytes>}}`). |

### Cache & DNS

| Method | Path | Description |
| --- | --- | --- |
| `POST` | `/cache/fakeip/flush` | Flushes the Fake-IP mapping table (`400` if Fake-IP is disabled; `204` on success). |
| `POST` | `/cache/dns/flush` | Flushes the DNS response cache (`204 No Content`). |
| `GET` | `/dns/query` | Queries the built-in DNS resolver (`400` in system-resolver mode). Required query params: `?name=<domain>&type=<RRType>` (invalid `type` defaults to `A`). Returns DoH-JSON (`Status`, `Question`, `Answer`, etc.). |

## Quick `curl` Examples

```bash
# Check version
curl -H "Authorization: Bearer change-me" http://127.0.0.1:9090/version

# Switch routing mode at runtime
curl -X PATCH http://127.0.0.1:9090/configs \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"mode": "global"}'

# Switch selected node in group PROXY
curl -X PUT http://127.0.0.1:9090/proxies/PROXY \
  -H "Authorization: Bearer change-me" \
  -H "Content-Type: application/json" \
  -d '{"name": "vless-reality"}'

# Query built-in DNS over Unix Domain Socket
curl --unix-socket /tmp/clash-rs.sock \
  "http://localhost/dns/query?name=example.com&type=A"
```
