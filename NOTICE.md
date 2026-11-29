# NOTICE

KitKat 最初是从 KeyCat 的历史 GPL-3.0 源码快照 fork 而来的。

## 上游来源

- 原始项目：KeyCat，作者 ElloboDK
- 快照仓库：<https://github.com/DevYangJC/KeyCat>
- 快照提交：`06bc85669fd62de41eeb7bf7f63f7dba12a75d35`
- 原始许可：GNU General Public License v3.0（见 `LICENSE`）

原作者版权归 ElloboDK 所有。

## Mac-only Rust 重写

当前分支移除了：

- `web/`：原 three.js 前端场景
- `win/`：Windows Tauri/Rust 外壳
- `mac/`：macOS Swift/AppKit 外壳
- `site/`、`tools/`、原 Pages / Build workflow

现在的实现是 macOS only、纯 Rust：

- `src/main.rs`：猫、键盘、输入响应、窗口
- `macroquad`：2D 渲染
- `assets/KitKat.icns`：从原快照渲染图生成的 App 图标源

## 名称说明

“KeyCat” 名称和原图标不属于本项目授权范围。KitKat 与官方 KeyCat 无关，也与任何食品品牌无关。请勿将本项目冒充官方版本发布。

## 第三方组件

- macroquad：MIT / Apache-2.0
- miniquad、glam、fontdue 等依赖按其各自许可证使用
