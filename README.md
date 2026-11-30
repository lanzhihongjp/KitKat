# KitKat

一只住在 macOS 桌面上的小猫。你打字它伸爪按键，你晃鼠标它跟着看；摸摸头会眯眼。

这是 **macOS only、纯 Rust** 的重写版本。

![KitKat](assets/kitkat-tour.gif)

## 运行 / 构建

需要 macOS 和 Rust 工具链：

```sh
cargo run --release
```

构建原生 App：

```sh
sh mac/build.sh
# → build/KitKat.app
```

也可以直接构建：

```sh
cargo build --release
./target/release/kitkat
```

## 操作

- 敲键盘：对应的键会亮，爪子会弹下去。
- 移动鼠标：眼睛和头会跟着看，快速晃动会进入好奇状态。
- 按住猫头：眯眼、脸红，进入呼噜状态。
- 平时会眨眼、轻轻呼吸、尾巴摆动，也会歪头、抖耳朵、舔毛、打哈欠和伸懒腰。
- 久了会睡着，睡久了趴到键盘上；连续工作太久会趴上键盘不让你打字。
- 快速打字或长时间摸头会烦，烦到一定程度会捶桌；快速晃鼠标会进入好奇状态。
- 认得快捷键：退格冒汗、保存点头、复制举卡片、粘贴放下、回车重敲。
- 闲着会试着推杯子，被你撞见就僵住；只用鼠标太久会来找你玩。
- 番茄钟、今日计数、关系等级和休眠记忆都在本地保存。

演示键：`F1` 生气、`F2` 睡趴键盘、`F3` 推杯子、`F4` 休息提醒、`F5` 哈欠、`F6` 找玩、`F7` 呼噜、`F8` 番茄钟、`F9` 显示/隐藏。

退出：`Cmd+Q` 或 `Esc`；隐藏：`Cmd+H` / `Cmd+W`；小结：`Cmd+I`；录 GIF：`Cmd+G`；声音：`Cmd+B`。

设置保存在 `~/Library/Application Support/KitKat/settings.txt`，图片保存在 `~/Pictures/KitKat`。

原版功能逐项梳理和当前状态见 [FEATURES.md](FEATURES.md)；更详细的源码审计见 [ORIGINAL_FEATURES_AUDIT.md](ORIGINAL_FEATURES_AUDIT.md)。复刻需求、架构和 agent team 工作流在 [docs/agent-team](docs/agent-team) 与 [REPLICATION_SPEC.md](REPLICATION_SPEC.md)。

## 说明

这个版本不再包含 `web/` 前端、Windows 外壳或 Swift 代码。运行时是纯 Rust（macroquad），画面使用从原版演示提取并抠掉背景的 182 帧精灵表 `assets/cat-sprites.png`；状态机在 `src/main.rs`，根据打字、鼠标、睡眠、呼噜、生气等状态选帧。

原始项目来源和许可声明见 [NOTICE.md](NOTICE.md)。本项目继续按 [GPL-3.0](LICENSE) 开源。

“KitKat” 与官方 KeyCat 无关，也与任何食品品牌无关。
