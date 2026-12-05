# Proposal

## Why

前 6 个练习都是本地计算。要在项目里真正用上 Web3，程序必须能和区块链节点对话：查余额、查 nonce、查交易。所有钱包、浏览器、商城后端都通过节点的 JSON-RPC 接口完成这些事。这是学习路线的第 7 个练习，也是第一个连接区块链的练习；它提供的客户端和本地测试节点工具会被练习 8、9 复用。

## What Changes

- 新增练习文件夹 `exercises/07-eth-rpc/`（package `ex07-eth-rpc`）：
  - JSON-RPC 客户端：发送请求、处理结果与错误对象
  - 数值（quantity）与字节数据（data）的十六进制编解码，严格校验格式
  - 读取链状态：链 ID、最新区块号、余额、nonce、Gas 价格、按哈希查询交易
  - 本地测试节点工具：在空闲端口启动 Anvil、等待就绪、测试结束自动关闭
  - 演示（默认连接本地 Anvil，可用 `RPC_URL` 环境变量连接其他节点，如 X Layer 测试网）与学习笔记
- 环境文档补充 Foundry（Anvil）安装
- 根 `README.md` 加入练习 7

## Capabilities

### New Capabilities
- `eth-rpc`: 以太坊 JSON-RPC 客户端——请求与响应处理、quantity/data 编解码、读取链状态与交易、本地测试节点管理

### Modified Capabilities
（无）

## Impact

- 新增 `exercises/07-eth-rpc/`；新增第三方依赖 `ureq 3`（HTTP，纯 Rust TLS）、`serde_json 1`；依赖 `hex`；dev 依赖 `ex01-eth-address`
- 测试依赖本机安装的 Anvil（Foundry 1.10.1，安装于 `~/.foundry/bin`）
- 文档：`docs/ubuntu-26.04-rust-setup.md`、根 `README.md`
