# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-event-log/spec.md`；用户已授权按推荐方案连续完成练习 3–9。
- 练习 4 提供 `address_word`、`decode`（含地址高位与 u128 范围校验）。

## Goals / Non-Goals

**Goals:** 看懂 topics（索引参数）与 data（非索引参数）的分工；严格区分 ERC-20 与 ERC-721 的 Transfer；为练习 9 提供日志解码与过滤主题。

**Non-Goals:** 通用事件解码（任意事件签名与参数组合）、索引的动态类型（存的是哈希）、日志布隆过滤器、匿名事件。

## Decisions

### D1. 文件夹
```
exercises/05-eth-event-logs/   package ex05-eth-event-logs
  Cargo.toml                   ex04-eth-abi(path)、sha3、hex；dev 依赖 ex01-eth-address；[lints] workspace = true
  src/lib.rs                   Log、Transfer、LogError、event_topic、address_topic、decode_erc20_transfer + 测试
  examples/demo.rs             拆解一条真实主网 USDT 转账日志
  README.md
```

### D2. 数据结构
`Log { address: [u8;20], topics: Vec<[u8;32]>, data: Vec<u8> }` 只保留解码需要的字段；区块号、交易哈希等由练习 7/9 从 RPC 响应中另行处理。`Transfer { token, from, to, amount: u128 }`。

### D3. 校验顺序
topic0 → 主题数量 → data 长度 → 用 `ex04_eth_abi::decode` 解码地址主题（复用高位校验）与金额（复用 u128 范围校验）。先查 topic0 是因为它决定"这是什么事件"，后面的规则都依赖这个判断。

### D4. 测试数据
一条主网真实日志写死在测试中（来源、区块、交易哈希、logIndex 在注释中注明，可在区块浏览器核对）；其余非法情况由它修改得到，ERC-721 情况手工构造。

## Risks / Trade-offs

- [只认 3 个主题的 Transfer，可能遗漏非标准代币] → 非标准实现本就不应自动入账，README 说明
- [u128 上限] → 沿用练习 4 的 shortcut
