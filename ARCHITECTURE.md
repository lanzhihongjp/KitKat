# 架构设计（macOS-only 纯 Rust 复刻）

## 1. 架构目标

- 运行时 100% Rust，不含 JS / WebView / three.js。
- 视觉使用预渲染精灵帧，保证与原版画面一致。
- 原生外壳使用 AppKit（通过 `objc` 调用），不使用跨端兼容层。
- 行为状态机可测试、可回放，不依赖渲染帧率。
- 所有持久化文件都在 `~/Library/Application Support/KitKat`。

## 2. 分层

```text
src/
├── main.rs                 # 启动、主循环、组装各层
├── platform/
│   └── macos.rs            # AppKit 封装：浮窗、菜单栏、拖拽、权限、事件钩子
├── shell/
│   ├── menu.rs             # 菜单模型与动作分发
│   ├── settings.rs         # 设置窗口与配置持久化
│   └── stats.rs            # 今日小结窗口
├── input/
│   ├── keyboard.rs         # CGEventTap 键盘事件 -> KeyEvent
│   └── mouse.rs            # 全局鼠标事件 -> MouseEvent
├── cat/
│   ├── state.rs            # Cat 状态机（从 main.rs 拆出）
│   ├── behavior.rs         # act / scene / 情绪 / 提醒
│   ├── sprites.rs          # 帧选择、精灵表坐标
│   └── assets.rs           # 毛色 -> 精灵表映射
├── render/
│   ├── scene.rs            # macroquad 绘制猫、杯子、特效
│   └── hud.rs              # 调试 HUD / 气泡 / 番茄钟角标
└── memory.rs               # 计数、bond、文件保存
```

当前代码仍在 `src/main.rs` 单文件里。Round 01 开始按上述边界逐步拆分，但不允许一次大重构导致功能回退。

## 3. 数据流

```text
CGEventTap / NSEvent
        ↓
InputEvent（Key / Mouse / Pet / Drag）
        ↓
Cat::on_input()  →  CatState
        ↓
Behavior::update()  →  act / scene / mood / timer
        ↓
Sprites::frame_for(state)  →  精灵表帧号
        ↓
Render::draw()
```

菜单流：

```text
NSStatusItem menu click
        ↓
ShellAction（Quit / ShowHide / ResetPosition / ClickThrough / Settings / ...）
        ↓
platform::macos 或 Config / CatState
```

## 4. 关键模块职责

### 4.1 `platform/macos.rs`

负责所有 AppKit 调用：

- `configure_panel()`：accessory、borderless、transparent、floating。
- `install_status_item()`：创建菜单栏猫图标和菜单。
- `set_panel_hidden(bool)`：显示/隐藏。
- `reset_panel_position()`：回到右下角。
- `start_global_key_tap()`：CGEventTap。
- `start_global_mouse_monitor()`：NSEvent global/local monitor。
- `open_privacy_settings()`、relaunch。
- `set_click_through(bool)`：窗口忽略鼠标事件。
- 保存/读取窗口位置。

不允许在其它模块出现 `msg_send!`。

### 4.2 `shell/menu.rs`

定义菜单树和动作：

```rust
enum ShellAction {
    TogglePomodoro,
    ShowStats,
    RecordGif,
    OpenSettings,
    ToggleClickThrough,
    ToggleVisible,
    ResetPosition,
    OpenPrivacy,
    Relaunch,
    Quit,
}
```

菜单栏必须有：

```text
开始/结束番茄钟
今日小结…
拍一张动图（3 秒）
────────
外观 ▸
桌面 ▸
习性 ▸
────────
隐私模式
鼠标穿透
回到右下角
显示/隐藏
────────
开启输入监控权限…
授权后重新启动
退出 KitKat
```

Round 01 只实现系统段和常用段；外观/桌面/习性先禁用或灰显，不能伪造。

### 4.3 `cat/state.rs`

把当前 `Cat` 结构拆出，保持字段语义与原版 `S` 对齐：

- 输入时间：`last_input`、`last_user_key`、`last_mouse`
- 情绪：`annoy`、`cross`、`curious`、`purr`
- 睡眠：`asleep`、`sleep`、`sleep_pose`、`lie`
- 场景：`act`、`scene`、`yawn`、`nag`、`pomodoro`
- 记忆：`Memory`

所有时间统一用 `get_time()` 秒，不用墙上时钟做动画。墙上时钟只用于「今日」「久别」「深夜」判断。

### 4.4 `cat/sprites.rs`

当前精灵帧范围：

```text
0..11     空闲
12..41    打字
42..89    看鼠标 / 伸爪
90..113   呼噜 / 眯眼
114..119  过渡
120..161  生气 / 尾巴捶桌
162..181  平静
```

后续新增毛色时，改成：

```rust
struct SpriteSheet {
    coat: Coat,
    ranges: FrameRanges,
    texture: Texture2D,
}
```

`frame_for(state)` 不允许散落在渲染代码里。

### 4.5 `memory.rs`

当前格式：

```text
keys pets petSec napSec pushes breaks focus blinks bond last_seen
```

后续演进为 JSON 或 TOML，但必须向后兼容当前文本格式。

原版字段对齐：

```text
DAY_FIELDS = keys, pets, petSec, napSec, pushes, breaks, focus, blinks
LEVELS = 刚认识 / 混熟了 / 亲近 / 黏你 / 家人
KEEP_DAYS = 35
```

### 4.6 `render/hud.rs`

调试 HUD 不属于原版视觉，必须可关闭。正式版只保留：

- 原版气泡
- 番茄钟徽章
- 特效帧

F1–F8 演示键保留为 dev 功能，发布时可隐藏。

## 5. 配置持久化

文件：

```text
~/Library/Application Support/KitKat/settings.txt
~/Library/Application Support/KitKat/memory.txt
~/Library/Application Support/KitKat/position.txt
```

`settings.txt` 键值示例：

```text
scale=0.9
opacity=1.0
click_through=false
sound=false
privacy=false
sleep_after=180
coat=black
```

读写必须由 `shell/settings.rs` 统一处理；其它模块只访问 `Config` 结构。

## 6. _TEST 钩子_

Tester 必须能验证状态，不靠肉眼猜：

- `KITKAT_DEBUG=1` 时写 `~/Library/Application Support/KitKat/trace.log`。
- 每条输入和状态迁移写一行：`t event=key:A annoy=0.12 act=oops frame=...`
- F10 打印当前状态到 trace.log。
- 截图测试使用固定时间冻结：`KITKAT_FREEZE=秒数`。

## 7. 明确不做

- 不做 Web / JS / WebView。
- 不做 Windows / Linux 兼容代码。
- 不做自动更新。
- 不在核心逻辑里混用平台 API。
- 不用“看起来差不多”作为验收标准。
