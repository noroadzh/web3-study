# 项目约定

## 工作流程：Plan 模式 + superpowers + OpenSpec

所有功能开发和非琐碎修改都按以下顺序进行：

1. **规划（Plan 模式）**：先用 `superpowers:brainstorming` 澄清需求，再用 `/openspec-propose` 生成变更提案（`openspec/changes/<name>/` 下的 proposal、design、tasks、specs），用户确认后才开始写代码。
2. **实现**：`/openspec-apply-change` 按 tasks.md 逐项实现，配合 `superpowers:test-driven-development`（先写测试）。
3. **验证**：`superpowers:verification-before-completion` + `/openspec-verify-change`，`cargo test` 必须通过。
4. **归档**：`/openspec-archive-change`，把变更合入 `openspec/specs/`。

不清楚现状时先用 `/openspec-explore` 探索。OpenSpec 文档统一使用中文（见 `openspec/config.yaml`）。

## 练习组织

- **每个练习一个文件夹**：`exercises/NN-kebab-名称/`，是 Cargo workspace 中的独立 crate，package 名为 `exNN-kebab-名称`
- 文件夹内包含该练习的全部内容：`Cargo.toml`、`src/`（代码与测试）、`examples/demo.rs`（演示，可选）、`README.md`（学习笔记）
- 新练习放进 `exercises/` 即自动成为 workspace 成员；`Cargo.toml` 必须写 `[lints] workspace = true`
- 复用前面的练习用 path 依赖，如 `ex01-eth-address = { path = "../01-eth-address" }`
- 运行：`cargo test`（全部）、`cargo test -p <package>`、`cargo run -p <package> [--example demo]`

## 注释规范

1. 每个文件开头（`//!`）：说明本练习学什么、怎么运行
2. 每个类型、字段、函数都有文档注释（`///`），写清输入、输出和出错情况
3. 关键步骤加行内注释，重点写"为什么"
4. 每个测试写明验证的是哪条规则、测试数据来自哪里

`cargo clippy --all-targets -- -D warnings` 会强制检查第 2 条（workspace lints：`missing_docs`、`clippy::missing_docs_in_private_items`）；第 1、3、4 条和测试代码（lint 不检查 `#[cfg(test)]`）需人工检查。

## 环境

- Ubuntu 26.04.1 虚拟机，Rust stable（`~/.cargo/env`），Node/OpenSpec 由 mise 管理
- 非交互 shell 中先执行：`source ~/.cargo/env; eval "$(~/.local/bin/mise env -s bash)"`
- 环境搭建见 `docs/ubuntu-26.04-rust-setup.md`
