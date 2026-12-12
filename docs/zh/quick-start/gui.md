# 图形客户端与 Web 面板

ClashRS 既可以配合桌面图形客户端与基于 `clash-ffi` 的移动应用使用，也可以通过内置或外置 Web 面板在浏览器中进行可视化管理。

## 桌面端客户端

### Clash Nyanpasu

[Clash Nyanpasu](https://github.com/LibNyanpasu/clash-nyanpasu) 在 Windows、macOS 与 Linux 上均直接支持切换使用 ClashRS 内核。

### Clash Verge

ClashRS 已针对 Clash Verge 的配置与 Windows TUN 参数提供兼容支持：

1. 在 Clash Verge 内核设置中选择 **ClashRS** 内核。
2. 若使用 **Clash Verge Service**（服务模式），请将配置文件及所有引用的外部文件（GeoData、Provider、证书等）放在服务运行目录内，因为服务模式会强制开启 [安全路径约束](../guides/compatibility.md#safe-paths)。
3. 在 Windows 上开启 **TUN** 时，无论界面中选择哪种协议栈选项（`system`、`gvisor`、`mixed`），ClashRS 均统一使用内置 Rust 网络协议栈；只要 `wintun.dll` 存在或已内嵌即可直接工作。

### clash-rs-desktop（概念验证）

[clash-rs-desktop](https://github.com/oxi-proxy/clash-rs-desktop)（ChocLite 桌面版）是一个面向 Windows 与 Linux 的 ClashRS 桌面客户端，目前处于**概念验证（PoC）阶段**，支持系统代理模式与基于后台服务的 TUN 增强模式。

## 移动端客户端

| 平台 | 客户端 | 说明 |
| --- | --- | --- |
| **Android** | [clash-android](https://github.com/rust-proxy/clash-android) | **概念验证（PoC）阶段**；基于 `clash-ffi`，支持 Android VPN `fd://` TUN 与 TProxy |
| **iOS / iPadOS** | [ChocLite](https://apps.apple.com/app/id6467517938) | 基于 ClashRS 构建的官方 iOS 客户端（[TestFlight 测试版](https://testflight.apple.com/join/cLy4Ub5C)） |

## 内置与外置 Web 面板

配置 `external-controller` 后，即可通过 `/ui/` 路径访问 Web 管理界面。

### 使用内置面板

默认发布版启用了 `dashboard` 编译特性，无需额外下载前端资源：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
```

启动后在浏览器访问 `http://127.0.0.1:9090/ui/` 即可。

面板还提供 **AI 助手**页面，可接入 Claude 或任意 OpenAI 兼容模型，并通过 MCP 操作内核。详见 [MCP 与 AI 助手](../guides/mcp.md#ai-assistant-in-the-dashboard)。

### 使用外置面板（`external-ui`）

如需使用第三方前端面板（如 Metacubexd、Yacd 等），可配置 `external-ui` 与可选的 `external-ui-url`：

```yaml
external-controller: 127.0.0.1:9090
secret: "change-me"
external-ui: ui
external-ui-url: "https://github.com/MetaCubeX/metacubexd/archive/refs/heads/gh-pages.zip"
```

- `external-ui` 相对于工作目录（`-d`）解析，并受安全路径检查约束。
- 当目录不存在或为空且配置了 `external-ui-url` 时，ClashRS 会自动下载并解压（支持 `.zip` 与 `.tgz`）。
- `external-ui-url` 支持以下 URL 片段参数：
  - `#force=true`：即使目录非空也强制重新下载。
  - `#_clash_outbound=<name>`：通过指定出站代理下载面板压缩包。
- 若目录缺失/为空且未下载成功，在启用 `dashboard` 特性时会自动回退到内置面板。

!!! warning "对外暴露控制端口的安全要求"
    当 `external-controller` 监听非本机回环地址（如 `0.0.0.0:9090`）时，ClashRS 强制要求同时配置非空 `secret` 和 CORS 允许来源（`external-controller-cors` 或 `cors-allow-origins`），否则控制接口会拒绝启动。详见 [REST API 与外部控制](../guides/api.md)。
