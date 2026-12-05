# eth-address Specification

## Purpose

为以太坊兼容链（以太坊、X Layer 等）提供密钥与地址推导：校验与生成私钥、推导公钥、计算地址，并输出 EIP-55 校验和格式，作为后续签名、交易、收款确认等能力的基础。

## Requirements

### Requirement: 私钥有效性校验
系统 SHALL 只接受取值在 secp256k1 曲线阶范围 [1, n-1] 内的 32 字节私钥；对无效私钥 MUST 返回错误，而不是崩溃（panic）。

#### Scenario: 全零私钥被拒绝
- **WHEN** 输入 32 字节全为 0 的私钥
- **THEN** 系统返回"无效私钥"错误

#### Scenario: 超出曲线阶的私钥被拒绝
- **WHEN** 输入的私钥数值大于或等于曲线阶 n（`0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141`）
- **THEN** 系统返回"无效私钥"错误

### Requirement: 由私钥推导公钥
系统 SHALL 由有效私钥推导出 secp256k1 未压缩公钥：65 字节，首字节为 `0x04`，其后依次为 32 字节 X 坐标和 32 字节 Y 坐标；同一私钥 MUST 始终得到相同公钥。

#### Scenario: 公钥格式正确
- **WHEN** 输入有效私钥
- **THEN** 得到 65 字节公钥，且首字节为 `0x04`

#### Scenario: 推导结果确定
- **WHEN** 对同一私钥推导两次
- **THEN** 两次得到的公钥完全相同

### Requirement: 由公钥计算地址
系统 SHALL 按以太坊规则计算地址：对公钥去掉首字节 `0x04` 后的 64 字节做 Keccak-256 哈希，取哈希结果的后 20 字节作为地址。

#### Scenario: Hardhat 测试账户 #0
- **WHEN** 输入私钥 `0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80`
- **THEN** 得到地址 `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266`

#### Scenario: 以太坊文档示例账户
- **WHEN** 输入私钥 `0x4c0883a69102937d6231471b5dbb6204fe5129617082792ae468d01a3f362318`
- **THEN** 得到地址 `0x2c7536E3605D9C16a7a3D7b1898e529396a65c23`

### Requirement: EIP-55 校验和格式
系统 SHALL 按 EIP-55 将 20 字节地址格式化为 `0x` 开头的 40 位十六进制字符串：对小写十六进制地址做 Keccak-256，哈希对应位置的半字节 ≥ 8 时该位字母大写，否则小写；数字保持不变。

#### Scenario: EIP-55 规范示例（大小写混排）
- **WHEN** 格式化地址 `5aaeb6053f3e94c9b9a09f33669435e7ef1beaed`、`fb6916095ca1df60bb79ce92ce3ea74c37c5d359`、`dbf03b407c01e7cd3cbea99509d93f8dddc8c6fb`、`d1220a0cf47c7b9be7a2e6ba89f429762e7b9adb`
- **THEN** 依次得到 `0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed`、`0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359`、`0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB`、`0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb`

#### Scenario: EIP-55 规范示例（全大写与全小写）
- **WHEN** 格式化地址 `52908400098527886e0f7030069857d2e4169ee7` 和 `de709f2102306220921060314715629080e2fb77`
- **THEN** 分别得到 `0x52908400098527886E0F7030069857D2E4169EE7` 和 `0xde709f2102306220921060314715629080e2fb77`

### Requirement: 随机生成私钥
系统 SHALL 使用密码学安全的随机数源生成私钥，生成结果 MUST 是有效私钥。

#### Scenario: 生成的私钥可推出地址
- **WHEN** 随机生成一个私钥并推导其地址
- **THEN** 私钥通过有效性校验，且得到合法的 EIP-55 格式地址

#### Scenario: 多次生成结果不同
- **WHEN** 连续生成两个私钥
- **THEN** 两个私钥不相同

### Requirement: 私钥不外泄
库函数 MUST NOT 打印或记录私钥；测试与文档 MUST 只使用公开的测试私钥。演示程序仅可打印本次随机生成的私钥，并 MUST 同时提示其仅供学习、不得存入真实资产。

#### Scenario: 演示程序打印随机私钥时给出警告
- **WHEN** 运行演示程序生成随机钱包
- **THEN** 输出中包含"仅供学习、切勿存入真实资产"的提示
