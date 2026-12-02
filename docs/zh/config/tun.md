# TUN 虚拟网卡透明代理

ClashRS 内置用户态 Rust 网络协议栈（`smoltcp` / `watfaq_netstack`），可在 Windows、Linux、macOS、FreeBSD、Android 与 iOS 上提供三层 TUN 透明代理能力。

需编译启用 `tun` 特性（默认 `standard` 构建已包含）。

## 原生模式与 Mihomo 兼容模式

只要 `tun` 配置块中出现以下任意一项，ClashRS 就会自动进入 **Mihomo 兼容转换模式**：

- 设置了 `stack`、`dns-mode`、`auto-detect-interface` 或 `auto-route` 中任一字段；
- `strict-route: true`；
- `route-address` 或 `route-exclude-address` 非空。

两种模式的默认值差异如下：

| YAML 字段 | 原生模式默认值 | Mihomo 兼容模式默认值 |
| --- | --- | --- |
| `gateway` | `198.18.0.1/24` | 取 `dns.fake-ip-range` 的地址并设为 `/30`（如 `198.18.0.1/30`） |
| `gateway-v6` | 无 | 当顶层 `ipv6: true` 时默认 `fdfe:dcba:9876::1/126` |
| `auto-route` | 无（回退 `route-all`） | `true` |
| `auto-detect-interface` | 无 | `true` |
| `dns-hijack` | 关闭 | `["any:53"]`（并自动附加 TUN 子网 DNS 主机地址） |
| `dns-mode` | 无 | `""`（`Auto`：`auto-route && !macos` 时为 `hijack`，否则为 `disabled`） |

## `tun` 全部字段

| YAML 键名 | 别名 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `enable` | — | `bool` | `false` | 是否启用 TUN 入站。 |
| `device-id` | `device-url`、`device` | `string` | `"utun1989"` | 设备标识：`fd://<N>`（Unix 已打开文件描述符）、`dev://<NAME>`（Windows 支持 `dev://NAME?guid=<uuid>`）或裸名称 `<NAME>`。 |
| `stack` | — | `mips` \| `system` \| `gvisor` \| `mixed` | 无 | Mihomo 兼容字段；运行时统一使用内置 Rust 协议栈（`watfaq_netstack`）。 |
| `dns-mode` | — | `""`（`Auto`）\| `disabled` \| `native` \| `hijack` | 无（Mihomo 模式默认 `Auto`） | 控制 TUN 网卡 DNS 配置与 WFP DNS 阻断策略（Windows 上生效显著）。 |
| `auto-detect-interface` | — | `bool` | 无（Mihomo 模式默认 `true`） | 未配置顶层 `interface` 时自动探测默认物理出站网卡。Windows 上为 `true` 时会动态跟随系统默认路由变化（1 秒缓存）。 |
| `strict-route` | — | `bool` | `false` | 严格防泄漏路由（仅当 `auto-route` 为 `true` 时生效）。目前在 Windows 上通过 WFP 实现。 |
| `auto-redirect` | — | `bool` | `false` | Mihomo 兼容字段。**在 Linux 上设为 `true` 会直接报 `InvalidConfig` 错误**（ClashRS 不提供 Linux redirect 后端）；其他平台接受并忽略。 |
| `exclude-interface` | — | `list[string]` | `[]` | **仅 Windows 编译存在的兼容字段**（运行时不做过滤）；非 Windows 平台不存在此字段。 |
| `gateway` | — | IPv4 CIDR | `198.18.0.1/24`（Mihomo 模式 `/30`） | TUN 接口 IPv4 地址与网段。 |
| `gateway-v6` | — | IPv6 CIDR | 无（Mihomo 模式 + `ipv6: true` 时为 `fdfe:dcba:9876::1/126`） | TUN 接口 IPv6 地址与网段（配置即启用 TUN IPv6）。 |
| `routes` | — | `list[CIDR]` | 无 | 原生模式下的自定义路由网段列表。 |
| `route-all` | — | `bool` | `false` | 原生模式下的全流量接管开关。 |
| `auto-route` | — | `bool` | 无（Mihomo 模式默认 `true`） | Mihomo 风格自动安装系统路由；未设时回退至 `route-all`。 |
| `route-address` | — | `list[CIDR]` | `[]` | 纳入 TUN 的目标网段（需 `auto-route: true`）；若为空且设置了 `route-exclude-address`，默认从 `0.0.0.0/0`（及 IPv6 `::/0`）开始拆分。 |
| `route-exclude-address` | — | `list[CIDR]` | `[]` | 从接管网段中排除的 CIDR 列表（需 `auto-route: true`），内部自动做子网拆分。 |
| `mtu` | — | `u16` | Windows `65535`，其他平台 `1500` | TUN 接口 MTU。 |
| `so-mark` | — | [`SocketMark`](types.md#socketmark) | 继承顶层 `routing-mark` | Linux / Android 策略路由防环标记。 |
| `route-table` | — | `u32` | `2468` | Linux 策略路由表编号；FreeBSD 上用作 bypass FIB 编号。 |
| `dns-hijack` | — | `bool` 或 `list[string]` | 原生关闭 / Mihomo `["any:53"]` | TUN 内 DNS 劫持规则，详见下文。 |

### `dns-hijack` 两种写法差异

- **布尔值（`true` / `false`）**：设为 `true` 仅劫持 **UDP 53 端口**（不劫持 TCP 53）。
- **列表（如 `["any:53", "tcp://1.1.1.1:53"]`）**：剥离可选的 `scheme://` 前缀后**同时匹配 TCP 与 UDP**；支持 `any:<port>` 或 `IP:port`（IPv6 需方括号如 `[::1]:53`），且自动附加 TUN 子网计算出的 DNS 主机地址（如 `198.18.0.2:53`）。

!!! note "未定义的 Mihomo TUN 字段"
    `inet4-address` 与 `inet6-address` 不存在，请改用 `gateway` 与 `gateway-v6`。`endpoint-independent-nat`、`gso`、`udp-timeout`、`include-uid`、`exclude-uid`、`include-package`、`exclude-package` 等字段也未实现。

## 各平台注意事项

=== "Windows"

    - 需要**管理员权限**运行。
    - 基于 **Wintun**：需在 `clash-rs.exe` 同级目录放置对应架构的 `wintun.dll`，或在 MSVC 下启用 `--features wintun-embed` 编译内嵌。
    - 默认 MTU 为 `65535`；可通过 `dev://ClashRS?guid=<uuid>` 固定适配器 GUID（否则基于名称按 UUIDv5 确定性生成以复用适配器）。
    - 全路由模式安装 `/1` 拆分路由（`0.0.0.0/1`、`128.0.0.0/1`，开启 IPv6 时加 `::/1`、`8000::/1`）。
    - 开启 `strict-route: true` 且 `auto-route: true` 时，会安装生命周期绑定的 **WFP（Windows Filtering Platform）** 过滤规则：放行 ClashRS 进程与 TUN 流量；当 `dns-mode` 为 `hijack` 时阻断非 TUN 的 53 端口；若未开启 `gateway-v6`，保留 `::1` 与 ICMPv6 NDP 并阻断其他出站 IPv6。

=== "Linux"

    - 需要 `root` 或 `CAP_NET_ADMIN` 权限，并依赖系统 `ip`（`iproute2`）命令。
    - 全路由模式使用策略路由表（`route-table`，默认 `2468`）配合 `so-mark`（如 `ip rule add not fwmark <mark> table 2468`）防环。
    - 新建设备时尝试开启 `IFF_VNET_HDR` TUN offload（TSO/USO），不支持时自动回退。
    - **`auto-redirect: true` 会直接报错拒绝。**

=== "macOS"

    - 命名设备名**必须以 `utun` 开头**（如 `utun1989`）。
    - 全路由模式安装 `/1` 路由并通过 `-ifscope <default_iface>` 绕过物理网卡防止回环。
    - `dns-mode: auto` 在 macOS 上解析为 `disabled`（不会自动改写系统 DNS）。

=== "FreeBSD"

    - 采用多路由表（`setfib(2)` + `net.fibs`）：FIB 0 默认路由指向 TUN，ClashRS 进程切入 bypass FIB（编号取 `route-table`），并将状态持久化至临时文件以支持崩溃重启自愈。

=== "Android 与 iOS"

    - **仅支持 `fd://<N>`**（传入命名设备会直接报错）。
    - 路由由宿主 VPN 服务（`VpnService` / `NEPacketTunnelProvider`）负责管理。
    - 在 `--service-mode` 下禁止使用 `fd://`。

## 配置示例

=== "Mihomo 风格（桌面端推荐）"

    ```yaml
    ipv6: true

    dns:
      enable: true
      ipv6: true
      enhanced-mode: fake-ip
      fake-ip-range: 198.18.0.1/16
      default-nameserver:
        - 223.5.5.5
        - 8.8.8.8
      nameserver:
        - https://1.1.1.1/dns-query

    tun:
      enable: true
      stack: mixed
      auto-route: true
      auto-detect-interface: true
      strict-route: true
      dns-hijack:
        - any:53
      route-exclude-address:
        - 192.168.0.0/16
        - 10.0.0.0/8
    ```

=== "Linux 网关原生风格"

    ```yaml
    routing-mark: 6666

    tun:
      enable: true
      device-id: "dev://utun1989"
      gateway: 198.18.0.1/24
      route-all: true
      route-table: 2468
      so-mark: 6666
      dns-hijack:
        - any:53
    ```
