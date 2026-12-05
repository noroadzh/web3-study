# eth-send-tx Specification

## Purpose

为以太坊兼容链提供发送交易的能力：根据节点状态构造原生币转账、签名并广播、核对交易哈希、等待并解析交易回执，作为退款、结算等后端自动化操作的基础。

## Requirements

### Requirement: 构造转账交易
系统 SHALL 根据节点状态构造 EIP-1559 转账：链 ID 取自节点；nonce 取发送者的 pending 交易数；小费上限取节点建议值；费用上限为最新区块基础费的 2 倍加小费上限；gas 上限为 21000。

#### Scenario: 全新本地链上的第一笔转账
- **WHEN** 在全新的 Anvil 节点上为 Hardhat 账户 #0 构造转给账户 #1 的 1 ETH 交易
- **THEN** 交易的链 ID 为 31337、nonce 为 0、gas 上限为 21000，费用上限不小于小费上限

### Requirement: 广播并核对交易哈希
系统 SHALL 通过 `eth_sendRawTransaction` 广播签名后的原始交易，并 MUST 核对节点返回的交易哈希等于本地计算的 Keccak-256(原始交易)；不一致时返回错误。

#### Scenario: 节点接受手写编码的交易
- **WHEN** 由 Hardhat 账户 #0 向账户 #1 发送 1 ETH
- **THEN** 节点返回的交易哈希与本地计算一致，且节点查询到的该交易 from 为 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

#### Scenario: 传统交易同样被接受
- **WHEN** 广播由练习 3 构造的、chainId 31337 的 EIP-155 传统交易
- **THEN** 节点接受该交易，回执显示成功

### Requirement: 等待交易回执
系统 SHALL 轮询 `eth_getTransactionReceipt` 直到回执出现或超时，并解析出：是否成功（status）、区块号、gas 消耗、实际 Gas 价格；超时 MUST 返回超时错误。

#### Scenario: 成功的转账回执
- **WHEN** 等待上述 1 ETH 转账的回执
- **THEN** 回执显示成功、gas 消耗为 21000、区块号为 1

#### Scenario: 不存在的交易超时
- **WHEN** 等待一个从未发送的交易哈希的回执，超时时间 300 毫秒
- **THEN** 返回超时错误

#### Scenario: 解析回执字段
- **WHEN** 解析 status 为 `0x0` 的回执，以及缺少 gasUsed 字段的回执
- **THEN** 前者解析为"失败"，后者返回"响应无效"错误

### Requirement: 余额与 nonce 变化
转账上链后，接收方余额 MUST 恰好增加转账金额，发送方余额 MUST 减少转账金额加上 gas 消耗 × 实际 Gas 价格，发送方 nonce MUST 加 1。

#### Scenario: 连续两笔转账
- **WHEN** 账户 #0 连续向账户 #1 各转 1 ETH
- **THEN** 两笔都成功，账户 #1 余额增加 2 ETH，账户 #0 余额减少 2 ETH 与两笔手续费之和，账户 #0 的 nonce 变为 2

### Requirement: 节点拒绝时返回错误
节点拒绝交易时（如余额不足），系统 MUST 返回包含节点错误信息的错误，而不是崩溃。

#### Scenario: 余额为零的账户
- **WHEN** 用一个余额为 0 的私钥（32 个 0x01 字节）发送 1 ETH
- **THEN** 返回节点错误
