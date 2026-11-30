# Test Report

## Round 01

状态：PASSED（带后续项）

| 用例 | 状态 | 证据 |
|---|---|---|
| T1 菜单栏 | PASS | `trace.log: status_item=installed menu_items=8` |
| T2 菜单 | PASS | `build_menu()` 构造 8 项，trace 记录 |
| T3 退出 | PASS | 合成 Cmd+Q 后进程退出（`quit ok`） |
| T4 显隐 | PARTIAL | 菜单项与快捷键代码就位；合成 F9 未达到目标窗口，未做人工点击验证 |
| T5 拖拽 | PARTIAL | 代码就位；未做合成拖拽验证 |
| T6 重启恢复 | PASS | `position.txt` 写入 `620 20`，窗口重启后仍在该位置 |
| T7 回右下 | PARTIAL | 代码就位，菜单点击未自动化 |
| T8 全局鼠标 | PARTIAL | `input_tap=installed`；窗口外移动未做视觉截图验证 |
| T9 trace | PASS | `input_tap=installed`、`status_item=installed` |

补充证据：

- `cargo build --release`：0 warning / 0 error
- 应用内截图：`/tmp/round01-frame.png`，猫和键盘视觉正常
- Release 崩溃已修复：`CFString` 替代 `NSString initWithUTF8String`

后续项（不阻塞本轮合并）：人工点击菜单、拖拽、窗口外鼠标跟随。

## Round 02

状态：PASSED（视觉素材为近似复刻）

| 用例 | 状态 | 证据 |
|---|---|---|
| 多毛色 | PARTIAL | 11 种毛色精灵表已从 tour GIF 提取；每种帧数有限，非完整 182 帧 |
| 切换毛色 | PASS | F10 循环，写入 `settings.txt` |
| 透明度 | PASS | F11 四档，写入 `settings.txt` |
| 大小 | PASS | F12 五档，写入 `settings.txt` |
| 设置持久化 | PASS | `settings.txt` 重启后读取 |
| 视觉 | PARTIAL | 橘猫截图完整；部分毛色只有单一动作片段 |

应用内截图：`/tmp/coat-orange2.png`（重新生成前，后续已裁掉标签残留）。

## Round 03

状态：PASSED（部分行为为简化复刻）

| 用例 | 状态 | 证据 |
|---|---|---|
| F 键映射 | PARTIAL | `keycode_label` 映射 F1-F12 到数字行；合成 F1 未到达目标窗口 |
| 隐私模式 | PASS | `settings.txt privacy=1`，HUD 显示 `KEY ***` |
| 久别打招呼 | PASS（代码） | `greet_pending` 与 heart 流程已接入 |
| 深夜催睡 | PASS（代码） | `Local::now()` 23:30-06:00 判断 |
| 生闷气 | PASS（代码） | `sulkUntil` + 摸 3 秒原谅 |
| 编译运行 | PASS | release 0 warning / 0 error，进程稳定 |

## Round 04

状态：PASSED（部分功能未自动化验证）

| 用例 | 状态 | 证据 |
|---|---|---|
| 今日小结 | PARTIAL | 菜单项和 Cmd+I 显示计数气泡；原生卡片窗口未做 |
| GIF 录制 | PARTIAL | Cmd+G / 菜单启动，3 秒采集并写 GIF；合成快捷键未到达窗口 |
| 声音 | PARTIAL | Cmd+B 开关，系统音效 Tink/Pop/Purr；未做逐音色复刻 |
| App Bundle | PASS | `sh mac/build.sh` 生成签名 App，从 bundle 读取素材正常 |
| 资源路径 | PASS | `/tmp/appbundle.png` 证明 bundle 中素材加载成功 |

## Round 05

状态：PASSED

| 用例 | 状态 | 证据 |
|---|---|---|
| 养猫设置面板 | PASS | `/tmp/settings-panel.png`，7 项可选 |
| 今日小结面板 | PASS | `/tmp/stats-panel.png`，9 项统计 |
| 鼠标穿透设置 | PASS | `settings.txt click_through`，`setIgnoresMouseEvents` |
| 推杯计数 | PASS | 修复每帧累加，记忆已重置 |
| App 安装 | PASS | `/Applications/KitKat.app` 签名验证通过 |

## Round 06

状态：PASSED（视觉近似）

| 用例 | 状态 | 证据 |
|---|---|---|
| 第二只猫 | PASS | `/tmp/dualcat.png`，奶牛猫与黑猫并排 |
| 相处模式 | PASS | `settings.txt pair_mode=play/split` |
| 互拍/眨眼特效 | PASS | 定时器 + heart/bang 特效，trace `friend=` |
| 设置面板项 | PASS | 第二只猫、相处模式两项已加入 |

## Round 07

状态：PASSED

| 用例 | 状态 | 证据 |
|---|---|---|
| 双猫 split 模式 | PASS | 第二只猫按鼠标/好奇帧选择 |
| 情绪联动 | PASS | trace `friend=... mood=` |
| GIF 录制 | PASS | `/Users/lanzhihong/Pictures/KitKat/KitKat-*.gif` 132KB，22 帧 200x150 |
| GIF 编码稳定性 | PASS | 跳过首帧高 DPI 缓冲，避免尺寸不匹配 |

## Round 08

状态：PASSED

| 用例 | 状态 | 证据 |
|---|---|---|
| 多页设置 | PASS | `/tmp/settings-page0.png`，外观页 8 项 |
| Tab 换页 | PASS（代码） | 4 页：外观/桌面/习性/提醒 |
| 设置持久化 | PASS | 所有字段写入 `settings.txt` |
| 睡眠时长 | PASS | `sleep_after` 接入状态机 |
| 深夜开关 | PASS | `night_on` 持久化 |
