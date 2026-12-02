# Trojan / VMess / VLESS 出站

这三个协议均为全平台内置（无需额外 Cargo 特性），支持 TCP 与 UDP 维度的 `connect-via`（`dialer-proxy`）前置链式代理，并支持 mTLS 客户端证书（`tls-cert` / `tls-key`）。

共享传输层配置块（`ws-opts`、`h2-opts`、`grpc-opts`、`xhttp-opts`、`reality-opts`）的完整字段请参阅 [通用类型与传输层](../types.md#ws-opts)。

---

## Trojan（`type: trojan`）

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `password` | `string` | 是 | — | Trojan 密码。 |
| `sni` | `string` | 否 | `server` | TLS SNI。 |
| `alpn` | `list[string]` | 否 | `ws` 时为 `["http/1.1"]`，其余为 `["h2", "http/1.1"]` | TLS ALPN 列表。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp` | `bool` | 否 | `false` | 是否启用 UDP 转发。 |
| `network` | `"ws"` \| `"grpc"` | 否 | 原生 TLS/TCP | 可选底层传输协议。 |
| `ws-opts` | [`WsOpt`](../types.md#ws-opts) | `network: ws` 时必填 | 无 | WebSocket 配置。 |
| `grpc-opts` | [`GrpcOpt`](../types.md#grpc-opts) | `network: grpc` 时必填 | 无 | gRPC 配置。 |
| `tls-cert`、`tls-key` | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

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

## VMess（`type: vmess`）

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | `dialer-proxy` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `uuid` | — | `string` | 是 | — | 标准 UUID。 |
| `alter-id` | `alterId` | `u16` | 是 | — | 设为 `0` 启用 AEAD。 |
| `cipher` | — | `string` | 强烈建议显式填写 | `""` | 仅接受 `auto`、`aes-128-gcm`、`chacha20-poly1305` 或 `none`（大小写不敏感）。**若省略，建连时会因空串报 `invalid security`**；`auto` 在 `x86_64`/`aarch64`/`s390x` 上选用 `aes-128-gcm`，其余架构选用 `chacha20-poly1305`。 |
| `udp` | — | `bool` | 否 | `true` | 是否启用 UDP 转发。 |
| `tls` | — | `bool` | 否 | `false` | 是否启用 TLS。 |
| `skip-cert-verify` | — | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `server-name` | `servername` | `string` | 否 | `ws-opts.headers.Host` → `xhttp-opts.host` → `server` | TLS SNI。 |
| `network` | — | `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | 否 | 裸 TCP | 底层传输协议（开启 `tls: true` 时，`ws` 默认 ALPN 为 `["http/1.1"]`，`h2`/`grpc`/`xhttp`/`splithttp` 为 `["h2"]`）。 |
| `ws-opts` | — | [`WsOpt`](../types.md#ws-opts) | `network: ws` 时必填 | 无 | WebSocket 配置。 |
| `h2-opts` | — | [`H2Opt`](../types.md#h2-opts) | `network: h2` 时必填 | 无 | HTTP/2 配置。 |
| `grpc-opts` | — | [`GrpcOpt`](../types.md#grpc-opts) | `network: grpc` 时必填 | 无 | gRPC 配置。 |
| `xhttp-opts` | `splithttp-opts` | [`XhttpOpt`](../types.md#xhttp-opts) | `xhttp`/`splithttp` 时可选 | 默认 `XhttpOpt` | XHTTP / SplitHTTP 配置。 |
| `tls-cert`、`tls-key` | — | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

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

## VLESS（`type: vless`）

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | `dialer-proxy` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `uuid` | — | `string` | 是 | — | 标准 UUID。 |
| `udp` | — | `bool` | 否 | `true` | 是否启用 UDP 转发。 |
| `tls` | — | `bool` | 否 | `false` | 是否启用普通 TLS（若同时设置了 `reality-opts`，则走 REALITY）。 |
| `skip-cert-verify` | — | `bool` | 否 | `false` | 是否跳过证书校验。 |
| `server-name` | `servername` | `string` | 否 | 同 VMess 回退链（REALITY 回退至 `server`） | TLS / REALITY SNI。 |
| `network` | — | `"tcp"` \| `"ws"` \| `"h2"` \| `"grpc"` \| `"xhttp"` \| `"splithttp"` | 否 | `"tcp"` | 底层传输协议。 |
| `ws-opts`、`h2-opts`、`grpc-opts`、`xhttp-opts`（`splithttp-opts`） | — | 传输层块 | `ws`/`h2`/`grpc` 必填，`xhttp` 可选 | 无 | 同 VMess。 |
| `reality-opts` | — | [`RealityOpt`](../types.md#reality-opts) | 否 | 无 | 启用 TLS REALITY（`public-key`、`short-id`）。 |
| `flow` | — | `string` | 否 | 无 | 仅识别 `"xtls-rprx-vision"`（仅对 TCP 流生效，UDP 不启用 Vision）。 |
| `client-fingerprint` | — | `string` | 否 | 无 | **尚未实现**（uTLS）：允许解析但运行时忽略并打印警告。 |
| `tls-cert`、`tls-key` | — | `string` | 否 | 无 | 成对的 mTLS 证书与私钥（仅非 REALITY 普通 TLS 生效）。 |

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
