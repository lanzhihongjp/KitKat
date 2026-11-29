# 原版 KeyCat 功能审计

审计对象：当前仓库 `main` 分支保存的完整源码快照（macOS Swift 外壳 + Windows Tauri/Rust 外壳 + Web/three.js 场景）。

审计方法：按四层分别检查源码，不只看 README：

1. macOS 原生外壳：`mac/App.swift`、`AppMenu.swift`、`CatPanel.swift`、`Settings.swift`、`Stats.swift`、`WebCatView.swift`、`main.swift`
2. Web 场景与行为：`web/core.js`、`cat.js`、`behavior.js`、`fur.js`、`keyboard.js`、`life.js`、`sound.js`、`gif.js`、`tuning.js`
3. Windows 外壳：`win/src/main.rs`、`autostart.rs`、`hook.rs`、`keymap.rs`、`elevate.rs`、`store.rs`、`installer-hooks.nsh`
4. 文档/发布/工具：`README.md`、`site/index.html`、`.github/workflows/*`、`tools/*`

状态符号针对当前 `mac-rust-experiment` 纯 Rust/macOS 重写版：

- ✅ 已实现
- ◐ 部分实现
- ⬜ 未实现
- ➖ 不适用 / 本 fork 主动移除

---

## 0. 原版到底是什么

原版不是普通窗口程序，而是：

- 一个**透明、无边框、置顶的桌面宠物浮层**
- macOS 通过 `NSPanel` + `LSUIElement` 实现，不进 Dock
- Windows 通过 Tauri 透明置顶窗口 + 托盘实现
- 只在菜单栏/托盘有显式入口
- 猫的画面由 WebKit/WebView2 中的 three.js 场景绘制
- 原生外壳负责：全局键鼠钩子、窗口拖拽、菜单、设置、权限、文件保存、自启动、更新

当前 Rust 版已经把窗口改成同样的桌面浮层，但菜单栏、拖拽、设置等外壳功能仍未补齐。

---

## 1. 原生外壳层

### 1.1 macOS

| 功能 | 原版实现 | 状态 |
|---|---|---|
| 菜单栏状态项 | `NSStatusItem`，emoji 猫图标，点击/右键打开菜单 | ⬜ |
| 无 Dock 图标 | `LSUIElement = true` | ✅ 已用 `NSApplicationActivationPolicyAccessory` |
| 透明浮窗 | `NSPanel`，透明背景，无边框 | ✅ |
| 置顶 | 浮窗层级，随普通窗口上方显示 | ✅ |
| 多屏 | 按保存的坐标恢复，屏幕变更时校正 | ⬜ |
| 拖拽猫 | 按住身体拖动窗口，保存 `originX/originY` | ⬜ |
| 回到右下角 | 菜单项重置位置 | ⬜ |
| 显示/隐藏 | 菜单项切换浮窗可见性 | ✅ 已有 F9 / Cmd+H，菜单未做 |
| 鼠标穿透 | 菜单开关，点击落到下层窗口 | ⬜ |
| 输入监控权限 | 检测 `CGPreflightListenEventAccess`，提示跳转系统设置，授权后重启 | ⬜ |
| 全局键盘监听 | `CGEvent.tapCreate`，keyDown/keyUp/flagsChanged | ◐ 当前只能收到窗口聚焦时的按键 |
| 全局鼠标监听 | 全局/本地事件监听，移动/滚轮/按键 | ◐ 窗口内可用 |
| 丢失按键释放 | 定时清理卡住的 heldKeys | ⬜ |
| 状态诊断文件 | `~/Library/Application Support/KitKat/status.txt` 写权限、fps、按键数 | ⬜ |
| 日志文件 | `log.txt` 记录生命周期事件 | ⬜ |
| 图片保存 | GIF/PNG 保存到 `~/Pictures/KitKat` 并在 Finder 选中 | ⬜ 计数已有，文件未接 |
| 内存保存 | `memory` 存 UserDefaults，页面只收次数 | ✅ 改为本地 `memory.txt` |
| 设置窗口 | `WKWebView` 加载 `settings.html` | ⬜ |
| 今日小结窗口 | `WKWebView` 加载 `stats.html`，可保存图片 | ⬜ |
| 权限提示文案 | 「需要输入监控权限」弹窗 | ⬜ |
| 重启以授权 | `open` + shell 等待旧进程退出再启动 | ⬜ |
| 本地签名 | `sign.sh` 创建固定自签证书，保持授权身份 | ➖ 当前未做 App 打包 |

### 1.2 Windows

| 功能 | 原版实现 | 状态 |
|---|---|---|
| 托盘菜单 | Tauri TrayIcon，右键菜单 | ➖ 当前不做 Windows |
| 全局键盘钩子 | `win/src/hook.rs`，原始输入事件 | ➖ |
| 鼠标位置/移动 | 全局指针位置与移动量 | ➖ |
| 自启动 | 普通权限写 Run；管理员模式用计划任务 | ➖ |
| 管理员模式 | `ShellExecute runas`，提权后重启 | ➖ |
| 单实例 | tauri-plugin-single-instance | ➖ |
| 置顶保持 | 定时 `set_always_on_top` | ➖ |
| 鼠标穿透 | `set_ignore_cursor_events` | ➖ |
| 设置/小结窗口 | Tauri WebviewWindow | ➖ |
| 保存图片 | `Pictures\KitKat`，资源管理器选中 | ➖ |
| 安装目录迁移 | NSIS hook 迁移旧 Electron/Tauri 版本 | ➖ |
| 卸载/注册表清理 | NSIS installer hooks | ➖ |

---

## 2. 菜单栏逐项

来源：`mac/AppMenu.swift`。

### 2.1 顶部常用

- 开始 / 结束番茄钟
- 今日小结…
- 拍一张动图（3 秒）

### 2.2 外观

- 毛色：黑猫、奶牛猫、橘猫、蓝灰猫、白猫、三花猫、暹罗猫、布偶猫、德文卷毛猫、美短银虎斑、狸花猫
- 花纹：纯色 / 虎斑条纹
- 重点色柔和渐变（暹罗、布偶）
- 大小：特小 / 小 / 中 / 大 / 特大
- 立体效果（3D / 2D）
- 眼睛颜色：跟随毛色、金色、绿色、蓝色、琥珀色、鸳鸯眼（一蓝一金）
- 眼睛高光：无 / 经典 / 闪亮
- 手套颜色：跟随毛色、白色、黑色、粉色
- 项圈：无、红色铃铛、蓝色铃铛、粉色铃铛、绿色铃铛
- 腮红
- 胡须
- 节日装扮

### 2.3 桌面

- 键盘颜色：奶白 / 黑灰 / 樱粉 / 薄荷
- 鼠标线开关
- 桌上的杯子（它会推下去）
- 透明度：不透明 / 85% / 70% / 55%

### 2.4 习性

- 多久睡着：30 秒 / 1 分钟 / 3 分钟 / 10 分钟 / 不睡
- 声音（摸它时呼噜）
- 调节反应…

### 2.5 系统

- 隐私模式（不显示键名）
- 鼠标穿透（点击直接落到下层窗口）
- 回到右下角
- 显示 / 隐藏
- 开启「输入监控」权限…
- 授权后重新启动
- 退出 KitKat

### 2.6 第二只猫

- 陪着它
- 它的毛色
- 怎么相处：一起玩 / 分工（一只打字，一只管鼠标）

---

## 3. 设置窗口「调节反应」逐项

来源：`web/tuning.js`、`web/settings.html`。

### 3.1 性格预设

- 默认
- 高冷
- 粘人
- 暴躁
- 胆小
- 全部恢复默认
- 试试看：生气 / 好奇 / 推杯子 / 霸占键盘 / 打哈欠 / 呼噜踩奶 / 提醒休息

### 3.2 不耐烦（尾巴捶桌）

- 会不耐烦
- 打字多快会烦
- 几个键一起按算乱拍
- 摸头多久会烦
- 被吵醒有多烦
- 烦到多少开始捶桌
- 消气速度
- 捶桌节奏

### 3.3 好奇

- 会好奇
- 鼠标多快会好奇
- 好奇时瞳孔多大
- 好奇持续多久

### 3.4 亲近

- 摸头多久开始呼噜
- 回应慢眨眼的概率
- 只用鼠标多久来找存在感

### 3.5 睡觉

- 睡多久后霸占键盘

### 3.6 照顾你

- 连续工作多久提醒休息
- 深夜催睡
- 几点算深夜

### 3.7 番茄钟

- 专注多久
- 休息多久

---

## 4. Web 场景与视觉系统

| 模块 | 原版能力 | 状态 |
|---|---|---|
| 场景 | three.js，539×458 参考画幅，透视相机，窗口裁剪 | ◐ 当前用原版精灵帧，不再实时三维 |
| 猫身体 | 样条旋转体 + 弹簧脊柱，坐/躺/趴形态切换 | ◐ 精灵帧覆盖主要姿态 |
| 毛色 shader | 统一 uniform，head/body/ear/tail/arm 分区花纹 | ⬜ 当前只有黑猫 |
| 贴纸描边 | 奶油色外轮廓，深度偏移让内部接缝消失 | ✅ 精灵帧原样保留 |
| 爪子 | 可变锥形管、圆端、肉垫、脚趾线 | ✅ 精灵帧 |
| 尾巴 | 可变半径管，摆动、拍键、捶桌 | ✅ 精灵帧 |
| 键盘 | 完整键帽布局、平台键名、F 键、按下高亮 | ◐ 精灵帧含键盘，动态键名未完整 |
| 杯子 | 可推倒、透明、跟随桌面主题 | ◐ 简笔杯子 |
| 鼠标道具 | 跟随指针，按下/滚轮反馈 | ◐ 简笔鼠标 |
| 特效纹理 | anger / bang / dust / heart / sweat / card / check / marks | ◐ 当前有 heart/sweat/check/card/bang |
| 气泡 | 文字气泡、番茄钟徽章 | ◐ 有文字气泡和 FOCUS/BREAK |
| 声音 | 呼噜、键盘音效（青轴/红轴/打字机）、肉垫/泡泡/音乐盒 | ⬜ |

---

## 5. 输入与直接交互

| 交互 | 原版行为 | 状态 |
|---|---|---|
| 普通按键 | 对应爪子按下，键帽亮，身体轻微抖动 | ✅ |
| 空格 | 尾巴拍空格，连续空格尾巴悬停 | ✅ 精灵帧 + 状态 |
| 回车 | 大力重敲，bang 星芒 | ✅ |
| 连按退格 | 5 次内冒汗，oops 动作 | ✅ |
| Cmd/Ctrl+S | 点头 + check | ✅ |
| Cmd/Ctrl+C | 举起 card，直到粘贴 | ✅ |
| Cmd/Ctrl+V | 放下 card | ✅ |
| F 键 | F1–F12 映射到数字行，标签显示 F 键 | ⬜ |
| CapsLock | 自动补 keyUp，避免卡住 | ⬜ |
| 鼠标移动 | 眼睛/头/身体跟随，速度触发好奇 | ✅ |
| 鼠标按键 | 道具鼠标点击反馈 | ◐ |
| 摸头 | 按住猫头，蹭、呼噜、踩奶、bond 累积 | ✅ |
| 双击猫头 | 慢眨眼，猫按概率回应 | ✅ |
| 拖猫 | 按住身体拖窗口 | ⬜ |
| 右键猫 | 打开菜单 | ⬜ |
| 隐私模式 | 不显示键名 | ⬜ |
| 鼠标穿透 | 点击穿透到下层窗口 | ⬜ |

---

## 6. 自主行为状态机

来源：`web/behavior.js`。

### 6.1 状态字段

原版 `S` 包含：

- 输入：`lastInput`、`lastUserKey`、`lastMouse`、`mouseDown`、`cursor`、`cursorSeen`
- 触摸：`petting`、`petStart`、`petUntil`、`petX`、`lastPetDown`、`blinkAskAt`
- 睡眠：`asleep`、`sleep`、`wakeAt`、`sleepPose`、`lieAt`、`lying`
- 情绪：`annoy`、`cross`、`lastPoke`、`curiousUntil`、`mouseSpeed`、`excite`
- 动作：`act`、`nextAct`、`scene`、`yawn`、`stretchUntil`
- 提醒：`nag`、`workStart`、`lastInputWall`、`pomo`
- 社交：`friend`、`friendEvent`、`greetPending`、`sulkUntil`、`sulkPet`
- 快捷键：`mods`、`backs`、`clip`
- 自动玩键盘：`stop`、`play`、`nextPlay`
- 其他：`twitch`、`lean`、`dream`、`rec`

### 6.2 场景

- `push`：推杯子，含 reach / hover / tap / check / shove / caught / retreat / watch
- `nudge`：只用鼠标太久，拍空格找你玩
- `stretch`：哈欠后伸懒腰
- `swat`：双猫互拍

当前 Rust 版：push/nudge/stretch 已有状态机，swat 未做。

### 6.3 小动作

- tilt 歪头
- ear 抖耳朵
- slowBlink 慢眨眼
- look 看来看去
- tail 甩尾
- groom 舔毛
- twitch 局部抽动
- lean 重心左右换
- dream 睡梦抽动

当前 Rust 版：前六种有定时器，twitch/lean/dream 未做。

### 6.4 情绪与照顾

- 快速打字、乱拍、久摸不呼噜、被吵醒 → 烦躁累积
- 烦躁超过阈值 → cross，尾巴捶桌、愤怒符号
- 鼠标快速移动 → curious，瞳孔放大、耳朵竖起
- 摸够久 → purr，踩奶、爱心、呼噜声
- 久别回来 → greeting / heart
- 几天不见 → sulk，摸一会儿才原谅
- 深夜 → 打哈欠、催睡
- 工作 50 分钟 → nag，趴键盘不让打字
- 番茄钟 → focus/break 循环，徽章显示分钟

当前 Rust 版：大部分已有状态机；节日装扮、深夜提醒、greeting 文案未做。

---

## 7. 记忆、统计与隐私

来源：`web/life.js`、`mac/App.swift`、`Stats.swift`。

| 功能 | 原版 | 状态 |
|---|---|---|
| 每日字段 | keys / pets / petSec / napSec / pushes / breaks / focus / blinks | ✅ 全部记录 |
| 关系等级 | 刚认识 / 混熟了 / 亲近 / 黏你 / 家人 | ◐ 只有 bond 数值 |
| 保留天数 | 35 天 | ⬜ 当前只存一个文件 |
| 节日 | 圣诞、万圣、春节、纪念日生日 | ⬜ |
| 冬天 | 12/1/2 月缩成一团 | ⬜ |
| 不记录内容 | 只记次数和时长 | ✅ |
| 图片保存 | GIF/PNG 到图片目录 | ⬜ |
| 今日小结卡片 | 展示统计与关系等级，可存图 | ⬜ |

---

## 8. 分发与下载页

| 功能 | 原版 | 状态 |
|---|---|---|
| macOS 通用二进制 | arm64 + x86_64 | ➖ 当前 Rust 版仅本地构建 |
| Windows NSIS 安装包 | per-machine 安装，管理员模式 | ➖ |
| GitHub Actions | tag 构建双端并发布 Release | ⬜ 当前 CI 只构建 Rust |
| Pages 下载页 | 按系统给安装包，显示下载量，页面内可逗猫 | ⬜ 当前无 Pages |
| 统计 | 统计所有 Release 下载量，`stats.json` | ⬜ |
| 自动更新 | 原版有；本 fork 主动移除 | ➖ |
| 隐私声明 | 不联网、不记录输入内容 | ✅ |

---

## 9. 当前 Rust 版的功能缺口（按优先级）

1. **菜单栏 / 托盘入口**：原版所有设置和退出都从这里进；当前只有 HUD 快捷键。
2. **拖拽与位置记忆**：原版猫能放在桌面任意位置；当前窗口固定。
3. **鼠标穿透**：直播/录屏关键功能。
4. **多毛色精灵表**：当前只有黑猫。
5. **设置面板**：外观、桌面、习性、系统。
6. **今日小结卡片 + GIF 录制**。
7. **声音**：呼噜、键盘音效。
8. **双猫、互拍、分工**。
9. **节日装扮、打招呼文案、生闷气**。
10. **输入监控权限引导与状态诊断**。

---

## 10. 结论

原版可以拆成四个独立系统：

1. **外壳系统**：菜单、浮窗、拖拽、权限、设置、系统整合。
2. **渲染系统**：three.js 场景、毛色 shader、动作姿态、特效。
3. **行为系统**：输入事件 → 状态机 → 动作/场景/情绪。
4. **记忆系统**：只存次数和时长，跨天保留，驱动关系和今日小结。

当前 Rust 重写版已经完成：

- 桌面浮层化
- 原版精灵帧视觉
- 行为状态机主干
- 本地计数与记忆
- 退出 / 显示隐藏快捷键

下一步不应该再凭感觉加东西，而是按这份清单逐项对齐：先补**菜单栏和拖拽**，再补**多毛色与设置面板**。
