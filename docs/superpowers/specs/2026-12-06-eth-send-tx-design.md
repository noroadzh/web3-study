# 练习 8：发送交易 —— 设计

## 背景与目的

用户目标：先看懂底层，再在自己的项目（如支持 OKB 的商城）里使用 Web3。学习路线的第 8 个练习。
练习 3 学会了构造与签名，练习 7 学会了和节点对话；把两者接起来才是真正的「发送交易」：查 nonce 与手续费 → 签名 → 广播 → 等回执。

## 目标

- 按节点状态构造 EIP-1559 原生币转账（chainId、pending nonce、基础费 + 小费、gas=21000）
- 广播原始交易，并核对节点返回的哈希等于本地 `Keccak-256(原始交易)`
- 轮询回执：成功与否、区块号、gas 消耗、实际 Gas 价格；超时返回错误
- 用 Anvil 验证手写编码可被真实节点接受（含传统 EIP-155 交易）

## 非目标

- 合约调用的 `eth_estimateGas`
- 交易替换/加速（同 nonce 提高费用）
- nonce 并发管理、重组与确认数（练习 9）

## 方案对比

| 方案 | 说明 | 结论 |
|------|------|------|
| 薄封装：复用 ex03 签名 + ex07 Client | 本练习只负责「参数从哪来、广播、等回执」 | **采用** |
| 引入 alloy/ethers 一键 send | 学不到手续费与哈希核对 | 放弃 |
| 自写 HTTP 不再用 Client | 与练习 7 重复 | 放弃 |

## 设计

### 文件夹

```
exercises/08-eth-send-tx/   package ex08-eth-send-tx
  Cargo.toml                ex01、ex03、ex07、serde_json、hex；[lints] workspace = true
  src/lib.rs                Receipt、SendError、build_transfer、send_raw、send_transfer、wait_for_receipt、parse_receipt
  tests/send.rs             Anvil 集成测试
  examples/demo.rs
  README.md
```

### 关键决策

1. **手续费**：`maxPriorityFeePerGas = eth_maxPriorityFeePerGas`；`maxFeePerGas = 2×baseFee + 小费`（应对基础费每块最多涨 12.5%）
2. **nonce**：`pending`，连续发送不撞号
3. **哈希核对**：节点返回值必须等于本地 `tx_hash(raw)`，否则 `HashMismatch`
4. **回执**：`parse_receipt` 纯函数；`wait_for_receipt` 每 100ms 轮询
5. **错误**：`SendError { Rpc, Tx, HashMismatch, Timeout, InvalidResponse }`；节点拒绝落在 `Rpc`

## 成功标准

- 单元测试覆盖回执解析；集成测试覆盖构造、广播、余额/nonce、传统交易、余额不足
- clippy `-D warnings`、fmt 通过；无残留 anvil
- OpenSpec：`add-eth-send-tx` 提案 → 实现 → 核对 → 归档同步 `eth-send-tx`
