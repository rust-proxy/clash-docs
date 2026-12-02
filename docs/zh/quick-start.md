# 快速开始

从 [ClashRS 发布页](https://github.com/Watfaq/clash-rs/releases)下载适合当前平台的可执行文件，放到 PATH 中，确保可以运行 `clash-rs`。

## 启动 HTTP 代理

将以下内容保存为 `config.yaml`：

```yaml
port: 7890
```

先检查配置，再启动 ClashRS：

```sh
clash-rs -t -c config.yaml
clash-rs -c config.yaml
```

将应用程序的 HTTP 代理设为 `127.0.0.1:7890`。要使用 SOCKS 或自定义监听器，请参阅[入站监听](config/inbounds.md)。路由和出站配置可参考[完整配置示例](config/full.md)。

## 使用图形界面

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) 提供支持 ClashRS 的图形界面。
