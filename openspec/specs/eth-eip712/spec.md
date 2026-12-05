# eth-eip712 Specification

## Purpose

为以太坊兼容链提供 EIP-712 结构化数据签名：计算类型哈希、域分隔符与结构体哈希，生成签名摘要并签名、恢复签名者，使订单、授权等结构化数据可以被钱包逐字段展示并被精确验证。

## Requirements

### Requirement: 类型哈希
系统 SHALL 以 Keccak-256(类型字符串) 作为类型哈希；类型字符串为 `名称(类型 字段,…)`，若引用了其他结构体，被引用的类型定义按名称字母序追加在末尾。

#### Scenario: 规范示例与订单
- **WHEN** 计算 `EIP712Domain`、`Person`、`Mail`（引用 Person）、`Order` 的类型哈希
- **THEN** 依次得到 `8b73c3c69bb8fe3d512ecc4cf759cc79239f7b179b0ffacaa9a75d522b39400f`、`b9d8c78acf9b987311de6c7b45bb6a9c8e1bf361fa7fd3467a2163f994c79500`、`a0cedeb2dc280ba39b857546d74f5549c3a1d7bdc2dd96bf881f76108e23dac2`、`dda11d5a5c8d52a860e4ad3947de5ce9e5619e98bf33c6a8d5fdc8684e0c7749`

### Requirement: 域分隔符
系统 SHALL 计算域分隔符 Keccak256(域类型哈希 ‖ Keccak256(name) ‖ Keccak256(version) ‖ chainId ‖ verifyingContract)，使签名绑定到具体应用、版本、链与合约。

#### Scenario: Ether Mail 域
- **WHEN** 计算 name `Ether Mail`、version `1`、chainId 1、verifyingContract `0xCcCCccccCCCCcCCCCCCcCcCccCcCCCcCcccccccC` 的域分隔符
- **THEN** 得到 `f2cee375fa42b42143804025fc449deafd50cc031ca257e0b194a650a912090f`

### Requirement: 结构体哈希
系统 SHALL 计算结构体哈希 Keccak256(类型哈希 ‖ 各字段编码)，其中 uint256、address 按 ABI 编码为 32 字节，string 编码为其 UTF-8 内容的 Keccak-256，嵌套结构体编码为其结构体哈希。

#### Scenario: 含嵌套结构体的 Mail
- **WHEN** 计算 from（Cow, `0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826`）、to（Bob, `0xbBbBBBBbbBBBbbbBbbBbbbbBBbBbbbbBbBbbBBbB`）、contents `Hello, Bob!` 的 Mail 结构体哈希
- **THEN** 得到 `c52c0ee5d84264471806290a3f2c4cecfc5490626bf912d01f240d7a274b371e`

#### Scenario: 商城订单
- **WHEN** 计算 orderId 1001、buyer Hardhat 账户 #0、token `0xdAC17F958D2ee523a2206206994597C13D831ec7`、amount 100000000、deadline 1767225600 的 Order 结构体哈希
- **THEN** 得到 `13dd9e9744e13e978ce72a8d885e3ec35a1eb841a0deb50873f98751bdced4d9`

### Requirement: 签名摘要
系统 SHALL 以 Keccak256(0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希) 作为签名摘要。

#### Scenario: Mail 摘要
- **WHEN** 用 Ether Mail 域与上述 Mail 计算摘要
- **THEN** 得到 `be609aee343fb3c4b28e1df9e632fca64fcfaede20f02e86244efddf30957bd2`

### Requirement: 签名与恢复签名者
系统 SHALL 对签名摘要签名并输出 65 字节 r‖s‖v（v ∈ {27, 28}），并能由摘要与签名恢复签名者地址；签名非法时 MUST 返回错误。

#### Scenario: 规范示例签名
- **WHEN** 用私钥 Keccak256("cow") 对 Mail 摘要签名
- **THEN** 得到 `4355c47d63924e8a72e509b65029052eb6c299d53a04e167c5775fd466751c9d07299936d304c153f6443dfa05f40ff007d72911b6f72307f996231605b915621c`，并恢复出 `0xCD2a3d9F938E13CD947Ec05AbC7FE734Df8DD826`

#### Scenario: 商城订单签名
- **WHEN** 用 Hardhat 账户 #0 对 Web3 Shop 域（version 1、chainId 31337、verifyingContract `0x5FbDB2315678afecb367f032d93F642f64180aa3`）下的上述订单签名
- **THEN** 摘要为 `4f91808b94a152da291ecfc82bbf008c8676f52c78f70de512204e5009b383f1`，签名为 `eb5d9464f27333d9e2acd825a14f641f4894ccb8a8158dfdfd6d2819c5325e612474828fdb832be62c15e7b215cd8b4df6bb75ed0c20ce78eb2d889c9efcd7961b`

#### Scenario: 篡改与换链
- **WHEN** 把订单金额改为 1 后用原签名恢复，或把域的 chainId 改为 1 后计算摘要
- **THEN** 恢复出的不是 Hardhat 账户 #0；换链后的摘要为 `88b47b74362938f625c5293ebcb4afa6d2290243aa8180b15bd94c2309c27450`，与原摘要不同

#### Scenario: 非法签名
- **WHEN** 用长度不是 65 字节或 v 不是 27/28 的签名恢复
- **THEN** 返回错误
