# eth-rpc Specification

## Purpose

为以太坊兼容链提供 JSON-RPC 客户端：发送请求并处理结果与错误、严格编解码十六进制数值与字节数据、读取链 ID/区块号/余额/nonce/Gas 价格/交易，并提供用于测试的本地节点管理，作为发送交易与确认收款的基础。

## Requirements

### Requirement: 数值编解码
系统 SHALL 按以太坊 JSON-RPC 的 quantity 格式编解码无符号整数：`0x` 前缀、小写十六进制、无前导零（0 写作 `0x0`）。解析时 MUST 拒绝缺少前缀、空数字、前导零、非十六进制字符与超出 u128 的值。

#### Scenario: 编码与解析
- **WHEN** 编码 0 与 26，并解析 `0x0`、`0x1a`、`0x21e19e0c9bab2400000`
- **THEN** 编码得到 `0x0`、`0x1a`；解析得到 0、26、10000×10¹⁸

#### Scenario: 非法数值
- **WHEN** 解析 `1a`、`0x`、`0x01`、`0xzz`、33 位十六进制数字
- **THEN** 都返回错误

### Requirement: 字节数据解析
系统 SHALL 解析 data 格式的十六进制字节串（`0x` 前缀、偶数个十六进制数字，`0x` 表示空），格式不对时 MUST 返回错误。

#### Scenario: 合法与非法数据
- **WHEN** 解析 `0x`、`0xabcd`、`abcd`、`0xabc`
- **THEN** 前两个分别得到空字节与 [0xab, 0xcd]，后两个返回错误

### Requirement: JSON-RPC 响应处理
系统 SHALL 从响应中取出 `result`；响应含 `error` 对象时 MUST 返回包含错误码与错误信息的 RPC 错误；既无 `result` 也无 `error`、或不是合法 JSON 时 MUST 返回"响应无效"错误。

#### Scenario: 三种响应
- **WHEN** 处理 `{"jsonrpc":"2.0","id":1,"result":"0x7a69"}`、`{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"Method not found"}}`、`{"jsonrpc":"2.0","id":1}`
- **THEN** 分别得到结果 `"0x7a69"`、RPC 错误（-32601）、"响应无效"错误

### Requirement: 读取链状态
系统 SHALL 通过节点读取链 ID、最新区块号、指定地址的余额与 nonce、当前 Gas 价格。

#### Scenario: 全新的本地节点
- **WHEN** 连接一个刚启动的 Anvil 节点并读取链状态
- **THEN** 链 ID 为 31337，区块号为 0，Hardhat 账户 #0 余额为 10000 ETH（10000×10¹⁸ wei）、nonce 为 0，Gas 价格大于 0

### Requirement: 查询交易
系统 SHALL 按交易哈希查询交易；节点上不存在该交易时 MUST 返回"不存在"而不是错误。

#### Scenario: 不存在的交易
- **WHEN** 在全新的 Anvil 节点上查询哈希为 32 个 0x11 字节的交易
- **THEN** 返回"不存在"

### Requirement: 节点与网络错误
系统 MUST 把节点返回的错误与网络错误作为错误值返回，而不是崩溃。

#### Scenario: 未知方法与无法连接
- **WHEN** 向 Anvil 调用不存在的方法 `eth_noSuchMethod`，以及向未监听的端口发送请求
- **THEN** 前者返回 RPC 错误，后者返回网络错误

### Requirement: 本地测试节点
系统 SHALL 提供测试用的本地节点工具：在空闲端口启动 Anvil，等待其可以响应请求后返回节点地址，并在工具被释放时终止进程；找不到 Anvil 时 MUST 给出指明安装方法的错误信息。

#### Scenario: 启动与释放
- **WHEN** 启动一个本地测试节点、读取其链 ID，然后释放它
- **THEN** 能读到链 ID 31337，释放后该端口不再响应
