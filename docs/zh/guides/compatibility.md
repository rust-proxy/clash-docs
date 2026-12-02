# Mihomo 兼容模式与安全路径

ClashRS 可直接作为 Mihomo 的替代内核用于 Clash Verge 等启动器，同时默认对配置中引用的外部文件路径实施严格的安全路径约束。

## Mihomo 兼容模式

需要与 Mihomo 共享数据目录和 GeoData 文件时，启用兼容模式：

=== "命令行参数"

    ```bash
    clash-rs --compatibility -d ./profiles -f config.yaml
    ```

    该命令加载 `./profiles/config.yaml`，并将 `./profiles` 设为进程工作目录（省略 `-d` 时使用当前目录）。

=== "环境变量"

    若启动器命令行固定，可在内核进程环境中设置：

    ```bash
    CLASH_RS_COMPATIBILITY_MODE=1   # 或 "true"（不区分大小写）
    ```

    如需关闭，移除该环境变量并去掉 `--compatibility` 后重启内核。

### 兼容模式带来的变化

1. **自动补全 GeoData 默认路径**（仅在 YAML 中未显式设置时生效，配置热重载后持续保留）：

    | YAML 字段 | 兼容模式默认值 |
    | --- | --- |
    | `mmdb` | `Country.mmdb` |
    | `geosite` | `geosite.dat` |

2. **独立代理选择缓存文件**：
   - 开启 `profile.store-selected: true` 时，兼容模式读写 **`clash-rs-cache.db`**（普通模式使用 `cache.db`），避免与 Mihomo 互相覆盖缓存。
   - 热重载配置时会保持启动时选定的缓存文件名。

3. **兼容单短横线 IPC 参数**：
   - 命令行解析前会自动将 `-ext-ctl-unix` / `-ext-ctl-pipe` 规范化为 `--ext-ctl-unix` / `--ext-ctl-pipe`。

---

## 安全路径（`SafePaths`） { #safe-paths }

无论普通模式还是兼容模式，ClashRS 默认都将**配置文件中提供的所有外部路径**限定在工作目录（`-d`，缺省为当前目录）以内，覆盖范围包括：

- GeoData 文件（`mmdb`、`asn-mmdb`、`geosite`）
- Provider 本地文件与缓存（`proxy-providers`、`rule-providers`、`inbound-providers`）
- TLS 证书与私钥（`tls-cert`、`tls-key`、`certificate`、`private-key`、`ca-cert`）
- 外部面板目录（`external-ui`）
- 通过 `PUT /configs` 传入的显式配置文件路径

!!! tip "启动配置位于 `-d` 之外"
    在非 `--service-mode` 模式下，启动时仍允许通过 `-c` / `-f` 指定工作目录之外的配置文件；后续向 `PUT /configs` 发送空的 `path` 与 `payload` 重载时，会继续沿用该启动配置路径。

### 允许额外根目录（`SAFE_PATHS`）

在进程环境变量中设置 `SAFE_PATHS` 指定额外允许的绝对目录（Unix 用 `:` 分隔，Windows 用 `;` 分隔）：

```bash
# Linux / macOS
SAFE_PATHS=/srv/providers:/srv/geodata clash-rs -d /etc/clash -c config.yaml
```

```powershell
# Windows PowerShell
$env:SAFE_PATHS = "C:\clash\providers;C:\clash\geodata"
clash-rs -d C:\clash -c config.yaml
```

- 显式列出的根目录本身可以是符号链接或 Windows Junction（启动时解析一次，重叠时取最具体路径）；
- 但根目录之下的任意子路径均**禁止**再出现符号链接或 Windows reparse point。

### 跳过安全路径检查（`SKIP_SAFE_PATH_CHECK`）

在非 `--service-mode` 模式下，将 `SKIP_SAFE_PATH_CHECK` 设为 `1`、`t`、`T`、`true`、`TRUE` 或 `True` 可关闭检查。`SAFE_PATHS` 与 `SKIP_SAFE_PATH_CHECK` 均仅在启动时读取一次。

---

## 服务受限模式（`--service-mode`）

面向高权限后台服务（如 Clash Verge Service）：

- 必须指定 `--directory`（`-d`）；
- 禁止使用 `--log-file`（`-l`）；
- 除 `-t` 校验外，必须指定非空 `--controller-ipc`（Windows 上还必须提供非空 `--controller-pipe-sddl` / `LISTEN_NAMEDPIPE_SDDL`）；
- 自动开启 `--compatibility`；
- **强制忽略 `SAFE_PATHS` 与 `SKIP_SAFE_PATH_CHECK`**——所有配置文件与资源都必须置于 `-d` 内部；
- 禁止 `fd://` TUN、禁止 Naive 自定义 `cronet-lib-path`，并拒绝 `POST /restart`（返回 `409 Conflict`）。

---

## 从 Mihomo 迁移常见差异速查

| Mihomo 特性 / 字段 | ClashRS 对应写法或现状 |
| --- | --- |
| `fwmark` | 请使用 `routing-mark` |
| `tun.inet4-address` / `tun.inet6-address` | 请使用 `tun.gateway` / `tun.gateway-v6` |
| `tun.auto-redirect: true`（Linux） | Linux 下报错拒绝；请使用 `auto-route: true` 配合 `so-mark` 与 `route-table` |
| `dns.enhanced-mode: redir-host` | 不支持（无操作）；请改用 `fake-ip` 或 `normal` |
| `dns.nameserver: ["system"]` | 不支持（跳过）；请填写具体 IP 或 DoH/DoT 地址 |
| `dns.nameserver-policy` 列表值 | 每个域名仅接受单个上游字符串 |
| `proxies[].type: http / snell / ssr` | 不支持（YAML 解析报错） |
| `hysteria2` 省略 `skip-cert-verify` | 必须显式填写 `skip-cert-verify: false` 或 `true` |
| `vmess` 省略 `cipher` | 需显式指定 `cipher: auto`（或具体算法） |
| `proxy-groups` 的 `filter` / `include-all` | 未实现 |
| 规则 `FINAL`、`SUB-RULE`、`IP-ASN`、`UID` | 不支持（`FINAL` 请改用 `MATCH`） |
| `rule-providers` 的 `format: mrs` | 支持 `domain` 与 `ipcidr`（`classical` 不支持） |
