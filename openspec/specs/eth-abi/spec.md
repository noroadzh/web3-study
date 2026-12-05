# eth-abi Specification

## Purpose

为以太坊合约调用提供 ABI 编码：计算函数选择器，编码与严格解码常用参数类型（address、uint256、bool、bytes32、string），生成与解析合约调用数据，作为代币转账、余额查询与事件解码的基础。

## Requirements

### Requirement: 函数选择器
系统 SHALL 以 Keccak-256(规范函数签名) 的前 4 字节作为函数选择器；规范签名不含空格与参数名。

#### Scenario: ERC-20 常用函数
- **WHEN** 计算 `transfer(address,uint256)`、`balanceOf(address)`、`approve(address,uint256)`、`transferFrom(address,address,uint256)`、`decimals()`、`symbol()`、`totalSupply()` 的选择器
- **THEN** 依次得到 `a9059cbb`、`70a08231`、`095ea7b3`、`23b872dd`、`313ce567`、`95d89b41`、`18160ddd`

### Requirement: 静态类型编码
系统 SHALL 把每个静态参数编码为 32 字节：address 左侧补零，uint256 大端序左侧补零，bool 为 0 或 1，bytes32 原样。

#### Scenario: ERC-20 transfer 调用数据
- **WHEN** 生成 `transfer(0x70997970C51812dc3A010C7d01b50e0d17dc79C8, 100000000)` 的调用数据
- **THEN** 得到 `a9059cbb00000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c80000000000000000000000000000000000000000000000000000000005f5e100`

#### Scenario: balanceOf 调用数据
- **WHEN** 生成 `balanceOf(0x70997970C51812dc3A010C7d01b50e0d17dc79C8)` 的调用数据
- **THEN** 得到 `70a0823100000000000000000000000070997970c51812dc3a010c7d01b50e0d17dc79c8`

#### Scenario: u128 最大值
- **WHEN** 编码 uint256 值 2¹²⁸ − 1
- **THEN** 得到 16 字节 0 后接 16 字节 0xff

### Requirement: string 编码
系统 SHALL 按 ABI 头尾结构编码 string：头部写入从参数区开头算起的字节偏移，尾部写入 32 字节长度和右侧补零到 32 字节倍数的 UTF-8 内容；多个参数时，所有头部在前，动态内容按顺序依次放在尾部。

#### Scenario: 单个 string
- **WHEN** 分别编码 `USDT`、空串、`你好`（6 个 UTF-8 字节）
- **THEN** 结果与 eth-abi 6.0.0 的输出一致（如 `USDT` 为偏移 0x20、长度 4、内容 `55534454` 补零）

#### Scenario: 静态与动态混合
- **WHEN** 编码 (true, 32 个 0x11 字节, `Hello, ABI!`, 2¹⁰⁰)
- **THEN** string 的头部偏移为 0x80（4 个头部 × 32 字节），整体结果与 eth-abi 6.0.0 一致

#### Scenario: 两个 string
- **WHEN** 编码 (`Tether USD`, `USDT`)
- **THEN** 两个头部偏移分别为 0x40 和 0x80，整体结果与 eth-abi 6.0.0 一致

### Requirement: 解码
系统 SHALL 按给定的参数类型列表把 ABI 数据解码为值，解码结果再编码 MUST 得到原数据。

#### Scenario: 往返一致
- **WHEN** 解码上述所有编码结果后再编码
- **THEN** 得到相同的字节

### Requirement: 解码校验
解码时系统 MUST 对以下输入返回错误而不是崩溃或静默截断：数据长度不足；address 高 12 字节不为 0；bool 不是 0 或 1；uint256 超过 u128；string 的偏移或长度越界；string 内容不是合法 UTF-8。

#### Scenario: 各类非法数据
- **WHEN** 分别解码：31 字节数据、高位非零的地址、值为 2 的 bool、2¹²⁸ 的 uint256、偏移指向数据末尾之外的 string、内容为 0xff 的 string
- **THEN** 每种情况都返回对应的错误

### Requirement: 调用数据解析
系统 SHALL 解析 `选择器 ‖ 参数` 形式的调用数据：选择器与期望函数不一致时 MUST 返回错误，一致时返回解码后的参数。

#### Scenario: 解析 transfer 调用
- **WHEN** 以 `transfer(address,uint256)` 解析上述 transfer 调用数据
- **THEN** 得到接收方 `0x70997970C51812dc3A010C7d01b50e0d17dc79C8` 与金额 100000000

#### Scenario: 选择器不匹配
- **WHEN** 以 `approve(address,uint256)` 解析同一份 transfer 调用数据
- **THEN** 返回"选择器不匹配"错误
