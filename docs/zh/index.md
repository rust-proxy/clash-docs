# ClashRS 用户手册

ClashRS 是用 Rust 编写的规则代理。它可以为应用程序提供 HTTP 和 SOCKS 代理，也可以通过 TUN 设备接管网络流量。

- [快速开始](quick-start.md)介绍如何启动本地代理或使用图形界面。
- [入站监听](config/inbounds.md)介绍如何配置接收连接的端口和地址。
- [完整配置示例](config/full.md)展示 DNS、出站代理和路由规则如何配合使用。

## 功能

ClashRS 可以按来源、目的地址、域名或 GeoIP 分流，也可以加载远程代理和规则。DNS 解析支持 UDP、TCP、DoH 和 DoT。出站协议包括 Shadowsocks、Trojan 和 VMess，并支持分布式追踪。详见[项目功能列表](https://github.com/Watfaq/clash-rs#-features)。
