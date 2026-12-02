# Trojan, VMess & VLESS Outbounds

All three protocols are built in (no optional Cargo feature required) and support TCP + UDP `connect-via` (`dialer-proxy`) chaining as well as mTLS (`tls-cert` / `tls-key`).

For transport block details (`ws-opts`, `h2-opts`, `grpc-opts`, `xhttp-opts`, `reality-opts`), see [Common Types & Transports](../types.md#ws-opts).

---

## Trojan (`type: trojan`)

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `password` | `string` | Yes | — | Trojan password. |
| `sni` | `string` | No | `server` | TLS SNI. |
| `alpn` | `list[string]` | No | `["http/1.1"]` for `ws`; `["h2", "http/1.1"]` otherwise | TLS ALPN protocols. |
| `skip-cert-verify` | `bool` | No | `false` | Skip TLS certificate verification. |
| `udp` | `bool` | No | `false` | Enable UDP relay. |
| `network` | `"ws"` \| `"grpc"` | No | Native TLS/TCP | Optional underlying transport. |
| `ws-opts` | [`WsOpt`](../types.md#ws-opts) | When `network: ws` | `None` | WebSocket transport options. |
| `grpc-opts` | [`GrpcOpt`](../types.md#grpc-opts) | When `network: grpc` | `None` | gRPC transport options. |
| `tls-cert`, `tls-key` | `string` | No | `None` | Paired mTLS client certificate and private key. |

```yaml
proxies:
  - name: trojan-grpc
    type: trojan
    server: trojan.example.com
    port: 443
    password: "your-password"
    sni: trojan.example.com
    udp: true
    network: grpc
    grpc-opts:
      grpc-service-name: "trojan-service"
```

---

## VMess (`type: vmess`)

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | `dialer-proxy` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `uuid` | — | `string` | Yes | — | Standard UUID. |
| `alter-id` | `alterId` | `u16` | Yes | — | Use `0` for AEAD. |
| `cipher` | — | `string` | Recommended | `""` | Must be one of `auto`, `aes-128-gcm`, `chacha20-poly1305`, or `none` (case-insensitive). **Leaving it omitted fails at dial time** with `invalid security`; `auto` selects `aes-128-gcm` on `x86_64`/`aarch64`/`s390x` and `chacha20-poly1305` elsewhere. |
| `udp` | — | `bool` | No | `true` | Enable UDP relay. |
| `tls` | — | `bool` | No | `false` | Enable TLS. |
| `skip-cert-verify` | — | `bool` | No | `false` | Skip TLS certificate verification. |
| `server-name` | `servername` | `string` | No | `ws-opts.headers.Host` → `xhttp-opts.host` → `server` | TLS SNI override. |
| `network` | — | `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | No | Raw TCP | Transport protocol (when `tls: true`, ALPN defaults to `["http/1.1"]` for `ws` and `["h2"]` for `h2`/`grpc`/`xhttp`/`splithttp`). |
| `ws-opts` | — | [`WsOpt`](../types.md#ws-opts) | When `network: ws` | `None` | WebSocket options. |
| `h2-opts` | — | [`H2Opt`](../types.md#h2-opts) | When `network: h2` | `None` | HTTP/2 options. |
| `grpc-opts` | — | [`GrpcOpt`](../types.md#grpc-opts) | When `network: grpc` | `None` | gRPC options. |
| `xhttp-opts` | `splithttp-opts` | [`XhttpOpt`](../types.md#xhttp-opts) | Optional for `xhttp`/`splithttp` | Default `XhttpOpt` | XHTTP / SplitHTTP options. |
| `tls-cert`, `tls-key` | — | `string` | No | `None` | Paired mTLS client certificate and private key. |

```yaml
proxies:
  - name: vmess-ws-tls
    type: vmess
    server: vmess.example.com
    port: 443
    uuid: "00000000-0000-0000-0000-000000000000"
    alterId: 0
    cipher: auto
    udp: true
    tls: true
    servername: vmess.example.com
    network: ws
    ws-opts:
      path: /ws
      headers:
        Host: vmess.example.com
```

---

## VLESS (`type: vless`)

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | `dialer-proxy` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `uuid` | — | `string` | Yes | — | Standard UUID. |
| `udp` | — | `bool` | No | `true` | Enable UDP relay. |
| `tls` | — | `bool` | No | `false` | Enable standard TLS (overridden by `reality-opts` if present). |
| `skip-cert-verify` | — | `bool` | No | `false` | Skip TLS certificate verification. |
| `server-name` | `servername` | `string` | No | Fallback chain (or `server` for REALITY) | TLS / REALITY SNI. |
| `network` | — | `"tcp"` \| `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | No | `"tcp"` | Transport protocol. |
| `ws-opts`, `h2-opts`, `grpc-opts`, `xhttp-opts` (`splithttp-opts`) | — | Transport blocks | Required for `ws`/`h2`/`grpc`; optional for `xhttp` | `None` | Same schema as VMess. |
| `reality-opts` | — | [`RealityOpt`](../types.md#reality-opts) | No | `None` | Enables TLS REALITY (`public-key`, `short-id`). |
| `flow` | — | `string` | No | `None` | Recognizes `"xtls-rprx-vision"` (applied to TCP streams only; UDP does not use Vision). |
| `client-fingerprint` | — | `string` | No | `None` | **Not yet implemented** (uTLS): accepted in YAML but ignored with a warning. |
| `tls-cert`, `tls-key` | — | `string` | No | `None` | Paired mTLS client certificate/key (non-REALITY TLS only). |

=== "VLESS + REALITY + Vision"

    ```yaml
    proxies:
      - name: vless-reality
        type: vless
        server: reality.example.com
        port: 443
        uuid: "00000000-0000-0000-0000-000000000000"
        udp: true
        tls: true
        flow: xtls-rprx-vision
        servername: www.example.org
        reality-opts:
          public-key: "REPLACE_WITH_32BYTE_URLSAFE_BASE64_KEY"
          short-id: "0123456789abcdef"
    ```

=== "VLESS + XHTTP"

    ```yaml
    proxies:
      - name: vless-xhttp
        type: vless
        server: xhttp.example.com
        port: 443
        uuid: "00000000-0000-0000-0000-000000000000"
        udp: true
        tls: true
        servername: xhttp.example.com
        network: xhttp
        xhttp-opts:
          path: /xhttp
          host: xhttp.example.com
          x-padding-bytes: "100-1000"
    ```
