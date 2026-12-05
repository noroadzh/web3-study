# Design

## Context

- 动机见 proposal.md，需求见 `specs/eth-rpc/spec.md`；用户已授权按推荐方案连续完成练习 3–9。
- 虚拟机已安装 Foundry 1.10.1（`~/.foundry/bin/anvil`）；Anvil 链 ID 31337，预置与 Hardhat 相同的 10 个测试账户，各 10000 ETH。
- 没有免密 sudo，不能安装 libssl-dev，因此 HTTP 库必须使用纯 Rust TLS。

## Goals / Non-Goals

**Goals:** 手写 JSON-RPC 请求/响应处理与 quantity/data 编解码；测试可重复（每个测试独立的全新节点）；客户端与测试节点工具供练习 8、9 复用。

**Non-Goals:** WebSocket 订阅、批量请求、重试与限流、异步、`eth_call` 合约读取（练习 9 需要时直接用 `call`）。

## Decisions

### D1. 依赖：ureq 3 + serde_json
- `ureq`：同步、依赖少、默认使用 rustls（纯 Rust TLS），不需要系统 OpenSSL；学习者看得懂的阻塞式代码。
- `serde_json::Value`：RPC 响应结构多变（区块、交易、回执），用动态 JSON 读取字段，避免为每种结构定义类型。
- 备选：`reqwest`（需要 tokio，默认依赖 OpenSSL）、`alloy`（封装了全部编解码，学不到东西）——放弃。

### D2. 文件夹
```
exercises/07-eth-rpc/      package ex07-eth-rpc
  Cargo.toml               ureq 3、serde_json 1、hex；dev 依赖 ex01-eth-address；[lints] workspace = true
  src/lib.rs               Client、RpcError、quantity/parse_quantity/parse_data/address_hex、parse_response + 单元测试
  src/anvil.rs             TestNode：启动/等待/释放 Anvil（公开模块，供练习 8、9 的测试复用）
  tests/node.rs            连接真实 Anvil 的集成测试
  examples/demo.rs         读取链状态（RPC_URL 环境变量可切换节点）
  README.md
```

### D3. 错误类型
`RpcError { Transport(String), Rpc { code: i64, message: String }, InvalidResponse(String) }`：区分"网络不通"、"节点拒绝"、"响应格式不对"，调用者可以分别处理（例如只对网络错误重试）。

### D4. 测试节点
`TestNode::start()`：绑定 `127.0.0.1:0` 取得空闲端口 → 启动 `anvil --port <端口> --silent` → 每 100 ms 调用 `eth_chainId`，最多等 10 秒 → 返回带 `url()` 的句柄；`Drop` 时 kill 并 wait 子进程。Anvil 路径依次查找：环境变量 `ANVIL_BIN`、PATH 中的 `anvil`、`$HOME/.foundry/bin/anvil`；都没有时 panic 并提示 Foundry 安装命令（测试失败而不是跳过，避免误以为通过）。

### D5. 演示
默认连接 `http://127.0.0.1:8545`（在另一个终端运行 `anvil`），可用 `RPC_URL` 与 `ADDRESS` 环境变量切换节点与查询地址。实施时额外用以太坊主网公共节点运行一次演示，验证 HTTPS 可用。

## Risks / Trade-offs

- [集成测试依赖本机 Anvil] → 环境文档写明安装；找不到时报错信息给出安装命令
- [端口竞争：取得空闲端口到 Anvil 绑定之间被占用] → 概率极低，失败时重跑即可；README 说明
- [u128 范围] → 沿用之前练习的 shortcut，余额等字段超出 u128 时返回错误
