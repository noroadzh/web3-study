# 练习 9：收款确认 Implementation Plan

> **For agentic workers:** 对应 OpenSpec 变更 `add-eth-payment-watch`（已归档）。REQUIRED：按 tasks 测试先行。

**Goal:** 扫描原生币与 ERC-20 转入，计算确认数，忽略重组日志，作为放行发货依据。

**Architecture:** 原生币用完整交易列表过滤 `to`；代币用 `eth_getLogs` + 练习 5 解码；确认数 = latest − block + 1；直接 `Client::call`，不改练习 7 API。

**Tech Stack:** Rust、ex05/ex07（+ 测试用 ex03/ex04/ex08）、serde_json、hex、Anvil、`evm_mine`、预置最小 ERC-20 字节码

## Global Constraints

- 路线图止于练习 9（不做练习 10）
- OpenSpec 中文；clippy `-D warnings`
- 计划在 `.cursor/plan/`；设计在 `docs/superpowers/specs/`

---

### Task 1: 练习文件夹

**Files:**
- Create: `exercises/09-eth-payment-watch/Cargo.toml`
- Create: `exercises/09-eth-payment-watch/src/lib.rs`

- [x] **Step 1:** 建 crate 与文件头注释
- [x] **Step 2:** `cargo build -p ex09-eth-payment-watch`

### Task 2: 日志解析与确认数（TDD）

**Files:**
- Modify: `src/lib.rs` 单元测试 + 实现

- [x] **Step 1:** 失败测试：`parse_rpc_log`、`removed`、确认数
- [x] **Step 2:** 实现 `Payment`、`Asset`、`WatchError`、`parse_rpc_log`、`confirmations`、`is_confirmed`
- [x] **Step 3:** 测试通过 + clippy

### Task 3: 扫描与等待（TDD）

**Files:**
- Create: `tests/watch.rs`、`tests/token_bytecode.hex`
- Modify: `src/lib.rs`

- [x] **Step 1:** 集成测试：原生付款、代币付款、挖块确认、等待成功/超时
- [x] **Step 2:** 实现 `scan_native_payments`、`scan_token_payments`、`wait_until_confirmed`
- [x] **Step 3:** 测试通过；无残留 anvil

### Task 4: 演示与笔记

**Files:**
- Create: `examples/demo.rs`、`README.md`
- Modify: 根 `README.md`

- [x] **Step 1:** demo 扫描原生付款并用 `evm_mine` 演示确认数
- [x] **Step 2:** 学习笔记；根 README 练习 9 标完成

### Task 5: 集成与收尾

- [x] **Step 1:** 全仓 test / clippy / fmt
- [x] **Step 2:** 核对报告 → 提交推送 → 归档同步 `eth-payment-watch`

## OpenSpec

- 变更目录（归档）：`openspec/changes/archive/2026-12-06-add-eth-payment-watch/`
- 主规格：`openspec/specs/eth-payment-watch/spec.md`
- 设计：`docs/superpowers/specs/2026-12-06-eth-payment-watch-design.md`
