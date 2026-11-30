# Backlog

状态流：`SPEC -> ARCHITECTED -> TODO -> DEV -> SELF_TESTED -> TEST -> REJECTED|PASSED -> REVIEW -> MERGED`

## Round 01 — 桌面外壳补齐

| 任务 ID | 对应需求 | 内容 | 状态 | 依赖 |
|---|---|---|---|---|
| SHELL-003 | 菜单栏猫图标 | 创建 `NSStatusItem`，显示 🐈‍⬛，点击/右键弹菜单 | MERGED | objc 菜单 target |
| SHELL-004 | 显示/隐藏 | 菜单项切换浮窗可见性 | MERGED | SHELL-003 |
| SHELL-005 | 退出 | 菜单「退出 KitKat」 | MERGED | SHELL-003 |
| SHELL-006 | 拖拽移动 | 按住猫身拖动浮窗 | MERGED | 命中测试 + AppKit 坐标 |
| SHELL-007 | 回到右下角 | 菜单项重置位置 | MERGED | SHELL-006 |
| SHELL-013 | 全局鼠标 | 不聚焦也能收到鼠标移动/点击 | MERGED | AppKit monitor |
| TEST-001 | trace 日志 | `KITKAT_DEBUG=1` 写状态迁移 | MERGED | 无 |

## Round 02 — 视觉与配置

| 任务 ID | 对应需求 | 内容 | 状态 |
|---|---|---|---|
| VIS-002 | 11 种毛色 | 从 `kitkat-tour.gif` 提取各毛色帧，建立 `SpriteSheet` 映射 | MERGED |
| VIS-003~008 | 外观开关 | 花纹/眼睛/手套/项圈/腮红/胡须 | TODO |
| VIS-011~013 | 桌面项 | 键盘颜色/鼠标线/杯子 | TODO |
| SHELL-009 | 大小 | 五档缩放并持久化 | MERGED |
| SHELL-010 | 透明度 | 四档透明度并持久化 | MERGED |
| SHELL-017 | 设置窗口 | 原生 AppKit 设置面板 | TODO |## Round 03 — 行为补齐

| 任务 ID | 对应需求 | 内容 | 状态 |
|---|---|---|---|
| BEH-002 | twitch/lean/dream | 小动作补齐 | TODO |
| BEH-013 | 打招呼 | greeting + heart | MERGED |
| BEH-014 | 生闷气文案 | sulk 完整流程 | MERGED |
| BEH-015 | 深夜催睡 | nightAt 判断和提示 | MERGED |
| BEH-018 | 双猫互拍 | swat/blink 事件 | TODO |
| IN-007 | F 键标签 | F1-F12 映射数字键 | TODO |
| IN-008 | CapsLock 补偿 | 自动 keyUp | TODO |
| IN-015 | 隐私模式 | 不显示键名 | MERGED |## Round 04 — 输出与分发

| 任务 ID | 对应需求 | 内容 | 状态 |
|---|---|---|---|
| SHELL-018 | 今日小结卡片 | 原生窗口显示统计 | TODO |
| SHELL-019 | GIF 录制 | 3 秒 GIF | TODO |
| SHELL-020 | 图片保存 | PNG/GIF 到图片目录 | TODO |
| VIS-015 | 声音 | 呼噜/键盘音效 | TODO |
| DIST-001 | macOS 构建 | `.app` 打包和本地签名 | TODO |
| DIST-002 | Release | tag 构建发布 | TODO |
| DIST-003 | Pages | 下载页恢复 | TODO |

## 已完成（历史状态）

| 任务 | 状态 |
|---|---|
| 桌面透明浮层 | PASSED / MERGED |
| 原版黑猫精灵帧 | PASSED / MERGED |
| 行为状态机主干 | PASSED / MERGED |
| 本地 memory.txt | PASSED / MERGED |
| Cmd+Q / Esc / Cmd+H / F9 | PASSED / MERGED |
| 功能审计文档 | PASSED / MERGED |
