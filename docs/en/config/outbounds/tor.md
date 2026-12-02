# Tor Outbound (`type: tor`)

Routes TCP traffic through the embedded Arti Tor client.

- **Feature**: `onion` (**not** in `standard`; build with `--features plus` or `--features onion`).
- **UDP**: Not supported (`false`).
- **`connect-via`**: Not supported (does not use `CommonConfigOptions`).

## Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `string` | Yes | — | Unique proxy name. |
| `interface` | `string` | No | `None` | Outbound network interface name (fails on non-Android if the interface is not found). |
| `routing-mark` | [`SocketMark`](../types.md#socketmark) | No | `None` | Linux/Android `SO_MARK`. |

## Example

```yaml
proxies:
  - name: tor-exit
    type: tor
```
