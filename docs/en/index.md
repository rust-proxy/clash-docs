# ClashRS User Manual

ClashRS is a rule-based network proxy written in Rust. It can serve HTTP and SOCKS clients or act as a network gateway through a TUN device.

- [Quick start](quick-start.md) walks through starting a local proxy or choosing a graphical interface.
- [Inbounds](config/inbounds.md) explains how to accept connections.
- [Full configuration example](config/full.md) shows how DNS, outbounds and routing rules fit together.

## Features

ClashRS can route traffic by source, destination, domain or GeoIP and load remote proxy and rule providers. Its DNS resolver supports UDP, TCP, DNS over HTTPS and DNS over TLS. Outbound protocols include Shadowsocks, Trojan and VMess. ClashRS also supports distributed tracing. See the [ClashRS feature list](https://github.com/Watfaq/clash-rs#-features).
