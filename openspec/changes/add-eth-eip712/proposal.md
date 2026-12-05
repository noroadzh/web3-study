# Proposal

## Why

练习 2 的个人消息签名只能签一段文字，钱包弹窗里用户看到的也是一串难以核对的文本或十六进制。EIP-712 让用户签"结构化数据"（如订单号、金额、截止时间），钱包能逐字段展示，合约和服务器也能精确验证每个字段。商城订单确认、代币授权（permit）、交易所挂单都用它。这是学习路线的第 6 个练习，复用练习 3 的签名/恢复与练习 4 的 ABI 编码。

## What Changes

- 新增练习文件夹 `exercises/06-eth-eip712/`（package `ex06-eth-eip712`）：
  - 类型哈希（含嵌套结构体的类型字符串拼接规则）
  - 域分隔符（name、version、chainId、verifyingContract）
  - 结构体哈希（uint256、address、string、嵌套结构体字段）
  - 签名摘要 `Keccak256(0x19 ‖ 0x01 ‖ 域分隔符 ‖ 结构体哈希)`、签名与恢复签名者
  - 商城订单示例：签名、恢复、篡改金额或换链后验证失败
  - 演示与学习笔记
- 根 `README.md` 加入练习 6

## Capabilities

### New Capabilities
- `eth-eip712`: EIP-712 结构化数据签名——类型哈希、域分隔符、结构体哈希、签名摘要、签名与恢复

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/06-eth-eip712/`；依赖 `ex03-eth-transaction`（sign_hash / recover_from_hash）、`ex04-eth-abi`（uint_word / address_word）、`sha3`、`hex`；dev 依赖 `ex01-eth-address`
- 测试数据：EIP-712 规范原文的 Mail 示例；商城订单由 Python `eth-account` 0.14.0 生成
