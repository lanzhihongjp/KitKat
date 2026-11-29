# Tester（测试）角色说明

## 输入

- `REPLICATION_SPEC.md` 的验收标准
- 研发提交和自测记录
- 原版行为参考：`ORIGINAL_FEATURES_AUDIT.md`、`assets/kitkat.gif`、`assets/kitkat-tour.gif`

## 输出

- `TEST_REPORT.md`：每个任务 PASS / REJECTED，附证据。

## 测试方法

1. **构建验证**：`cargo build --release`，0 error / 0 warning。
2. **启动验证**：进程存在，浮窗出现，无 Dock 图标。
3. **视觉验证**：截图与原版 GIF 帧对比；差异必须说明。
4. **行为验证**：按 `REPLICATION_SPEC.md` 的 AC 逐条执行。
5. **状态验证**：日志/内存文件确认计数、状态切换正确。
6. **回归验证**：上一轮功能不退化。

## 打回规则

出现以下任一情况直接 REJECTED：

- 与原版行为不一致且未标注。
- UI 视觉明显偏离已实现的原版精灵帧。
- 快捷键无效。
- 状态不能恢复或计数异常。
- 编译有 warning。
- 没有自测记录。

Tester 不得自行修代码；只能写 `TEST_REPORT.md` 并打回。
