# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-payment-watch/spec.md`；用户授权按推荐方案完成练习 9（路线图终点，不做练习 10）。
- 可复用：`ex05_eth_event_logs::{decode_erc20_transfer, event_topic, address_topic, Log, TRANSFER_SIGNATURE}`、`ex07_eth_rpc::{Client, value_as_quantity, parse_data, address_hex, anvil::TestNode}`、`ex08_eth_send_tx::send_transfer`（集成测试造原生币付款）。
- Anvil 支持 `evm_mine` 推进区块，便于测确认数而不依赖真实等待。

## Goals / Non-Goals

**Goals:** 看懂商城如何发现「谁付了多少、哪种币」；理解确认数与重组（`removed`）；用真实节点验证扫描逻辑。

**Non-Goals:** WebSocket 订阅、订单状态机/幂等入库、修改练习 7 `Client` 公共 API、自动估算 gas、多收款地址并发调度。

## Decisions

### D1. 文件夹
```
exercises/09-eth-payment-watch/   package ex09-eth-payment-watch
  Cargo.toml     ex05、ex07、ex08（path）、serde_json、hex；[lints] workspace = true
  src/lib.rs     Payment、Asset、WatchError、scan_native_payments、scan_token_payments、
                 confirmations、is_confirmed、wait_until_confirmed、parse_rpc_log
  tests/watch.rs Anvil 集成测试
  examples/demo.rs
  README.md
```

### D2. 原生币扫描
对 `[from_block, to_block]` 逐块调用 `eth_getBlockByNumber(quantity, true)`，遍历 `transactions`：`to` 等于收款地址且 `value > 0` 记为一笔 `Asset::Native` 付款。`to` 为 null（合约创建）跳过。

### D3. 代币扫描
`eth_getLogs` 过滤：`address = token`，`topics = [Transfer, null, address_topic(payee)]`，`fromBlock`/`toBlock` 为范围。每条日志若 `removed == true` 则跳过；否则转成练习 5 的 `Log` 再 `decode_erc20_transfer`。

### D4. 确认数
`confirmations = latest_block_number + 1 - inclusion_block`（与常见钱包一致）。`wait_until_confirmed` 每 100 ms 读一次最新区块，直到达标或超时。

### D5. 测试用 ERC-20
集成测试部署一份最小 ERC-20（预置创建字节码），调用 `transfer`；不引入 Solidity 工具链到 Cargo 依赖。可用 `forge` 预先编译出字节码写进测试常量。

### D6. 错误类型
`WatchError { Rpc(RpcError), Log(LogError), Timeout, InvalidResponse(String) }`。

## Risks / Trade-offs

- [逐块拉完整交易在主网历史扫描很慢] → 练习只覆盖短区间；README 提示生产用索引服务
- [确认数不能消除一切重组风险] → README 说明阈值按链与金额选择（主网常见 12+）
