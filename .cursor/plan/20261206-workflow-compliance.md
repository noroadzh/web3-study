# 工作流合规核对（练习 8–9）

对照 `CLAUDE.md`：**Plan 模式 + superpowers + OpenSpec**。

## 总表

| 步骤 | 练习 8 `add-eth-send-tx` | 练习 9 `add-eth-payment-watch` | 本次补全 |
|------|--------------------------|--------------------------------|----------|
| 1a. superpowers brainstorming 设计文档 | 缺 `docs/superpowers/specs/…-eth-send-tx-design.md` | 有 `…-eth-payment-watch-design.md` | 已补练习 8 设计 |
| 1b. Cursor Plan（`.cursor/plan/`） | 缺 | 缺 | 已补两份实现计划 |
| 1c. OpenSpec propose（proposal/design/specs/tasks） | 有（已归档） | 有（已归档） | 无需补 |
| 2. OpenSpec apply + TDD 任务 | 有，tasks 全勾 | 有，tasks 全勾 | 无需补 |
| 3. verification-before-completion + openspec-verify | 口头核对，无成文报告 | 仅跑测试，无成文报告 | 已补两份核对报告 |
| 4. OpenSpec archive + 主规格 | `eth-send-tx` 已同步 | `eth-payment-watch` 已同步 | 无需补 |

## 结论

- **代码与 OpenSpec 主路径已完成**（提案 → 实现 → 归档 → 推送）。
- **缺口在「可追溯的 Plan / superpowers 设计 / 核对报告」**，本目录与 `docs/superpowers/specs/` 已补齐。
- 之后新练习须先写 `.cursor/plan/<主题>.md` 与 brainstorming 设计，再 openspec-propose，确认后 apply。

## 关联文件

- 计划：`20261206-eth-send-tx.md`、`20261206-eth-payment-watch.md`
- 核对：`20261206-verify-eth-send-tx.md`、`20261206-verify-eth-payment-watch.md`
- 设计：`docs/superpowers/specs/2026-12-06-eth-send-tx-design.md`、`…-eth-payment-watch-design.md`
