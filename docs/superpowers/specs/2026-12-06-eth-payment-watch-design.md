# 练习 9：收款确认（eth-payment-watch）设计

## 目标

商城后端需要知道「用户是否已付款、是否已足够确认」。本练习把练习 5（日志解码）、练习 7（RPC）、练习 8（发交易做测试）接成可轮询的收款扫描与确认数判断。

## 范围

**做：**
- 扫描原生币转入（按区块交易列表，`to` = 收款地址）
- 扫描 ERC-20 转入（`eth_getLogs`：代币合约 + Transfer topic0 + topic2 = 收款地址；用练习 5 解码）
- 确认数：`latest - block_number + 1`；达到阈值即视为可放行
- 忽略 `removed: true` 的日志（重组）
- Anvil 集成测试 + demo + README

**不做：** WebSocket 订阅、持久化订单状态机、多链、自动发货业务逻辑、修改练习 7 的 `Client` API（本练习直接用 `Client::call`）。

## 方案对比

1. **轮询扫描函数（推荐）**：`scan_native` / `scan_token` + `confirmations` / `wait_until_confirmed`。易测、与现有同步 `Client` 一致。
2. **长驻 Watcher 服务**：内部循环 + 回调。学习价值有限，测试更重。
3. **只盯余额变化**：拿不到交易哈希与代币合约，无法对账。

## 模块结构

```
exercises/09-eth-payment-watch/   package ex09-eth-payment-watch
  Cargo.toml   ex05、ex07、ex08（path）、serde_json、hex
  src/lib.rs   Payment、PaymentError、scan_*、confirmations、wait_until_confirmed、parse_rpc_log
  tests/watch.rs
  examples/demo.rs
  README.md
```

## 关键决策

- **原生币**：`eth_getBlockByNumber(n, true)`，筛 `to == payee` 且 `value > 0`（合约创建 `to=null` 跳过）。
- **代币**：日志过滤 `address=token`、`topics=[Transfer, null, address_topic(payee)]`；`removed` 为真则丢弃。
- **确认数**：与常见钱包一致，`confirmations = latest + 1 - block`；`required` 由调用方传入（测试用较小值，演示可设 1 因为 Anvil 出块快）。
- **测代币**：集成测试里部署一份最小 ERC-20（预置创建字节码 + `transfer`），再 `scan_token`。
- **推块**：测试用 Anvil 的 `evm_mine` 增加确认数，不依赖真实等待。

## 成功标准

- 原生与代币转入都能扫到正确金额与交易哈希
- 确认数未达标时不算确认；挖够块后变为已确认
- `removed` 日志不计入
- `cargo test` / clippy / fmt 通过，无残留 anvil
