# Proposal

## Why

代币转账成功后，代币合约会在链上留下一条 `Transfer` 事件日志。商城判断"用户是否已付款"，查的就是这些日志：谁转给谁、转了多少、哪个代币。看懂日志的 topics 与 data，是练习 9 收款确认服务的核心。这是学习路线的第 5 个练习，建立在练习 4 的 ABI 编码之上。

## What Changes

- 新增练习文件夹 `exercises/05-eth-event-logs/`（package `ex05-eth-event-logs`，依赖 `ex04-eth-abi`）：
  - 事件主题：Keccak-256(事件签名)
  - 解码 ERC-20 `Transfer` 日志为（代币合约、from、to、金额），并拒绝不是 ERC-20 Transfer 的日志（其他事件、ERC-721 Transfer、data 长度不对、地址主题高位非零）
  - 把地址转成日志过滤用的 32 字节主题
  - 演示与学习笔记
- 根 `README.md` 学习路线、目录结构、运行命令加入练习 5

## Capabilities

### New Capabilities
- `eth-event-log`: 以太坊事件日志——事件主题计算、ERC-20 Transfer 日志的解码与校验、地址过滤主题

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/05-eth-event-logs/`；依赖 `ex04-eth-abi`（path）、`sha3 0.12`、`hex 0.4`；测试与演示使用 `ex01-eth-address` 格式化地址（dev 依赖）
- 测试数据：以太坊主网区块 26565490 中的一条真实 USDT Transfer 日志（交易 `0x4b1fab7aee6de25d471eca55b61ffac0dadbc784c9373a58f49646dc4d8ab5cd`，logIndex 0x1d），主题与解码结果由 Python `eth-utils` 独立核对
