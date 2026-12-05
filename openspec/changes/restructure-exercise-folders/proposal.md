# Proposal

## Why

用户要求每个练习单独一个文件夹存放、代码必须有注释。目前练习 1 分散在 `src/`、`examples/`、`docs/learn/` 三处，迷你链在 `src/main.rs`；注释稀少，类型、字段和测试几乎没有说明，不利于入门学习和后续练习的扩展。

## What Changes

- 项目改为 Cargo workspace：每个练习是 `exercises/NN-名称/` 下的独立 crate，包含代码、测试、演示和笔记（`README.md`）
  - `exercises/00-mini-chain/`：迷你 PoW 链（原 `src/main.rs`），新增简短笔记
  - `exercises/01-eth-address/`：私钥 → 地址（原 `src/eth/address.rs`、`examples/01_address.rs`、`docs/learn/01-address.md`）
- 删除根目录 `src/`、`examples/`、`docs/learn/`
- 两个练习按注释规范补全注释（文件头、全部类型/字段/函数的文档注释、关键步骤的"为什么"、测试的规则与数据来源）
- workspace 统一 lints：`missing_docs`、`clippy::missing_docs_in_private_items`，用 clippy 强制"每一项都有文档注释"
- `CLAUDE.md`、`openspec/config.yaml`、根 `README.md` 写入并反映新规范
- 功能、测试断言均不变；**BREAKING**（仅对使用者的命令）：运行方式变为 `cargo run -p <package>`，库路径由 `web3_learning::eth::address` 变为 `ex01_eth_address`

## Capabilities

### New Capabilities
（无）

### Modified Capabilities
（无）—— 纯结构调整与文档改进，不改变任何规格行为，`.openspec.yaml` 设置 `skip_specs: true`

## Impact

- 代码：全部 Rust 源文件移动位置；根 `Cargo.toml` 改为 workspace，新增两个练习的 `Cargo.toml`
- 文档：根 `README.md`、`CLAUDE.md`、`openspec/config.yaml`；`docs/learn/01-address.md` 移入练习文件夹
- 已归档的 OpenSpec 变更中的旧路径保持不变（历史记录）
- 前置设计：`docs/superpowers/specs/2026-12-06-exercise-folders-design.md`
