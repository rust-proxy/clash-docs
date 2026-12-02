# SOCKS5 出站（`type: socks5`）

- **编译特性**：全平台内置。
- **`connect-via`**：支持 TCP 与 UDP。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `username` | `string` | 否 | 无 | SOCKS5 用户名。 |
| `password` | `string` | 否 | 无 | SOCKS5 密码。 |
| `tls` | `bool` | 否 | `false` | 是否为 SOCKS5 连接启用 TLS。 |
| `sni` | `string` | 否 | `server` | TLS SNI（`tls: true` 时生效）。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp` | `bool` | 否 | `true` | 是否启用 UDP 转发（`UDP_ASSOCIATE`）。 |

## 配置示例

```yaml
proxies:
  - name: upstream-socks
    type: socks5
    server: 192.0.2.10
    port: 1080
    username: "alice"
    password: "secret"
    tls: false
    udp: true
```
