# Inbounds

## Listen on a port

Top-level port options create named listeners. This example enables separate ports for HTTP and SOCKS:

```yaml
port: 7890
socks-port: 7891
```

| Option | Listener name |
| --- | --- |
| `port` | `HTTP-IN` |
| `socks-port` | `SOCKS-IN` |
| `mixed-port` | `MIXED-IN` |
| `tproxy-port` | `TPROXY-IN` (requires TPROXY support) |

## Define a listener

Use `listeners` to choose a name, protocol, port and bind address:

```yaml
listeners:
  - name: in-http
    type: http
    listen: 127.0.0.1
    port: 15201
```

Common listener types include `http`, `socks`, `mixed`, `tproxy` and `tunnel`. Available types depend on the build. A `tunnel` listener can set `proxy` to forward its traffic through a named outbound.

### Bind address

`listen` accepts an IPv4 or IPv6 address. Use `127.0.0.1` or `localhost` for IPv4 loopback, `"*"` for all IPv4 interfaces, or `"::"` for all IPv6 interfaces.
