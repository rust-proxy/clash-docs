# ClashRS 用户手册

本站用 Zensical 分别构建英文和简体中文手册。发布入口为 [docs.watfaq.com/clash/](https://docs.watfaq.com/clash/)。

## 本地构建和预览

在本文档仓库根目录使用 Python 3.13 运行：

```sh
python -m pip install -r requirements.txt
python build.py
python tests/check_site.py
python -m http.server 8000 --bind 127.0.0.1 --directory site
```

打开 <http://127.0.0.1:8000/clash/> 选择语言。两套站点分别位于 `/clash/en/` 和 `/clash/zh/`。

推送到 `master` 后，CI 会构建并检查双语站点，再将 `site/` 作为 Pages 产物直接部署。在仓库的 **Settings → Pages** 中，将 **Source** 设为 **GitHub Actions**，自定义域名使用 `docs.watfaq.com`。

只预览一种语言并在编辑时自动刷新，可以使用 `zensical serve -f zensical.toml`（英文）或 `zensical serve -f zensical.zh.toml`（简体中文）。跨语言切换请使用上述双语预览。

## 维护文档

- 在 `docs/en/` 和 `docs/zh/` 使用相同的相对路径，语言菜单通过该路径切换到对应文章。
- 在 `zensical.toml` 和 `zensical.zh.toml` 中分别维护导航标题。尚未翻译的页面可以先在对应路径放入带有英文原文链接的简短说明。
- 两种语言的完整配置示例都引用 `shared/full-example.md`，修改示例只需编辑这一份文件。站点图标位于 `overrides/assets/images/`。
