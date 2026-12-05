# eth-signature Specification

## Purpose

为以太坊兼容链提供个人消息签名（EIP-191 / personal_sign）：计算消息哈希、用私钥签名、由签名恢复签名者地址并验证，拒绝格式错误或可被篡改的签名，作为"用钱包登录"等身份验证的基础。

## Requirements

### Requirement: EIP-191 消息哈希
系统 SHALL 按 EIP-191 计算个人消息哈希：对 `"\x19Ethereum Signed Message:\n"`、消息字节长度的十进制字符串、消息原始字节三者依次拼接后做 Keccak-256。长度 MUST 按 UTF-8 字节数计算，而不是字符数。

#### Scenario: 英文消息
- **WHEN** 计算消息 `hello world` 的哈希
- **THEN** 得到 `d9eba16ed0ecae432b71fe008c98cc872bb4cc214d3220a36f365326cf807d68`

#### Scenario: 中文消息按字节计长度
- **WHEN** 计算消息 `你好，Web3`（7 个字符、13 个 UTF-8 字节）的哈希
- **THEN** 得到 `5dce622a2b7df3b5fb6dde6a96213443a8c23c858636f2406ef2749a31cff6ce`

### Requirement: 消息签名
系统 SHALL 使用 RFC 6979 确定性 ECDSA 对消息哈希签名，输出 65 字节签名 r(32)‖s(32)‖v(1)，其中 v ∈ {27, 28}，s MUST 位于曲线阶的低半区（s ≤ n/2）；无效私钥 MUST 返回错误。

#### Scenario: 与独立实现一致（v = 27）
- **WHEN** 用 Hardhat 账户 #0 私钥 `0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80` 签名 `hello world`
- **THEN** 得到 `a461f509887bd19e312c0c58467ce8ff8e300d3c1a90b608a760c5b80318eaf15fe57c96f9175d6cd4daad4663763baa7e78836e067d0163e9a2ccf2ff753f5b1b`

#### Scenario: 与独立实现一致（v = 28）
- **WHEN** 用同一私钥签名 `hello web3`
- **THEN** 得到 `8be4467bc8e7dd3aea9a1b7547842c16e545b428eba9ea3f8f66083fab48ed777817da61b9fea629899f49871dbac8cc227ff93d9c7d04b033bd8b87829906ab1c`

#### Scenario: 与独立实现一致（中文消息）
- **WHEN** 用同一私钥签名 `你好，Web3`
- **THEN** 得到 `81a22ac7c3b957452119a7ff92195090a617922b7205fa26293bd32a6d352e873b200eed2d18114af3d4cbd7e7a2f1d46aa4f41131765a0fd207fa1c09b437271b`

#### Scenario: 无效私钥
- **WHEN** 用全零私钥签名
- **THEN** 返回"无效私钥"错误

### Requirement: 恢复签名者地址
系统 SHALL 由消息与 65 字节签名恢复出签名者的 20 字节地址；v 取 27/28 时 MUST 可恢复，v 取 0/1（部分硬件钱包的输出）时 MUST 视同 27/28。

#### Scenario: 恢复出签名者
- **WHEN** 用上述三组消息与签名分别恢复地址
- **THEN** 都得到 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

#### Scenario: v 为 0/1 时同样可恢复
- **WHEN** 把 `hello world` 签名的最后一个字节由 27 改为 0 后恢复地址
- **THEN** 得到 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

### Requirement: 拒绝非法签名
恢复地址时，系统 MUST 对以下签名返回错误而不是崩溃：长度不是 65 字节；v 不在 {0, 1, 27, 28} 中；r 或 s 为 0 或 ≥ 曲线阶 n；s 位于高半区（s > n/2）。

#### Scenario: 长度错误
- **WHEN** 传入 64 字节或 66 字节的签名
- **THEN** 返回"签名长度错误"

#### Scenario: v 非法
- **WHEN** 把有效签名的 v 改为 29
- **THEN** 返回"v 非法"错误

#### Scenario: r 为 0
- **WHEN** 把有效签名的 r 部分全部改为 0
- **THEN** 返回错误

#### Scenario: 高 s 值被拒绝
- **WHEN** 把 `hello world` 签名的 s 替换为 n - s，并把 v 在 27/28 之间翻转（数学上仍可恢复出同一地址的"延展签名"）
- **THEN** 返回"高 s 值"错误

### Requirement: 验证签名
系统 SHALL 提供验证：仅当由消息与签名恢复出的地址等于期望地址时返回通过；签名非法或地址不符时 MUST 返回不通过，而不是崩溃。

#### Scenario: 正确的签名
- **WHEN** 用 `hello world`、其签名和地址 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` 验证
- **THEN** 验证通过

#### Scenario: 消息被篡改
- **WHEN** 用 `hello world` 的签名验证消息 `hello World`
- **THEN** 验证不通过

#### Scenario: 期望地址不符
- **WHEN** 用 `hello world` 及其签名验证另一个地址 `0x2c7536E3605D9C16a7a3D7b1898e529396a65c23`
- **THEN** 验证不通过

#### Scenario: 签名被篡改
- **WHEN** 修改签名 r 部分的一个字节后验证
- **THEN** 验证不通过

### Requirement: 演示不泄露私钥
演示程序 MUST NOT 打印任何私钥；只能使用公开测试私钥签名。

#### Scenario: 运行演示
- **WHEN** 运行演示程序
- **THEN** 输出中不包含私钥的十六进制字符串
