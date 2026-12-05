# Proposal

## Why

转账时钱包签的不是一句话，而是一笔按 RLP 编码的交易；交易哈希（在区块浏览器上查到的那串）就是签名后交易字节的 Keccak-256。看懂交易编码，才能理解后面"发送交易"和"确认收款"在链上到底发生了什么。这是学习路线 B 的第 3 个练习，复用练习 1 的地址推导。

## What Changes

- 新增练习文件夹 `exercises/03-eth-transaction/`（package `ex03-eth-transaction`）：
  - RLP 编码与解码（含非规范编码检测）
  - 传统交易（EIP-155，带链 ID 防重放）与 EIP-1559 交易（type 2）的签名数据、签名、原始交易字节、交易哈希
  - 由原始交易字节恢复发送者地址
  - 公开 `sign_hash` / `recover_from_hash`，供后续练习（EIP-712）复用
  - 演示 `examples/demo.rs`、学习笔记 `README.md`
- 根 `README.md` 学习路线改写为当前确定的 10 个练习（0–9）

## Capabilities

### New Capabilities
- `eth-transaction`: 以太坊交易编码——RLP 编解码、传统（EIP-155）与 EIP-1559 交易的签名与序列化、交易哈希、恢复发送者

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/03-eth-transaction/`（`Cargo.toml`、`src/lib.rs`、`src/rlp.rs`、`examples/demo.rs`、`README.md`）
- 依赖：`ex01-eth-address`（path）、`k256 0.14`、`sha3 0.12`、`hex 0.4`，无新的第三方 crate
- 文档：根 `README.md` 学习路线
- 测试数据：Python `eth-account` 0.14.0 / `rlp` 5.0.0（`uvx` 临时运行），以及 EIP-155 规范示例
