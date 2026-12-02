# AnyTLS / Naive / SOCKS5 出站

## AnyTLS（`type: anytls`）

- **编译特性**：全平台内置。
- **`connect-via`**：支持 TCP 与 UDP。

### 字段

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

---

## Naive（`type: naive`）

基于 Wind + Chromium Cronet，支持 HTTP/2 与 QUIC 传输及可选 UDP over TCP（UoT v2）。

- **编译特性**：`naive`（**默认与 `standard` 构建均未启用**）。在受支持平台上可直接拉取静态 Cronet 编译：

```bash
cargo build --locked --release -p clash-rs --features naive-static,naive-download
```

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port` | 通用字段 | 是（`port > 0`） | — | 标准出站选项（IPv6 字面量允许带方括号如 `[::1]`）。**设置 `connect-via` / `dialer-proxy` 会直接报 `InvalidConfig` 错误。** |
| `username` | `string` | 是 | — | 非空用户名，且**不能包含冒号 `:`**。 |
| `password` | `string` | 是 | — | 非空密码。 |
| `quic` | `bool` | 否 | `false` | `false` 使用 HTTP/2，`true` 使用 QUIC。 |
| `udp` | `bool` | 否 | `false` | 启用 UDP over TCP（UoT v2，需服务端支持）。 |
| `concurrency` | `u32` | 否 | `1` | 连接并发度（必须 `> 0`）。 |
| `congestion-controller` | `"default"` \| `"bbr"` \| `"bbrv2"` \| `"cubic"` \| `"reno"` | 否 | `"default"` | 拥塞控制算法。 |
| `request-timeout` | `u64`（毫秒） | 否 | `10000` | 请求超时（必须 `> 0`）。 |
| `ca-cert` | `string` | 否 | 无 | 自定义 CA / 自签 PEM 证书（文件路径或内联 PEM；在 `proxy-providers` 中**仅允许内联 PEM**）。 |
| `cronet-lib-path` | `string` | 否 | 无 | 动态链接构建时指定 `libcronet` 共享库路径或库名。**仅允许在主配置中设置**（`proxy-providers` 与 `--service-mode` 中禁止）；整个进程内所有 Naive 节点共用首次加载的库，修改后需重启进程。 |
| `skip-cert-verify` | `bool` | 否 | `false` | **设为 `true` 会直接报错拒绝**；自签证书请使用 `ca-cert`。 |
| `sni` | `string` | 否 | 无 | **若显式设置，必须忽略大小写等于 `server` 主机名**，否则校验报错。 |

### 运行说明

- 启用 TUN 时，Naive 在 Linux、macOS 与 Windows 上支持绑定出站网卡，在 Linux 上支持 `routing-mark`（Android 忽略这两项）。
- 若代理域名无法解析，请配置 `dns.proxy-server-nameserver` 或将其加入 `dns.fake-ip-filter`。
- 配置热重载或 Provider 更新替换 Naive 节点后，旧节点释放时会关闭其活跃 TCP/UDP 会话。

```yaml
proxies:
  - name: naive-h2
    type: naive
    server: naive.example.com
    port: 443
    username: "your-username"
    password: "your-password"
    quic: false
    udp: true
    concurrency: 2
```

---

## SOCKS5（`type: socks5`）

- **编译特性**：全平台内置。
- **`connect-via`**：支持 TCP 与 UDP。

### 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`server`、`port`、`connect-via` | 通用字段 | 是（`connect-via` 可选） | — | 标准出站选项。 |
| `username` | `string` | 否 | 无 | SOCKS5 用户名。 |
| `password` | `string` | 否 | 无 | SOCKS5 密码。 |
| `tls` | `bool` | 否 | `false` | 是否为 SOCKS5 连接启用 TLS。 |
| `sni` | `string` | 否 | `server` | TLS SNI（`tls: true` 时生效）。 |
| `skip-cert-verify` | `bool` | 否 | `false` | 是否跳过 TLS 证书校验。 |
| `udp` | `bool` | 否 | `true` | 是否启用 UDP 转发（`UDP_ASSOCIATE`）。 |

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
