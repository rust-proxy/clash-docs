# Hysteria2 & ShadowQUIC Outbounds

## Hysteria2 (`type: hysteria2`)

- **Feature**: Built-in (all platforms).
- **UDP**: Negotiated from the server's `Hysteria-UDP` auth header (defaults to `true` before connection).
- **`connect-via`**: Not part of the `hysteria2` config schema.

### Fields

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name` | — | `string` | Yes | — | Unique proxy name. |
| `server` | — | `string` | Yes | — | Server hostname or IP. |
| `port` | — | `u16` | Yes | — | Primary UDP port. |
| `password` | — | `string` | Yes | — | Hysteria2 authentication password. |
| `skip-cert-verify` | — | `bool` | **Yes** | None | **Must be explicitly set** (`true` or `false`) in YAML because the schema has no default for this field. |
| `ports` | — | `string` | No | `None` | Port hopping ranges/list (e.g. `"20000-30000,40000"`). |
| `hop-interval` | `hop_interval` | `u64` (seconds) | No | `30` | Port hopping interval. |
| `obfs` | — | `"salamander"` | No | `None` | Obfuscation type. When set, `obfs-password` is required. |
| `obfs-password` | — | `string` | When `obfs` set | `None` | Salamander obfuscation password. |
| `sni` | — | `string` | No | `server` | TLS SNI. |
| `alpn` | — | `list[string]` | No | `["h3"]` | TLS ALPN protocols. |
| `fingerprint` | — | `string` | No | `None` | Server certificate SHA-256 hex fingerprint pinning. |
| `udp-mtu` | — | `u32` | No | `None` | Custom UDP MTU. |
| `disable-mtu-discovery` | — | `bool` | No | `false` | Disable QUIC PMTU discovery. |
| `tls-cert`, `tls-key` | — | `string` | No | `None` | Paired mTLS client certificate and private key. |

!!! note "Parsed-only Hysteria2 fields"
    `ca` (logs a warning), `ca-str`, `up`, `down`, and `cwnd` are accepted in YAML for compatibility with external profiles, but are currently unused at runtime.

```yaml
proxies:
  - name: hy2-node
    type: hysteria2
    server: hy2.example.com
    port: 443
    ports: "20000-30000"
    hop-interval: 30
    password: "your-hy2-password"
    obfs: salamander
    obfs-password: "your-obfs-password"
    sni: hy2.example.com
    skip-cert-verify: false
```

---

## ShadowQUIC (`type: shadowquic`)

- **Feature**: `shadowquic` (enabled in `standard` / default builds).
- **UDP**: Always enabled (QUIC datagram by default, or QUIC stream when `over-stream: true`).
- **`connect-via`**: Ignored at runtime.

### Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port` | Common | Yes | — | Standard outbound options. |
| `username` | `string` | Yes | — | JLS username. |
| `password` | `string` | Yes | — | JLS password. |
| `server-name` | `string` | Yes | — | JLS upstream camouflage hostname (SNI). |
| `alpn` | `list[string]` | No | `["h3"]` | TLS ALPN list. |
| `initial-mtu` | `u16` | No | `1300` | Initial QUIC MTU (minimum `1200`). |
| `min-mtu` | `u16` | No | `1290` | Minimum QUIC MTU (minimum `1200`). |
| `congestion-control` | string or map | No | `"bbr"` | `"bbr"`, `"cubic"`, `"new-reno"`, `"bbr3"`, or map `brutal: { bandwidth, min-window, cwnd-gain, min-ack-rate, min-sample-count, ack-compensate }`. |
| `zero-rtt` | `bool` | No | `true` | Enable QUIC 0-RTT. |
| `over-stream` | `bool` | No | `false` | Relay UDP over QUIC streams instead of QUIC datagrams. |
| `keep-alive-interval` | `u32` (ms) | No | `0` (disabled) | QUIC keep-alive interval. |
| `gso` | `bool` | No | `true` | Enable UDP Generic Segmentation Offload. |
| `mtu-discovery` | `bool` | No | `true` | Enable QUIC path MTU discovery. |

```yaml
proxies:
  - name: sq-node
    type: shadowquic
    server: sq.example.com
    port: 443
    username: "jls-user"
    password: "jls-password"
    server-name: www.example.org
    alpn:
      - h3
    congestion-control: bbr3
    zero-rtt: true
    over-stream: false
```
