# Design

## Context

- 动机见 proposal.md；方案讨论与目录结构详见 `docs/superpowers/specs/2026-12-06-exercise-folders-design.md`（用户选定方案 A）。
- 现有单 crate `web3-learning`：`src/main.rs`（迷你链二进制）+ `src/lib.rs` → `src/eth/address.rs`（练习 1 库）+ `examples/01_address.rs`；依赖 `sha2`、`hex`、`k256 0.14`、`sha3 0.12`。
- 当前测试：练习 1 共 10 个、迷你链 1 个，全部通过。

## Goals / Non-Goals

**Goals:**
- 结构调整前后测试数量、名称、断言完全一致（10 + 1）
- "每一项都有文档注释"由 clippy 机器检查

**Non-Goals:**
- 不重构代码逻辑、不改函数签名（除库路径变化外）
- 不引入 `[workspace.dependencies]` 统一版本（只有一个练习用 k256，暂不需要）

## Decisions

### D1. workspace 根只做虚拟清单（virtual manifest）
根 `Cargo.toml` 只有 `[workspace]`（`members = ["exercises/*"]`，`resolver = "2"`）和 `[workspace.lints]`，不再是 package。新练习放进 `exercises/` 即自动成为成员，无需改根配置。
- 备选：根目录保留一个 package —— 会让"练习"和"根"混在一起，违背每个练习独立的目标。

### D2. 用 `git mv` 移动文件
保留文件历史（`git log --follow` 可追溯），先移动、确认测试通过，再补注释，便于分别审查"移动"和"注释"两类改动。

### D3. 练习 1 去掉 `eth::address` 模块层级
文件夹本身已表达"这是以太坊地址练习"，`lib.rs` 直接放原 `address.rs` 的内容，调用路径为 `ex01_eth_address::public_key_from_private`。后续练习用 path 依赖：`ex01-eth-address = { path = "../01-eth-address" }`。

### D4. lints 配置
```toml
[workspace.lints.rust]
missing_docs = "warn"

[workspace.lints.clippy]
missing_docs_in_private_items = "warn"
```
各练习 `Cargo.toml` 写 `[lints] workspace = true`。`missing_docs_in_private_items` 默认属于 restriction 组，不会被 `clippy::all` 打开，需显式启用；它覆盖结构体字段与枚举变体，但**实测不检查 `#[cfg(test)]` 中的代码**（测试函数、测试辅助函数、测试常量），因此测试注释（规范 4）需人工检查。

### D5. Cargo.lock 与 target
workspace 共享根目录 `Cargo.lock` 和 `target/`，依赖版本保持现状不升级；`.gitignore` 中的 `/target` 继续有效。

## Risks / Trade-offs

- [lint 对 examples、测试辅助函数报大量警告] → 这正是规范要求的范围，逐项补注释；若某条 lint 在 example 的 `main` 上不适用，以注释补齐而不是关闭 lint
- [README/笔记中的相对链接失效] → 移动后用 grep 检查所有 `](` 链接指向的文件存在
- [学习者沿用旧命令 `cargo run --example 01_address` 报错] → 根 README "快速开始"更新为新命令
- [实际发生] 移动与补注释在同一提交（002050d），`main.rs`、`lib.rs` 改动超过 50%，git 默认阈值下记为删除 + 新建而非重命名 → 用 `git log --follow -M30% -- <文件>` 可追溯完整历史；以后移动文件应单独提交
