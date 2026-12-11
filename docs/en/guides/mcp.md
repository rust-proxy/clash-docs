# MCP & AI Assistant

ClashRS includes a [Model Context Protocol](https://modelcontextprotocol.io/) (MCP) server, so AI agents such as Claude Code can inspect and control a running core: explain how a destination is routed, look at failed connections, suggest rules, switch nodes and more. The built-in dashboard also has an **AI Assistant** page that chats with a model of your choice through the same tools.

The server is served by the external controller at `/mcp`. It speaks MCP protocol version `2026-07-28` (stateless Streamable HTTP) and still answers clients on older versions.

## Enabling

MCP is compiled into the default (`standard`) build and is on whenever `external-controller` is set. To turn it off:

```yaml
mcp:
  enable: false
```

| Key | Type | Default | Description |
| --- | --- | --- | --- |
| `mcp.enable` | `bool` | `true` | Serve MCP at `/mcp` on the external controller, plus the OAuth endpoints agents use to sign in. |

There is no separate listener: MCP uses the `external-controller` address. Authorized agents are saved in `mcp.yaml` in the working directory (`-d`), together with the key that signs their tokens. The file is created with mode `0600` when the first agent is authorized; delete it to revoke every agent at once.

## Who Can Call `/mcp`

| Caller | How it authenticates | Where from |
| --- | --- | --- |
| Dashboards and scripts | `Authorization: Bearer <secret>` with the controller `secret`; full access | Anywhere the controller listens |
| AI agents (Claude Code, other MCP clients) | OAuth 2.1 access token, after you approve the agent in the browser | This machine only: the request must use a `localhost`, `127.0.0.1` or `[::1]` host |
| Anyone, when no `secret` is set | No authentication; full access, including write and admin tools | This machine only, and only native clients or pages served from a loopback address; a controller without a secret cannot bind a public address |

The OAuth endpoints (`/.well-known/oauth-protected-resource`, `/.well-known/oauth-authorization-server`, `/oauth/authorize`, `/oauth/token`) skip the controller secret check and also answer loopback hosts only.

## Connecting an AI Agent

Point the agent at the controller's `/mcp` URL on this machine. For Claude Code:

```sh
claude mcp add --transport http clash-rs http://127.0.0.1:9090/mcp
```

When the controller has a `secret`, the agent opens an approval page served by ClashRS on first use. Without a `secret`, local agents connect with full access and skip this page; set a `secret` if you want to approve agents and limit their access.

1. The page shows the agent's name and the site its metadata came from.
2. Choose the access to grant. Read access is always included; **write** and **admin** are opt-in.
3. Enter the controller `secret` (when one is set) and approve. After five wrong secrets in a minute the page refuses further attempts for a while.

Agents register with [Client ID Metadata Documents](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/): the client ID is an HTTPS URL that ClashRS fetches. There is no dynamic registration and nothing to pre-register. ClashRS fetches these documents from public addresses only, and connects to the exact address it checked.

| Scope | Allows |
| --- | --- |
| `clash:read` | Every read-only tool |
| `clash:write` | Changes that are easy to undo: select a node, change mode, close connections, flush DNS, change runtime settings, update providers |
| `clash:admin` | Disruptive changes: reload the config, restart, download new geo databases |

Calling a tool without its scope returns `403` with `insufficient_scope`, and the agent can ask you for more access. Access tokens last one hour; refresh tokens last 30 days and rotate on every use. Reusing an old refresh token revokes the agent.

### Managing Authorized Agents

The dashboard lists authorized agents under **Settings → MCP**, with the last time each was used, and can revoke them. The same is available through the API with the controller secret:

| Method | Path | Description |
| --- | --- | --- |
| `GET` | `/mcp/clients` | List authorized agents: `id`, `clientId`, `clientName`, `scope`, `createdAt`, `lastUsed` (Unix seconds). |
| `DELETE` | `/mcp/clients/{id}` | Revoke an agent. Returns `204`, or `404` if unknown. |

## Tools

Each tool declares `readOnlyHint`; admin tools also declare `destructiveHint`, so clients can ask before running them.

| Tool | Scope | Description |
| --- | --- | --- |
| `get_status` | read | Version, run mode, traffic totals and rates, memory, connection count |
| `list_proxies` | read | Proxy groups with their current selection, or the members of one group |
| `test_delay` | read | Latency through a proxy or group. Passing any `url`, even the default, needs write; omit it for a read-only test |
| `test_group_members` | read | Latency of every member of a group. Passing any `url`, even the default, needs write; omit it for a read-only test |
| `list_rules` | read | Routing rules in match order |
| `explain_route` | read | How a destination would be routed: mode, matching rule, target and the chain each group selects. Does not open a connection |
| `list_connections` | read | Active connections with their rule and chain |
| `get_flows` | read | Top destinations by traffic |
| `dns_query` | read | Resolve a domain with the ClashRS resolver |
| `get_config` | read | Current general settings |
| `get_recent_logs` | read | The last 1000 log lines |
| `list_proxy_providers`, `healthcheck_proxy_provider` | read | Proxy providers (subscriptions) and their health |
| `list_rule_providers`, `match_rule_provider` | read | Rule providers, and whether a domain or IP is in one |
| `list_connection_failures` | read | Recent failed outbound connects: destination, outbound, rule and error |
| `suggest_rules` | read | Rule suggestions from recent failures (below) |
| `select_proxy`, `set_mode`, `close_connections`, `flush_dns_cache`, `update_config`, `update_proxy_provider`, `update_rule_provider` | write | Runtime changes; `update_config` is not written to the config file |
| `reload_config`, `restart`, `update_geo_databases` | admin | Reload from a file or YAML text, restart the process, refresh geo databases |

### Rule Suggestions

ClashRS keeps the last 512 failed outbound connects, TCP and UDP. `suggest_rules` groups them, together with connections that sent data but never received any, by domain suffix and outbound. It returns `DOMAIN-SUFFIX` or `IP-CIDR` rule lines, the proxy group to send them to, and the index of the rule to insert them above. With `verify: true` it opens one test connection through DIRECT and through the suggested target, without touching proxy health or delay history.

Suggestions are never applied automatically: add them to the config and reload, or ask the agent to do it with admin access.

## AI Assistant in the Dashboard

Open **AI Assistant** in the dashboard's top bar. The page runs a chat in your browser and lets the model use the MCP tools above, with the controller secret. Any tool that is not read-only waits for you to click **Allow** or **Decline**.

Choose the model under the settings button on the page:

| Provider | Base URL | Notes |
| --- | --- | --- |
| Anthropic | Empty for `https://api.anthropic.com`, or a compatible relay | Claude Opus 5.5 by default; Sonnet 5.5 and Haiku 5.5 are suggested, and any model name is accepted |
| OpenAI-compatible | Any Chat Completions endpoint, e.g. `https://api.openai.com/v1`, DeepSeek, OpenRouter, `http://127.0.0.1:11434/v1` (Ollama), LM Studio | The model must support tool (function) calling. The key may be empty for local servers |

- Requests go **from the browser straight to the provider**; ClashRS does not proxy them. The endpoint must allow browser requests (CORS). Local servers usually need it enabled, for example `OLLAMA_ORIGINS` for Ollama.
- API keys are stored in the browser's local storage and sent only to the configured endpoint.
- The page needs MCP on the core; if `mcp.enable: false` is set, it says so.
