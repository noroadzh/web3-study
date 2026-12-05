# 练习 8：发送交易 Implementation Plan

> **For agentic workers:** 对应 OpenSpec 变更 `add-eth-send-tx`（已归档）。REQUIRED：按 tasks 测试先行。

**Goal:** 按节点状态构造 EIP-1559 转账、签名广播、核对哈希、等待并解析回执。

**Architecture:** 复用 ex03 签名与 ex07 Client；本 crate 负责参数来源、广播核对与回执轮询。

**Tech Stack:** Rust、ex01/ex03/ex07 path 依赖、serde_json、hex、Anvil（Foundry）

## Global Constraints

- OpenSpec 文档中文；SHALL/MUST 英文
- `[lints] workspace = true`；clippy `-D warnings`
- 计划正文放 `.cursor/plan/`；设计放 `docs/superpowers/specs/`

---

### Task 1: 练习文件夹

**Files:**
- Create: `exercises/08-eth-send-tx/Cargo.toml`
- Create: `exercises/08-eth-send-tx/src/lib.rs`

- [x] **Step 1:** 建 crate 与文件头注释
- [x] **Step 2:** `cargo build -p ex08-eth-send-tx`

### Task 2: 回执解析（TDD）

**Files:**
- Modify: `exercises/08-eth-send-tx/src/lib.rs`
- Test: 同文件 `#[cfg(test)]`

- [x] **Step 1:** 失败测试：成功回执 / status 0x0 / 缺 gasUsed
- [x] **Step 2:** 实现 `Receipt`、`SendError`、`parse_receipt`（含 Display/Error）
- [x] **Step 3:** 测试通过 + clippy

### Task 3: 构造、广播与等待（TDD）

**Files:**
- Modify: `exercises/08-eth-send-tx/src/lib.rs`
- Create: `exercises/08-eth-send-tx/tests/send.rs`

- [x] **Step 1:** 集成测试覆盖规格场景
- [x] **Step 2:** 实现 `build_transfer`、`send_raw`、`send_transfer`、`wait_for_receipt`
- [x] **Step 3:** 测试通过；无残留 anvil

### Task 4: 演示与笔记

**Files:**
- Create: `examples/demo.rs`、`README.md`
- Modify: 根 `README.md`

- [x] **Step 1:** demo 转账展示哈希/回执/余额，不打印私钥
- [x] **Step 2:** 学习笔记与根 README 练习 8

### Task 5: 集成与收尾

- [x] **Step 1:** `cargo test` / clippy / fmt
- [x] **Step 2:** 核对报告 → 提交推送 → 归档同步 `eth-send-tx`

## OpenSpec

- 变更目录（归档）：`openspec/changes/archive/2026-12-06-add-eth-send-tx/`
- 主规格：`openspec/specs/eth-send-tx/spec.md`
- 设计：`docs/superpowers/specs/2026-12-06-eth-send-tx-design.md`
