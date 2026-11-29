# KitKat

一只住在 macOS 桌面上的小猫。你打字它伸爪按键，你晃鼠标它跟着看；摸摸头会眯眼。

这是 **macOS only、纯 Rust** 的重写版本。

![KitKat](assets/kitkat-tour.gif)

## 运行

需要 macOS 和 Rust 工具链：

```sh
cargo run --release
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
- 平时会眨眼、轻轻呼吸、尾巴摆动。

## 说明

这个版本不再包含 `web/` 前端、Windows 外壳或 Swift 代码。渲染用 Rust 的 `macroquad`，场景和交互都在 `src/main.rs`。

原始项目来源和许可声明见 [NOTICE.md](NOTICE.md)。本项目继续按 [GPL-3.0](LICENSE) 开源。

“KitKat” 与官方 KeyCat 无关，也与任何食品品牌无关。
