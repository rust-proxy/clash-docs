# Tor 出站（`type: tor`）

通过内嵌的 Arti Tor 客户端路由 TCP 流量。

- **编译特性**：`onion`（**`standard` 默认不含**，需使用 `--features plus` 或 `--features onion` 编译）。
- **UDP**：不支持（`false`）。
- **`connect-via`**：不支持（不使用 `CommonConfigOptions`）。

## 字段

| YAML 键名 | 类型 | 必填 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| `name` | `string` | 是 | — | 全局唯一节点名。 |
| `interface` | `string` | 否 | 无 | 指定出站网卡名（非 Android 平台若找不到该网卡会报错）。 |
| `routing-mark` | [`SocketMark`](../types.md#socketmark) | 否 | 无 | Linux / Android 路由标记（`SO_MARK`）。 |

## 配置示例

```yaml
proxies:
  - name: tor-exit
    type: tor
```
