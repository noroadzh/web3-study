# 项目约定

## 工作流程：Plan 模式 + superpowers + OpenSpec

所有功能开发和非琐碎修改都按以下顺序进行：

1. **规划（Plan 模式）**：先用 `superpowers:brainstorming` 澄清需求，再用 `/openspec-propose` 生成变更提案（`openspec/changes/<name>/` 下的 proposal、design、tasks、specs），用户确认后才开始写代码。
2. **实现**：`/openspec-apply-change` 按 tasks.md 逐项实现，配合 `superpowers:test-driven-development`（先写测试）。
3. **验证**：`superpowers:verification-before-completion` + `/openspec-verify-change`，`cargo test` 必须通过。
4. **归档**：`/openspec-archive-change`，把变更合入 `openspec/specs/`。

不清楚现状时先用 `/openspec-explore` 探索。OpenSpec 文档统一使用中文（见 `openspec/config.yaml`）。

## 环境

- Ubuntu 26.04.1 虚拟机，Rust stable（`~/.cargo/env`），Node/OpenSpec 由 mise 管理
- 非交互 shell 中先执行：`source ~/.cargo/env; eval "$(~/.local/bin/mise env -s bash)"`
- 环境搭建见 `docs/ubuntu-26.04-rust-setup.md`
