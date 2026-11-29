# NOTICE

KitKat 是从 KeyCat 的历史源码快照 fork 而来的衍生项目。

## 上游来源

- 原始项目：KeyCat，作者 ElloboDK
- 快照仓库：<https://github.com/DevYangJC/KeyCat>
- 快照提交：`06bc85669fd62de41eeb7bf7f63f7dba12a75d35`
- 原始许可：GNU General Public License v3.0（见 `LICENSE`）

本 fork 保留了上游原始代码的版权声明。原作者为 ElloboDK；Copyright (C) 2026 ElloboDK。

## 本 fork 的修改

- 项目名及可见文案改为 KitKat。
- Bundle ID / Windows identifier 改为 `dev.lanzhihongjp.kitkat`。
- 移除了 macOS 与 Windows 的自动更新逻辑及更新清单生成。
- 移除了原 CLA，下载页和文档改为指向 `lanzhihongjp/KitKat`。
- 资源文件名改为 `kitkat-*.gif`；图片内容仍需替换为完全自有素材。
- macOS 部署目标降到 12.0，并用本地 `assumeMain()` helper 替代 13+ SDK 的 `MainActor.assumeIsolated`；已在 macOS 12.7.6 + Xcode CLT 14.2 上构建、启动和 WebGL 快照验证。

本 fork 由 `lanzhihongjp` 维护，不包含任何自动更新功能。

## 名称说明

“KeyCat” 名称及原图标不属于本项目授权范围。KitKat 与官方 KeyCat 无关，也与任何食品品牌无关。请勿将本项目冒充官方版本发布。

## 第三方组件

- three.js：MIT，见 `web/THREE_LICENSE`
- Tauri：MIT / Apache-2.0
- 其他构建工具按各自许可证使用
