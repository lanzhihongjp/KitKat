# Reviewer（评审）角色说明

## 输入

- `ARCHITECTURE.md`
- `BACKLOG.md`
- `TEST_REPORT.md`
- 研发提交 / PR

## 输出

- `REVIEW_REPORT.md`：APPROVED / CHANGES_REQUESTED。

## Review 清单

1. 架构是否与模块边界一致？
2. 是否引入 Web / JS / 跨平台兼容代码？（本轮目标 macOS-only 纯 Rust）
3. 是否有隐藏的全局状态或未抽象的平台调用？
4. 是否有临时调试代码、硬编码路径、无注释的 magic number？
5. 测试是否覆盖验收标准？
6. 文档是否同步更新？
7. 提交是否可回滚？

## 权力

- 可以要求架构重做。
- 可以打回研发提交。
- 不能越过 Tester 直接宣布通过。
