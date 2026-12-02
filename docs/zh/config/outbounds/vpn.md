# WireGuard / SSH / Tailscale / Tor 出站

## WireGuard（`type: wireguard`）

基于 BoringTun 的用户态 WireGuard 客户端。

- **编译特性**：`wireguard`（默认 `standard` 构建已启用）。
- **`connect-via`**：运行时忽略。

### 字段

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

---

## SSH（`type: ssh`）

- **编译特性**：`ssh`（默认 `standard` 构建已启用）。
- **UDP**：不支持（`false`）。
- **`connect-via`**：支持 TCP 前置代理。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `username` | `string` | 是 | — | SSH 登录用户名。 |
| `password` | `string` | 否 | 无 | 密码认证凭据。 |
| `private-key` | `string` | 否 | 无 | 若包含 `"PRIVATE KEY"` 视为内联私钥，否则视为文件路径（支持 `~` 展开为用户主目录）。 |
| `private-key-passphrase` | `string` | 否 | 无 | 加密私钥的解密口令。 |
| `host-key` | `list[string]` | 否 | 无 | 用于固定校验服务端主机密钥的 OpenSSH 公钥列表；为空/省略时不校验主机密钥。 |
| `host-key-algorithms` | `list[string]` | 否 | 无 | 支持 `ssh-ed25519`（`ed25519`）、`rsa-sha2-256`、`rsa-sha2-512`、`ssh-rsa`（`rsa`）、`ecdsa-sha2-nistp256`、`ecdsa-sha2-nistp384`、`ecdsa-sha2-nistp521`。 |
| `totp-opt` | map | 否 | 无 | 用于 keyboard-interactive 动态码认证：<br>- `otp-auth: "<BASE32_SECRET>"`（RFC 6238 默认参数）；或<br>- `common: { secret, screw, step, digits, algorithm }`（`algorithm`：`SHA1` \| `SHA256` \| `SHA512`）。 |

```yaml
proxies:
  - name: ssh-bastion
    type: ssh
    server: ssh.example.com
    port: 22
    username: ops
    private-key: ~/.ssh/id_ed25519
    host-key:
      - "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleKeyData..."
    totp-opt:
      otp-auth: "JBSWY3DPEHPK3PXP"
```

---

## Tailscale（`type: tailscale`）

以用户态节点直接接入 Tailscale Tailnet 或自建 Headscale 控制平面。

- **编译特性**：`tailscale`（默认 `standard` 构建已启用）。
- **UDP**：始终支持。
- **`connect-via`**：不支持（不使用 `CommonConfigOptions`）。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 全局唯一节点名。 |
| `auth-key` | `string` | 否 | 无 | Tailscale / Headscale 预认证密钥。 |
| `hostname` | `string` | 否 | 无 | 注册到 Tailnet 的主机名。 |
| `state-dir` | `string` | 否 | 无 | 持久化 `<state-dir>/tailscale_state.json` 的目录（相对配置文件目录解析）；若 `ephemeral: false` 且未配置，则仅保存在内存并打印警告。 |
| `control-url` | `string` | 否 | 官方 Tailscale 控制面 | 自定义控制面 URL（如 Headscale）。 |
| `client-name` | `string` | 否 | `"clash-rs"` | 上报给控制服务器的客户端名称。 |
| `ephemeral` | `bool` | 否 | `false` | 设为 `true` 时注册为临时节点并忽略 `state-dir` 持久化。 |

```yaml
proxies:
  - name: tailnet
    type: tailscale
    auth-key: "tskey-auth-REPLACE_ME"
    hostname: clash-rs-node
    state-dir: tailscale-state
    control-url: "https://headscale.example.com"
    ephemeral: false
```

---

## Tor（`type: tor`）

通过内嵌的 Arti Tor 客户端路由 TCP 流量。

- **编译特性**：`onion`（**`standard` 默认不含**，需使用 `--features plus` 或 `--features onion` 编译）。
- **UDP**：不支持（`false`）。
- **`connect-via`**：不支持（不使用 `CommonConfigOptions`）。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 全局唯一节点名。 |
| `interface` | `string` | 否 | 无 | 指定出站网卡名（非 Android 平台若找不到该网卡会报错）。 |
| `routing-mark` | [`SocketMark`](../types.md#socketmark) | 否 | 无 | Linux / Android 路由标记（`SO_MARK`）。 |

```yaml
proxies:
  - name: tor-exit
    type: tor
```
