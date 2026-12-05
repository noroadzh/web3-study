# Rust Web3 学习

## 快速开始

开发环境为 Ubuntu 26.04.1 LTS，完整搭建步骤见 [docs/ubuntu-26.04-rust-setup.md](docs/ubuntu-26.04-rust-setup.md)。

```bash
git clone git@github.com:noroadzh/web3-study.git
cd web3-study
cargo test                                       # 运行全部练习的测试
cargo run -p ex00-mini-chain                     # 练习 0：迷你区块链
cargo run -p ex01-eth-address --example demo     # 练习 1：私钥 → 地址演示
cargo run -p ex02-eth-signature --example demo   # 练习 2：用钱包登录演示
cargo run -p ex03-eth-transaction --example demo # 练习 3：交易从字段到哈希
cargo run -p ex04-eth-abi --example demo         # 练习 4：拆解合约调用数据
cargo run -p ex05-eth-event-logs --example demo  # 练习 5：拆解真实 USDT 转账日志
cargo run -p ex06-eth-eip712 --example demo      # 练习 6：商城订单签名
anvil &                                          # 练习 7–9 需要本地链（Foundry）
cargo run -p ex07-eth-rpc --example demo         # 练习 7：读取链状态
cargo run -p ex08-eth-send-tx --example demo     # 练习 8：发送转账并等回执
cargo run -p ex09-eth-payment-watch --example demo # 练习 9：扫描付款与确认数
```

## 开发流程

使用 Claude Code 的 Plan 模式 + [superpowers](https://github.com/obra/superpowers) + [OpenSpec](https://github.com/Fission-AI/OpenSpec)：

1. 规划：brainstorming 澄清需求 → `/openspec-propose` 生成变更提案，确认后再写代码
2. 实现：`/openspec-apply-change`，测试先行
3. 验证：`/openspec-verify-change`，`cargo test` 必须通过
4. 归档：`/openspec-archive-change`

练习组织与注释规范等详细约定见 [CLAUDE.md](CLAUDE.md)。

## 目录结构

```
exercises/         每个练习一个文件夹（独立 crate：代码、测试、演示、README 笔记）
  00-mini-chain/   练习 0：带 PoW 的迷你区块链
  01-eth-address/  练习 1：私钥 → 以太坊地址
  02-eth-signature/ 练习 2：消息签名与恢复签名者
  03-eth-transaction/ 练习 3：交易编码与交易哈希
  04-eth-abi/      练习 4：ABI 编码
  05-eth-event-logs/ 练习 5：事件日志解码
  06-eth-eip712/   练习 6：结构化签名（EIP-712）
  07-eth-rpc/      练习 7：读取链上数据（JSON-RPC）
  08-eth-send-tx/  练习 8：发送交易与等待回执
  09-eth-payment-watch/ 练习 9：收款确认（扫描与确认数）
docs/              环境搭建、设计文档
openspec/specs/    已归档的功能规格
openspec/changes/  进行中的变更提案
.claude/skills/    OpenSpec 为 Claude Code 生成的 skills（链接到 .agents/skills/）
CLAUDE.md          Claude Code 项目约定
```

## 学习路线

目标：先看懂以太坊底层（练习 0–6，纯本地计算，用公开数据验证），再连接真实的链（练习 7–9），最终能在自己的项目（如支持 OKB 的商城）里接入 Web3。以太坊、X Layer（OKB 所在链）、BSC、Polygon 等以太坊兼容链规则相同。

| 编号 | 练习 | 学什么 | 状态 |
|------|------|--------|------|
| 0 | [迷你 PoW 区块链](exercises/00-mini-chain/README.md) | 区块、哈希链、工作量证明、防篡改 | ✅ |
| 1 | [私钥 → 以太坊地址](exercises/01-eth-address/README.md) | secp256k1、Keccak-256、EIP-55 校验和 | ✅ |
| 2 | [消息签名与恢复签名者](exercises/02-eth-signature/README.md) | EIP-191、r/s/v、低 s 规则、用钱包登录 | ✅ |
| 3 | [交易编码与交易哈希](exercises/03-eth-transaction/README.md) | RLP、EIP-155、EIP-1559、恢复发送者 | ✅ |
| 4 | [ABI 编码](exercises/04-eth-abi/README.md) | 函数选择器、静态与动态参数、ERC-20 调用数据 | ✅ |
| 5 | [事件日志解码](exercises/05-eth-event-logs/README.md) | Transfer 事件、topics 与 data，确认收款的原理 | ✅ |
| 6 | [结构化签名（EIP-712）](exercises/06-eth-eip712/README.md) | 类型哈希、域分隔符、商城订单签名 | ✅ |
| 7 | [读取链上数据（JSON-RPC）](exercises/07-eth-rpc/README.md) | 请求与响应、quantity/data、本地测试节点 Anvil | ✅ |
| 8 | [发送交易](exercises/08-eth-send-tx/README.md) | 构造、签名、广播、等待回执 | ✅ |
| 9 | [收款确认](exercises/09-eth-payment-watch/README.md) | 扫描原生币与代币到账、确认数 | ✅ |

## 参考资料

- 《精通以太坊》Mastering Ethereum：https://github.com/ethereumbook/ethereumbook
- 以太坊官方文档：https://ethereum.org/zh/developers/docs/
- Rust 程序设计语言（中文）：https://kaisery.github.io/trpl-zh-cn/
