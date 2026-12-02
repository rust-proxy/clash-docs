# 代理组（`proxy-groups`）

代理组将单个出站节点和 [`proxy-providers`](providers.md#proxy-providers) 组合为手动选择、自动测速、故障转移、负载均衡、链式代理或智能评分选路策略。

## 通用规则

- 组名必须全局唯一，且不能为保留名称 `DIRECT` 或 `REJECT`。
- 每个代理组必须通过 `proxies` 和/或 `use` 至少包含一个代理成员。
- 支持代理组嵌套引用；ClashRS 在初始化时做 DAG 拓扑排序并拒绝循环依赖。
- 系统会自动创建内置 **`GLOBAL`** 代理组（`type: select`、`udp: true`），包含所有静态节点、代理组与 `proxy-providers`。
- `url-test`、`fallback` 与 `load-balance` 的 `interval` 同时接受整数或数字字符串（单位秒），`0` 表示禁用自动定时测速。

!!! note "未实现的 Mihomo 代理组字段"
    `filter`、`exclude-filter`、`exclude-type`、`hidden`、`include-all`、`include-all-proxies`、`include-all-providers`、`disable-udp`、`expected-status`、`timeout`、`max-failed-times`、`interface-name`、`routing-mark` 在 ClashRS 代理组中未定义（非严格模式下静默忽略）。

---

## 支持的代理组类型（共 6 种）

### 1. `select`（手动选择）

通过 Web 面板或 `PUT /proxies/{name}` 手动切换节点。默认选第一个成员；开启 `profile.store-selected: true`（默认）时会自动记住并恢复上次选择。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 代理组名。 |
| `type` | `"select"` | 是 | — | 组类型。 |
| `proxies` | `list[string]` | 与 `use` 至少其一 | 无 | 静态代理或子代理组名称列表。 |
| `use` | `list[string]` | 与 `proxies` 至少其一 | 无 | 引用的 `proxy-providers` 键名列表。 |
| `udp` | `bool` | 否 | `true` | 为 `true` 时委托给当前选中节点的 UDP 能力；为 `false` 时强制禁用 UDP。 |
| `url` | `string` | 否 | `http://www.gstatic.com/generate_204` | 仅用于手动触发测速。 |
| `icon` | `string` | 否 | 无 | 通过 REST API 暴露给面板的图标地址。 |

---

### 2. `url-test`（自动测速选优）

按周期执行 HTTP 测速，自动选择最低延迟的可用节点。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 代理组名。 |
| `type` | `"url-test"` | 是 | — | 组类型。 |
| `proxies` / `use` | `list[string]` | 至少其一 | 无 | 成员节点或提供者。 |
| `url` | `string` | **是** | — | 健康检查 URL（如 `http://www.gstatic.com/generate_204`）。 |
| `interval` | `u64`（秒） | **是** | — | 自动测速间隔（`0` 禁用定时测速）。 |
| `tolerance` | `u16`（毫秒） | 否 | `0` | 切换节点的延迟容差阈值。 |
| `lazy` | `bool` | 否 | `false` | 是否仅在有流量经过时才触发测速。 |
| `icon` | `string` | 否 | 无 | 面板图标。 |

**高级运行时特性**：

- **手动锁定**：可通过 `PUT /proxies/{name}` 传入 `{"name": "<node>"}` 临时锁定到指定节点；传入 `""`（或无同名节点时的 `"auto"` / `"default"`）即可解除锁定恢复自动测速。
- **被动熔断器（Circuit Breaker）**：60 秒内连续 3 次连接失败会触发 30 秒冷却，期间优先绕过故障节点。
- **高吞吐防抖**：全局速率超过 250 KB/s 时跳过常规测速切换（除非当前节点失效或触发熔断）。
- **自适应容差**：连续 12 轮未切换且平均延迟差 > 20 ms 时，临时将有效容差下调至 20 ms，切换后恢复配置的 `tolerance`。

---

### 3. `fallback`（故障转移）

按列表顺序选择第一个存活节点；若全部不可用则回退到第一个节点。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`type`、`proxies`、`use`、`icon` | 同上 | — | — | `type: fallback`。 |
| `url` | `string` | **是** | — | 健康检查 URL。 |
| `interval` | `u64`（秒） | **是** | — | 检测间隔。 |
| `lazy` | `bool` | 否 | `false` | 延迟检测开关。 |

---

### 4. `load-balance`（负载均衡）

在存活节点间分发连接。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name`、`type`、`proxies`、`use`、`icon` | 同上 | — | — | `type: load-balance`。 |
| `url` | `string` | **是** | — | 健康检查 URL。 |
| `interval` | `u64`（秒） | **是** | — | 检测间隔。 |
| `lazy` | `bool` | 否 | `false` | 延迟检测开关。 |
| `strategy` | `"consistent-hashing"` \| `"round-robin"` \| `"sticky-session"` | 否 | `"consistent-hashing"` | 分配策略。 |

!!! note "当前运行时实现说明"
    - 虽然配置解析接受全部三种 `strategy`，当前出站管理器实例化时实际生效的是默认的 **`consistent-hashing`**（基于目标 eTLD+1 域名或目标 IP 的 Murmur3 + Jump Hash）。
    - `load-balance` 当前运行时不支持 UDP（`support_udp()` 返回 `false`）。

---

### 5. `relay`（链式多跳代理）

将节点按顺序串联转发（`proxies[0] -> proxies[1] -> ... -> 目标`），支持 TCP 与 UDP 链式转发。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 代理组名。 |
| `type` | `"relay"` | 是 | — | 组类型。 |
| `proxies` / `use` | `list[string]` | 至少其一 | 无 | 按跳转顺序排列的代理列表。 |
| `url` | `string` | 否 | `http://www.gstatic.com/generate_204` | 手动测速 URL。 |
| `icon` | `string` | 否 | 无 | 面板图标。 |

---

### 6. `smart`（智能评分选路）

综合历史延迟、成功率、延迟趋势、稳定性、丢包率、RTT 与失败惩罚动态打分选优。TCP 连接支持指数退避重试（100 ms 起，上限 5 s），UDP 直接走最优节点不重试。开启 `profile.store-smart-stats: true` 时每 30 秒持久化统计数据。

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 代理组名。 |
| `type` | `"smart"` | 是 | — | 组类型。 |
| `proxies` / `use` | `list[string]` | 至少其一 | 无 | 成员节点或提供者。 |
| `udp` | `bool` | 否 | `true` | 是否支持 UDP。 |
| `lazy` | `bool` | 否 | `false` | 延迟评估开关。 |
| `url` | `string` | 否 | 无 | 可选测试 URL。 |
| `max-retries` | `u32` | 否 | 自适应（`2..=6`，初始 `3`） | TCP 最大重试次数；省略或为 `0` 时按平均成功率动态计算。 |
| `bandwidth-weight` | `f64` | 否 | `0.0`（禁用） | 大于 `0.0` 时将 `delay * 0.1 * bandwidth-weight` 计入节点评分。 |
| `site-stickiness` | `f64` | 否 | 无 | 兼容解析字段（尚未接入运行时）。 |
| `icon` | `string` | 否 | 无 | 面板图标。 |

## 配置示例

```yaml
proxy-groups:
  - name: PROXY
    type: select
    proxies:
      - AUTO
      - SMART
      - FALLBACK
      - DIRECT

  - name: AUTO
    type: url-test
    use:
      - sub-provider
    url: http://www.gstatic.com/generate_204
    interval: 300
    tolerance: 50

  - name: SMART
    type: smart
    use:
      - sub-provider
    udp: true
    max-retries: 3
    bandwidth-weight: 0.2

  - name: FALLBACK
    type: fallback
    proxies:
      - node-a
      - node-b
      - DIRECT
    url: http://www.gstatic.com/generate_204
    interval: 300

  - name: CHAIN
    type: relay
    proxies:
      - entry-node
      - exit-node
```
