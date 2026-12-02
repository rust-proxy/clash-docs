# DNS 解析与服务

ClashRS 内置防污染 DNS 解析器与多协议本地 DNS 服务器（支持 UDP、TCP、DoT、DoH 与 DoH3）。

当 `dns.enable` 为 `false`（默认值）时，ClashRS 直接使用操作系统 DNS 解析（`SystemResolver`），且不启动本地 DNS 监听服务。

## `dns` 全部配置项

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `enable` | `bool` | `false` | 是否启用内置 DNS 解析器与本地 DNS 服务。 |
| `ipv6` | `bool` | `false` | 是否解析并返回 `AAAA` 记录。**实际生效条件为 `config.ipv6 && dns.ipv6`**（两者均为 `true` 才开启）。 |
| `use-hosts` | `bool` | `true` | 是否优先查询顶层 `hosts` 映射（无论此项为何值，`localhost -> 127.0.0.1` 始终内置）。 |
| `listen` | `string` 或对象 | 无 | 本地 DNS 监听地址；省略则不启动本地监听服务。详见 [本地 DNS 监听](#dns-listeners)。 |
| `enhanced-mode` | `normal` \| `fake-ip` \| `redir-host` | `normal` | `fake-ip` 启用 Fake-IP 虚拟地址池。**`redir-host` 仅保留解析兼容性、实际不生效**（启动时会打印警告）。 |
| `fake-ip-range` | CIDR 字符串 | `"198.18.0.1/16"` | `fake-ip` 模式的虚拟 IP 地址池 CIDR（即使 `dns.enable: false` 也会校验格式）。 |
| `fake-ip-filter` | `list[string]` | `[]` | 跳过 Fake-IP、返回真实 IP 的域名列表（支持 `*.lan`、`+.example.com` 等 Trie 模式）。普通出站代理的服务器域名会自动跳过以防回环。 |
| `default-nameserver` | `list[string]` | `["114.114.114.114", "8.8.8.8"]` | 引导 DNS，用于解析 DoH/DoT 上游及 `proxy-server-nameserver` 中的域名。**不能为空，且每项主机部分必须为纯 IP 地址**。不受 `respect-rules` 影响。 |
| `nameserver` | `list[string]` | `[]` | 主上游 DNS 列表。`dns.enable: true` 时不能为空；唯一例外是同时开启 Mihomo 风格 TUN 时，空的 `nameserver` 会自动回退为 `default-nameserver`。 |
| `fallback` | `list[string]` | `[]` | 备用上游 DNS 列表，配合 `fallback-filter` 使用。 |
| `fallback-filter` | 对象 | 见下文 | 控制何时采用 `fallback` 结果而非主 `nameserver` 结果的过滤规则。 |
| `proxy-server-nameserver` | `list[string]` | `[]` | 专门用于解析出站代理服务器域名的上游 DNS（允许域名形式的 DoH/DoT，由 `default-nameserver` 引导解析）。不受 `respect-rules` 影响。 |
| `nameserver-policy` | `map[域名 -> string]` | `{}` | 按域名指定上游 DNS。**注意：每个键对应的值是单个上游字符串**（而非列表）。 |
| `edns-client-subnet` | 对象 | 无 | 为上游请求附加 ECS（包含 `ipv4` 和/或 `ipv6` CIDR，至少设置其一）。若原请求已带 ECS 选项则不覆盖。 |
| `respect-rules` | `bool` | `false` | 为 `true` 时，`nameserver`、`fallback` 与 `nameserver-policy` 的上游请求通过路由规则引擎转发（而非固定 `DIRECT`）。 |

!!! note "未实现的 Mihomo DNS 字段"
    `use-system-hosts`、`cache-algorithm`、`fake-ip-filter-mode`、`direct-nameserver` 在 ClashRS 中未定义。内置响应缓存固定为 1,024 条 LRU（反向 IP→域名缓存固定容量 1,024、TTL 3 秒）。

## 本地 DNS 监听（`dns.listen`） { #dns-listeners }

`dns.listen` 支持两种格式：

=== "单 UDP 字符串"

    ```yaml
    dns:
      enable: true
      listen: 127.0.0.1:5353
    ```

    以冒号开头的写法（如 `:5353`）会自动补全为 `0.0.0.0:5353`。

=== "多协议对象"

    可同时提供 UDP、TCP、DoT、DoH 与 DoH3 服务：

    ```yaml
    dns:
      enable: true
      listen:
        udp: 127.0.0.1:5353
        tcp: 127.0.0.1:5353
        dot:
          addr: 127.0.0.1:853
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
        doh:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
        doh3:
          addr: 127.0.0.1:8443
          ca-cert: certs/dns.crt
          ca-key: certs/dns.key
          hostname: dns.example.com
    ```

    - `dot`：`addr`（必填），可选 `ca-cert`、`ca-key`。
    - `doh` 与 `doh3`：`addr`（必填），可选 `ca-cert`、`ca-key`、`hostname`（TLS / QUIC SNI）。

## 上游名称服务器 URL 语法

| 协议前缀 | 默认端口 | 示例 |
| --- | --- | --- |
| `udp://`（或省略） | `53` | `1.1.1.1`、`udp://8.8.8.8:53`、`2400:3200::1` |
| `tcp://` | `53` | `tcp://8.8.8.8:53` |
| `tls://`（DoT） | `853` | `tls://dns.quad9.net:853` |
| `https://`（DoH） | `443` | `https://cloudflare-dns.com/dns-query` |
| `dhcp://` | — | `dhcp://eth0`（从指定网卡 DHCP 租约获取 DNS） |

源码核实的关键行为：

- **不支持 `"system"`** 作为上游项（会打印警告并跳过）。
- **DoH 路径固定为 `/dns-query`**，`https://` URL 中的自定义路径会被忽略；使用纯 IP 地址访问 DoH 时会跳过主机名证书校验。
- **支持 URL Fragment 路由修饰符**（`#` 后用 `&` 分隔）：
  - `#<proxy_name>` 或 `#proxy=<proxy_name>`：通过指定出站代理或代理组发起该上游的 DNS 请求。
  - `#interface=<iface|auto>`：绑定出站物理网卡（`auto` 自动探测默认物理网卡；启用 TUN 时会自动继承 TUN 默认出站网卡）。

```yaml
nameserver:
  - https://1.1.1.1/dns-query#PROXY
  - 223.5.5.5#interface=eth0
```

## `fallback-filter`

| YAML 键名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- |
| `geoip` | `bool` | `true` | 当主 `nameserver` 返回的 IP 不属于 `geoip-code` 国家时采用 `fallback`。若未配置或尚未加载 `mmdb`，该过滤条件默认放行至 `fallback`。 |
| `geoip-code` | `string` | `"CN"` | 国家代码（内部统一转为大写）。 |
| `ipcidr` | `list[CIDR]` | `[]` | 主 DNS 返回 IP 命中列表内任一 CIDR 时改用 `fallback`。 |
| `domain` | `list[string]` | `[]` | 命中这些域名的查询直接采用 `fallback`。 |

## 完整 DNS 配置示例

```yaml
ipv6: true
mmdb: Country.mmdb

hosts:
  router.lan: 192.168.1.1

dns:
  enable: true
  ipv6: true
  use-hosts: true
  listen:
    udp: 127.0.0.1:5353
    tcp: 127.0.0.1:5353
  enhanced-mode: fake-ip
  fake-ip-range: 198.18.0.1/16
  fake-ip-filter:
    - "*.lan"
    - "+.local"
    - "time.windows.com"
  default-nameserver:
    - 223.5.5.5
    - 8.8.8.8
  proxy-server-nameserver:
    - https://dns.alidns.com/dns-query
  nameserver:
    - 223.5.5.5
    - 119.29.29.29
  fallback:
    - tls://1.1.1.1:853
    - https://dns.google/dns-query
  fallback-filter:
    geoip: true
    geoip-code: CN
    ipcidr:
      - 240.0.0.0/4
    domain:
      - "+.google.com"
      - "+.github.com"
  nameserver-policy:
    "+.internal.example.com": 192.168.1.1
  edns-client-subnet:
    ipv4: 198.51.100.0/24
  respect-rules: false
```
