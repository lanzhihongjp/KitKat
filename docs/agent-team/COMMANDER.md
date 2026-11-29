# 总指挥规则（Commander）

本项目没有真实的多进程 sub-agent 工具，因此采用**角色文档 + 状态机 + 可审计交付物**来模拟 agent team。所有角色由同一执行器按阶段切换，但每个阶段必须产出独立文档，不允许跳过。

## 角色

- **Architect**：设计架构、拆解需求、定义验收口径。
- **Developer**：按任务实现，必须自测并附自测结果。
- **Tester**：按验收标准验证；不一致必须打回，不允许“差不多”。
- **Reviewer**：review 架构文档和研发提交；关注边界、风险、可维护性。

## 工作流状态

```text
SPEC -> ARCHITECTED -> TODO -> DEV -> SELF_TESTED -> TEST -> REJECTED | PASSED -> REVIEW -> MERGED
```

规则：

1. `TEST` 阶段发现任何与原版不一致，状态回 `TODO`，并写清差异和证据。
2. `REVIEW` 发现架构偏离或未写测试，状态回 `DEV`。
3. 没写 `SELF_TESTED` 的任务不能进入 `TEST`。
4. `PASSED` 不等于 `MERGED`，必须经过 `REVIEW`。
5. 每轮只允许 1 个小批次进入 DEV，避免失控。

## 每轮交付物

- `ROUND-XX.md`：本轮任务、验收标准、测试计划。
- 架构变更写入 `ARCHITECTURE.md`。
- 任务状态写入 `BACKLOG.md`。
- 测试结论写入 `TEST_REPORT.md`。
- Review 结论写入 `REVIEW_REPORT.md`。

## 当前阶段

Round 01：菜单栏 + 退出/显示隐藏 + 拖拽位置记忆。
