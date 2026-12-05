# eth-transaction Specification

## Purpose

为以太坊兼容链提供交易编码：RLP 编解码、传统交易（EIP-155）与 EIP-1559 交易的签名与序列化、交易哈希计算，以及由原始交易恢复发送者，作为发送交易与确认收款的基础。

## Requirements

### Requirement: RLP 编码
系统 SHALL 按以太坊黄皮书的 RLP 规则编码字节串与列表：单个 < 0x80 的字节原样输出；0–55 字节的串加前缀 0x80+长度；更长的串加前缀 0xb7+长度的字节数再跟长度；列表同理使用 0xc0 / 0xf7。整数 MUST 编码为去掉前导零的大端序字节串（0 编码为空串）。

#### Scenario: 规范示例
- **WHEN** 分别编码空串、`dog`、列表 [`cat`, `dog`]、空列表、整数 0、15、1024
- **THEN** 依次得到 `80`、`83646f67`、`c88363617483646f67`、`c0`、`80`、`0f`、`820400`

#### Scenario: 长字符串
- **WHEN** 编码 56 字节的字符串 `Lorem ipsum dolor sit amet, consectetur adipisicing elit`
- **THEN** 得到以 `b838` 开头、后接原文字节的编码

#### Scenario: 嵌套列表
- **WHEN** 编码 [ [], [[]], [ [], [[]] ] ]
- **THEN** 得到 `c7c0c1c0c3c0c1c0`

### Requirement: RLP 解码
系统 SHALL 把 RLP 字节解码为字节串/列表结构，且对规范示例的解码结果再编码后 MUST 与原字节一致；输入被截断、末尾有多余字节、或使用非规范编码（单字节 < 0x80 却加了前缀、短于 56 字节却用长格式）时 MUST 返回错误。

#### Scenario: 往返一致
- **WHEN** 解码上述所有规范示例的编码结果后再编码
- **THEN** 得到与原编码相同的字节

#### Scenario: 截断与多余字节
- **WHEN** 解码 `83646f`（声明 3 字节只给了 2 字节）或 `83646f6700`（末尾多 1 字节）
- **THEN** 返回错误

#### Scenario: 非规范编码
- **WHEN** 解码 `8100`（单字节 0x00 本应直接编码为 `00`）或 `b803646f67`（3 字节串却用长格式）
- **THEN** 返回错误

### Requirement: 传统交易签名（EIP-155）
系统 SHALL 对传统交易计算签名哈希 Keccak256(RLP([nonce, gasPrice, gas, to, value, data, chainId, 0, 0]))，签名后输出 RLP([nonce, gasPrice, gas, to, value, data, v, r, s])，其中 v = chainId × 2 + 35 + 恢复 ID，r、s 按整数编码。

#### Scenario: EIP-155 规范示例
- **WHEN** 用私钥 `0x4646…46`（32 个 0x46）签名 nonce 9、gasPrice 20 Gwei、gas 21000、to `0x3535353535353535353535353535353535353535`、value 1 ETH、data 为空、chainId 1 的交易
- **THEN** 原始交易为 `f86c098504a817c800825208943535353535353535353535353535353535353535880de0b6b3a76400008025a028ef61340bd939bc2195fe537567866003e1a15d3c71ff63e1590620aa636276a067cbe9d8997f761aecb703304b3800ccf555c9f3dc64214b297fb1966a3b6d83`，交易哈希为 `33469b22e9f636356c4160a87eb19df52b7412e8eac32a4a55ffe88ea8350788`

#### Scenario: Hardhat 账户在本地链上的传统交易
- **WHEN** 用 Hardhat 账户 #0 签名 nonce 1、gasPrice 1 Gwei、gas 21000、to `0x70997970C51812dc3A010C7d01b50e0d17dc79C8`、value 12345 wei、chainId 31337 的交易
- **THEN** 原始交易为 `f86701843b9aca008252089470997970c51812dc3a010c7d01b50e0d17dc79c88230398082f4f5a0b89dcdee4ee21af0b4792bb5d84e4a6346ab0037ab8c0f5e5dcc22c4e8a44ae0a021f233dcaa55cbc9146711b3d6690b607dd2ab4646bfb747432569fa8ad670ba`

### Requirement: EIP-1559 交易签名
系统 SHALL 对 EIP-1559 交易计算签名哈希 Keccak256(0x02 ‖ RLP([chainId, nonce, maxPriorityFeePerGas, maxFeePerGas, gas, to, value, data, accessList])))，签名后输出 0x02 ‖ RLP([... , accessList, yParity, r, s])；本练习 accessList 固定为空列表。

#### Scenario: 本地链转账
- **WHEN** 用 Hardhat 账户 #0 签名 chainId 31337、nonce 0、maxPriorityFee 1 Gwei、maxFee 2 Gwei、gas 21000、to `0x70997970C51812dc3A010C7d01b50e0d17dc79C8`、value 1 ETH 的交易
- **THEN** 原始交易为 `02f874827a6980843b9aca0084773594008252089470997970c51812dc3a010c7d01b50e0d17dc79c8880de0b6b3a764000080c080a074128fd7d42631897474d93692787a2e56b813754468caaca4993c641c986a37a06d5a3b027177cc2841199b70400fece0a29ac5eabee2fa9cbf9b6aa213716c48`，交易哈希为 `7d4c13ed95c0cee830d7457ec5a5976db1fc301cfa7a23fef0039a7ccf6aea87`

#### Scenario: 带调用数据的交易
- **WHEN** 用 Hardhat 账户 #0 签名 chainId 1、nonce 7、maxPriorityFee 2 Gwei、maxFee 30 Gwei、gas 60000、to `0xdAC17F958D2ee523a2206206994597C13D831ec7`、value 0、data 为 ERC-20 `transfer(0x7099…79C8, 100000000)` 调用数据的交易
- **THEN** 交易哈希为 `186640d99c61d6c438b4562fd9ce754ad255aef4fff169a8b29fe7c16a54cec0`

### Requirement: 交易哈希
系统 SHALL 以签名后原始交易字节的 Keccak-256 作为交易哈希（对 EIP-1559 交易，包含开头的类型字节 0x02）。

#### Scenario: 交易哈希即原始字节的哈希
- **WHEN** 对上述任一签名后的原始交易计算哈希
- **THEN** 结果等于该场景给出的交易哈希

### Requirement: 恢复发送者
系统 SHALL 由原始交易字节（传统或 EIP-1559）恢复发送者地址；无法解码、字段数量不对、签名非法或 s 位于高半区时 MUST 返回错误。

#### Scenario: 恢复两种交易的发送者
- **WHEN** 由 EIP-155 规范示例的原始交易恢复发送者，以及由上述 EIP-1559 本地链转账恢复发送者
- **THEN** 分别得到 `0x9d8A62f656a8d1615C1294fd71e9CFb3E4855A4F` 和 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

#### Scenario: 非法原始交易
- **WHEN** 传入截断的原始交易，或类型字节为 0x05 的数据
- **THEN** 返回错误

### Requirement: 无效私钥
签名交易时，系统 MUST 对无效私钥返回错误而不是崩溃。

#### Scenario: 全零私钥
- **WHEN** 用 32 字节全 0 的私钥签名任一交易
- **THEN** 返回"无效私钥"错误
