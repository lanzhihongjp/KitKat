# 复刻需求规格（Replication Spec）

这份文档是研发/测试的唯一验收口径。每条需求都有 ID、原版行为、验收标准（AC）、当前状态和源码依据。

状态：✅ 已实现 / ◐ 部分 / ⬜ 未实现 / ➖ 不适用

优先级：P0（必须）、P1（高）、P2（中）、P3（低）

---

## A. 原生外壳（macOS）

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| SHELL-001 | 透明无边框桌面浮层 | 窗口无标题栏；背景透明；猫浮在桌面上 | ✅ | P0 | `LSUIElement`, `NSPanel` |
| SHELL-002 | 不进 Dock | Dock 中不显示 App 图标 | ✅ | P0 | `activationPolicy(.accessory)` |
| SHELL-003 | 菜单栏猫图标 | 右上角出现猫状态项；点击/右键打开菜单 | ⬜ | P0 | `NSStatusItem` |
| SHELL-004 | 显示/隐藏 | 菜单中能切换浮窗可见性 | ◐ | P0 | AppMenu |
| SHELL-005 | 退出 | 菜单「退出 KitKat」和 Cmd+Q / Esc 均可退出 | ◐ | P0 | AppMenu |
| SHELL-006 | 拖拽移动 | 按住猫身体拖动，松开保存位置 | ⬜ | P0 | `originX/originY` |
| SHELL-007 | 回到右下角 | 菜单项把猫放回默认位置 | ⬜ | P1 | AppMenu |
| SHELL-008 | 鼠标穿透 | 开关后点击落到下层窗口，猫仍显示和反应 | ⬜ | P1 | AppMenu |
| SHELL-009 | 大小可调 | 特小/小/中/大/特大五档，改后立刻生效 | ⬜ | P1 | `catScale` |
| SHELL-010 | 透明度可调 | 不透明/85%/70%/55% 四档 | ⬜ | P1 | `opacity` |
| SHELL-011 | 输入监控权限提示 | 权限缺失时弹窗并跳系统设置，授权后可重启 | ⬜ | P0 | `explainPermission()` |
| SHELL-012 | 全局键盘监听 | App 不聚焦也能收到键盘事件 | ◐ | P0 | `CGEventTap` |
| SHELL-013 | 全局鼠标监听 | App 不聚焦也能收到移动/点击/滚轮 | ◐ | P0 | `NSEvent` monitors |
| SHELL-014 | 卡键释放 | 失去焦点后释放仍按下的键 | ⬜ | P1 | `releaseLostKeys()` |
| SHELL-015 | 状态诊断 | `status.txt` 记录权限、帧率、按键数 | ⬜ | P2 | `reportStatus()` |
| SHELL-016 | 日志 | `log.txt` 记录生命周期事件 | ⬜ | P2 | `log()` |
| SHELL-017 | 设置窗口 | 菜单打开设置窗口，改设置即时生效 | ⬜ | P0 | `SettingsWindow` |
| SHELL-018 | 今日小结窗口 | 菜单打开卡片，显示统计和等级 | ⬜ | P2 | `StatsWindow` |
| SHELL-019 | 拍动图 | 录 3 秒 GIF 并保存到图片目录 | ⬜ | P2 | `cat.record(3)` |
| SHELL-020 | 图片保存 | GIF/PNG 保存到 `~/Pictures/KitKat` 并 Finder 选中 | ⬜ | P2 | `saveToPictures()` |
| SHELL-021 | 再次打开 App | 已运行时再次打开，弹出设置 | ⬜ | P2 | 原 README |
| SHELL-022 | 双猫 | 第二只猫，毛色、相处模式、互拍/分工 | ⬜ | P3 | AppMenu / behavior |

---

## B. 外观与桌面

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| VIS-001 | 原版黑猫视觉 | 截图与原版 GIF 帧一致（当前精灵表） | ✅ | P0 | `assets/cat-sprites.png` |
| VIS-002 | 11 种毛色 | 可切换黑/奶牛/橘/蓝灰/白/三花/暹罗/布偶/德文/银虎斑/狸花 | ⬜ | P1 | AppMenu / fur.js |
| VIS-003 | 花纹 | 纯色 / 虎斑条纹；暹罗布偶可重点色柔和渐变 | ⬜ | P2 | AppMenu |
| VIS-004 | 眼睛颜色 | 跟随毛色/金/绿/蓝/琥珀/鸳鸯眼 | ⬜ | P2 | AppMenu |
| VIS-005 | 眼睛高光 | 无/经典/闪亮 | ⬜ | P2 | AppMenu |
| VIS-006 | 手套颜色 | 跟随毛色/白/黑/粉 | ⬜ | P2 | AppMenu |
| VIS-007 | 项圈 | 无/红/蓝/粉/绿铃铛 | ⬜ | P2 | AppMenu |
| VIS-008 | 腮红/胡须 | 独立开关 | ⬜ | P2 | AppMenu |
| VIS-009 | 立体效果 | 2D / 3D 切换 | ⬜ | P2 | AppMenu |
| VIS-010 | 节日装扮 | 圣诞/万圣/春节/生日帽子围巾 | ⬜ | P3 | life.js |
| VIS-011 | 键盘颜色 | 奶白/黑灰/樱粉/薄荷 | ⬜ | P2 | AppMenu |
| VIS-012 | 鼠标线 | 可开关 | ⬜ | P3 | AppMenu |
| VIS-013 | 桌面杯子 | 可开关，可被推下去 | ◐ | P2 | AppMenu |
| VIS-014 | 桌面主题 | 猫爪/草莓牛奶/海盐小鱼/抹茶团子 | ⬜ | P3 | 原 README |
| VIS-015 | 声音 | 呼噜、青轴/红轴/打字机、肉垫/泡泡/音乐盒 | ⬜ | P3 | sound.js |

---

## C. 输入与交互

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| IN-001 | 打字跟随 | 按键时对应键帽亮、爪子按下 | ✅ | P0 | behavior.js `key()` |
| IN-002 | 空格尾巴 | 空格由尾巴拍，连续空格尾巴悬停 | ✅ | P0 | `tailPat()` |
| IN-003 | 回车重敲 | Enter 有大力和 bang 特效 | ✅ | P1 | `shortcut()` |
| IN-004 | 退格冒汗 | 1.6 秒内 5 次退格冒汗 | ✅ | P1 | `shortcut()` |
| IN-005 | 保存点头 | Cmd/Ctrl+S 点头 + check | ✅ | P1 | `shortcut()` |
| IN-006 | 复制/粘贴 | Cmd/Ctrl+C 举卡片，V 放下 | ✅ | P1 | `shortcut()` |
| IN-007 | F 键标签 | F1–F12 显示 F 键而非数字 | ⬜ | P2 | keyboard.js |
| IN-008 | CapsLock 补偿 | 自动补 keyUp，避免卡住 | ⬜ | P2 | behavior.js |
| IN-009 | 鼠标跟随 | 眼睛/头跟随指针 | ✅ | P0 | `cursor()` |
| IN-010 | 快速移动好奇 | 瞳孔放大、追踪保持 | ✅ | P0 | `mouseSpeed` |
| IN-011 | 摸头 | 按住猫头，蹭、呼噜、踩奶 | ✅ | P0 | `pet()` |
| IN-012 | 慢眨眼 | 双击猫头，按概率回应 | ✅ | P1 | `blinkAskAt` |
| IN-013 | 拖猫身体 | 按住猫身拖动位置 | ⬜ | P0 | AppMenu / CatPanel |
| IN-014 | 右键猫打开菜单 | 右键浮层显示菜单 | ⬜ | P0 | AppMenu |
| IN-015 | 隐私模式 | 不显示键名 | ⬜ | P1 | AppMenu |

---

## D. 自主行为

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| BEH-001 | 空闲小动作 | tilt/ear/look/blink/tail/groom 定时触发 | ✅ | P1 | `S.act` |
| BEH-002 | 抽动/重心/梦想 | twitch/lean/dream 偶发 | ⬜ | P2 | `S.twitch` |
| BEH-003 | 哈欠 | 唤醒/深夜/闲置触发，嘴张开 | ✅ | P1 | `S.yawn` |
| BEH-004 | 伸懒腰 | 哈欠后若继续空闲，伸爪 | ✅ | P1 | `stretch` scene |
| BEH-005 | 睡觉 | 闲置后睡，loaf/curl/tuck 姿态 | ◐ | P0 | `sleepPose` |
| BEH-006 | 睡久趴键盘 | 睡 + sprawlAfter 后躺键盘 | ◐ | P1 | `board` |
| BEH-007 | 推杯子 | reach/hover/tap/check/shove/caught/watch | ◐ | P1 | `push` scene |
| BEH-008 | 找存在感 | 只用鼠标久了拍空格找你玩 | ✅ | P1 | `nudge` scene |
| BEH-009 | 烦躁 | 快打字/乱拍/久摸/被吵醒累积 annoy | ✅ | P0 | `poke()` |
| BEH-010 | 尾巴捶桌 | annoy 超阈值后 cross + thump | ✅ | P0 | `cross` |
| BEH-011 | 好奇 | mouseSpeed 超阈值后 curious | ✅ | P0 | `curiousUntil` |
| BEH-012 | 呼噜踩奶 | 摸够 purrAfter 后 purr、knead、heart | ✅ | P0 | `purr` |
| BEH-013 | 打招呼 | 久别回来 greeting + heart | ⬜ | P2 | `greetPending` |
| BEH-014 | 生闷气 | 几天不见 sulk，摸够才原谅 | ◐ | P2 | `sulkUntil` |
| BEH-015 | 深夜催睡 | 过 nightAt 提醒 | ⬜ | P2 | `night` |
| BEH-016 | 休息提醒 | 工作 breakAfter 后趴键盘不让打字 | ✅ | P0 | `nag` |
| BEH-017 | 番茄钟 | focus/break 循环 + 徽章 | ✅ | P1 | `pomo` |
| BEH-018 | 双猫互拍 | swat / blink 互动 | ⬜ | P3 | `swat` scene |
| BEH-019 | 特效 | anger/bang/dust/heart/sweat/card/check/marks | ◐ | P1 | core.js fxTexture |

---

## E. 记忆与隐私

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| MEM-001 | 每日计数 | keys/pets/petSec/napSec/pushes/breaks/focus/blinks | ✅ | P0 | life.js |
| MEM-002 | bond 等级 | 5 级关系名称与进度 | ◐ | P1 | LEVELS |
| MEM-003 | 35 天保留 | 只保留最近 35 天 | ⬜ | P2 | KEEP_DAYS |
| MEM-004 | 不记录内容 | 不存具体按键文本 | ✅ | P0 | README |
| MEM-005 | 今日小结卡片 | 显示统计、等级、可存图 | ⬜ | P2 | stats.html |
| MEM-006 | 节日计算 | xmas/halloween/cny/birthday/winter | ⬜ | P3 | life.js |

---

## F. 发布与页面

| ID | 原版行为 | 验收标准 | 状态 | 优先级 | 来源 |
|---|---|---|---|---|---|
| DIST-001 | macOS 构建 | 能构建通用二进制和 App | ⬜ | P1 | build.sh |
| DIST-002 | Release | tag 构建并发布安装包 | ⬜ | P2 | build.yml |
| DIST-003 | 下载页 | 按系统给链接、显示下载量、可逗猫 | ⬜ | P3 | site/index.html |
| DIST-004 | 无自动更新 | 本 fork 不联网不更新 | ✅ | P0 | 主动移除 |
| DIST-005 | CI | PR 自动构建验证 | ◐ | P1 | ci.yml |

---

## G. 本轮范围（Round 01）

只做 P0 中未完成的：

1. SHELL-003：菜单栏猫图标 + 菜单
2. SHELL-004 / 005：显示隐藏、退出（已有快捷键，需进菜单）
3. SHELL-006 / 007：拖拽与位置记忆、回到右下角
4. SHELL-013：全局鼠标事件尽量接上
5. IN-013 / 014：右键猫打开菜单

不做：多毛色、设置面板、GIF、声音、双猫。
