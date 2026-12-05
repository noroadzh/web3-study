# Tasks

## 1. 改为 workspace 并移动文件

- [x] 1.1 根 `Cargo.toml` 改为虚拟清单（`members = ["exercises/*"]` + `[workspace.lints]` 暂不启用）；`git mv` 迷你链到 `exercises/00-mini-chain/src/main.rs` 并新建其 `Cargo.toml`（依赖 `sha2`、`hex`）；验证：`cargo test -p ex00-mini-chain` 通过 1 个测试
- [x] 1.2 `git mv` 练习 1：`src/eth/address.rs` → `exercises/01-eth-address/src/lib.rs`、`examples/01_address.rs` → `exercises/01-eth-address/examples/demo.rs`、`docs/learn/01-address.md` → `exercises/01-eth-address/README.md`；新建其 `Cargo.toml`（依赖 `k256`、`sha3`、`hex`），演示改用 `ex01_eth_address::*`；删除 `src/lib.rs`、`src/eth/mod.rs`；验证：`cargo test -p ex01-eth-address` 通过 10 个测试，`cargo run -p ex01-eth-address --example demo` 输出地址 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`，根目录不再有 `src/`、`examples/`、`docs/learn/`

## 2. 启用注释检查并补全注释

- [x] 2.1 启用 `[workspace.lints]`（`missing_docs`、`clippy::missing_docs_in_private_items`），两个练习 `[lints] workspace = true`；验证：`cargo clippy --all-targets` 列出缺少注释的项（预期有警告，作为 2.2/2.3 的待办清单）
- [x] 2.2 按注释规范补全 `00-mini-chain`：文件头（学什么、怎么运行）、`Block`/`Chain` 及每个字段与函数的文档注释、挖矿与校验关键步骤的"为什么"、测试说明验证规则；新增简短笔记 `README.md`；验证：`cargo clippy -p ex00-mini-chain --all-targets -- -D warnings` 无警告，人工检查规范 1、3 已满足
- [x] 2.3 按注释规范补全 `01-eth-address`：`lib.rs` 与 `demo.rs` 文件头、全部类型/字段/函数文档注释（输入、输出、错误）、关键步骤"为什么"（去 `0x04`、取后 20 字节、半字节判断等）、每个测试注明规则与数据来源；更新 `README.md` 中的代码路径与运行命令；验证：`cargo clippy -p ex01-eth-address --all-targets -- -D warnings` 无警告，README 中的命令按原样运行成功

## 3. 规范落地与文档

- [x] 3.1 `CLAUDE.md` 新增"练习组织"（目录与命名规则、运行命令）和"注释规范"（4 条）两节；`openspec/config.yaml` 增加 `rules`（design/tasks 必须包含独立练习文件夹与注释要求）；验证：`openspec validate restructure-exercise-folders --strict` 通过，`openspec instructions tasks --change restructure-exercise-folders --json` 的 `rules` 中能看到新规则
- [x] 3.2 根 `README.md` 更新快速开始命令、目录结构、学习路线中的练习链接；验证：README 中所有相对链接指向的文件都存在（grep 检查），列出的命令按原样运行成功

## 4. 集成检查

- [x] 4.1 运行 `cargo test`（全部成员）、`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check`；验证：测试数量与结构调整前一致（10 + 1）且全部通过，无警告
- [x] 4.2 确认没有遗留旧路径引用：`git grep -nE "src/eth|examples/01_address|docs/learn|web3_learning"` 只出现在已归档变更和本次设计文档中

## Workflow follow-up

- `/openspec-verify-change` 核对
- 用户确认后提交推送，再 `/openspec-archive-change` 归档（skip_specs，无主规格同步）
