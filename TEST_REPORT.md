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
