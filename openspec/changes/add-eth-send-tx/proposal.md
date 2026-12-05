# Proposal

## Why

练习 3 学会了在本地构造和签名交易，练习 7 学会了和节点对话；把两者接起来才是真正的"发送交易"：向节点查询 nonce 与手续费、签名、广播、等待上链并读取回执。商城退款、自动结算都需要后端程序能可靠地发出交易。同时，真实节点接受我们手写编码的交易，也从外部验证了练习 3 的正确性。这是学习路线的第 8 个练习。

## What Changes

- 新增练习文件夹 `exercises/08-eth-send-tx/`（package `ex08-eth-send-tx`）：
  - 按节点状态构造 EIP-1559 转账（链 ID、pending nonce、基础费 + 小费）
  - 广播原始交易，并核对节点返回的交易哈希与本地计算一致
  - 等待并解析交易回执（成功与否、区块号、gas 消耗、实际 Gas 价格），超时报错
  - 演示与学习笔记
- 根 `README.md` 加入练习 8

## Capabilities

### New Capabilities
- `eth-send-tx`: 发送以太坊交易——按节点状态构造转账、签名广播并核对交易哈希、等待与解析回执

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/08-eth-send-tx/`；依赖 `ex01-eth-address`、`ex03-eth-transaction`、`ex07-eth-rpc`（path）、`serde_json`、`hex`，无新的第三方 crate
- 集成测试使用练习 7 的 `anvil::TestNode`
