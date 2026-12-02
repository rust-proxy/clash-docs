# Hysteria2 与 ShadowQUIC 出站

## Hysteria2（`type: hysteria2`）

- **编译特性**：全平台内置。
- **UDP**：由服务端认证响应头 `Hysteria-UDP` 动态决定（建连前默认 `true`）。
- **`connect-via`**：配置结构不含该字段。

### 字段

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name` | — | `string` | 是 | — | 全局唯一节点名。 |
| `server` | — | `string` | 是 | — | 服务器域名或 IP。 |
| `port` | — | `u16` | 是 | — | 主 UDP 端口。 |
| `password` | — | `string` | 是 | — | Hysteria2 认证密码。 |
| `skip-cert-verify` | — | `bool` | **是** | 无 | **必须在 YAML 中显式填写**（`true` 或 `false`），该字段无默认值。 |
| `ports` | — | `string` | 否 | 无 | 端口跳跃范围/列表（如 `"20000-30000,40000"`）。 |
| `hop-interval` | `hop_interval` | `u64`（秒） | 否 | `30` | 端口跳跃间隔。 |
| `obfs` | — | `"salamander"` | 否 | 无 | 混淆类型；设置时 `obfs-password` 必填。 |
| `obfs-password` | — | `string` | 设置 `obfs` 时必填 | 无 | Salamander 混淆密码。 |
| `sni` | — | `string` | 否 | `server` | TLS SNI。 |
| `alpn` | — | `list[string]` | 否 | `["h3"]` | TLS ALPN 列表。 |
| `fingerprint` | — | `string` | 否 | 无 | 服务端证书 SHA-256 十六进制指纹固定校验。 |
| `udp-mtu` | — | `u32` | 否 | 无 | 自定义 UDP MTU。 |
| `disable-mtu-discovery` | — | `bool` | 否 | `false` | 是否禁用 QUIC PMTU 探测。 |
| `tls-cert`、`tls-key` | — | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

!!! note "仅保留解析、运行时未生效的字段"
    `ca`（会打印警告）、`ca-str`、`up`、`down`、`cwnd` 仅为兼容外部配置而允许解析，当前运行时不会生效。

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

## ShadowQUIC（`type: shadowquic`）

- **编译特性**：`shadowquic`（默认 `standard` 构建已启用）。
- **UDP**：始终支持（默认 QUIC datagram，设 `over-stream: true` 时改用 QUIC stream）。
- **`connect-via`**：运行时忽略。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port` | 通用字段 | 是 | — | 标准出站选项。 |
| `username` | `string` | 是 | — | JLS 用户名。 |
| `password` | `string` | 是 | — | JLS 密码。 |
| `server-name` | `string` | 是 | — | JLS 上游伪装域名（SNI）。 |
| `alpn` | `list[string]` | 否 | `["h3"]` | TLS ALPN 列表。 |
| `initial-mtu` | `u16` | 否 | `1300` | 初始 QUIC MTU（最小 `1200`）。 |
| `min-mtu` | `u16` | 否 | `1290` | 最小 QUIC MTU（最小 `1200`）。 |
| `congestion-control` | 字符串或对象 | 否 | `"bbr"` | 支持 `"bbr"`、`"cubic"`、`"new-reno"`、`"bbr3"`，或对象形式 `brutal: { bandwidth, min-window, cwnd-gain, min-ack-rate, min-sample-count, ack-compensate }`。 |
| `zero-rtt` | `bool` | 否 | `true` | 是否启用 QUIC 0-RTT。 |
| `over-stream` | `bool` | 否 | `false` | `true` 时通过 QUIC 流转发 UDP，`false` 时使用 QUIC datagram。 |
| `keep-alive-interval` | `u32`（毫秒） | 否 | `0`（禁用） | QUIC 保活间隔。 |
| `gso` | `bool` | 否 | `true` | 是否启用 UDP GSO 分片卸载。 |
| `mtu-discovery` | `bool` | 否 | `true` | 是否启用 QUIC 路径 MTU 探测。 |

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
