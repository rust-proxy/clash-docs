# WireGuard 出站（`type: wireguard`）

基于 BoringTun 的用户态 WireGuard 客户端。

- **编译特性**：`wireguard`（默认 `standard` 构建已启用）。
- **`connect-via`**：运行时忽略。

## 字段

| YAML 键名 | 别名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- | --- |
| `name`、`server`、`port` | — | 通用字段 | 是 | — | 对端节点域名/IP 与 UDP 端口。 |
| `private-key` | — | `string` | 是 | — | Base64 编码的本地私钥。 |
| `public-key` | — | `string` | 是 | — | Base64 编码的对端公钥。 |
| `pre-shared-key` | `preshared-key` | `string` | 否 | 无 | 可选 Base64 预共享密钥。 |
| `ip` | — | IPv4 CIDR | 是 | — | 本地隧道 IPv4 CIDR（如 `10.0.0.2/32`）。 |
| `ipv6` | — | IPv6 CIDR | 否 | 无 | 本地隧道 IPv6 CIDR。 |
| `mtu` | — | `u16` | 否 | `1420` | 隧道 MTU。 |
| `udp` | — | `bool` | 否 | `false` | 是否在隧道内启用 UDP 转发。 |
| `remote-dns-resolve` | — | `bool` | 否 | `false` | 是否通过隧道向 `dns` 列表解析目标域名。 |
| `dns` | — | `list[IP]` | 否 | 无 | 隧道内 DNS 服务器 IP 列表（固定端口 53，`remote-dns-resolve: true` 时随机选取）。 |
| `allowed-ips` | — | `list[CIDR]` | 否 | `[]` | 允许的对端网段列表。 |
| `reserved-bits` | — | `list[u8]` | 否 | `[0, 0, 0]` | 3 字节 WireGuard 保留位（长度 >= 3 时取前 3 字节）。 |

## 配置示例

```yaml
proxies:
  - name: wg-peer
    type: wireguard
    server: wg.example.com
    port: 51820
    ip: 10.66.66.2/32
    ipv6: fd42:42:42::2/128
    private-key: "BASE64_PRIVATE_KEY"
    public-key: "BASE64_PEER_PUBLIC_KEY"
    mtu: 1280
    udp: true
    remote-dns-resolve: true
    dns:
      - 1.1.1.1
    reserved-bits: [0, 0, 0]
```
