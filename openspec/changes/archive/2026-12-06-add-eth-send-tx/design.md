# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-send-tx/spec.md`；用户已授权按推荐方案连续完成练习 3–9。
- 可复用：`ex03_eth_transaction::{Eip1559Tx, LegacyTx, tx_hash}`、`ex07_eth_rpc::{Client, value_as_quantity, parse_data, address_hex, anvil::TestNode}`、`ex01_eth_address`（由私钥推地址）。
- Anvil 默认"收到交易立即出块"，回执几乎立刻可得；真实网络要等待十几秒。

## Goals / Non-Goals

**Goals:** 看懂发送交易的完整流程与每个参数从哪来；核对节点返回的哈希；回执解析严格；用真实节点验证练习 3 的编码。

**Non-Goals:** 合约调用的 gas 估算（`eth_estimateGas`）、交易替换/加速（同 nonce 提高费用）、nonce 并发管理、重组处理（练习 9 讨论确认数）。

## Decisions

### D1. 文件夹
```
exercises/08-eth-send-tx/   package ex08-eth-send-tx
  Cargo.toml                ex01、ex03、ex07（path）、serde_json、hex；[lints] workspace = true
  src/lib.rs                Receipt、SendError、build_transfer、send_raw、send_transfer、wait_for_receipt、parse_receipt + 单元测试
  tests/send.rs             在 Anvil 上发送交易的集成测试
  examples/demo.rs          在本地链上转账并展示回执与余额变化
  README.md
```

### D2. 手续费策略
`maxPriorityFeePerGas` = `eth_maxPriorityFeePerGas`；`maxFeePerGas` = 2 × 最新区块 `baseFeePerGas` + 小费。基础费每个区块最多上涨 12.5%，留 2 倍余量可以在连续多个满块后仍然有效；多出的部分不会被扣（实际支付 = 基础费 + 小费）。这也是 ethers.js 等库的默认做法。

### D3. nonce 用 pending
`eth_getTransactionCount(地址, "pending")` 包含交易池中尚未上链的交易，连续发送时不会重复使用同一个 nonce。

### D4. 核对交易哈希
节点返回的哈希必须等于 `tx_hash(raw)`：既确认节点收到的是我们签名的那笔交易，也让调用者在节点返回之前就能知道哈希（用于记录）。

### D5. 回执解析
`parse_receipt(&Value) -> Result<Receipt, SendError>` 为纯函数，单元测试覆盖 status 0/1 与缺字段；`wait_for_receipt` 每 100 ms 轮询一次直到超时。

### D6. 错误类型
`SendError { Rpc(RpcError), Tx(TxError), HashMismatch, Timeout, InvalidResponse(String) }`，节点拒绝（余额不足、nonce 太低）落在 `Rpc` 中，保留节点原始信息。

## Risks / Trade-offs

- [固定 21000 gas 只适用于向普通地址转账，向合约地址转账可能不够] → Non-Goals 中说明，README 提示用 eth_estimateGas
- [2 倍基础费在费用剧烈波动时仍可能不足] → 交易会在池中等待，超时后由调用者决定是否加价重发
