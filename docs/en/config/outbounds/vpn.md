# WireGuard, SSH, Tailscale & Tor Outbounds

## WireGuard (`type: wireguard`)

Userspace WireGuard client implemented with BoringTun.

- **Feature**: `wireguard` (enabled in `standard` / default builds).
- **`connect-via`**: Ignored at runtime.

### Fields

| Key | Alias | Type | Required | Default | Description |
| --- | --- | --- | --- | --- | --- |
| `name`, `server`, `port` | — | Common | Yes | — | Peer endpoint hostname/IP and UDP port. |
| `private-key` | — | `string` | Yes | — | Base64 WireGuard client private key. |
| `public-key` | — | `string` | Yes | — | Base64 peer public key. |
| `pre-shared-key` | `preshared-key` | `string` | No | `None` | Optional Base64 pre-shared key. |
| `ip` | — | IPv4 CIDR | Yes | — | Local tunnel IPv4 CIDR (e.g. `10.0.0.2/32`). |
| `ipv6` | — | IPv6 CIDR | No | `None` | Local tunnel IPv6 CIDR. |
| `mtu` | — | `u16` | No | `1420` | WireGuard tunnel MTU. |
| `udp` | — | `bool` | No | `false` | Enable UDP relay over the tunnel. |
| `remote-dns-resolve` | — | `bool` | No | `false` | Resolve destination domains through `dns` servers over the tunnel. |
| `dns` | — | `list[IP]` | No | `None` | DNS server IPs (port 53) used when `remote-dns-resolve: true`. |
| `allowed-ips` | — | `list[CIDR]` | No | `[]` | Allowed peer CIDRs. |
| `reserved-bits` | — | `list[u8]` | No | `[0, 0, 0]` | 3-byte WireGuard reserved field (first 3 bytes used when length >= 3). |

```yaml
proxies:
  - name: wg-peer
    type: wireguard
    server: wg.example.com
    port: 51820
    ip: 10.66.66.2/32
    ipv6: fd42:42:42::2/128
    private-key: "BASE64_PRIVATE_KEY"
    public-key: "BASE64_PEER_PUBLIC_KEY"
    mtu: 1280
    udp: true
    remote-dns-resolve: true
    dns:
      - 1.1.1.1
    reserved-bits: [0, 0, 0]
```

---

## SSH (`type: ssh`)

- **Feature**: `ssh` (enabled in `standard` / default builds).
- **UDP**: Not supported (`false`).
- **`connect-via`**: TCP supported.

### Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name`, `server`, `port`, `connect-via` | Common | Yes (except `connect-via`) | — | Standard outbound options. |
| `username` | `string` | Yes | — | SSH login username. |
| `password` | `string` | No | `None` | Password authentication secret. |
| `private-key` | `string` | No | `None` | Inline key (if containing `"PRIVATE KEY"`) or key file path (supports `~` home expansion). |
| `private-key-passphrase` | `string` | No | `None` | Passphrase for encrypted private key. |
| `host-key` | `list[string]` | No | `None` | OpenSSH public key strings to pin the server host key. If empty/omitted, host keys are not verified. |
| `host-key-algorithms` | `list[string]` | No | `None` | Allowed algorithms: `ssh-ed25519` (`ed25519`), `rsa-sha2-256`, `rsa-sha2-512`, `ssh-rsa` (`rsa`), `ecdsa-sha2-nistp256`, `ecdsa-sha2-nistp384`, `ecdsa-sha2-nistp521`. |
| `totp-opt` | map | No | `None` | Keyboard-interactive TOTP configuration:<br>- `otp-auth: "<BASE32_SECRET>"` (RFC 6238 defaults), or<br>- `common: { secret, screw, step, digits, algorithm }` (`algorithm`: `SHA1` \| `SHA256` \| `SHA512`). |

```yaml
proxies:
  - name: ssh-bastion
    type: ssh
    server: ssh.example.com
    port: 22
    username: ops
    private-key: ~/.ssh/id_ed25519
    host-key:
      - "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIExampleKeyData..."
    totp-opt:
      otp-auth: "JBSWY3DPEHPK3PXP"
```

---

## Tailscale (`type: tailscale`)

Integrates directly into a Tailscale tailnet or self-hosted Headscale coordination server as a userspace node.

- **Feature**: `tailscale` (enabled in `standard` / default builds).
- **UDP**: Always enabled.
- **`connect-via`**: Not supported (does not use `CommonConfigOptions`).

### Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `string` | Yes | — | Unique proxy name. |
| `auth-key` | `string` | No | `None` | Tailscale / Headscale pre-authentication key. |
| `hostname` | `string` | No | `None` | Requested tailnet hostname. |
| `state-dir` | `string` | No | `None` | Directory for persisting `<state-dir>/tailscale_state.json` (relative to config directory). If unset with `ephemeral: false`, state lives in memory only with a warning. |
| `control-url` | `string` | No | Official Tailscale control plane | Custom coordination server URL (e.g. Headscale). |
| `client-name` | `string` | No | `"clash-rs"` | Client identifier reported to the control server. |
| `ephemeral` | `bool` | No | `false` | Register as an ephemeral node (ignores `state-dir` persistence). |

```yaml
proxies:
  - name: tailnet
    type: tailscale
    auth-key: "tskey-auth-REPLACE_ME"
    hostname: clash-rs-node
    state-dir: tailscale-state
    control-url: "https://headscale.example.com"
    ephemeral: false
```

---

## Tor (`type: tor`)

Routes TCP traffic through the embedded Arti Tor client.

- **Feature**: `onion` (**not** in `standard`; build with `--features plus` or `--features onion`).
- **UDP**: Not supported (`false`).
- **`connect-via`**: Not supported (does not use `CommonConfigOptions`).

### Fields

| Key | Type | Required | Default | Description |
| --- | --- | --- | --- | --- |
| `name` | `string` | Yes | — | Unique proxy name. |
| `interface` | `string` | No | `None` | Outbound network interface name (fails on non-Android if the interface is not found). |
| `routing-mark` | [`SocketMark`](../types.md#socketmark) | No | `None` | Linux/Android `SO_MARK`. |

```yaml
proxies:
  - name: tor-exit
    type: tor
```
