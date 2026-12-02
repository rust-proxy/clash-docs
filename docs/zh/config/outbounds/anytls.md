# AnyTLS 出站（`type: anytls`）

- **编译特性**：全平台内置。
- **`connect-via`**：支持 TCP 与 UDP。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `password` | `string` | 是 | — | AnyTLS 密码。 |
| `sni` | `string` | 否 | `server` | TLS SNI。 |
| `alpn` | `list[string]` | 否 | `["h2", "http/1.1"]` | TLS ALPN 列表。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp` | `bool` | 否 | `false` | 是否通过 UoT v2 启用 UDP 转发。 |
| `tls-cert`、`tls-key` | `string` | 否 | 无 | 成对的 mTLS 客户端证书与私钥。 |

!!! note "仅保留解析、运行时未生效的字段"
    `fingerprint`、`client-fingerprint`、`idle-session-check-interval`、`idle-session-timeout`、`min-idle-session` 允许解析但会打印警告且运行时不生效。

## 配置示例

```yaml
proxies:
  - name: anytls-node
    type: anytls
    server: anytls.example.com
    port: 443
    password: "your-anytls-password"
    sni: anytls.example.com
    udp: true
```
