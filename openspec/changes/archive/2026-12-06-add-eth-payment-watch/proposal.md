# Proposal

## Why

商城放行发货前必须确认「钱是否到账、是否已被足够多的后续区块巩固」。练习 5 学会了解码 Transfer 日志，练习 7/8 学会了读节点与发交易；把它们接成可轮询的收款扫描与确认数判断，才是真正可用的收款确认。这是学习路线的第 9 个（也是最后一个）练习。

## What Changes

- 新增练习文件夹 `exercises/09-eth-payment-watch/`（package `ex09-eth-payment-watch`）：
  - 扫描原生币转入（按区块完整交易列表过滤收款地址）
  - 扫描 ERC-20 转入（`eth_getLogs` + 练习 5 解码；忽略 `removed` 日志）
  - 计算确认数并等待达到阈值
  - 演示与学习笔记
- 根 `README.md` 加入练习 9（路线图完成）

## Capabilities

### New Capabilities
- `eth-payment-watch`: 收款确认——扫描原生币与 ERC-20 转入、计算确认数、忽略重组日志

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/09-eth-payment-watch/`；依赖 `ex05-eth-event-logs`、`ex07-eth-rpc`、`ex08-eth-send-tx`（path）、`serde_json`、`hex`；无新的第三方 crate
- 集成测试使用 `anvil::TestNode`；代币场景部署最小 ERC-20；用 `evm_mine` 推进确认数
- 不修改练习 7 的 `Client` API（直接使用 `Client::call`）
