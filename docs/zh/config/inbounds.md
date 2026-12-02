# 入站监听

## 配置端口

顶层端口字段会创建带有预设名称的监听器。以下配置分别开启 HTTP 和 SOCKS 端口：

```yaml
port: 7890
socks-port: 7891
```

| 字段 | 监听器名称 |
| --- | --- |
| `port` | `HTTP-IN` |
| `socks-port` | `SOCKS-IN` |
| `mixed-port` | `MIXED-IN` |
| `tproxy-port` | `TPROXY-IN`（需要 TPROXY 支持） |

## 自定义监听器

通过 `listeners` 可以指定监听器名称、协议、端口和绑定地址：

```yaml
listeners:
  - name: in-http
    type: http
    listen: 127.0.0.1
    port: 15201
```

常见类型包括 `http`、`socks`、`mixed`、`tproxy` 和 `tunnel`，可用类型取决于构建时启用的功能。`tunnel` 监听器可以通过 `proxy` 指定转发流量的出站名称。

### 绑定地址

`listen` 接受 IPv4 或 IPv6 地址。`127.0.0.1` 和 `localhost` 表示 IPv4 回环地址，`"*"` 表示所有 IPv4 接口，`"::"` 表示所有 IPv6 接口。
