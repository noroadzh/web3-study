# 练习 8：发送交易

代码：[`src/lib.rs`](src/lib.rs) ｜ 集成测试：[`tests/send.rs`](tests/send.rs) ｜ 演示：[`examples/demo.rs`](examples/demo.rs) ｜ 测试：`cargo test -p ex08-eth-send-tx`

## 一句话

**发送交易 = 按节点状态填字段 → 本地签名 → `eth_sendRawTransaction` → 轮询回执。** 练习 3 负责编码与签名，练习 7 负责和节点对话，本练习把两者接起来。

## 全过程

```
查询节点：chainId、pending nonce、baseFee、建议小费
  │ 填进 EIP-1559 交易（gas 上限 21000 = 普通转账）
  ▼
本地用私钥签名（练习 3）→ 原始交易字节
  │ eth_sendRawTransaction
  ▼
节点返回交易哈希 ──必须等于──▶ 本地 Keccak-256(原始交易)
  │ 每 100 ms 轮询 eth_getTransactionReceipt
  ▼
回执：status / blockNumber / gasUsed / effectiveGasPrice
```

## 关键知识点

### 1. 每个字段从哪来

| 字段 | 取值 | 为什么 |
|------|------|--------|
| `chainId` | `eth_chainId` | 签错链会在广播时被拒（EIP-155 / EIP-1559） |
| `nonce` | `eth_getTransactionCount(addr, "pending")` | 含交易池未上链的交易，连续发送不会撞 nonce |
| `maxPriorityFeePerGas` | `eth_maxPriorityFeePerGas` | 小费上限，给出块者 |
| `maxFeePerGas` | `2 × baseFee + 小费` | 基础费每块最多涨 12.5%，留余量；多出的部分不会被扣 |
| `gasLimit` | `21000` | 向普通地址转原生币固定消耗；向合约转账要用 `eth_estimateGas` |

### 2. 核对交易哈希

交易哈希在本地就能算（`Keccak-256(原始交易)`）。和节点返回值比对，确认：

1. 节点收到的正是我们签的那笔（没有被中间人改写）
2. 调用者在节点响应前就能先记下哈希，方便落库

不一致时返回 `HashMismatch`，而不是默默用节点的值。

### 3. 回执 ≠ 确认

回执出现只说明交易被打进某个块。真实网络还要等足够多的后续块（确认数）才敢当真金白银到账——那是练习 9 的内容。Anvil 默认"收到即出块"，所以回执几乎立刻可得，方便本地学习。

### 4. 失败也会上链

`status = 0` 的交易同样占用区块、同样扣手续费，只是状态改动被撤销（例如合约 `revert`）。本练习的普通转账只要节点接受，几乎总是 `status = 1`；余额不足等错误发生在广播阶段，节点直接拒绝，不会产生回执。

### 5. 手续费怎么算

```
实际手续费 = gasUsed × effectiveGasPrice
effectiveGasPrice = 当时区块的 baseFee + 实际小费
```

发送方余额减少 = 转账金额 + 手续费；接收方余额增加 = 转账金额（不承担手续费）。

## 演示

```bash
anvil                                                    # 终端 1：本地链
cargo run -p ex08-eth-send-tx --example demo             # 终端 2：转 1 ETH
```

演示使用 Hardhat 公开测试账户 #0 → #1，**不会打印私钥**。输出交易哈希、回执字段，以及转账前后余额核对结果。

## 动手试试

1. 连续跑两次演示，观察 nonce 从 0 变成 1、2……
2. 把 `build_transfer` 里的 `pending` 改成 `latest`，再连续快速发两笔——第二笔为何可能失败？
3. 用练习 3 的传统交易（本练习的 `legacy_transaction_is_accepted` 测试）对比 EIP-1559：手续费字段有何不同？

## 下一步

练习 9：收款确认服务——监听原生币与代币到账，并用确认数判断何时可以放行发货。
