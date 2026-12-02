# 路由规则（`rules`）

在 `mode: rule`（默认模式）下，ClashRS 从上到下依次匹配 `rules`，并将连接转发至首条命中规则的目标。若所有规则均未命中（例如省略 `MATCH`），连接会自动回退至 `DIRECT`。

## 语法格式

```text
TYPE,PAYLOAD,TARGET[,OPTIONS...]
MATCH,TARGET[,OPTIONS...]
```

- 内置目标：**`DIRECT`** 与 **`REJECT`**（以及配置中定义的任意代理或代理组名称）。
- **不存在** `REJECT-DROP`、`PASS`、`COMPATIBLE`。
- **不支持** `sub-rules` 与 `script`。

## 支持的全部规则类型（共 18 类）

| 规则关键字 | 别名 | 匹配规则与语义 | 是否触发 DNS 解析 |
| --- | --- | --- | --- |
| `DOMAIN` | — | 精确域名匹配（ASCII 大小写不敏感；对纯 IP 目标返回 `false`）。 | 否 |
| `DOMAIN-SUFFIX` | — | 域名后缀匹配（匹配自身及 `.suffix` 子域，不会误匹配 `fakegoogle.com`）。 | 否 |
| `DOMAIN-KEYWORD` | — | 域名子串包含匹配（大小写不敏感）。 | 否 |
| `DOMAIN-REGEX` | — | Rust 正则匹配域名（默认大小写不敏感）。 | 否 |
| `GEOSITE` | — | 匹配 `geosite` 数据库分类；支持 `!code` 取反与 `code@attr` 属性过滤（大小写不敏感）。 | 否 |
| `GEOIP` | — | 匹配 `mmdb` 中的国家代码（如 `CN`）；无内置 `PRIVATE` 特判，完全依赖 MMDB 数据。 | 是（除非带 `no-resolve`） |
| `IP-CIDR` | `IP-CIDR6` | 匹配目标 IPv4 / IPv6 CIDR（两个关键字均可同时匹配 v4/v6）。 | 是（除非带 `no-resolve`） |
| `SRC-IP-CIDR` | — | 匹配客户端源 IP CIDR（`sess.source.ip()`）。 | 否 |
| `SRC-PORT` | `SRC-PORT-RANGE` | 匹配源端口：单端口（`80`）、范围（`8000-8080` 或 `8000:8080`）或 `/` 分隔多段（`80/443/8000-8080`）。 | 否 |
| `DST-PORT` | `DST-PORT-RANGE`、`PORT-RANGE` | 匹配目标端口，语法同 `SRC-PORT`。 | 否 |
| `IN-TYPE` | — | 匹配入站类型（大小写不敏感）：`HTTP`、`HTTPCONNECT`/`HTTP-CONNECT`、`SOCKS`/`SOCKS5`、`TUN`、`TPROXY`、`REDIR`、`TUNNEL`、`SHADOWSOCKS`/`SS`、`ANYTLS`、`HYSTERIA2`/`HY2`、`IGNORE`/`INNER`。 | 否 |
| `IN-USER` | — | 精确匹配入站认证用户名（`sess.inbound_user`，如 SS2022/AnyTLS/Hysteria2 多用户），payload 不可为空。 | 否 |
| `PROCESS-NAME` | — | 精确匹配本机进程名（支持 Linux / macOS / Windows，其余平台恒为 `false`）。 | 否 |
| `PROCESS-PATH` | — | 对进程名/路径执行子串包含匹配（Linux / macOS / Windows）。 | 否 |
| `NETWORK` | — | 匹配传输层协议：`TCP`/`tcp` 或 `UDP`/`udp`。 | 否 |
| `RULE-SET` | — | 引用 [`rule-providers`](providers.md#rule-providers) 中定义的规则集。 | `domain` 不解析；`ipcidr`/`classical` 默认解析，带 `no-resolve` 时不解析 |
| `AND` / `OR` / `NOT` | — | 支持任意层嵌套的逻辑组合规则（见下文）。 | 任一子规则需解析时触发 |
| `MATCH` | — | 兜底匹配所有剩余流量（`MATCH,TARGET[,interface=<name>]`）。 | 否 |

!!! warning "不支持的规则类型"
    以下规则类型在 ClashRS 中**不存在**，配置加载时会直接报 `unsupported rule type`：
    `DOMAIN-WILDCARD`、`IN-PORT`、`IN-NAME`、`IN-IP`、`PROCESS-NAME-REGEX`、`PROCESS-PATH-REGEX`、`UID`、`DSCP`、`IP-ASN`、`IP-SUFFIX`、`SRC-GEOIP`、`SRC-IP-ASN`、`SRC-IP-SUFFIX`、`SUB-RULE`、`SCRIPT`、`FINAL`（请改用 `MATCH`）。

## 规则修饰符（Options）

修饰符采用严格校验（出现未知或重复修饰符均会报错），共支持 **2 个**：

1. **`no-resolve`**
   - 遇到域名目标时不触发 DNS 解析。
   - 仅允许用于 `GEOIP`、`IP-CIDR`、`IP-CIDR6`、`SRC-IP-CIDR` 与 `RULE-SET`。
2. **`interface=<iface_name>`**
   - 可用于任意顶层规则（含 `MATCH` 与 `AND`/`OR`/`NOT`，**不可**写在逻辑组合内部子规则上）。
   - 命中规则后将出站 socket 绑定到指定网卡（找不到该网卡时记录警告并回退默认网卡）。

## 逻辑组合规则（`AND`、`OR`、`NOT`）

内部子规则省略目标字段（子规则可带 `no-resolve`，但 `interface=` 只能写在最外层）：

```yaml
rules:
  - AND,((NETWORK,UDP),(DST-PORT,443)),REJECT
  - OR,((DOMAIN-SUFFIX,example.com),(IP-CIDR,192.0.2.0/24,no-resolve)),PROXY
  - NOT,((GEOIP,CN,no-resolve)),PROXY
  - AND,((IN-USER,alice),(GEOSITE,cn)),DIRECT,interface=eth0
```

- `NOT` 必须恰好包含 **1 个** 子表达式。
- 若复合规则构造失败，ClashRS 会打印错误并出于安全回退为 `MATCH,REJECT`。

## 配置示例

```yaml
rules:
  - IN-USER,vip-user,PROXY
  - PROCESS-NAME,curl,DIRECT
  - RULE-SET,private-domains,DIRECT
  - DOMAIN-SUFFIX,example.com,PROXY
  - DOMAIN-REGEX,^ad[0-9]+\.example\.net$,REJECT
  - GEOSITE,cn,DIRECT
  - GEOSITE,geolocation-!cn,PROXY
  - IP-CIDR,127.0.0.0/8,DIRECT,no-resolve
  - IP-CIDR,192.168.0.0/16,DIRECT,no-resolve
  - GEOIP,CN,DIRECT,no-resolve
  - AND,((NETWORK,UDP),(DST-PORT,443)),REJECT
  - MATCH,PROXY
```
