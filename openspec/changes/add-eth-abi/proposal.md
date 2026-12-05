# Proposal

## Why

调用合约（例如 ERC-20 代币转账、查询余额、读取代币符号）时，交易的 data 字段装的是 ABI 编码：4 字节函数选择器 + 按 32 字节对齐的参数。商城收代币、查余额都离不开它，后续的事件日志（练习 5）与结构化签名（练习 6）也建立在 ABI 编码之上。这是学习路线的第 4 个练习。

## What Changes

- 新增练习文件夹 `exercises/04-eth-abi/`（package `ex04-eth-abi`）：
  - 函数选择器：Keccak-256(函数签名) 的前 4 字节
  - 编码：静态类型 address、uint256（≤ u128）、bool、bytes32；动态类型 string（头部偏移 + 尾部内容）
  - 解码：按给定类型列表解码，并严格校验（长度、地址高位、bool 取值、整数范围、偏移越界、UTF-8）
  - 调用数据：生成与解析 `选择器 ‖ 参数`
  - 演示与学习笔记
- 根 `README.md` 学习路线、目录结构、运行命令加入练习 4

## Capabilities

### New Capabilities
- `eth-abi`: 以太坊合约 ABI 编码——函数选择器、静态与 string 类型的编码与严格解码、调用数据的生成与解析

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/04-eth-abi/`；依赖 `sha3 0.12`、`hex 0.4`，无新的第三方 crate
- 文档：根 `README.md`
- 测试数据：Python `eth-abi` 6.0.0（`uvx` 临时运行）
