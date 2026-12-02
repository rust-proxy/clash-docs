# Quick start

Download the binary for your platform from the [ClashRS releases](https://github.com/Watfaq/clash-rs/releases) and make it available as `clash-rs` on your PATH.

## Start an HTTP proxy

Save the following as `config.yaml`:

```yaml
port: 7890
```

Check the configuration, then start ClashRS:

```sh
clash-rs -t -c config.yaml
clash-rs -c config.yaml
```

Set your application's HTTP proxy to `127.0.0.1:7890`. See [Inbounds](config/inbounds.md) for SOCKS and named listeners, or the [full configuration example](config/full.md) for routing and outbound settings.

## Use a GUI

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) provides a graphical interface for ClashRS.
