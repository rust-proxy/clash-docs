# Hysteria2 出站（`type: hysteria2`）

- **编译特性**：全平台内置。
- **UDP**：由服务端认证响应头 `Hysteria-UDP` 动态决定（建连前默认 `true`）。
- **`connect-via`**：配置结构不含该字段。

## 字段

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

## 配置示例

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
