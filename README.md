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
docs/              环境搭建、设计文档
openspec/specs/    已归档的功能规格
openspec/changes/  进行中的变更提案
.claude/skills/    OpenSpec 为 Claude Code 生成的 skills（链接到 .agents/skills/）
CLAUDE.md          Claude Code 项目约定
```

## 学习路线

| 阶段 | 内容 | 练习 |
|------|------|------|
| 1. 密码学基础 | 哈希（SHA-256 / Keccak-256）、非对称加密、secp256k1 签名、Merkle 树 | [练习 0：迷你 PoW 链](exercises/00-mini-chain/README.md) ✅；[练习 1：私钥 → 以太坊地址](exercises/01-eth-address/README.md) ✅；[练习 2：消息签名与恢复签名者](exercises/02-eth-signature/README.md) ✅；自己实现 Merkle 根 |
| 2. 区块链原理 | 区块结构、PoW / PoS、UTXO 与账户模型、交易与 nonce | 给迷你链加交易和余额校验 |
| 3. 以太坊 / EVM | 账户、Gas、ABI、事件日志、JSON-RPC | 用 [alloy](https://github.com/alloy-rs/alloy) 查询余额、发送测试网交易 |
| 4. 智能合约 | Solidity 基础，[Foundry](https://book.getfoundry.sh) 编写与测试合约 | ERC-20 代币部署到 Sepolia |
| 5. Rust 链上开发 | [Solana](https://solana.com/docs) + [Anchor](https://www.anchor-lang.com)，或 [Substrate / Polkadot SDK](https://docs.polkadot.com) | 写一个计数器 Program |
| 6. 安全 | 重入、整数溢出、权限校验、预言机操纵 | 刷 [Ethernaut](https://ethernaut.openzeppelin.com) |

## 参考资料

- 《精通以太坊》Mastering Ethereum：https://github.com/ethereumbook/ethereumbook
- 以太坊官方文档：https://ethereum.org/zh/developers/docs/
- Rust 程序设计语言（中文）：https://kaisery.github.io/trpl-zh-cn/
