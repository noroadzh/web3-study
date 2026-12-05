# eth-event-log Specification

## Purpose

为以太坊兼容链提供事件日志解码：计算事件主题，把 ERC-20 Transfer 日志解码为代币、付款方、收款方与金额并严格校验，生成按地址过滤日志所需的主题，作为确认代币收款的基础。

## Requirements

### Requirement: 事件主题
系统 SHALL 以 Keccak-256(规范事件签名) 的完整 32 字节作为事件主题（topic0）。

#### Scenario: ERC-20 事件
- **WHEN** 计算 `Transfer(address,address,uint256)` 与 `Approval(address,address,uint256)` 的主题
- **THEN** 分别得到 `ddf252ad1be2c89b69c2b068fc378daa952ba7f163c4a11628f55a4df523b3ef` 与 `8c5be1e5ebec7d5bd14f71427d1e84f3dd0314c0f7b2291e5b200ac8c7c3b925`

### Requirement: 解码 ERC-20 Transfer 日志
系统 SHALL 把 ERC-20 Transfer 日志解码为：代币合约地址（日志的 address）、from（topics[1]）、to（topics[2]）、金额（data 中的 uint256）。

#### Scenario: 主网真实 USDT 转账
- **WHEN** 解码以太坊主网区块 26565490、交易 `0x4b1fab7aee6de25d471eca55b61ffac0dadbc784c9373a58f49646dc4d8ab5cd` 中 logIndex 0x1d 的日志
- **THEN** 得到代币 `0xdAC17F958D2ee523a2206206994597C13D831ec7`、from `0xaef2ad7aBB651945e6D24276715f25BDED0ad41e`、to `0xb4Ef300b1139d1dC313B29D2F19970b10A63BFC8`、金额 201427057547（USDT 6 位小数，即 201427.057547 USDT）

### Requirement: 拒绝非 ERC-20 Transfer 日志
系统 MUST 对以下日志返回错误而不是给出错误的解码结果：topic0 不是 Transfer 主题；主题数量不是 3（例如 ERC-721 Transfer 有 4 个主题，第 4 个是 tokenId）；data 不是恰好 32 字节；from/to 主题的高 12 字节不为 0。

#### Scenario: 其他事件
- **WHEN** 把真实日志的 topic0 换成 Approval 主题后解码
- **THEN** 返回"不是 Transfer 事件"错误

#### Scenario: ERC-721 Transfer
- **WHEN** 解码 topic0 为 Transfer、共 4 个主题、data 为空的日志
- **THEN** 返回"不是 ERC-20 Transfer"错误

#### Scenario: data 长度或地址主题非法
- **WHEN** 把真实日志的 data 截成 31 字节，或把 topics[1] 的第一个字节改为 0x01
- **THEN** 分别返回对应错误

### Requirement: 地址过滤主题
系统 SHALL 把 20 字节地址转换为 32 字节主题（左侧补 12 个零字节），用于按收款方或付款方过滤日志。

#### Scenario: 收款方主题
- **WHEN** 把 `0xb4Ef300b1139d1dC313B29D2F19970b10A63BFC8` 转换为主题
- **THEN** 得到与真实日志 topics[2] 相同的 32 字节
